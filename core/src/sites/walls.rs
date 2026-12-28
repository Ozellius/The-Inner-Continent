//! Climbing walls (CW, decided 13-15 Nov; B6, B9, B10, CL3; user, 18 Dec): the places a climbing
//! way can start.
//!
//! A wall cell is bare rock steeper than the cliff slope, or a cap's cliff; scree and ice are not
//! climbed. From every walkable cell at the foot of a wall, a way line goes straight up the face
//! (steepest ascent, across ledges up to `join` wide) to the first ground above it. A line is a
//! way when it is at least `min_height` high (lower is a boulder, CL3), dry, mostly steep and
//! ends on walkable ground (a way leads over the cliff, B6). Neighbouring lines facing the same
//! way with alike heights form one wall segment; a good wall is compact with an easy foot. The
//! world gets a budget of ways from its good wall (one per `km_per_way`, at most `cap` per 100 km
//! of map side plus `cap_per_km_height` per km of its highest ground above the first), spent on the best walls first: mostly lonely ways, and a few crag sectors of
//! several ways side by side (B9), never in high mountains.

use super::land::Land;
use super::par::par_map;
use crate::worldgen::tile::{CELL_KM, DRY};

#[derive(Clone)]
pub struct Line {
    pub foot: usize,
    pub top: usize,
    /// Drop from the top to the foot, m.
    pub height: f64,
    /// Share of the line on wall cells.
    pub steep: f64,
    /// Every cell of the line, foot to top.
    pub cells: Vec<usize>,
}

pub struct Pick {
    /// A crag sector (several ways) or a lonely way.
    pub crag: bool,
    pub ways: Vec<Line>,
    /// Wall length of its segment, m, and the rock's weight.
    pub length_m: f64,
    pub rock: f64,
    /// How far one walks from the foot to the top without climbing, m (none: farther than
    /// `round_long`, or no way at all).
    pub round_m: Option<f64>,
}

pub struct Walls {
    pub picks: Vec<Pick>,
    /// Every way line (for the ridges' face routes), and the good wall, km.
    pub lines: Vec<Line>,
    pub good_km: f64,
    pub budget: usize,
    pub cap: f64,
}

fn root(p: &mut [u32], mut a: u32) -> u32 {
    while p[a as usize] != a {
        p[a as usize] = p[p[a as usize] as usize];
        a = p[a as usize];
    }
    a
}

/// How far one walks from cell `a` to cell `b` over walkable ground, m; none when it is more than
/// `most` m, or when there is no way.
fn round(n: usize, walk: &[bool], a: usize, b: usize, most: f64) -> Option<f64> {
    use std::cmp::Reverse;
    // (within half the longest walk of both ends: farther ground cannot be on it)
    let cell = CELL_KM * 1000.0;
    let r = (most / 2.0 / cell).ceil() as usize + 1;
    let (ax, ay, bx, by) = (a % n, a / n, b % n, b / n);
    let (x0, x1) = (ax.min(bx).saturating_sub(r), (ax.max(bx) + r).min(n - 1));
    let (y0, y1) = (ay.min(by).saturating_sub(r), (ay.max(by) + r).min(n - 1));
    let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
    // lengths in tenths of a cell: 10 straight, 14 across a corner
    let lim = (most / cell * 10.0) as u32;
    let mut far = vec![u32::MAX; w * h];
    let mut heap = std::collections::BinaryHeap::new();
    let at = |x: usize, y: usize| (y - y0) * w + x - x0;
    far[at(ax, ay)] = 0;
    heap.push(Reverse((0u32, at(ax, ay))));
    while let Some(Reverse((d, k))) = heap.pop() {
        if d > far[k] {
            continue;
        }
        let (x, y) = (k % w + x0, k / w + y0);
        // (the top itself may be a step off the walkable ground)
        if x.abs_diff(bx).max(y.abs_diff(by)) <= 1 {
            return Some(f64::from(d) / 10.0 * cell);
        }
        for (dx, dy, c) in [
            (-1i64, 0i64, 10u32),
            (1, 0, 10),
            (0, -1, 10),
            (0, 1, 10),
            (-1, -1, 14),
            (1, -1, 14),
            (-1, 1, 14),
            (1, 1, 14),
        ] {
            let (i, j) = (x as i64 + dx, y as i64 + dy);
            if i < x0 as i64 || j < y0 as i64 || i > x1 as i64 || j > y1 as i64 {
                continue;
            }
            let (i, j) = (i as usize, j as usize);
            let t = d + c;
            if !walk[j * n + i] || t > lim || t >= far[at(i, j)] {
                continue;
            }
            far[at(i, j)] = t;
            heap.push(Reverse((t, at(i, j))));
        }
    }
    None
}

/// `cmask`: the cliff cells; `walk`: walkable cells; `wet`: a water line within 30 m.
pub fn find(
    l: &Land,
    r: &super::rules::Wall,
    cmask: &[bool],
    walk: &[bool],
    wet: &(dyn Fn(usize) -> bool + Sync),
    wlab: &[u32],
    reach: &mut [bool],
) -> Walls {
    let n = l.side;
    let j = (r.join / 1000.0 / CELL_KM).round().max(1.0) as usize;
    let wall = |k: usize| cmask[k] && l.ground[k] != 2;
    // way lines from every walkable foot cell under a wall cell
    let rows: Vec<usize> = (1..n - 1).collect();
    let lines: Vec<Line> = par_map(&rows, |&y| {
        let mut out = Vec::new();
        for x in 1..n - 1 {
            let f = y * n + x;
            if !walk[f] {
                continue;
            }
            let mut cells = vec![f];
            let mut k = f;
            let (mut on, mut off, mut last_wall) = (0usize, 0usize, None);
            for _ in 0..400 {
                let (cx, cy) = (k % n, k / n);
                if cx == 0 || cy == 0 || cx == n - 1 || cy == n - 1 {
                    break;
                }
                let mut best = k;
                for dy in 0..3 {
                    for dx in 0..3 {
                        let i = (cy + dy - 1) * n + cx + dx - 1;
                        if l.e[i] > l.e[best] {
                            best = i;
                        }
                    }
                }
                if best == k {
                    break;
                }
                k = best;
                if cells.len() == 1 && !wall(k) {
                    break; // not a foot: the first step up is not on a wall
                }
                cells.push(k);
                if wall(k) {
                    on += 1;
                    off = 0;
                    last_wall = Some(cells.len() - 1);
                } else {
                    off += 1;
                    if off > j {
                        break;
                    }
                }
            }
            let Some(lw) = last_wall else { continue };
            if lw + 1 >= cells.len() {
                continue; // the line ends on the wall (the map edge or a peak of rock)
            }
            cells.truncate(lw + 2);
            let top = cells[lw + 1];
            let height = f64::from(l.e[top] - l.e[f]) * 1000.0;
            let up_walk = (top % n).saturating_sub(1)..=(top % n + 1).min(n - 1);
            let top_ok = (top / n).saturating_sub(1)..=(top / n + 1).min(n - 1);
            let top_walk = top_ok
                .clone()
                .any(|b| up_walk.clone().any(|a| walk[b * n + a]));
            let dry = cells.iter().all(|&c| l.water[c] == DRY) && !wet(f) && !wet(top);
            if height >= r.min_height && height <= r.max_height && top_walk && dry {
                out.push(Line {
                    foot: f,
                    top,
                    height,
                    steep: on as f64 / (lw as f64),
                    cells,
                });
            }
        }
        out
    })
    .concat();

    // segments: neighbouring feet (within 40 m) facing alike, with alike heights
    let at: std::collections::HashMap<usize, u32> = lines
        .iter()
        .enumerate()
        .map(|(i, w)| (w.foot, i as u32))
        .collect();
    let dir = |w: &Line| {
        let (fx, fy) = l.pos(w.foot);
        let (tx, ty) = l.pos(w.top);
        (ty - fy).atan2(tx - fx)
    };
    let mut par: Vec<u32> = (0..lines.len() as u32).collect();
    let turn = r.turn_deg.to_radians();
    for (i, w) in lines.iter().enumerate() {
        let (x, y) = ((w.foot % n) as i64, (w.foot / n) as i64);
        for dy in -2i64..=2 {
            for dx in -2i64..=2 {
                if (dx, dy) <= (0, 0) {
                    continue;
                }
                let (a, b) = (x + dx, y + dy);
                if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                    continue;
                }
                let Some(&o) = at.get(&(b as usize * n + a as usize)) else {
                    continue;
                };
                let v = &lines[o as usize];
                let d = (dir(w) - dir(v) + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
                    - std::f64::consts::PI;
                let ratio = w.height.max(v.height) / w.height.min(v.height);
                if d.abs() <= turn && ratio <= r.height_ratio {
                    let (ra, rb) = (root(&mut par, i as u32), root(&mut par, o));
                    if ra != rb {
                        par[ra.max(rb) as usize] = ra.min(rb);
                    }
                }
            }
        }
    }
    let mut segs: std::collections::BTreeMap<u32, Vec<usize>> = Default::default();
    for i in 0..lines.len() {
        let g = root(&mut par, i as u32);
        segs.entry(g).or_default().push(i);
    }

    // good walls, scored
    struct Seg {
        idx: Vec<usize>,
        /// 1 a good wall, 2 a lesser wall (short ways only).
        tier: u8,
        score: f64,
        rock: f64,
        length_m: f64,
        crag_ok: bool,
        round_m: Option<f64>,
    }
    let slope = |k: usize| {
        let (gx, gy) = super::cliffs::slope(l, k % n, k / n);
        gx.hypot(gy)
    };
    let mut good: Vec<Seg> = Vec::new();
    let mut good_km = 0.0;
    for (_, idx) in segs {
        let m = idx.len() as f64;
        let compact = idx.iter().map(|&i| lines[i].steep).sum::<f64>() / m;
        let foot = idx.iter().map(|&i| slope(lines[i].foot)).sum::<f64>() / m;
        let tier = if compact >= r.steep_min && foot <= r.easy_foot_slope {
            1
        } else if compact >= r.lesser_steep_min && foot <= r.lesser_foot_slope {
            2
        } else {
            continue;
        };
        let length_m = m * CELL_KM * 1000.0;
        good_km += length_m / 1000.0;
        let best = *idx
            .iter()
            .max_by(|&&a, &&b| lines[a].height.total_cmp(&lines[b].height).then(b.cmp(&a)))
            .unwrap();
        let (bx, by) = l.pos(lines[best].foot);
        let rock = r
            .rock_weight
            .get(l.biome_at(bx, by))
            .copied()
            .unwrap_or(1.0);
        good.push(Seg {
            tier,
            score: rock * compact * lines[best].height.sqrt(),
            round_m: None,
            rock,
            length_m,
            crag_ok: tier == 1 && idx.len() >= r.crag_min_lines && !l.high_at(lines[best].foot),
            idx,
        });
    }
    // the walls that are long to walk round first (user, 26 Dec)
    let rounds = par_map(&good, |s| {
        let b = *s
            .idx
            .iter()
            .max_by(|&&a, &&b| lines[a].height.total_cmp(&lines[b].height).then(b.cmp(&a)))
            .unwrap();
        round(n, walk, lines[b].foot, lines[b].top, r.round_long)
    });
    for (s, m) in good.iter_mut().zip(rounds) {
        let t = m.map_or(1.0, |m| {
            ((m - r.round_easy) / (r.round_long - r.round_easy)).clamp(0.0, 1.0)
        });
        s.score *= r.round_easy_weight + (1.0 - r.round_easy_weight) * t;
        s.round_m = m;
    }
    good.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.idx[0].cmp(&b.idx[0])));
    // the cap: cap per 100 km of map side, plus cap_per_km_height for every km of the
    // highest ground above the first (user, 18 Dec)
    let side_km = n as f64 * CELL_KM;
    let top_km = f64::from(l.e.iter().copied().fold(f32::MIN, f32::max));
    let cap = r.cap * side_km / 100.0 + r.cap_per_km_height * (top_km - 1.0).max(0.0);
    let budget = ((good_km / r.km_per_way).round() as usize).min(cap.round() as usize);

    // the walkable pieces at and around a cell
    let pieces = |k: usize| {
        let (x, y) = (k % n, k / n);
        let mut v = Vec::new();
        for b in y.saturating_sub(1)..=(y + 1).min(n - 1) {
            for a in x.saturating_sub(1)..=(x + 1).min(n - 1) {
                let t = wlab[b * n + a];
                if t != u32::MAX && !v.contains(&t) {
                    v.push(t);
                }
            }
        }
        v
    };
    let reached = |reach: &[bool], k: usize| pieces(k).iter().any(|&t| reach[t as usize]);
    // the budget, spent on the good walls first, then the lesser walls: lonely ways, and crag
    // sectors up to their share; ways over each tall height stay within their share
    let mut picks: Vec<Pick> = Vec::new();
    let (mut used, mut crags) = (0usize, 0usize);
    let quota: Vec<(f64, usize)> = r
        .tall
        .iter()
        .map(|&(h, share)| (h, (share * budget as f64).floor() as usize))
        .collect();
    let mut tall = vec![0usize; quota.len()];
    for s in &good {
        if used >= budget {
            break;
        }
        let fits = |h: f64, tall: &[usize]| {
            (s.tier == 1 || h <= r.lesser_max_height)
                && quota.iter().zip(tall).all(|(&(t, q), &c)| h <= t || c < q)
        };
        let mut best: Vec<usize> = s.idx.clone();
        best.sort_by(|&a, &b| {
            (lines[b].steep * lines[b].height)
                .total_cmp(&(lines[a].steep * lines[a].height))
                .then(a.cmp(&b))
        });
        let crag = s.crag_ok && (crags as f64) < r.crag_share * (picks.len() + 1) as f64;
        let k = if crag {
            (s.idx.len() / 3)
                .clamp(r.crag_ways[0], r.crag_ways[1])
                .min(budget - used)
        } else {
            1
        };
        // a lonely way: the best line that fits. A crag: lines side by side, each foot at most
        // crag_spacing from another way's foot, every line on its own cells up to its own top
        // (ways never join on the way up, user, 18 Dec)
        let sp = (r.crag_spacing / 1000.0 / CELL_KM).round().max(1.0) as usize;
        let cheb = |a: usize, c: usize| (a % n).abs_diff(c % n).max((a / n).abs_diff(c / n));
        let mut ways: Vec<Line> = Vec::new();
        let mut taken: std::collections::HashSet<usize> = Default::default();
        loop {
            let mut added = false;
            for &i in &best {
                if ways.len() >= k {
                    break;
                }
                let w = &lines[i];
                // its foot or its top must be on ground that can be reached (not both on
                // patches ringed by cliffs)
                if taken.contains(&w.foot) || !(reached(reach, w.foot) || reached(reach, w.top)) {
                    continue;
                }
                let mut t2 = tall.clone();
                for v in &ways {
                    for (c, &(t, _)) in t2.iter_mut().zip(&quota) {
                        *c += usize::from(v.height > t);
                    }
                }
                if !fits(w.height, &t2) {
                    continue;
                }
                if !ways.is_empty()
                    && (!ways.iter().any(|v| cheb(v.foot, w.foot) <= sp)
                        || w.cells.iter().any(|c| taken.contains(c)))
                {
                    continue;
                }
                taken.extend(w.cells.iter().copied());
                ways.push(w.clone());
                added = true;
            }
            if !added || ways.len() >= k {
                break;
            }
        }
        let crag = crag && ways.len() >= r.crag_ways[0];
        if crag {
            crags += 1;
        } else {
            ways.truncate(1);
        }
        if ways.is_empty() {
            continue;
        }
        for w in &ways {
            for (c, &(t, _)) in tall.iter_mut().zip(&quota) {
                *c += usize::from(w.height > t);
            }
            // the ground at both ends can now be reached
            for k in [w.foot, w.top] {
                for t in pieces(k) {
                    reach[t as usize] = true;
                }
            }
        }
        used += ways.len();
        picks.push(Pick {
            crag,
            ways,
            length_m: s.length_m,
            rock: s.rock,
            round_m: s.round_m,
        });
    }
    Walls {
        picks,
        lines,
        good_km,
        budget,
        cap,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A straight rock wall across the land: flat ground, then `rise` km over `cells` rows from
    /// row 40, then flat ground again; the walkable cells, labelled as one piece.
    fn wall_land(side: usize, rise: f64, cells: f64) -> (Land, Vec<bool>, Vec<bool>, Vec<u32>) {
        let mut l = Land::test(side, |x, y| {
            let row = y / CELL_KM - 0.5;
            0.5 + rise * ((row - 40.0) / cells).clamp(0.0, 1.0) + 1e-5 * x
        });
        l.ground = vec![1; side * side];
        let rules = crate::sites::rules::load().unwrap();
        let cmask = crate::sites::cliffs::mask(&l, &rules.cliff);
        let n = side;
        let walk: Vec<bool> = (0..n * n)
            .map(|k| {
                let (x, y) = (k % n, k / n);
                x > 0 && y > 0 && x < n - 1 && y < n - 1 && !cmask[k] && {
                    let (gx, gy) = crate::sites::cliffs::slope(&l, x, y);
                    gx.hypot(gy) < 0.8
                }
            })
            .collect();
        let wlab = walk.iter().map(|&w| if w { 0 } else { u32::MAX }).collect();
        (l, cmask, walk, wlab)
    }

    #[test]
    fn a_crag_holds_ways_side_by_side() {
        let (l, cmask, walk, wlab) = wall_land(100, 0.15, 5.0);
        let mut r = crate::sites::rules::load().unwrap().wall;
        r.km_per_way = 0.1; // enough ways for a crag on 2 km of wall
        r.easy_foot_slope = 1.0; // the made-up wall's foot is a single steepening cell
        let wl = find(&l, &r, &cmask, &walk, &|_| false, &wlab, &mut [true]);
        let crag = wl
            .picks
            .iter()
            .find(|p| p.crag)
            .expect("a crag on a good wall");
        assert!(crag.ways.len() >= r.crag_ways[0]);
        let sp = (r.crag_spacing / 1000.0 / CELL_KM).round() as usize;
        let n = l.side;
        for (i, a) in crag.ways.iter().enumerate() {
            assert!((a.height - 150.0).abs() < 1.0, "height {}", a.height);
            let mut near = false;
            for (j, b) in crag.ways.iter().enumerate() {
                if i == j {
                    continue;
                }
                assert!(
                    a.cells.iter().all(|c| !b.cells.contains(c)),
                    "two ways of a crag never join"
                );
                let d = (a.foot % n)
                    .abs_diff(b.foot % n)
                    .max((a.foot / n).abs_diff(b.foot / n));
                near |= d <= sp;
            }
            assert!(near, "each way stands next to another");
        }
        // walls that cannot be reached get no way
        let none = find(&l, &r, &cmask, &walk, &|_| false, &wlab, &mut [false]);
        assert!(none.picks.is_empty());
    }

    #[test]
    fn a_wall_that_is_walked_round_comes_last() {
        // a wall across the whole land has no way round; one with a gap close by has a short one
        let (_, _, mut walk, _) = wall_land(120, 0.15, 5.0);
        let (n, x) = (120, 60);
        let (foot, top) = (39 * n + x, 46 * n + x);
        assert_eq!(round(n, &walk, foot, top, 3000.0), None);
        for y in 39..=46 {
            for i in 70..73 {
                walk[y * n + i] = true;
            }
        }
        let m = round(n, &walk, foot, top, 3000.0).unwrap();
        assert!((300.0..=500.0).contains(&m), "{m} m round");
        assert_eq!(round(n, &walk, foot, top, 200.0), None, "too far");
    }

    #[test]
    fn no_way_over_the_highest() {
        // 1.6 km of wall: too high for any way
        let (l, cmask, walk, wlab) = wall_land(120, 1.6, 54.0);
        let r = crate::sites::rules::load().unwrap().wall;
        assert!(r.max_height < 1600.0);
        let wl = find(&l, &r, &cmask, &walk, &|_| false, &wlab, &mut [true]);
        assert!(wl.lines.iter().all(|w| w.height <= r.max_height));
        assert!(wl.picks.is_empty());
    }
}
