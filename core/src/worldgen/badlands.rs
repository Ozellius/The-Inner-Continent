//! Badlands under a rim (2c-4b, Atlas ~3292, landmark reference "Badlands under a rim"): a
//! detail-pass step after the canyons, on soft rock in dry country with some relief
//! (`dry::badland_k` over 0.12). The Atlas builds one kind per sheet (about 5 by 3 km); here
//! the world is split in regions of `REGION` km, each with its own kind, rim level, bed
//! direction and colours, blended over the middle third between region centres so borders
//! fray instead of running straight.
//!
//! The Atlas sheet works on 20 m cells (4 px of 5 m), like the detail pass, so the build is
//! ported as written: Atlas lengths in px are ×5 m here, heights in m are /1000 km.
//!
//! 1. The upland above a wandering rim level is flattened (a hard bed caps it).
//! 2. Five kinds (user's maps, 12 and 15 Dec): dense and open gullied ground broken into short
//!    spurs; knobs; a scarp (one scalloped plateau edge, a flat basin and a few clay cones in
//!    front); coulees (a whole flat upland cut by a few branching valleys). Most badlands are
//!    pockets of a few hundred metres to 1.5 km. Pinnacle pockets are a step of their own
//!    (`pinnacles`), also outside dry country.
//! 3. Gullies: three rounds of routing over lightly roughened ground, each cell below the rim
//!    cut by the log of its catchment, wider for bigger catchments; every gully kept running
//!    downhill.
//! 4. Wash floors keep a little roughness; no cut goes below the nearest water.
//! 5. Bare clay where the cut slopes are steep (`CellOut::bad`, the colour set), and rills: the
//!    small gullies as lines, only where the ground is hollowed.

use super::detail::{area, chamfer, route};
use super::global::{Global, cubic};
use super::js::smoothc;
use super::landforms::Landforms;
use super::noise::{fbm, h2};
use super::tile::{CELL_KM, CellOut, DRY, RIVER, STREAM};

/// The full build runs where the strength is over this (Atlas: 0.12).
const BAD_MIN: f64 = 0.12;
/// Region size, km (one kind, rim, bed direction and colour set each).
const REGION: f64 = 5.0;
/// No bed coordinate (not tilted beds).
pub const NO_BED: f32 = -1.0e6;

/// Colour sets (Atlas pals): 1 pink, 2 red, 3 grey, 4 cream, 5 ochre.
pub const PINK: u8 = 1;
pub const RED: u8 = 2;
pub const GREY: u8 = 3;
pub const CREAM: u8 = 4;
pub const OCHRE: u8 = 5;
/// Not bare clay: a deep gully floor, where pines and shrubs may grow (user, 12 Dec).
pub const FLOOR: u8 = 6;
/// Bare ground with earth pinnacles (fairy chimneys) standing on it, drawn with their own mark.
pub const PINNACLE: u8 = 7;

/// What the step leaves besides the heights: the cells it touched and the rills (world km).
pub struct Out {
    pub zone: Vec<bool>,
    pub rills: Vec<Vec<(f64, f64)>>,
}

/// Atlas blurF: passes of a 5-point kernel (centre 4, sides 1, over 8), edges kept.
fn blur5(v: &[f64], nx: usize, ny: usize, passes: usize) -> Vec<f64> {
    let mut a = v.to_vec();
    for _ in 0..passes {
        let mut b = a.clone();
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let k = j * nx + i;
                b[k] = (a[k] * 4.0 + a[k - 1] + a[k + 1] + a[k - nx] + a[k + nx]) / 8.0;
            }
        }
        a = b;
    }
    a
}

/// A box mean of radius r cells, by running sums.
fn box_mean(v: &[f64], nx: usize, ny: usize, r: usize) -> Vec<f64> {
    let mut t = vec![0.0; v.len()];
    for j in 0..ny {
        let row = &v[j * nx..(j + 1) * nx];
        let mut pre = vec![0.0; nx + 1];
        for i in 0..nx {
            pre[i + 1] = pre[i] + row[i];
        }
        for i in 0..nx {
            let (a, b) = (i.saturating_sub(r), (i + r).min(nx - 1));
            t[j * nx + i] = (pre[b + 1] - pre[a]) / (b - a + 1) as f64;
        }
    }
    let mut o = vec![0.0; v.len()];
    let mut pre = vec![0.0; ny + 1];
    for i in 0..nx {
        for j in 0..ny {
            pre[j + 1] = pre[j] + t[j * nx + i];
        }
        for j in 0..ny {
            let (a, b) = (j.saturating_sub(r), (j + r).min(ny - 1));
            o[j * nx + i] = (pre[b + 1] - pre[a]) / (b - a + 1) as f64;
        }
    }
    o
}

/// Slope (m per m) at cell k: central differences, one-sided at the edges.
fn slope(f: &[f64], k: usize, nx: usize, ny: usize) -> f64 {
    let (i, j) = (k % nx, k / nx);
    let (a, b) = (i.saturating_sub(1), (i + 1).min(nx - 1));
    let (c, d) = (j.saturating_sub(1), (j + 1).min(ny - 1));
    let gx = (f[j * nx + b] - f[j * nx + a]) / ((b - a).max(1) as f64 * CELL_KM);
    let gy = (f[d * nx + i] - f[c * nx + i]) / ((d - c).max(1) as f64 * CELL_KM);
    gx.hypot(gy)
}

/// One region's draws (Atlas: rnd(…, 140) per sheet).
#[derive(Clone, Copy)]
struct Region {
    /// 0 dense, 1 open, 2 knobs, 3 scarp, 4 coulees.
    kind: usize,
    sparse: f64,
    quant: f64,
    ang: f64,
    r12: f64,
    r13: f64,
    r4: f64,
    /// How broken its badlands are: 0 one broad area, else the level of the patch noise.
    patch: f64,
    /// Centre, km.
    x: f64,
    y: f64,
}

fn region(g: &Global, i: i64, j: i64, sd: f64) -> Region {
    let r = |s: f64| h2(i as f64, j as f64, sd + s);
    let kr = r(1160.0);
    let (x, y) = ((i as f64 + 0.5) * REGION, (j as f64 + 0.5) * REGION);
    // five kinds, from the user's maps (12 and 15 Dec; the shares are Proposed): the draw is
    // weighed by the ground, coulees on gentle uplands with some grass, scarps and knobs where
    // there is height to cut
    let q = {
        let at = |v: f64| ((v / (g.m / 1000.0)).max(0.0) as usize).min(g.n - 1);
        at(y) * g.n + at(x)
    };
    let (rel, rain) = (1000.0 * f64::from(g.relief[q]), f64::from(g.p[q]));
    let share = [
        1.0,
        0.9,
        0.5 + 0.6 * smoothc(60.0, 140.0, rel),
        0.5 + 0.6 * smoothc(60.0, 140.0, rel),
        0.15 + 1.5 * smoothc(190.0, 100.0, rel) * (0.5 + 0.5 * smoothc(200.0, 350.0, rain)),
    ];
    let mut left = kr * share.iter().sum::<f64>();
    let kind = share
        .iter()
        .position(|&v| {
            left -= v;
            left < 0.0
        })
        .unwrap_or(0);
    let r9 = r(1161.0);
    let sparse = match kind {
        0 => 0.1 * r9,
        1 => 0.55 + 0.45 * r9,
        2 => 0.3,
        3 => 0.7,
        _ => 0.5,
    };
    Region {
        kind,
        sparse,
        quant: 0.42 + 0.3 * r(1162.0),
        ang: r(1163.0) * std::f64::consts::PI,
        r12: r(1165.0),
        r13: r(1166.0),
        r4: r(1167.0),
        patch: {
            let v = r(3360.0);
            // (the coulees' upland is whole already)
            if v < 0.35 || kind == 4 {
                0.0
            } else {
                0.44 + 0.16 * (v - 0.35) / 0.65
            }
        },
        x,
        y,
    }
}

/// The four regions around (x, y) with their weights (smooth over the middle third).
fn regions(g: &Global, x: f64, y: f64, sd: f64) -> [(Region, f64); 4] {
    // the lookup is warped (about ±1.5 km over 3 km), so region borders meander instead of
    // running along the grid (design: progressive interfaces)
    let wx = x + 3.0 * (fbm(x / 3.0, y / 3.0, sd + 1170.0, 3) - 0.5);
    let wy = y + 3.0 * (fbm(x / 3.0 + 7.0, y / 3.0, sd + 1171.0, 3) - 0.5);
    let (fx, fy) = (wx / REGION - 0.5, wy / REGION - 0.5);
    let (i0, j0) = (fx.floor(), fy.floor());
    let (tx, ty) = (smoothc(0.33, 0.67, fx - i0), smoothc(0.33, 0.67, fy - j0));
    let (i0, j0) = (i0 as i64, j0 as i64);
    [
        (region(g, i0, j0, sd), (1.0 - tx) * (1.0 - ty)),
        (region(g, i0 + 1, j0, sd), tx * (1.0 - ty)),
        (region(g, i0, j0 + 1, sd), (1.0 - tx) * ty),
        (region(g, i0 + 1, j0 + 1, sd), tx * ty),
    ]
}

/// The direction across a region's knobs (rad): across the structural grain where the grain is
/// clear, so they are a little longer along it; the region's own elsewhere.
fn bed_angle(g: &Global, rg: &Region) -> f64 {
    let gk = g.m / 1000.0;
    let (fx, fy) = (rg.x / gk - 0.5, rg.y / gk - 0.5);
    let (c2, s2) = (cubic(&g.fab_c, g.n, fx, fy), cubic(&g.fab_s, g.n, fx, fy));
    if c2.hypot(s2) > 0.3 {
        0.5 * s2.atan2(c2) + std::f64::consts::FRAC_PI_2
    } else {
        rg.ang
    }
}

/// Knob country at a point, 0 (the creases between) to about 1 (the tops): round knobs of 150 to
/// 400 m packed together, a little longer along the grain, their outlines warped so that no
/// rows or stripes form (user, 12 Dec: the striped ridges looked strange).
fn knobs(ang: f64, x: f64, y: f64, sd: f64) -> f64 {
    let x1 = x + 0.28 * (fbm(x / 0.4, y / 0.4, sd + 1144.0, 2) - 0.5);
    let y1 = y + 0.28 * (fbm(x / 0.4, y / 0.4, sd + 1145.0, 2) - 0.5);
    let (ca, sa) = (ang.cos(), ang.sin());
    let (u, v) = (x1 * ca + y1 * sa, y1 * ca - x1 * sa);
    let big = (2.0 * fbm(u / 0.24, v / 0.38, sd + 1153.0, 2) - 1.0).abs();
    let small = (2.0 * fbm(u / 0.11, v / 0.16, sd + 3340.0, 2) - 1.0).abs();
    (2.6 * big).min(1.0) * 0.75 + (2.6 * small).min(1.0) * 0.25
}

/// The clay cones standing in front of a scarp, 0 to 1 of the wall's height at (x, y): about
/// one in three squares of 800 m holds one, 60 to 150 m in radius, a little lopsided.
fn cone(x: f64, y: f64, sd: f64) -> f64 {
    const G: f64 = 0.8;
    let (i0, j0) = ((x / G).floor(), (y / G).floor());
    let mut v = 0.0f64;
    for dj in -1..=1 {
        for di in -1..=1 {
            let (i, j) = (i0 + f64::from(di), j0 + f64::from(dj));
            let r = |q: f64| h2(i, j, sd + 3344.0 + q);
            if r(0.0) > 0.35 {
                continue;
            }
            let (cx, cy) = ((i + r(1.0)) * G, (j + r(2.0)) * G);
            let rad = 0.06 + 0.09 * r(3.0);
            let d = (x - cx).hypot(y - cy) * (0.7 + 0.6 * fbm(x / 0.12, y / 0.12, sd + 3349.0, 2));
            v = v.max((0.35 + 0.55 * r(4.0)) * (1.0 - d / rad).max(0.0));
        }
    }
    v
}

/// Per cell: the zone, the kind weights (dense, open, knobs, scarp, coulees), sparseness, rim level.
struct At {
    bz: f64,
    /// The same, rising slowly inwards from the edge.
    deep: f64,
    kb: f64,
    w: [f64; 5],
    sparse: f64,
    lcq: f64,
    rel: f64,
}

/// The badland step on the sheet's cells (heights changed in place).
pub fn build(
    g: &Global,
    lf: &Landforms,
    cells: &mut [CellOut],
    blk: super::detail::Area,
    sd: f64,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
    cany: &[bool],
) -> Out {
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    let n = nx * ny;
    let mut res = Out {
        zone: vec![false; n],
        rills: Vec::new(),
    };
    let pos = |k: usize| {
        (
            (cx0 + k % nx) as f64 * CELL_KM + CELL_KM / 2.0,
            (cy0 + k / nx) as f64 * CELL_KM + CELL_KM / 2.0,
        )
    };
    // the strength on a coarse grid of 5 cells (100 m), read bilinearly
    let (gx, gy) = (nx / 5 + 2, ny / 5 + 2);
    let bk: Vec<f64> = (0..gx * gy)
        .map(|q| {
            let (i, j) = (q % gx, q / gx);
            let x = (cx0 + i * 5) as f64 * CELL_KM;
            let y = (cy0 + j * 5) as f64 * CELL_KM;
            let k = super::dry::badland_k(&lf.dry, g, x, y);
            if k <= BAD_MIN * 0.5 {
                return k;
            }
            // most badlands are pockets of a few hundred metres to 1.5 km in plain steppe
            // ground, some one broad area (user, 15 Dec: the example maps show far shorter ones)
            // (the lookup is warped, so no edge follows the noise's own squares)
            let x1 = x + 1.0 * (fbm(x / 0.7, y / 0.7, sd + 3364.0, 3) - 0.5);
            let y1 = y + 1.0 * (fbm(x / 0.7, y / 0.7, sd + 3365.0, 3) - 0.5);
            let (u, v) = (0.8 * x1 + 0.6 * y1, 0.8 * y1 - 0.6 * x1);
            let nz = fbm(u, v, sd + 3361.0, 4);
            let m: f64 = regions(g, x, y, sd)
                .iter()
                .map(|(rg, w)| w * smoothc(rg.patch - 0.05, rg.patch + 0.05, nz))
                .sum();
            k * m
        })
        .collect();
    if bk.iter().all(|&v| v <= BAD_MIN) {
        return res;
    }
    let bk_at = |k: usize| {
        let (fi, fj) = ((k % nx) as f64 / 5.0, (k / nx) as f64 / 5.0);
        let (i, j) = ((fi as usize).min(gx - 2), (fj as usize).min(gy - 2));
        let (u, v) = (fi - i as f64, fj - j as f64);
        let a = |i: usize, j: usize| bk[j * gx + i];
        (a(i, j) * (1.0 - u) + a(i + 1, j) * u) * (1.0 - v)
            + (a(i, j + 1) * (1.0 - u) + a(i + 1, j + 1) * u) * v
    };
    // how deep inside badland country a place lies (a mean over about 500 m): the cap and the
    // tilted beds rise slowly from its edge (user, 11 Dec: no abrupt edges)
    let inner: Vec<f64> = {
        let on: Vec<f64> = bk.iter().map(|&v| smoothc(0.0, 0.4, v)).collect();
        box_mean(&box_mean(&on, gx, gy, 2), gx, gy, 2)
    };
    let inner_at = |k: usize| {
        let (fi, fj) = ((k % nx) as f64 / 5.0, (k / nx) as f64 / 5.0);
        let (i, j) = ((fi as usize).min(gx - 2), (fj as usize).min(gy - 2));
        let (u, v) = (fi - i as f64, fj - j as f64);
        let a = |i: usize, j: usize| inner[j * gx + i];
        (a(i, j) * (1.0 - u) + a(i + 1, j) * u) * (1.0 - v)
            + (a(i, j + 1) * (1.0 - u) + a(i + 1, j + 1) * u) * v
    };
    let mut f: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
    let e_in = f.clone();
    // the local mean height over about 2 km, for the rim level (Atlas: a quantile of the sheet)
    let bl = box_mean(&f, nx, ny, 50);
    // the zone: the Atlas soft-rock mask, here the strength over its threshold with a frayed
    // edge (design: progressive interfaces, never a straight line)
    let mut at: Vec<Option<At>> = (0..n).map(|_| None).collect();
    for k in 0..n {
        let kb = bk_at(k);
        if kb < BAD_MIN * 0.6 || cells[k].water != DRY || cells[k].ice != 0 || cany[k] {
            continue;
        }
        let (x, y) = pos(k);
        // a wide transition (geology model, user 6 Dec): the gullies, the cap and the bare
        // clay come in gradually as the ground dries and the soft beds take over, full from
        // three times the threshold, not at once along a line
        let fr = 0.07 * (fbm(x / 0.5, y / 0.5, sd + 1150.0, 2) - 0.5) * 2.0;
        let bz = smoothc(BAD_MIN * 0.85, BAD_MIN * 3.0, kb + fr);
        if bz <= 0.0 {
            continue;
        }
        let rel = 1000.0
            * cubic(
                &g.relief,
                g.n,
                x / (g.m / 1000.0) - 0.5,
                y / (g.m / 1000.0) - 0.5,
            );
        let mut w = [0.0; 5];
        let (mut sparse, mut quant) = (0.0, 0.0);
        for (rg, wr) in regions(g, x, y, sd) {
            w[rg.kind] += wr;
            sparse += wr * rg.sparse;
            quant += wr * rg.quant;
        }
        // the rim level wanders (0.85 km), so the upland breaks into outliers: sod tables
        let lamp = (0.08 + 0.14 * w[1]) * rel / 1000.0;
        let lc = bl[k] + (quant - 0.5) * rel / 1000.0;
        let lcq = lc + lamp * (fbm(x / 0.85, y / 0.85, sd + 1143.0, 3) - 0.5) * 2.0;
        at[k] = Some(At {
            bz,
            deep: bz * smoothc(0.4, 0.95, inner_at(k) + 1.4 * fr),
            kb: kb.max(BAD_MIN),
            w,
            sparse,
            lcq,
            rel,
        });
        res.zone[k] = true;
    }
    // the water near: no cut goes below the nearest water's level (the gullies must drain to
    // it, and the hollows step would fill them as ponds); the beds open around it
    let mut dw = vec![1e9f64; n];
    let mut wl = vec![0.0f64; n];
    for k in 0..n {
        if cells[k].water != DRY {
            dw[k] = 0.0;
            wl[k] = e_in[k];
        }
    }
    chamfer(&mut dw, &mut wl, nx, ny);
    // 1. the cap: the upland above the rim flattened
    for k in 0..n {
        let Some(a) = &at[k] else { continue };
        if a.deep > 0.0 && f[k] > a.lcq {
            let (x, y) = pos(k);
            f[k] = a.lcq
                + (f[k] - a.lcq) * (1.0 - 0.75 * a.deep)
                + 0.0015 * a.deep * (fbm(x / 0.2, y / 0.2, sd + 1141.0, 2) - 0.5);
        }
    }
    // dense and open ground is broken into short spurs and knolls of 100 to 400 m, so no gully
    // runs straight down a long slope beside its neighbours (user, 15 Dec)
    for k in 0..n {
        let Some(a) = &at[k] else { continue };
        let wd = a.w[0] + 0.7 * a.w[1];
        if wd > 0.0 {
            let (x, y) = pos(k);
            let bump = 0.065 * (fbm(x / 0.36, y / 0.36, sd + 3363.0, 3) - 0.5);
            f[k] += a.deep * wd * bump * smoothc(0.06, 0.25, dw[k]);
        }
    }
    // the coulees' upland is nearly flat between its valleys
    for k in 0..n {
        let Some(a) = &at[k] else { continue };
        if a.w[4] > 0.0 {
            f[k] += 0.75 * a.deep * a.w[4] * (bl[k] - f[k]);
        }
    }
    // 2. knobs and the scarp wall
    // the scarp's plateau edge: the rim level read on smoothed ground, so it is one long line
    // and not a scatter of islands; the distance out from it makes the wall
    let mut de = vec![1e9f64; n];
    if at.iter().flatten().any(|a| a.w[3] > 0.0) {
        let sm = box_mean(&box_mean(&e_in, nx, ny, 8), nx, ny, 8);
        let mut lv = vec![0.0f64; n];
        for k in 0..n {
            let (x, y) = pos(k);
            let wob = 0.1 * (fbm(x / 1.2, y / 1.2, sd + 3343.0, 2) - 0.5);
            let rel = at[k].as_ref().map_or(0.1, |a| a.rel / 1000.0);
            if sm[k] > bl[k] + wob * rel {
                de[k] = 0.0;
            }
        }
        chamfer(&mut de, &mut lv, nx, ny);
    }
    for k in 0..n {
        let Some(a) = &at[k] else { continue };
        let (x, y) = pos(k);
        if a.w[2] > 0.0 {
            let hh = (0.17 * a.rel).clamp(20.0, 42.0) / 1000.0;
            let lift: f64 = regions(g, x, y, sd)
                .iter()
                .filter(|(rg, wr)| rg.kind == 2 && *wr > 0.0)
                .map(|(rg, wr)| wr * (knobs(bed_angle(g, rg), x, y, sd) - 0.45))
                .sum();
            f[k] += a.deep * hh * lift * smoothc(0.06, 0.25, dw[k]);
        }
        if a.w[3] > 0.0 && a.deep > 0.0 && de[k] > 0.0 {
            // spurs and bays along the edge, the wall about 120 m wide, then a short apron; the
            // basin in front nearly flat, with a few clay cones (user's map, 12 Dec)
            let hs = (0.4 * a.rel).clamp(45.0, 110.0) / 1000.0;
            let bay = (2.0 * fbm(x / 0.4, y / 0.4, sd + 1146.0, 3) - 1.0).abs();
            let d = de[k] - 0.2 * (1.0 - (3.0 * bay).min(1.0));
            let out = smoothc(0.05, 0.5, d);
            let flat = 0.7 * out * (bl[k] - f[k]);
            let drop = hs * (0.8 * smoothc(0.0, 0.12, d) + 0.2 * smoothc(0.1, 0.5, d));
            let cone = hs * smoothc(0.2, 0.4, d) * cone(x, y, sd);
            f[k] += a.w[3] * a.deep * (flat - drop + cone);
        }
    }
    // (the nearest water can be far off and high above, where this ground does not drain: it no
    // longer holds the ground up there, or the cuts stop dead along a straight line)
    let floor = |k: usize| {
        let free = smoothc(0.3, 0.8, dw[k]);
        (wl[k] + 0.0005).min(e_in[k])
            - free * ((wl[k] - e_in[k]).max(0.0) + 0.1 * (dw[k] - 0.3).max(0.0))
    };
    // (the distance averaged over about 200 m, so the sides do not copy every bend of the river
    // in scoops, with spurs and bays of their own, and fading out with no edge: user, 11 Dec)
    let side = {
        let near: Vec<f64> = dw.iter().map(|&v| v.min(1.5)).collect();
        box_mean(&box_mean(&near, nx, ny, 5), nx, ny, 4)
    };
    // the rivers through the badlands run in open valleys (geology model, user 6 Dec: the water
    // is led by the relief, not cut through it): within about 250 m of the water the ground is
    // held under a floor 30 m each side of the channel and walls of about 1 in 3, so the river
    // seems to have found its way along the low ground
    for k in 0..n {
        if at[k].is_some() && dw[k] < 0.6 {
            let (x, y) = pos(k);
            let spur = fbm(x / 0.4, y / 0.4, sd + 1154.0, 3);
            let reach = side[k] * (0.4 + 1.2 * spur);
            let open = smoothc(0.42, 0.12, reach);
            let wall = wl[k]
                + 0.001
                + (0.2 + 0.35 * spur) * (dw[k].min(side[k]) - 0.03).max(0.0)
                + (1.0 - open) * (f[k] - wl[k]).max(0.0);
            if f[k] > wall {
                let w = wall + 0.002 * (fbm(x / 0.12, y / 0.12, sd + 1152.0, 2) - 0.5);
                f[k] = w.max(floor(k)).min(f[k]);
            }
        }
    }
    for k in 0..n {
        if at[k].is_some() {
            f[k] = f[k].max(floor(k));
        }
    }
    let out: Vec<u8> = (0..n)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            u8::from(cells[k].water != DRY || i == 0 || j == 0 || i == nx - 1 || j == ny - 1)
        })
        .collect();
    // 2b. coulees: wide valleys with flat floors and steep sides reach into the flat upland and
    // end in blunt heads (user's map of prairie badlands, 12 Dec)
    if at.iter().flatten().any(|a| a.w[4] > 0.0) {
        let fr: Vec<f64> = (0..n)
            .map(|k| {
                let (x, y) = pos(k);
                f[k] + 0.11 * (fbm(x / 0.7, y / 0.7, sd + 3341.0, 3) - 0.5)
            })
            .collect();
        let rt = route(&fr, &out, nx, ny, wt);
        let ar = area(&rt);
        let (mut dc, mut lv) = (vec![1e9f64; n], vec![0.0f64; n]);
        // the catchment a coulee's head needs (cells): small in some places, where they branch
        // in short groups, large in others, where the upland stays whole; below its head a
        // coulee always runs on to the water
        let head = |k: usize| {
            let (x, y) = pos(k);
            400.0 + 3600.0 * smoothc(0.42, 0.62, fbm(x / 1.3, y / 1.3, sd + 3362.0, 2))
        };
        for k in 0..n {
            let Some(a) = &at[k] else { continue };
            let ak = f64::from(ar[k]);
            if a.w[4] <= 0.0 || ak < head(k) {
                continue;
            }
            let depth = (0.28 * a.rel).clamp(25.0, 70.0) / 1000.0
                * (0.55 + 0.45 * smoothc(1.0, 5.0, ak / head(k)));
            dc[k] = 0.0;
            lv[k] = (f[k] - depth).max(floor(k));
        }
        chamfer(&mut dc, &mut lv, nx, ny);
        for k in 0..n {
            let Some(a) = &at[k] else { continue };
            if a.w[4] <= 0.0 || dc[k] > 0.4 {
                continue;
            }
            let (x, y) = pos(k);
            let half = 0.02 + 0.13 * fbm(x / 0.25, y / 0.25, sd + 3342.0, 3);
            let wall = lv[k] + 0.6 * (dc[k] - half).max(0.0);
            if f[k] > wall {
                f[k] = (f[k] - smoothc(0.1, 0.6, a.w[4]) * a.deep * (f[k] - wall)).max(floor(k));
            }
        }
    }
    // 3. gullies
    let f0 = f.clone();
    let bl0 = blur5(&f0, nx, ny, 6);
    let nz: Vec<f64> = (0..n)
        .map(|k| {
            let Some(a) = &at[k] else { return 0.0 };
            let (x, y) = pos(k);
            // the fine scale goes from 80 m (dense) to 200 m (open): two fixed scales blended
            let fine = (1.0 - a.sparse) * fbm(x / 0.08, y / 0.08, sd + 1142.0, 3)
                + a.sparse * fbm(x / 0.2, y / 0.2, sd + 1149.0, 3);
            (10.0 * a.kb * (fine - 0.5)
                + 30.0 * a.kb * (fbm(x / 0.35, y / 0.35, sd + 1147.0, 2) - 0.5)
                + 26.0 * a.kb * (fbm(x / 0.8, y / 0.8, sd + 1148.0, 2) - 0.5))
                / 1000.0
        })
        .collect();
    let amin = |a: &At| 3.0 + 16.0 * a.sparse.powf(1.5);
    let mut low = vec![0.0f64; n];
    for it in 0..3 {
        let fr: Vec<f64> = (0..n).map(|k| f[k] + nz[k]).collect();
        let rt = route(&fr, &out, nx, ny, wt);
        let ar = area(&rt);
        low.iter_mut().for_each(|v| *v = 0.0);
        for k in 0..n {
            let Some(a) = &at[k] else { continue };
            if a.bz < 0.3 {
                continue;
            }
            let ak = f64::from(ar[k]);
            let am = amin(a);
            if ak < am || ak > 2500.0 {
                continue;
            }
            let below = smoothc(a.lcq + 0.004, a.lcq - 0.006, f0[k]);
            let relf = smoothc(0.015, 0.06, slope(&bl0, k, nx, ny));
            if below * relf < 0.05 {
                continue;
            }
            // (the coulees' upland keeps its sod: only the valley sides are gullied)
            let sod = 1.0 - a.w[4] * (1.0 - smoothc(0.12, 0.3, slope(&bl0, k, nx, ny)));
            let carve = (1.0 - 0.4 * a.w[3] - 0.4 * a.w[4]) * sod;
            let d = carve
                * a.kb
                * a.bz
                * below
                * relf
                * (3.0 + 5.0 * (ak / am * 1.0001).log2())
                * if it == 0 { 1.0 } else { 0.45 };
            let rr: i64 = if ak > 300.0 {
                2 + (2.0 * a.sparse).round() as i64
            } else if ak > 60.0 && a.sparse > 0.5 {
                2
            } else {
                1
            };
            if d > low[k] {
                low[k] = d;
            }
            let (ci, cj) = ((k % nx) as i64, (k / nx) as i64);
            for dj in -rr..=rr {
                for di in -rr..=rr {
                    if di == 0 && dj == 0 {
                        continue;
                    }
                    let (ii, jj) = (ci + di, cj + dj);
                    if ii < 0 || jj < 0 || ii >= nx as i64 || jj >= ny as i64 {
                        continue;
                    }
                    let hd = (di as f64).hypot(dj as f64);
                    if hd > rr as f64 + 0.3 {
                        continue;
                    }
                    let nb = jj as usize * nx + ii as usize;
                    let f2 = if rr >= 2 {
                        0.9 - 0.5 * (hd - 1.0).max(0.0) / rr as f64
                    } else {
                        0.45 / hd
                    };
                    if d * f2 > low[nb] {
                        low[nb] = d * f2;
                    }
                }
            }
        }
        let lowb = blur5(&low, nx, ny, 1);
        for k in 0..n {
            if low[k] > 0.0 || lowb[k] > 0.0 {
                f[k] -= (0.5 * low[k] + 0.5 * lowb[k]) / 1000.0;
                f[k] = f[k].max(floor(k));
            }
        }
        // every gully keeps running downhill (upstream first, so the fix carries down)
        for &k in rt.ord.iter().rev() {
            let k = k as usize;
            let rk = rt.r[k] as usize;
            let Some(a) = &at[k] else { continue };
            let ak = f64::from(ar[k]);
            if rk != k
                && ak >= amin(a)
                && ak <= 2500.0
                && a.bz > 0.3
                && at[rk].is_some()
                && f[rk] > f[k] - 0.00005
                && f[rk] < f[k] + 0.0025
            {
                f[rk] = (f[k] - 0.00005).max(floor(rk));
            }
        }
    }
    // 4. the wash floors keep a little roughness, so the water winds across them
    for k in 0..n {
        let Some(a) = &at[k] else { continue };
        let cut = (f0[k] - f[k]) * 1000.0;
        if a.bz > 0.3 && cut > 1.0 {
            f[k] = (f[k] + 0.22 * nz[k] * smoothc(1.0, 6.0, cut)).max(floor(k));
        }
    }
    // 5. bare clay, its colours, the beds
    let mut bare = vec![0.0f64; n];
    for k in 0..n {
        let Some(a) = &at[k] else { continue };
        let sl = slope(&f, k, nx, ny);
        let b0 = a.bz
            * smoothc(a.lcq + 0.005, a.lcq - 0.001, f0[k])
            * smoothc(0.05, 0.16, sl)
            * smoothc(0.5, 3.0, (f0[k] - f[k]) * 1000.0 + 2.5);
        let mut b = b0 * (1.0 - 0.5 * a.w[3] - 0.5 * a.w[4]);
        b = b.max(a.w[3] * a.bz * smoothc(0.22, 0.42, sl));
        b = b.max(a.w[4] * a.bz * smoothc(0.3, 0.5, sl));
        bare[k] = b;
    }
    let bare = blur5(&bare, nx, ny, 1);
    // the mean height around each cell over 2 cells, to find the gully bottoms
    let hol = box_mean(&f, nx, ny, 2);
    for k in 0..n {
        let Some(a) = &at[k] else { continue };
        cells[k].e = f[k] as f32;
        let (x, y) = pos(k);
        // pines and shrubs in the gully bottoms (user, 12 Dec: like Bryce Canyon): where rain
        // allows, in patches (more in wetter country), cells cut more than 4 m that lie below
        // their surroundings, or gentle, keep soil instead of bare clay
        let (p0, t0) = {
            let gk = g.m / 1000.0;
            let i = ((x / gk) as usize).min(g.n - 1);
            let j = ((y / gk) as usize).min(g.n - 1);
            (f64::from(g.p[j * g.n + i]), f64::from(g.t[j * g.n + i]))
        };
        if p0 > 250.0
            && t0 > -2.0
            && t0 < 24.0
            && (f0[k] - f[k]) * 1000.0 > 4.0
            && (slope(&f, k, nx, ny) < 0.3 || (hol[k] - f[k]) * 1000.0 > 1.0)
            && fbm(x / 0.25, y / 0.25, sd + 2011.0, 3) + 0.2 * smoothc(250.0, 700.0, p0) > 0.63
        {
            cells[k].bad = FLOOR;
            continue;
        }
        // the clay breaks into patches at its edge (geology model: a progressive transition)
        let patch = 0.45 + 0.3 * (fbm(x / 0.15, y / 0.15, sd + 1151.0, 2) - 0.5) * 2.0;
        if bare[k] <= patch * (1.0 + 0.6 * (1.0 - a.bz)) {
            continue;
        }
        let (p, t) = {
            let gk = g.m / 1000.0;
            let i = ((x / gk) as usize).min(g.n - 1);
            let j = ((y / gk) as usize).min(g.n - 1);
            (f64::from(g.p[j * g.n + i]), f64::from(g.t[j * g.n + i]))
        };
        // the colour set of the strongest region (Atlas ~3331), the weights shaken by a
        // two-scale noise so neighbouring sets interfinger over a band, never meet on a line
        let shake = |q: f64| {
            0.6 * (fbm(x / 0.6, y / 0.6, sd + 1230.0 + q, 4) - 0.5)
                + 0.4 * (fbm(x / 0.15, y / 0.15, sd + 1250.0 + q, 3) - 0.5)
        };
        let rg = regions(g, x, y, sd)
            .into_iter()
            .enumerate()
            .map(|(q, (r, w))| (r, w + 2.6 * shake(q as f64)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0)
            .unwrap_or_else(|| region(g, 0, 0, sd));
        // the family from the kind of soft beds (geology model), the shade within it from the
        // Atlas region values; the kinds' shares shaken the same way
        let kb = super::geology::soft_beds(x, y, t, p, sd);
        let ks = (kb[0] + kb[1] + kb[2]).max(1e-6);
        let kind = (0..3)
            .map(|a| (a, kb[a] / ks + 0.7 * shake(10.0 + a as f64)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(0, |v| v.0);
        cells[k].bad = match kind {
            2 => {
                if rg.r13 < 0.6 {
                    RED
                } else {
                    OCHRE
                }
            }
            1 => {
                if t < 11.0 && rg.r12 < 0.65 {
                    PINK
                } else {
                    CREAM
                }
            }
            _ => {
                if rg.r4 < 0.6 {
                    GREY
                } else {
                    CREAM
                }
            }
        };
    }
    // rills: the small gullies as fine lines, only where the ground is hollowed
    let fr: Vec<f64> = (0..n).map(|k| f[k] + 0.6 * nz[k]).collect();
    let rt = route(&fr, &out, nx, ny, wt);
    let ar = area(&rt);
    let bc = blur5(&f, nx, ny, 1);
    let mut seen = vec![false; n];
    let mut donors = vec![false; n];
    for k in 0..n {
        let Some(a) = &at[k] else { continue };
        let rmin = (2.0 * amin(a)).max(10.0);
        let rk = rt.r[k] as usize;
        if rk != k && f64::from(ar[k]) >= rmin {
            donors[rk] = true;
        }
    }
    for k in 0..n {
        let Some(a) = &at[k] else { continue };
        let rmin = (2.0 * amin(a)).max(10.0);
        if f64::from(ar[k]) < rmin || bare[k] < 0.4 || (bc[k] - f[k]) * 1000.0 < 1.0 || donors[k] {
            continue;
        }
        let mut pts: Vec<(f64, f64)> = Vec::new();
        let mut c = k;
        for _ in 0..200 {
            pts.push(pos(c));
            if seen[c]
                || ar[c] >= 160.0
                || bare[c] < 0.25
                || (pts.len() > 2 && (bc[c] - f[c]) * 1000.0 < 0.3)
            {
                break;
            }
            seen[c] = true;
            let rc = rt.r[c] as usize;
            if rc == c {
                break;
            }
            c = rc;
        }
        if pts.len() > 3 {
            res.rills.push(chaikin(&smooth3(pts), 2));
        }
    }
    res
}

/// Small valleys of earth pinnacles (fairy chimneys), dry or forested: erosion has opened a
/// steep soft slope down to a river and left the spires standing on the sides and the head of
/// the valley (user, 15 Dec: the pinnacle zone is a valley that opens on a river). 150 to 450 m
/// long; the share and sizes are Proposed. `keep`: cells left alone (the streams and banks).
pub fn pinnacles(
    g: &Global,
    cells: &mut [CellOut],
    blk: super::detail::Area,
    sd: f64,
    keep: &[bool],
) {
    const G: f64 = 1.8;
    // how far the river may lie from the square's point, and how far out the work reaches (cells)
    const FAR: i64 = 35;
    const R: i64 = 34;
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    let e: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
    let wet: Vec<bool> = cells.iter().map(|c| c.water != DRY).collect();
    let (x0, y0) = (cx0 as f64 * CELL_KM, cy0 as f64 * CELL_KM);
    let (x1, y1) = (x0 + nx as f64 * CELL_KM, y0 + ny as f64 * CELL_KM);
    let gk = g.m / 1000.0;
    let cell = |a: i64, b: i64| {
        (a >= 0 && b >= 0 && a < nx as i64 && b < ny as i64).then(|| b as usize * nx + a as usize)
    };
    for j in (y0 / G).floor() as i64..=(y1 / G).floor() as i64 {
        for i in (x0 / G).floor() as i64..=(x1 / G).floor() as i64 {
            let r = |q: f64| h2(i as f64, j as f64, sd + 3350.0 + q);
            if r(0.0) > 0.5 {
                continue;
            }
            let ci = (((i as f64 + r(1.0)) * G - x0) / CELL_KM).floor() as i64;
            let cj = (((j as f64 + r(2.0)) * G - y0) / CELL_KM).floor() as i64;
            // the mouth: the nearest permanent stream or river
            let mut mouth: Option<(i64, i64, i64)> = None;
            for dj in -FAR..=FAR {
                for di in -FAR..=FAR {
                    let d2 = di * di + dj * dj;
                    if d2 > FAR * FAR || mouth.is_some_and(|m| m.0 <= d2) {
                        continue;
                    }
                    if cell(ci + di, cj + dj)
                        .is_some_and(|k| matches!(cells[k].water, STREAM | RIVER))
                    {
                        mouth = Some((d2, ci + di, cj + dj));
                    }
                }
            }
            let Some((_, mi, mj)) = mouth else { continue };
            let Some(mk) = cell(mi, mj) else { continue };
            let zm = e[mk];
            // the head: the soft ground that climbs fastest from the mouth, with no other water
            // on the way
            let mut head: Option<(f64, i64, i64)> = None;
            for dj in -22i64..=22 {
                for di in -22i64..=22 {
                    let d = (di as f64).hypot(dj as f64);
                    if !(8.0..=22.0).contains(&d) {
                        continue;
                    }
                    let Some(k) = cell(mi + di, mj + dj) else {
                        continue;
                    };
                    let climb = (e[k] - zm) / (d * CELL_KM);
                    if wet[k]
                        || cells[k].ice != 0
                        || cells[k].cliff
                        || e[k] - zm < 0.03
                        || !(0.15..0.7).contains(&climb)
                        || head.is_some_and(|h| h.0 >= climb)
                    {
                        continue;
                    }
                    let crosses = (4..d as i64).any(|q| {
                        let t = q as f64 / d;
                        let a = mi + (di as f64 * t).round() as i64;
                        let b = mj + (dj as f64 * t).round() as i64;
                        cell(a, b).is_none_or(|k| wet[k])
                    });
                    if !crosses {
                        head = Some((climb, di, dj));
                    }
                }
            }
            let Some((climb, hi, hj)) = head else {
                continue;
            };
            let at_km = |a: i64, b: i64| {
                (
                    x0 + (a as f64 + 0.5) * CELL_KM,
                    y0 + (b as f64 + 0.5) * CELL_KM,
                )
            };
            let (mx, my) = at_km(mi, mj);
            let (qx, qy) = at_km(mi + hi, mj + hj);
            let soft = super::geology::allow(super::geology::Feature::Badlands, &g.geo.at(qx, qy));
            let t = cubic(&g.t, g.n, qx / gk - 0.5, qy / gk - 0.5);
            if soft < 0.4 || t < 0.0 {
                continue;
            }
            let len = (qx - mx).hypot(qy - my);
            let (ux, uy) = ((qx - mx) / len, (qy - my) / len);
            // the floor climbs gently, the head is at most 45 m deep
            let grade = (0.25 * climb).max(climb - 0.045 / len);
            let wide = 0.025 + 0.03 * r(3.0);
            // what the valley leaves at each cell: (cell, height, on the floor)
            let mut cut: Vec<(usize, f64, bool)> = Vec::new();
            let mut blocked = false;
            for dj in -R..=R {
                for di in -R..=R {
                    let Some(k) = cell(mi + di, mj + dj) else {
                        continue;
                    };
                    if wet[k] && !keep[k] {
                        continue;
                    }
                    let (x, y) = at_km(mi + di, mj + dj);
                    // the valley bends and its sides fray
                    let bend = 0.16 * (fbm(x / 0.3, y / 0.3, sd + 3356.0, 2) - 0.5);
                    let along = (x - mx) * ux + (y - my) * uy;
                    // (the far bank is left alone)
                    if along < 0.0 {
                        continue;
                    }
                    let across = (y - my) * ux - (x - mx) * uy + bend * smoothc(0.0, 0.12, along);
                    let over = (along - len).max(0.0);
                    let half = wide * (0.5 + fbm(x / 0.12, y / 0.12, sd + 3358.0, 2));
                    let side = (across.hypot(over) - half).max(0.0);
                    let rib = 0.5 + 1.0 * fbm(x / 0.05, y / 0.05, sd + 3357.0, 2);
                    let z = zm + 0.0005 + grade * along.clamp(0.0, len) + 0.8 * rib * side;
                    if e[k] - z < 0.0015 {
                        continue;
                    }
                    // (at the mouth the river's own banks are opened)
                    let near = di * di + dj * dj <= 36;
                    if wet[k] && near {
                        continue;
                    }
                    if (keep[k] || wet[k]) && !near {
                        // another stream would be left hanging over the valley
                        blocked = true;
                    } else {
                        cut.push((k, z, side <= 0.0));
                    }
                }
            }
            if blocked || cut.len() < 25 {
                continue;
            }
            for (k, z, bottom) in cut {
                super::detail::clear_flags(&mut cells[k]);
                cells[k].e = cells[k].e.min(z as f32);
                cells[k].bad = if bottom { FLOOR } else { PINNACLE };
            }
            // the ground between the spires drains: no closed pit is left
            let (a0, b0) = ((mi - R - 2).max(0), (mj - R - 2).max(0));
            let a1 = (mi + R + 2).min(nx as i64 - 1);
            let b1 = (mj + R + 2).min(ny as i64 - 1);
            let (w, h) = ((a1 - a0 + 1) as usize, (b1 - b0 + 1) as usize);
            let at = |q: usize| (b0 as usize + q / w) * nx + a0 as usize + q % w;
            let z: Vec<f64> = (0..w * h).map(|q| f64::from(cells[at(q)].e)).collect();
            let open: Vec<u8> = (0..w * h)
                .map(|q| {
                    let rim = q % w == 0 || q / w == 0 || q % w == w - 1 || q / w == h - 1;
                    u8::from(rim || wet[at(q)])
                })
                .collect();
            let rt = route(&z, &open, w, h, &|_, _| 1.0);
            for q in 0..w * h {
                let c = &mut cells[at(q)];
                if matches!(c.bad, PINNACLE | FLOOR) && rt.h[q] > z[q] {
                    c.e = rt.h[q].min(e[at(q)]) as f32;
                }
            }
        }
    }
}

/// Three passes of a 1-2-1 average, ends kept (Atlas smooth3).
fn smooth3(mut p: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    for _ in 0..3 {
        let q = p.clone();
        for i in 1..p.len() - 1 {
            p[i] = (
                (q[i - 1].0 + 2.0 * q[i].0 + q[i + 1].0) / 4.0,
                (q[i - 1].1 + 2.0 * q[i].1 + q[i + 1].1) / 4.0,
            );
        }
    }
    p
}

/// Chaikin corner cutting, ends kept.
fn chaikin(p: &[(f64, f64)], it: usize) -> Vec<(f64, f64)> {
    let mut l = p.to_vec();
    for _ in 0..it {
        let mut o = vec![l[0]];
        for s in 0..l.len() - 1 {
            let (a, b) = (l[s], l[s + 1]);
            o.push((a.0 * 0.75 + b.0 * 0.25, a.1 * 0.75 + b.1 * 0.25));
            o.push((a.0 * 0.25 + b.0 * 0.75, a.1 * 0.25 + b.1 * 0.75));
        }
        o.push(l[l.len() - 1]);
        l = o;
    }
    l
}
