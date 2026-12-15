//! Ravined edges of wet plateaus (review E13, user's maps of 13 Dec and go of 15 Dec; values
//! Proposed): on soft rock at the jungle's margin, short ravines with rounded
//! heads bite back from the plateau's edge into its top, which stays whole between them. Never
//! in mountain country (a first wet canyon style cut ordinary mountain valleys, TRANSMISSION
//! 348) nor on limestone, whose water sinks. Every floor falls to the water or the plain below,
//! so no ravine holds a lake.

use super::detail::{Area, area, box_blur, chamfer, route};
use super::geology::{Feature, allow};
use super::global::{Global, cubic};
use super::js::smoothc;
use super::noise::fbm;
use super::tile::{CELL_KM, CellOut, DRY};

const SEED: f64 = 3400.0;

/// How much a place is wet, soft, raised ground outside the mountains, 0 to 1.
pub fn k(g: &Global, x: f64, y: f64) -> f64 {
    let at = |v: &[f32]| cubic(v, g.n, x / (g.m / 1000.0) - 0.5, y / (g.m / 1000.0) - 0.5);
    // only by the jungle's margin: the drier open savanna keeps its plain slopes (user, 15 Dec)
    let wet = smoothc(1220.0, 1330.0, at(&g.p)) * smoothc(13.0, 16.0, at(&g.t));
    if wet <= 0.0 {
        return 0.0;
    }
    let geo = g.geo.at(x, y);
    wet * smoothc(0.5, 0.85, allow(Feature::Badlands, &geo))
        * smoothc(0.02, 0.06, geo.hand)
        * g.units.share_soft(super::units::RAVINE_IN, x, y)
}

/// Cuts the ravines on the sheet (before the hollows and the streams).
pub fn build(
    g: &Global,
    cells: &mut [CellOut],
    blk: Area,
    sd: f64,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
) {
    let Area { cx0, cy0, nx, ny } = blk;
    let n = nx * ny;
    let pos = |k: usize| {
        (
            (cx0 + k % nx) as f64 * CELL_KM + CELL_KM / 2.0,
            (cy0 + k / nx) as f64 * CELL_KM + CELL_KM / 2.0,
        )
    };
    // the strength on a coarse grid of 5 cells (100 m), read bilinearly
    let (gx, gy) = (nx / 5 + 2, ny / 5 + 2);
    let kg: Vec<f64> = (0..gx * gy)
        .map(|q| {
            let x = (cx0 + (q % gx) * 5) as f64 * CELL_KM;
            let y = (cy0 + (q / gx) * 5) as f64 * CELL_KM;
            // (a ragged border)
            (k(g, x, y) * (0.6 + 0.8 * fbm(x / 1.2, y / 1.2, sd + SEED, 3))).min(1.0)
        })
        .collect();
    if kg.iter().all(|&v| v < 0.1) {
        return;
    }
    let kz = |k: usize| {
        let (fi, fj) = ((k % nx) as f64 / 5.0, (k / nx) as f64 / 5.0);
        let (i, j) = ((fi as usize).min(gx - 2), (fj as usize).min(gy - 2));
        let (u, v) = (fi - i as f64, fj - j as f64);
        let a = |i: usize, j: usize| kg[j * gx + i];
        (a(i, j) * (1.0 - u) + a(i + 1, j) * u) * (1.0 - v)
            + (a(i, j + 1) * (1.0 - u) + a(i + 1, j + 1) * u) * v
    };
    let f: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
    // the plateau's edge: where the ground, read over about 300 m, falls away; the ravines reach
    // some 300 m back from it into the flat top
    let sm = box_blur(&box_blur(&f, nx, ny, 6), nx, ny, 6);
    let edge: Vec<f64> = (0..n)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            let (a, b) = (i.saturating_sub(2), (i + 2).min(nx - 1));
            let (c, d) = (j.saturating_sub(2), (j + 2).min(ny - 1));
            let sx = (sm[j * nx + b] - sm[j * nx + a]) / ((b - a) as f64 * CELL_KM);
            let sy = (sm[d * nx + i] - sm[c * nx + i]) / ((d - c) as f64 * CELL_KM);
            smoothc(0.06, 0.13, sx.hypot(sy))
        })
        .collect();
    let edge = box_blur(&box_blur(&edge, nx, ny, 7), nx, ny, 7);
    let out: Vec<u8> = (0..n)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            u8::from(cells[k].water != DRY || i == 0 || j == 0 || i == nx - 1 || j == ny - 1)
        })
        .collect();
    // the water led over ground bent by broad noise, so the ravines wind and branch
    let fr: Vec<f64> = (0..n)
        .map(|k| {
            let (x, y) = pos(k);
            f[k] + 0.05 * (fbm(x / 0.6, y / 0.6, sd + SEED + 1.0, 3) - 0.5)
        })
        .collect();
    let rt = route(&fr, &out, nx, ny, wt);
    let ar = area(&rt);
    // the floors, from the water up: each a little above the one it runs to
    let mut lv = f.clone();
    let mut dc = vec![1e9f64; n];
    for &k in &rt.ord {
        let k = k as usize;
        let r = rt.r[k] as usize;
        if out[k] != 0 || r == k {
            continue;
        }
        let s = kz(k) * smoothc(0.15, 0.6, edge[k]);
        if s <= 0.05 {
            continue;
        }
        let (x, y) = pos(k);
        // the catchment a head needs (cells): small in places, where ravines crowd, large in
        // others, where the edge stays whole
        let head = 45.0 + 330.0 * smoothc(0.4, 0.6, fbm(x / 1.4, y / 1.4, sd + SEED + 2.0, 2));
        let a = f64::from(ar[k]);
        if a < 0.4 * head {
            continue;
        }
        let rel = 1000.0
            * cubic(
                &g.relief,
                g.n,
                x / (g.m / 1000.0) - 0.5,
                y / (g.m / 1000.0) - 0.5,
            );
        let depth = (0.2 * rel).clamp(28.0, 60.0) / 1000.0 * smoothc(0.3, 3.0, a / head);
        let z = (f[k] - s * depth).max(lv[r].min(f[r]) + 0.0002);
        if z < f[k] - 0.002 {
            lv[k] = z;
            dc[k] = 0.0;
        }
    }
    chamfer(&mut dc, &mut lv, nx, ny);
    // how deep each cell is cut, km: a rounded floor, sides of about 20 degrees, and a shoulder
    // that bends over into the plateau with no sharp rim (user, 15 Dec: smoother)
    let cut: Vec<f64> = (0..n)
        .map(|k| {
            if dc[k] > 0.35 {
                return 0.0;
            }
            let (x, y) = pos(k);
            let half = 0.01 + 0.05 * fbm(x / 0.3, y / 0.3, sd + SEED + 3.0, 2);
            let side = 0.28 + 0.2 * fbm(x / 0.25, y / 0.25, sd + SEED + 4.0, 2);
            let d = dc[k];
            let up = side * d * d / (d + half);
            const SHOULDER: f64 = 0.008;
            let c = f[k] - lv[k] - up;
            if c <= -SHOULDER {
                0.0
            } else if c < SHOULDER {
                (c + SHOULDER) * (c + SHOULDER) / (4.0 * SHOULDER)
            } else {
                c
            }
        })
        .collect();
    let soft = box_blur(&box_blur(&cut, nx, ny, 1), nx, ny, 1);
    for k in 0..n {
        // (water and ice stay as they are; a cut under half a metre does not show)
        if soft[k] < 0.0005 || cells[k].water != DRY || cells[k].ice != 0 {
            continue;
        }
        // (for the forest that fills it: full depth from 24 m below the old ground)
        cells[k].ravine = (soft[k] / 0.003).ceil().clamp(1.0, 8.0) as u8;
        cells[k].e = (f[k] - soft[k]) as f32;
    }
    // the smoothing must not dam a floor: going down each ravine, no cell stands above the last
    for &k in rt.ord.iter().rev() {
        let k = k as usize;
        let r = rt.r[k] as usize;
        if cells[k].ravine != 0 && lv[k] < f[k] && cells[r].water == DRY && cells[r].ice == 0 {
            cells[r].e = cells[r].e.min(cells[k].e);
        }
    }
}
