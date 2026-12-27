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
use super::noise::{fbm, h2};
use super::rivers::Network;
use super::v2;

/// Tower spacing, km (Atlas: 62 px of 5 m).
const TOWER_STEP: f64 = 0.31;
/// Doline candidate grid, km: one try per cell (Atlas: 900 random tries per sheet, 110 m
/// apart at least); kept with `DOLINE_KEEP`, so about 3.4 per km² on full limestone.
pub const DOLINE_STEP: f64 = 0.15;
pub const DOLINE_KEEP: f64 = 0.077 * DOLINE_GATHER;
/// More candidates, then most of those off the low ground dropped (dolines gather in hollows):
/// tuned so the count stays near the Atlas density.
const DOLINE_GATHER: f64 = 4.0;
/// The ring that tells a low spot, cells (Atlas: 18 px of 5 m = 90 m; 4.5 cells, rounded).
const LOW_CELLS: usize = 5;
/// Doline depth, km, for a radius, km: a third of the radius, 8 m at least, 45 m at most (E6
/// review, Proposed; the Atlas dug 8 m whatever the size).
pub fn doline_depth(r: f64) -> f64 {
    (r * 0.33).clamp(0.008, 0.045)
}

/// Limestone share around a point, with no volcanic apron over it (the geology model).
fn lime_share(g: &Global, x: f64, y: f64) -> f64 {
    super::geology::allow(super::geology::Feature::TowerKarst, &g.geo.at(x, y))
}

/// Tower karst strength at (x, y) (Atlas towK).
pub fn tower_k(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    let t = cubic(&g.t, g.n, fx, fy);
    let p = cubic(&g.p_eff, g.n, fx, fy);
    let k = smoothc(16.0, 21.0, t) * smoothc(1100.0, 1700.0, p);
    if k <= 0.0 {
        return 0.0;
    }
    // only in a tower-karst plain (landscape units, TRANSMISSION 345): never on a high ridge
    let k = lime_share(g, x, y) * k;
    g.units.times_soft(k, super::units::TOWER_IN, x, y)
}

/// Cone karst strength at (x, y) (landscape units, TRANSMISSION 345; Proposed): a karst upland
/// under hot, heavy rain weathers into packed rounded cones on a common rock base (cockpit or
/// peak-cluster karst), where a low plain near base level grows towers instead. The warmth is
/// read at the ground's real height.
pub fn cone_k(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    let t =
        cubic(&g.t, g.n, fx, fy) - 6.5 * (cubic(&g.e, g.n, fx, fy) - cubic(&g.t_at, g.n, fx, fy));
    let p = cubic(&g.p_eff, g.n, fx, fy);
    let k = smoothc(17.0, 21.0, t) * smoothc(1300.0, 1900.0, p);
    if k <= 0.0 {
        return 0.0;
    }
    let k = lime_share(g, x, y) * k;
    g.units.times_soft(k, CONE_IN, x, y)
}

const CONE_IN: u16 = super::units::set(&[super::units::KARST]);
/// Cone spacing, km: packed closer than towers, their feet touching.
const CONE_STEP: f64 = 0.22;

/// How far (dx, dy) lies inside a hill of the lattice point (i, j), as a share of its edge
/// (under 1 inside): not a disc (user, 13 Dec, from French Guiana maps: hilltops are irregular,
/// lobed, often elongated, packed into clusters with spurs). Each hill is stretched along its
/// own direction (up to about 2.2 : 1), its outline has two to four lobes, and about a third
/// have a second, smaller lobe off to one side (a spur, or two hills grown together).
fn hill_rho(dx: f64, dy: f64, i: f64, j: f64, s: f64, r0: f64) -> f64 {
    let h = |q: f64| h2(i, j, s + q);
    let one = |dx: f64, dy: f64, r: f64, q: f64| {
        let e = 1.0 + 1.2 * h(q + 6.0) * h(q + 6.0);
        let (sa, ca) = libm::sincos(std::f64::consts::PI * h(q + 7.0));
        let (u, v) = (dx * ca + dy * sa, -dx * sa + dy * ca);
        let d = (u / e.sqrt()).hypot(v * e.sqrt());
        let ang = libm::atan2(v, u);
        let k = 2.0 + (3.0 * h(q + 8.0)).floor();
        let amp = 0.1 + 0.16 * h(q + 9.0);
        let ph = 6.2832 * h(q + 10.0);
        let rr = r
            * (1.0
                + amp * libm::sin(k * ang + ph)
                + 0.5 * amp * libm::sin((k + 1.0) * ang + 2.0 * ph));
        d / rr.max(1e-6)
    };
    let mut rho = one(dx, dy, r0, 0.0);
    if h(11.0) < 0.35 {
        let (sa, ca) = libm::sincos(6.2832 * h(12.0));
        let off = (0.5 + 0.3 * h(13.0)) * r0;
        rho = rho.min(one(
            dx - off * ca,
            dy - off * sa,
            (0.5 + 0.25 * h(14.0)) * r0,
            20.0,
        ));
    }
    rho
}

/// The height the towers (or cones) add at (x, y), km, on limestone (`rock`), with the water
/// gaps.
pub fn tower(g: &Global, net: &Network, x: f64, y: f64, rock: u8, sd: f64) -> f64 {
    if rock != v2::LIMESTONE {
        return 0.0;
    }
    let mut add = 0.0f64;
    // where the hills crowd into massifs and where they open out (about 1.2 km)
    let crowd = |x: f64, y: f64, q: f64| smoothc(0.35, 0.7, fbm(x / 1.2, y / 1.2, sd + q, 3));
    // cones: rounded, 60 to 190 m in radius, 40 to 100 m high, steepest at mid-height
    let ck = cone_k(g, x, y);
    if ck > 0.08 {
        let s = sd + 1220.0;
        let (gi, gj) = ((x / CONE_STEP).floor(), (y / CONE_STEP).floor());
        for dj in -2..=2 {
            for di in -2..=2 {
                let (i, j) = (gi + f64::from(di), gj + f64::from(dj));
                let cx = (i + 0.5 + (h2(i, j, s) - 0.5) * 0.8) * CONE_STEP;
                let cy = (j + 0.5 + (h2(i, j, s + 1.0) - 0.5) * 0.8) * CONE_STEP;
                if (x - cx).abs() > 0.45 || (y - cy).abs() > 0.45 {
                    continue;
                }
                let c = crowd(cx, cy, 1225.0);
                let r = (0.06 + 0.07 * h2(i, j, s + 2.0).powf(1.5)) * (0.8 + 0.6 * c);
                let rho = hill_rho(x - cx, y - cy, i, j, s, r);
                if rho < 1.0 {
                    let ch = (0.04 + 0.06 * h2(i, j, s + 3.0)) * ck * (0.7 + 0.5 * c);
                    let q = 1.0 - rho * rho;
                    add = add.max(ch * q * q.sqrt());
                }
            }
        }
    }
    let tk = tower_k(g, x, y);
    if tk > 0.08 {
        let s = sd + 1200.0;
        let (gi, gj) = ((x / TOWER_STEP).floor(), (y / TOWER_STEP).floor());
        for dj in -2..=2 {
            for di in -2..=2 {
                let (i, j) = (gi + f64::from(di), gj + f64::from(dj));
                let tx = (i + 0.5 + (h2(i, j, s) - 0.5) * 0.9) * TOWER_STEP;
                let ty = (j + 0.5 + (h2(i, j, s + 1.0) - 0.5) * 0.9) * TOWER_STEP;
                if (x - tx).abs() > 0.55 || (y - ty).abs() > 0.55 {
                    continue;
                }
                // crowded into massifs in places, scattered small towers over open plain in
                // others; mostly small, a few large
                let c = crowd(tx, ty, 1205.0);
                if h2(i, j, s + 6.0) > 0.6 + 0.4 * c {
                    continue;
                }
                let r = (0.06 + 0.14 * h2(i, j, s + 2.0).powf(1.5)) * (0.75 + 0.6 * c);
                let rho = hill_rho(x - tx, y - ty, i, j, s, r);
                if rho >= 1.0 {
                    continue;
                }
                // at the plain's edge the towers thin out to scattered outliers
                let unit = g.units.share_soft(super::units::TOWER_IN, tx, ty);
                if h2(i, j, s + 5.0) > 1.6 * unit {
                    continue;
                }
                let th = (0.07 + 0.12 * h2(i, j, s + 3.0)) * tk;
                // a wall on part of the outline only, a steep forested flank on the rest (the
                // share of wall varies tower by tower, from most of the ring to a short face)
                let side =
                    0.5 + 0.5 * libm::cos(libm::atan2(y - ty, x - tx) - 6.2832 * h2(i, j, s + 8.0));
                let t0 = 0.15 + 0.65 * h2(i, j, s + 9.0);
                let pw = 1.5 - 0.95 * smoothc(t0, t0 + 0.25, side);
                add = add.max(th * (1.0 - rho).powf(pw));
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
    // sizes by climate (E6 review, user: large dolines in jungles; Proposed): rain and warmth
    // dissolve the limestone faster, so hot wet karst gets wider sinks and more great ones; dry
    // or cold karst keeps small, shallow ones. Most are 25 to 60 m in radius (x0.7 dry or cold
    // to x1.5 hot and wet); great sinks of 90 to 160 m (up to 240 m in the tropics) are one in
    // twenty, one in five in hot wet country, and may swallow their neighbours into one hollow
    let gk = g.m / 1000.0;
    let (ci, cj) = (
        ((x / gk) as usize).min(g.n - 1),
        ((y / gk) as usize).min(g.n - 1),
    );
    let (p, t) = (
        f64::from(g.p_eff[cj * g.n + ci]),
        f64::from(g.t[cj * g.n + ci]),
    );
    let ss = |a: f64, b: f64, v: f64| {
        let u = ((v - a) / (b - a)).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    let wet = ss(800.0, 2000.0, p) * ss(10.0, 22.0, t);
    let lean = ss(500.0, 250.0, p).max(ss(4.0, -2.0, t));
    let f = (1.0 + 0.5 * wet) * (1.0 - 0.3 * lean);
    // limestone with the water table well down, no apron (the geology model); hot wet karst is
    // pitted more densely (up to 2.5 times), dry or cold karst more sparsely
    let ls = super::geology::allow(super::geology::Feature::Doline, &g.geo.at(x, y));
    let dens = (1.0 + 1.5 * wet) * (1.0 - 0.4 * lean);
    if ls <= 0.1 || h2(i, j, s + 2.0) > DOLINE_KEEP * ls * dens || tower_k(g, x, y) >= 0.3 {
        return None;
    }
    let r = if h2(i, j, sd + 1218.0) < 0.05 + 0.15 * wet - 0.04 * lean {
        (0.09 + 0.07 * h2(i, j, sd + 1219.0)) * f
    } else {
        (0.025 + 0.035 * h2(i, j, s + 3.0)) * f
    };
    Some((x, y, r))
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
pub fn dolines(
    g: &Global,
    cells: &mut [super::tile::CellOut],
    blk: super::detail::Area,
    sd: f64,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
) -> Vec<Doline> {
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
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
            if ci < LOW_CELLS || cj < LOW_CELLS || ci + LOW_CELLS >= nx || cj + LOW_CELLS >= ny {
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
            // near sea level the water table is at the surface: no doline on ground less than
            // 15 m above the sea (user, 6 Dec: no holes at sea level)
            if e(cells, k) < 0.015 {
                continue;
            }
            // dolines gather in the hollows and combe floors (Atlas limestone massif): a spot not
            // 2 m below the ground 90 m around is kept one time in five
            let ring = (e(cells, k - LOW_CELLS)
                + e(cells, k + LOW_CELLS)
                + e(cells, k - LOW_CELLS * nx)
                + e(cells, k + LOW_CELLS * nx))
                / 4.0;
            if e(cells, k) - ring > -0.002 && h2(i as f64, j as f64, sd + 1214.0) < 0.8 {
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
                    // a bowl with steep sides and a flattish floor, as deep as a third of its
                    // radius up to 45 m (E6 review: the small Gaussian pits barely showed)
                    let v = doline_depth(r) * (-(d / r).powi(4)).exp();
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

/// Blind valleys (Atlas cave zone sheet ~1013, landmark reference "Limestone plateau with
/// dolines and dry valleys"): a stream that comes off other rock onto a limestone mass sinks a
/// little way in, at a swallow hole. Its floor falls to the hole from upstream (6 m/km) and
/// rises gently beyond it (2 m/km) until it meets the old valley, which carries on dry.
/// Streams draining 0.25 to 2.5 km² (larger ones follow the 100 m courses and cross the
/// karst), on a limestone mass (share 0.6 or more, outside tower karst), at least 300 m from
/// any river, where the limestone holds the next 600 m of the course; one in 0.6 kept, 600 m
/// apart at least.
const BLIND_MIN: f64 = 0.25;
const BLIND_MAX: f64 = 2.5;
const BLIND_KEEP: f64 = 0.6;
/// Lengths along the course, km: the run onto the limestone before the hole, the old valley
/// that must stay on limestone, the dug reach upstream and downstream.
const BLIND_IN: usize = 3;
const BLIND_HOLD: f64 = 0.6;
const BLIND_UP: f64 = 1.0;
const BLIND_DOWN: f64 = 0.6;

/// The blind valley step of the detail pass: digs each valley and returns its swallow hole
/// cells (indices in the sheet). `sinks` are the dolines' sink cells (already outlets).
pub fn blind_valleys(
    g: &Global,
    cells: &mut [super::tile::CellOut],
    blk: super::detail::Area,
    sd: f64,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
    sinks: &[usize],
) -> Vec<usize> {
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    use super::detail::{area, chamfer, route};
    use super::noise::fbm;
    use super::tile::{CELL_KM, DRY, RIVER, STREAM};
    let n = nx * ny;
    let ck = CELL_KM;
    let s = sd + 1220.0;
    let pos = |k: usize| {
        (
            (cx0 + k % nx) as f64 * ck + ck / 2.0,
            (cy0 + k / nx) as f64 * ck + ck / 2.0,
        )
    };
    let mut out: Vec<u8> = (0..n)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            u8::from(cells[k].water != DRY || i == 0 || j == 0 || i == nx - 1 || j == ny - 1)
        })
        .collect();
    for &k in sinks {
        out[k] = 1;
    }
    let ev: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
    let rt = route(&ev, &out, nx, ny, wt);
    let a = area(&rt);
    let cell_km2 = ck * ck;
    let r = |k: usize| rt.r[k] as usize;
    // the main upstream cell of each cell (the donor draining most)
    let mut up = vec![u32::MAX; n];
    for k in 0..n {
        let d = r(k);
        if d != k && (up[d] == u32::MAX || a[k] > a[up[d] as usize]) {
            up[d] = k as u32;
        }
    }
    let mut dr = vec![1e9f64; n];
    let mut dummy = vec![0.0f64; n];
    for k in 0..n {
        if matches!(cells[k].water, RIVER | STREAM) {
            dr[k] = 0.0;
        }
    }
    chamfer(&mut dr, &mut dummy, nx, ny);
    drop(dummy);
    let lime = |k: usize| cells[k].rock == v2::LIMESTONE;
    let step = |k: usize, d: usize| {
        if (k % nx).abs_diff(d % nx) + (k / nx).abs_diff(d / nx) == 2 {
            ck * std::f64::consts::SQRT_2
        } else {
            ck
        }
    };
    // contacts: a limestone cell whose main upstream cell is on other rock
    let mut cand: Vec<(usize, usize)> = Vec::new();
    let margin = 10;
    for k in 0..n {
        let (ci, cj) = (k % nx, k / nx);
        if ci < margin || cj < margin || ci + margin >= nx || cj + margin >= ny {
            continue;
        }
        let ak = f64::from(a[k]) * cell_km2;
        if !(BLIND_MIN..=BLIND_MAX).contains(&ak) || !lime(k) || out[k] != 0 {
            continue;
        }
        let u = up[k];
        if u == u32::MAX || lime(u as usize) || dr[k] < 0.3 {
            continue;
        }
        let (wi, wj) = ((cx0 + ci) as f64, (cy0 + cj) as f64);
        if h2(wi, wj, s) > BLIND_KEEP {
            continue;
        }
        let (x, y) = pos(k);
        // (nor in folded limestone: the soft ground there is the marl under the bed's edge, and
        // its streams run away from the bed, not onto it)
        if lime_share(g, x, y) < 0.6
            || tower_k(g, x, y) >= 0.3
            || super::midmtn::fold_k(g, x, y) > 0.15
        {
            continue;
        }
        // the hole, a little way in; the old valley below it holds on limestone
        let mut c = k;
        let mut ok = true;
        for _ in 0..BLIND_IN {
            let d = r(c);
            if d == c || out[d] != 0 || !lime(d) {
                ok = false;
                break;
            }
            c = d;
        }
        if !ok {
            continue;
        }
        let sink = c;
        let mut run = 0.0;
        while run < BLIND_HOLD {
            let d = r(c);
            if d == c || out[d] != 0 || !lime(d) {
                ok = false;
                break;
            }
            run += step(c, d);
            c = d;
        }
        // (on gentle ground only: its near-level floor, dug into a steep hillside, was a trench
        // 100 m deep, 22 Dec: the course rises 45 m at most over the 600 m above the hole)
        let (mut c, mut run) = (sink, 0.0);
        while ok && run < BLIND_HOLD {
            let u = up[c];
            if u == u32::MAX {
                break;
            }
            run += step(c, u as usize);
            c = u as usize;
        }
        if ok && cells[c].e - cells[sink].e < 0.045 {
            cand.push((k, sink));
        }
    }
    // the largest streams first, 600 m apart
    cand.sort_by(|p, q| a[q.0].total_cmp(&a[p.0]).then(p.0.cmp(&q.0)));
    let mut holes: Vec<usize> = Vec::new();
    for &(_, sink) in &cand {
        let (x, y) = pos(sink);
        if holes.iter().any(|&h| {
            let (hx, hy) = pos(h);
            (hx - x).hypot(hy - y) < 0.6
        }) {
            continue;
        }
        holes.push(sink);
    }
    // dig: the floor along the course (s > 0 upstream of the hole, s < 0 beyond it), with
    // straight walls over a narrow flat floor, the valley's width wavering
    for &sink in &holes {
        let e0 = f64::from(cells[sink].e);
        let depth = 0.008 + 0.006 * h2((cx0 + sink % nx) as f64, (cy0 + sink / nx) as f64, s + 1.0);
        let zs = e0 - depth;
        let mut path: Vec<(f64, f64, f64, f64)> = vec![(pos(sink).0, pos(sink).1, 0.0, e0)];
        let mut c = sink;
        let mut sd_up = 0.0;
        while sd_up < BLIND_UP {
            let u = up[c];
            if u == u32::MAX {
                break;
            }
            let u = u as usize;
            sd_up += step(c, u);
            c = u;
            path.push((pos(c).0, pos(c).1, sd_up, f64::from(cells[c].e)));
        }
        let len_up = sd_up;
        let (mut c, mut sd_dn) = (sink, 0.0);
        while sd_dn < BLIND_DOWN {
            let d = r(c);
            if d == c || out[d] != 0 {
                break;
            }
            sd_dn += step(c, d);
            c = d;
            path.push((pos(c).0, pos(c).1, -sd_dn, f64::from(cells[c].e)));
        }
        let floor = |sa: f64, ep: f64| {
            let f = if sa >= 0.0 {
                zs + 0.006 * sa
            } else {
                zs - 0.002 * sa
            };
            // back up to the ground at the head of the dug reach
            f + (ep - f).max(0.0) * smoothc(len_up * 0.75, len_up, sa)
        };
        let wmax = 0.14;
        let (px0, py0, px1, py1) = path
            .iter()
            .fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |b, p| {
                (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1))
            });
        let ci0 = (((px0 - wmax) / ck).floor() as i64 - cx0 as i64).max(1);
        let cj0 = (((py0 - wmax) / ck).floor() as i64 - cy0 as i64).max(1);
        let ci1 = (((px1 + wmax) / ck).ceil() as i64 - cx0 as i64).min(nx as i64 - 2);
        let cj1 = (((py1 + wmax) / ck).ceil() as i64 - cy0 as i64).min(ny as i64 - 2);
        for jj in cj0..=cj1 {
            for ii in ci0..=ci1 {
                let q = jj as usize * nx + ii as usize;
                if cells[q].water != DRY {
                    continue;
                }
                let (qx, qy) = pos(q);
                let (mut bd, mut bp) = (f64::MAX, path[0]);
                for p in &path {
                    let d = (p.0 - qx).hypot(p.1 - qy);
                    if d < bd {
                        bd = d;
                        bp = *p;
                    }
                }
                let w = 0.07 + 0.07 * fbm(bp.2 / 0.25, 0.5, s + 2.0 + sink as f64 % 97.0, 2);
                if bd >= w {
                    continue;
                }
                let fl = floor(bp.2, bp.3);
                let t = ((bd / w - 0.25) / 0.75).clamp(0.0, 1.0);
                let eq = f64::from(cells[q].e);
                let target = fl + (eq - fl) * t;
                if target < eq {
                    cells[q].e = target as f32;
                }
            }
        }
        // the hole is the lowest point of its valley
        cells[sink].e = (zs - 0.0005) as f32;
    }
    holes
}

/// Resurgences (user, 15 Dec; values Proposed): on limestone the water of the upland sinks and
/// comes back out at the foot of a slope as a stream that runs all year. A routed stream 2.2 m
/// wide or more that is permanent where it reaches the foot of a slope on limestone (at least
/// 12 m of drop over the 150 m above, then less than half as steep), whose whole course above
/// runs on limestone, joined by no side stream, on a hillside (the ground rising 40 m or more
/// within 200 m) and 150 m or more above the stream's mouth, starts there instead: the course
/// above stays a dry valley. In rainy, not frozen country (600 mm or more, over 2 °C at sea
/// level); one in two kept, one per stream (the lowest whose last kilometre upstream holds no
/// other). Returns each resurgence as [x, y, x a little downstream, y a little downstream,
/// width m], world km. Later caving reads them as the lower entrances of active caves (design:
/// a resurgence is the lowest point of its stream).
pub fn resurgences(
    g: &Global,
    cells: &[super::tile::CellOut],
    blk: super::detail::Area,
    streams: &mut [Vec<super::rivers::RPoint>],
    dol: &[Doline],
    sd: f64,
) -> Vec<[f64; 5]> {
    use super::tile::CELL_KM;
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    let s = sd + 3316.0;
    let lime_at = |x: f64, y: f64| {
        let (ci, cj) = (
            (x / CELL_KM) as i64 - cx0 as i64,
            (y / CELL_KM) as i64 - cy0 as i64,
        );
        ci >= 0
            && cj >= 0
            && (ci as usize) < nx
            && (cj as usize) < ny
            && cells[cj as usize * nx + ci as usize].rock == v2::LIMESTONE
    };
    let gk = g.m / 1000.0;
    let at = |v: &[f32], x: f64, y: f64| cubic(v, g.n, x / gk - 0.5, y / gk - 0.5);
    // the ends of all lines: where a side stream joins another
    let ends: Vec<(f64, f64)> = streams
        .iter()
        .filter_map(|l| l.last().map(|p| (p.x, p.y)))
        .collect();
    // (the line ends and the dolines on grids, only to find the near ones fast; every test
    // below is the same as on the full lists)
    type Grid = std::collections::HashMap<(i64, i64), Vec<usize>>;
    let grid_of = |pts: &mut dyn Iterator<Item = (f64, f64)>, c: f64| -> Grid {
        let mut gr = Grid::new();
        for (e, (x, y)) in pts.enumerate() {
            gr.entry(((x / c).floor() as i64, (y / c).floor() as i64))
                .or_default()
                .push(e);
        }
        gr
    };
    const END_CELL: f64 = 0.05;
    const DOL_CELL: f64 = 2.0;
    let end_grid = grid_of(&mut ends.iter().copied(), END_CELL);
    let dol_grid = grid_of(&mut dol.iter().map(|d| (d.x, d.y)), DOL_CELL);
    let near = |gr: &Grid, c: f64, x: f64, y: f64| {
        let (i, j) = ((x / c).floor() as i64, (y / c).floor() as i64);
        let mut v: Vec<usize> = Vec::new();
        for dj in -1..=1 {
            for di in -1..=1 {
                if let Some(l) = gr.get(&(i + di, j + dj)) {
                    v.extend_from_slice(l);
                }
            }
        }
        v
    };
    let ground = |x: f64, y: f64| {
        let (ci, cj) = (
            (x / CELL_KM) as i64 - cx0 as i64,
            (y / CELL_KM) as i64 - cy0 as i64,
        );
        if ci < 0 || cj < 0 || ci as usize >= nx || cj as usize >= ny {
            return f64::MIN;
        }
        f64::from(cells[cj as usize * nx + ci as usize].e)
    };
    // each line on its own (on all cores): the point where its spring rises, if any
    let lines: Vec<usize> = (0..streams.len()).collect();
    let found = {
        let streams = &*streams;
        super::detail::par_map(&lines, |&li| {
            let mut why = [0usize; 7];
            let line = &streams[li];
            let n = line.len();
            if n < 8 {
                return (None, why);
            }
            // distance along the line from its start, km
            let mut dist = vec![0.0f64; n];
            for k in 1..n {
                dist[k] =
                    dist[k - 1] + (line[k].x - line[k - 1].x).hypot(line[k].y - line[k - 1].y);
            }
            let joined = |k: usize| {
                near(&end_grid, END_CELL, line[k].x, line[k].y)
                    .into_iter()
                    .any(|e| {
                        let (ex, ey) = ends[e];
                        e != li && (line[k].x - ex).hypot(line[k].y - ey) < 0.03
                    })
            };
            // above[p]: every point before p on limestone and joined by no side stream
            let mut above = vec![true; n + 1];
            for k in 0..n {
                above[k + 1] = above[k] && lime_at(line[k].x, line[k].y) && !joined(k);
            }
            // the dolines near the line: each with the first point within 2 km of it
            let mut first_near: std::collections::BTreeMap<usize, usize> = Default::default();
            for (k, pk) in line.iter().enumerate() {
                for d in near(&dol_grid, DOL_CELL, pk.x, pk.y) {
                    if !first_near.contains_key(&d)
                        && (pk.x - dol[d].x).hypot(pk.y - dol[d].y) < 2.0
                    {
                        first_near.insert(d, k);
                    }
                }
            }
            let mut cands: Vec<usize> = Vec::new();
            for p in 1..n - 1 {
                let q = line[p];
                // (a real stream: 2.2 m wide or more)
                if q.intermittent() || q.w < 2.2 || dist[p] < 0.3 || !lime_at(q.x, q.y) {
                    why[0] += usize::from(lime_at(q.x, q.y));
                    continue;
                }
                // the steep slope above: the point 150 m upstream
                let Some(a) = (0..p).rev().find(|&k| dist[p] - dist[k] >= 0.15) else {
                    continue;
                };
                let ra = (line[a].z - q.z) / (dist[p] - dist[a]);
                if line[a].z - q.z < 0.012 {
                    why[1] += 1;
                    continue;
                }
                // gentler below: over the next 100 m, less than half as steep
                let Some(b) = (p + 1..n).find(|&k| dist[k] - dist[p] >= 0.1) else {
                    continue;
                };
                if (q.z - line[b].z) / (dist[b] - dist[p]) > 0.5 * ra {
                    why[2] += 1;
                    continue;
                }
                // the whole course above on limestone (its water can sink), joined by no side
                // stream, and the spring well above the stream's mouth (150 m or more)
                if !above[p] || dist[n - 1] - dist[p] < 0.15 {
                    why[3] += 1;
                    continue;
                }
                // a hillside, not a valley floor: the ground rises 40 m or more within 200 m
                let rise = (0..16)
                    .map(|a| {
                        let t = a as f64 / 16.0 * std::f64::consts::TAU;
                        ground(q.x + 0.2 * t.cos(), q.y + 0.2 * t.sin())
                    })
                    .fold(f64::MIN, f64::max)
                    - q.z;
                if rise < 0.04 {
                    why[6] += 1;
                    continue;
                }
                let rain = at(&g.p_eff, q.x, q.y);
                let t_sea = at(&g.t, q.x, q.y) + 6.5 * at(&g.t_at, q.x, q.y);
                if rain < 600.0 || t_sea < 2.0 {
                    why[4] += 1;
                    continue;
                }
                // a karst upland with dolines above makes a resurgence more likely; without
                // one it can still form, fed by caves under the karst pavement (user, 15 Dec)
                let fed = first_near
                    .iter()
                    .any(|(&d, &k)| k < p && ground(dol[d].x, dol[d].y) > q.z);
                let (ci, cj) = ((q.x / CELL_KM).floor(), (q.y / CELL_KM).floor());
                if h2(ci, cj, s) > if fed { 0.65 } else { 0.35 } {
                    why[5] += 1;
                    continue;
                }
                cands.push(p);
            }
            // the lowest candidate whose last kilometre upstream holds no other
            let Some(&p) = cands
                .iter()
                .rev()
                .find(|&&p| !cands.iter().any(|&o| o < p && dist[p] - dist[o] < 1.0))
            else {
                return (None, why);
            };
            let b = (p + 1..n)
                .find(|&k| dist[k] - dist[p] >= 0.03)
                .unwrap_or(n - 1);
            (
                Some((p, [line[p].x, line[p].y, line[b].x, line[b].y, line[p].w])),
                why,
            )
        })
    };
    let mut out = Vec::new();
    let mut why = [0usize; 7];
    for (li, (spring, w)) in found.into_iter().enumerate() {
        for (a, b) in why.iter_mut().zip(w) {
            *a += b;
        }
        if let Some((p, row)) = spring {
            out.push(row);
            streams[li].drain(..p);
        }
    }
    if std::env::var("RESURG_DBG").is_ok() {
        eprintln!("resurgences {} rejected {why:?}", out.len());
    }
    out
}
