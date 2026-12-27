//! Steps of generator v2 that v1 (the Atlas port) does not have, in the order v2 runs them
//! (see docs/design/worldgen_architecture.md):
//!
//! 1. `geology`: the rock map, from the tectonic structures, before any erosion.
//! 2. `moisture_row`: rain carried by the west wind (first pass for erosion, final pass after).
//! 3. `erode`: rivers cut by water × rain × rock softness, flow directions spread so valleys
//!    branch instead of running in parallel 45° gullies; old ranges wear rounder.
//! 4. `glaciate`: ice of the last cold age reshapes high valleys: U-shaped troughs, cirques,
//!    overdeepened basins that hold lakes.
//! 5. `carve_hollows`: rift lakes, foreland ponds.
//! 6. `find_lakes`: water fills the hollows that remain; closed basins in dry climates are salt.
//! 7. `grain`: the direction ridges run at each place, for the detail maps.
//!
//! Every function here is deterministic: noise only, or the stream it is given.

use super::detail::{par_each, par_fill};
use super::js::{Stream, atan2, cos, exp, pow, round, sin, smoothc, sqrt};
use super::noise::{fbm, h2};
use super::world::{Setting, priority_flood};

/// Rock codes, shared with v1: what the biomes and the map read.
pub const CRYSTALLINE: u8 = 0;
pub const LIMESTONE: u8 = 1;
pub const SOFT: u8 = 2;
pub const VOLCANIC: u8 = 3;

/// How fast a rock wears away, relative to an average rock (1).
pub fn erodibility(rock: u8) -> f64 {
    match rock {
        CRYSTALLINE => 0.55,
        LIMESTONE => 0.8,
        SOFT => 1.7,
        _ => 1.0,
    }
}

/// What the geology is built from, per cell (all grids N × N).
pub struct Structures<'a> {
    /// Strength of mountain structures (massifs and belts), 0 to about 1.2.
    pub core: &'a [f32],
    /// Age of the structure that dominates the cell: 0 young, 1 old.
    pub age: &'a [f32],
    /// Ground that sank: foreland basin, rift floor, back of a subduction range (0..1).
    pub sink: &'a [f32],
    /// Plateau (0..1).
    pub plateau: &'a [f32],
    /// Fold belt (0..1).
    pub fold: &'a [f32],
    /// Volcano cover (> 0 on a volcano).
    pub volcano: &'a [f32],
}

/// The rock map. Structures decide first: deep roots of ranges are crystalline (old ranges show
/// them widely, young ones keep their sedimentary flanks), sunken ground is soft fill, plateaus
/// are tabular beds (volcanic behind a subduction range), fold belts are limestone, volcanoes
/// volcanic. Elsewhere the cover is a set of ragged provinces drawn from `rng`.
#[allow(clippy::too_many_arguments)]
pub fn geology(
    st: &Structures,
    n: usize,
    kmpp: f64,
    s: f64,
    sd: f64,
    cell_setting: &dyn Fn(usize) -> Setting,
    dv: f64,
    rng: &mut Stream,
    sw: f64,
) -> Vec<u8> {
    // the rock a cover province of draw u takes under a setting (G6: the setting of the cell,
    // so a shield beside a belt shows its own rocks; before G6 one setting for the map)
    let rock_of = |u: f64, setting: Setting| {
        let weights = if setting == Setting::Stable {
            [0.45, 0.3, 0.25] // an old shield: much granite and gneiss at the surface
        } else {
            [0.2, 0.4, 0.4]
        };
        if u < weights[0] {
            CRYSTALLINE
        } else if u < weights[0] + weights[1] {
            LIMESTONE
        } else {
            SOFT
        }
    };
    let n_p = round((2.0 + 4.0 * dv) * pow(s / 100.0, 0.55)).max(2.0) as usize;
    let mut prov = Vec::with_capacity(n_p);
    for _ in 0..n_p {
        let px = rng.next() * s;
        let py = rng.next() * s;
        let u = rng.next();
        prov.push((px, py, u));
    }
    let mut lith = vec![SOFT; n * n];
    for k in 0..n * n {
        let x = ((k % n) as f64 + 0.5) * kmpp;
        let y = ((k / n) as f64 + 0.5) * kmpp;
        let (f1, f2) = (0.3 * sw, 0.07 * sw);
        let wx = x
            + 0.15 * sw * (fbm(x / f1, y / f1, sd + 70.0, 3) - 0.5)
            + 0.3 * sw * (fbm(x / f2, y / f2, sd + 72.0, 3) - 0.5);
        let wy = y
            + 0.15 * sw * (fbm(x / f1 + 5.0, y / f1, sd + 71.0, 3) - 0.5)
            + 0.3 * sw * (fbm(x / f2 + 9.0, y / f2, sd + 73.0, 3) - 0.5);
        let mut best = (f64::MAX, 0.0);
        for &(px, py, u) in &prov {
            let d = (wx - px) * (wx - px) + (wy - py) * (wy - py);
            if d < best.0 {
                best = (d, u);
            }
        }
        let setting = cell_setting(k);
        let cover = rock_of(best.1, setting);
        let core = f64::from(st.core[k]);
        let age = f64::from(st.age[k]);
        let rag = 0.15 * (fbm(x / 6.0, y / 6.0, sd + 74.0, 2) - 0.5);
        lith[k] = if core * (0.6 + 0.8 * age) + rag > 0.55 {
            CRYSTALLINE
        } else if f64::from(st.sink[k]) + rag > 0.4 {
            SOFT
        } else if f64::from(st.plateau[k]) + rag > 0.5 {
            match (setting, cover) {
                (Setting::Subduction, _) => VOLCANIC,
                (_, SOFT) => SOFT,
                _ => LIMESTONE,
            }
        } else {
            cover
        };
        if st.fold[k] > 0.35 {
            lith[k] = LIMESTONE;
        }
        if st.volcano[k] > 0.0 {
            lith[k] = VOLCANIC;
        }
    }
    lith
}

/// Rain factor along one row, wind from the west (index 0). 1 on flat land far from any range;
/// more on windward slopes; less behind ranges, for longer behind higher ones.
/// `e` heights in km, `sea` true for sea cells, `kmpp` km per cell.
pub fn moisture_row(e: &[f64], sea: &[bool], kmpp: f64) -> Vec<f64> {
    moisture_row_from(e, sea, kmpp, 1.0)
}

/// `moisture_row` for air that enters carrying `q0` of a full load of moisture.
pub fn moisture_row_from(e: &[f64], sea: &[bool], kmpp: f64, q0: f64) -> Vec<f64> {
    let rec_land = 1.0 - exp(-kmpp / 150.0);
    let rec_sea = 1.0 - exp(-kmpp / 40.0);
    let mut out = vec![0.0; e.len()];
    let mut q = q0; // moisture the air carries, 1 = full
    let mut air = e.first().map_or(0.0, |v| v.max(0.0)); // height the air was lifted to
    let mut prev = air;
    for i in 0..e.len() {
        let e2 = e[i].max(0.0);
        if e2 > air {
            q *= exp(-0.38 * (e2 - air)); // rising air rains out
            air = e2;
        } else {
            air = e2.max(air - 0.012 * kmpp); // the air settles slowly behind a crest
        }
        let windward = (1.0 + 4.0 * ((e2 - prev) / kmpp).max(0.0)).min(2.5);
        out[i] = q * windward / (1.0 + 0.7 * (air - e2));
        q += (1.0 - q) * if sea[i] { rec_sea } else { rec_land };
        prev = e2;
    }
    out
}

/// Rain factor over the whole grid: `moisture_row` on every row, smoothed across rows (about
/// 8 km) so the wind's single direction leaves no streaks.
pub fn moisture(e: &[f32], sea: &[u8], n: usize, kmpp: f64) -> Vec<f64> {
    moisture_q(e, sea, n, kmpp, 1.0)
}

/// `moisture` for air that comes in over land carrying `q0_land` of a full load (over sea, a
/// full load; generator v4, where the west edge may be land: 0.85, as the rain fronts).
pub fn moisture_q(e: &[f32], sea: &[u8], n: usize, kmpp: f64, q0_land: f64) -> Vec<f64> {
    moisture_qv(e, sea, n, kmpp, q0_land, None)
}

/// `moisture_q`, with the generator v5 air (`Rain5`) when given.
pub fn moisture_qv(
    e: &[f32],
    sea: &[u8],
    n: usize,
    kmpp: f64,
    q0_land: f64,
    r5: Option<&Rain5>,
) -> Vec<f64> {
    let mut raw = vec![0f64; n * n];
    let rows: Vec<Vec<f64>> = (0..n)
        .map(|j| (0..n).map(|i| f64::from(e[j * n + i])).collect())
        .collect();
    let wets: Vec<Vec<bool>> = (0..n)
        .map(|j| (0..n).map(|i| sea[j * n + i] != 0).collect())
        .collect();
    let lines = march_lines(&rows, &wets, kmpp, q0_land, r5);
    for (j, line) in lines.iter().enumerate() {
        raw[j * n..(j + 1) * n].copy_from_slice(line);
    }
    let rad = ((4.0 / kmpp).round() as usize).max(1);
    let out = blur_axis(&raw, n, rad, false);
    blur_axis(&out, n, rad, false)
}

/// Rain factor over the grid for air blowing towards (ax, ay) (a unit vector; x east, y south),
/// and how far along its way across the map each cell lies (0 at the edge it comes in by, 1 at
/// the far edge). The air is followed along lines in its own direction, on a grid turned with
/// it, as `moisture` does along the rows for the west wind; beyond the map the land and sea of
/// the edge go on. Air that comes in over land carries `q0_land` of a full load, over sea a
/// full load. Smoothed across its lines as `moisture` (about 8 km).
pub fn moisture_dir(
    e: &[f32],
    sea: &[u8],
    n: usize,
    kmpp: f64,
    ax: f64,
    ay: f64,
    q0_land: f64,
) -> (Vec<f64>, Vec<f64>) {
    moisture_dirv(e, sea, n, kmpp, ax, ay, q0_land, None)
}

/// `moisture_dir`, with the generator v5 air (`Rain5`) when given.
#[allow(clippy::too_many_arguments)]
pub fn moisture_dirv(
    e: &[f32],
    sea: &[u8],
    n: usize,
    kmpp: f64,
    ax: f64,
    ay: f64,
    q0_land: f64,
    r5: Option<&Rain5>,
) -> (Vec<f64>, Vec<f64>) {
    let side = n as f64 * kmpp;
    let corners = [(0.0, 0.0), (side, 0.0), (0.0, side), (side, side)];
    let along = |x: f64, y: f64| x * ax + y * ay;
    let across = |x: f64, y: f64| -x * ay + y * ax;
    let range = |f: &dyn Fn(f64, f64) -> f64| {
        corners
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &(x, y)| {
                (lo.min(f(x, y)), hi.max(f(x, y)))
            })
    };
    let (a0, a1) = range(&along);
    let (c0, c1) = range(&across);
    // (samples at the middle of the turned cells, as the grid's own cells)
    let na = (((a1 - a0) / kmpp).ceil() as usize).max(2);
    let nc = (((c1 - c0) / kmpp).ceil() as usize).max(2);
    let cell = |x: f64, y: f64| {
        (
            (x / kmpp - 0.5).clamp(0.0, n as f64 - 1.0),
            (y / kmpp - 0.5).clamp(0.0, n as f64 - 1.0),
        )
    };
    let bil = |v: &dyn Fn(usize) -> f64, fx: f64, fy: f64| {
        let (i, j) = ((fx as usize).min(n - 2), (fy as usize).min(n - 2));
        let (u, w) = (fx - i as f64, fy - j as f64);
        (v(j * n + i) * (1.0 - u) + v(j * n + i + 1) * u) * (1.0 - w)
            + (v((j + 1) * n + i) * (1.0 - u) + v((j + 1) * n + i + 1) * u) * w
    };
    let mut raw = vec![0.0f64; na * nc];
    let (mut rows, mut wets) = (Vec::with_capacity(nc), Vec::with_capacity(nc));
    for j in 0..nc {
        let cc = c0 + (j as f64 + 0.5) * kmpp;
        let (mut row, mut wet) = (vec![0.0f64; na], vec![false; na]);
        for i in 0..na {
            let aa = a0 + (i as f64 + 0.5) * kmpp;
            let (x, y) = (aa * ax - cc * ay, aa * ay + cc * ax);
            let (fx, fy) = cell(x, y);
            row[i] = bil(&|k| f64::from(e[k]), fx, fy);
            wet[i] = sea[(fy.round() as usize) * n + fx.round() as usize] != 0;
        }
        rows.push(row);
        wets.push(wet);
    }
    let lines = march_lines(&rows, &wets, kmpp, q0_land, r5);
    for (j, line) in lines.iter().enumerate() {
        raw[j * na..(j + 1) * na].copy_from_slice(line);
    }
    // smoothed across the lines (two box passes of about 4 km)
    let rad = ((4.0 / kmpp).round() as usize).max(1);
    for _ in 0..2 {
        let src = raw.clone();
        for i in 0..na {
            for j in 0..nc {
                let (lo, hi) = (j.saturating_sub(rad), (j + rad).min(nc - 1));
                let sum: f64 = (lo..=hi).map(|t| src[t * na + i]).sum();
                raw[j * na + i] = sum / (hi - lo + 1) as f64;
            }
        }
    }
    let (mut m, mut u) = (vec![0.0f64; n * n], vec![0.0f64; n * n]);
    for k in 0..n * n {
        let (x, y) = (((k % n) as f64 + 0.5) * kmpp, ((k / n) as f64 + 0.5) * kmpp);
        let ta = ((along(x, y) - a0) / kmpp - 0.5).clamp(0.0, na as f64 - 1.0);
        let tc = ((across(x, y) - c0) / kmpp - 0.5).clamp(0.0, nc as f64 - 1.0);
        let (i, j) = ((ta as usize).min(na - 2), (tc as usize).min(nc - 2));
        let (p, q) = (ta - i as f64, tc - j as f64);
        let r = |i: usize, j: usize| raw[j * na + i];
        m[k] = (r(i, j) * (1.0 - p) + r(i + 1, j) * p) * (1.0 - q)
            + (r(i, j + 1) * (1.0 - p) + r(i + 1, j + 1) * p) * q;
        u[k] = (along(x, y) - a0) / (a1 - a0);
    }
    (m, u)
}

/// Generator v5 rain (user, 20 Dec; values Proposed). The air the wind carries has two
/// layers: a moist low layer (about two thirds of the water) and a drier upper one that only
/// high ground lifts. Each layer holds at most what air at its height can hold, so a plateau
/// stays dry however far the air has come; the low layer travels a little short of full, so
/// it rains only once lifted some way (the cloud base), which puts the wettest band part way
/// up a windward slope with drier summits above. The air goes partly around lone peaks and
/// through gaps: it is lifted by a low reading of the ground across its way, not by the peak.
/// Cheap (two numbers per column of air), so the live weather can run it too.
#[derive(Clone, Copy, Debug)]
pub struct Rain5 {
    /// Heights scale with the climate: the wettest band sits highest in temperate worlds
    /// (about 2 to 2.5 km), lower in the tropics (about 1.5 km) and in cold worlds.
    pub tf: f64,
    /// The world seed, for the slow bends of the lines of air.
    pub sd: f64,
    /// Lines of air mix sideways as they go (user, 20 Dec): their water spreads across the
    /// wind, and the lines bend slowly, so a rain shadow frays and fans out downwind instead of
    /// ending in a straight edge. Off only in the unit tests that follow single lines.
    pub mix: bool,
}

impl Rain5 {
    /// Share of the water in the low layer.
    const LOW: f64 = 0.65;
    /// Loss of what the low layer can hold, per km of lift (scaled by `tf`).
    const K_LOW: f64 = 0.35;
    /// The upper layer's floor, km (scaled), and its loss per km above it.
    const H_HIGH: f64 = 1.8;
    const K_HIGH: f64 = 0.38;
    /// How full the low layer travels (below 1: it rains once lifted about 0.65 km).
    const RH: f64 = 0.75;
    /// Rain from the water a slope strips out of the air, for a full climb.
    const ORO: f64 = 40.0;
    /// Most extra rain a windward slope gets (× normal).
    const ORO_MAX: f64 = 2.0;
    /// Across the wind, how far the air looks for a way around (km), and the low reading's rank.
    const AROUND_KM: f64 = 6.0;
    const AROUND_RANK: f64 = 0.3;
    /// How much of the lift follows that low reading rather than the ground itself.
    const AROUND: f64 = 0.5;
    /// Sideways spread of the air's water (km): after d km of travel it has spread over about
    /// sqrt(2 × MIX_KM × d), some 8 km after 60 km.
    const MIX_KM: f64 = 0.5;
    /// The slow bends of the lines of air: their sideways swing (km) and its length scale (km).
    const BEND_KM: f64 = 8.0;
    const BEND_LEN: f64 = 30.0;

    /// The v5 air for a world of sea-level mean temperature `t0` (°C).
    pub fn new(t0: f64, sd: f64) -> Self {
        Rain5 {
            tf: (1.25 - 0.03 * (t0 - 10.0).abs()).clamp(0.7, 1.25),
            sd,
            mix: true,
        }
    }

    /// What the low layer can hold at height `a` (km), 1 at sea level.
    fn cap_low(&self, a: f64) -> f64 {
        exp(-Self::K_LOW * a.max(0.0) / self.tf)
    }

    /// What the upper layer can hold at height `a` (km).
    fn cap_high(&self, a: f64) -> f64 {
        exp(-Self::K_HIGH * (a.max(0.0) / self.tf - Self::H_HIGH).max(0.0))
    }
}

/// Rain factor along every line of air (`rows`, heights in km, in the wind's order), the
/// generator v2 air (`moisture_row_from`) without `r5`, the v5 air with it.
fn march_lines(
    rows: &[Vec<f64>],
    wets: &[Vec<bool>],
    kmpp: f64,
    q0_land: f64,
    r5: Option<&Rain5>,
) -> Vec<Vec<f64>> {
    let q0 = |w: &[bool]| if w[0] { 1.0 } else { q0_land };
    match r5 {
        None => rows
            .iter()
            .zip(wets)
            .map(|(row, wet)| moisture_row_from(row, wet, kmpp, q0(wet)))
            .collect(),
        Some(r5) => {
            let (nc, na) = (rows.len(), rows.first().map_or(0, Vec::len));
            // where each line of air runs: line j at step i lies `bend` lines aside (a slow
            // swing, the same for neighbouring lines, so the lines do not cross)
            let bend = |i: usize, j: f64| -> f64 {
                if !r5.mix {
                    return 0.0;
                }
                let (a, c) = (i as f64 * kmpp, j * kmpp);
                let f = fbm(a / Rain5::BEND_LEN, c / Rain5::BEND_LEN, r5.sd + 3573.0, 3);
                Rain5::BEND_KM * 2.0 * (f - 0.5) / kmpp
            };
            let at = |v: &[Vec<f64>], i: usize, y: f64| -> f64 {
                let y = y.clamp(0.0, (nc - 1) as f64);
                let j = (y as usize).min(nc.saturating_sub(2));
                let t = (y - j as f64).min(1.0);
                if nc < 2 {
                    v[0][i]
                } else {
                    v[j][i] * (1.0 - t) + v[j + 1][i] * t
                }
            };
            let (mut br, mut bw) = (vec![vec![0.0; na]; nc], vec![vec![false; na]; nc]);
            for j in 0..nc {
                for i in 0..na {
                    let y = j as f64 + bend(i, j as f64);
                    br[j][i] = at(rows, i, y);
                    let jn = (y.round().max(0.0) as usize).min(nc - 1);
                    bw[j][i] = wets[jn][i];
                }
            }
            let lift = lift_ground(&br, kmpp);
            let q0s: Vec<f64> = bw.iter().map(|w| q0(w)).collect();
            let res = march_v5(&br, &lift, &bw, kmpp, &q0s, r5);
            if !r5.mix {
                return res;
            }
            // back on the straight lines: line j at step i reads the bent line that passes there
            (0..nc)
                .map(|j| {
                    (0..na)
                        .map(|i| at(&res, i, j as f64 - bend(i, j as f64)))
                        .collect()
                })
                .collect()
        }
    }
}

/// The ground the air is lifted by (v5): half the ground itself, half a low reading of it
/// across the wind (the 30th rank within about 6 km on each side), so the air slips round a
/// lone peak and through a gap and is lifted in full only by a long range.
fn lift_ground(rows: &[Vec<f64>], kmpp: f64) -> Vec<Vec<f64>> {
    let nc = rows.len();
    let rad = ((Rain5::AROUND_KM / kmpp).round() as usize).max(1);
    let mut out = Vec::with_capacity(nc);
    let mut win: Vec<f64> = Vec::with_capacity(2 * rad + 1);
    for j in 0..nc {
        let (lo, hi) = (j.saturating_sub(rad), (j + rad).min(nc - 1));
        let na = rows[j].len();
        let mut line = vec![0.0; na];
        for (i, v) in line.iter_mut().enumerate() {
            win.clear();
            win.extend((lo..=hi).map(|t| rows[t][i].max(0.0)));
            win.sort_by(f64::total_cmp);
            let low = win[((win.len() - 1) as f64 * Rain5::AROUND_RANK).round() as usize];
            let here = rows[j][i].max(0.0);
            *v = here + Rain5::AROUND * (low - here);
        }
        out.push(line);
    }
    out
}

/// Rain factor along one line of air, generator v5 (`Rain5`): 1 on flat land at sea level
/// far from any range. `e` the ground (km), `lift` the ground the air is lifted by.
#[cfg(test)]
fn moisture_row_v5(
    e: &[f64],
    lift: &[f64],
    sea: &[bool],
    kmpp: f64,
    q0: f64,
    r5: &Rain5,
) -> Vec<f64> {
    let one = |v: &[f64]| vec![v.to_vec()];
    march_v5(&one(e), &one(lift), &[sea.to_vec()], kmpp, &[q0], r5)
        .pop()
        .unwrap_or_default()
}

/// Rain factor along all lines of air at once, generator v5 (`Rain5`), step by step down the
/// wind: 1 on flat land at sea level far from any range. `e` the ground (km), `lift` the ground
/// the air is lifted by, `q0` each line's load as it comes in. With `mix`, after each step the
/// water spreads a little to the neighbouring lines.
fn march_v5(
    e: &[Vec<f64>],
    lift: &[Vec<f64>],
    sea: &[Vec<bool>],
    kmpp: f64,
    q0: &[f64],
    r5: &Rain5,
) -> Vec<Vec<f64>> {
    let (land_l, sea_l) = (1.0 - exp(-kmpp / 150.0), 1.0 - exp(-kmpp / 40.0));
    let (land_h, sea_h) = (1.0 - exp(-kmpp / 400.0), 1.0 - exp(-kmpp / 150.0));
    let nc = e.len();
    let na = e.first().map_or(0, Vec::len);
    let mut out = vec![vec![0.0; na]; nc];
    // the water each layer carries, as a share of what it holds at sea level (the low layer
    // travels at most `RH` full)
    let mut ql: Vec<f64> = q0.iter().map(|q| q * Rain5::RH).collect();
    let mut qh: Vec<f64> = q0.to_vec();
    let mut air: Vec<f64> = lift
        .iter()
        .map(|l| l.first().map_or(0.0, |v| v.max(0.0)))
        .collect();
    // sideways spread per step, in lines² (a few gentle passes of a three-line mix)
    let var = 2.0 * Rain5::MIX_KM / kmpp;
    let passes = if r5.mix && nc > 1 {
        (var / 0.5).ceil() as usize
    } else {
        0
    };
    let w = if passes > 0 {
        var / (2.0 * passes as f64)
    } else {
        0.0
    };
    let mut tmp = vec![0.0; nc];
    for i in 0..na {
        for j in 0..nc {
            let (g, e2) = (lift[j][i].max(0.0), e[j][i].max(0.0));
            if g > air[j] {
                air[j] = g;
            } else {
                air[j] = g.max(air[j] - 0.012 * kmpp); // the air settles slowly behind a crest
            }
            // lifted air sheds what it can no longer hold
            let (cl, ch) = (r5.cap_low(air[j]), r5.cap_high(air[j]));
            let strip =
                Rain5::LOW * (ql[j] - cl).max(0.0) + (1.0 - Rain5::LOW) * (qh[j] - ch).max(0.0);
            ql[j] = ql[j].min(cl);
            qh[j] = qh[j].min(ch);
            let held = Rain5::LOW * ql[j] / Rain5::RH + (1.0 - Rain5::LOW) * qh[j];
            let oro = (Rain5::ORO * strip / kmpp).min(Rain5::ORO_MAX);
            out[j][i] = held / (1.0 + 0.7 * (air[j] - e2).max(0.0)) + oro;
            // the air takes water back, fast over sea, slowly over land, up to what it holds
            let (tl, th) = (Rain5::RH * r5.cap_low(g), r5.cap_high(g));
            let (rl, rh) = if sea[j][i] {
                (sea_l, sea_h)
            } else {
                (land_l, land_h)
            };
            if ql[j] < tl {
                ql[j] += (tl - ql[j]) * rl;
            }
            if qh[j] < th {
                qh[j] += (th - qh[j]) * rh;
            }
        }
        // the lines mix sideways (their water and how high their air rides); a line never ends
        // up holding more than its own air can
        for _ in 0..passes {
            for q in [&mut ql, &mut qh, &mut air] {
                for j in 0..nc {
                    let (a, b) = (q[j.saturating_sub(1)], q[(j + 1).min(nc - 1)]);
                    tmp[j] = q[j] + w * (a + b - 2.0 * q[j]);
                }
                q.copy_from_slice(&tmp);
            }
        }
        if passes > 0 {
            for j in 0..nc {
                ql[j] = ql[j].min(r5.cap_low(air[j]));
                qh[j] = qh[j].min(r5.cap_high(air[j]));
            }
        }
    }
    out
}

/// The cells from the lowest to the highest, those of one height in their own order.
pub(super) fn upwards(h: &[f32]) -> Vec<u32> {
    ordered(h, false)
}

/// The cells from the highest to the lowest, those of one height in their own order.
pub(super) fn downwards(h: &[f32]) -> Vec<u32> {
    ordered(h, true)
}

fn ordered(h: &[f32], down: bool) -> Vec<u32> {
    // (a height as a number with the same order as `f32::total_cmp`, over its cell's)
    let mut v: Vec<u64> = par_fill(h.len(), |k| {
        let b = h[k].to_bits();
        let b = if b >> 31 == 1 { !b } else { b | (1 << 31) };
        u64::from(if down { !b } else { b }) << 32 | k as u64
    });
    v.sort_unstable();
    v.into_iter().map(|v| v as u32).collect()
}

/// `receiver` of every land cell, on all cores (the cell, or below 0 where none lies lower; -1 on
/// the sea).
pub(super) fn receivers(fz: &[f32], sea: &[u8], n: usize, kmpp: f64, sd: f64) -> Vec<i32> {
    par_fill(n * n, |k| {
        if sea[k] != 0 {
            return -1;
        }
        receiver(fz, n, k, kmpp, sd).0 as i32
    })
}

/// Large-scale erosion, v2. Like v1 (fill hollows, route water, cut by stream power, relax
/// slopes), with four changes: the water is the rain that falls (`rain`, relative, 1 = normal);
/// the cut is scaled by the rock's erodibility (`soft`); each cell drains to a downhill
/// neighbour chosen by slope with a fixed per-cell spread, so channels branch and meander
/// instead of running as parallel 45° gullies; old ground (`age`) relaxes more, so old ranges
/// come out rounded. Soft rock also wears down a little everywhere (basins sink, hard rock
/// stands out).
#[allow(clippy::too_many_arguments)]
pub fn erode(
    e: &mut [f32],
    sea: &[u8],
    n: usize,
    kmpp: f64,
    r: f64,
    rain: &[f64],
    soft: &[f64],
    age: &[f32],
    sd: f64,
    opts: &ErodeOpts<'_>,
    inflow: &[(usize, f64)],
    open_edges: bool,
) {
    let nn = n * n;
    let iters = opts.iters.unwrap_or(if n > 250 { 10 } else { 16 });
    let kc = 0.16 * (r / 3.0).clamp(0.4, 1.5) / sqrt(kmpp);
    let mut acc = vec![0f64; nn];
    let inner = |k: usize| {
        let (i, j) = (k % n, k / n);
        sea[k] == 0 && i != 0 && j != 0 && i != n - 1 && j != n - 1
    };
    for _ in 0..iters {
        let fz = priority_flood(e, sea, n);
        let order = upwards(&fz);
        // receivers (each cell on its own, on all cores)
        let to: Vec<(i64, f64)> = par_fill(nn, |k| {
            if inner(k) {
                receiver(&fz, n, k, kmpp, sd)
            } else {
                (-1, kmpp)
            }
        });
        // water: rain over each cell's area, added up from the top down
        for k in 0..nn {
            acc[k] = kmpp * kmpp * rain[k].max(0.05);
        }
        // rivers from beyond the map (generator v3) bring their water in at their entry
        for &(k, a) in inflow {
            acc[k] += a;
        }
        for &k in order.iter().rev() {
            let (k, d) = (k as usize, to[k as usize].0);
            if d >= 0 {
                acc[d as usize] += acc[k];
            }
        }
        // the height each channel wears down to (only where enough ground drains in for one)
        let worn: Vec<f64> = par_fill(nn, |k| {
            let (d, len) = to[k];
            if d < 0 || acc[k] < opts.min_area {
                return f64::NAN;
            }
            let h = f64::from(fz[k]);
            let fall = h - f64::from(fz[d as usize]);
            let slope = fall / len;
            let cut = (0.85 * fall).min(
                kc * sqrt(acc[k])
                    * slope
                    * soft[k]
                    * (0.6 + 0.8 * h2((k % n) as f64, (k / n) as f64, 77.0)),
            );
            h - cut
        });
        // cut, from the outlets upstream
        for &k in &order {
            let k = k as usize;
            let (d, len) = to[k];
            if d < 0 || acc[k] < opts.min_area {
                continue;
            }
            // a river keeps a gentle slope (at least 0.3 m a km): cutting never planes
            // lowlands flat, where drainage would only find straight 45° lines
            let floor = f64::from(e[d as usize]) + (0.0003 * len).max(1e-5);
            e[k] = floor.max(f64::from(e[k]).min(worn[k])) as f32;
        }
        // slopes relax (more on old ground and soft rock); soft rock wears down a little
        for step in 0..opts.diffuse_steps {
            let wear = if step == 0 { 1.0 } else { 0.0 };
            let e2 = e.to_vec();
            par_each(e, |k, e| {
                if !inner(k) {
                    return;
                }
                let a = f64::from(age[k]);
                let hold = opts.hold.map_or(1.0, |h| h[k]);
                let c = (0.06 * (1.0 + 1.5 * a) * (0.7 + 0.3 * soft[k])).min(0.2) * hold;
                let lap = f64::from(e2[k - 1])
                    + f64::from(e2[k + 1])
                    + f64::from(e2[k - n])
                    + f64::from(e2[k + n])
                    - 4.0 * f64::from(e2[k]);
                let ek = f64::from(e2[k]);
                *e =
                    (ek + c * lap - wear * hold * 0.003 * soft[k] * (1.0 + a) * ek.max(0.0)) as f32;
            });
        }
        // generator v3 (user, 7 Dec): the map's edge is not a rim. Each land edge cell goes
        // no higher than the ground inside it continued outward, so valleys run out of the map
        // instead of along a ridge left uneroded at the border
        if open_edges {
            for k in 0..nn {
                let (i, j) = (k % n, k / n);
                if sea[k] != 0 || !(i == 0 || j == 0 || i == n - 1 || j == n - 1) {
                    continue;
                }
                let step = |c: usize, s: usize| -> usize {
                    let (ci, cj) = (c % n, c / n);
                    let ni = if ci == 0 {
                        s
                    } else if ci == n - 1 {
                        n - 1 - s
                    } else {
                        ci
                    };
                    let nj = if cj == 0 {
                        s
                    } else if cj == n - 1 {
                        n - 1 - s
                    } else {
                        cj
                    };
                    nj * n + ni
                };
                let (a, b) = (f64::from(e[step(k, 1)]), f64::from(e[step(k, 2)]));
                let ext = (2.0 * a - b).max(0.001);
                e[k] = f64::from(e[k]).min(ext) as f32;
            }
        }
    }
}

/// Settings of `erode` for a scale. `WORLD` is the frozen world-sheet erosion (generator v2):
/// never change it.
pub struct ErodeOpts<'a> {
    /// Passes; None: 10 on large grids, 16 otherwise.
    pub iters: Option<usize>,
    /// Smallest water (rain-weighted drainage area, km²) that cuts a channel.
    pub min_area: f64,
    /// Slope-relaxing steps per pass.
    pub diffuse_steps: usize,
    /// Per cell, how much of the slope relaxing and the wearing down it takes (1 all, less
    /// for ground that holds its shape, such as a stratovolcano's cone); None: all everywhere.
    pub hold: Option<&'a [f64]>,
}

impl ErodeOpts<'static> {
    pub const WORLD: ErodeOpts<'static> = ErodeOpts {
        iters: None,
        min_area: 0.0,
        diffuse_steps: 1,
        hold: None,
    };
}

/// The downhill neighbour cell k drains to (-1 if none) and the distance to it, km. Chosen by
/// slope with a fixed per-cell spread, so water does not always take the single steepest
/// direction: on an even slope, streams wander and join instead of running as parallel
/// straight lines.
pub fn receiver(fz: &[f32], n: usize, k: usize, kmpp: f64, sd: f64) -> (i64, f64) {
    let (i, j) = ((k % n) as i64, (k / n) as i64);
    let (mut best, mut out) = (0.0, (-1i64, kmpp));
    for (d, (di, dj)) in NEIGH.iter().enumerate() {
        let (i2, j2) = (i + di, j + dj);
        if i2 < 0 || j2 < 0 || i2 >= n as i64 || j2 >= n as i64 {
            continue;
        }
        let k2 = (j2 * n as i64 + i2) as usize;
        let drop = f64::from(fz[k]) - f64::from(fz[k2]);
        if drop <= 0.0 {
            continue;
        }
        let len = if *di != 0 && *dj != 0 { 1.414 } else { 1.0 } * kmpp;
        let w = drop / len * (0.35 + h2(k as f64, d as f64, sd + 380.0));
        if w > best {
            best = w;
            out = (k2 as i64, len);
        }
    }
    out
}

pub(super) const NEIGH: [(i64, i64); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// Hollows that erosion does not make on its own: rift lakes along the trench floor
/// (`rift_lake` > 0.5) and ponds in a foreland basin. They are cut after erosion;
/// `find_lakes` then fills them. (Glacial basins: `glaciate`.)
#[allow(clippy::too_many_arguments)]
pub fn carve_hollows(
    e: &mut [f32],
    sea: &[u8],
    n: usize,
    kmpp: f64,
    sd: f64,
    rift_lake: &[f32],
    sink: &[f32],
    cell_setting: &dyn Fn(usize) -> Setting,
) {
    for k in 0..n * n {
        if sea[k] != 0 {
            continue;
        }
        let x = ((k % n) as f64 + 0.5) * kmpp;
        let y = ((k / n) as f64 + 0.5) * kmpp;
        let mut dig = 0.12 * smoothc(0.5, 0.8, f64::from(rift_lake[k]));
        if cell_setting(k) == Setting::Collision {
            let blob = smoothc(0.62, 0.75, fbm(x / 12.0, y / 12.0, sd + 371.0, 2));
            dig += 0.03 * smoothc(0.4, 0.7, f64::from(sink[k])) * blob;
        }
        e[k] = (f64::from(e[k]) - dig) as f32;
    }
}

/// How much the ice of the last cold age shaped each cell (0..1). Ice builds up where the cold
/// age was below freezing (7 °C colder than today), flows down the valleys and melts as it
/// reaches warmer ground. Where it ran, valleys get a U-shaped cross-section (flat floors,
/// steep walls), the heads become cirques, and the floors are dug into basins that later hold
/// lakes. Returns the ice grid (also used by the biomes and the detail maps later).
#[allow(clippy::too_many_arguments)]
pub fn glaciate(
    e: &mut [f32],
    sea: &[u8],
    n: usize,
    kmpp: f64,
    s: f64,
    sd: f64,
    t0: f64,
    lat: f64,
) -> Vec<f32> {
    let nn = n * n;
    let cell = kmpp * kmpp;
    let t_ice = |k: usize, ek: f64| {
        let y = ((k / n) as f64 + 0.5) * kmpp;
        t0 + lat * (y / s - 0.5) - 6.5 * ek.max(0.0) - 7.0
    };
    // ice flux down the valleys, km² of snowfield feeding each cell
    let fz = priority_flood(e, sea, n);
    let down = receivers(&fz, sea, n, kmpp, sd);
    let mut flux = vec![0f64; nn];
    for k in downwards(&fz) {
        let k = k as usize;
        if sea[k] != 0 {
            continue;
        }
        let t = t_ice(k, f64::from(e[k]));
        flux[k] += smoothc(-4.0, -8.0, t) * cell;
        flux[k] = (flux[k] - 0.25 * t.max(0.0) * cell).max(0.0); // melting
        if down[k] >= 0 {
            flux[down[k] as usize] += flux[k];
        }
    }
    // a glacier is wider than its centre line: spread over about 2 km
    let ice0: Vec<f64> = flux.iter().map(|&f| smoothc(0.0, 8.0, f)).collect();
    let rad = ((1.5 / kmpp).round() as usize).max(1);
    let spread = smooth(&ice0, n, rad);
    let ice: Vec<f64> = (0..nn)
        .map(|k| ice0[k].max((2.5 * spread[k]).min(1.0)))
        .collect();
    // U-shape: within about 3 km, height above the valley floor is reshaped from a V (linear)
    // to a U (parabola), as much as the ice was there
    let g: Vec<f64> = e.iter().map(|&v| f64::from(v)).collect();
    let wr = ((3.0 / kmpp).round() as usize).max(1);
    let floor = minmax_filter(&minmax_filter(&g, n, wr, true, false), n, wr, false, false);
    let top = minmax_filter(&minmax_filter(&g, n, wr, true, true), n, wr, false, true);
    for k in 0..nn {
        if sea[k] != 0 || ice[k] <= 0.0 {
            continue;
        }
        let x = ((k % n) as f64 + 0.5) * kmpp;
        let y = ((k / n) as f64 + 0.5) * kmpp;
        let (h, rel) = (g[k] - floor[k], top[k] - floor[k]);
        if rel < 0.05 {
            continue;
        }
        let u = h * h / rel;
        let mut ek = g[k] + ice[k] * 0.85 * (u - h);
        // the ice digs the floor into basins (some will hold lakes)
        let blob = smoothc(0.45, 0.65, fbm(x / 4.0, y / 4.0, sd + 370.0, 3));
        ek -= 0.06 * ice[k] * smoothc(0.25, 0.0, h / rel) * blob;
        e[k] = ek as f32;
    }
    ice.iter().map(|&v| v as f32).collect()
}

/// Minimum (or maximum, `max`) over `rad` cells each way, along rows or columns.
fn minmax_filter(g: &[f64], n: usize, rad: usize, along_rows: bool, max: bool) -> Vec<f64> {
    let mut out = vec![0.0; n * n];
    for line in 0..n {
        let idx = |t: usize| {
            if along_rows {
                line * n + t
            } else {
                t * n + line
            }
        };
        for t in 0..n {
            let (a, b) = (t.saturating_sub(rad), (t + rad).min(n - 1));
            let mut v = g[idx(a)];
            for u in a + 1..=b {
                let w = g[idx(u)];
                v = if max { v.max(w) } else { v.min(w) };
            }
            out[idx(t)] = v;
        }
    }
    out
}

/// The structural grain: at each cell, the direction mountain structures run (radians, 0..π,
/// 0 = east, measured toward south as the grid's rows go down) and how clear that direction
/// is (0..1). Read from the mountain-structure field before erosion, so it follows the bent
/// ranges, belts and massifs. Where it is weak (plains, round massifs) the detail maps should
/// follow the drainage and the slope instead.
pub fn grain(core: &[f32], n: usize, kmpp: f64) -> (Vec<f32>, Vec<f32>) {
    let nn = n * n;
    let c0: Vec<f64> = core.iter().map(|&v| f64::from(v)).collect();
    let c = smooth(&c0, n, ((1.5 / kmpp).round() as usize).max(1));
    let (mut jxx, mut jyy, mut jxy) = (vec![0.0; nn], vec![0.0; nn], vec![0.0; nn]);
    for k in 0..nn {
        let (i, j) = (k % n, k / n);
        let gx = (c[j * n + (i + 1).min(n - 1)] - c[j * n + i.saturating_sub(1)]) / (2.0 * kmpp);
        let gy = (c[(j + 1).min(n - 1) * n + i] - c[j.saturating_sub(1) * n + i]) / (2.0 * kmpp);
        jxx[k] = gx * gx;
        jyy[k] = gy * gy;
        jxy[k] = gx * gy;
    }
    let rad = ((4.0 / kmpp).round() as usize).max(2);
    let (jxx, jyy, jxy) = (
        smooth(&jxx, n, rad),
        smooth(&jyy, n, rad),
        smooth(&jxy, n, rad),
    );
    // how much structure is "a lot" is relative to this world's own mountains: the mean
    // strength over the cells with a structure
    let (sum, cnt) = (0..nn)
        .filter(|&k| core[k] > 0.2)
        .fold((0.0, 0usize), |(a, b), k| (a + jxx[k] + jyy[k], b + 1));
    let tr_ref = if cnt > 0 { 0.3 * sum / cnt as f64 } else { 1.0 };
    let mut angle = vec![0f32; nn];
    let mut clear = vec![0f32; nn];
    for k in 0..nn {
        let across = 0.5 * atan2(2.0 * jxy[k], jxx[k] - jyy[k]); // direction of steepest change
        let mut a = across + std::f64::consts::FRAC_PI_2; // ridges run across it
        if a < 0.0 {
            a += std::f64::consts::PI;
        }
        if a >= std::f64::consts::PI {
            a -= std::f64::consts::PI;
        }
        let tr = jxx[k] + jyy[k];
        let coh = sqrt(pow(jxx[k] - jyy[k], 2.0) + 4.0 * jxy[k] * jxy[k]) / (tr + 1e-12);
        angle[k] = a as f32;
        clear[k] = (coh * smoothc(0.0, tr_ref, tr)) as f32;
    }
    (angle, clear)
}

/// The strike: the direction rock structures run, as the tectonics set it (user, 4 Dec): mostly
/// the structures' own directions (`c`, `s`: doubled-angle sums, `w`: summed weights), a little
/// of the slope fabric (`grain`, 30 %) and a little randomness (a slow turn of about ±10°).
/// Returns (angle 0..π, clarity 0..1).
#[allow(clippy::too_many_arguments)]
pub fn strike(
    c: &[f64],
    s: &[f64],
    w: &[f64],
    grain: &[f32],
    grain_k: &[f32],
    n: usize,
    kmpp: f64,
    sd: f64,
) -> (Vec<f32>, Vec<f32>) {
    let nn = n * n;
    let mut angle = vec![0f32; nn];
    let mut clear = vec![0f32; nn];
    for k in 0..nn {
        let (x, y) = (((k % n) as f64 + 0.5) * kmpp, ((k / n) as f64 + 0.5) * kmpp);
        let wt = w[k].max(1e-9);
        let strength = smoothc(0.05, 0.6, w[k]);
        let (mut vx, mut vy) = (c[k] / wt * strength, s[k] / wt * strength);
        let g = f64::from(grain[k]);
        let gk = f64::from(grain_k[k]);
        vx += 0.3 * gk * cos(2.0 * g);
        vy += 0.3 * gk * sin(2.0 * g);
        let turn = 0.8 * (fbm(x / 10.0, y / 10.0, sd + 345.0, 2) - 0.5);
        let mut a = 0.5 * atan2(vy, vx) + turn;
        a = a.rem_euclid(std::f64::consts::PI);
        angle[k] = a as f32;
        clear[k] = sqrt(vx * vx + vy * vy).min(1.0) as f32;
    }
    (angle, clear)
}

/// Lakes: hollows deeper than 4 m once filled (`fz`, from `priority_flood`), at least 2 cells.
/// A lake whose rain is low (under 350 mm a year) is salt (2), otherwise fresh (1). Lake cells take the height of the
/// water surface. Returns the lake grid (0 dry land or sea).
pub fn find_lakes(e: &mut [f32], fz: &[f32], sea: &[u8], p: &[f32], n: usize) -> Vec<u8> {
    let nn = n * n;
    let wet: Vec<bool> = (0..nn)
        .map(|k| sea[k] == 0 && f64::from(fz[k]) - f64::from(e[k]) > 0.004)
        .collect();
    let mut lake = vec![0u8; nn];
    let mut seen = vec![false; nn];
    let mut stack = Vec::new();
    for start in 0..nn {
        if !wet[start] || seen[start] {
            continue;
        }
        let mut cells = Vec::new();
        seen[start] = true;
        stack.push(start);
        while let Some(k) = stack.pop() {
            cells.push(k);
            let (i, j) = (k % n, k / n);
            let mut visit = |k2: usize| {
                if wet[k2] && !seen[k2] {
                    seen[k2] = true;
                    stack.push(k2);
                }
            };
            if i > 0 {
                visit(k - 1);
            }
            if i + 1 < n {
                visit(k + 1);
            }
            if j > 0 {
                visit(k - n);
            }
            if j + 1 < n {
                visit(k + n);
            }
        }
        if cells.len() < 2 {
            continue;
        }
        let rain = cells.iter().map(|&k| f64::from(p[k])).sum::<f64>() / cells.len() as f64;
        let kind = if rain < 350.0 { 2 } else { 1 };
        for k in cells {
            lake[k] = kind;
            e[k] = fz[k];
        }
    }
    lake
}

/// Blur of a grid, `rad` cells each way, two box passes per direction (close to a Gaussian).
/// At the edges it averages the cells there are.
pub fn smooth(g: &[f64], n: usize, rad: usize) -> Vec<f64> {
    let mut a = g.to_vec();
    for _ in 0..2 {
        a = blur_axis(&a, n, rad, true);
        a = blur_axis(&a, n, rad, false);
    }
    a
}

/// One box-blur pass along rows (`along_rows`) or along columns, with a running sum.
pub fn blur_axis(g: &[f64], n: usize, rad: usize, along_rows: bool) -> Vec<f64> {
    let mut out = vec![0.0; n * n];
    for line in 0..n {
        let idx = |t: usize| {
            if along_rows {
                line * n + t
            } else {
                t * n + line
            }
        };
        let (mut sum, mut cnt) = (0.0, 0usize);
        for t in 0..=rad.min(n - 1) {
            sum += g[idx(t)];
            cnt += 1;
        }
        for t in 0..n {
            out[idx(t)] = sum / cnt as f64;
            if t + rad + 1 < n {
                sum += g[idx(t + rad + 1)];
                cnt += 1;
            }
            if t >= rad {
                sum -= g[idx(t - rad)];
                cnt -= 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_in_the_order_of_their_heights() {
        let mut s = Stream::new(29.0);
        let mut h: Vec<f32> = (0..5000)
            .map(|_| (40.0 * (s.next() - 0.5)).round() as f32 / 8.0)
            .collect();
        h[..4].copy_from_slice(&[-0.0, 0.0, f32::MIN, f32::MAX]);
        let mut order: Vec<u32> = (0..h.len() as u32).collect();
        order.sort_by(|&a, &b| h[a as usize].total_cmp(&h[b as usize]).then(a.cmp(&b)));
        assert_eq!(upwards(&h), order);
        order.sort_by(|&a, &b| h[b as usize].total_cmp(&h[a as usize]).then(a.cmp(&b)));
        assert_eq!(downwards(&h), order);
    }

    /// Distance behind the crest of a single ridge until rain is back to 80 % of normal.
    fn shadow_km(height: f64) -> f64 {
        let kmpp = 1.0;
        let e: Vec<f64> = (0..800)
            .map(|i| height * exp(-pow((i as f64 - 200.0) / 15.0, 2.0)))
            .collect();
        let rain = moisture_row(&e, &[false; 800], kmpp);
        let back = (200..800).find(|&i| rain[i] >= 0.8).unwrap_or(800);
        (back - 200) as f64 * kmpp
    }

    #[test]
    fn rain_shadow_grows_with_ridge_height() {
        let (low, mid, high) = (shadow_km(0.5), shadow_km(1.5), shadow_km(3.5));
        println!("rain shadow: 0.5 km ridge {low} km, 1.5 km {mid} km, 3.5 km {high} km");
        assert!(low < mid && mid < high, "{low} {mid} {high}");
        assert!(low < 30.0, "a low ridge casts almost no shadow: {low}");
        assert!(
            high > 120.0,
            "a high range dries the land far behind it: {high}"
        );
    }

    #[test]
    fn a_closed_hollow_becomes_a_lake() {
        // a 5 × 5 plateau at 1 km with a 3-cell pit 50 m deep, open at the border
        let n = 5;
        let mut e = vec![1.0f32; n * n];
        for k in [11, 12, 13] {
            e[k] = 0.95;
        }
        let sea = vec![0u8; n * n];
        let fz = priority_flood(&e, &sea, n);
        let p = vec![900f32; n * n];
        let lake = find_lakes(&mut e, &fz, &sea, &p, n);
        assert_eq!(lake.iter().filter(|&&l| l == 1).count(), 3);
        assert!(e[12] >= 1.0, "the lake surface sits at the rim");
    }

    /// One line of v5 air over a profile (heights in km, 1 km steps, temperate world).
    fn v5_line(e: &[f64]) -> Vec<f64> {
        moisture_row_v5(
            e,
            e,
            &vec![false; e.len()],
            1.0,
            1.0,
            &Rain5 {
                mix: false,
                ..Rain5::new(10.0, 0.0)
            },
        )
    }

    #[test]
    fn v5_high_plateau_stays_dry_inland() {
        let mut e = vec![0.0; 30];
        e.extend((0..40).map(|i| f64::from(i) / 10.0));
        e.extend(vec![4.0; 200]);
        let r = v5_line(&e);
        let (rim, far) = (r[80], r[260]);
        println!("v5 plateau: rim {rim:.2}, 190 km in {far:.2}");
        assert!(
            far <= rim + 1e-9,
            "no wetter inland on a plateau: {rim} {far}"
        );
        assert!(far < 0.6, "a 4 km plateau is dry: {far}");
    }

    #[test]
    fn v5_wettest_band_then_drier_summits() {
        let mut e = vec![0.0; 20];
        e.extend((0..50).map(|i| f64::from(i) / 10.0));
        let r = v5_line(&e);
        let best = (20..70).max_by(|&a, &b| r[a].total_cmp(&r[b])).unwrap();
        println!(
            "v5 climb: wettest {:.2} at {:.1} km, {:.2} at 4.9 km",
            r[best], e[best], r[69]
        );
        assert!(
            (1.0..=3.0).contains(&e[best]),
            "wettest band at {} km",
            e[best]
        );
        assert!(r[69] < 0.6 * r[best], "summits drier than the band");
    }

    #[test]
    fn v5_low_hills_cast_a_light_shadow() {
        let ridge = |h: f64| -> f64 {
            let e: Vec<f64> = (0..400)
                .map(|i| h * exp(-pow((f64::from(i) - 100.0) / 8.0, 2.0)))
                .collect();
            v5_line(&e)[140]
        };
        let (low, high) = (ridge(0.5), ridge(2.5));
        println!("v5 lee 40 km behind: 0.5 km hills {low:.2}, 2.5 km range {high:.2}");
        assert!(low > 0.8 && high < 0.5, "{low} {high}");
    }

    #[test]
    fn v5_air_slips_round_a_lone_peak() {
        // a lone 2.5 km peak and a long 2.5 km range, 60 km apart across the wind: behind the
        // peak the air is less dry
        let n = 160;
        let mut e = vec![0f32; n * n];
        for j in 0..n {
            for i in 0..n {
                let (x, y) = (i as f64 - 50.0, j as f64);
                let peak = 2.5 * exp(-(x * x + (y - 40.0) * (y - 40.0)) / 18.0);
                let range = if (90.0..150.0).contains(&y) {
                    2.5 * exp(-x * x / 18.0)
                } else {
                    0.0
                };
                e[j * n + i] = peak.max(range) as f32;
            }
        }
        let r = moisture_qv(
            &e,
            &vec![0u8; n * n],
            n,
            1.0,
            1.0,
            Some(&Rain5 {
                mix: false,
                ..Rain5::new(10.0, 0.0)
            }),
        );
        let (behind_peak, behind_range) = (r[40 * n + 70], r[120 * n + 70]);
        println!("v5 20 km behind: lone peak {behind_peak:.2}, long range {behind_range:.2}");
        assert!(
            behind_peak > behind_range + 0.2,
            "{behind_peak} {behind_range}"
        );
    }

    #[test]
    fn v5_shadow_edge_frays_downwind() {
        // a long 2.5 km range across the north half of the map: far behind it, the edge of its
        // rain shadow is soft and wanders across the wind instead of running straight
        let (n, kmpp) = (300, 0.5);
        let mut e = vec![0f32; n * n];
        for j in 0..n / 2 {
            for i in 0..n {
                let x = (i as f64 - 40.0) * kmpp;
                e[j * n + i] = (2.5 * exp(-x * x / 18.0)) as f32;
            }
        }
        let edge = |mix: bool| -> (f64, f64) {
            let r5 = Rain5 {
                mix,
                ..Rain5::new(10.0, 7.0)
            };
            let r = moisture_qv(&e, &vec![0u8; n * n], n, kmpp, 1.0, Some(&r5));
            // across-wind position of the half-way rain, at several places downwind, and the
            // width of the change at 60 km behind the range
            let ys: Vec<f64> = (160..n)
                .step_by(20)
                .map(|i| {
                    let col: Vec<f64> = (0..n).map(|j| r[j * n + i]).collect();
                    let (lo, hi) = (col[60], col[240]);
                    let mid = 0.5 * (lo + hi);
                    (60..240).find(|&j| col[j] >= mid).unwrap_or(240) as f64 * kmpp
                })
                .collect();
            let wander = ys.iter().cloned().fold(f64::MIN, f64::max)
                - ys.iter().cloned().fold(f64::MAX, f64::min);
            let i = 40 + (60.0 / kmpp) as usize;
            let col: Vec<f64> = (0..n).map(|j| r[j * n + i]).collect();
            let (lo, hi) = (col[60], col[240]);
            let at = |f: f64| {
                (60..240)
                    .find(|&j| col[j] >= lo + f * (hi - lo))
                    .unwrap_or(240)
            };
            (wander, (at(0.8) - at(0.2)) as f64 * kmpp)
        };
        let ((w0, s0), (w1, s1)) = (edge(false), edge(true));
        println!(
            "v5 shadow edge: straight lines wander {w0:.1} km, width {s0:.1} km; mixed wander {w1:.1} km, width {s1:.1} km"
        );
        assert!(w1 > w0 + 2.0, "the mixed edge wanders: {w0} {w1}");
        assert!(s1 > s0 + 2.0, "the mixed edge is softer: {s0} {s1}");
    }

    #[test]
    fn v5_flat_lowland_is_normal() {
        let r = v5_line(&[0.0; 100]);
        assert!(r.iter().all(|v| (v - 1.0).abs() < 1e-9));
    }
}
