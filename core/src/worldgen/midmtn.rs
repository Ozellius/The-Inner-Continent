//! Mid-mountains (M1 step 2c-4i), from the Biome Atlas: folded limestone (Vercors, Chartreuse,
//! Bauges, Saou, Céüse, Dévoluy references; Atlas ~3334–3352) and worn crystalline mountains
//! (Taillefer, Ariège; Atlas `midK`, ~3224).
//!
//! **Folded limestone** (user's Chartreuse and Bauges maps, 10 Dec) lies in strips parallel to
//! the front of the high crystalline massifs: each strip a tilted or bent plateau of one hard
//! bed, with soft marl valleys on both sides.
//!
//! 1. In the 100 m pass, before its erosion and the river tracing (`build`): the strips are
//!    counted by the smoothed distance to the nearest massif. Rivers that drained 8 km² or more
//!    before the folding keep their way through them (cluses). A great valley lies between
//!    the massif and the first strip; the outer ridges are closer and lower. The rims are
//!    cliffs mostly on the high side: elsewhere they have collapsed into slopes, stream heads
//!    notch them and cols cross the strips, so plateaus can be climbed (user, 10 Dec). `drain`
//!    empties the folds' hollows after the erosion, but for some long lakes.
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
/// The old rivers, that keep their way through the folds (antecedent), km² drained before the
/// folding; the new, smaller ones follow the folds and hardly cut them (user, 10 Dec).
const ANTECEDENT: f64 = 8.0;
/// Mean width (km) of the great valley along the massif's front, from its foot (Proposed).
const TROUGH: f64 = 3.4;

/// The fold fields of a world, 100 m: strength (0 to 1), the bed's base (km) and thickness
/// (km), and the erodibility factor the bed and the marl give the ground.
pub struct Folds {
    pub k: Vec<f32>,
    pub hb: Vec<f32>,
    pub t: Vec<f32>,
    pub hard: Vec<f64>,
    /// How far the rim is a cliff (1) rather than a collapsed, soft slope (0).
    pub c: Vec<f32>,
    /// The cells whose hollows are drained, and the basins of the long lakes (0 to 1).
    drains: Vec<bool>,
    pools: Vec<(usize, f64)>,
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
    lith: &mut [u8],
    lake_hint: &[f32],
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
        c: vec![1f32; nn],
        drains: Vec::new(),
        pools: Vec::new(),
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
    // (a massif of less than 12 km² is only a hill: no strips around it)
    let mut seen = vec![false; nn];
    for start in 0..nn {
        if seen[start] || core[start] < 0.6 {
            continue;
        }
        seen[start] = true;
        let mut cells = vec![start];
        let mut at = 0;
        while at < cells.len() {
            let k = cells[at];
            at += 1;
            let (i, j) = (k % n, k / n);
            for q in [
                (i > 0).then(|| k - 1),
                (i + 1 < n).then(|| k + 1),
                (j > 0).then(|| k - n),
                (j + 1 < n).then(|| k + n),
            ]
            .into_iter()
            .flatten()
            {
                if !seen[q] && core[q] >= 0.6 {
                    seen[q] = true;
                    cells.push(q);
                }
            }
        }
        if (cells.len() as f64) * gk * gk < 12.0 {
            for k in cells {
                core[k] = 0.0;
            }
        }
    }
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
    let (near_river, level): (Vec<f64>, Vec<f64>) = {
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
        // the level of the nearest such river, for the great valley's floor
        let mut lev: Vec<(f64, f64)> = (0..nn)
            .map(|k| {
                if sea[k] != 0 {
                    (0.0, 0.0)
                } else if area[k] >= ANTECEDENT {
                    (0.0, f64::from(fz[k]))
                } else {
                    (1e6, f64::from(fz[k]))
                }
            })
            .collect();
        let mut pass = |k: usize, i: usize, j: usize, dj: i64| {
            for (di, dj, c) in [
                (dj, 0, 1.0),
                (0, dj, 1.0),
                (-1, dj, std::f64::consts::SQRT_2),
                (1, dj, std::f64::consts::SQRT_2),
            ] {
                let (a, b) = (i as i64 + di, j as i64 + dj);
                if a >= 0 && b >= 0 && a < n as i64 && b < n as i64 {
                    let q = lev[b as usize * n + a as usize];
                    if q.0 + c < lev[k].0 {
                        lev[k] = (q.0 + c, q.1);
                    }
                }
            }
        };
        for k in 0..nn {
            pass(k, k % n, k / n, -1);
        }
        for k in (0..nn).rev() {
            pass(k, k % n, k / n, 1);
        }
        (dist, lev.iter().map(|v| v.1).collect())
    };
    // the valleys' floor: the local low ground, smoothed
    let lof: Vec<f64> = lo.iter().map(|&v| f64::from(v)).collect();
    let lof = box_mean(&lof, n, w);
    let rels: Vec<f64> = (0..nn).map(|k| f64::from(hi[k] - lo[k])).collect();
    let rels = box_mean(&rels, n, w);
    let around = box_mean(&kf, n, 3);
    // the great valley between the massif and the first strip (Proposed, accepted 10 Dec; as the
    // Grésivaudan): its floor is at the level of the rivers there, so it drains
    let wide = (1.5 / gk).round() as usize;
    let floor = box_mean(&box_mean(&level, n, wide), n, wide);
    let rt = (1.2 / gk).round() as usize;
    let kt = box_mean(&box_mean(&box_mean(&kf, n, rt), n, rt), n, rt);
    // inner strips 3.2 to 4.4 km apart (Chartreuse: about 3 to 4 km); from OUTER km beyond the
    // great valley, lower and narrower ridges closer together (the Bourget's)
    let lam1 = 3.2 + 1.2 * h2(2.0, 170.0, s);
    let lam2 = 0.72 * lam1;
    let inner = 3.0;
    let mut pools: Vec<(usize, f64)> = Vec::new();
    for k in 0..nn {
        let kk = kf[k];
        // (the bed's level is set a little around the folds too, so the tiles can read between)
        if around[k] < 1e-6 && kt[k] < 0.02 {
            continue;
        }
        let (i, j) = (k % n, k / n);
        let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
        let nz = |sc: f64, o: f64, oct: u32| 2.0 * fbm(x / sc, y / sc, s + o, oct) - 1.0;
        let dw = d[k] + 0.4 * lam1 * nz(11.0, 0.0, 1) + 0.1 * lam1 * nz(2.2, 1.0, 2);
        // ---- the great valley: 2 to 4 km wide, flat floored, dug in any rock but lava ----
        let wt = TROUGH * (1.0 + 0.45 * nz(12.0, 14.0, 2));
        let tr = smoothc(0.5, 1.5, dw) * smoothc(wt + 0.9, wt - 0.1, dw);
        let tr = tr * smoothc(0.06, 0.22, kt[k]);
        if tr > 0.0 && sea[k] == 0 && lith[k] != v2::VOLCANIC {
            let eo = f64::from(e[k]);
            // its floor rises gently to both sides, with low swells
            let z = floor[k] + 0.02 * (1.0 + nz(1.6, 15.0, 3)) + 0.12 * (1.0 - tr);
            if z < eo {
                e[k] = (eo + (z - eo) * tr).max(0.002) as f32;
            }
            f.hard[k] = 1.0 + 0.5 * tr;
            if tr > 0.6 && lith[k] == v2::LIMESTONE {
                lith[k] = v2::SOFT;
            }
        }
        if around[k] < 1e-6 || dw < wt {
            continue;
        }
        // ---- the strips: 0 and 1 are the soft valleys on each side, 0.5 the middle ----
        let q1 = (dw - wt) / lam1;
        let (ni, phi, lam, outer) = if q1 < inner {
            (q1.floor(), q1 - q1.floor(), lam1, 0.0)
        } else {
            let q2 = (q1 - inner) * lam1 / lam2;
            (inner + q2.floor(), q2 - q2.floor(), lam2, 1.0)
        };
        // each strip's own character, changing along it (km 5 to 8): its half-width (narrowing
        // to a point where it ends), its tilt (mostly high towards the massif: a cliff there,
        // a long back slope away from it) and its bend (a hanging trough or a vault)
        let own =
            |sc: f64, o: f64| 2.0 * fbm(x / sc + 31.7 * ni, y / sc - 17.3 * ni, s + o, 2) - 1.0;
        let wmax = 0.37 - 0.09 * outer;
        let width = wmax
            * ((own(11.0, 2.0) + 0.5 - 0.05 * outer) / 0.5).clamp(0.0, 1.0)
            * (1.0 + 0.25 * nz(0.9, 3.0, 3));
        let tilt = (2.2 * own(14.0, 4.0) - 0.6).clamp(-1.0, 1.0);
        // (the outer ridges are mostly vaults)
        let bend = (2.4 * own(12.0, 5.0) - 0.5 * outer).clamp(-1.0, 1.0);
        let base = lof[k] + 0.03 * rels[k];
        // crest over the valleys: more near the massif, under 3 km
        let hc = (0.35 + 0.65 * rels[k].min(1.0))
            * (0.65 + 0.35 * smoothc(22.0, 5.0, d[k]))
            * (1.0 + 0.5 * own(8.0, 6.0))
            * (1.0 - 0.35 * outer);
        let hc = hc.min((3.0 - base).max(0.2));
        let tb = (0.26 * hc).clamp(0.09, 0.25);
        let wd = width.max(0.02);
        // rounded cols: every 4 to 8 km a low saddle of soft ground crosses the strip
        let col = smoothc(0.13, 0.02, nz(5.0, 16.0, 2).abs()) * smoothc(-0.1, 0.2, own(5.0, 17.0));
        // breaches: shorter notches, where a stream's head has eaten the rim back and the cliff
        // has come down into a slope
        let notch = smoothc(0.13, 0.04, nz(2.0, 18.0, 2).abs());
        let v = (phi - 0.5) / wd;
        let vc = v.clamp(-1.2, 1.2);
        // each side's face: the high side a cliff over most of its length, the low side mostly a
        // soft slope; both change along the strip
        let side = if v < 0.0 { -1.0 } else { 1.0 };
        let face = own(5.0, 20.0 + side) * 1.3 + 0.6 * side * tilt + 0.22;
        let hardf = smoothc(-0.15, 0.1, face);
        let soft_face = 1.0 - hardf * (1.0 - notch);
        // the bed's top; a central valley along the hanging troughs, a small stream's way
        let axis = (v + 0.5 * nz(1.5, 24.0, 2)).abs();
        let vale = 0.22 * tb.max(0.12) * smoothc(0.5, 0.0, axis) * smoothc(-0.2, 0.4, bend);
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
        // its edge: about 80 m wide under a cliff (the 20 m step makes it), up to 1 km of even
        // slope, biting into the plateau, where the rim has collapsed; then the soft slope down
        // to the valley
        let out = (v.abs() - 1.0) * wd * lam;
        let half = (wd * lam).max(0.05);
        let ew = 0.08 + 0.35 * soft_face;
        let bite = (soft_face * (0.25 + 0.4 * notch)).min(0.75 * half);
        let reach = ((0.5 - wd) * lam).max(0.3);
        let zf = (hb - base).max(0.0);
        let slope = base
            + zf * (1.0 - (out + bite).max(0.0) / (reach + bite))
                .max(0.0)
                .powf(1.15);
        let ground = slope + (top - vale - slope).max(0.0) * smoothc(ew, -bite, out);
        // a col: the bed worn through, a rounded saddle
        let ground = ground - 0.55 * col * (ground - base).max(0.0);
        // where the strip tapers out, the slopes meet on a low marl spur
        let a = smoothc(0.01, 0.09, width);
        let ground = base + (ground - base) * (0.2 + 0.8 * a);
        f.hb[k] = hb as f32;
        f.t[k] = tb as f32;
        if kk < 0.01 || sea[k] != 0 {
            continue;
        }
        // the old rivers keep their way: gaps 0.5 to 1 km wide through the strips (cluses)
        let keep = smoothc(0.8, 6.0, near_river[k]);
        let eo = f64::from(e[k]);
        // (a strip that has died out leaves the ground much as it was: no bare flat)
        let kg = kk * (0.35 + 0.65 * a);
        let ev = eo + (ground - eo) * kg * (keep + (1.0 - keep) * f64::from(u8::from(ground < eo)));
        if lith[k] == v2::LIMESTONE {
            let ks = kk * a;
            let inbed = smoothc(hb - 0.01, hb + 0.02, ev) * (1.0 - col);
            f.hard[k] = 1.0 + ks * (0.35 * (1.0 - inbed) - 0.65 * inbed);
            // no cliff in the valley bottoms, where the next strip's bed takes over
            let edge = smoothc(0.9, 0.6, out / reach);
            f.k[k] = (ks * edge * (0.3 + 0.7 * keep)) as f32;
            f.c[k] = ((1.0 - soft_face) * (1.0 - col)) as f32;
        }
        // long lakes lie in some valleys between the outer ridges, where the strips' own noise
        // makes a basin
        let pl = outer
            * smoothc(0.17, 0.05, phi.min(1.0 - phi))
            * smoothc(0.05, 0.3, 2.0 * fbm(x / 6.0, y / 6.0, s + 25.0, 2) - 1.0)
            * smoothc(0.5, 0.8, kk)
            * smoothc(400.0, 700.0, f64::from(p[k]));
        if pl > 0.0 {
            pools.push((k, pl));
        }
        e[k] = ev.max(0.002) as f32;
    }
    // the folds' valleys drain: their rivers cut through what dams them (cluses), so hollows
    // are the exception
    let in_folds: Vec<bool> = (0..nn)
        .map(|k| (around[k] > 0.05 || kt[k] > 0.1) && lake_hint[k] <= 0.3)
        .collect();
    breach(e, sea, &in_folds, n, gk, sd);
    (f.drains, f.pools) = (in_folds, pools);
    // the cliffs fade out towards other rocks (no wall along a rock border)
    let kk: Vec<f64> = f.k.iter().map(|&v| f64::from(v)).collect();
    let kk = box_mean(&kk, n, 2);
    // and no scrap of cliff stands alone on a collapsed rim
    let cc: Vec<f64> = f.c.iter().map(|&v| f64::from(v)).collect();
    for (c, m) in f.c.iter_mut().zip(box_mean(&cc, n, 3)) {
        *c = smoothc(0.35, 0.75, m) as f32;
    }
    for k in 0..nn {
        f.k[k] = (1.6 * kk[k] - 0.6).clamp(0.0, 1.0) as f32;
    }
    f
}

/// After the erosion: drains the hollows it left in the folds, and digs the long lakes' basins.
pub fn drain(f: &Folds, e: &mut [f32], sea: &[u8], n: usize, gk: f64, sd: f64) {
    if f.drains.is_empty() {
        return;
    }
    breach(e, sea, &f.drains, n, gk, sd);
    for &(k, pl) in &f.pools {
        e[k] = (f64::from(e[k]) - 0.045 * pl).max(0.002) as f32;
    }
}

/// Drains the hollows of the marked cells, after their rivers' age (user, 10 Dec). Where 8 km² or
/// more drain into a hollow, an old river has cut the way its water spills: a valley in a
/// rounded V, falling evenly, up to 10 km long and 300 m deep (a cluse where it goes through a
/// ridge). A smaller one (a new river's) is filled with a floor sloping to its outlet, or, one in
/// three where it is large, left to hold a lake.
fn breach(e: &mut [f32], sea: &[u8], on: &[bool], n: usize, gk: f64, sd: f64) {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let nn = n * n;
    // (heights as whole tenths of a millimetre, so they order)
    let key = |v: f32| (f64::from(v) * 1e7) as i64;
    let mut par = vec![usize::MAX; nn];
    let mut fill = vec![0f32; nn];
    let mut done = vec![false; nn];
    let mut order = Vec::with_capacity(nn);
    let mut heap = BinaryHeap::new();
    for k in 0..nn {
        let (i, j) = (k % n, k / n);
        if sea[k] != 0 || i == 0 || j == 0 || i == n - 1 || j == n - 1 {
            done[k] = true;
            fill[k] = e[k];
            heap.push(Reverse((key(e[k]), k)));
        }
    }
    let around = |k: usize| {
        let (i, j) = ((k % n) as i64, (k / n) as i64);
        v2::NEIGH.into_iter().filter_map(move |(di, dj)| {
            let (a, b) = (i + di, j + dj);
            (a >= 0 && b >= 0 && a < n as i64 && b < n as i64).then(|| b as usize * n + a as usize)
        })
    };
    while let Some(Reverse((_, k))) = heap.pop() {
        order.push(k);
        for q in around(k) {
            if !done[q] {
                done[q] = true;
                par[q] = k;
                fill[q] = e[q].max(fill[k]);
                heap.push(Reverse((key(fill[q]), q)));
            }
        }
    }
    let mut area = vec![gk * gk; nn];
    for &k in order.iter().rev() {
        if par[k] != usize::MAX {
            let a = area[k];
            area[par[k]] += a;
        }
    }
    // the hollows: joined flooded cells, each old, filled or left
    let mut pits: Vec<usize> = (0..nn).filter(|&k| on[k] && fill[k] > e[k]).collect();
    pits.sort_by(|&a, &b| e[a].total_cmp(&e[b]).then(a.cmp(&b)));
    const OLD: u8 = 1;
    const FILLED: u8 = 2;
    const LEFT: u8 = 3;
    let mut what = vec![0u8; nn];
    for &start in &pits {
        if what[start] != 0 {
            continue;
        }
        what[start] = LEFT;
        let mut cells = vec![start];
        let mut at = 0;
        while at < cells.len() {
            let k = cells[at];
            at += 1;
            for q in around(k) {
                if what[q] == 0 && fill[q] > e[q] {
                    what[q] = LEFT;
                    cells.push(q);
                }
            }
        }
        let most = cells.iter().map(|&k| area[k]).fold(0.0, f64::max);
        let km2 = cells.len() as f64 * gk * gk;
        let luck = h2((start % n) as f64, (start / n) as f64, sd + SEED + 30.0);
        let w = if most >= ANTECEDENT {
            OLD
        } else if km2 < 0.3 || luck > 0.33 {
            FILLED
        } else {
            LEFT
        };
        for k in cells {
            what[k] = w;
        }
    }
    let far = (10.0 / gk) as usize;
    for &start in &pits {
        if what[start] != OLD {
            continue;
        }
        let z = e[start];
        let mut path = Vec::new();
        let mut k = par[start];
        while k != usize::MAX && e[k] >= z && path.len() <= far {
            path.push(k);
            k = par[k];
        }
        let top = path.iter().map(|&k| e[k]).fold(z, f32::max);
        if path.len() > far || path.is_empty() || k == usize::MAX || top - z > 0.3 {
            continue;
        }
        let (z0, z1) = (f64::from(z), f64::from(e[k]));
        let l = path.len() as f64 + 1.0;
        for (s, &k) in path.iter().enumerate() {
            let zs = (z0 + (z1 - z0) * (s as f64 + 1.0) / l).max(0.001);
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            for dj in -4i64..=4 {
                for di in -4i64..=4 {
                    let (a, b) = (i + di, j + dj);
                    if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                        continue;
                    }
                    let q = b as usize * n + a as usize;
                    if sea[q] != 0 {
                        continue;
                    }
                    let d = ((di * di + dj * dj) as f64).sqrt() * gk;
                    let side = zs + 0.16 * d + 0.9 * d * d;
                    if side < f64::from(e[q]) {
                        e[q] = side as f32;
                    }
                }
            }
        }
    }
    // the new rivers' floors, from their outlets up
    for &k in &order {
        let p = par[k];
        if p == usize::MAX || what[k] != FILLED {
            continue;
        }
        let rise = 0.006 * gk as f32;
        e[k] = e[k].max(e[p].min(fill[k]) + rise);
    }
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
/// (the slope as it is to the cliff's foot, the cliff, the cap above), where the rim has not
/// collapsed (`Global::fold_c`). A monotone remap: it only reorders heights, so no hollow is made.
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
    let c = cubic(&g.fold_c, g.n, fx, fy).clamp(0.0, 1.0);
    let nz = |sc: f64, o: f64| 2.0 * fbm(x / sc, y / sc, sd + SEED + o, 3) - 1.0;
    // the cliff's place in the bed wavers along it: couloirs and ribs (the bed's top does not:
    // a wavering top left a shelf and a second rise behind the rim; user, 10 Dec)
    let uc = 0.36 + 0.1 * nz(0.45, 9.0) + 0.07 * nz(0.18, 10.0);
    let cut = smoothc(hb - 0.004, hb + 0.004, e);
    // the band's strength wavers a little along the edge (the bed is not as hard everywhere)
    let ks = k
        * c
        * smoothc(0.15, 0.35, slope)
        * (0.75 + 0.5 * fbm(x / 0.5, y / 0.5, sd + SEED + 8.0, 2)).min(1.0);
    let (lo, hi) = (hb - 0.5 * tb, hb + 1.1 * tb);
    let u = (e - lo) / (hi - lo);
    if u > 1.0 {
        // the plateau: bare beds breaking in low steps and shallow dry dells
        let f = smoothc(1.0, 1.4, u) * k;
        let dell = nz(0.5, 11.0).abs();
        let step = 0.012;
        let (a, p) = ((e / step).floor(), e / step - (e / step).floor());
        let st = (a + smoothc(0.55, 0.95, p)) * step;
        let rough = smoothc(-0.1, 0.3, nz(0.8, 12.0));
        return Fold {
            // (only the dells are lowered: lowering the whole top left a bank along the rim)
            e: e + f * (0.4 * rough * (st - e) - 0.015 * smoothc(0.3, 0.0, dell)),
            k,
            cut,
            ..none
        };
    }
    if u < 0.0 {
        return Fold { k, cut, ..none };
    }
    Fold {
        e: e + ks * (lo + profile(u, uc) * (hi - lo) - e),
        k,
        cut,
        cliff: ks > 0.35 && (uc - 0.06..=uc + 0.06).contains(&u) && slope > 0.03,
        top: lo + (uc + 0.06 + 0.55 * (CAP - uc)) * (hi - lo),
    }
}

/// Where the cliff's rise has gone again, in shares of the band.
const CAP: f64 = 0.74;

/// The cliff profile over a band (0 to 1 both ways): the slope as it is up to the cliff's foot
/// just under `uc`, the cliff, then the slope again, eased up to the bed's top. It never lowers
/// the ground, so where the cliff dies out it leaves no trench in the slope, and no shelf.
fn profile(u: f64, uc: f64) -> f64 {
    // the rise of the cliff over the slope, gone again well under the plateau: a raised rim
    // would stand as a bank along its edge
    let room = 0.55 * (CAP - uc);
    u + room * smoothc(uc - 0.06, uc + 0.06, u) * ((CAP - u) / (CAP - uc - 0.06)).clamp(0.0, 1.0)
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
