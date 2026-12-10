//! Mid-mountains (M1 step 2c-4i), from the Biome Atlas: folded limestone (Vercors, Chartreuse,
//! Bauges, Saou, Céüse, Dévoluy references; Atlas ~3334–3352) and worn crystalline mountains
//! (Taillefer, Ariège; Atlas `midK`, ~3224).
//!
//! **Folded limestone** is built in two steps, as the rocks were: folding came before today's
//! rivers.
//!
//! 1. In the 100 m pass, before its erosion and the river tracing (`build`): one thick hard bed
//!    is folded into long waves along the structural grain. The ground rises with the folds
//!    (anticlines stand up as ridges, the whole range is lifted by up to the fold's amplitude),
//!    and where the ground stands above the bed's base the bed caps it (Atlas: up to the bed's
//!    thickness, a broad gently dipping plateau). The bed resists erosion and the marl under it
//!    wears fast, so the 100 m erosion opens combes along the soft ground and leaves the caps
//!    as plateaus and ridges. Rivers that drained the ground before the folding (about 5 km² and
//!    more) keep their way: the folds are not raised along them, so they cross the ridges in
//!    narrow gaps (cluses). The rivers are then traced on that ground, so they follow the folds.
//! 2. In the 20 m tiles (`fold`): where the ground crosses the bed's edge, the height goes
//!    through a cliff profile (a talus slope rising to a cliff, the cap above it). This only
//!    reorders heights in the band around the edge, so it makes no new hollow and the water's
//!    ways stay. Below the bed, in strong folds, the ground is soft marl.
//!
//! The Atlas folds one sheet along its trend; here the fold axis follows the local grain (the
//! 100 m fabric), turned through `steer` so the waves bend with the range without breaking into
//! grit. The Atlas's plunge (a tilt across the sheet) is a slow wave; the bed's level (a sheet
//! quantile there) follows the local relief. The bed's base, thickness and the strength are
//! 100 m fields of the world (`Global::fold_*`), so tiles stay seamless.
//!
//! **Worn crystalline.** High crystalline ground of medium relief that was not cold: the summits
//! are rounded (the 20 m texture's bumps flattened on the upper part of the relief, as the Atlas
//! pulls its surface towards a blurred copy there), and bare rock needs a steeper face.

use super::global::{Global, cubic};
use super::js::{atan2, smoothc};
use super::landforms::Landforms;
use super::noise::{fbm, h2, steer};
use super::tile::{CELL_KM, CellOut, DRY};
use super::v2;

/// Seed offset of this module's noises.
const SEED: f64 = 1900.0;
/// Rivers that keep their way through the folds (antecedent), km² drained before the folding.
const ANTECEDENT: f64 = 5.0;

/// The fold fields of a world, 100 m: strength (0 to 1), the bed's base (km) and thickness
/// (km), and the erodibility factor the bed and the marl give the ground.
pub struct Folds {
    pub k: Vec<f32>,
    pub hb: Vec<f32>,
    pub t: Vec<f32>,
    pub hard: Vec<f64>,
}

/// Separable running min or max over `r` cells each side.
fn sweep(v: &[f32], n: usize, r: usize, f: fn(f32, f32) -> f32) -> Vec<f32> {
    let mut a = vec![0f32; n * n];
    for j in 0..n {
        for i in 0..n {
            let mut m = v[j * n + i];
            for q in i.saturating_sub(r)..=(i + r).min(n - 1) {
                m = f(m, v[j * n + q]);
            }
            a[j * n + i] = m;
        }
    }
    let mut b = vec![0f32; n * n];
    for j in 0..n {
        for i in 0..n {
            let mut m = a[j * n + i];
            for q in j.saturating_sub(r)..=(j + r).min(n - 1) {
                m = f(m, a[q * n + i]);
            }
            b[j * n + i] = m;
        }
    }
    b
}

/// Mean over a square of `r` cells each side (summed-area table).
fn box_mean(v: &[f64], n: usize, r: usize) -> Vec<f64> {
    let m = n + 1;
    let mut s = vec![0f64; m * m];
    for j in 0..n {
        for i in 0..n {
            s[(j + 1) * m + i + 1] =
                v[j * n + i] + s[j * m + i + 1] + s[(j + 1) * m + i] - s[j * m + i];
        }
    }
    let mut out = vec![0f64; n * n];
    for j in 0..n {
        for i in 0..n {
            let (i0, i1) = (i.saturating_sub(r), (i + r + 1).min(n));
            let (j0, j1) = (j.saturating_sub(r), (j + r + 1).min(n));
            let sum = s[j1 * m + i1] - s[j0 * m + i1] - s[j1 * m + i0] + s[j0 * m + i0];
            out[j * n + i] = sum / ((i1 - i0) * (j1 - j0)) as f64;
        }
    }
    out
}

/// Builds the folds on the 100 m ground `e` (before its erosion), raising it in place.
#[allow(clippy::too_many_arguments)]
pub fn build(
    e: &mut [f32],
    sea: &[u8],
    lith: &[u8],
    p: &[f32],
    t: &[f32],
    t_at: &[f32],
    fab_c: &[f32],
    fab_s: &[f32],
    n: usize,
    gk: f64,
    sd: f64,
) -> Folds {
    let nn = n * n;
    let mut f = Folds {
        k: vec![0f32; nn],
        hb: vec![0f32; nn],
        t: vec![0.09f32; nn],
        hard: vec![1f64; nn],
    };
    let s = sd + SEED;
    let ind = |want: u8| -> Vec<f64> {
        (0..nn)
            .map(|k| f64::from(u8::from(lith[k] == want && sea[k] == 0)))
            .collect()
    };
    let (lime, soft) = (
        box_mean(&ind(v2::LIMESTONE), n, 3),
        box_mean(&ind(v2::SOFT), n, 3),
    );
    if lime.iter().all(|&v| v < 0.05) {
        return f;
    }
    // the local floor and top over about 2.5 km (as the rugged mountains read them)
    let w = (1.2 / gk).round() as usize;
    let land: Vec<f32> = (0..nn)
        .map(|k| if sea[k] != 0 { 0.0 } else { e[k] })
        .collect();
    let (lo, hi) = (sweep(&land, n, w, f32::min), sweep(&land, n, w, f32::max));
    // strength (Atlas preK): limestone of medium relief and height, not cold and high, not
    // dry mesa country, not tower karst
    let k0: Vec<f64> = (0..nn)
        .map(|k| {
            if sea[k] != 0 || lime[k] < 0.05 {
                return 0.0;
            }
            let (l, h) = (f64::from(lo[k]), f64::from(hi[k]));
            let rel = h - l;
            let top = l + 0.5 * rel;
            let t_top = f64::from(t[k]) - 6.5 * (h - f64::from(t_at[k]));
            let alp = smoothc(1.0, -5.0, t_top) * smoothc(0.3, 0.8, rel) * (1.0 - soft[k]);
            let pre = lime[k]
                * smoothc(0.25, 0.5, rel)
                * smoothc(0.5, 1.0, top)
                * smoothc(3.8, 2.8, top)
                * (1.0 - (alp * 1.6).min(1.0));
            let pm = f64::from(p[k]);
            let mesa = (soft[k] + lime[k])
                * smoothc(600.0, 300.0, pm)
                * smoothc(80.0, 250.0, rel * 1000.0);
            let tow = smoothc(16.0, 21.0, f64::from(t[k])) * smoothc(1100.0, 1700.0, pm) * lime[k];
            let pre = pre * (1.0 - (2.0 * smoothc(0.08, 0.25, mesa)).min(1.0)) * (1.0 - tow);
            smoothc(0.15, 0.35, pre) * (pre * 1.5).min(1.0)
        })
        .collect();
    let kf = box_mean(&k0, n, 2);
    if kf.iter().all(|&v| v < 0.01) {
        return f;
    }
    // the rivers before the folding: drainage area on the filled ground, then each cell's
    // distance (cells) to a channel of ANTECEDENT km² or more, up to 3
    let near_river: Vec<f64> = {
        let fz = super::world::priority_flood(e, sea, n);
        let mut order: Vec<usize> = (0..nn).filter(|&k| sea[k] == 0).collect();
        order.sort_by(|&a, &b| fz[b].total_cmp(&fz[a]).then(a.cmp(&b)));
        let mut area = vec![gk * gk; nn];
        for &k in &order {
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            let (mut best, mut drop) = (usize::MAX, 0.0f64);
            for dj in -1i64..=1 {
                for di in -1i64..=1 {
                    let (a, b) = (i + di, j + dj);
                    if (di, dj) == (0, 0) || a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                        continue;
                    }
                    let q = b as usize * n + a as usize;
                    let d = f64::from(fz[k] - fz[q]) / f64::from((di * di + dj * dj) as u8).sqrt();
                    if d > drop || (best == usize::MAX && d >= 0.0 && fz[q] <= fz[k]) {
                        (best, drop) = (q, d);
                    }
                }
            }
            if best != usize::MAX && fz[best] <= fz[k] {
                let a = area[k];
                area[best] += a;
            }
        }
        let mut dist: Vec<f64> = (0..nn)
            .map(|k| {
                if sea[k] == 0 && area[k] >= ANTECEDENT {
                    0.0
                } else {
                    9.0
                }
            })
            .collect();
        for _ in 0..3 {
            let prev = dist.clone();
            for j in 0..n {
                for i in 0..n {
                    let k = j * n + i;
                    for (di, dj, c) in [(-1i64, 0i64, 1.0), (1, 0, 1.0), (0, -1, 1.0), (0, 1, 1.0)]
                    {
                        let (a, b) = (i as i64 + di, j as i64 + dj);
                        if a >= 0 && b >= 0 && a < n as i64 && b < n as i64 {
                            dist[k] = dist[k].min(prev[b as usize * n + a as usize] + c);
                        }
                    }
                }
            }
        }
        dist
    };
    // the world's waves: wavelength (km), phase, the axis' turn from the grain (Atlas: per
    // sheet, 380 to 800 px at 5 m)
    let r = |i: f64| h2(i, 170.0, s);
    let (lam, ph, turn) = (
        (380.0 + 420.0 * r(2.0)) * 0.005,
        r(3.0) * std::f64::consts::TAU,
        (r(1.0) - 0.5) * 0.8,
    );
    let wr = (1.0 / gk).round() as i64;
    for k in 0..nn {
        let kk = kf[k];
        if kk < 0.01 || sea[k] != 0 {
            continue;
        }
        let (i, j) = (k % n, k / n);
        let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
        let (l, h) = (f64::from(lo[k]), f64::from(hi[k]));
        let relm = (h - l) * 1000.0;
        // bed thickness and fold amplitude (Atlas, m), here km
        let tb = (0.25 * relm + 60.0).clamp(90.0, 300.0) / 1000.0;
        let af = (0.5 * relm + 80.0).clamp(150.0, 700.0) / 1000.0;
        // the bed's mean base: 35 to 65 % up the local relief, from range to range, minus half
        // the bed (Atlas: a sheet quantile), with a slow plunge
        let qf = 0.35 + 0.3 * fbm(x / 25.0, y / 25.0, s, 2);
        let plunge = 0.25 * (fbm(x / 12.0, y / 12.0, s + 1.0, 2) - 0.5);
        let hm = l + qf * (h - l) - 0.5 * tb + plunge;
        // the grain around (the fabric over about 2 km)
        let (mut gc, mut gs) = (0.0, 0.0);
        for (di, dj) in [(0, 0), (wr, 0), (-wr, 0), (0, wr), (0, -wr)] {
            let a = (i as i64 + di).clamp(0, n as i64 - 1) as usize;
            let b = (j as i64 + dj).clamp(0, n as i64 - 1) as usize;
            gc += f64::from(fab_c[b * n + a]);
            gs += f64::from(fab_s[b * n + a]);
        }
        let ax = 0.5 * atan2(gs, gc) + turn;
        // the waves across the axis, warped (Atlas w: 300 and 110 px), with a slow change of
        // thickness along it (Atlas: 260 px along, 900 across)
        let ww = 0.18 * lam * 2.0 * (fbm(x / 1.5, y / 1.5, s + 2.0, 2) - 0.5)
            + 0.06 * lam * 2.0 * (fbm(x / 0.55, y / 0.55, s + 3.0, 2) - 0.5);
        let crest = steer(ax, 0.0, |ca, sa| {
            let u = -x * sa + y * ca;
            (std::f64::consts::TAU * (u + ww) / lam + ph).cos()
        });
        let thick = steer(ax, 0.0, |ca, sa| {
            let (u, v) = (-x * sa + y * ca, x * ca + y * sa);
            0.35 * tb * 2.0 * (fbm(v / 1.3, u / 4.5, s + 4.0, 2) - 0.5)
        });
        let hb0 = hm + af * crest + thick + 0.03 * (fbm(x / 0.6, y / 0.6, s + 5.0, 2) - 0.5);
        // the ground rises with the folds, most along the anticlines (Proposed: half the fold's
        // swing, up to its amplitude); the bed moves with it. Along the old rivers the ground
        // is not raised: they cut down as it rose (cluses)
        let lift = kk * 0.5 * af * (1.0 + crest);
        let keep = smoothc(0.5, 2.5, near_river[k]);
        let hb = hb0 + lift;
        let hmf = hm + kk * 0.5 * af;
        let mut ev = f64::from(e[k]) + lift * keep;
        // the bed caps the ground standing above its base (Atlas: up to its thickness; the cap
        // a broad plateau, its top following the fold only weakly; above it the softer cover
        // stripped back towards the bed top)
        if lith[k] == v2::LIMESTONE {
            let top = hb + tb;
            let cut = smoothc(hb - 0.01, hb + 0.01, ev);
            let cap_t = hmf + tb + 0.22 * (hb - hmf);
            let cap_s = cap_t + 0.3 * (top.min(ev + tb) - cap_t).max(0.0);
            if cut > 0.0 {
                let up =
                    ev.max(cap_s.min(ev + tb)) - if ev > cap_s { 0.65 * (ev - cap_s) } else { 0.0 };
                ev += (up - ev) * cut * kk * keep;
            }
            // the bed resists erosion; the marl under it wears fast
            let inbed = smoothc(hb - 0.01, hb + 0.01, ev) * smoothc(top + 0.02, top, ev);
            let below = smoothc(hb + 0.005, hb - 0.015, ev);
            f.hard[k] = (1.0 - 0.6 * kk * inbed) * (1.0 + 0.4 * kk * below);
        }
        e[k] = ev as f32;
        f.k[k] = kk as f32;
        f.hb[k] = hb as f32;
        f.t[k] = tb as f32;
    }
    f
}

/// Folded limestone strength at (x, y), 0 to 1.
pub fn fold_k(g: &Global, x: f64, y: f64) -> f64 {
    if g.fold_k.is_empty() {
        return 0.0;
    }
    let gk = g.m / 1000.0;
    cubic(&g.fold_k, g.n, x / gk - 0.5, y / gk - 0.5).clamp(0.0, 1.0)
}

/// What the folded bed does at a 20 m point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fold {
    /// The new height, km.
    pub e: f64,
    /// Strength here (0 to 1).
    pub k: f64,
    /// Inside or over the bed (1) or below it (0): below it, in strong folds, the ground is marl.
    pub cut: f64,
    /// On the cliff, and the cliff's top height (km).
    pub cliff: bool,
    pub top: f64,
}

/// The bed's edge at 20 m on the eroded height `e` (km) at (x, y), on `rock`: in the band from
/// half the bed's thickness under its base to its top, the height goes through a cliff profile
/// (a talus slope steepening up to the cliff's foot at a third of the band, the cliff to nine
/// tenths, the cap above). A monotone remap: it only reorders heights, so no hollow is made.
/// `slope`: of the 100 m surface.
pub fn fold(g: &Global, x: f64, y: f64, e: f64, rock: u8, slope: f64, sd: f64) -> Fold {
    let k = fold_k(g, x, y);
    let none = Fold {
        e,
        k: 0.0,
        cut: 1.0,
        cliff: false,
        top: 0.0,
    };
    if k <= 0.03 || rock != v2::LIMESTONE {
        return none;
    }
    let gk = g.m / 1000.0;
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    let hb = cubic(&g.fold_hb, g.n, fx, fy);
    let tb = cubic(&g.fold_t, g.n, fx, fy).max(0.09);
    let cut = smoothc(hb - 0.004, hb + 0.004, e);
    let (lo, hi) = (hb - 0.5 * tb, hb + tb);
    let u = (e - lo) / (hi - lo);
    if !(0.0..=1.0).contains(&u) {
        return Fold { k, cut, ..none };
    }
    // the band's strength wavers a little along the edge (the bed is not as hard everywhere)
    let ks = k * (0.75 + 0.5 * fbm(x / 0.5, y / 0.5, sd + SEED + 8.0, 2)).min(1.0);
    let m = 0.33 * (u / 0.45).min(1.0).powf(1.6)
        + 0.57 * smoothc(0.45, 0.55, u)
        + 0.1 * ((u - 0.55) / 0.45).max(0.0);
    Fold {
        e: e + ks * (lo + m * (hi - lo) - e),
        k,
        cut,
        cliff: ks > 0.35 && (0.42..=0.6).contains(&u) && slope > 0.03,
        top: lo + 0.9 * (hi - lo),
    }
}

/// Worn crystalline mountains at (x, y) on `rock`: how much the 20 m bumps are flattened on the
/// upper part of the relief (Atlas: the surface pulled 0.75 midK of the way towards a blurred
/// copy between the 55th and 95th percentiles), and the mid-mountain strength (0 to 1), which
/// also raises the slope bare rock needs.
pub fn worn(lf: &Landforms, g: &Global, x: f64, y: f64, rock: u8) -> (f64, f64) {
    let (mid, _, hr, _) = lf.rugged.mid_at(g, x, y);
    if mid <= 0.15 || rock != v2::CRYSTALLINE {
        return (0.0, mid);
    }
    // the Atlas rounds a sheet whose midK passes 0.2: faded in around it
    (
        0.75 * mid * smoothc(0.15, 0.25, mid) * smoothc(0.55, 0.95, hr),
        mid,
    )
}

/// Tarns in the high hollows of crystalline mountains whose tops were cold enough for the
/// glaciers of the last cold age (Atlas ~3676: worn mid-mountains, and rugged ones at 0.6; under
/// 7 °C at the local top, full under 3 °C). The Atlas deepens real hollows of its ground: here,
/// one candidate in each 0.8 km square of the world (more where the strength is high) looks for
/// the deepest hollow of the 20 m ground within 120 m (2 to 14 m under the ground around, on
/// gentle ground, more on shaded slopes, its rim no more than 8 m under its floor) and digs a
/// bowl there, 40 to 110 m across, down from the rim's lowest point (its outlet) to 5 m under
/// it; the hollow step fills it to its spill point. Only the bowl is dug: the ground around is
/// not raised or flattened (user, 10 Dec).
#[allow(clippy::too_many_arguments)]
pub fn tarns(
    g: &Global,
    lf: &Landforms,
    cells: &mut [CellOut],
    cx0: usize,
    cy0: usize,
    nx: usize,
    ny: usize,
    sd: f64,
) {
    const SQ: f64 = 0.8;
    const M: i64 = 12;
    let s = sd + SEED + 20.0;
    let gk = g.m / 1000.0;
    let (x0, y0) = (cx0 as f64 * CELL_KM, cy0 as f64 * CELL_KM);
    let (x1, y1) = ((cx0 + nx) as f64 * CELL_KM, (cy0 + ny) as f64 * CELL_KM);
    let e = |i: i64, j: i64| f64::from(cells[j as usize * nx + i as usize].e);
    // mean over 5 × 5 cells (the Atlas reads its hollows against a blur of about 30 m)
    let mean = |i: i64, j: i64| {
        let mut sum = 0.0;
        for b in j - 2..=j + 2 {
            for a in i - 2..=i + 2 {
                sum += e(a, b);
            }
        }
        sum / 25.0
    };
    let mut digs: Vec<(usize, f64)> = Vec::new();
    for sj in (y0 / SQ).floor() as i64..=(y1 / SQ).floor() as i64 {
        for si in (x0 / SQ).floor() as i64..=(x1 / SQ).floor() as i64 {
            let (fi, fj) = (si as f64, sj as f64);
            let cx = (fi + 0.2 + 0.6 * h2(fi, fj, s)) * SQ;
            let cy = (fj + 0.2 + 0.6 * h2(fi, fj, s + 1.0)) * SQ;
            let (ci, cj) = (
                ((cx - x0) / CELL_KM).floor() as i64,
                ((cy - y0) / CELL_KM).floor() as i64,
            );
            if ci < M || cj < M || ci >= nx as i64 - M || cj >= ny as i64 - M {
                continue;
            }
            let gc = ((cy / gk) as usize).min(g.n - 1) * g.n + ((cx / gk) as usize).min(g.n - 1);
            if g.lith[gc] != v2::CRYSTALLINE || g.sea[gc] != 0 {
                continue;
            }
            let (mid, _, hr, rel) = lf.rugged.mid_at(g, cx, cy);
            let tk0 = mid.max(0.6 * lf.rugged.strength(g, cx, cy));
            if tk0 < 0.2 || hr < 0.5 {
                continue;
            }
            let (fx, fy) = (cx / gk - 0.5, cy / gk - 0.5);
            let e100 = cubic(&g.e, g.n, fx, fy);
            let top = e100 - hr * rel + 0.95 * rel;
            let t_top = cubic(&g.t, g.n, fx, fy) - 6.5 * (top - cubic(&g.t_at, g.n, fx, fy));
            let tk = tk0 * smoothc(7.0, 3.0, t_top);
            if tk < 0.2 || h2(fi, fj, s + 2.0) > 0.6 * tk {
                continue;
            }
            let hh = |o: f64| h2(fi, fj, s + 3.0 + o);
            let r = (8.0 + 14.0 * hh(0.0)) * 0.005;
            let el = 1.0 + 0.7 * hh(1.0);
            let an = hh(2.0) * std::f64::consts::PI;
            let (ca, sa) = (an.cos(), an.sin());
            // the lowest ground on a ring just outside the bowl (cells, clamped to the sheet)
            let ring = |i: i64, j: i64| {
                let mut m = f64::MAX;
                for q in 0..16 {
                    let t = q as f64 / 16.0 * std::f64::consts::TAU;
                    let (u, v) = (1.15 * r * el * t.cos(), 1.15 * r * t.sin());
                    let (dx, dy) = (u * ca - v * sa, u * sa + v * ca);
                    let a = (i + (dx / CELL_KM).round() as i64).clamp(0, nx as i64 - 1);
                    let b = (j + (dy / CELL_KM).round() as i64).clamp(0, ny as i64 - 1);
                    m = m.min(e(a, b));
                }
                m
            };
            // the deepest hollow nearby whose rim (the lowest ground just outside the bowl) is
            // no more than 8 m under its floor: the water stands at the rim, its outlet
            let mut best: Option<(f64, i64, i64)> = None;
            for dj in -6i64..=6 {
                for di in -6i64..=6 {
                    if di * di + dj * dj > 36 {
                        continue;
                    }
                    let (i, j) = (ci + di, cj + dj);
                    let c = &cells[j as usize * nx + i as usize];
                    if c.water != DRY || c.ice != 0 || c.rock != v2::CRYSTALLINE {
                        continue;
                    }
                    let cv = mean(i, j) - e(i, j);
                    let (gx, gy) = (
                        (mean(i + 1, j) - mean(i - 1, j)) / (2.0 * CELL_KM),
                        (mean(i, j + 1) - mean(i, j - 1)) / (2.0 * CELL_KM),
                    );
                    let s0 = gx.hypot(gy);
                    if !(0.002..=0.014).contains(&cv) || s0 > 0.3 || ring(i, j) < e(i, j) - 0.008 {
                        continue;
                    }
                    // shaded: the ground rises to the south
                    let north = if s0 > 1e-9 {
                        (gy / s0) * smoothc(0.06, 0.3, s0)
                    } else {
                        0.0
                    };
                    let score = cv * (1.0 + 0.8 * north.max(0.0)) * (1.0 - s0);
                    if best.is_none_or(|b| score > b.0) {
                        best = Some((score, i, j));
                    }
                }
            }
            let Some((_, bi, bj)) = best else { continue };
            if std::env::var("MID_DBG").is_ok() {
                eprintln!(
                    "tarn at {:.2} {:.2}",
                    x0 + (bi as f64 + 0.5) * CELL_KM,
                    y0 + (bj as f64 + 0.5) * CELL_KM
                );
            }
            let (px, py) = (
                x0 + (bi as f64 + 0.5) * CELL_KM,
                y0 + (bj as f64 + 0.5) * CELL_KM,
            );
            // the water at the rim; the bowl under it 1 m deep at its shore, 5 m in the middle
            let lv = e(bi, bj).min(ring(bi, bj)) - 0.001;
            let rc = (r * el * 1.2 / CELL_KM).ceil() as i64;
            for dj in -rc..=rc {
                for di in -rc..=rc {
                    let (i, j) = (bi + di, bj + dj);
                    if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                        continue;
                    }
                    let (qx, qy) = (px + di as f64 * CELL_KM, py + dj as f64 * CELL_KM);
                    let (dx, dy) = (qx - px, qy - py);
                    let u = (dx * ca + dy * sa) / (r * el);
                    let v = (-dx * sa + dy * ca) / r;
                    let d = u.hypot(v) * (1.0 + 0.15 * (fbm(qx / 0.1, qy / 0.1, s + 7.0, 2) - 0.5));
                    if d < 1.0 {
                        digs.push((j as usize * nx + i as usize, lv - 0.004 * (1.0 - d * d)));
                    }
                }
            }
        }
    }
    for (k, bot) in digs {
        let c = &mut cells[k];
        if c.water == DRY && c.ice == 0 && f64::from(c.e) > bot {
            c.e = bot as f32;
        }
    }
}
