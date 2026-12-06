//! Karst (M1 step 2c-4c), ported from the Biome Atlas prototype.
//!
//! Tower karst (Atlas ~3201, landmark reference "Tower karst"): limestone under hot, heavy
//! rain, `towK = limestone × smooth(16, 21, T) × smooth(1100, 1700, P)` above 0.08: a field of
//! towers every 310 m, each jittered by up to ±125 m, 80 to 160 m across in radius, (70 to
//! 190 m) × towK high, steep-sided over flat floors. The Atlas adds them before its erosion and
//! lets them resist it; here they stand on the eroded ground (like the other landforms), so
//! erosion cannot wear them, and they open at every stream (water gaps).
//!
//! Dolines (Atlas ~3507, landmark reference "Limestone plateau with dolines and dry valleys"):
//! on limestone outside tower karst, about 3.4 per km² (the Atlas: 50 × limestone share per
//! sheet of 14.6 km², 110 m apart at least), 20 to 50 m across in radius, 8 m deep, on gentle
//! ground (slope under 0.25), never on a stream draining 1 km² or more, nor within 400 m of a
//! river. A doline is a sink: the hollows step leaves it open and the routed streams end in
//! it. One that would swallow more than 0.12 km² is filled back, so real streams carry on at
//! the surface (Atlas ~3758). A stream that ends in a doline sinks there: a swallow hole.

use super::global::{Global, cubic};
use super::js::smoothc;
use super::noise::h2;
use super::rivers::Network;
use super::v2;

/// Tower spacing, km (Atlas: 62 px of 5 m).
const TOWER_STEP: f64 = 0.31;
/// Doline candidate grid, km: one try per cell (Atlas: 900 random tries per sheet, 110 m
/// apart at least); kept with `DOLINE_KEEP`, so about 3.4 per km² on full limestone.
pub const DOLINE_STEP: f64 = 0.15;
pub const DOLINE_KEEP: f64 = 0.077;
/// Doline depth, km (Atlas: 8 m, Gaussian in the distance over the radius).
pub const DOLINE_DEPTH: f64 = 0.008;

/// Limestone share around a point (5 points 300 m apart), as for canyons.
fn lime_share(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    let n = g.n;
    let mut s = 0.0;
    for (dx, dy) in [(0.0, 0.0), (0.3, 0.0), (-0.3, 0.0), (0.0, 0.3), (0.0, -0.3)] {
        let i = (((x + dx) / gk).max(0.0) as usize).min(n - 1);
        let j = (((y + dy) / gk).max(0.0) as usize).min(n - 1);
        if g.lith[j * n + i] == v2::LIMESTONE {
            s += 0.2;
        }
    }
    s
}

/// Tower karst strength at (x, y) (Atlas towK).
pub fn tower_k(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    let t = cubic(&g.t, g.n, fx, fy);
    let p = cubic(&g.p, g.n, fx, fy);
    let k = smoothc(16.0, 21.0, t) * smoothc(1100.0, 1700.0, p);
    if k <= 0.0 {
        return 0.0;
    }
    lime_share(g, x, y) * k
}

/// The height the towers add at (x, y), km, on limestone (`rock`), with the water gaps.
pub fn tower(g: &Global, net: &Network, x: f64, y: f64, rock: u8, sd: f64) -> f64 {
    if rock != v2::LIMESTONE {
        return 0.0;
    }
    let tk = tower_k(g, x, y);
    if tk <= 0.08 {
        return 0.0;
    }
    let s = sd + 1200.0;
    let (gi, gj) = ((x / TOWER_STEP).floor(), (y / TOWER_STEP).floor());
    let mut add = 0.0f64;
    for dj in -1..=1 {
        for di in -1..=1 {
            let (i, j) = (gi + f64::from(di), gj + f64::from(dj));
            let tx = (i + 0.5 + (h2(i, j, s) - 0.5) * 0.8) * TOWER_STEP;
            let ty = (j + 0.5 + (h2(i, j, s + 1.0) - 0.5) * 0.8) * TOWER_STEP;
            let r = 0.08 + 0.08 * h2(i, j, s + 2.0);
            let d = (x - tx).hypot(y - ty);
            if d < r {
                let th = (0.07 + 0.12 * h2(i, j, s + 3.0)) * tk;
                add = add.max(th * (1.0 - d / r).powf(0.55));
            }
        }
    }
    if add > 0.0 {
        add *= 1.0 - super::landforms::gap(g, net, x, y, add);
    }
    add
}

/// A doline candidate of the grid cell (i, j): centre and radius, km, if one is drawn there
/// (limestone share and tower karst decide; the ground checks come in the detail pass).
pub fn doline_at(g: &Global, i: f64, j: f64, sd: f64) -> Option<(f64, f64, f64)> {
    let s = sd + 1210.0;
    let x = (i + 0.15 + 0.7 * h2(i, j, s)) * DOLINE_STEP;
    let y = (j + 0.15 + 0.7 * h2(i, j, s + 1.0)) * DOLINE_STEP;
    let ls = lime_share(g, x, y);
    if ls <= 0.1 || h2(i, j, s + 2.0) > DOLINE_KEEP * ls || tower_k(g, x, y) >= 0.3 {
        return None;
    }
    Some((x, y, 0.02 + 0.03 * h2(i, j, s + 3.0)))
}

/// A doline dug by the detail pass: centre and radius, km; the sink cell (index in the
/// sheet); whether a stream ends in it (a swallow hole).
#[derive(Clone, Copy, Debug)]
pub struct Doline {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub sink: usize,
    pub swallow: bool,
}

/// The doline step of the detail pass: digs the dolines into the cells and returns them.
#[allow(clippy::too_many_arguments)]
pub fn dolines(
    g: &Global,
    cells: &mut [super::tile::CellOut],
    cx0: usize,
    cy0: usize,
    nx: usize,
    ny: usize,
    sd: f64,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
) -> Vec<Doline> {
    use super::detail::{area, chamfer, route};
    use super::tile::{CELL_KM, DRY, RIVER, STREAM};
    let n = nx * ny;
    let ck = CELL_KM;
    let (x0, y0) = (cx0 as f64 * ck, cy0 as f64 * ck);
    let (x1, y1) = (x0 + nx as f64 * ck, y0 + ny as f64 * ck);
    let cell = |x: f64, y: f64| -> Option<usize> {
        let (i, j) = (((x - x0) / ck).floor(), ((y - y0) / ck).floor());
        (i >= 0.0 && j >= 0.0 && i < nx as f64 && j < ny as f64)
            .then(|| j as usize * nx + i as usize)
    };
    let e = |cells: &[super::tile::CellOut], k: usize| f64::from(cells[k].e);
    // candidates on limestone, gentle and dry ground
    let mut cand: Vec<(f64, f64, f64, usize)> = Vec::new();
    let (i0, j0) = (
        (x0 / DOLINE_STEP).floor() as i64,
        (y0 / DOLINE_STEP).floor() as i64,
    );
    let (i1, j1) = (
        (x1 / DOLINE_STEP).ceil() as i64,
        (y1 / DOLINE_STEP).ceil() as i64,
    );
    for j in j0..j1 {
        for i in i0..i1 {
            let Some((x, y, r)) = doline_at(g, i as f64, j as f64, sd) else {
                continue;
            };
            let Some(k) = cell(x, y) else { continue };
            let (ci, cj) = (k % nx, k / nx);
            if ci < 3 || cj < 3 || ci + 3 >= nx || cj + 3 >= ny {
                continue;
            }
            let c = &cells[k];
            if c.rock != v2::LIMESTONE || c.water != DRY || c.ice != 0 || c.dune > 0.5 {
                continue;
            }
            let sx = (e(cells, k + 1) - e(cells, k - 1)) / (2.0 * ck);
            let sy = (e(cells, k + nx) - e(cells, k - nx)) / (2.0 * ck);
            if sx.hypot(sy) > 0.25 {
                continue;
            }
            cand.push((x, y, r, k));
        }
    }
    if cand.is_empty() {
        return Vec::new();
    }
    // never within 400 m of a river (a big river crosses karst; it does not vanish into a hole)
    let mut dr = vec![1e9f64; n];
    let mut dummy = vec![0.0f64; n];
    for k in 0..n {
        if matches!(cells[k].water, RIVER | STREAM) {
            dr[k] = 0.0;
        }
    }
    chamfer(&mut dr, &mut dummy, nx, ny);
    // never on a stream that already drains 1 km² (the doline swallows only local rain)
    let out: Vec<u8> = (0..n)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            u8::from(cells[k].water != DRY || i == 0 || j == 0 || i == nx - 1 || j == ny - 1)
        })
        .collect();
    let ev: Vec<f64> = (0..n).map(|k| e(cells, k)).collect();
    let a0 = area(&route(&ev, &out, nx, ny, wt));
    let cell_km2 = ck * ck;
    let big = |a: &[f32], k: usize, rr: i64| {
        let (ci, cj) = ((k % nx) as i64, (k / nx) as i64);
        let mut m = 0.0f64;
        for dj in -rr..=rr {
            for di in -rr..=rr {
                let (ii, jj) = (ci + di, cj + dj);
                if ii >= 0 && jj >= 0 && ii < nx as i64 && jj < ny as i64 {
                    m = m.max(f64::from(a[jj as usize * nx + ii as usize]) * cell_km2);
                }
            }
        }
        m
    };
    cand.retain(|&(_, _, _, k)| dr[k] >= 0.4 && big(&a0, k, 1) < 1.0);
    // dig
    let dig = |cells: &mut [super::tile::CellOut], x: f64, y: f64, r: f64, sgn: f64| {
        let rr = (r * 2.5 / ck).ceil() as i64;
        let Some(k) = cell(x, y) else { return };
        let (ci, cj) = ((k % nx) as i64, (k / nx) as i64);
        for dj in -rr..=rr {
            for di in -rr..=rr {
                let (ii, jj) = (ci + di, cj + dj);
                if ii < 0 || jj < 0 || ii >= nx as i64 || jj >= ny as i64 {
                    continue;
                }
                let q = jj as usize * nx + ii as usize;
                let (qx, qy) = (x0 + (ii as f64 + 0.5) * ck, y0 + (jj as f64 + 0.5) * ck);
                let d = (qx - x).hypot(qy - y);
                if d < r * 2.5 && cells[q].water == DRY {
                    let v = DOLINE_DEPTH * (-(d / r).powi(2)).exp();
                    cells[q].e = (f64::from(cells[q].e) - sgn * v) as f32;
                }
            }
        }
    };
    for &(x, y, r, _) in &cand {
        dig(cells, x, y, r, 1.0);
    }
    // the sink: the lowest cell within the radius
    let sink_of = |cells: &[super::tile::CellOut], x: f64, y: f64, r: f64| -> usize {
        let k = cell(x, y).unwrap_or(0);
        let rr = (r / ck).ceil() as i64;
        let (ci, cj) = ((k % nx) as i64, (k / nx) as i64);
        let mut best = k;
        for dj in -rr..=rr {
            for di in -rr..=rr {
                let (ii, jj) = (ci + di, cj + dj);
                if ii >= 0 && jj >= 0 && ii < nx as i64 && jj < ny as i64 {
                    let q = jj as usize * nx + ii as usize;
                    if cells[q].e < cells[best].e {
                        best = q;
                    }
                }
            }
        }
        best
    };
    let mut dol: Vec<Doline> = cand
        .iter()
        .map(|&(x, y, r, _)| Doline {
            x,
            y,
            r,
            sink: sink_of(cells, x, y, r),
            swallow: false,
        })
        .collect();
    // a doline that would swallow more than 0.12 km² is filled back: real streams carry on
    let mut out2 = out.clone();
    for d in &dol {
        out2[d.sink] = 1;
    }
    let ev: Vec<f64> = (0..n).map(|k| e(cells, k)).collect();
    let a1 = area(&route(&ev, &out2, nx, ny, wt));
    let mut keep = Vec::with_capacity(dol.len());
    for d in dol.drain(..) {
        let rr = ((d.r * 1.6) / ck).ceil() as i64;
        if big(&a1, d.sink, rr) < 0.12 {
            keep.push(d);
        } else {
            dig(cells, d.x, d.y, d.r, -1.0);
        }
    }
    keep
}
