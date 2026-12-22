//! Scree cones (user, 11 Dec: the cones of the Atlas "Alluvial fans" sheet): irregular cones of
//! fallen stones against the foot of cliffs, here and there, each below the notch in the face
//! that feeds it.
//!
//! One chance per square of `STEP` km of the world, more on rock that breaks (limestone,
//! crystalline) and in frost country. In the square the best foot of a wall is found: a steep
//! face above, gentler ground below. From it the steepest way up the face is the couloir: it is
//! cut as a groove opening into a niche at the rim, so the contours bend in above the cone. The
//! cone spreads from low in the couloir, steep at its top and gentler at its toe, with a ragged
//! outline, only over ground lower than itself; it never buries water.
//!
//! Every choice reads the ground as it was before any cone, at world cells, so sheets agree.

use super::detail::{par_cells, par_map};
use super::global::{Global, cubic};
use super::js::{atan2, cos, hypot, sin, smoothc};
use super::noise::{fbm, h2};
use super::tile::{CELL_KM, CellOut, DRY};
use super::v2;

/// The squares that each may hold a cone, km.
const STEP: f64 = 0.34;
/// The least slope of the face above a cone over 60 m (50°).
const WALL: f64 = 1.2;
/// How far from its foot a cone and its couloir can reach, cells.
const REACH: i64 = 30;
const SEED: f64 = 1950.0;
const DIRS: [(i64, i64); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

struct Cone {
    /// Where the stones come out of the face: km, and its height.
    x: f64,
    y: f64,
    z: f64,
    /// Down the slope, rad.
    dir: f64,
    r: f64,
    seed: f64,
    /// The couloir: cells from the cone's top up to the rim, and its depth, km.
    path: Vec<(i64, i64)>,
    depth: f64,
}

/// Builds the cones of a sheet into its cells.
pub fn build(g: &Global, cells: &mut [CellOut], blk: super::detail::Area, sd: f64) {
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    let e0: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
    let (w, h) = (nx as i64, ny as i64);
    let at = |i: i64, j: i64| (j * w + i) as usize;
    let km = |i: i64, j: i64| {
        (
            (cx0 as f64 + i as f64 + 0.5) * CELL_KM,
            (cy0 as f64 + j as f64 + 0.5) * CELL_KM,
        )
    };
    let m = (STEP / CELL_KM).round() as i64;
    let (a0, b0) = ((cx0 as i64) / m, (cy0 as i64) / m);
    let (a1, b1) = ((cx0 as i64 + w) / m + 1, (cy0 as i64 + h) / m + 1);
    let found = par_cells((a1 - a0) as usize, (b1 - b0) as usize, |a, b| {
        let (ga, gb) = (a0 + a as i64, b0 + b as i64);
        let luck = |o: f64| h2(ga as f64, gb as f64, sd + SEED + o);
        let (i0, j0) = (ga * m - cx0 as i64, gb * m - cy0 as i64);
        if i0 < REACH || j0 < REACH || i0 + m + REACH > w || j0 + m + REACH > h {
            return None;
        }
        let mut best: Option<(f64, i64, i64, usize)> = None;
        for j in j0..j0 + m {
            for i in i0..i0 + m {
                let k = at(i, j);
                let c = &cells[k];
                if c.water != DRY || c.ice != 0 || c.bad != 0 || c.dune > 0.5 || c.moraine {
                    continue;
                }
                for (q, &(di, dj)) in DIRS.iter().enumerate() {
                    let l = 3.0 * CELL_KM * hypot(di as f64, dj as f64);
                    let up = (e0[at(i + 3 * di, j + 3 * dj)] - e0[k]) / l;
                    if up < 0.75 {
                        continue;
                    }
                    let down = (e0[k] - e0[at(i - 3 * di, j - 3 * dj)]) / l;
                    // (a big wall's foot may be steep itself: E9 review)
                    if !(-0.05..0.6).contains(&down) {
                        continue;
                    }
                    let (cx, cy) = (cx0 as i64 + i, cy0 as i64 + j);
                    let s = up.min(1.6) * (0.5 + h2(cx as f64, cy as f64, sd + SEED + 1.0));
                    if best.is_none_or(|b| s > b.0) {
                        best = Some((s, i, j, q));
                    }
                }
            }
        }
        let (_, i, j, q) = best?;
        let k = at(i, j);
        let (x, y) = km(i, j);
        let (fx, fy) = (x * 1000.0 / g.m - 0.5, y * 1000.0 / g.m - 0.5);
        let frost = smoothc(9.0, 0.0, cubic(&g.t, g.n, fx, fy));
        let rock = match cells[k].rock {
            v2::SOFT => 0.4,
            v2::VOLCANIC => 0.55,
            _ => 0.8,
        };
        // (rare under rainforest: the stones are soon grown over, Proposed 13 Dec)
        let jungle = smoothc(18.0, 22.0, cubic(&g.t, g.n, fx, fy))
            * smoothc(1300.0, 1800.0, cubic(&g.p_eff, g.n, fx, fy));
        if luck(2.0) > (rock + 0.25 * frost) * (1.0 - 0.85 * jungle) {
            return None;
        }
        // up the face
        let mut path = vec![(i, j)];
        let (mut pi, mut pj, mut dq) = (i, j, q);
        for _ in 0..16 {
            let mut top: Option<(f64, usize)> = None;
            for o in [7, 0, 1] {
                let r = (dq + o) % 8;
                let (di, dj) = DIRS[r];
                let s = (e0[at(pi + di, pj + dj)] - e0[at(pi, pj)])
                    / (CELL_KM * hypot(di as f64, dj as f64));
                if top.is_none_or(|t| s > t.0) {
                    top = Some((s, r));
                }
            }
            let (s, r) = top?;
            if s < 0.4 {
                break;
            }
            // (the way up may turn, not curl)
            let turn = (r as i64 - q as i64).rem_euclid(8);
            dq = if turn == 3 || turn == 4 || turn == 5 {
                dq
            } else {
                r
            };
            (pi, pj) = (pi + DIRS[dq].0, pj + DIRS[dq].1);
            path.push((pi, pj));
        }
        let drop = e0[at(pi, pj)] - e0[k];
        if drop < 0.045 {
            return None;
        }
        // stones fall from a real cliff only: on an even hillside, however steep, the grooves
        // stood side by side like cuts of a tool (user, 17 Dec)
        let wall = path
            .windows(4)
            .map(|s| {
                let (a, b) = (s[0], s[3]);
                (e0[at(b.0, b.1)] - e0[at(a.0, a.1)])
                    / (CELL_KM * hypot((b.0 - a.0) as f64, (b.1 - a.1) as f64).max(1.0))
            })
            .fold(0.0, f64::max);
        if wall < WALL {
            return None;
        }
        // (two cells past the rim, so the niche notches it)
        for _ in 0..2 {
            (pi, pj) = (pi + DIRS[dq].0, pj + DIRS[dq].1);
            path.push((pi, pj));
        }
        let depth = (0.22 * drop).clamp(0.012, 0.03);
        let (fx, fy) = km(pi, pj);
        // the same cone from higher or lower in its couloir: the first that fits is kept
        let start = 0.45 + 0.2 * luck(3.0);
        Some(
            [1.0, 0.75, 0.55, 0.4]
                .iter()
                .flat_map(|f| [(*f, 1.0), (*f, 0.7), (*f, 0.5)])
                .filter_map(|(f, rs)| {
                    let s = path
                        .iter()
                        .position(|&(a, b)| e0[at(a, b)] > e0[k] + f * start * drop)?;
                    let (ai, aj) = path[s];
                    let (ax, ay) = km(ai, aj);
                    Some(Cone {
                        x: ax,
                        y: ay,
                        z: e0[at(ai, aj)] - 0.5 * depth,
                        dir: atan2(y - fy, x - fx),
                        // (smaller, if the full cone would hang over a falling slope: E9)
                        r: ((1.2 + 0.9 * luck(4.0)) * drop + 0.06).clamp(0.13, 0.6) * rs,
                        seed: sd + SEED + 10.0 + 13.0 * luck(5.0),
                        path: path[s..].to_vec(),
                        depth,
                    })
                })
                .collect::<Vec<Cone>>(),
        )
    });
    // laid on the ground as it was: the highest cone, the deepest groove
    // (which of a spot's cones fits, and the ground it covers: on all cores, each spot reads
    // only the ground as it was)
    let found: Vec<Vec<Cone>> = found.into_iter().flatten().collect();
    #[allow(clippy::type_complexity)]
    let fits: Vec<Option<(usize, Vec<(usize, f64, bool)>)>> = par_map(&found, |tries| {
        for (which, c) in tries.iter().enumerate() {
            let (ci, cj) = (
                (c.x / CELL_KM) as i64 - cx0 as i64,
                (c.y / CELL_KM) as i64 - cy0 as i64,
            );
            let r = REACH.min((1.3 * c.r / CELL_KM) as i64 + 1);
            let mut laid: Vec<(usize, f64, bool)> = Vec::new();
            let (mut over, mut rim, mut most) = (0, 0usize, 0.0f64);
            for j in (cj - r).max(0)..(cj + r + 1).min(h) {
                for i in (ci - r).max(0)..(ci + r + 1).min(w) {
                    let k = at(i, j);
                    if cells[k].water != DRY || cells[k].ice != 0 {
                        continue;
                    }
                    let (x, y) = km(i, j);
                    let (dx, dy) = (x - c.x, y - c.y);
                    let d = hypot(dx, dy);
                    let mut th = atan2(dy, dx) - c.dir;
                    th = atan2(sin(th), cos(th));
                    // ragged: steeper and gentler tongues, steeper towards the sides; where the cone
                    // ends is where it meets the ground, so no edge of it is a step
                    let tongue = fbm(1.3 * cos(th) + 5.0, 1.3 * sin(th) + 5.0, c.seed, 2) - 0.5;
                    let rag = fbm(x / 0.07, y / 0.07, c.seed + 1.0, 3) - 0.5;
                    let lean = 1.0 + 0.2 * (th / 1.2).powi(2).min(3.0) + 0.6 * tongue + 0.3 * rag;
                    if d > c.r {
                        continue;
                    }
                    // a fan, not a disc (E9 review, Proposed): the stones spread down the slope
                    // within about 45° of the fall line (35° to 60°, ragged by the tongues), the
                    // apex alone rounded
                    let half = 0.8 + 0.5 * tongue + 0.2 * rag;
                    if d > 0.15 * c.r && th.abs() > half {
                        continue;
                    }
                    let side = smoothc(half - 0.35, half, th.abs()) * smoothc(0.1, 0.3, d / c.r);
                    // (no stones in the water: the stream at its toe carries them away)
                    let mut near = 9.0f64;
                    for dj in -4..=4 {
                        for di in -4..=4 {
                            let (p, q) = (i + di, j + dj);
                            if p >= 0 && q >= 0 && p < w && q < h && cells[at(p, q)].water != DRY {
                                near = near.min(hypot(di as f64, dj as f64));
                            }
                        }
                    }
                    let z = c.z
                        - d * (lean + 1.5 * side).clamp(0.6, 1.3) * (0.64 - 0.24 * (d / c.r))
                        + 0.004 * (fbm(x / 0.06, y / 0.06, c.seed + 2.0, 2) - 0.5);
                    let fade = smoothc(1.0, 4.0, near);
                    // (its toe thins out into the slope below, so a cone on a falling foot
                    // ends without a step: E9 review)
                    let toe = smoothc(1.0, 0.7, d / c.r);
                    // (no edge of it stands over the ground by more than a 30° bank: a cone
                    // with a steep rim drew as a ring of cliff, E9 review)
                    let edge = if d > 0.15 * c.r {
                        // (from the smooth side line: the ragged one jumps from cell to cell)
                        (c.r - d).min(d * (0.7 + 0.5 * tongue - th.abs()).max(0.0))
                    } else {
                        c.r - d
                    };
                    let raised = e0[k] + ((z - e0[k]).max(0.0) * fade * toe).min(0.55 * edge);
                    laid.push((
                        k,
                        raised,
                        z > e0[k] - 0.003 * (1.0 + 2.0 * rag) && near > 1.5,
                    ));
                    // (its far edge hanging over lower ground: no room for a cone here)
                    over += usize::from(d > 0.9 * c.r && raised > e0[k] + 0.003);
                    rim += usize::from(d > 0.9 * c.r);
                    most = most.max(raised - e0[k]);
                }
            }
            // (a real cone stands out from its slope, or there is none)
            let stands = laid.iter().filter(|l| l.1 > e0[l.0] + 0.002).count();
            // (a toe thinning out over part of its rim is allowed: E9 review)
            let over_ok = over <= 2.max(rim * 3 / 10);
            if stands < 12 || !over_ok || most > 0.08 {
                continue;
            }
            return Some((which, laid));
        }
        None
    });
    let mut up = e0.clone();
    let mut cut = vec![0f64; e0.len()];
    for (tries, fit) in found.iter().zip(fits) {
        if let Some((which, laid)) = fit {
            let c = &tries[which];
            for (k, raised, stones) in laid {
                up[k] = up[k].max(raised);
                cells[k].scree |= stones;
            }
            let n = c.path.len() as f64;
            for (s, &(pi, pj)) in c.path.iter().enumerate() {
                // a narrow couloir opening into a niche under the rim
                let f = s as f64 / n.max(1.0);
                let wide = 1.3 + 2.2 * f * f;
                // (its head eases into the slope above instead of ending in a round pit)
                let deep = c.depth * smoothc(-0.3, 0.4, f) * (1.0 - 0.6 * smoothc(0.6, 1.0, f));
                for j in pj - 4..=pj + 4 {
                    for i in pi - 4..=pi + 4 {
                        if i < 0 || j < 0 || i >= w || j >= h {
                            continue;
                        }
                        let u = hypot((i - pi) as f64, (j - pj) as f64) / wide;
                        if u < 1.0 {
                            let k = at(i, j);
                            cut[k] = cut[k].max(deep * (1.0 - u * u));
                            // (stones lie in the couloir too, joining it to its cone)
                            if f < 0.6 && u < 0.8 && cells[k].water == DRY && cells[k].ice == 0 {
                                cells[k].scree = true;
                            }
                        }
                    }
                }
            }
        }
    }
    // no cone stands over the ground beside it by more than a 30° bank, wherever its edge
    // falls (by a stream, another cone's side, its toe): it drew as a ring of cliff (E9 review)
    {
        let mut x: Vec<f64> = (0..up.len())
            .map(|k| {
                if cells[k].water != DRY || cells[k].ice != 0 {
                    0.0
                } else {
                    (up[k] - e0[k]).max(0.0)
                }
            })
            .collect();
        let (s1, s2) = (0.55 * CELL_KM, 0.55 * CELL_KM * std::f64::consts::SQRT_2);
        for _ in 0..2 {
            for j in 0..h {
                for i in 0..w {
                    let k = at(i, j);
                    for (di, dj, s) in [(-1, 0, s1), (0, -1, s1), (-1, -1, s2), (1, -1, s2)] {
                        let (p, q) = (i + di, j + dj);
                        if p >= 0 && q >= 0 && p < w {
                            x[k] = x[k].min(x[at(p, q)] + s);
                        }
                    }
                }
            }
            for j in (0..h).rev() {
                for i in (0..w).rev() {
                    let k = at(i, j);
                    for (di, dj, s) in [(1, 0, s1), (0, 1, s1), (1, 1, s2), (-1, 1, s2)] {
                        let (p, q) = (i + di, j + dj);
                        if p >= 0 && q < h && p < w {
                            x[k] = x[k].min(x[at(p, q)] + s);
                        }
                    }
                }
            }
        }
        for k in 0..up.len() {
            if up[k] > e0[k] {
                up[k] = e0[k] + x[k];
            }
        }
    }
    for (k, c) in cells.iter_mut().enumerate() {
        if c.water != DRY || c.ice != 0 || (up[k] <= e0[k] && cut[k] <= 0.0) {
            continue;
        }
        let e = if up[k] > e0[k] { up[k] } else { e0[k] - cut[k] };
        if c.cliff && up[k] > e0[k] {
            c.cliff = false;
        }
        c.e = e as f32;
    }
}
