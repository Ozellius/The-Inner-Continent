//! Mountain edges (generator G7; user, 22 Dec, TRANSMISSION 472; values Proposed): mountains do
//! not stop at once. In the 100 m pass, before its erosion, a belt 5 to 15 km wide along most
//! fronts (about one in four stays abrupt) gets what a range leaves around it:
//!
//! 1. A raised plateau of soft sediment along about half of the fronts (as Valensole), sloping
//!    away from the mountains, open where the rivers run; `ravines` cuts it at 20 m.
//! 2. Hogbacks where the foreland is folded (as the Castellane Prealps): long tilted ridges in
//!    rows parallel to the front, steep side to the mountains, lower outward, with gaps where
//!    the rivers already ran.
//! 3. Outliers by the rock of the range: cliffed hills and short tilted summits off limestone
//!    (as the Alpilles), knobs and a few lone peaks off crystalline rock.
//!
//! Only raises the ground, never where a river of some size runs, on a lake or at the shore.

use super::js::{atan2, cos, hypot, sin, smoothc, sqrt};
use super::midmtn::{box_mean, chamfer, sweep};
use super::noise::{fbm, h2};
use super::v2;
use super::world::priority_flood;

const SEED: f64 = 3610.0;
/// The grid the outliers stand on, km.
const CELL: f64 = 1.9;

/// What the later steps read: erosion factor, and how much a cell is soft plateau (0 to 1).
pub struct Foot {
    pub hard: Vec<f64>,
    pub apron: Vec<f32>,
    /// The crests of the big hogbacks, world km.
    pub crests: Vec<Vec<[f64; 2]>>,
}

/// The ground `build` reads.
pub struct Land<'a> {
    pub sea: &'a [u8],
    pub lake_hint: &'a [f32],
    /// Folded limestone strips, which keep their own forms.
    pub fold_k: &'a [f32],
    /// Rivers from beyond the map: (cell, area km²).
    pub inflow: &'a [(usize, f64)],
    pub n: usize,
    pub gk: f64,
    pub sd: f64,
}

/// Turns over the connected regions of `what` smaller than `least` cells.
fn regions(on: &mut [bool], n: usize, what: bool, least: f64) {
    let mut seen = vec![false; n * n];
    for start in 0..n * n {
        if seen[start] || on[start] != what {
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
                if on[q] == what && !seen[q] {
                    seen[q] = true;
                    cells.push(q);
                }
            }
        }
        if (cells.len() as f64) < least {
            for k in cells {
                on[k] = !what;
            }
        }
    }
}

/// The mountains' fronts: distance (km) and the nearest mountain cell.
fn fronts(e: &[f32], l: &Land) -> Option<(Vec<f64>, Vec<u32>, Vec<f64>)> {
    let (n, gk) = (l.n, l.gk);
    let nn = n * n;
    let land: Vec<f32> = (0..nn)
        .map(|k| if l.sea[k] != 0 { 0.0 } else { e[k] })
        .collect();
    let w = (1.5 / gk).round() as usize;
    let (lo, hi) = (sweep(&land, n, w, f32::min), sweep(&land, n, w, f32::max));
    let rel: Vec<f64> = (0..nn).map(|k| f64::from(hi[k] - lo[k])).collect();
    let high: Vec<f64> = (0..nn)
        .map(|k| f64::from(u8::from(l.sea[k] == 0 && rel[k] > 0.42 && hi[k] > 0.5)))
        .collect();
    let core = box_mean(&high, n, (1.2 / gk).round() as usize);
    let mut on: Vec<bool> = core.iter().map(|&v| v >= 0.55).collect();
    // massifs of 20 km² or more, and no edge inside a range: a basin under 250 km² closed in
    // by it belongs to it
    regions(&mut on, n, true, 20.0 / (gk * gk));
    regions(&mut on, n, false, 250.0 / (gk * gk));
    if !on.iter().any(|&v| v) {
        return None;
    }
    // distance with the nearest mountain cell carried along (two chamfer sweeps)
    let mut d: Vec<f64> = on.iter().map(|&v| if v { 0.0 } else { 1e6 }).collect();
    let mut src: Vec<u32> = (0..nn as u32).collect();
    let dg = gk * std::f64::consts::SQRT_2;
    for pass in 0..2 {
        for m in 0..nn {
            let k = if pass == 0 { m } else { nn - 1 - m };
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            let o: i64 = if pass == 0 { -1 } else { 1 };
            for (di, dj, c) in [(o, 0, gk), (0, o, gk), (o, o, dg), (-o, o, dg)] {
                let (a, b) = (i + di, j + dj);
                if a >= 0 && b >= 0 && a < n as i64 && b < n as i64 {
                    let q = b as usize * n + a as usize;
                    if d[q] + c < d[k] {
                        d[k] = d[q] + c;
                        src[k] = src[q];
                    }
                }
            }
        }
    }
    // smoothed, so the rows bend gently round the massif
    for _ in 0..3 {
        d = box_mean(&d, n, (1.0 / gk).round() as usize);
    }
    Some((d, src, box_mean(&rel, n, (1.0 / gk).round() as usize)))
}

/// The area that drains through each cell of the ground `e`, km².
fn drained(e: &[f32], l: &Land) -> Vec<f64> {
    let (n, gk) = (l.n, l.gk);
    let nn = n * n;
    let fz = priority_flood(e, l.sea, n);
    let mut order: Vec<usize> = (0..nn).filter(|&k| l.sea[k] == 0).collect();
    order.sort_by(|&a, &b| fz[b].total_cmp(&fz[a]).then(a.cmp(&b)));
    let mut acc = vec![gk * gk; nn];
    for &(k, a) in l.inflow {
        acc[k] += a;
    }
    for &k in &order {
        let (d, _) = v2::receiver(&fz, n, k, gk, l.sd + SEED + 14.0);
        if d >= 0 {
            acc[d as usize] += acc[k];
        }
    }
    acc
}

/// How open the ground is to building: 0 on a river's way, 1 clear of it (narrow gaps through a
/// ridge, wide valleys through the plateau).
fn ways(e: &[f32], l: &Land) -> (Vec<f64>, Vec<f64>) {
    let (n, gk) = (l.n, l.gk);
    let nn = n * n;
    let acc = drained(e, l);
    let far = |least: f64| {
        let mut d: Vec<f64> = (0..nn)
            .map(|k| {
                if l.sea[k] == 0 && acc[k] >= least {
                    0.0
                } else {
                    1e6
                }
            })
            .collect();
        chamfer(&mut d, n, gk);
        d
    };
    let (small, big) = (far(6.0), far(60.0));
    (
        (0..nn)
            .map(|k| smoothc(0.1, 0.4, small[k]) * smoothc(0.15, 0.6, big[k]))
            .collect(),
        (0..nn)
            .map(|k| smoothc(0.15, 0.45, small[k]) * smoothc(0.35, 0.9, big[k]))
            .collect(),
    )
}

/// The lines where `lev` is a whole number (each grid square in two triangles), kept where
/// `stand` says a ridge stands, 1 km or longer.
fn lines(lev: &[f64], stand: &[f64], n: usize, gk: f64) -> Vec<Vec<[f64; 2]>> {
    type Key = (usize, usize);
    let mut at: std::collections::BTreeMap<Key, usize> = Default::default();
    let mut pts: Vec<[f64; 2]> = Vec::new();
    let mut next: Vec<Vec<usize>> = Vec::new();
    for j in 0..n - 1 {
        for i in 0..n - 1 {
            let k = j * n + i;
            for tri in [[k, k + 1, k + n + 1], [k, k + n, k + n + 1]] {
                if tri.iter().any(|&q| lev[q].is_nan() || stand[q] < 0.35) {
                    continue;
                }
                let mut ends: Vec<usize> = Vec::new();
                for (a, b) in [(0, 1), (1, 2), (0, 2)] {
                    let (a, b) = (tri[a].min(tri[b]), tri[a].max(tri[b]));
                    let (u, v) = (lev[a], lev[b]);
                    let whole = u.max(v).floor();
                    // (one line crosses, not a jump between rows)
                    if u.floor() == v.floor() || whole < 0.0 || (u - v).abs() > 0.5 {
                        continue;
                    }
                    let f = (whole - u) / (v - u);
                    ends.push(*at.entry((a, b)).or_insert_with(|| {
                        let p = |q: usize| [(q % n) as f64 + 0.5, (q / n) as f64 + 0.5];
                        let (p, q) = (p(a), p(b));
                        pts.push([
                            (p[0] + (q[0] - p[0]) * f) * gk,
                            (p[1] + (q[1] - p[1]) * f) * gk,
                        ]);
                        next.push(Vec::new());
                        pts.len() - 1
                    }));
                }
                if let [a, b] = ends[..] {
                    next[a].push(b);
                    next[b].push(a);
                }
            }
        }
    }
    let mut seen = vec![false; pts.len()];
    let mut out = Vec::new();
    // open lines from their ends first, then the closed ones
    for open in [true, false] {
        for s in 0..pts.len() {
            if seen[s] || open && next[s].len() != 1 {
                continue;
            }
            let mut line = vec![pts[s]];
            seen[s] = true;
            let mut c = s;
            while let Some(&q) = next[c].iter().find(|&&q| !seen[q]) {
                seen[q] = true;
                line.push(pts[q]);
                c = q;
            }
            let len: f64 = line
                .windows(2)
                .map(|w| hypot(w[1][0] - w[0][0], w[1][1] - w[0][1]))
                .sum();
            if len >= 1.0 {
                out.push(line);
            }
        }
    }
    out
}

/// Builds the belts on the 100 m ground `e` (before its erosion), raising it in place.
pub fn build(e: &mut [f32], lith: &mut [u8], l: &Land) -> Foot {
    let (n, gk) = (l.n, l.gk);
    let nn = n * n;
    let s0 = l.sd + SEED;
    let mut foot = Foot {
        hard: vec![1.0; nn],
        apron: vec![0.0; nn],
        crests: Vec::new(),
    };
    let Some((d, src, rel)) = fronts(e, l) else {
        return foot;
    };
    let (gap, valley) = ways(e, l);
    let e0 = e.to_vec();
    let lith0 = lith.to_vec();
    // the shore stays as it is
    let mut shore: Vec<f64> = l
        .sea
        .iter()
        .map(|&v| if v != 0 { 0.0 } else { 1e6 })
        .collect();
    chamfer(&mut shore, n, gk);
    let xy = |k: usize| (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
    // the low ground around the range only, not a high basin or plateau inside it: the ground
    // against the lowest and highest within 8 km
    let foot_k: Vec<f64> = {
        let land: Vec<f32> = e0.iter().map(|v| v.max(0.0)).collect();
        let r = (8.0 / gk).round() as usize;
        let (lo, hi) = (sweep(&land, n, r, f32::min), sweep(&land, n, r, f32::max));
        let v: Vec<f64> = (0..nn)
            .map(|k| {
                let up = f64::from(land[k] - lo[k]);
                let rel = f64::from(hi[k] - lo[k]).max(0.05);
                smoothc(0.5, 0.33, up / rel)
            })
            .collect();
        box_mean(&v, n, (0.8 / gk).round() as usize)
    };
    let free = |k: usize| {
        smoothc(0.8, 2.5, shore[k])
            * smoothc(0.3, 0.05, f64::from(l.lake_hint[k]))
            * smoothc(0.3, 0.05, f64::from(l.fold_k[k]))
            * foot_k[k]
    };
    // the belt at each cell: (how far out in it, 0 to 1 and over; how much of it stands here)
    let belt: Vec<(f64, f64)> = (0..nn)
        .map(|k| {
            if d[k] > 20.0 || l.sea[k] != 0 {
                return (9.0, 0.0);
            }
            let (x, y) = xy(k);
            let wide = 0.55 + 0.75 * smoothc(0.35, 0.65, fbm(x / 12.0, y / 12.0, s0 + 1.0, 2));
            let w = ((4.0 + 9.0 * rel[src[k] as usize]) * wide).clamp(5.0, 15.0);
            // about one front in four stays abrupt
            let there = smoothc(0.41, 0.46, fbm(x / 22.0, y / 22.0, s0, 2));
            (d[k] / w, there * free(k))
        })
        .collect();
    let folded: Vec<f64> = (0..nn)
        .map(|k| {
            let (x, y) = xy(k);
            smoothc(0.5, 0.55, fbm(x / 24.0, y / 24.0, s0 + 3.0, 2)) * belt[k].1
        })
        .collect();
    // 1. the soft plateau
    let low: Vec<f64> = {
        let land: Vec<f32> = e0.iter().map(|v| v.max(0.0)).collect();
        let m = sweep(&land, n, (1.0 / gk).round() as usize, f32::min);
        let m: Vec<f64> = m.iter().map(|&v| f64::from(v)).collect();
        box_mean(
            &box_mean(&m, n, (2.0 / gk).round() as usize),
            n,
            (2.0 / gk).round() as usize,
        )
    };
    let mut plat = vec![0.0f64; nn];
    let mut over = vec![0.0f64; nn];
    for k in 0..nn {
        let (s, there) = belt[k];
        if there <= 0.0 || s > 1.4 {
            continue;
        }
        let (x, y) = xy(k);
        let some = smoothc(0.47, 0.52, fbm(x / 20.0, y / 20.0, s0 + 2.0, 2));
        if some <= 0.0 {
            continue;
        }
        // its outer edge in lobes and bays, no line of fixed distance
        let s2 = s + 0.9 * (fbm(x / 4.0, y / 4.0, s0 + 4.0, 3) - 0.5);
        let on = some * there * (1.0 - 0.6 * folded[k]) * smoothc(0.95, 0.85, s2) * valley[k];
        let h = (0.12 + 0.2 * smoothc(0.3, 0.7, fbm(x / 9.0, y / 9.0, s0 + 5.0, 2)))
            * (1.0 - 0.45 * s.min(1.0))
            + 0.012 * (fbm(x / 1.5, y / 1.5, s0 + 6.0, 2) - 0.5);
        let top = low[k] + h;
        let up = (top - f64::from(e0[k])).clamp(0.0, 0.36) * on;
        if up > 0.0 {
            e[k] = (f64::from(e0[k]) + up) as f32;
            plat[k] = up;
            over[k] = on;
        }
    }
    // its own streams cut it into flat tongues: long valleys side by side down its slope, 1 to
    // 2.5 km apart, down to the old ground once some 4 km² drain in, with sides of about 19°
    if plat.iter().any(|&v| v > 0.0) {
        const SIDE: f64 = 0.35;
        let acc = drained(e, l);
        let mut open: Vec<f64> = (0..nn)
            .map(|k| {
                if plat[k] <= 0.0 || acc[k] < 0.8 {
                    return 1e6;
                }
                plat[k] * (1.0 - 0.9 * smoothc(0.8, 4.5, acc[k])) / SIDE
            })
            .collect();
        chamfer(&mut open, n, gk);
        for k in 0..nn {
            if plat[k] <= 0.0 {
                continue;
            }
            let up = plat[k].min(SIDE * open[k]);
            e[k] = (f64::from(e0[k]) + up) as f32;
            if plat[k] > 0.02 {
                lith[k] = v2::SOFT;
                // (cemented gravel: it keeps its flat top)
                foot.hard[k] = 1.0 - 0.6 * over[k];
            }
            foot.apron[k] = (over[k] * smoothc(0.01, 0.05, plat[k])) as f32;
        }
    }
    // 2. hogbacks in rows
    // (for their crest lines: rows out from the front, whole numbers on a crest; how much of a
    // ridge stands there)
    let mut lev = vec![f64::NAN; nn];
    let mut stand = vec![0.0f64; nn];
    for k in 0..nn {
        let (s, _) = belt[k];
        if folded[k] <= 0.02 || !(0.0..1.25).contains(&s) || d[k] < 0.5 {
            continue;
        }
        let (x, y) = xy(k);
        // rows 1.6 to 3.2 km apart, bent
        let gapr = 1.6 + 1.6 * smoothc(0.35, 0.65, fbm(x / 30.0, y / 30.0, s0 + 7.0, 2));
        let dd = d[k]
            + 1.1 * (fbm(x / 5.0, y / 5.0, s0 + 8.0, 2) - 0.5)
            + 0.3 * (fbm(x / 1.2, y / 1.2, s0 + 9.0, 2) - 0.5)
            - 0.8;
        let row = (dd / gapr).floor();
        let f = dd - row * gapr;
        if row < 0.0 {
            continue;
        }
        // each ridge rises and plunges along the front, over 5 to 15 km
        let along = smoothc(0.4, 0.52, fbm(x / 7.0 + 31.0 * row, y / 7.0, s0 + 10.0, 2));
        // the steep side to the mountains (300 m), the long dip slope outward
        let prof = if f < 0.3 {
            f / 0.3
        } else {
            (1.0 - (f - 0.3) / (gapr - 0.3).min(1.5)).max(0.0)
        };
        let prof = prof * (0.7 + 0.6 * fbm(x / 0.9, y / 0.9, s0 + 11.0, 2));
        let h = (0.17 + 0.25 * h2(row, 3.0, s0 + 12.0)) * (1.0 - 0.5 * s.min(1.0));
        let env = smoothc(1.2, 0.8, s);
        lev[k] = (dd - 0.3) / gapr;
        stand[k] = along * env * folded[k] * gap[k];
        let up = h * along * prof * env * folded[k] * gap[k];
        if up <= 0.0 {
            continue;
        }
        e[k] += up as f32;
        // a hard bed on the ridge, soft beds in the troughs
        if prof * along * folded[k] > 0.35 {
            lith[k] = v2::LIMESTONE;
            foot.hard[k] = 0.35;
            foot.apron[k] = 0.0;
        } else if folded[k] > 0.6 && lith[k] != v2::VOLCANIC {
            lith[k] = v2::SOFT;
        }
    }
    foot.crests = lines(&lev, &stand, n, gk);
    // 3. outliers
    let size = n as f64 * gk;
    let m = (size / CELL).ceil() as i64;
    let cell = |x: f64, y: f64| {
        let c = |v: f64| ((v / gk).max(0.0) as usize).min(n - 1);
        c(y) * n + c(x)
    };
    for j in 0..m {
        for i in 0..m {
            let (a, b) = (i as f64, j as f64);
            let r = |q: f64| h2(a, b, s0 + 20.0 + q);
            let (cx, cy) = ((a + r(0.0)) * CELL, (b + r(1.0)) * CELL);
            if cx >= size || cy >= size {
                continue;
            }
            let k = cell(cx, cy);
            let (s, there) = belt[k];
            // thinning outward, some way past the belt
            // (in groups, with open ground between them)
            let crowd = smoothc(0.4, 0.6, fbm(cx / 5.0, cy / 5.0, s0 + 13.0, 2));
            if there < 0.4 || s < 0.06 || r(2.0) > (0.15 + 0.85 * crowd) * smoothc(1.4, 0.2, s) {
                continue;
            }
            let from = src[k] as usize;
            let (rock, big) = (lith0[from], rel[from].min(1.3));
            // (the plateau's top stays flat: a hill stands on it here and there)
            if lith[k] == v2::VOLCANIC || folded[k] > 0.5 || foot.apron[k] > 0.2 && r(10.0) > 0.12 {
                continue;
            }
            // along the front
            let hk = (0.6 / gk).round() as usize;
            let (ci, cj) = (k % n, k / n);
            let g = |i: usize, j: usize| d[j.min(n - 1) * n + i.min(n - 1)];
            let ang = atan2(
                g(ci, cj + hk) - g(ci, cj.saturating_sub(hk)),
                g(ci + hk, cj) - g(ci.saturating_sub(hk), cj),
            ) + std::f64::consts::FRAC_PI_2
                + 0.7 * (r(3.0) - 0.5);
            let pick = r(4.0);
            let fade = 1.0 - 0.45 * s.min(1.0);
            // kind: 0 cliffed hill, 1 tilted summit, 2 knobs, 3 lone peak
            let kind = match rock {
                v2::LIMESTONE => [0, 1, 3][usize::from(pick > 0.48) + usize::from(pick > 0.94)],
                v2::CRYSTALLINE | v2::VOLCANIC => {
                    [2, 1, 3][usize::from(pick > 0.72) + usize::from(pick > 0.88)]
                }
                _ => [1, 0, 2][usize::from(pick > 0.4) + usize::from(pick > 0.8)],
            };
            let hard = if rock == v2::LIMESTONE || rock == v2::SOFT {
                v2::LIMESTONE
            } else {
                v2::CRYSTALLINE
            };
            let el = 1.1 + 1.9 * r(5.0) * r(8.0);
            // many small, a few large
            let z = 0.45 + 1.25 * r(9.0) * r(9.0);
            let (rad, h) = match kind {
                0 => (
                    z * (0.7 + 0.4 * r(6.0)),
                    (0.07 + 0.2 * r(7.0)) * fade * z.sqrt(),
                ),
                1 => (
                    z * (0.8 + 0.5 * r(6.0)),
                    (0.08 + 0.24 * r(7.0)) * fade * z.sqrt(),
                ),
                2 => (0.7 + 0.8 * r(6.0), (0.06 + 0.13 * r(7.0)) * fade),
                _ => (1.0 + 0.8 * r(6.0), (0.25 + 0.3 * r(7.0)) * big.max(0.6)),
            };
            let (ca, sa) = (cos(ang), sin(ang));
            let reach = ((rad * sqrt(el) * 2.2) / gk).ceil() as i64;
            let id = a * 57.0 + b;
            let base = f64::from(e[k]);
            for q in (cj as i64 - reach).max(0)..=(cj as i64 + reach).min(n as i64 - 1) {
                for w in (ci as i64 - reach).max(0)..=(ci as i64 + reach).min(n as i64 - 1) {
                    let c = q as usize * n + w as usize;
                    if l.sea[c] != 0 {
                        continue;
                    }
                    let (x, y) = xy(c);
                    let (dx, dy) = (x - cx, y - cy);
                    let (pu, pv) = (
                        (dx * ca + dy * sa) / (rad * sqrt(el)),
                        (-dx * sa + dy * ca) / (rad / sqrt(el)),
                    );
                    let r0 = hypot(pu, pv);
                    let rr =
                        r0 + 1.5 * (fbm(x / (0.9 * rad), y / (0.9 * rad), s0 + 40.0 + id, 3) - 0.5);
                    if r0 > 2.1 {
                        continue;
                    }
                    // the low swell it stands on
                    let swell = 0.22 * h * smoothc(2.1, 0.7, r0 + 0.5 * (rr - r0));
                    let up = match kind {
                        // a table of its own height with a steep rim, slightly tilted
                        0 => {
                            let top = base + h * (1.0 + 0.25 * pv);
                            (top - f64::from(e[c])).max(0.0).min(h * 1.4) * smoothc(1.05, 0.72, rr)
                        }
                        // a slab: a long slope up, then the drop
                        1 => {
                            let v = (pv + 1.0) / 2.0;
                            let slab = if v < 0.78 { v / 0.78 } else { (1.0 - v) / 0.22 };
                            h * slab.clamp(0.0, 1.0) * smoothc(1.15, 0.6, rr)
                        }
                        2 => {
                            let k1 = fbm(x / 0.38, y / 0.38, s0 + 60.0 + id, 2);
                            h * smoothc(0.42, 0.66, k1) * smoothc(1.2, 0.6, rr)
                        }
                        _ => {
                            let u = (1.0 - rr).max(0.0);
                            h * u * (0.75 + 0.5 * u)
                        }
                    };
                    let up = (up + swell) * gap[c] * free(c);
                    if up <= 0.0 || lith[c] == v2::VOLCANIC {
                        continue;
                    }
                    e[c] += up as f32;
                    if up > 0.42 * h {
                        lith[c] = hard;
                        foot.hard[c] = 0.4;
                        foot.apron[c] = 0.0;
                    }
                }
            }
        }
    }
    foot
}
