//! The global pass (M1 step 2a): the whole world at 100 m, computed once and stored.
//!
//! Design ("Terrain is one continuous simulation; tiles are windows cut from it"): large forms,
//! erosion, drainage and lakes are decided here, over the whole world at once, so rivers are
//! traced once and no tile ever decides them. The 20 m tiles are cut from this pass later.
//!
//! Steps:
//! 1. Upsample the world sheet (height, sea, rock, rain, temperature) to 100 m.
//! 2. Add the mid-scale relief the 1 km sheet cannot hold (ridges and spurs of 0.3 to 3 km),
//!    shaped by the sheet: oriented along the strike where it is clear, stronger where the
//!    local relief is high and the ground young, softer on soft rock, none on lakes. The sheet
//!    is read at a slightly warped point so its 1 km valleys bend. The inner ground
//!    (`ground.rs`) varies in hardness at every scale: hard ground stands up and wears less.
//! 3. Erode once with rain and rock (the v2 erosion, at 100 m).
//! 4. Lakes: hollows that remain are filled; their surface is flat. Hollows too small for a
//!    lake are filled with silt, so water can always leave.
//! 5. Rivers: water from runoff (rain minus evaporation) gathered downhill; channel width from
//!    discharge, as the design's water table sets it.
//!
//! Above 200 km the cells grow beyond 100 m (at most 2,000 × 2,000 cells).

use super::detail::{par_cells, par_fill};
use super::ground;
use super::js::{cos, exp, floor, sin, smoothc};
use super::noise::{fbm, fbm_free, rid, rid_free, steer};
use super::v2;
use super::world::{World, priority_flood};

/// Which direction field orients the ridges, beds and patches (trial, 4 Dec).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fabric {
    /// The sheet's `grain`: along the height contours of the mountain structures.
    Contour,
    /// The sheet's `strike`: the tectonic direction, a little slope, a little randomness.
    Strike,
}

/// The world at about 100 m.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Global {
    /// The geology model: rock shares, deposits, base level, landform rules (`geology`).
    pub geo: super::geology::Geology,
    /// Cells per side.
    pub n: usize,
    /// Metres per cell.
    pub m: f64,
    /// Height, km (sea below 0; a lake cell holds its water surface).
    pub e: Vec<f32>,
    /// 1 where the cell is sea.
    pub sea: Vec<u8>,
    /// Rock: 0 crystalline, 1 limestone, 2 soft, 3 volcanic.
    pub lith: Vec<u8>,
    /// Lakes: 1 fresh, 2 salt, 0 none.
    pub lake: Vec<u8>,
    /// Yearly rain, mm.
    pub p: Vec<f32>,
    /// The rain as the ground feels it, mm (`climate::effective_rain`, generator v8): what
    /// every rule that asks how dry or wet a place is reads. Before v8, the rain itself.
    pub p_eff: Vec<f32>,
    /// The rain as it counts for snow, mm: more with snowy winters, less with dry ones
    /// (`seasons`, v8). Before v8, the rain itself.
    pub p_snow: Vec<f32>,
    /// Share of the year's rain in the warm half of the year (`seasons`, v8); before v8, 0.5
    /// everywhere, and no rule asks.
    pub warm: Vec<f32>,
    /// The generator version of the world.
    pub version: u32,
    /// Mean temperature, °C, at the height `t_at` (the world sheet's ground there).
    pub t: Vec<f32>,
    /// The height the temperature `t` holds at, km: the sheet's ground, smooth between its
    /// cells. Elsewhere the temperature falls 6.5 °C per km above it.
    pub t_at: Vec<f32>,
    /// Land height range within about 3 km on the world sheet, km (prototype: the sheet's
    /// relief, which tells cold lowlands from cold mountains).
    pub relief: Vec<f32>,
    /// Ice of the last cold age, 0 to 1 (the world sheet's `ice`): where glaciers shaped the
    /// land (roches moutonnées, erratics).
    pub ice: Vec<f32>,
    /// The cell each cell drains to, or -1 (sea, map edge).
    pub down: Vec<i32>,
    /// Drainage area upstream of the cell, including it, km².
    pub area: Vec<f32>,
    /// Discharge index: drainage area × runoff (km² × m a year), summed downstream.
    pub q: Vec<f32>,
    /// Flow all year: the discharge left after the bed losses of dry country, over the
    /// discharge a stream needs to run all year. Below 1 the stream is intermittent.
    pub flow: Vec<f32>,
    /// Water level of the lake a cell is in, km (one value per lake; 0 off lakes).
    pub lake_level: Vec<f32>,
    /// The lake mask softened (a 1-2-1 blur), for smooth shores at 20 m; derived, heights
    /// unchanged.
    pub lake_soft: Vec<f32>,
    /// Lakes of warm desert, dried out to salt pans: the whole lake or none of it.
    pub lake_dry: Vec<u8>,
    /// How far the shore of a dried lake sways, km (0 away from them): up to 0.2 on flat
    /// ground, where the 100 m shore can run dead straight, less where the shore climbs.
    pub pan_sway: Vec<f32>,
    /// Relief age, 0 young (sharp) to 1 old (worn).
    pub age: Vec<f32>,
    /// The fabric (strike) as a doubled-angle vector: clarity × (cos 2a, sin 2a).
    pub fab_c: Vec<f32>,
    pub fab_s: Vec<f32>,
    /// 20 m ground texture by biome (the biome table's texture columns): share of smooth patches, share of balanced
    /// patches (the rest is slope-weighted), and the largest bump height, m.
    pub tex_none: Vec<f32>,
    pub tex_bal: Vec<f32>,
    pub tex_amp: Vec<f32>,
    /// Folded limestone (2c-4i): strength (0 to 1), the folded bed's base and thickness, km.
    pub fold_k: Vec<f32>,
    pub fold_hb: Vec<f32>,
    pub fold_t: Vec<f32>,
    /// How far the folded bed's rim is a cliff (1) rather than a collapsed slope (0).
    pub fold_c: Vec<f32>,
    /// How much the ground is a raised soft plateau at a mountain's foot, 0 to 1 (G7; empty
    /// before): cut by ravines at 20 m.
    pub apron: Vec<f32>,
    /// The crests of the big hogbacks (G7), world km.
    pub crests: Vec<Vec<[f64; 2]>>,
    /// How far the rock beds lie flat, in mesas rather than tilted or folded (0 to 1).
    pub flat: Vec<f32>,
    /// Distance (km) to the nearest real crystalline massif's front (midmtn `Folds::front`).
    pub front: Vec<f32>,
    /// Ground carved by the old glaciers (0 to 1): glacial.rs.
    pub glac: Vec<f32>,
    /// Volcanoes at their real size and the lava flows of the young ones (2c-4d).
    pub volc: super::volcano::Volc,
    /// Landscape units (TRANSMISSION 345): regions that follow the drainage, one terrain style
    /// each, which the landform builders ask.
    pub units: super::units::Units,
    /// Hard-to-soft fronts in dry country (A10), for the 20 m pass.
    pub fronts: super::fronts::Fronts,
    /// The volcanoes' radial ravines sampled at 100 m, km deep: in the surface, so rivers are
    /// traced down them; the tiles swap this sampling for the exact ravines.
    pub vrav: Vec<f32>,
}

impl Global {
    /// World size, km.
    pub fn size_km(&self) -> f64 {
        self.n as f64 * self.m / 1000.0
    }
}

/// Channel width in metres for a discharge index `q` (km² × m of runoff a year): about 10 m
/// for 100 km² at 450 mm of runoff, about 100 m for 10,000 km².
pub fn channel_width(q: f64) -> f64 {
    1.6 * q.max(0.0).sqrt()
}

/// The entry of a stream from beyond the map near `k0` (a cell one in from the edge): within
/// 1 km along that edge, the land cell whose water runs furthest inland, following `down`
/// (the final drainage) or else the receivers on the filled ground.
#[allow(clippy::too_many_arguments)]
fn entry(
    e: &[f32],
    sea: &[u8],
    n: usize,
    gk: f64,
    sd: f64,
    k0: usize,
    down: Option<&[i32]>,
    fz0: Option<&[f32]>,
) -> usize {
    let (i0, j0) = (k0 % n, k0 / n);
    let along_i = j0 == 1 || j0 == n - 2;
    let edge = |k: usize| {
        let (i, j) = (k % n, k / n);
        i == 0 || j == 0 || i == n - 1 || j == n - 1
    };
    let next = |c: usize| -> Option<usize> {
        let d = match (down, fz0) {
            (Some(dn), _) => i64::from(dn[c]),
            (None, Some(f)) => v2::receiver(f, n, c, gk, sd + 420.0).0,
            _ => -1,
        };
        (d >= 0).then_some(d as usize)
    };
    let reach = (1.0 / gk).round() as i64;
    (-reach..=reach)
        .filter_map(|o| {
            let (ii, jj) = if along_i {
                (i0 as i64 + o, j0 as i64)
            } else {
                (i0 as i64, j0 as i64 + o)
            };
            (ii >= 1 && jj >= 1 && ii <= n as i64 - 2 && jj <= n as i64 - 2)
                .then(|| jj as usize * n + ii as usize)
        })
        .filter(|&k| sea[k] == 0)
        .map(|k| {
            let (mut c, mut len) = (k, 0usize);
            while len < 20_000 && sea[c] == 0 && !edge(c) {
                match next(c) {
                    Some(d) => c = d,
                    None => break,
                }
                len += 1;
            }
            (k, len)
        })
        .max_by(|a, b| {
            a.1.cmp(&b.1)
                .then(e[b.0].total_cmp(&e[a.0]))
                .then(b.0.cmp(&a.0))
        })
        .map_or(k0, |(k, _)| k)
}

/// River class from channel width, as in the design's water table: 0 none, 1 brook (< 6 m),
/// 2 river (6–35 m), 3 minor river (35–120 m), 4 major river (> 120 m).
pub fn river_class(width_m: f64, area_km2: f64) -> u8 {
    if area_km2 < 1.0 {
        0
    } else if width_m < 6.0 {
        1
    } else if width_m < 35.0 {
        2
    } else if width_m < 120.0 {
        3
    } else {
        4
    }
}

/// Dryness, 0 at 600 mm of rain or more, 1 at 300 mm or less (prototype `dryK`).
pub fn dry_k(p_mm: f64) -> f64 {
    smoothc(600.0, 300.0, p_mm)
}

/// The extra flow a stream needs to run all year in a desert (user, 17 Dec: no small permanent
/// stream there; amount Proposed): in full desert only rivers over about 8 m wide, which
/// gathered their water over a large country, keep water in the dry season.
const DESERT_NEED: f64 = 24.0;

/// What is left, `gk` km further down, of the flow `f` of a stream that comes from wetter
/// country into ground with rain `p` (mm) where its discharge is `q`: all of it, but in a desert
/// the sand drinks it (user, 17 Dec: no small permanent stream in a desert; this narrows the
/// rule of 4 Dec that flow never drops). A 7 m stream dries up within about 10 km, a river of
/// 30 m or more crosses the whole desert. The rate is Proposed.
pub fn carried(f: f32, q: f32, p: f32, gk: f64) -> f32 {
    let des = smoothc(220.0, 150.0, f64::from(p));
    if des <= 0.0 {
        return f;
    }
    let q = f64::from(q).max(0.01);
    // (a stream off wet, tight ground counts as far more than it needs: in the sand only the
    // water itself counts)
    let f = f64::from(f).min(f64::from(f) * (1.0 - des) + des * q / 1.75);
    (f * (-gk * des / (0.25 * q)).exp()) as f32
}

/// The discharge (km² × m of runoff) a stream needs to run all year at a place: little on
/// tight rock, more where the rock soaks water up (limestone; scoria, ash and jointed lava:
/// user, 6 Dec), in dry country, through a savanna's long dry season, most in a desert.
/// From v8 `warm` is the share of the rain in the warm half-year (`dry_year`).
pub fn perm_need(lith: u8, p: f64, t: f64, warm: Option<f64>) -> f64 {
    let porous = matches!(lith, v2::LIMESTONE | v2::VOLCANIC);
    (if porous { 1.0 } else { 0.15 })
        + 1.6 * dry_k(p)
        // the savanna's smaller rivers are sand rivers (2c-4f)
        + super::savanna::dry_season_need(t, p) * warm.map_or(1.0, super::seasons::has_dry_season)
        // small streams of a land with dry summers stop in summer (v8, Proposed: up to about
        // 1 m wide)
        + warm.map_or(0.0, |w| {
            DRY_SUMMER_NEED * super::seasons::dry_summer(w, t) * smoothc(1200.0, 700.0, p)
        })
        + DESERT_NEED * smoothc(300.0, 160.0, p)
}

/// The flow a stream needs on top to run through a dry summer, at its driest (v8, Proposed).
const DRY_SUMMER_NEED: f64 = 0.2;

/// The season share `perm_need` reads: none before v8.
pub(super) fn dry_year(version: u32, warm: f32) -> Option<f64> {
    (version >= 8).then_some(f64::from(warm))
}

/// Yearly runoff, metres: the rain that does not evaporate.
pub(super) fn runoff_m(p_mm: f64, t: f64) -> f64 {
    let pet = super::climate::evaporation(t);
    (p_mm - 0.7 * pet).max(0.05 * p_mm) / 1000.0
}

/// Samples an N × N grid of cell values (cell centres at (i + 0.5) × size) at fractional cell
/// coordinates with a Catmull-Rom cubic: smooth, and exact at the centres.
pub fn cubic(g: &[f32], n: usize, fx: f64, fy: f64) -> f64 {
    let (x0, y0) = (floor(fx), floor(fy));
    let (tx, ty) = (fx - x0, fy - y0);
    let w = |t: f64| -> [f64; 4] {
        let t2 = t * t;
        let t3 = t2 * t;
        [
            -0.5 * t3 + t2 - 0.5 * t,
            1.5 * t3 - 2.5 * t2 + 1.0,
            -1.5 * t3 + 2.0 * t2 + 0.5 * t,
            0.5 * t3 - 0.5 * t2,
        ]
    };
    let (wx, wy) = (w(tx), w(ty));
    let (i, j) = (x0 as i64 - 1, y0 as i64 - 1);
    let last = n as i64 - 1;
    let mut v = 0.0;
    if i >= 0 && j >= 0 && i + 3 <= last && j + 3 <= last {
        // (away from the border, nearly always: whole rows of four)
        for (b, wyb) in wy.iter().enumerate() {
            let from = (j as usize + b) * n + i as usize;
            for (wxa, &q) in wx.iter().zip(&g[from..from + 4]) {
                v += wxa * wyb * f64::from(q);
            }
        }
        return v;
    }
    for (b, wyb) in wy.iter().enumerate() {
        for (a, wxa) in wx.iter().enumerate() {
            let c = (i + a as i64).clamp(0, last) as usize;
            let r = (j + b as i64).clamp(0, last) as usize;
            v += wxa * wyb * f64::from(g[r * n + c]);
        }
    }
    v
}

/// Same, bilinear (for fields that must not overshoot: shares, angles).
fn linear(g: &[f64], n: usize, fx: f64, fy: f64) -> f64 {
    let fx = fx.clamp(0.0, n as f64 - 1.0);
    let fy = fy.clamp(0.0, n as f64 - 1.0);
    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
    let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
    let a = g[y0 * n + x0] * (1.0 - tx) + g[y0 * n + x1] * tx;
    let b = g[y1 * n + x0] * (1.0 - tx) + g[y1 * n + x1] * tx;
    a * (1.0 - ty) + b * ty
}

/// Dry basin floors slope gently to their outlet (user, 22 Dec: parallel straight washes). The
/// erosion leaves a filled hollow dead level, so its washes ran side by side or at exact 45°.
/// The sediment is laid again from the outlet up: every level cell stands a little above the
/// one it drains to, by a slope that varies by place, so the washes wander, join and part
/// around low swells as on a real alluvial floor. Dry country only (full under 250 mm, none
/// from 600); only raised, so no hollow is made. Lakes keep their level.
fn basin_floors(e: &mut [f32], sea: &[u8], lake: &[u8], p: &[f32], n: usize, gk: f64, sd: f64) {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let nn = n * n;
    if !(0..nn).any(|k| sea[k] == 0 && p[k] < 600.0) {
        return;
    }
    // heights are positive on land, so their bits sort as they do
    let key = |v: f32| v.max(0.0).to_bits();
    let mut done = vec![false; nn];
    let mut heap = BinaryHeap::new();
    for k in 0..nn {
        let (i, j) = (k % n, k / n);
        if sea[k] != 0 || i == 0 || j == 0 || i == n - 1 || j == n - 1 {
            done[k] = true;
            heap.push(Reverse((key(e[k]), k)));
        }
    }
    while let Some(Reverse((_, k))) = heap.pop() {
        let (i, j) = ((k % n) as i64, (k / n) as i64);
        for (di, dj) in v2::NEIGH {
            let (a, b) = (i + di, j + dj);
            if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                continue;
            }
            let q = b as usize * n + a as usize;
            if done[q] {
                continue;
            }
            done[q] = true;
            let dry = smoothc(600.0, 250.0, f64::from(p[q]));
            if dry > 0.0 && lake[q] == 0 {
                let step = if di != 0 && dj != 0 { 1.414 * gk } else { gk };
                let (x, y) = ((a as f64 + 0.5) * gk, (b as f64 + 0.5) * gk);
                // by place, at 2.5 km and 400 m
                let v = 0.6 * fbm(x / 2.5, y / 2.5, sd + 3600.0, 3)
                    + 0.4 * fbm(x / 0.4, y / 0.4, sd + 3601.0, 2);
                let v = smoothc(0.35, 0.65, v);
                // 0.3 to 4 m per km
                let up = f64::from(e[k].max(0.0)) + dry * (0.0003 + 0.0037 * v) * step;
                e[q] = e[q].max(up as f32);
            }
            heap.push(Reverse((key(e[q]), q)));
        }
    }
}

/// What the sheet and the noises give a cell of the 100 m grid, before the erosion (the fields of
/// `build` with the same names).
struct Start {
    hold: f64,
    vrav_post: f32,
    vrav: f32,
    sea: u8,
    e: f32,
    lake_hint: f32,
    lith: u8,
    fab_c: f32,
    fab_s: f32,
    kf: f64,
    vb: f32,
    p: f32,
    t: f32,
    t_at: f32,
    relief3: f32,
    ice: f32,
    age: f32,
    tex_none: f32,
    tex_bal: f32,
    tex_amp: f32,
}

impl Default for Start {
    fn default() -> Start {
        Start {
            hold: 1.0,
            vrav_post: 0.0,
            vrav: 0.0,
            sea: 0,
            e: 0.0,
            lake_hint: 0.0,
            lith: 0,
            fab_c: 0.0,
            fab_s: 0.0,
            kf: 1.0,
            vb: 0.0,
            p: 0.0,
            t: 0.0,
            t_at: 0.0,
            relief3: 0.0,
            ice: 0.0,
            age: 0.0,
            tex_none: 0.0,
            tex_bal: 0.0,
            tex_amp: 0.0,
        }
    }
}

/// Builds the global pass from a world sheet. `seed` is the world seed's stream base (the
/// sheet's `sd`), so the pass is a pure function of the world code.
pub fn build(w: &World, size_km: f64, sd: f64, fabric: Fabric) -> Global {
    let mut tm = super::timing::Steps::new("global");
    let n = ((size_km * 10.0).round() as usize).clamp(10, 2000);
    let gk = size_km / n as f64; // km per global cell
    let nw = w.n;
    let to_f64 = |v: &[f32]| v.iter().map(|&x| f64::from(x)).collect::<Vec<f64>>();
    let sea_w: Vec<f64> = w.sea.iter().map(|&s| f64::from(s)).collect();
    let lake_w: Vec<f64> = w.lake.iter().map(|&l| f64::from(u8::from(l > 0))).collect();
    // local relief of the sheet: height range over the 3 × 3 cells around
    let mut rel_w = vec![0f64; nw * nw];
    for j in 0..nw {
        for i in 0..nw {
            let (mut lo, mut hi) = (f64::MAX, f64::MIN);
            for dj in -1i64..=1 {
                for di in -1i64..=1 {
                    let (ii, jj) = (i as i64 + di, j as i64 + dj);
                    if ii < 0 || jj < 0 || ii >= nw as i64 || jj >= nw as i64 {
                        continue;
                    }
                    // without the volcanoes: they are stamped below at their real size
                    let kk = jj as usize * nw + ii as usize;
                    let v = f64::from(w.e[kk] - w.vh[kk]).max(0.0);
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
            }
            rel_w[j * nw + i] = hi - lo;
        }
    }
    // land height range within about 3 km (prototype tile: `relief`, land cells only)
    let rr = ((3.0 / (size_km / nw as f64)).round() as i64).max(2);
    let mut rel3_w = vec![0f64; nw * nw];
    for j in 0..nw as i64 {
        for i in 0..nw as i64 {
            let (mut lo, mut hi) = (f64::MAX, f64::MIN);
            for jj in (j - rr).max(0)..=(j + rr).min(nw as i64 - 1) {
                for ii in (i - rr).max(0)..=(i + rr).min(nw as i64 - 1) {
                    let kk = jj as usize * nw + ii as usize;
                    if w.sea[kk] != 0 {
                        continue;
                    }
                    let v = f64::from(w.e[kk] - w.vh[kk]);
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
            }
            rel3_w[j as usize * nw + i as usize] = if hi > lo { hi - lo } else { 0.04 };
        }
    }
    // the fabric as a doubled-angle vector, so directions blend without the 0/π jump
    let (dir, dir_k) = match fabric {
        Fabric::Contour => (&w.grain, &w.grain_k),
        Fabric::Strike => (&w.strike, &w.strike_k),
    };
    let gc: Vec<f64> = (0..nw * nw)
        .map(|k| f64::from(dir_k[k]) * cos(2.0 * f64::from(dir[k])))
        .collect();
    let gs: Vec<f64> = (0..nw * nw)
        .map(|k| f64::from(dir_k[k]) * sin(2.0 * f64::from(dir[k])))
        .collect();
    let (age_w, p_w, t_w) = (to_f64(&w.age), to_f64(&w.p), to_f64(&w.t));
    let e_w: Vec<f64> = w.e.iter().map(|&v| f64::from(v).max(0.0)).collect();
    let mut t_at = vec![0f32; n * n];
    let mut relief3 = vec![0f32; n * n];
    let mut ice = vec![0f32; n * n];
    let ice_w = to_f64(&w.ice);
    // the 20 m texture of each sheet cell, from its biome weights
    let nc = w.cand.len();
    let styles = &w.cand_tex;
    let mut tn_w = vec![0f64; nw * nw];
    let mut tb_w = vec![0f64; nw * nw];
    let mut ta_w = vec![0f64; nw * nw];
    for k in 0..nw * nw {
        let (mut a, mut b, mut c, mut s) = (0.0, 0.0, 0.0, 0.0);
        for (ci, st) in styles.iter().enumerate() {
            let wt = f64::from(w.w.get(k * nc + ci).copied().unwrap_or(0.0));
            a += wt * st.0;
            b += wt * st.1;
            c += wt * st.2;
            s += wt;
        }
        if s > 0.0 {
            (tn_w[k], tb_w[k], ta_w[k]) = (a / s, b / s, c / s);
        } else {
            (tn_w[k], tb_w[k], ta_w[k]) = (0.2, 0.4, 6.0);
        }
    }
    let mut tex_none = vec![0f32; n * n];
    let mut tex_bal = vec![0f32; n * n];
    let mut tex_amp = vec![0f32; n * n];

    let nn = n * n;
    let mut e = vec![0f32; nn];
    let mut sea = vec![0u8; nn];
    let mut lith = vec![0u8; nn];
    let mut p = vec![0f32; nn];
    let mut t = vec![0f32; nn];
    let mut age = vec![0f32; nn];
    let mut lake_hint = vec![0f32; nn];
    let mut vb = vec![0f32; nn];
    let mut vrav = vec![0f32; nn];
    let mut vrav_post = vec![0f32; nn];
    let mut kf = vec![1f64; nn]; // erodibility factor of the inner ground
    // how much of the slope relaxing a cell takes: a stratovolcano's or shield's cone holds
    // its shape (user, 19 Dec: tops that look like volcanoes), less as it ages; its own wear is
    // its ravines
    let mut hold = vec![1f64; nn];
    let mut fab_c = vec![0f32; nn];
    let mut fab_s = vec![0f32; nn];
    // volcanoes at their real size (2c-4d, Atlas `EB = E - VH`): the sheet's 1 km shape is
    // taken off and each vent's own body stamped, before the erosion
    let vents = super::volcano::vents(w, sd);
    let reach: Vec<f64> = vents.iter().map(super::volcano::reach).collect();
    // the ground under each large edifice (user, 19 Dec: tops that look like volcanoes): the
    // sheet's own erosion has often worn its 1 km volcano down, so the sheet less that volcano
    // is a pit up to a kilometre deep, and the real body stamped into it stands no higher than
    // the land around. Under a large edifice the ground is at least a plane fitted to the
    // sheet's ground around its foot (a, slope in x, slope in y; km)
    let sheet_ground = |x: f64, y: f64| {
        let (fx, fy) = (x / w.kmpp - 0.5, y / w.kmpp - 0.5);
        cubic(&w.e, nw, fx, fy) - cubic(&w.vh, nw, fx, fy)
    };
    let planes: Vec<Option<[f64; 3]>> = vents
        .iter()
        .map(|v| {
            if !super::volcano::is_large(v) {
                return None;
            }
            let side = nw as f64 * w.kmpp;
            let pts: Vec<(f64, f64, f64)> = (0..24)
                .map(|t| f64::from(t) * std::f64::consts::TAU / 24.0)
                .map(|t| (v.x + 1.15 * v.r * cos(t), v.y + 1.15 * v.r * sin(t)))
                .filter(|&(x, y)| x > 0.0 && y > 0.0 && x < side && y < side)
                .map(|(x, y)| (x - v.x, y - v.y, sheet_ground(x, y).max(0.0)))
                .collect();
            if pts.len() < 8 {
                return None;
            }
            // least squares z = a + b dx + c dy
            let m = pts.len() as f64;
            let (sx, sy, sz) = pts
                .iter()
                .fold((0.0, 0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1, a.2 + p.2));
            let (mx, my, mz) = (sx / m, sy / m, sz / m);
            let (mut sxx, mut syy, mut sxy, mut sxz, mut syz) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for p in &pts {
                let (dx, dy, dz) = (p.0 - mx, p.1 - my, p.2 - mz);
                sxx += dx * dx;
                syy += dy * dy;
                sxy += dx * dy;
                sxz += dx * dz;
                syz += dy * dz;
            }
            let det = sxx * syy - sxy * sxy;
            let (b, c) = if det.abs() > 1e-9 {
                ((sxz * syy - syz * sxy) / det, (syz * sxx - sxz * sxy) / det)
            } else {
                (0.0, 0.0)
            };
            Some([mz - b * mx - c * my, b, c])
        })
        .collect();
    // (each cell on its own, on all cores)
    let start = |i: usize, j: usize| -> Start {
        let mut o = Start::default();
        let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
        let (fx, fy) = (x / w.kmpp - 0.5, y / w.kmpp - 0.5);
        // shore: the sheet's sea, with a finer ragged edge
        let sf = linear(&sea_w, nw, fx, fy) + 0.5 * (fbm(x / 1.5, y / 1.5, sd + 400.0, 3) - 0.5);
        // the sheet's 1 km valleys are straight grooves once upsampled: read the sheet at a
        // warped point (two scales) so they bend, narrow and widen
        let base = {
            let wx = 0.45 * (fbm(x / 3.0, y / 3.0, sd + 430.0, 3) - 0.5)
                + 0.25 * (fbm(x / 1.2, y / 1.2, sd + 431.0, 2) - 0.5);
            let wy = 0.45 * (fbm(x / 3.0 + 5.0, y / 3.0, sd + 432.0, 3) - 0.5)
                + 0.25 * (fbm(x / 1.2 + 5.0, y / 1.2, sd + 433.0, 2) - 0.5);
            let ws = 2.0 / w.kmpp; // fbm - 0.5 spans about ±0.25: ±0.35 km
            let ground = |ax: f64, ay: f64| cubic(&w.e, nw, ax, ay) - cubic(&w.vh, nw, ax, ay);
            let b = ground(fx + wx * ws, fy + wy * ws);
            // the coast stays where the sheet put it
            let mut b = if b > 0.0 { b } else { ground(fx, fy) };
            // no pit under a large edifice: at least its foot's plane, fading out at its
            // foot
            for (v, pl) in vents.iter().zip(&planes) {
                if let Some([a, bx, by]) = *pl {
                    let u = ((x - v.x).hypot(y - v.y)) / v.r;
                    if u < 1.15 {
                        let floor = a + bx * (x - v.x) + by * (y - v.y);
                        if b < floor {
                            b += (floor - b) * smoothc(1.15, 0.85, u);
                        }
                    }
                }
            }
            b
        };
        // (large edifices before the erosion, small vents and calderas after it)
        let (mut vbody, mut vbody_pre, mut rav_pre) = (0.0, 0.0, 0.0);
        let mut near = false;
        for (v, &rv) in vents.iter().zip(&reach) {
            if (x - v.x).abs() < rv && (y - v.y).abs() < rv {
                let hh = super::volcano::body(v, x, y).0;
                vbody += hh;
                if super::volcano::is_large(v) {
                    vbody_pre += hh;
                    let keep = [0.1, 0.2, 0.45][v.age.min(2)];
                    // (the upper cone only: lower down, the ground beneath shows through
                    // and must keep weathering, or it stands up in cliffs)
                    let up = smoothc(0.3, 0.6, hh / v.h.max(1e-6));
                    o.hold = o.hold.min(1.0 - (1.0 - keep) * up);
                }
                near = true;
            }
        }
        if near {
            use super::volcano::{is_large, ravine_cell};
            rav_pre = ravine_cell(&vents, &reach, x, y, gk / 2.0, is_large);
            let post = ravine_cell(&vents, &reach, x, y, gk / 2.0, |v| !is_large(v));
            o.vrav = rav_pre.max(post) as f32;
            o.vrav_post = post as f32;
        }
        if sf > 0.5 {
            o.sea = 1;
            o.e = base.min(-0.01) as f32;
            return o;
        }
        let lk = linear(&lake_w, nw, fx, fy);
        o.lake_hint = lk as f32;
        // rock: the sheet's rock, read at a jittered point so borders are ragged
        let jx = x + 0.8 * (fbm(x / 2.0, y / 2.0, sd + 401.0, 3) - 0.5) * 2.0;
        let jy = y + 0.8 * (fbm(x / 2.0 + 7.0, y / 2.0, sd + 402.0, 3) - 0.5) * 2.0;
        let wi = ((jx / w.kmpp).floor() as i64).clamp(0, nw as i64 - 1) as usize;
        let wj = ((jy / w.kmpp).floor() as i64).clamp(0, nw as i64 - 1) as usize;
        let rock = if vbody.abs() > 0.01 {
            v2::VOLCANIC
        } else {
            w.lith[wj * nw + wi]
        };
        o.lith = rock;
        // mid-scale relief, oriented along the grain where it is clear
        let rel = linear(&rel_w, nw, fx, fy);
        let ag = linear(&age_w, nw, fx, fy);
        let (c2, s2) = (linear(&gc, nw, fx, fy), linear(&gs, nw, fx, fy));
        let clear = (c2 * c2 + s2 * s2).sqrt().min(1.0);
        o.fab_c = c2 as f32;
        o.fab_s = s2 as f32;
        let a = 0.5 * s2.atan2(c2);
        let aniso = steer(a, 0.55, |c, s| {
            rid((x * c + y * s) / 3.5, (-x * s + y * c) / 1.2, sd + 410.0, 3)
        });
        // (v8: free of the noise's square grid, no more straight steps on flat ground)
        let free = w.version >= 8;
        let iso = if free { rid_free } else { rid }(x / 1.8, y / 1.8, sd + 411.0, 3);
        let tex = clear * aniso + (1.0 - clear) * iso;
        let rock_k = match rock {
            v2::CRYSTALLINE => 1.0,
            v2::LIMESTONE => 0.7,
            v2::SOFT => 0.45,
            _ => 0.8,
        };
        let youth = 0.45 + 0.55 * (1.0 - ag);
        let amp = (0.3 * rel * youth * rock_k + 0.012) * (1.0 - lk);
        let hill = if free { fbm_free } else { fbm }(x / 0.5, y / 0.5, sd + 412.0, 3);
        let hills = 0.02 * (hill - 0.5) * (1.0 - lk);
        // the inner ground (user, 4 Dec: structured ground kept): hard ground stands up a
        // little and wears less. Only where there is relief: on plains, bumps and soft
        // patches would only make closed basins (salt pans in dry lands).
        let hd = ground::hardness(x, y, sd, a, clear);
        let relief = smoothc(0.03, 0.15, rel);
        let bump = 0.18 * rel * youth * relief * (1.0 - lk);
        let mut h = base + hills + 0.7 * amp * (tex - 0.5) * 2.0 + bump * hd.clamp(-1.2, 1.2) / 1.2;
        o.kf = 1.0 + (exp(-hd).clamp(0.25, 4.0) - 1.0) * relief;
        h -= 0.012 * lk; // a lake keeps a basin so it fills again at 100 m
        o.e = (h + vbody_pre - rav_pre).max(0.002) as f32;
        o.vb = (vbody - vbody_pre) as f32;
        o.p = linear(&p_w, nw, fx, fy) as f32;
        o.t = linear(&t_w, nw, fx, fy) as f32;
        o.t_at = linear(&e_w, nw, fx, fy) as f32;
        o.relief3 = linear(&rel3_w, nw, fx, fy) as f32;
        o.ice = linear(&ice_w, nw, fx, fy) as f32;
        o.age = ag as f32;
        o.tex_none = linear(&tn_w, nw, fx, fy) as f32;
        o.tex_bal = linear(&tb_w, nw, fx, fy) as f32;
        o.tex_amp = linear(&ta_w, nw, fx, fy) as f32;
        o
    };
    for (k, o) in par_cells(n, n, start).into_iter().enumerate() {
        hold[k] = o.hold;
        vrav_post[k] = o.vrav_post;
        vrav[k] = o.vrav;
        sea[k] = o.sea;
        e[k] = o.e;
        lake_hint[k] = o.lake_hint;
        lith[k] = o.lith;
        fab_c[k] = o.fab_c;
        fab_s[k] = o.fab_s;
        kf[k] = o.kf;
        vb[k] = o.vb;
        p[k] = o.p;
        t[k] = o.t;
        t_at[k] = o.t_at;
        relief3[k] = o.relief3;
        ice[k] = o.ice;
        age[k] = o.age;
        tex_none[k] = o.tex_none;
        tex_bal[k] = o.tex_bal;
        tex_amp[k] = o.tex_amp;
    }
    // land cells next to the sea take the shore climate of their neighbour (sea cells carry no
    // climate in the sheet)
    for k in 0..nn {
        if sea[k] != 0 {
            continue;
        }
        if p[k] <= 0.0 {
            p[k] = 300.0;
        }
    }
    // sea cells near land take the climate of the nearest land (up to 3 km out), so the shore
    // reads no false cold or drought from them, and land the coast step builds on the sea (bars,
    // deltas, 2c-4e) has a climate: rings outward, each cell the mean of its climate neighbours
    {
        let mut has: Vec<bool> = sea.iter().map(|&s| s == 0).collect();
        for _ in 0..30 {
            let mut add: Vec<(usize, f32, f32, f32)> = Vec::new();
            for k in 0..nn {
                if has[k] {
                    continue;
                }
                let (i, j) = ((k % n) as i64, (k / n) as i64);
                let (mut sp, mut st, mut sa, mut c) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                for (di, dj) in v2::NEIGH {
                    let (i2, j2) = (i + di, j + dj);
                    if i2 < 0 || j2 < 0 || i2 >= n as i64 || j2 >= n as i64 {
                        continue;
                    }
                    let q = j2 as usize * n + i2 as usize;
                    if has[q] {
                        sp += p[q];
                        st += t[q];
                        sa += t_at[q];
                        c += 1.0;
                    }
                }
                if c > 0.0 {
                    add.push((k, sp / c, st / c, sa / c));
                }
            }
            if add.is_empty() {
                break;
            }
            for (k, a, b, d) in add {
                p[k] = a;
                t[k] = b;
                t_at[k] = d;
                has[k] = true;
            }
        }
    }

    let p_eff: Vec<f32> = if w.version >= 8 {
        let eff = super::climate::effective_rain;
        par_fill(nn, |k| {
            let (pk, tk) = (f64::from(p[k]), f64::from(t[k]));
            let v = eff(pk, tk);
            if v <= pk || pk > 600.0 {
                return v as f32;
            }
            // rare dry pockets in cold, fairly dry land, where the rain runs off or drains
            // away: they keep badlands and salt pans (user, 22 Dec: as oddities; how many
            // is Proposed)
            let (x, y) = (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
            let odd = smoothc(0.6, 0.66, fbm(x / 14.0, y / 14.0, sd + 3801.0, 3));
            (v + (pk - v) * odd) as f32
        })
    } else {
        p.clone()
    };
    // the seasons of the rain (v8), read from the sheet
    let (warm, p_snow): (Vec<f32>, Vec<f32>) = match &w.seasons {
        Some(s) => {
            let (wa, sn) = (to_f64(&s.warm), to_f64(&s.snow));
            par_fill(nn, |k| {
                let at = |i: usize| (i as f64 + 0.5) * gk / w.kmpp - 0.5;
                let (fx, fy) = (at(k % n), at(k / n));
                (
                    linear(&wa, nw, fx, fy) as f32,
                    (f64::from(p[k]) * linear(&sn, nw, fx, fy)) as f32,
                )
            })
            .into_iter()
            .unzip()
        }
        None => (vec![0.5; nn], p.clone()),
    };
    tm.tick("sheet read and relief");
    // rock contacts follow the ground (geology model, user 6 Dec): where soft basin beds meet a
    // harder rock within about 800 m, the harder rock holds the high ground and the soft beds
    // fill the low ground, so the contact runs along the foot of the high ground instead of
    // along the world sheet's straight province borders. The level is set so each rock keeps
    // about its share of the ground around.
    {
        const R: usize = 8;
        let m = n + 1;
        let mut ps = vec![[0f64; 6]; m * m]; // land, soft, crystalline, limestone, e, e²
        for j in 0..n {
            for i in 0..n {
                let k = j * n + i;
                let mut v = [0f64; 6];
                if sea[k] == 0 && lith[k] != v2::VOLCANIC {
                    let h = f64::from(e[k]);
                    v = [
                        1.0,
                        f64::from(u8::from(lith[k] == v2::SOFT)),
                        f64::from(u8::from(lith[k] == v2::CRYSTALLINE)),
                        f64::from(u8::from(lith[k] == v2::LIMESTONE)),
                        h,
                        h * h,
                    ];
                }
                let q = (j + 1) * m + i + 1;
                for c in 0..6 {
                    ps[q][c] = v[c] + ps[q - 1][c] + ps[q - m][c] - ps[q - m - 1][c];
                }
            }
        }
        let mut lith2 = lith.clone();
        for j in 0..n {
            for i in 0..n {
                let k = j * n + i;
                if sea[k] != 0 || lith[k] == v2::VOLCANIC {
                    continue;
                }
                let (i0, i1) = (i.saturating_sub(R), (i + R + 1).min(n));
                let (j0, j1) = (j.saturating_sub(R), (j + R + 1).min(n));
                let box_sum = |c: usize| {
                    ps[j1 * m + i1][c] - ps[j0 * m + i1][c] - ps[j1 * m + i0][c]
                        + ps[j0 * m + i0][c]
                };
                let land = box_sum(0);
                let (so, cr, li) = (box_sum(1), box_sum(2), box_sum(3));
                if land < 1.0 || so < 0.5 || cr + li < 0.5 {
                    continue;
                }
                let mean = box_sum(4) / land;
                let sdv = (box_sum(5) / land - mean * mean).max(0.0).sqrt();
                if sdv < 0.005 {
                    continue; // flat ground: the sheet's border stays
                }
                let hard = if cr >= li {
                    v2::CRYSTALLINE
                } else {
                    v2::LIMESTONE
                };
                let share = (cr + li) / (so + cr + li);
                let level = mean + sdv * (2.5 * (0.5 - share)).clamp(-1.6, 1.6);
                let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
                let rag = 0.35 * sdv * (fbm(x / 0.6, y / 0.6, sd + 1540.0, 3) - 0.5) * 2.0;
                // a hard cell keeps its own rock; a soft one above the level takes the hard
                // rock most present around
                lith2[k] = if f64::from(e[k]) + rag <= level {
                    v2::SOFT
                } else if lith[k] == v2::SOFT {
                    hard
                } else {
                    lith[k]
                };
            }
        }
        lith = lith2;
    }

    // rivers from beyond the map (v3): the world's entries, on this grid one cell in from the
    // same edge
    let fz0 = if w.inflow.is_empty() {
        Vec::new()
    } else {
        priority_flood(&e, &sea, n)
    };
    let inflow: Vec<(usize, f64, f64)> = w
        .inflow
        .iter()
        .map(|&(wk, a, qv)| {
            let (wi, wj) = (wk % w.n, wk / w.n);
            let f = |c: usize| (((c as f64 + 0.5) * w.kmpp / gk) as usize).clamp(1, n - 2);
            let (mut i, mut j) = (f(wi), f(wj));
            if wi <= 1 {
                i = 1;
            } else if wi >= w.n - 2 {
                i = n - 2;
            }
            if wj <= 1 {
                j = 1;
            } else if wj >= w.n - 2 {
                j = n - 2;
            }
            // within 1 km along the edge, the cell whose water runs furthest inland on the
            // ground as it is (the stream comes in down a valley that leads into the map)
            (
                entry(&e, &sea, n, gk, sd, j * n + i, None, Some(&fz0)),
                a,
                qv,
            )
        })
        .collect();
    // folded limestone (2c-4i, user 10 Dec: the folding came before the rivers): the folds
    // raise the ground and the bed caps it before the erosion; the bed resists, the marl wears
    let folds = super::midmtn::build(
        &mut e, &sea, &mut lith, &lake_hint, &p_eff, &t, &t_at, n, gk, sd,
    );
    // mountain edges (G7, user 22 Dec): what a range leaves around it
    let foot = (w.version >= 7).then(|| {
        super::foothills::build(
            &mut e,
            &mut lith,
            &super::foothills::Land {
                sea: &sea,
                lake_hint: &lake_hint,
                fold_k: &folds.k,
                inflow: &inflow.iter().map(|&(k, a, _)| (k, a)).collect::<Vec<_>>(),
                n,
                gk,
                sd,
            },
        )
    });
    tm.tick("rock contacts, entries, folds");
    // erosion once, with rain and rock, at 100 m
    let runoff: Vec<f64> = (0..nn)
        .map(|k| runoff_m(f64::from(p[k]), f64::from(t[k])) / 0.45)
        .collect();
    let soft: Vec<f64> = (0..nn)
        .map(|k| {
            v2::erodibility(lith[k])
                * kf[k]
                * folds.hard[k]
                * foot.as_ref().map_or(1.0, |f| f.hard[k])
        })
        .collect();
    // channels start once about 0.3 km² drains in; between them, slopes smooth out
    let opts = v2::ErodeOpts {
        iters: Some(12),
        min_area: 0.3,
        diffuse_steps: 4,
        hold: Some(&hold),
    };
    v2::erode(
        &mut e,
        &sea,
        n,
        gk,
        1.0,
        &runoff,
        &soft,
        &age,
        sd + 420.0,
        &opts,
        &inflow
            .iter()
            .map(|&(k, _, qv)| (k, qv / 0.45))
            .collect::<Vec<_>>(),
        w.version >= 3,
    );
    // generator v3 (user, 12 Dec: relief ended along a straight line at the edge): near a land
    // edge little water gathers on this grid (the land beyond is not here), so a strip about
    // half a kilometre wide stays uneroded. Within about 1 km of the edge (ragged) the ground is
    // brought down to the slope of the ground further in, carried on outward; only lowered,
    // fading inward
    if w.version >= 3 && n > 40 {
        let b0 = (1.0 / gk).round().max(4.0);
        let e0 = e.clone();
        for k in 0..nn {
            if sea[k] != 0 {
                continue;
            }
            let (i, j) = (k % n, k / n);
            let d = [i, j, n - 1 - i, n - 1 - j];
            let side = (0..4).min_by_key(|&q| d[q]).unwrap_or(0);
            let s = d[side] as f64;
            let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
            let bw = b0 * (0.7 + 0.6 * fbm(x / 1.5, y / 1.5, sd + 1545.0, 2));
            if s >= bw {
                continue;
            }
            // the cell at depth `t` in from the same edge
            let cell = |t: usize| match side {
                0 => j * n + t,
                1 => t * n + i,
                2 => j * n + (n - 1 - t),
                _ => (n - 1 - t) * n + i,
            };
            let bi = bw.ceil() as usize;
            // (not where the sea comes in behind)
            if (0..=bi + 6).any(|t| sea[cell(t)] != 0) {
                continue;
            }
            let (ea, eb) = (f64::from(e0[cell(bi)]), f64::from(e0[cell(bi + 6)]));
            let ext = ea + (ea - eb) / 6.0 * (bi as f64 - s);
            let wgt = smoothc(bw, 0.3 * bw, s);
            let ek = f64::from(e[k]);
            e[k] = (ek + wgt * (ek.min(ext) - ek)).max(0.002) as f32;
        }
    }
    tm.tick("erosion");
    // the old glaciers dig the high valleys into deep U's (user's maps, 10 Dec)
    let mut glac = vec![0f32; nn];
    let ice_lakes = super::glacial::carve(
        &mut e, &mut ice, &mut glac, &sea, &lith, &folds.k, &p_snow, &t, &t_at, n, gk, sd,
    );
    // small vents and calderas stand on the eroded ground (Proposed): the 100 m erosion runs on
    // the sheet's 1 km valleys and would cut young cones and maars away; their own wear is the
    // Atlas ravines, deeper with age. A cone in a valley dams it (lakes below). Their ravines
    // are in the 100 m surface too, so the rivers are traced down them, not across their ribs.
    for k in 0..nn {
        if sea[k] == 0 {
            e[k] = (e[k] + vb[k] - vrav_post[k]).max(0.002);
        }
    }
    super::midmtn::drain(&folds, &mut e, &sea, n, gk, sd);

    tm.tick("old ice, vents");
    // lakes
    let fz = priority_flood(&e, &sea, n);
    let flooded: Vec<bool> = (0..nn).map(|k| sea[k] == 0 && fz[k] > e[k]).collect();
    let mut lake = v2::find_lakes(&mut e, &fz, &sea, &p_eff, n);
    // a lake also covers its shallow edges and shoals (flooded cells under 4 m) joined to it
    let mut stack: Vec<usize> = (0..nn).filter(|&k| lake[k] != 0).collect();
    while let Some(k) = stack.pop() {
        let (i, j) = (k % n, k / n);
        for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
            let (i2, j2) = (i as i64 + di, j as i64 + dj);
            if i2 < 0 || j2 < 0 || i2 >= n as i64 || j2 >= n as i64 {
                continue;
            }
            let k2 = j2 as usize * n + i2 as usize;
            if flooded[k2] && lake[k2] == 0 && (fz[k2] - fz[k]).abs() < 1e-4 {
                lake[k2] = lake[k];
                e[k2] = fz[k2];
                stack.push(k2);
            }
        }
    }
    // a lake under 0.3 km² is left to the detail maps (ponds): here it is silted up,
    // unless it is a glacial valley's or the sheet has a lake there; a lake kept gets one flat water level
    let mut lake_level = vec![0f32; nn];
    let mut lake_dry = vec![0u8; nn];
    {
        let mut seen = vec![false; nn];
        for start in 0..nn {
            if lake[start] == 0 || seen[start] {
                continue;
            }
            let mut cells = vec![start];
            seen[start] = true;
            let mut at = 0;
            while at < cells.len() {
                let k = cells[at];
                at += 1;
                let (i, j) = (k % n, k / n);
                for k2 in [
                    (i > 0).then(|| k - 1),
                    (i + 1 < n).then(|| k + 1),
                    (j > 0).then(|| k - n),
                    (j + 1 < n).then(|| k + n),
                ]
                .into_iter()
                .flatten()
                {
                    if lake[k2] != 0 && !seen[k2] {
                        seen[k2] = true;
                        cells.push(k2);
                    }
                }
            }
            let km2 = cells.len() as f64 * gk * gk;
            let sheet = cells.iter().any(|&k| lake_hint[k] > 0.3);
            let glacial = cells.len() > 6 && cells.iter().any(|&k| ice_lakes[k]);
            if km2 < 0.3 && !sheet && !glacial {
                for k in cells {
                    lake[k] = 0;
                }
            } else {
                // one water level for the whole lake, its lowest (the spill side): the routing
                // surface keeps the fill's tiny steps, the tiles draw the lake flat
                let level = cells.iter().map(|&k| e[k]).fold(f32::MAX, f32::min);
                let mean = |v: &[f32]| {
                    cells.iter().map(|&k| f64::from(v[k])).sum::<f64>() / cells.len() as f64
                };
                let dried =
                    mean(&p_eff) < super::detail::PAN_RAIN && mean(&t) >= super::detail::PAN_WARM;
                for k in cells {
                    lake_level[k] = level;
                    lake_dry[k] = u8::from(dried);
                }
            }
        }
    }
    // hollows too small for a lake are filled (silt), so every drop can leave
    for k in 0..nn {
        if sea[k] == 0 && fz[k] > e[k] {
            e[k] = fz[k];
        }
    }
    basin_floors(&mut e, &sea, &lake, &p_eff, n, gk, sd);

    tm.tick("lakes");
    // drainage: receivers on the filled surface, area and discharge summed downhill
    let fz = priority_flood(&e, &sea, n);
    let order = v2::downwards(&fz);
    let to = v2::receivers(&fz, &sea, n, gk, sd + 420.0);
    let mut down = vec![-1i32; nn];
    let mut done = vec![false; nn];
    let cell = gk * gk;
    let mut area = vec![0f32; nn];
    let mut q = vec![0f32; nn];
    for k in 0..nn {
        if sea[k] == 0 {
            area[k] = cell as f32;
            q[k] = (cell * runoff_m(f64::from(p[k]), f64::from(t[k]))) as f32;
        }
    }
    for &k in &order {
        let k = k as usize;
        if sea[k] != 0 {
            continue;
        }
        // v3: water that reaches a land edge leaves the map (user, 7 Dec)
        let (ie, je) = (k % n, k / n);
        if w.version >= 3 && (ie == 0 || je == 0 || ie == n - 1 || je == n - 1) {
            done[k] = true;
            down[k] = -1;
            continue;
        }
        let mut d = i64::from(to[k]);
        // two diagonal flows must not cross in the middle of a 2 × 2 block (water cannot cross
        // water): if the other diagonal is taken, drain to the best other lower neighbour
        let crosses = |k: usize, d: i64, down: &[i32]| -> bool {
            if d < 0 {
                return false;
            }
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            let (i2, j2) = ((d as usize % n) as i64, (d as usize / n) as i64);
            if (i2 - i).abs() != 1 || (j2 - j).abs() != 1 {
                return false;
            }
            let a = (j * n as i64 + i2) as usize; // same row, other column
            let b = (j2 * n as i64 + i) as usize; // other row, same column
            down[a] == b as i32 || down[b] == a as i32
        };
        if crosses(k, d, &down) {
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            let mut best = (0.0, -1i64);
            for (di, dj) in v2::NEIGH {
                let (i2, j2) = (i + di, j + dj);
                if i2 < 0 || j2 < 0 || i2 >= n as i64 || j2 >= n as i64 {
                    continue;
                }
                let k2 = j2 * n as i64 + i2;
                let drop = f64::from(fz[k]) - f64::from(fz[k2 as usize]);
                let slope = drop / (if di != 0 && dj != 0 { 1.414 } else { 1.0 });
                if drop > 0.0 && slope > best.0 && !crosses(k, k2, &down) {
                    best = (slope, k2);
                }
            }
            if best.1 >= 0 {
                d = best.1;
            } else {
                // no other way down: the other diagonal's upper cell drains to this cell's
                // receiver instead (one step along its column or row, downhill since that cell
                // is above this one), and its water moves with it
                let du = d as usize;
                let (i, j) = ((k % n) as i64, (k / n) as i64);
                let (i2, j2) = ((du % n) as i64, (du / n) as i64);
                let a = (j * n as i64 + i2) as usize;
                let b = (j2 * n as i64 + i) as usize;
                let (up, lo) = if down[a] == b as i32 { (a, b) } else { (b, a) };
                if fz[up] > fz[du] {
                    let (wa, wq) = (area[up], q[up]);
                    let mut c = lo;
                    loop {
                        area[c] -= wa;
                        q[c] -= wq;
                        if !done[c] || down[c] < 0 {
                            break;
                        }
                        c = down[c] as usize;
                    }
                    down[up] = d as i32;
                    area[du] += wa;
                    q[du] += wq;
                }
            }
        }
        done[k] = true;
        down[k] = d as i32;
        if d >= 0 {
            let d = d as usize;
            area[d] += area[k];
            q[d] += q[k];
        }
    }
    // through rivers (v3, user 7 Dec): their water comes in at the entry and runs down the course
    for &(start0, ain, qin) in &inflow {
        // the entry again, on the final drainage
        let start = entry(&e, &sea, n, gk, sd, start0, Some(&down), None);
        let mut c = start;
        let mut steps = 0usize;
        for _ in 0..nn {
            steps += 1;
            if sea[c] != 0 {
                break;
            }
            q[c] += qin as f32;
            area[c] += ain as f32;
            if down[c] < 0 {
                break;
            }
            c = down[c] as usize;
        }
        if std::env::var("THROUGH_DBG").is_ok() && qin > 150.0 {
            eprintln!(
                "through river: enters at {:.1} {:.1} km, {:.0} m wide, course {:.1} km, ends {}",
                (start % n) as f64 * gk,
                (start / n) as f64 * gk,
                channel_width(qin),
                steps as f64 * gk,
                if sea[c] != 0 {
                    "in the sea"
                } else {
                    "at the edge"
                }
            );
        }
    }
    // flow all year: discharge over what a stream needs to run all year (prototype: 0.15, or 1
    // on limestone, + 1.6 × dryness; `perm_need`). Flow only grows downstream (user, 4 Dec): no bed losses,
    // and a stream that runs all year never turns intermittent further down.
    let mut flow: Vec<f32> = (0..nn)
        .map(|k| {
            (f64::from(q[k])
                / perm_need(
                    lith[k],
                    f64::from(p_eff[k]),
                    f64::from(t[k]),
                    dry_year(w.version, warm[k]),
                )) as f32
        })
        .collect();
    for &k in &order {
        let k = k as usize;
        let d = down[k];
        if sea[k] == 0 && d >= 0 {
            let d = d as usize;
            flow[d] = flow[d].max(carried(flow[k], q[d], p_eff[d], gk));
        }
    }
    let lake_soft: Vec<f32> = {
        let w =
            |i: usize, j: usize| f32::from(u8::from(lake[j.min(n - 1) * n + i.min(n - 1)] != 0));
        (0..nn)
            .map(|k| {
                let (i, j) = (k % n, k / n);
                let mut s = 0.0;
                for (dj, wj) in [(-1i64, 1.0f32), (0, 2.0), (1, 1.0)] {
                    for (di, wi) in [(-1i64, 1.0f32), (0, 2.0), (1, 1.0)] {
                        let (a, b) = (
                            (i as i64 + di).max(0) as usize,
                            (j as i64 + dj).max(0) as usize,
                        );
                        s += wi * wj * w(a, b);
                    }
                }
                s / 16.0
            })
            .collect()
    };
    let pan_sway: Vec<f32> = {
        let at = |i: i64, j: i64| {
            let c = |v: i64| v.clamp(0, n as i64 - 1) as usize;
            c(j) * n + c(i)
        };
        let raw: Vec<f32> = (0..nn)
            .map(|k| {
                let (i, j) = ((k % n) as i64, (k / n) as i64);
                let near =
                    (-4i64..=4).any(|dj| (-4i64..=4).any(|di| lake_dry[at(i + di, j + dj)] != 0));
                if !near {
                    return 0.0;
                }
                let d = |a: usize, b: usize| f64::from(e[a] - e[b]) / (6.0 * gk);
                let s = d(at(i + 3, j), at(i - 3, j)).hypot(d(at(i, j + 3), at(i, j - 3)));
                // (open flat country only: where the ground within 700 m ranges over 15 to 40 m,
                // a swaying shore let a canyon cut a step through the pan)
                let (mut lo, mut hi) = (f32::MAX, f32::MIN);
                for dj in -7..=7 {
                    for di in -7..=7 {
                        let v = e[at(i + di, j + dj)];
                        (lo, hi) = (lo.min(v), hi.max(v));
                    }
                }
                let open = smoothc(0.04, 0.015, f64::from(hi - lo));
                (open * 0.002 / (s + 0.01)) as f32
            })
            .collect();
        (0..nn)
            .map(|k| {
                let (i, j) = ((k % n) as i64, (k / n) as i64);
                let mut s = 0.0;
                for dj in -2..=2 {
                    for di in -2..=2 {
                        s += raw[at(i + di, j + dj)];
                    }
                }
                s / 25.0
            })
            .collect()
    };
    tm.tick("drainage and flow");
    // lava flows of the young vents, traced on the final surface
    let flows = super::volcano::flows(
        &vents,
        size_km,
        sd,
        |x, y| cubic(&e, n, x / gk - 0.5, y / gk - 0.5),
        |x, y| {
            let (i, j) = ((x / gk) as usize, (y / gk) as usize);
            sea[j.min(n - 1) * n + i.min(n - 1)] != 0
        },
    );
    // the geology model: bedrock shares, deposits, base level (user, 6 Dec)
    let geo = super::geology::Geology::build(
        n, gk, &e, &sea, &lith, &lake, &relief3, &ice, &down, &area, &q, &vents,
    );
    tm.tick("lava, geology");
    let (apron, crests) = foot.map_or_else(Default::default, |f| (f.apron, f.crests));
    let mut g = Global {
        geo,
        units: super::units::Units::default(),
        fronts: super::fronts::Fronts::default(),
        volc: super::volcano::Volc::new(vents, flows),
        n,
        m: gk * 1000.0,
        e,
        sea,
        lith,
        lake,
        p,
        p_eff,
        p_snow,
        warm,
        version: w.version,
        t,
        t_at,
        relief: relief3,
        ice,
        down,
        area,
        q,
        flow,
        lake_soft,
        lake_dry,
        pan_sway,
        lake_level,
        age,
        fab_c,
        fab_s,
        tex_none,
        tex_bal,
        tex_amp,
        vrav,
        fold_k: folds.k,
        fold_hb: folds.hb,
        fold_t: folds.t,
        fold_c: folds.c,
        apron,
        crests,
        flat: folds.flat,
        front: folds.front,
        glac,
    };
    g.units = super::units::build(&g, sd);
    g.fronts = super::fronts::build(&g, sd);
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::{biomes, world};

    fn small() -> (Global, f64) {
        let code = "G2_S30_R3_T6_P1100_C1_W2_Acollision_D0.6_Y0.5";
        let ws = world::WorldSettings::parse(code).unwrap();
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        (
            build(&w, ws.size_km, ws.seed * 101.0, Fabric::Strike),
            ws.size_km,
        )
    }

    #[test]
    fn contour_fabric_keeps_the_invariants() {
        let code = "G2_S30_R3_T6_P1100_C1_W2_Acollision_D0.6_Y0.5";
        let ws = world::WorldSettings::parse(code).unwrap();
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let g = build(&w, ws.size_km, ws.seed * 101.0, Fabric::Contour);
        let fz = priority_flood(&g.e, &g.sea, g.n);
        for k in 0..g.n * g.n {
            let d = g.down[k];
            if d >= 0 {
                assert!(fz[d as usize] < fz[k], "{code}: cell {k} drains uphill");
            }
        }
    }

    #[test]
    fn water_runs_downhill_and_lakes_are_flat() {
        let (g, _) = small();
        let fz = priority_flood(&g.e, &g.sea, g.n);
        for k in 0..g.n * g.n {
            let d = g.down[k];
            if d >= 0 {
                assert!(
                    fz[d as usize] < fz[k],
                    "cell {k} drains uphill on the filled surface"
                );
                assert!(
                    g.e[d as usize] <= g.e[k] + 1e-4,
                    "cell {k} drains to higher ground: {} -> {}",
                    g.e[k],
                    g.e[d as usize]
                );
            }
            if g.lake[k] != 0 {
                assert!(
                    (g.e[k] - fz[k]).abs() < 1e-3,
                    "lake cell {k} is not at the water level"
                );
            }
        }
    }

    #[test]
    fn same_code_same_pass() {
        let (a, _) = small();
        let (b, _) = small();
        assert!(a.e == b.e && a.down == b.down && a.lake == b.lake);
    }

    #[test]
    fn widths_follow_the_design_table() {
        assert!((channel_width(44.5) - 10.7).abs() < 0.2); // 100 km² at 445 mm
        assert_eq!(river_class(channel_width(4000.0), 9000.0), 3);
        assert_eq!(river_class(3.0, 0.5), 0);
    }
}

#[cfg(test)]
mod desert_tests {
    use super::*;

    /// A stream from wetter country keeps its flow outside deserts (user, 4 Dec); in one, a
    /// small stream dries up within about 25 km and a big river crosses it (user, 17 Dec).
    #[test]
    fn only_big_rivers_cross_a_desert() {
        let after =
            |q: f32, p: f32, km: usize| (0..km * 10).fold(10.0, |f, _| carried(f, q, p, 0.1));
        assert_eq!(after(5.0, 250.0, 100), 10.0);
        assert!(
            after(17.0, 120.0, 25) < 1.0,
            "a 7 m stream crosses the desert"
        );
        assert!(
            after(500.0, 120.0, 60) > 1.0,
            "a 36 m river dries up in the desert"
        );
    }
}
