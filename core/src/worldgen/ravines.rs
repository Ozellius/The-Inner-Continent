//! Ravined edges of wet plateaus (review E13, user's maps of 13 Dec and go of 15 Dec; values
//! Proposed): on soft rock at the jungle's margin, short ravines with rounded
//! heads bite back from the plateau's edge into its top, which stays whole between them. Never
//! in mountain country (a first wet canyon style cut ordinary mountain valleys, TRANSMISSION
//! 348) nor on limestone, whose water sinks. Every floor falls to the water or the plain below,
//! so no ravine holds a lake.

use super::detail::{Area, area, box_blur, chamfer, par_fill, route};
use super::geology::{Feature, allow};
use super::global::{Global, cubic};
use super::js::smoothc;
use super::noise::fbm;
use super::tile::{CELL_KM, CellOut, DRY};

const SEED: f64 = 3400.0;
/// From v8 a side is never cut deeper than its ravine and this much, km.
const SPARE: f64 = 0.02;

/// How much a place is a mountain's raised soft plateau (G7) in country wet enough for streams
/// to cut it (the dry ones are badlands), 0 to 1.
fn apron(g: &Global, x: f64, y: f64) -> f64 {
    if g.apron.is_empty() {
        return 0.0;
    }
    let at = |v: &[f32]| cubic(v, g.n, x / (g.m / 1000.0) - 0.5, y / (g.m / 1000.0) - 0.5);
    let a = at(&g.apron).clamp(0.0, 1.0);
    if a <= 0.0 {
        return 0.0;
    }
    a * smoothc(420.0, 600.0, at(&g.p_eff))
}

/// How much a place is wet, soft, raised ground outside the mountains, 0 to 1.
pub fn k(g: &Global, x: f64, y: f64) -> f64 {
    let at = |v: &[f32]| cubic(v, g.n, x / (g.m / 1000.0) - 0.5, y / (g.m / 1000.0) - 0.5);
    // only by the jungle's margin: the drier open savanna keeps its plain slopes (user, 15 Dec)
    let wet = smoothc(1220.0, 1330.0, at(&g.p_eff)) * smoothc(13.0, 16.0, at(&g.t));
    if wet <= 0.0 {
        return 0.0;
    }
    let geo = g.geo.at(x, y);
    let k =
        wet * smoothc(0.5, 0.85, allow(Feature::Badlands, &geo)) * smoothc(0.02, 0.06, geo.hand);
    g.units.times_soft(k, super::units::RAVINE_IN, x, y)
}

/// Cuts the ravines on the sheet (before the hollows and the streams).
pub fn build(
    g: &Global,
    cold: &super::cold::Cold,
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
    let kg: Vec<f64> = par_fill(gx * gy, |q| {
        let x = (cx0 + (q % gx) * 5) as f64 * CELL_KM;
        let y = (cy0 + (q / gx) * 5) as f64 * CELL_KM;
        // (a ragged border)
        let k = (k(g, x, y).max(apron(g, x, y))
            * (0.6 + 0.8 * fbm(x / 1.2, y / 1.2, sd + SEED, 3)))
        .min(1.0);
        // (from v8 none beside the ice: it stays whole, so it stood over the cut around it)
        if g.version >= 8 && k > 0.0 {
            k * smoothc(0.1, 0.6, cold.ice_dist(g, x, y))
        } else {
            k
        }
    });
    if kg.iter().all(|&v| v < 0.1) {
        return;
    }
    // on a mountain's soft plateau (user, 22 Dec): how far the ground stands over the lowest
    // within 900 m, and the climate's hand: narrow and sharp in jungle, rounded in temperate
    // country, shallow in the cold
    let gk = g.m / 1000.0;
    let read = |v: &[f32], x: f64, y: f64| cubic(v, g.n, x / gk - 0.5, y / gk - 0.5);
    let pg: Vec<[f64; 4]> = par_fill(gx * gy, |q| {
        let x = (cx0 + (q % gx) * 5) as f64 * CELL_KM;
        let y = (cy0 + (q / gx) * 5) as f64 * CELL_KM;
        let a = apron(g, x, y);
        if a <= 0.0 {
            return [0.0; 4];
        }
        let here = read(&g.e, x, y);
        let mut lo = here;
        for dj in -4..=4 {
            for di in -4..=4 {
                let (u, v) = (f64::from(di) * 0.22, f64::from(dj) * 0.22);
                if u * u + v * v < 0.85 {
                    lo = lo.min(read(&g.e, x + u, y + v));
                }
            }
        }
        let (t, p) = (read(&g.t, x, y), read(&g.p_eff, x, y));
        [
            a,
            (here - lo).max(0.0),
            smoothc(18.0, 22.0, t) * smoothc(1300.0, 1800.0, p),
            smoothc(5.0, 1.0, t),
        ]
    });
    let plat = |k: usize| {
        let (i, j) = (((k % nx) + 2) / 5, ((k / nx) + 2) / 5);
        pg[j.min(gy - 1) * gx + i.min(gx - 1)]
    };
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
    let edge: Vec<f64> = par_fill(n, |k| {
        let (i, j) = (k % nx, k / nx);
        let (a, b) = (i.saturating_sub(2), (i + 2).min(nx - 1));
        let (c, d) = (j.saturating_sub(2), (j + 2).min(ny - 1));
        let sx = (sm[j * nx + b] - sm[j * nx + a]) / ((b - a) as f64 * CELL_KM);
        let sy = (sm[d * nx + i] - sm[c * nx + i]) / ((d - c) as f64 * CELL_KM);
        smoothc(0.06, 0.13, sx.hypot(sy))
    });
    let edge = box_blur(&box_blur(&edge, nx, ny, 7), nx, ny, 7);
    // (the ravines of a mountain's plateau reach a kilometre back into it)
    let deep = if pg.iter().any(|v| v[0] > 0.0) {
        box_blur(&box_blur(&edge, nx, ny, 22), nx, ny, 22)
    } else {
        Vec::new()
    };
    let out: Vec<u8> = (0..n)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            u8::from(cells[k].water != DRY || i == 0 || j == 0 || i == nx - 1 || j == ny - 1)
        })
        .collect();
    // the water led over ground bent by broad noise, so the ravines wind and branch
    let fr: Vec<f64> = par_fill(n, |k| {
        let (x, y) = pos(k);
        // (a plateau's even sides shed their water in sheets: finer folds gather it)
        let pa = plat(k)[0];
        let fine = if pa > 0.0 {
            0.06 * pa * (fbm(x / 0.3, y / 0.3, sd + SEED + 5.0, 2) - 0.5)
        } else {
            0.0
        };
        f[k] + 0.05 * (fbm(x / 0.6, y / 0.6, sd + SEED + 1.0, 3) - 0.5) + fine
    });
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
        let [pa, stand, jungle, cold] = plat(k);
        let near = smoothc(0.15, 0.6, edge[k]);
        let s = kz(k)
            * if pa > 0.0 {
                near.max(smoothc(0.03, 0.25, deep[k]))
                    .max(smoothc(0.025, 0.06, stand))
            } else {
                near
            };
        if s <= 0.05 {
            continue;
        }
        let (x, y) = pos(k);
        // the catchment a head needs (cells): small in places, where ravines crowd, large in
        // others, where the edge stays whole
        let head = 45.0 + 330.0 * smoothc(0.4, 0.6, fbm(x / 1.4, y / 1.4, sd + SEED + 2.0, 2));
        // (on a mountain's plateau 1.5 to 7 hectares: short side ravines 200 to 500 m
        // apart that branch, closer in jungle)
        let head = if pa > 0.0 {
            (40.0 + 0.4 * (head - 45.0)) * (1.0 - 0.55 * jungle + 0.8 * cold)
        } else {
            head
        };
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
        let depth = if pa > 0.0 {
            (0.75 * stand).clamp(0.015, 0.16) * (1.0 - 0.6 * cold) * smoothc(0.3, 4.0, a / head)
        } else {
            (0.2 * rel).clamp(28.0, 60.0) / 1000.0 * smoothc(0.3, 3.0, a / head)
        };
        let z = (f[k] - s * depth).max(lv[r].min(f[r]) + 0.0002);
        if z < f[k] - 0.002 {
            lv[k] = z;
            dc[k] = 0.0;
        }
    }
    // (from v8 each cell also learns how deep the ravine it lies by is)
    let mut own = Vec::new();
    if g.version >= 8 {
        own = (0..n).map(|k| f[k] - lv[k]).collect();
        chamfer(&mut dc.clone(), &mut own, nx, ny);
    }
    chamfer(&mut dc, &mut lv, nx, ny);
    // how deep each cell is cut, km: a rounded floor, sides of about 20 degrees, and a shoulder
    // that bends over into the plateau with no sharp rim (user, 15 Dec: smoother)
    let cut: Vec<f64> = par_fill(n, |k| {
        if dc[k] > 0.6 {
            return 0.0;
        }
        let (x, y) = pos(k);
        let half = 0.01 + 0.05 * fbm(x / 0.3, y / 0.3, sd + SEED + 3.0, 2);
        let side = 0.28 + 0.2 * fbm(x / 0.25, y / 0.25, sd + SEED + 4.0, 2);
        let [pa, _, jungle, cold] = plat(k);
        let (half, side) = if pa > 0.0 {
            (
                half * (1.6 - 1.3 * jungle + 0.8 * cold),
                side * (1.2 + 0.6 * jungle - 0.5 * cold),
            )
        } else {
            (half, side)
        };
        let d = dc[k];
        let up = side * d * d / (d + half);
        const SHOULDER: f64 = 0.008;
        let c = f[k] - lv[k] - up;
        let c = if c <= -SHOULDER {
            0.0
        } else if c < SHOULDER {
            (c + SHOULDER) * (c + SHOULDER) / (4.0 * SHOULDER)
        } else {
            c
        };
        // (from v8 a side cuts no deeper than its ravine and dies out before its reach ends: a
        // mountain rising beside a ravine was shaved off, up to 600 m of it, down to a sheer
        // edge where the reach stopped, 28 Dec)
        if own.is_empty() {
            c
        } else {
            c.min((own[k] + SPARE) * smoothc(0.55, 0.25, d))
        }
    });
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::cold::Cold;
    use crate::worldgen::noise::h2;
    use crate::worldgen::tile::{CELLS, Stage, cell_stage};
    use crate::worldgen::{biomes, global, landforms, rivers, world};

    /// A soft plateau under a mountain: its ravines cut the plateau, 160 m deep at most, and
    /// never shave off the mountain that rises beside them (28 Dec: walls 600 to 1,100 m high).
    #[test]
    fn ravines_do_not_shave_the_mountain_beside_them() {
        let ws =
            world::WorldSettings::parse("G8_S20_R3_T12_P1100_C1_W2_Acollision_D0.6_Y0.5").unwrap();
        let sd = ws.seed * 101.0;
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let mut g = global::build(&w, ws.size_km, sd, global::Fabric::Strike);
        let mut net = rivers::trace(&g, sd);
        let lf = landforms::place(&g, &mut net, sd);
        // a plain, the plateau's edge, the plateau, and a mountain at 45 degrees behind it
        let ground = |y: f64| {
            0.3 + 0.35 * smoothc(12.0, 11.4, y) + 0.04 * (11.4 - y).max(0.0) + (10.0 - y).max(0.0)
        };
        let n = g.n;
        g.e = (0..n * n)
            .map(|k| ground(((k / n) as f64 + 0.5) * g.m / 1000.0) as f32)
            .collect();
        g.apron = vec![1.0; n * n];
        g.p_eff = vec![1100.0; n * n];
        let blk = Area {
            cx0: 6 * CELLS,
            cy0: 8 * CELLS,
            nx: 5 * CELLS,
            ny: 5 * CELLS,
        };
        let km = |c: usize| (c as f64 + 0.5) * CELL_KM;
        let mut cells: Vec<CellOut> = (0..blk.nx * blk.ny)
            .map(|k| {
                let (cx, cy) = (blk.cx0 + k % blk.nx, blk.cy0 + k / blk.nx);
                let mut c = cell_stage(&g, &net, &lf, cx, cy, sd, Stage::Pre);
                (c.water, c.ice) = (DRY, 0);
                c.e = ground(km(cy)) as f32;
                c
            })
            .collect();
        let before: Vec<f32> = cells.iter().map(|c| c.e).collect();
        let wt = |k: usize, q: usize| 0.4 + 1.2 * h2((k * 8 + q) as f64, 1.0, sd);
        build(&g, &Cold::none(net.nt), &mut cells, blk, sd, &wt);
        let deepest = cells
            .iter()
            .zip(&before)
            .map(|(c, b)| b - c.e)
            .fold(0.0, f32::max);
        assert!(deepest > 0.06, "no ravine: {deepest} km");
        assert!(deepest < 0.2, "a ravine cut {deepest} km deep");
    }
}
