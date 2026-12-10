//! Mid-mountains (M1 step 2c-4i), from the Biome Atlas: folded limestone (Vercors, Chartreuse,
//! Bauges, Saou, Céüse, Dévoluy references; Atlas ~3334–3352) and worn crystalline mountains
//! (Taillefer, Ariège; Atlas `midK`, ~3224).
//!
//! **Folded limestone** (user's Chartreuse and Bauges maps, 10 Dec) lies in strips parallel to
//! the front of the high crystalline massifs: each strip a tilted or bent plateau of one hard
//! bed, with soft marl valleys on both sides.
//!
//! 1. In the 100 m pass, before its erosion and the river tracing (`build`): the strips are
//!    counted by the smoothed distance to the nearest massif. Rivers that drained 5 km² or more
//!    before the folding keep their way through them (cluses).
//! 2. In the 20 m tiles (`fold`): where the ground crosses the bed's edge, the height goes
//!    through a cliff profile (talus, cliff, cap). Below the bed the ground is soft marl.
//!
//! The bed's base, thickness and strength are 100 m fields of the world (`Global::fold_*`), so
//! tiles stay seamless.
//!
//! **Worn crystalline.** High crystalline ground of medium relief that was not cold: the summits
//! are rounded (the 20 m texture's bumps flattened on the upper part of the relief, as the Atlas
//! pulls its surface towards a blurred copy there), and bare rock needs a steeper face.

use super::global::{Global, cubic};
use super::js::smoothc;
use super::landforms::Landforms;
use super::noise::{fbm, h2};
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
    // the massifs: high rugged crystalline ground, 4 km² or more around. The folds lie in
    // strips along their fronts (user, 10 Dec: as Chartreuse and Bauges along Belledonne)
    let massif0: Vec<f64> = (0..nn)
        .map(|k| {
            let high = sea[k] == 0
                && lith[k] == v2::CRYSTALLINE
                && hi[k] > 1.4
                && f64::from(hi[k] - lo[k]) > 0.5;
            f64::from(u8::from(high))
        })
        .collect();
    let mut core = box_mean(&massif0, n, (1.6 / gk).round() as usize);
    if core.iter().all(|&v| v < 0.6) {
        // no massif: the folds lie along the world's highest ground instead
        let h: Vec<f64> = land.iter().map(|&v| f64::from(v)).collect();
        let h = box_mean(&h, n, (2.0 / gk).round() as usize);
        let m = h.iter().fold(0.0f64, |a, &b| a.max(b));
        core = h
            .iter()
            .map(|&v| if v > 0.75 * m { 1.0 } else { 0.0 })
            .collect();
    }
    // distance (km) to the massif's front, smoothed so the strips bend gently
    let mut d: Vec<f64> = core
        .iter()
        .map(|&v| if v >= 0.6 { 0.0 } else { 1e6 })
        .collect();
    chamfer(&mut d, n, gk);
    for _ in 0..3 {
        d = box_mean(&d, n, (2.2 / gk).round() as usize);
    }
    // strength: limestone high enough, along the massif (full to 18 km, half from 30 km,
    // Proposed); not dry mesa country, not tower karst, not the coldest summits (horns)
    let k0: Vec<f64> = (0..nn)
        .map(|k| {
            if sea[k] != 0 || lime[k] < 0.05 {
                return 0.0;
            }
            let (l, h) = (f64::from(lo[k]), f64::from(hi[k]));
            let rel = h - l;
            let t_top = f64::from(t[k]) - 6.5 * (h - f64::from(t_at[k]));
            let pm = f64::from(p[k]);
            let mesa = (soft[k] + lime[k])
                * smoothc(600.0, 300.0, pm)
                * smoothc(80.0, 250.0, rel * 1000.0);
            let tow = smoothc(16.0, 21.0, f64::from(t[k])) * smoothc(1100.0, 1700.0, pm) * lime[k];
            let near = smoothc(18.0, 8.0, d[k]);
            let pre = lime[k]
                * smoothc(0.25 - 0.15 * near, 0.5 - 0.25 * near, rel)
                * smoothc(0.45, 0.8, l + 0.5 * rel)
                * smoothc(3.4, 2.6, l + 0.5 * rel)
                * (1.0 - 0.5 * smoothc(18.0, 30.0, d[k]))
                * smoothc(-13.0, -9.0, t_top)
                * (1.0 - (2.0 * smoothc(0.08, 0.25, mesa)).min(1.0))
                * (1.0 - tow);
            smoothc(0.15, 0.4, pre)
        })
        .collect();
    let kf = box_mean(&k0, n, 5);
    if kf.iter().all(|&v| v < 0.01) {
        return f;
    }
    // the rivers before the folding: drainage area on the filled ground, then each cell's
    // distance (cells) to a channel of ANTECEDENT km² or more, up to 7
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
        for _ in 0..7 {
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
    // the valleys' floor: the local low ground, smoothed
    let lof: Vec<f64> = lo.iter().map(|&v| f64::from(v)).collect();
    let lof = box_mean(&lof, n, w);
    let rels: Vec<f64> = (0..nn).map(|k| f64::from(hi[k] - lo[k])).collect();
    let rels = box_mean(&rels, n, w);
    // one strip every 3.2 to 4.4 km from the front (Chartreuse: about 3 to 4 km)
    let lam = 3.2 + 1.2 * h2(2.0, 170.0, s);
    let around = box_mean(&kf, n, 3);
    for k in 0..nn {
        let kk = kf[k];
        // (the bed's level is set a little around the folds too, so the tiles can read between)
        if around[k] < 1e-6 {
            continue;
        }
        let (i, j) = (k % n, k / n);
        let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
        let nz = |sc: f64, o: f64, oct: u32| 2.0 * fbm(x / sc, y / sc, s + o, oct) - 1.0;
        // across the strips: 0 and 1 are the soft valleys on each side, 0.5 the middle
        let q = (d[k] + 0.45 * lam * nz(9.0, 0.0, 2) + 0.1 * lam * nz(2.2, 1.0, 2)) / lam;
        let (ni, phi) = (q.floor(), q - q.floor());
        // each strip's own character, changing along it (km 5 to 8): its half-width (tapering
        // to a point where it ends), its tilt (mostly high towards the massif: a cliff there,
        // a long back slope away from it) and its bend (a hanging trough or a vault)
        let own =
            |sc: f64, o: f64| 2.0 * fbm(x / sc + 31.7 * ni, y / sc - 17.3 * ni, s + o, 2) - 1.0;
        let width = 0.36 * smoothc(-0.5, -0.12, own(11.0, 2.0)) * (1.0 + 0.22 * nz(0.9, 3.0, 3));
        let tilt = (2.2 * own(14.0, 4.0) - 0.6).clamp(-1.0, 1.0);
        let bend = (2.4 * own(12.0, 5.0)).clamp(-1.0, 1.0);
        let base = lof[k] + 0.03 * rels[k];
        // crest over the valleys: more near the massif, under 3 km
        let hc = (0.35 + 0.65 * rels[k].min(1.0))
            * (0.65 + 0.35 * smoothc(22.0, 5.0, d[k]))
            * (1.0 + 0.5 * own(8.0, 6.0));
        let hc = hc.min((3.0 - base).max(0.2));
        let tb = (0.26 * hc).clamp(0.09, 0.25);
        let wd = width.max(0.02);
        let v = (phi - 0.5) / wd;
        let vc = v.clamp(-1.2, 1.2);
        // the bed's top
        let top = base
            + hc * (0.85
                + 0.3 * tilt * vc
                + 0.25
                    * if bend > 0.0 {
                        bend * (vc * vc - 0.4)
                    } else {
                        bend * 1.4 * vc * vc
                    });
        let hb = top - tb;
        // its edge (about 80 m wide here; the 20 m step makes the cliff), then the soft slope
        // down to the valley
        let out = (v.abs() - 1.0) * wd * lam;
        let reach = ((0.5 - wd) * lam).max(0.3);
        let zf = (hb - base).max(0.0);
        let ground = if out <= 0.0 {
            top
        } else {
            let slope = base + zf * (1.0 - out / reach).max(0.0).powf(1.4);
            slope + (top - slope).max(0.0) * smoothc(0.08, 0.0, out)
        };
        // where the strip tapers out, the slopes meet on a low marl spur
        let a = smoothc(0.03, 0.14, width);
        let ground = base + (ground - base) * (0.25 + 0.75 * a);
        f.hb[k] = hb as f32;
        f.t[k] = tb as f32;
        if kk < 0.01 || sea[k] != 0 {
            continue;
        }
        // the old rivers keep their way: gaps 0.5 to 1 km wide through the strips (cluses)
        let keep = smoothc(0.8, 6.0, near_river[k]);
        let eo = f64::from(e[k]);
        let ev = eo + (ground - eo) * kk * (keep + (1.0 - keep) * f64::from(u8::from(ground < eo)));
        if lith[k] == v2::LIMESTONE {
            let ks = kk * a;
            let inbed = smoothc(hb - 0.01, hb + 0.02, ev);
            f.hard[k] = 1.0 + ks * (0.35 * (1.0 - inbed) - 0.65 * inbed);
            // no cliff in the valley bottoms, where the next strip's bed takes over
            let side = smoothc(0.9, 0.6, out / reach);
            f.k[k] = (ks * side * (0.3 + 0.7 * keep)) as f32;
        }
        e[k] = ev.max(0.002) as f32;
    }
    // the cliffs fade out towards other rocks (no wall along a rock border)
    let kk: Vec<f64> = f.k.iter().map(|&v| f64::from(v)).collect();
    let kk = box_mean(&kk, n, 2);
    for k in 0..nn {
        f.k[k] = (1.6 * kk[k] - 0.6).clamp(0.0, 1.0) as f32;
    }
    f
}

/// Distance (km) to the cells at 0, in place (two-pass chamfer).
fn chamfer(d: &mut [f64], n: usize, gk: f64) {
    let (a, b) = (gk, gk * std::f64::consts::SQRT_2);
    let mut pass = |k: usize, i: usize, j: usize, dj: i64| {
        let mut m = d[k];
        let mut see = |di: i64, dj: i64, c: f64| {
            let (p, q) = (i as i64 + di, j as i64 + dj);
            if p >= 0 && q >= 0 && p < n as i64 && q < n as i64 {
                m = m.min(d[q as usize * n + p as usize] + c);
            }
        };
        see(dj, 0, a);
        see(0, dj, a);
        see(-1, dj, b);
        see(1, dj, b);
        d[k] = m;
    };
    for k in 0..n * n {
        pass(k, k % n, k / n, -1);
    }
    for k in (0..n * n).rev() {
        pass(k, k % n, k / n, 1);
    }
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
    let nz = |sc: f64, o: f64| 2.0 * fbm(x / sc, y / sc, sd + SEED + o, 3) - 1.0;
    // the rim is notched by couloirs and ribs: the bed's level wavers along it
    let hb = hb + tb * (0.25 * nz(0.45, 9.0) + 0.16 * nz(0.18, 10.0));
    let cut = smoothc(hb - 0.004, hb + 0.004, e);
    // the band's strength wavers a little along the edge (the bed is not as hard everywhere)
    // (the second bed dies out on gentle ground: no step across a valley floor)
    let steep = smoothc(0.08, 0.2, slope);
    let ks = k * (0.75 + 0.5 * fbm(x / 0.5, y / 0.5, sd + SEED + 8.0, 2)).min(1.0);
    let (lo, hi) = (hb - 0.5 * tb, hb + tb);
    let u = (e - lo) / (hi - lo);
    if u > 1.0 {
        // the plateau: bare beds breaking in low steps and shallow dry dells
        let f = smoothc(1.0, 1.3, u) * k;
        let dell = nz(0.5, 11.0).abs();
        let step = 0.012;
        let (a, p) = ((e / step).floor(), e / step - (e / step).floor());
        let st = (a + smoothc(0.55, 0.95, p)) * step;
        let rough = smoothc(-0.1, 0.3, nz(0.8, 12.0));
        return Fold {
            e: e + f * (0.4 * rough * (st - e) + 0.02 * smoothc(0.0, 0.35, dell) - 0.012),
            k,
            cut,
            ..none
        };
    }
    if u < 0.0 {
        // a second, thinner bed under the first in places: a low cliff across the slope
        let tb2 = 0.3 * tb;
        let hb2 = hb - 1.25 * tb;
        let k2 = k * steep * smoothc(0.0, 0.35, nz(1.6, 13.0));
        let (lo, hi) = (hb2 - tb2, hb2 + tb2);
        let u = (e - lo) / (hi - lo);
        if k2 <= 0.03 || !(0.0..=1.0).contains(&u) {
            return Fold { k, cut, ..none };
        }
        let m = profile(u);
        return Fold {
            e: e + k2 * (lo + m * (hi - lo) - e),
            k,
            cut: if u > 0.4 { 1.0 } else { cut },
            cliff: k2 > 0.35 && (0.42..=0.6).contains(&u) && slope > 0.03,
            top: lo + 0.9 * (hi - lo),
        };
    }
    Fold {
        e: e + ks * (lo + profile(u) * (hi - lo) - e),
        k,
        cut,
        cliff: ks > 0.35 && (0.42..=0.6).contains(&u) && slope > 0.03,
        top: lo + 0.9 * (hi - lo),
    }
}

/// The cliff profile over a band (0 to 1 both ways): a talus slope to the cliff's foot at a
/// third of the band, the cliff to nine tenths, the cap above.
fn profile(u: f64) -> f64 {
    0.33 * (u / 0.45).min(1.0).powf(1.6)
        + 0.57 * smoothc(0.45, 0.55, u)
        + 0.1 * ((u - 0.55) / 0.45).max(0.0)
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
/// gentle ground, more on shaded slopes, its rim no more than 12 m under its floor) and digs a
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
            if tk < 0.2 || h2(fi, fj, s + 2.0) > 0.9 * tk {
                continue;
            }
            let hh = |o: f64| h2(fi, fj, s + 3.0 + o);
            let r = (9.0 + 14.0 * hh(0.0)) * 0.005;
            let el = 1.0 + 1.2 * hh(1.0);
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
            // no more than 12 m under its floor: the water stands at the rim, its outlet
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
                    if !(0.002..=0.014).contains(&cv) || s0 > 0.3 || ring(i, j) < e(i, j) - 0.012 {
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
                    let d = u.hypot(v)
                        * (1.0 + 0.8 * (fbm(qx / 0.1, qy / 0.1, s + 7.0, 2) - 0.5).abs());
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
