//! Humid tropics (M1 2c-4g; landmark reference "Tropical", Atlas ~3368). Deep weathering under
//! rainforest rounds low country into countless small domes (multi-convex hills, "half
//! oranges") packed side by side; creeks breach every hollow between them and their floors
//! spread flat and swampy under the trees.

use super::detail::{area, box_blur, route};
use super::geology::{Feature, allow};
use super::global::{Global, cubic};
use super::js::smoothc;
use super::noise::{fbm, h2};
use super::tile::{CELL_KM, CellOut, DRY, SEASONAL, STREAM};

/// How much a place is humid tropical low country (Atlas `jgK`, without the sheet's mesa
/// share): hot (19 to 23 °C), wet (1400 to 2000 mm), low relief (700 to 300 m over about
/// 3 km), not limestone.
pub fn k(g: &Global, x: f64, y: f64) -> f64 {
    let at = |v: &[f32]| cubic(v, g.n, x / (g.m / 1000.0) - 0.5, y / (g.m / 1000.0) - 0.5);
    let rel = 1000.0 * at(&g.relief);
    smoothc(19.0, 23.0, at(&g.t))
        * smoothc(1400.0, 2000.0, at(&g.p))
        * smoothc(700.0, 300.0, rel)
        * allow(Feature::MultiConvex, &g.geo.at(x, y))
        // only in dome country (landscape units, TRANSMISSION 345)
        * g.units.share_soft(super::units::DOMES_IN, x, y)
}

/// `k` with a ragged edge (user, 12 Dec: the domes' country showed as a round patch): the
/// strength shifted by noise at 1.2 km and 300 m, for the domes and their 5 m contours alike.
pub fn k_rag(g: &Global, x: f64, y: f64, sd: f64) -> f64 {
    k(g, x, y)
        + 0.36 * (fbm(x / 1.2, y / 1.2, sd + 1676.0, 3) - 0.5)
        + 0.14 * (fbm(x / 0.3, y / 0.3, sd + 1677.0, 2) - 0.5)
}

/// Whether the map draws 5 m contours here (Atlas: humid tropical country under 160 m of
/// relief, where the domes are 14 to 35 m high), on a ragged edge.
pub fn fine_contours(g: &Global, x: f64, y: f64, sd: f64) -> bool {
    let rel = 1000.0
        * cubic(
            &g.relief,
            g.n,
            x / (g.m / 1000.0) - 0.5,
            y / (g.m / 1000.0) - 0.5,
        );
    let lim = 160.0 * (0.7 + 0.6 * fbm(x / 1.2, y / 1.2, sd + 1678.0, 3));
    if rel >= lim || k_rag(g, x, y, sd) <= K_MIN {
        return false;
    }
    // (nor on a hill the sheet's relief does not know, a hogback or an outlier of the mountains'
    // edge: the ground itself, 800 m around, under 90 m of relief)
    let gk = g.m / 1000.0;
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for (dx, dy) in [
        (0.0, 0.0),
        (0.4, 0.0),
        (-0.4, 0.0),
        (0.0, 0.4),
        (0.0, -0.4),
        (0.8, 0.0),
        (-0.8, 0.0),
        (0.0, 0.8),
        (0.0, -0.8),
        (0.56, 0.56),
        (-0.56, 0.56),
        (0.56, -0.56),
        (-0.56, -0.56),
    ] {
        let z = cubic(&g.e, g.n, (x + dx) / gk - 0.5, (y + dy) / gk - 0.5);
        lo = lo.min(z);
        hi = hi.max(z);
    }
    hi - lo.max(0.0) < 0.09
}

/// The Atlas threshold of the block (`jgK > 0.3`).
pub const K_MIN: f64 = 0.3;
/// A creek starts at 40 cells (1.6 ha) of catchment (Atlas `Ach`).
const CREEK_CELLS: f32 = 40.0;
/// Each breach step drops 2 cm (Atlas 0.02 m).
const BREACH: f64 = 0.000_02;

/// Multi-convex hills and swampy creek floors on the sheet. Returns the swampy floors.
pub fn hills(
    g: &Global,
    cells: &mut [CellOut],
    blk: super::detail::Area,
    sd: f64,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
) -> Vec<bool> {
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    let n = nx * ny;
    let mut swamp = vec![false; n];
    let pos = |k: usize| {
        (
            (cx0 + k % nx) as f64 * CELL_KM + CELL_KM / 2.0,
            (cy0 + k / nx) as f64 * CELL_KM + CELL_KM / 2.0,
        )
    };
    // the strength on a coarse grid of 5 cells (100 m), read bilinearly
    let (gx, gy) = (nx / 5 + 2, ny / 5 + 2);
    let kg: Vec<(f64, f64)> = (0..gx * gy)
        .map(|q| {
            let (x, y) = (
                (cx0 + (q % gx) * 5) as f64 * CELL_KM,
                (cy0 + (q / gx) * 5) as f64 * CELL_KM,
            );
            let rel = 1000.0
                * cubic(
                    &g.relief,
                    g.n,
                    x / (g.m / 1000.0) - 0.5,
                    y / (g.m / 1000.0) - 0.5,
                );
            (k_rag(g, x, y, sd).max(0.0), rel)
        })
        .collect();
    if std::env::var("TROP_DBG").is_ok() {
        let mx = kg.iter().map(|v| v.0).fold(0.0, f64::max);
        let (x, y) = (
            (cx0 + nx / 2) as f64 * CELL_KM,
            (cy0 + ny / 2) as f64 * CELL_KM,
        );
        let at = |v: &[f32]| cubic(v, g.n, x / (g.m / 1000.0) - 0.5, y / (g.m / 1000.0) - 0.5);
        eprintln!(
            "trop: kmax {mx:.2} centre t {:.1} p {:.0} rel {:.0} lime {:.2}",
            at(&g.t),
            at(&g.p),
            1000.0 * at(&g.relief),
            g.geo.at(x, y).limestone
        );
    }
    if kg.iter().all(|v| v.0 <= K_MIN * 0.5) {
        return swamp;
    }
    let at = |k: usize| {
        let (fi, fj) = ((k % nx) as f64 / 5.0, (k / nx) as f64 / 5.0);
        let (i, j) = ((fi as usize).min(gx - 2), (fj as usize).min(gy - 2));
        let (u, v) = (fi - i as f64, fj - j as f64);
        let a = |i: usize, j: usize, s: usize| {
            let p = kg[j * gx + i];
            if s == 0 { p.0 } else { p.1 }
        };
        let b = |s| {
            (a(i, j, s) * (1.0 - u) + a(i + 1, j, s) * u) * (1.0 - v)
                + (a(i, j + 1, s) * (1.0 - u) + a(i + 1, j + 1, s) * u) * v
        };
        (b(0), b(1))
    };
    // the blend weight: the Atlas switches the block on above 0.3; here it fades in from 0.15,
    // and fades out within 160 m of rivers, lakes and the sea (they keep their banks) and 40 m of
    // streams
    let mut dw = vec![u16::MAX; n];
    let mut q: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
    // (a stream line starts 6 cells out, so the domes come within 40 m of it)
    for kk in 0..n {
        let w = cells[kk].water;
        if w != DRY {
            dw[kk] = if matches!(w, STREAM | SEASONAL) { 6 } else { 0 };
            q.push_back(kk);
        }
    }
    while let Some(c) = q.pop_front() {
        if dw[c] >= 8 {
            continue;
        }
        let (ci, cj) = (c % nx, c / nx);
        for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
            let (i, j) = (ci as i64 + di, cj as i64 + dj);
            if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                continue;
            }
            let kk = j as usize * nx + i as usize;
            if dw[kk] > dw[c] + 1 {
                dw[kk] = dw[c] + 1;
                q.push_back(kk);
            }
        }
    }
    let wgt: Vec<f64> = (0..n)
        .map(|kk| {
            if cells[kk].water != DRY || cells[kk].ice != 0 {
                return 0.0;
            }
            let kv = at(kk).0;
            kv * smoothc(K_MIN * 0.5, K_MIN, kv) * smoothc(1.0, 8.0, f64::from(dw[kk]))
        })
        .collect();
    if wgt.iter().all(|&w| w <= 0.0) {
        return swamp;
    }
    // the domes: two staggered, warped lattices of rounded domes, spacing 13 to 20 cells (260 to
    // 400 m), slightly stretched; the second lattice 0.71 times as wide, turned, sparser and
    // lower. The lattice is fixed for the world (Atlas: per sheet).
    let sp = 13.0 + 7.0 * h2(1.0, 190.0, sd + 3305.0);
    let el = 1.0 + 0.6 * h2(2.0, 190.0, sd + 3305.0);
    let an = h2(3.0, 190.0, sd + 3305.0) * 3.14;
    let dome = |x: f64, y: f64| {
        let wx = 8.0 * (fbm(x / 0.4, y / 0.4, sd + 3306.0, 2) - 0.5);
        let wy = 8.0 * (fbm(x / 0.4, y / 0.4, sd + 1662.0, 2) - 0.5);
        let (xc, yc) = (x / CELL_KM + wx, y / CELL_KM + wy);
        let mut best: f64 = 0.0;
        for l2 in 0..2 {
            let sp2 = if l2 == 1 { sp * 0.71 } else { sp };
            let a2 = an + l2 as f64 * 1.1;
            let (c2, s2) = (a2.cos(), a2.sin());
            let sdl = sd + 1663.0 + 10.0 * l2 as f64;
            let u = (xc * c2 + yc * s2) / el;
            let v = -xc * s2 + yc * c2;
            let (gi, gj) = ((u / sp2).floor(), (v / sp2).floor());
            for dj in -1..=1 {
                for di in -1..=1 {
                    let (ii, jj) = (gi + f64::from(di), gj + f64::from(dj));
                    if l2 == 1 && h2(ii, jj, sdl + 5.0) < 0.45 {
                        continue;
                    }
                    let cu = (ii + 0.1 + 0.8 * h2(ii, jj, sdl)) * sp2;
                    let cv = (jj + 0.1 + 0.8 * h2(ii, jj, sdl + 1.0)) * sp2;
                    let r = sp2 * (0.5 + 0.4 * h2(ii, jj, sdl + 2.0));
                    let d = (u - cu).hypot(v - cv) / r;
                    if d < 1.0 {
                        let h = if l2 == 1 { 0.7 } else { 1.0 }
                            * (0.45 + 0.55 * h2(ii, jj, sdl + 3.0))
                            * (1.0 - d * d).powf(0.75);
                        best = best.max(h);
                    }
                }
            }
        }
        best
    };
    let mut f: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
    let bl = box_blur(&box_blur(&box_blur(&f, nx, ny, 4), nx, ny, 4), nx, ny, 4);
    let hd = |kk: usize| (0.22 * at(kk).1).clamp(14.0, 70.0) * at(kk).0.min(1.0) / 1000.0;
    for kk in 0..n {
        if wgt[kk] <= 0.0 {
            continue;
        }
        let (x, y) = pos(kk);
        f[kk] += (bl[kk] + hd(kk) * dome(x, y) - f[kk]) * wgt[kk];
    }
    // the creeks breach every hollow between the domes (each cell, from the top down, lowers
    // its receiver below itself)
    let out: Vec<u8> = (0..n)
        .map(|kk| {
            let (i, j) = (kk % nx, kk / nx);
            u8::from(cells[kk].water != DRY || i == 0 || j == 0 || i == nx - 1 || j == ny - 1)
        })
        .collect();
    let rt = route(&f, &out, nx, ny, wt);
    for &kk in rt.ord.iter().rev() {
        let (kk, r) = (kk as usize, rt.r[kk as usize] as usize);
        if r != kk && out[r] == 0 && wgt[r] > 0.0 && f[r] > f[kk] - BREACH {
            f[r] = f[kk] - BREACH;
        }
    }
    // their floors spread flat and wet: height above the nearest creek decides the floor
    let rt = route(&f, &out, nx, ny, wt);
    let a = area(&rt);
    let (mut ch_h, mut ch_a) = (vec![0.0f64; n], vec![0.0f32; n]);
    for &kk in &rt.ord {
        let (kk, r) = (kk as usize, rt.r[kk as usize] as usize);
        if a[kk] >= CREEK_CELLS || r == kk {
            ch_h[kk] = f[kk];
            ch_a[kk] = a[kk];
        } else {
            ch_h[kk] = ch_h[r];
            ch_a[kk] = ch_a[r];
        }
    }
    let mut n_sw = 0;
    for kk in 0..n {
        if wgt[kk] < K_MIN * 0.5 {
            continue;
        }
        let (x, y) = pos(kk);
        let hand = (f[kk] - ch_h[kk]) * 1000.0;
        let fw = (1.2 + 1.3 * (f64::from(ch_a[kk] / CREEK_CELLS) + 1.0).log2())
            .clamp(1.0, 7.0)
            .min(0.16 * hd(kk) * 1000.0)
            * (0.6 + 0.8 * fbm(x / 0.45, y / 0.45, sd + 1670.0, 2));
        if hand < fw {
            f[kk] = ch_h[kk] + hand * 0.25 / 1000.0;
            if ch_a[kk] >= CREEK_CELLS * 2.0 && hand < 0.35 * fw {
                swamp[kk] = true;
                n_sw += 1;
            }
        }
    }
    if n_sw < 100 {
        swamp.iter_mut().for_each(|s| *s = false);
    }
    for kk in 0..n {
        if wgt[kk] > 0.0 {
            cells[kk].e = f[kk] as f32;
        }
    }
    swamp
}
