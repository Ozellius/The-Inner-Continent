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
use super::global::{Global, cubic};
use super::js::smoothc;
use super::noise::fbm;
use super::rivers::Network;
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
        let mut b = a.clone();
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let k = j * nx + i;
                b[k] = (4.0 * a[k] + a[k - 1] + a[k + 1] + a[k - nx] + a[k + nx]) / 8.0;
            }
        }
        a = b;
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

/// Sums over a (2 WIN + 1)² window, from an integral image.
fn window_sum(v: &[f64], nx: usize, ny: usize) -> Vec<f64> {
    let mut s = vec![0.0; (nx + 1) * (ny + 1)];
    for j in 0..ny {
        let mut row = 0.0;
        for i in 0..nx {
            row += v[j * nx + i];
            s[(j + 1) * (nx + 1) + i + 1] = s[j * (nx + 1) + i + 1] + row;
        }
    }
    let mut o = vec![0.0; nx * ny];
    for j in 0..ny {
        let (b0, b1) = (j.saturating_sub(WIN), (j + WIN + 1).min(ny));
        for i in 0..nx {
            let (a0, a1) = (i.saturating_sub(WIN), (i + WIN + 1).min(nx));
            o[j * nx + i] = s[b1 * (nx + 1) + a1] - s[b0 * (nx + 1) + a1] - s[b1 * (nx + 1) + a0]
                + s[b0 * (nx + 1) + a0];
        }
    }
    o
}

/// Height quantiles (m) of the 100 m ground within 2 km, on a 0.5 km lattice of world points
/// (the Atlas: the sheet's 50% and 8% heights), read bilinearly.
struct Quant {
    i0: i64,
    j0: i64,
    m: usize,
    q50: Vec<f64>,
    q08: Vec<f64>,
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
        let mut buf: Vec<f32> = Vec::new();
        for b in 0..m {
            for a in 0..m {
                let (x, y) = (
                    (i0 + a as i64) as f64 * QSTEP,
                    (j0 + b as i64) as f64 * QSTEP,
                );
                let (ci, cj) = ((x / gk) as i64, (y / gk) as i64);
                buf.clear();
                for jj in (cj - r).max(0)..(cj + r + 1).min(g.n as i64) {
                    for ii in (ci - r).max(0)..(ci + r + 1).min(g.n as i64) {
                        buf.push(g.e[jj as usize * g.n + ii as usize]);
                    }
                }
                if buf.is_empty() {
                    continue;
                }
                let at = |buf: &mut Vec<f32>, q: f64| {
                    let k = ((buf.len() - 1) as f64 * q).round() as usize;
                    *buf.select_nth_unstable_by(k, f32::total_cmp).1 as f64 * 1000.0
                };
                q50[b * m + a] = at(&mut buf, 0.5);
                q08[b * m + a] = at(&mut buf, 0.08);
            }
        }
        Quant {
            i0,
            j0,
            m,
            q50,
            q08,
        }
    }

    fn at(&self, x: f64, y: f64) -> (f64, f64) {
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
        (l(&self.q50), l(&self.q08))
    }
}

/// The Atlas pattern scales (along × across, px) and threshold of each kind.
fn spec(kind: u8) -> (f64, f64, f64) {
    match kind {
        COAST => (70.0, 70.0, 0.5),
        BOG => (10.0, 34.0, 0.62),
        SWAMP => (40.0, 40.0, 0.66),
        ILMEN => (110.0, 16.0, 0.6),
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
/// the streams (drawn only: no stream is rerouted).
#[allow(clippy::too_many_arguments)]
pub fn build(
    g: &Global,
    net: &Network,
    cells: &mut [CellOut],
    cx0: usize,
    cy0: usize,
    nx: usize,
    ny: usize,
    sd: f64,
) {
    let n = nx * ny;
    if nx < 3 || ny < 3 {
        return;
    }
    let sd = sd + 1700.0;
    let pos = |k: usize| {
        (
            (cx0 + k % nx) as f64 * CELL_KM + CELL_KM / 2.0,
            (cy0 + k / nx) as f64 * CELL_KM + CELL_KM / 2.0,
        )
    };
    let gk = g.m / 1000.0;
    let at = |v: &[f32], x: f64, y: f64| lin(v, g.n, x / gk - 0.5, y / gk - 0.5);
    // a quick exit: no wet climate anywhere near (samples every 200 m)
    let wet_climate = (0..n).step_by(10).any(|k| {
        let (x, y) = pos(k);
        let (p, t) = (at(&g.p, x, y), at(&g.t, x, y));
        t > -6.0 && p > if t < 4.0 { 300.0 } else { 400.0 }
    });
    if !wet_climate {
        return;
    }
    // heights, m, and the Atlas smoothed surface
    let f: Vec<f64> = cells.iter().map(|c| f64::from(c.e) * 1000.0).collect();
    let bf = blur5(&f, nx, ny, 9);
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
    let (x0, y0) = pos(0);
    let (x1, y1) = pos(n - 1);
    let quant = Quant::new(g, x0, y0, x1, y1);
    // the wet ground (Atlas Wg)
    let mut clim_t = vec![(0.0, 0.0); n];
    let mut wg = vec![0.0; n];
    let dbg = std::env::var("WET_DBG").is_ok();
    let mut st = [0usize; 5];
    for k in 0..n {
        let c = &cells[k];
        let (i, j) = (k % nx, k / nx);
        let (x, y) = pos(k);
        let p = at(&g.p, x, y);
        let t = at(&g.t, x, y) - 6.5 * (f64::from(c.e) - at(&g.t_at, x, y)).max(0.0);
        clim_t[k] = (p, t);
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
            continue;
        }
        let sl =
            ((bf[k + 1] - bf[k - 1]).hypot(bf[k + nx] - bf[k - nx])) / (2.0 * CELL_KM * 1000.0);
        let flat = smoothc(0.035, 0.01, sl);
        let hol = smoothc(-1.0, 3.0, bf[k] - f[k]);
        // distances in Atlas pixels (4 a cell), widths in pixels (5 m)
        let (dp10, wp10) = (f64::from(d10[k]) * 4.0, f64::from(w10[k]) / 5.0);
        let (dp3, wp3) = (f64::from(d3[k]) * 4.0, f64::from(w3[k]) / 5.0);
        let near_w = (smoothc(60.0, 10.0, f64::from(ds[k])) * smoothc(12.0, 3.0, f[k]))
            .max(smoothc(wp10 + 70.0, wp10 + 10.0, dp10) * if wp10 > 3.0 { 1.0 } else { 0.4 })
            .max(0.4 * smoothc(wp3 + 70.0, wp3 + 10.0, dp3))
            .max(if dl[k] <= 2.0 { 1.0 } else { 0.0 });
        let clim = if t < 4.0 {
            smoothc(300.0, 550.0, p)
        } else {
            smoothc(400.0, 800.0, p)
        };
        let (q50, q08) = quant.at(x, y);
        let low_r = smoothc(q50, q08, f[k]);
        let relief = 1000.0 * at(&g.relief, x, y);
        if dbg {
            st[0] += 1;
            st[1] += usize::from(flat > 0.5);
            st[2] += usize::from(near_w > 0.5);
            st[3] += usize::from(clim > 0.5);
            st[4] += usize::from(low_r > 0.5);
        }
        wg[k] = flat
            * clim
            * (0.3 + (0.28 + 0.2 * smoothc(600.0, 1200.0, p)) * smoothc(70.0, 25.0, relief))
                .max(near_w)
                .max(hol)
                .max(0.85 * low_r)
            * smoothc(-6.0, -2.0, t);
        // multi-convex rainforest country has its swampy creek floors instead (Atlas: no
        // wetland block where the jungle swamps are)
        if wg[k] > 0.0 && super::tropical::k(g, x, y) > super::tropical::K_MIN {
            wg[k] = 0.0;
        }
    }
    if dbg {
        eprintln!(
            "wetlands: land {} flat {} near water {} wet climate {} low {}",
            st[0], st[1], st[2], st[3], st[4]
        );
    }
    // enough wet ground around (Atlas: 500 wet cells on a sheet), and the share of it by the sea
    let wet: Vec<f64> = wg.iter().map(|&v| f64::from(u8::from(v > 0.5))).collect();
    let by_sea: Vec<f64> = (0..n)
        .map(|k| wet[k] * f64::from(u8::from(ds[k] < 60.0)))
        .collect();
    let n_wet = window_sum(&wet, nx, ny);
    let n_sea = window_sum(&by_sea, nx, ny);
    drop((wet, by_sea));
    let wg = blur5(&wg, nx, ny, 4);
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
    // WET_KIND=coast|bog|swamp|ilmen|flood forces the kind, for review (the Atlas `o.wetKind`)
    let forced = std::env::var("WET_KIND").ok().and_then(|v| {
        ["coast", "bog", "swamp", "ilmen", "flood"]
            .iter()
            .position(|&s| s == v)
            .map(|i| i as u8 + 1)
    });
    let parts = super::detail::par_cells(nx, ny, |i, j| -> (u8, bool) {
        let k = j * nx + i;
        let gate = smoothc(120.0, 280.0, n_wet[k]);
        let wv = (wg[k] - 0.5) / 0.1 + 10.0 * (gate - 1.0);
        if wv < -2.0 {
            return (0, false);
        }
        let (x, y) = pos(k);
        let (p, t) = clim_t[k];
        // the kind
        let tw = t + 0.8 * (fbm(x / 2.0, y / 2.0, sd + 1.0, 2) - 0.5);
        let kind = if let Some(f) = forced {
            f
        } else if n_sea[k] > 0.3 * n_wet[k] {
            COAST
        } else if tw < 4.0 {
            BOG
        } else if tw > 15.0 && p > 1100.0 {
            SWAMP
        } else if p < 750.0 && d30[k] < 100.0 && fbm(x / 8.0, y / 8.0, sd + 2.0, 2) < 0.55 {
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
        let wsf = if matches!(kind, BOG | ILMEN) {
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
            return (0, false);
        };
        (kind * 4 + part, wpf > 0.0)
    });
    let (mut n_pond, mut n_part) = (0usize, 0usize);
    for (c, &(w, pond)) in cells.iter_mut().zip(&parts) {
        if c.water != DRY {
            continue;
        }
        if pond {
            c.water = POND;
            n_pond += 1;
        }
        if w != 0 {
            c.wet = w;
            n_part += 1;
        }
    }
    if std::env::var("WET_DBG").is_ok() {
        eprintln!("wetlands: {n_part} wet cells, {n_pond} pond cells");
    }
}
