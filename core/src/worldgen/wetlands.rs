//! Wetlands (M1 2c-4h; landmark reference "Wetlands", Atlas ~3814). Flat wet ground, low over
//! its surroundings or near water, in a wet (or cold) climate. One kind of wetland holds in each
//! place and decides its pattern of open water, seasonal flats, marsh and tree islands: lagoon
//! marsh by the sea, peat mire in the cold, swamp with tree islands in hot wet lowland, long
//! lakes between ridges by big rivers in drier country, floodplain marsh elsewhere.
//!
//! Drawn only, as in the Atlas: the ground keeps its heights and the rivers their courses; the
//! ponds are open water on the ground as it lies.
//!
//! The Atlas decides the kind once per sheet from sheet-wide measures (its height quantiles, its
//! share of wet ground by the sea, its main river). The world has no sheets: each measure is
//! read in a window around the cell instead (about 2.4 km, inside the detail sheet's margin), so
//! tiles join without seams.

use super::cover::lin;
use super::detail::par_fill;
use super::global::{Global, cubic};
use super::js::smoothc;
use super::noise::fbm;
use super::rivers::{Network, RPoint};
use super::tile::{CELL_KM, CELLS, CellOut, DRY, LAKE, OXBOW, POND, SEA};

/// The parts of a wetland (`CellOut::wet` = kind × 4 + part).
pub const MARSH: u8 = 1;
pub const FLAT: u8 = 2;
pub const ISLAND: u8 = 3;
/// The kinds.
pub const COAST: u8 = 1;
pub const BOG: u8 = 2;
pub const SWAMP: u8 = 3;
pub const ILMEN: u8 = 4;
pub const FLOOD: u8 = 5;
/// Coastal swamp with hill islands (Atlas `pripri`): behind hot, very wet, low coasts the low
/// ground is one wide swamp and the old hills stand out of it.
pub const PRIPRI: u8 = 6;

pub fn kind(w: u8) -> u8 {
    w >> 2
}
pub fn part(w: u8) -> u8 {
    w & 3
}

/// Atlas pixels per km (5 m a pixel): the pattern scales below are the Atlas's, in pixels.
const PX: f64 = 200.0;
/// The window of the sheet-wide measures, in cells either side (2.4 km across).
const WIN: usize = 60;

/// The Atlas blur (`blurF`): passes of a 4-1-1-1-1 cross.
fn blur5(v: &[f64], nx: usize, ny: usize, passes: usize) -> Vec<f64> {
    let mut a = v.to_vec();
    for _ in 0..passes {
        a = par_fill(a.len(), |k| {
            let (i, j) = (k % nx, k / nx);
            if i == 0 || j == 0 || i == nx - 1 || j == ny - 1 {
                return a[k];
            }
            (4.0 * a[k] + a[k - 1] + a[k + 1] + a[k - nx] + a[k + nx]) / 8.0
        });
    }
    a
}

/// Distance in cells to the nearest source (8-neighbour chamfer, nearly Euclidean), and the
/// value the nearest source carries.
fn chamfer(src: &[Option<f32>], nx: usize, ny: usize) -> (Vec<f32>, Vec<f32>) {
    let n = nx * ny;
    let mut d = vec![f32::INFINITY; n];
    let mut v = vec![0f32; n];
    for k in 0..n {
        if let Some(w) = src[k] {
            d[k] = 0.0;
            v[k] = w;
        }
    }
    let s2 = std::f32::consts::SQRT_2;
    let fwd: [(i64, i64, f32); 4] = [(-1, 0, 1.0), (-1, -1, s2), (0, -1, 1.0), (1, -1, s2)];
    for pass in 0..2 {
        let rows: Vec<usize> = if pass == 0 {
            (0..ny).collect()
        } else {
            (0..ny).rev().collect()
        };
        for &j in &rows {
            let cols: Vec<usize> = if pass == 0 {
                (0..nx).collect()
            } else {
                (0..nx).rev().collect()
            };
            for &i in &cols {
                let k = j * nx + i;
                for &(di, dj, c) in &fwd {
                    let (di, dj) = if pass == 0 { (di, dj) } else { (-di, -dj) };
                    let (a, b) = (i as i64 + di, j as i64 + dj);
                    if a < 0 || b < 0 || a >= nx as i64 || b >= ny as i64 {
                        continue;
                    }
                    let q = b as usize * nx + a as usize;
                    if d[q] + c < d[k] {
                        d[k] = d[q] + c;
                        v[k] = v[q];
                    }
                }
            }
        }
    }
    (d, v)
}

/// Sums over a window as wide as a (2 WIN + 1)² square, but round: three box means of the same
/// spread (near a Gaussian), scaled to the square's count. (Q1 review, 13 Dec: with a square
/// window the edge where the count crossed its threshold ran in ruler-straight lines along the
/// square's sides.)
fn window_sum(v: &[f64], nx: usize, ny: usize) -> Vec<f64> {
    // three boxes of radius r spread as far as one of radius WIN: r (r + 1) = WIN (WIN + 1) / 3
    let w = WIN as f64;
    let r = ((-1.0 + (1.0 + 4.0 * w * (w + 1.0) / 3.0).sqrt()) / 2.0).round() as usize;
    let pass = |v: &[f64], horiz: bool| -> Vec<f64> {
        let mut o = vec![0.0; nx * ny];
        let (len, lines) = if horiz { (nx, ny) } else { (ny, nx) };
        let idx = |line: usize, t: usize| if horiz { line * nx + t } else { t * nx + line };
        for line in 0..lines {
            let mut pre = vec![0.0; len + 1];
            for t in 0..len {
                pre[t + 1] = pre[t] + v[idx(line, t)];
            }
            for t in 0..len {
                let (a, b) = (t.saturating_sub(r), (t + r + 1).min(len));
                o[idx(line, t)] = (pre[b] - pre[a]) / (b - a) as f64;
            }
        }
        o
    };
    let mut m = v.to_vec();
    for _ in 0..3 {
        m = pass(&pass(&m, true), false);
    }
    let area = ((2 * WIN + 1) * (2 * WIN + 1)) as f64;
    m.iter().map(|&a| a * area).collect()
}

/// Height quantiles (m) of the 100 m ground within 2 km, on a 0.5 km lattice of world points
/// (the Atlas: the sheet's 50% and 8% heights), read bilinearly.
struct Quant {
    i0: i64,
    j0: i64,
    m: usize,
    q50: Vec<f64>,
    q08: Vec<f64>,
    /// Land only: the 50% and 65% heights.
    q65: Vec<f64>,
    q65l: Vec<f64>,
}

const QSTEP: f64 = 0.5;

impl Quant {
    fn new(g: &Global, x0: f64, y0: f64, x1: f64, y1: f64) -> Quant {
        let gk = g.m / 1000.0;
        let i0 = (x0 / QSTEP).floor() as i64 - 1;
        let j0 = (y0 / QSTEP).floor() as i64 - 1;
        let m = ((x1 - x0).max(y1 - y0) / QSTEP).ceil() as usize + 3;
        let r = (2.0 / gk).round() as i64;
        let (mut q50, mut q08) = (vec![0.0; m * m], vec![0.0; m * m]);
        let (mut q65, mut q65l) = (vec![0.0; m * m], vec![0.0; m * m]);
        let mut buf: Vec<f32> = Vec::new();
        for b in 0..m {
            for a in 0..m {
                let (x, y) = (
                    (i0 + a as i64) as f64 * QSTEP,
                    (j0 + b as i64) as f64 * QSTEP,
                );
                let (ci, cj) = ((x / gk) as i64, (y / gk) as i64);
                buf.clear();
                // (a disc, not a square: on a near-flat plateau the low-ground test followed the
                // square's sides in ruler-straight edges, Q1 review 13 Dec)
                for jj in (cj - r).max(0)..(cj + r + 1).min(g.n as i64) {
                    for ii in (ci - r).max(0)..(ci + r + 1).min(g.n as i64) {
                        if (ii - ci) * (ii - ci) + (jj - cj) * (jj - cj) > r * r {
                            continue;
                        }
                        buf.push(g.e[jj as usize * g.n + ii as usize]);
                    }
                }
                if buf.is_empty() {
                    continue;
                }
                // the land alone, for the coastal swamp's level
                let mut land: Vec<f32> = buf.iter().copied().filter(|&e| e > 0.0).collect();
                let at = |buf: &mut Vec<f32>, q: f64| {
                    let k = ((buf.len() - 1) as f64 * q).round() as usize;
                    *buf.select_nth_unstable_by(k, f32::total_cmp).1 as f64 * 1000.0
                };
                q50[b * m + a] = at(&mut buf, 0.5);
                q08[b * m + a] = at(&mut buf, 0.08);
                if land.is_empty() {
                    continue;
                }
                q65[b * m + a] = at(&mut land, 0.5);
                q65l[b * m + a] = at(&mut land, 0.65);
            }
        }
        Quant {
            i0,
            j0,
            m,
            q50,
            q08,
            q65,
            q65l,
        }
    }

    fn at(&self, x: f64, y: f64) -> (f64, f64, f64, f64) {
        let fx = (x / QSTEP - self.i0 as f64).clamp(0.0, self.m as f64 - 1.001);
        let fy = (y / QSTEP - self.j0 as f64).clamp(0.0, self.m as f64 - 1.001);
        let (a, b) = (fx.floor() as usize, fy.floor() as usize);
        let (tx, ty) = (fx - a as f64, fy - b as f64);
        let m = self.m;
        let l = |v: &[f64]| {
            let p = v[b * m + a] * (1.0 - tx) + v[b * m + a + 1] * tx;
            let q = v[(b + 1) * m + a] * (1.0 - tx) + v[(b + 1) * m + a + 1] * tx;
            p * (1.0 - ty) + q * ty
        };
        (l(&self.q50), l(&self.q08), l(&self.q65), l(&self.q65l))
    }
}

/// The Atlas pattern scales (along × across, px) and threshold of each kind.
fn spec(kind: u8) -> (f64, f64, f64) {
    match kind {
        COAST => (70.0, 70.0, 0.5),
        BOG => (10.0, 34.0, 0.62),
        SWAMP => (40.0, 40.0, 0.66),
        ILMEN => (110.0, 16.0, 0.6),
        PRIPRI => (55.0, 55.0, 0.7),
        _ => (45.0, 45.0, 0.64),
    }
}

/// The pattern noises of a kind at a point (px), in a frame turned by `a`: the open-water noise
/// and the tree-island noise.
fn noises(kind: u8, xp: f64, yp: f64, a: f64, sd: f64) -> (f64, f64) {
    let (ca, sa) = (a.cos(), a.sin());
    let (u, v) = (xp * ca + yp * sa, -xp * sa + yp * ca);
    let wx = 18.0 * (fbm(xp / 60.0, yp / 60.0, sd + 161.0, 2) - 0.5);
    let wy = 18.0 * (fbm(xp / 60.0, yp / 60.0, sd + 162.0, 2) - 0.5);
    let (s0, s1, _) = spec(kind);
    let nz = 0.75 * fbm((u + wx) / s0, (v + wy) / s1, sd + 163.0, 3)
        + 0.25 * fbm((u + wx) / (s0 * 0.3), (v + wy) / (s1 * 0.3), sd + 164.0, 2);
    let (t0, t1) = if kind == BOG {
        (30.0, 110.0)
    } else {
        (110.0, 30.0)
    };
    let tn = fbm(u / t0, v / t1, sd + 165.0, 3);
    (nz, tn)
}

/// Wetlands on the sheet: sets `wet` on the cells and turns the ponds to open water. Runs after
/// the streams (drawn only: no stream is rerouted). Returns the tidal creeks, as stream lines.
/// How far limestone drains the ground here, 0 (wet as its climate says) to 1 (dry): v8, user,
/// 23 Dec (TRANSMISSION 491, 492; values Proposed). The rain sinks into flat limestone, so its
/// plains are dry country. Marsh stays where something seals the rock or holds the water up:
/// - the mud of the larger rivers (10 m and wider), in uneven patches along them;
/// - low soft coasts, where the sea holds the water table at the surface;
/// - cold country, on frozen ground, till and peat;
/// - a rare large limestone marsh, kept as an oddity.
#[allow(clippy::too_many_arguments)]
fn drained(
    g: &Global,
    x: f64,
    y: f64,
    t: f64,
    z: f64,
    soft_coast: bool,
    (dp10, wp10): (f64, f64),
    sd: f64,
) -> f64 {
    // (the rock's border is read at a warped place, so the marsh ends in patches, not a line)
    let wx = 0.9 * (fbm(x / 0.8, y / 0.8, sd + 2137.0, 3) - 0.5);
    let wy = 0.9 * (fbm(x / 0.8 + 5.0, y / 0.8, sd + 2137.0, 3) - 0.5);
    let lime = smoothc(0.35, 0.65, g.geo.at(x + wx, y + wy).limestone);
    if lime <= 0.0 {
        return 0.0;
    }
    // the river's mud: from none to over 1 km wide on each side, by reaches, more by wider
    // rivers, its edge in bays and spurs (4 px a cell, 5 m a px)
    let reach = ((fbm(x / 2.6, y / 2.6, sd + 2138.0, 2) - 0.34) / 0.34).clamp(0.0, 1.0);
    let belt = wp10
        + (170.0 + 3.0 * wp10) * reach * reach
        + 130.0 * (fbm(x / 0.45, y / 0.45, sd + 2141.0, 3) - 0.5);
    let mud = smoothc(belt + 12.0, belt - 12.0, dp10);
    let coast = if soft_coast {
        smoothc(12.0, 6.0, z)
    } else {
        0.0
    };
    let cold = smoothc(5.0, 2.5, t);
    let odd = smoothc(
        0.70,
        0.72,
        fbm(x / 16.0, y / 16.0, sd + 2139.0, 2)
            + 0.05 * (fbm(x / 0.9, y / 0.9, sd + 2140.0, 3) - 0.5),
    );
    lime * (1.0 - mud.max(coast).max(cold).max(odd))
}

pub fn build(
    g: &Global,
    net: &Network,
    cells: &mut [CellOut],
    blk: super::detail::Area,
    sd: f64,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
) -> Vec<Vec<RPoint>> {
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    let n = nx * ny;
    if nx < 3 || ny < 3 {
        return Vec::new();
    }
    let sd0 = sd;
    let sd = sd + 1700.0;
    let pos = |k: usize| {
        (
            (cx0 + k % nx) as f64 * CELL_KM + CELL_KM / 2.0,
            (cy0 + k / nx) as f64 * CELL_KM + CELL_KM / 2.0,
        )
    };
    let gk = g.m / 1000.0;
    let at = |v: &[f32], x: f64, y: f64| lin(v, g.n, x / gk - 0.5, y / gk - 0.5);
    let mut tm = super::timing::Steps::new("wetlands");
    // a quick exit: no wet climate anywhere near (samples every 200 m)
    let wet_climate = (0..n).step_by(10).any(|k| {
        let (x, y) = pos(k);
        let (p, t) = (at(&g.p_eff, x, y), at(&g.t, x, y));
        t > -6.0
            && (p > if t < 4.0 { 300.0 } else { 400.0 }
                || (p > 250.0 && g.geo.at(x, y).alluvium > 0.5))
    });
    if !wet_climate {
        return Vec::new();
    }
    tm.tick("start");
    // heights, m, and the Atlas smoothed surface
    let f: Vec<f64> = cells.iter().map(|c| f64::from(c.e) * 1000.0).collect();
    let bf = blur5(&f, nx, ny, 9);
    tm.tick("smoothed surface");
    // distances: to the sea, to lakes, to rivers of the network (any size from 3 m, from 10 m
    // with their width, and from 30 m)
    let src = |f: &dyn Fn(&CellOut) -> bool| -> Vec<Option<f32>> {
        cells.iter().map(|c| f(c).then_some(0.0)).collect()
    };
    let ds = chamfer(&src(&|c| c.water == SEA), nx, ny).0;
    let dl = chamfer(&src(&|c| matches!(c.water, LAKE | OXBOW)), nx, ny).0;
    let (mut r3, mut r10, mut r30) = (vec![None; n], vec![None; n], vec![None; n]);
    {
        let mut seen = std::collections::HashSet::new();
        let (t0, t1) = (cx0 / CELLS, (cx0 + nx).div_ceil(CELLS));
        let (u0, u1) = (cy0 / CELLS, (cy0 + ny).div_ceil(CELLS));
        for tj in u0..u1.min(net.nt) {
            for ti in t0..t1.min(net.nt) {
                for &ri in net.near(ti, tj) {
                    if !seen.insert(ri) {
                        continue;
                    }
                    for s in net.reaches[ri as usize].pts.windows(2) {
                        let (p, q) = (s[0], s[1]);
                        if p.w < 3.0 {
                            continue;
                        }
                        let l = (q.x - p.x).hypot(q.y - p.y);
                        let steps = (l / 0.01).ceil().max(1.0) as usize;
                        for st in 0..=steps {
                            let t = st as f64 / steps as f64;
                            let (x, y) = (p.x + (q.x - p.x) * t, p.y + (q.y - p.y) * t);
                            let (i, j) = (
                                (x / CELL_KM).floor() as i64 - cx0 as i64,
                                (y / CELL_KM).floor() as i64 - cy0 as i64,
                            );
                            if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                                continue;
                            }
                            let k = j as usize * nx + i as usize;
                            let w = (p.w + (q.w - p.w) * t) as f32;
                            r3[k] = Some(r3[k].map_or(w, |v: f32| v.max(w)));
                            if w >= 10.0 {
                                r10[k] = Some(r10[k].map_or(w, |v: f32| v.max(w)));
                            }
                            if w >= 30.0 {
                                r30[k] = Some(0.0);
                            }
                        }
                    }
                }
            }
        }
    }
    let (d3, w3) = chamfer(&r3, nx, ny);
    let (d10, w10) = chamfer(&r10, nx, ny);
    let d30 = chamfer(&r30, nx, ny).0;
    drop((r3, r10, r30));
    tm.tick("distances");
    let (x0, y0) = pos(0);
    let (x1, y1) = pos(n - 1);
    let quant = Quant::new(g, x0, y0, x1, y1);
    // low, soft coasts (the coast step's beach and lagoon styles): lagoon marsh and the coastal
    // swamp only there, never by sea cliffs (user, 7 Dec), and only on low ground
    let styles = super::coast::styles(g, sd0);
    let soft: Vec<bool> = par_fill(n, |k| {
        let (x, y) = pos(k);
        matches!(
            styles.at(g, x, y).0,
            super::coast::BEACH | super::coast::LAGOON
        )
    });
    tm.tick("coast styles");
    // the wet ground (Atlas Wg)
    let dbg = std::env::var("WET_DBG").is_ok();
    // (each cell on its own, on all cores)
    #[allow(clippy::type_complexity)]
    // (the debug tests as five bits: one byte a cell, not five counters)
    let per: Vec<((f64, f64), f64, bool, bool, u8)> = super::detail::par_cells(nx, ny, |i, j| {
        let k = j * nx + i;
        let c = &cells[k];
        let (x, y) = pos(k);
        // (a dry summer dries the damp ground out: v8, Proposed)
        let p = at(&g.p_eff, x, y)
            * if g.version >= 8 {
                1.0 - 0.3 * super::seasons::dry_summer(at(&g.warm, x, y), at(&g.t, x, y))
            } else {
                1.0
            };
        let t = at(&g.t, x, y) - 6.5 * (f64::from(c.e) - at(&g.t_at, x, y)).max(0.0);
        if c.water == SEA
            || c.kdry
            || c.ice != 0
            || c.pan
            || c.beach
            || c.coast != 0
            || c.bad != 0
            || c.dune > 2.0
            || c.swamp
            || c.lahar
            || i == 0
            || j == 0
            || i == nx - 1
            || j == ny - 1
        {
            return ((p, t), 0.0, false, false, 0u8);
        }
        let sl =
            ((bf[k + 1] - bf[k - 1]).hypot(bf[k + nx] - bf[k - nx])) / (2.0 * CELL_KM * 1000.0);
        let flat = smoothc(0.035, 0.01, sl);
        let hol = smoothc(-1.0, 3.0, bf[k] - f[k]);
        // distances in Atlas pixels (4 a cell), widths in pixels (5 m)
        let (dp10, wp10) = (f64::from(d10[k]) * 4.0, f64::from(w10[k]) / 5.0);
        let (dp3, wp3) = (f64::from(d3[k]) * 4.0, f64::from(w3[k]) / 5.0);
        let by_sea = if soft[k] { 1.0 } else { 0.0 };
        let near_w = (by_sea * smoothc(60.0, 10.0, f64::from(ds[k])) * smoothc(12.0, 3.0, f[k]))
            .max(smoothc(wp10 + 70.0, wp10 + 10.0, dp10) * if wp10 > 3.0 { 1.0 } else { 0.4 })
            .max(0.4 * smoothc(wp3 + 70.0, wp3 + 10.0, dp3))
            .max(if dl[k] <= 2.0 { 1.0 } else { 0.0 });
        let clim = if t < 4.0 {
            smoothc(300.0, 550.0, p)
        } else {
            smoothc(400.0, 800.0, p)
        };
        // backswamps (C6 review, user 12 Dec): a big river's floodplain is wetted by its floods,
        // not by the rain, so on its alluvium within about 500 m of a river of 10 m or more the
        // marsh holds down to drier country (250 to 450 mm)
        let clim = if p > 250.0 && dp10 < wp10 + 100.0 {
            let alv = smoothc(0.4, 0.8, g.geo.at(x, y).alluvium);
            clim.max(alv * smoothc(250.0, 450.0, p) * smoothc(wp10 + 100.0, wp10 + 20.0, dp10))
        } else {
            clim
        };
        // multi-convex rainforest country has its swampy creek floors instead (Atlas: no
        // wetland block where the jungle swamps are)
        let jungle = super::tropical::k(g, x, y) > super::tropical::K_MIN;
        // too steep, too dry or frozen: never wet, whatever the noises below say
        let base = flat
            * clim
            * if c.relic == super::relics::TREAD {
                0.3
            } else {
                1.0
            };
        let thaw = smoothc(-6.0, -2.0, t);
        if !dbg && (base <= 0.0 || thaw <= 0.0) {
            return ((p, t), 0.0, true, jungle, 0u8);
        }
        let (q50, q08, _, _) = quant.at(x, y);
        // (its edge wavers by about 1.5 m, so on near-flat ground it wanders in patches)
        let low_r = smoothc(
            q50,
            q08,
            f[k] + 3.0 * (fbm(x / 0.5, y / 0.5, sd + 2131.0, 3) - 0.5),
        );
        // (the 100 m relief is measured over square windows, so where the marsh's relief limit
        // decided, the marsh ended in ruler-straight lines: read at a warped place, about 400 m
        // off and more, with its limit wavering; Q1 review, 13 Dec. Q7 review: over 10 km the
        // windows' fronts still ran in long straight steps, so a wider warp is added, about
        // 2 km at 5 km, Proposed)
        let relief = 1000.0
            * at(
                &g.relief,
                x + 1.4 * (fbm(x / 1.2, y / 1.2, sd + 2132.0, 3) - 0.5)
                    + 4.0 * (fbm(x / 5.0, y / 5.0, sd + 2135.0, 2) - 0.5),
                y + 1.4 * (fbm(x / 1.2 + 7.0, y / 1.2, sd + 2133.0, 3) - 0.5)
                    + 4.0 * (fbm(x / 5.0, y / 5.0, sd + 2136.0, 2) - 0.5),
            )
            + 45.0 * (fbm(x / 0.4, y / 0.4, sd + 2134.0, 3) - 0.5);
        let st = if dbg {
            1 | u8::from(flat > 0.5) << 1
                | u8::from(near_w > 0.5) << 2
                | u8::from(clim > 0.5) << 3
                | u8::from(low_r > 0.5) << 4
        } else {
            0u8
        };
        let wgk = base
            * (0.3 + (0.28 + 0.2 * smoothc(600.0, 1200.0, p)) * smoothc(70.0, 25.0, relief))
                .max(near_w)
                .max(hol)
                .max(0.85 * low_r)
            * thaw
            * if g.version >= 8 {
                1.0 - drained(g, x, y, t, f[k], soft[k], (dp10, wp10), sd)
            } else {
                1.0
            };
        ((p, t), wgk, true, jungle, st)
    });
    let mut st = [0usize; 5];
    let mut clim_t = Vec::with_capacity(n);
    let mut wg = Vec::with_capacity(n);
    let mut ok = Vec::with_capacity(n);
    let mut jungle = Vec::with_capacity(n);
    for (ct, w, o, ju, s5) in per {
        clim_t.push(ct);
        wg.push(w);
        ok.push(o);
        jungle.push(ju);
        for (i, a) in st.iter_mut().enumerate() {
            *a += usize::from(s5 >> i & 1);
        }
    }
    // (no longer needed: freed before the next steps)
    drop((dl, d3, w3));
    if dbg {
        eprintln!(
            "wetlands: land {} flat {} near water {} wet climate {} low {}",
            st[0], st[1], st[2], st[3], st[4]
        );
    }
    tm.tick("wet ground");
    // enough wet ground around (Atlas: 500 wet cells on a sheet), and the share of it by the sea
    let wet: Vec<f64> = wg.iter().map(|&v| f64::from(u8::from(v > 0.5))).collect();
    let by_sea: Vec<f64> = (0..n)
        .map(|k| wet[k] * f64::from(u8::from(ds[k] < 60.0 && soft[k] && f[k] < 8.0)))
        .collect();
    // low ground by a soft coast (the coastal swamp's long wet coastal strip; the Atlas counts
    // flat wet ground, which the rainforest's domes leave little of)
    let low: Vec<f64> = (0..n)
        .map(|k| f64::from(u8::from(ok[k] && ds[k] < 60.0 && soft[k] && f[k] < 8.0)))
        .collect();
    let n_wet = window_sum(&wet, nx, ny);
    let n_sea = window_sum(&by_sea, nx, ny);
    let n_low = window_sum(&low, nx, ny);
    drop((wet, by_sea, low));
    tm.tick("window sums");
    // the coastal swamp (Atlas pripri: over 19 °C, 1500 mm, relief under 120 m, wet ground by
    // the sea, 150 cells on a sheet): the ground under a level between the region's 50% and 65%
    // heights (Atlas: per sheet), at most 8 m above the sea (user, 7 Dec: care with height), is
    // one swamp; it takes the place of the rainforest's domes and creek swamps there
    // distance to the mangrove (cells): near it, the mangrove takes the low ground the swamp
    // would (user, 12 Dec: mangrove markings win over swamp markings)
    let dmg = chamfer(
        &cells
            .iter()
            .map(|c| (c.coast == 1).then_some(0.0))
            .collect::<Vec<_>>(),
        nx,
        ny,
    )
    .0;
    let mut pri = vec![false; n];
    let mut pc = [0usize; 5];
    for k in 0..n {
        if !ok[k] {
            continue;
        }
        let (x, y) = pos(k);
        let (p, t) = clim_t[k];
        let relief = 1000.0 * at(&g.relief, x, y);
        if dbg {
            pc[0] += usize::from(t > 19.0);
            pc[1] += usize::from(p > 1500.0);
            pc[2] += usize::from(relief < 120.0);
            pc[3] += usize::from(n_low[k] > 60.0);
            pc[4] += usize::from(soft[k]);
        }
        if t > 19.0 && p > 1500.0 && relief < 120.0 && n_low[k] > 60.0 && soft[k] {
            pri[k] = true;
            let (_, _, q50, q65) = quant.at(x, y);
            let r = ((fbm(x / 10.0, y / 10.0, sd + 7.0, 2) - 0.3) / 0.4).clamp(0.0, 1.0);
            // (the level also rises with the ground around, smoothed over a few hundred metres:
            // the rainforest's domes stand on the 100 m ground, so the swamp fills the hollows
            // between them and their tops stand as forested islands: A4, Proposed)
            let lv = (q50 + (q65 - q50) * r).max(bf[k] - 1.0 + 2.0 * r).min(8.0);
            let z = f[k] + 1.2 * (fbm(x * PX / 50.0, y * PX / 50.0, sd + 168.0, 2) - 0.5);
            wg[k] = smoothc(lv + 1.5, lv - 0.5, z);
            // the mangrove reaches 250 to 450 m into the swamp's low ground, in one belt
            let reach = 12.5 + 10.0 * fbm(x / 0.5, y / 0.5, sd + 170.0, 3);
            if wg[k] > 0.5 && f64::from(dmg[k]) < reach {
                wg[k] = 0.0;
                cells[k].coast = 1;
            }
        } else if jungle[k] {
            // multi-convex rainforest country has its swampy creek floors instead (Atlas: no
            // wetland block where the jungle swamps are)
            wg[k] = 0.0;
        }
    }
    drop((jungle, n_low));
    if dbg {
        eprintln!("wetlands: coastal swamp tests (hot, wet, low relief, low coast, soft) {pc:?}");
        let c = |v: &[bool]| v.iter().filter(|&&b| b).count();
        let near_sea = (0..n).filter(|&k| ok[k] && ds[k] < 60.0).count();
        let low_sea = (0..n)
            .filter(|&k| ok[k] && ds[k] < 60.0 && f[k] < 8.0)
            .count();
        let wet_sea = (0..n)
            .filter(|&k| ok[k] && ds[k] < 60.0 && wg[k] > 0.5)
            .count();
        eprintln!(
            "wetlands: soft {} near sea {near_sea} low {low_sea} wet {wet_sea} coastal swamp {}",
            c(&soft),
            c(&pri)
        );
    }
    let wg = blur5(&wg, nx, ny, 4);
    drop(bf);
    tm.tick("swamp, mangrove, blur");
    // the regional fall of the ground, for the pattern's direction
    let down = |x: f64, y: f64| {
        let h = 0.4;
        let e = |x: f64, y: f64| cubic(&g.e, g.n, x / gk - 0.5, y / gk - 0.5);
        let (gx, gy) = (e(x + h, y) - e(x - h, y), e(x, y + h) - e(x, y - h));
        // a gentle regional drift where the ground is level
        let a0 = 6.283 * fbm(x / 6.0, y / 6.0, sd + 6.0, 2);
        let s = 1e-4;
        (-gy + s * a0.sin()).atan2(-gx + s * a0.cos())
    };
    // WET_KIND=coast|bog|swamp|ilmen|flood|pripri forces the kind, for review (the Atlas `o.wetKind`)
    let forced = std::env::var("WET_KIND").ok().and_then(|v| {
        ["coast", "bog", "swamp", "ilmen", "flood", "pripri"]
            .iter()
            .position(|&s| s == v)
            .map(|i| i as u8 + 1)
    });
    tm.tick("pattern direction");
    let parts = super::detail::par_cells(nx, ny, |i, j| -> (u8, bool, f32, bool) {
        let k = j * nx + i;
        let gate = if pri[k] {
            1.0
        } else {
            smoothc(120.0, 280.0, n_wet[k])
        };
        let wv = (wg[k] - 0.5) / 0.1 + 10.0 * (gate - 1.0);
        if wv < -2.0 {
            return (0, false, -9.0, false);
        }
        let (x, y) = pos(k);
        let (p, t) = clim_t[k];
        // the kind
        // the climate read through a noise at three scales (2 km, 600 m, 150 m), so where it
        // crosses a kind's threshold the kinds meet in scattered, interfingering patches, never
        // along one line (W64; unblended patches: user, 11 Dec)
        let tw = t
            + 0.8 * (fbm(x / 2.0, y / 2.0, sd + 1.0, 2) - 0.5)
            + 0.6 * (fbm(x / 0.6, y / 0.6, sd + 180.0, 3) - 0.5)
            + 0.3 * (fbm(x / 0.15, y / 0.15, sd + 181.0, 2) - 0.5);
        let pw = p
            + 300.0 * (fbm(x / 0.6, y / 0.6, sd + 182.0, 3) - 0.5)
            + 150.0 * (fbm(x / 0.15, y / 0.15, sd + 183.0, 2) - 0.5);
        let iw = fbm(x / 8.0, y / 8.0, sd + 2.0, 2)
            + 0.12 * (fbm(x / 0.6, y / 0.6, sd + 184.0, 3) - 0.5)
            + 0.06 * (fbm(x / 0.15, y / 0.15, sd + 185.0, 2) - 0.5);
        let kind = if let Some(f) = forced {
            f
        } else if pri[k] {
            PRIPRI
        } else if n_sea[k] > 0.3 * n_wet[k] && soft[k] && f[k] < 8.0 {
            COAST
        } else if tw < 4.0 {
            BOG
        } else if tw > 15.0 && pw > 1100.0 {
            SWAMP
        } else if pw < 750.0 && d30[k] < 100.0 && iw < 0.55 {
            ILMEN
        } else {
            FLOOD
        };
        // its direction: down the regional slope, near west-east for the long lakes; turned
        // in steps of π/8 and blended, so each step's pattern is the same over the world
        let a = if kind == ILMEN {
            1.4 * (fbm(x / 10.0, y / 10.0, sd + 3.0, 2) - 0.5)
        } else {
            down(x, y)
        };
        let st = std::f64::consts::PI / 8.0;
        let s = a.rem_euclid(std::f64::consts::PI) / st;
        let (a0, tw1) = (s.floor(), s - s.floor());
        let (xp, yp) = (x * PX, y * PX);
        let (n0, m0) = noises(kind, xp, yp, a0 * st, sd);
        let (n1, m1) = noises(kind, xp, yp, (a0 + 1.0) * st, sd);
        let nrm = ((1.0 - tw1).powi(2) + tw1.powi(2)).sqrt();
        let nz = 0.5 + ((1.0 - tw1) * (n0 - 0.5) + tw1 * (n1 - 0.5)) / nrm;
        let tn = 0.5 + ((1.0 - tw1) * (m0 - 0.5) + tw1 * (m1 - 0.5)) / nrm;
        let (_, _, thr0) = spec(kind);
        let thr = thr0
            - if kind == COAST {
                0.11 * smoothc(45.0, 0.0, f64::from(ds[k]))
            } else {
                0.0
            };
        let (dp10, wp10) = (f64::from(d10[k]) * 4.0, f64::from(w10[k]) / 5.0);
        let big = wp10 > 2.0 && dp10 < 200.0;
        let off_r = if big {
            (dp10 - wp10 / 2.0 - 10.0) / 4.0
        } else {
            1.0
        };
        let wpf = ((nz - thr) / 0.025).min(wv).min(off_r);
        let wsf = if matches!(kind, BOG | ILMEN | PRIPRI) {
            -1.0
        } else {
            ((nz - thr + 0.07) / 0.02)
                .min((thr - nz) / 0.02 + 1.0)
                .min(wv)
        };
        let mut wtf = if matches!(kind, SWAMP | FLOOD | BOG) {
            ((tn - if kind == BOG { 0.52 } else { 0.6 }) / 0.03)
                .min(wv + 1.0)
                .min(-wpf)
        } else {
            -1.0
        };
        // wooded levees along a big river
        if kind != COAST && kind != BOG && big {
            let dlv = dp10 - wp10 / 2.0;
            if dlv > 1.0 && dlv < 9.0 && wv > -1.0 {
                wtf = wtf.max(((9.0 - dlv) / 2.0).min((dlv - 1.0) / 1.5));
            }
        }
        let wmf = wv.min(-wpf).min(-wtf).min(if kind == ILMEN {
            (nz - thr + 0.09) / 0.02
        } else {
            1.0
        });
        let part = if wpf > 0.0 {
            0
        } else if wsf > 0.25 {
            FLAT
        } else if wtf > 0.25 {
            ISLAND
        } else if wmf > 0.0 {
            MARSH
        } else {
            return (0, false, wpf as f32, matches!(kind, COAST | PRIPRI));
        };
        (
            kind * 4 + part,
            wpf > 0.0,
            wpf as f32,
            matches!(kind, COAST | PRIPRI),
        )
    });
    drop((clim_t, n_wet, n_sea, d30, pri, soft, f));
    tm.tick("kinds per cell");
    let creeks = tidal_creeks(cells, &parts, &wg, &ds, &d10, &w10, blk, sd, wt);
    tm.tick("tidal creeks");
    let (mut n_pond, mut n_part) = (0usize, 0usize);
    for (c, &(w, pond, _, _)) in cells.iter_mut().zip(&parts) {
        if c.water != DRY {
            continue;
        }
        if pond {
            c.water = POND;
            n_pond += 1;
        }
        // (a seasonal lake keeps its floor: B6)
        if w != 0 && kind(c.wet) != LAGUNA {
            c.wet = w;
            n_part += 1;
        }
    }
    if g.version >= 8 {
        peat(g, cells, nx, ny, &pos, sd);
        tm.tick("raised bogs");
    }
    if std::env::var("WET_DBG").is_ok() {
        eprintln!(
            "wetlands: {n_part} wet cells, {n_pond} pond cells, {} tidal creeks",
            creeks.len()
        );
    }
    creeks
}

/// Raised bogs and palsas (v8, Proposed). In cool, wet land the peat of a bog grows above the
/// ground water: a low dome, 3 to 6 m high in its middle, falling to its wet edge and to the
/// streams through it. In frozen land the peat freezes from below instead: palsas, mounds of 1
/// to 6 m with bushes on them, stand among the wet hollows.
fn peat(
    g: &Global,
    cells: &mut [CellOut],
    nx: usize,
    ny: usize,
    pos: &(dyn Fn(usize) -> (f64, f64) + Sync),
    sd: f64,
) {
    let bog = |c: &CellOut| {
        kind(c.wet) == BOG && matches!(c.water, DRY | POND) && c.ice == 0 && c.wet != 0
    };
    if !cells.iter().any(bog) {
        return;
    }
    let src: Vec<Option<f32>> = cells.iter().map(|c| (!bog(c)).then_some(0.0)).collect();
    let edge = chamfer(&src, nx, ny).0;
    let rise: Vec<f32> = par_fill(nx * ny, |k| {
        if !bog(&cells[k]) {
            return 0.0;
        }
        let (x, y) = pos(k);
        let gk = g.m / 1000.0;
        let at = |v: &[f32], x: f64, y: f64| lin(v, g.n, x / gk - 0.5, y / gk - 0.5);
        let t = at(&g.t, x, y) - 6.5 * (f64::from(cells[k].e) - at(&g.t_at, x, y)).max(0.0);
        let d = (f64::from(edge[k]) * CELL_KM).min(0.4);
        let tn = t + 1.2 * (fbm(x / 0.8, y / 0.8, sd + 3882.0, 2) - 0.5);
        let dome = smoothc(-1.5, 0.0, tn)
            * smoothc(500.0, 800.0, at(&g.p_eff, x, y))
            * (0.003 + 0.004 * fbm(x / 3.0, y / 3.0, sd + 3883.0, 2))
            * (1.0 - (-(d / 0.13).powf(1.4)).exp());
        let palsa = smoothc(-0.5, -2.0, tn)
            * smoothc(0.02, 0.07, d)
            * 0.007
            * smoothc(0.56, 0.74, fbm(x / 0.09, y / 0.09, sd + 3884.0, 2))
            * f64::from(u8::from(cells[k].water == DRY));
        (dome + palsa) as f32
    });
    for (c, r) in cells.iter_mut().zip(&rise) {
        c.e += r;
    }
}

/// Tidal creeks (Atlas ~3841): on lagoon marsh and the coastal swamp, from the sea into the
/// marsh, branching, meandering, wider toward the sea. Routed on the ground roughened by a few
/// metres; a creek starts where 30 cells (1.2 ha) drain to it and runs down to the sea, the
/// big river or dry ground; widths 3.5 m to 45 m; drawn only. Pieces crossing ponds, lakes or
/// the sea are left out.
#[allow(clippy::too_many_arguments)]
fn tidal_creeks(
    cells: &[CellOut],
    parts: &[(u8, bool, f32, bool)],
    wg: &[f64],
    ds: &[f32],
    d10: &[f32],
    w10: &[f32],
    blk: super::detail::Area,
    sd: f64,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
) -> Vec<Vec<RPoint>> {
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    let n = nx * ny;
    if !parts.iter().any(|p| p.3) {
        return Vec::new();
    }
    let pos = |k: usize| {
        (
            (cx0 + k % nx) as f64 * CELL_KM + CELL_KM / 2.0,
            (cy0 + k / nx) as f64 * CELL_KM + CELL_KM / 2.0,
        )
    };
    let fz: Vec<f64> = par_fill(n, |k| {
        let (x, y) = pos(k);
        f64::from(cells[k].e) + 0.0025 * (fbm(x * PX / 22.0, y * PX / 22.0, sd + 166.0, 3) - 0.5)
    });
    let out: Vec<u8> = (0..n)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            u8::from(cells[k].water == SEA || i == 0 || j == 0 || i == nx - 1 || j == ny - 1)
        })
        .collect();
    let rt = super::detail::route(&fz, &out, nx, ny, wt);
    let a = super::detail::area(&rt);
    let ca = 30.0f32;
    // a cell feeds `q` when it routes there with a creek's catchment
    let mut fed = vec![false; n];
    for k in 0..n {
        let r = rt.r[k] as usize;
        if r != k && a[k] >= ca {
            fed[r] = true;
        }
    }
    let near_big = |k: usize| {
        let wp = f64::from(w10[k]) / 5.0;
        wp > 2.0 && f64::from(d10[k]) * 4.0 < wp / 2.0 + 1.0
    };
    let mut seen = vec![false; n];
    let mut creeks = Vec::new();
    for q in 0..n {
        if a[q] < ca || wg[q] < 0.55 || !parts[q].3 || ds[q] > 90.0 || fed[q] {
            continue;
        }
        let mut pts: Vec<(f64, f64, f64)> = Vec::new();
        let mut c = q;
        for _ in 0..300 {
            let (x, y) = pos(c);
            pts.push((x * PX, y * PX, f64::from(a[c])));
            if seen[c] || cells[c].water == SEA || wg[c] < 0.3 || near_big(c) {
                break;
            }
            seen[c] = true;
            let r = rt.r[c] as usize;
            if r == c {
                break;
            }
            c = r;
        }
        if pts.len() < 6 {
            continue;
        }
        let m = pts.len();
        for _ in 0..4 {
            pts = (0..m)
                .map(|i| {
                    if i == 0 || i == m - 1 {
                        pts[i]
                    } else {
                        (
                            (pts[i - 1].0 + 2.0 * pts[i].0 + pts[i + 1].0) / 4.0,
                            (pts[i - 1].1 + 2.0 * pts[i].1 + pts[i + 1].1) / 4.0,
                            pts[i].2,
                        )
                    }
                })
                .collect();
        }
        // the line moved sideways in slow bends, more for wider creeks (px)
        let mut acc = 0.0;
        let mut run: Vec<RPoint> = Vec::new();
        for i in 0..m {
            let (pa, pb) = (pts[i.saturating_sub(1)], pts[(i + 1).min(m - 1)]);
            let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
            let dl = dx.hypot(dy).max(1e-9);
            let w = (0.7 + 0.55 * (pts[i].2 / f64::from(ca) + 1.0).log2()).min(9.0);
            if i > 0 {
                acc += (pts[i].0 - pts[i - 1].0).hypot(pts[i].1 - pts[i - 1].1);
            }
            let off = w.max(0.9) * 1.6 * (acc / (9.0 + 5.0 * w)).sin() * smoothc(0.0, 8.0, acc);
            let (x, y) = (
                (pts[i].0 - dy / dl * off) / PX,
                (pts[i].1 + dx / dl * off) / PX,
            );
            let (ci, cj) = (
                ((x / CELL_KM).floor() as i64 - cx0 as i64).clamp(0, nx as i64 - 1) as usize,
                ((y / CELL_KM).floor() as i64 - cy0 as i64).clamp(0, ny as i64 - 1) as usize,
            );
            let ck = cj * nx + ci;
            let wc = cells[ck].water;
            if parts[ck].1 || wc == SEA || wc == LAKE {
                if run.len() > 4 {
                    creeks.push(std::mem::take(&mut run));
                }
                run.clear();
            } else {
                run.push(RPoint {
                    x,
                    y,
                    z: f64::from(cells[ck].e),
                    w: w * 5.0,
                    f: 1.0,
                });
            }
        }
        if run.len() > 4 {
            creeks.push(run);
        }
    }
    creeks
}

/// Seasonal lakes (B6; user, 14 and 15 Dec): the kind of a seasonal lake's floor.
pub const LAGUNA: u8 = 7;
/// The seasonal lakes' candidate grid, km.
const LAG_STEP: f64 = 1.1;

/// A seasonal lake's place (km) and half length (km), from the world alone: (x, y, rx).
fn laguna_at(g: &Global, i: f64, j: f64, s: f64) -> Option<(f64, f64, f64)> {
    use super::noise::h2;
    let gk = g.m / 1000.0;
    let x = (i + 0.2 + 0.6 * h2(i, j, s)) * LAG_STEP;
    let y = (j + 0.2 + 0.6 * h2(i, j, s + 1.0)) * LAG_STEP;
    if x < 0.0 || y < 0.0 {
        return None;
    }
    let gc = ((y / gk) as usize).min(g.n - 1) * g.n + ((x / gk) as usize).min(g.n - 1);
    let (p, relief) = (f64::from(g.p_eff[gc]), f64::from(g.relief[gc]));
    // dry plains: 130 to 700 mm, low relief; more in some regions of about 8 km than in others
    let dry = smoothc(130.0, 260.0, p) * smoothc(700.0, 420.0, p) * smoothc(0.5, 0.2, relief);
    let region = 0.3 + 1.4 * smoothc(0.3, 0.7, fbm(x / 8.0, y / 8.0, s + 7.0, 2));
    // many small ones, a few large (about 100 m to 2 km long)
    (h2(i, j, s + 2.0) <= 0.7 * dry * region)
        .then(|| (x, y, 0.06 + 0.54 * h2(i, j, s + 3.0).powi(3)))
}

/// Seasonal lakes: shallow closed hollows on dry plains (130 to 700 mm of rain), full after rain
/// and often dry. Small or large, always shallow, with crooked, noisy outlines (user, 15 Dec,
/// after maps of salty high plains). Levelled into the ground before the streams are traced, a
/// little under the lowest point of the rim, so the shore is a contour. Only where no stream
/// already runs: they gather the local rain. Returns the floor cells (sinks for the streams).
pub fn lagunas(
    g: &Global,
    cells: &mut [CellOut],
    blk: super::detail::Area,
    sd: f64,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
) -> Vec<usize> {
    use super::noise::h2;
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    let n = nx * ny;
    let ck = CELL_KM;
    let (x0, y0) = (cx0 as f64 * ck, cy0 as f64 * ck);
    let (x1, y1) = (x0 + nx as f64 * ck, y0 + ny as f64 * ck);
    let s = sd + 3317.0;
    let (i0, j0) = ((x0 / LAG_STEP) as i64, (y0 / LAG_STEP) as i64);
    let (i1, j1) = ((x1 / LAG_STEP) as i64 + 1, (y1 / LAG_STEP) as i64 + 1);
    let mut cand = Vec::new();
    for j in j0..j1 {
        for i in i0..i1 {
            let Some((x, y, rx)) = laguna_at(g, i as f64, j as f64, s) else {
                continue;
            };
            // the larger of two close ones stays (decided from the world alone: no seams)
            let beaten = (-2..=2).any(|dj| {
                (-2..=2).any(|di| {
                    (di, dj) != (0, 0)
                        && laguna_at(g, (i + di) as f64, (j + dj) as f64, s).is_some_and(
                            |(a, b, r)| r > rx && (a - x).hypot(b - y) < 1.6 * (r + rx),
                        )
                })
            });
            if !beaten {
                cand.push((i as f64, j as f64, x, y, rx));
            }
        }
    }
    if cand.is_empty() {
        return Vec::new();
    }
    // the drainage, to keep off streams
    let out: Vec<u8> = (0..n)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            u8::from(cells[k].water != DRY || i == 0 || j == 0 || i == nx - 1 || j == ny - 1)
        })
        .collect();
    let ev: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
    let acc = super::detail::area(&super::detail::route(&ev, &out, nx, ny, wt));
    let mut floor = Vec::new();
    for (fi, fj, x, y, rx0) in cand {
        let (ci, cj) = (((x - x0) / ck) as i64, ((y - y0) / ck) as i64);
        let ang = std::f64::consts::PI * h2(fi, fj, s + 5.0);
        let (ca, sa) = (ang.cos(), ang.sin());
        let slim = 0.35 + 0.4 * h2(fi, fj, s + 4.0);
        // a second, smaller basin off one end makes many of them crooked
        let (lx, ly) = (
            0.55 + 0.4 * h2(fi, fj, s + 10.0),
            1.4 * (h2(fi, fj, s + 11.0) - 0.5),
        );
        let lr = 0.3 + 0.35 * h2(fi, fj, s + 12.0);
        // where the ground is not level enough for the whole lake, a smaller one
        for size in [1.0, 0.7, 0.5, 0.35] {
            let rx = rx0 * size;
            if rx < 0.05 {
                break;
            }
            let reach = (rx * 2.3 / ck).ceil() as i64 + 3;
            // the whole footprint inside the sheet
            if ci <= reach
                || cj <= reach
                || ci + reach + 1 >= nx as i64
                || cj + reach + 1 >= ny as i64
            {
                continue;
            }
            // the outline: under 1 inside, its coordinates warped at the lake's own scale and
            // its edge frayed at 250, 80 and 40 m
            let foot: Vec<(usize, f64)> = (cj - reach..=cj + reach)
                .flat_map(|jj| (ci - reach..=ci + reach).map(move |ii| (ii, jj)))
                .filter_map(|(ii, jj)| {
                    let (wx, wy) = (x0 + (ii as f64 + 0.5) * ck, y0 + (jj as f64 + 0.5) * ck);
                    let l = 0.9 * rx;
                    let dx = wx - x + 1.3 * rx * (fbm(wx / l, wy / l, s + 13.0, 2) - 0.5);
                    let dy = wy - y + 1.3 * rx * (fbm(wx / l, wy / l, s + 14.0, 2) - 0.5);
                    let (u, v) = ((dx * ca + dy * sa) / rx, (dy * ca - dx * sa) / rx);
                    let r = u.hypot(v / slim).min((u - lx).hypot(v - ly) / lr);
                    let fray = 0.6 * (fbm(wx / 0.25, wy / 0.25, s + 8.0, 2) - 0.5)
                        + 0.7 * (fbm(wx / 0.08, wy / 0.08, s + 9.0, 2) - 0.5);
                    let r = r + fray;
                    (r < 1.7).then_some((jj as usize * nx + ii as usize, r))
                })
                .collect();
            let e = |cells: &[CellOut], k: usize| f64::from(cells[k].e);
            // open, dry, nearly level ground with no stream
            let (mut lo, mut hi) = (f64::MAX, f64::MIN);
            let ok = foot.iter().filter(|f| f.1 < 1.3).all(|&(k, r)| {
                let c = &cells[k];
                if r < 1.0 {
                    lo = lo.min(e(cells, k));
                    hi = hi.max(e(cells, k));
                }
                let sl = (e(cells, k + 1) - e(cells, k - 1))
                    .hypot(e(cells, k + nx) - e(cells, k - nx))
                    / (2.0 * ck);
                c.water == DRY
                    && c.ice == 0
                    && c.dune <= 0.5
                    && !c.pan
                    && c.wet == 0
                    && c.bad == 0
                    && sl <= 0.05
                    && f64::from(acc[k]) * ck * ck <= 0.6
            });
            if !ok || lo > hi || hi - lo > 0.006 {
                continue;
            }
            let fl: Vec<usize> = foot.iter().filter(|f| f.1 < 1.0).map(|f| f.0).collect();
            if fl.len() < 8 {
                continue;
            }
            // the level: a little under the lowest ground round the shore
            let rim = foot
                .iter()
                .filter(|f| f.1 >= 1.0)
                .map(|f| e(cells, f.0))
                .fold(f64::MAX, f64::min);
            let level = rim.min(hi) - 0.0005;
            for &(k, r) in &foot {
                if r < 1.0 {
                    cells[k].e = level as f32;
                    cells[k].wet = LAGUNA * 4 + FLAT;
                } else {
                    // the land comes down gently to the shore: no bank on the higher side
                    let t = 0.2 + 0.8 * smoothc(1.0, 1.7, r);
                    cells[k].e = (level + (e(cells, k) - level) * t) as f32;
                }
            }
            floor.extend(fl);
            break;
        }
    }
    floor
}
