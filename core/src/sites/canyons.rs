//! Canyons and gorges (slice 2; design PL5, CN1, CN2, CN9).
//!
//! - A canyon is a stretch of river or stream whose banks are cliffs, on both sides, even a
//!   narrow couloir (user, PL5). Its walls rise from the water within `bank_m` of the channel.
//! - A gorge is the larger structure: walls of at least `gorge_wall` on both sides within
//!   `gorge_reach_m`, with talus or a floor between them and the water allowed. A gorge may hold
//!   canyons; a canyon needs no gorge.
//! - Each canyon is measured as CN2 builds it: length, fall, wall height, water (wet, seasonal or
//!   dry), drops (falls and steep steps in the bed), escape points (breaks in a wall) and the
//!   rock; its grade follows CN9.
//! - The cells of a canyon (floor and walls) are returned, so no cave opens off a canyon (PL5).

use super::land::Land;
use super::par::par_map;
use crate::worldgen::rivers::RPoint;
use crate::worldgen::tile::{CELL_KM, LAKE, OXBOW, POND, SEA};

pub struct Canyon {
    /// The line it is on (index in `Land::lines`), first and last point.
    pub line: usize,
    pub a: usize,
    pub b: usize,
    pub length_m: f64,
    /// Fall of the water from head to foot, m.
    pub drop_m: f64,
    /// Height of the lower wall: median and highest along it, m.
    pub wall_m: f64,
    pub wall_max_m: f64,
    /// Channel width, m (median).
    pub width_m: f64,
    /// 2 wet (flows all year), 1 seasonal (pools and potholes, runs part of the year), 0 dry
    /// (storm floods only).
    pub water: u8,
    pub flow: f64,
    /// Drops in the bed (falls and steep steps of `step_min` or more), and the biggest, m.
    pub drops: usize,
    pub big_drop_m: f64,
    /// Breaks in a wall where a walker can leave the floor.
    pub exits: usize,
    /// Rock at its middle (`geology::rock_at` codes).
    pub rock: u8,
    pub grade: u8,
    /// Its floor and walls, 20 m cells.
    pub cells: Vec<usize>,
}

pub struct Gorge {
    pub line: usize,
    pub a: usize,
    pub b: usize,
    pub length_m: f64,
    pub wall_m: f64,
    pub wall_max_m: f64,
    pub rock: u8,
}

/// The cliff wall beside a point on one side: how far out its foot is, m, and how high it rises
/// above the water, m (None when no cliff starts within `reach` m).
fn wall(
    l: &Land,
    cmask: &[bool],
    p: &RPoint,
    (nx, ny): (f64, f64),
    reach: f64,
    top_reach: f64,
    cells: &mut Vec<usize>,
) -> Option<(f64, f64)> {
    let n = l.side;
    let step = CELL_KM * 0.5;
    let at = |d: f64| {
        let (x, y) = (p.x + nx * d, p.y + ny * d);
        if x < 0.0 || y < 0.0 {
            return None;
        }
        let (i, j) = ((x / CELL_KM) as usize, (y / CELL_KM) as usize);
        (i < n && j < n).then_some(j * n + i)
    };
    let mut d = p.w / 2000.0;
    let mut foot = None;
    let mut seen = Vec::new();
    while d <= reach / 1000.0 + 1e-9 {
        let k = at(d)?;
        seen.push(k);
        if cmask[k] {
            foot = Some(d);
            break;
        }
        d += step;
    }
    let foot = foot?;
    // up the face while it stays cliff (gaps of one cell bridged), to its top
    let mut top = f64::from(l.e[seen[seen.len() - 1]]);
    let mut miss = 0;
    let mut d2 = foot + step;
    while d2 <= (foot * 1000.0 + top_reach) / 1000.0 {
        let Some(k) = at(d2) else { break };
        seen.push(k);
        top = top.max(f64::from(l.e[k]));
        if cmask[k] {
            miss = 0;
        } else {
            miss += 1;
            if miss > 2 {
                break;
            }
        }
        d2 += step;
    }
    cells.extend(seen);
    Some((foot * 1000.0, (top - p.z) * 1000.0))
}

/// For each point of a line: the lower of its two walls, m, when both banks are cliffs within
/// `reach` m (0 otherwise), the higher wall when only one bank is a cliff (0 when none), and the
/// cells crossed.
fn walls(
    l: &Land,
    cmask: &[bool],
    pts: &[RPoint],
    reach: f64,
    top_reach: f64,
    ok: &dyn Fn(usize) -> bool,
) -> Vec<(f64, f64, Vec<usize>)> {
    let n = l.side;
    (0..pts.len())
        .map(|i| {
            let p = &pts[i];
            let (i0, i1) = (i.saturating_sub(1), (i + 1).min(pts.len() - 1));
            let (tx, ty) = (pts[i1].x - pts[i0].x, pts[i1].y - pts[i0].y);
            let tl = tx.hypot(ty);
            let (ci, cj) = ((p.x / CELL_KM) as usize, (p.y / CELL_KM) as usize);
            if tl <= 0.0 || ci >= n || cj >= n {
                return (0.0, 0.0, Vec::new());
            }
            let k = cj * n + ci;
            if matches!(l.water[k], SEA | LAKE | POND | OXBOW) || !ok(k) {
                return (0.0, 0.0, Vec::new());
            }
            let nrm = (-ty / tl, tx / tl);
            let mut cells = vec![k];
            let a = wall(l, cmask, p, nrm, reach, top_reach, &mut cells);
            let b = wall(l, cmask, p, (-nrm.0, -nrm.1), reach, top_reach, &mut cells);
            match (a, b) {
                (Some(a), Some(b)) => (a.1.min(b.1).max(0.0), a.1.max(b.1).max(0.0), cells),
                (Some(a), None) | (None, Some(a)) => (0.0, a.1.max(0.0), cells),
                _ => (0.0, 0.0, cells),
            }
        })
        .collect()
}

/// Runs of points that pass `keep`, joined over gaps of `join` m: (first, last, gaps).
fn runs(d: &[f64], keep: &[bool], join: f64) -> Vec<(usize, usize, usize)> {
    let mut v: Vec<(usize, usize, usize)> = Vec::new();
    for i in 0..d.len() {
        if !keep[i] {
            continue;
        }
        match v.last_mut() {
            Some(last) if (d[i] - d[last.1]) * 1000.0 <= join => {
                if i > last.1 + 1 {
                    last.2 += 1;
                }
                last.1 = i;
            }
            _ => v.push((i, i, 0)),
        }
    }
    v
}

fn median(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// Finds the canyons and gorges of a world.
pub fn find(
    l: &Land,
    r: &super::rules::Canyon,
    cmask: &[bool],
    inside: &(dyn Fn(usize) -> bool + Sync),
    rock_at: &(dyn Fn(f64, f64) -> u8 + Sync),
) -> (Vec<Canyon>, Vec<Gorge>) {
    let lines: Vec<usize> = (0..l.lines.len()).collect();
    let per = par_map(&lines, |&li| {
        let pts = &l.lines[li];
        let mut cs = Vec::new();
        let mut gs = Vec::new();
        if pts.len() < 3 {
            return (cs, gs);
        }
        let mut d = vec![0.0; pts.len()];
        for i in 1..pts.len() {
            d[i] = d[i - 1] + (pts[i].x - pts[i - 1].x).hypot(pts[i].y - pts[i - 1].y);
        }
        let mid_rock = |a: usize, b: usize| {
            let m = &pts[(a + b) / 2];
            rock_at(m.x, m.y)
        };
        // gorges: high walls within a wider reach
        let gw = walls(l, cmask, pts, r.gorge_reach_m, r.gorge_top_m, inside);
        let gk: Vec<bool> = gw.iter().map(|w| w.0 >= r.gorge_wall).collect();
        for (a, b, _) in runs(&d, &gk, r.join) {
            let len = (d[b] - d[a]) * 1000.0;
            if len < r.gorge_min_length {
                continue;
            }
            let hs: Vec<f64> = (a..=b).map(|i| gw[i].0).filter(|&h| h > 0.0).collect();
            gs.push(Gorge {
                line: li,
                a,
                b,
                length_m: len,
                wall_m: median(hs.clone()),
                wall_max_m: hs.iter().copied().fold(0.0, f64::max),
                rock: mid_rock(a, b),
            });
        }
        // canyons: cliffs for banks
        let cw = walls(l, cmask, pts, r.bank_m, r.top_m, inside);
        // a face steeper than max_bed_slope over 100 m is not a canyon bed, unless it is a fall
        let near = |x: f64, y: f64, q: (f64, f64)| (x - q.0).hypot(y - q.1) < 0.04;
        let fall_at = |i: usize| {
            l.falls
                .iter()
                .any(|f| near(pts[i].x, pts[i].y, f.lip) || near(pts[i].x, pts[i].y, f.foot))
        };
        let (mut lo, mut hi) = (0, 0);
        let face: Vec<bool> = (0..pts.len())
            .map(|i| {
                while d[i] - d[lo] > 0.05 {
                    lo += 1;
                }
                while hi + 1 < pts.len() && d[hi + 1] - d[i] <= 0.05 {
                    hi += 1;
                }
                hi > lo
                    && (pts[lo].z - pts[hi].z) / (d[hi] - d[lo]) > r.max_bed_slope
                    && !fall_at(i)
            })
            .collect();
        // a canyon runs on while one wall stands (a break in the other is an exit, CN2), and ends
        // where both walls stop for more than join, or one stops for more than open_max
        let both: Vec<bool> = (0..pts.len())
            .map(|i| cw[i].0 >= r.min_wall && !face[i])
            .collect();
        let one: Vec<bool> = (0..pts.len())
            .map(|i| cw[i].1 >= r.min_wall && !face[i])
            .collect();
        let mut spans: Vec<(usize, usize)> = Vec::new();
        for (a, b, _) in runs(&d, &one, r.join) {
            let mut start: Option<usize> = None;
            let mut last = a;
            for i in a..=b {
                if !both[i] {
                    continue;
                }
                match start {
                    Some(s0) if (d[i] - d[last]) * 1000.0 > r.open_max => {
                        spans.push((s0, last));
                        start = Some(i);
                    }
                    None => start = Some(i),
                    _ => {}
                }
                last = i;
            }
            if let Some(s0) = start {
                spans.push((s0, last));
            }
        }
        for (a, b) in spans {
            let len = (d[b] - d[a]) * 1000.0;
            if len < r.min_length {
                continue;
            }
            // exits: each break in the walls along it
            let gaps = (a + 1..=b).filter(|&i| both[i] && !both[i - 1]).count();
            let hs: Vec<f64> = (a..=b).map(|i| cw[i].0).filter(|&h| h > 0.0).collect();
            // drops: the bake's falls on it, then steep steps of the bed between them
            let mut drop_h: Vec<f64> = l
                .falls
                .iter()
                .filter(|f| (a..=b).any(|i| near(pts[i].x, pts[i].y, f.lip)))
                .map(|f| f.h)
                .collect();
            let in_fall = fall_at;
            let mut i = a;
            while i < b {
                let s = (pts[i].z - pts[i + 1].z) / (d[i + 1] - d[i]).max(1e-6);
                if s < r.step_slope || in_fall(i) {
                    i += 1;
                    continue;
                }
                let j0 = i;
                while i < b
                    && (pts[i].z - pts[i + 1].z) / (d[i + 1] - d[i]).max(1e-6) >= r.step_slope
                {
                    i += 1;
                }
                let h = (pts[j0].z - pts[i].z) * 1000.0;
                // a long steep step is a cascade of pitches of at most step_max
                if h >= r.step_min {
                    let m = (h / r.step_max).ceil().max(1.0);
                    for _ in 0..m as usize {
                        drop_h.push(h / m);
                    }
                }
            }
            let big = drop_h.iter().copied().fold(0.0, f64::max);
            let flow = pts[a..=b].iter().map(|p| p.f).fold(f64::MAX, f64::min);
            let width = median(pts[a..=b].iter().map(|p| p.w).collect());
            let (mx, my) = (pts[(a + b) / 2].x, pts[(a + b) / 2].y);
            let water = if flow >= 1.0 {
                2
            } else if width >= r.wash_width || r.dry_biomes.iter().any(|x| x == l.biome_at(mx, my))
            {
                0
            } else {
                1
            };
            let rock = mid_rock(a, b);
            // CN9: the highest of the drop grade and the water grade, +1 when the stretch after
            // the first pull-down (a drop over downclimb_m) is longer than commit_km
            let dg = 1 + r.drop_grades.iter().filter(|&&t| big >= t).count() as u8;
            let potholes = water >= 1
                && (rock == super::caves::LIMESTONE || rock == super::caves::CRYSTALLINE)
                && drop_h.len() >= 2;
            let wg = match (water, potholes) {
                (0, _) => 0,
                (_, false) => 1,
                (2, true) if width >= r.strong_width => 5,
                (_, true) => 3,
            };
            let mut grade = dg.max(wg);
            let first_pull = (a..b).find(|&i| {
                (pts[i].z - pts[(i + 1).min(b)].z) * 1000.0 >= r.downclimb_m
                    || l.falls
                        .iter()
                        .any(|f| f.h >= r.downclimb_m && near(pts[i].x, pts[i].y, f.lip))
            });
            if first_pull.is_some_and(|i| d[b] - d[i] > r.commit_km) {
                grade += 1;
            }
            let mut cells: Vec<usize> = (a..=b).flat_map(|i| cw[i].2.iter().copied()).collect();
            cells.sort_unstable();
            cells.dedup();
            cs.push(Canyon {
                line: li,
                a,
                b,
                length_m: len,
                drop_m: (pts[a].z - pts[b].z) * 1000.0,
                wall_m: median(hs.clone()),
                wall_max_m: hs.iter().copied().fold(0.0, f64::max),
                width_m: width,
                water,
                flow,
                drops: drop_h.len(),
                big_drop_m: big,
                exits: gaps,
                rock,
                grade: grade.min(6),
                cells,
            });
        }
        (cs, gs)
    });
    let mut cs = Vec::new();
    let mut gs = Vec::new();
    for (c, g) in per {
        cs.extend(c);
        gs.extend(g);
    }
    (cs, gs)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stream running down a slot between two cliffs, then out onto open ground.
    #[test]
    fn a_stream_between_cliffs_is_a_canyon() {
        let side = 200;
        let mut l = Land::test(side, |_, y| 1.0 - y * 0.05);
        let mut cmask = vec![false; side * side];
        let x0 = 100usize;
        for y in 20..180 {
            for dx in 1..=4usize {
                for x in [x0 - dx, x0 + dx] {
                    let k = y * side + x;
                    // walls 40 m high beside the stream, only in the upper part
                    if y < 120 {
                        l.e[k] += 0.01 * dx as f32;
                        cmask[k] = true;
                    }
                }
            }
        }
        let pts: Vec<RPoint> = (20..180)
            .map(|y| RPoint {
                x: (x0 as f64 + 0.5) * CELL_KM,
                y: (y as f64 + 0.5) * CELL_KM,
                z: 1.0 - (y as f64 + 0.5) * CELL_KM * 0.05,
                w: 3.0,
                f: 1.0,
            })
            .collect();
        l.lines = vec![pts];
        let r = crate::sites::rules::load().unwrap().canyon;
        let (cs, _) = find(&l, &r, &cmask, &|_| true, &|_, _| 1);
        assert_eq!(cs.len(), 1);
        let c = &cs[0];
        assert_eq!(c.water, 2);
        assert!(c.wall_m >= 30.0, "wall {}", c.wall_m);
        // the canyon ends where the cliffs end
        let foot_y = l.lines[0][c.b].y;
        assert!(
            foot_y < 121.0 * CELL_KM && foot_y > 110.0 * CELL_KM,
            "foot {foot_y}"
        );
        assert!(!c.cells.is_empty());
    }
}
