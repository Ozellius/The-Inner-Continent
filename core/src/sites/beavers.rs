//! Beaver dams and ponds (slice 5, part 2; GC7, PL13): generated features of small streams in
//! temperate lowland forest and boreal forest (user, 25 Nov and 20 Dec).
//!
//! A dam stands where a small stream that flows all year runs gently through forest country
//! (user's rule: a catchment of 0.5 to 15 km², under 3 % of slope, forest near, one dam system
//! every 2 to 5 km of such stream, some in chains). The stream lines carry their width, not
//! their catchment: a channel is 1.6 × √discharge wide, so 0.5 to 15 km² at normal rain is a
//! channel about 1.1 to 6 m wide, and the rule is kept in widths (which also follow the water
//! the beavers need). The dam holds its pond up to its crest: the ground upstream of it lower
//! than the crest floods, within reach of the dam; ground just above the water around it is
//! marsh (drawn so). A chain puts the next dam at the head of the pond below it. A dam is a
//! crossing; a pond is water and marsh. Dams breaking and ponds emptying over time belong to
//! the live world, later (user, 20 Dec). Rules in `data/game/sites/beavers.json`.

use super::land::Land;
use crate::worldgen::noise::h2;
use crate::worldgen::tile::{CELL_KM, DRY, STREAM};
use serde::Deserialize;
use std::collections::{HashSet, VecDeque};

#[derive(Deserialize)]
pub struct Rules {
    /// Channel width of the streams a dam can stand on, m (from the catchment rule).
    pub width_m: [f64; 2],
    /// Steepest water a dam stands on (drop over run), measured over `slope_m` metres.
    pub max_slope: f64,
    pub slope_m: f64,
    /// Map biomes with beavers (collection biomes 2, temperate lowland forest, and 3, boreal).
    pub biomes: Vec<String>,
    /// Least share of forest within `forest_m` metres of the dam.
    pub min_forest: f64,
    pub forest_m: f64,
    /// Stream length between two dam systems, km (drawn in this range).
    pub spacing_km: [f64; 2],
    /// Dam height, m (drawn in this range).
    pub height_m: [f64; 2],
    /// Share of dam systems that are chains, and the most dams in a chain.
    pub chain_share: f64,
    pub chain_max: usize,
    /// Farthest a pond reaches from its dam, m; largest pond, ha; smallest, cells of 20 m.
    pub reach_m: f64,
    pub max_pond_ha: f64,
    pub min_cells: usize,
    /// Ground up to this height above the pond is marsh, m (for the drawing).
    pub marsh_m: f64,
    /// Longest dam, m (a dam that would not close the valley in this length is not built).
    pub max_dam_m: f64,
    /// Most dams per km of map width (user, 20 Dec: at most 50 on a 100 km world); beyond it,
    /// whole systems are dropped at random, so the rest stay spread.
    pub max_per_km: f64,
}

pub fn load() -> Result<Rules, String> {
    serde_json::from_str(include_str!("../../../data/game/sites/beavers.json"))
        .map_err(|e| format!("data/game/sites/beavers.json: {e}"))
}

/// One dam and its pond.
pub struct Dam {
    pub x: f64,
    pub y: f64,
    /// Water level of the pond, m, and the dam's height, m.
    pub level_m: f64,
    pub height_m: f64,
    /// The dam's crest, from bank to bank, km.
    pub crest: [[f32; 2]; 2],
    pub length_m: f64,
    /// The pond's cells.
    pub pond: Vec<usize>,
    /// Channel width at the dam, m.
    pub stream_m: f64,
}

/// The dam systems of a world: each a chain of one or more dams, downstream first.
pub fn find(
    l: &Land,
    r: &Rules,
    sd: f64,
    inside: &dyn Fn(usize) -> bool,
    forest: &dyn Fn(f64, f64, f64) -> f64,
) -> Vec<Vec<Dam>> {
    let n = l.side;
    let cell = |x: f64, y: f64| -> Option<usize> {
        let (i, j) = ((x / CELL_KM).floor(), (y / CELL_KM).floor());
        (i >= 0.0 && j >= 0.0 && (i as usize) < n && (j as usize) < n)
            .then(|| l.k(i as usize, j as usize))
    };
    let mut used: HashSet<usize> = HashSet::new();
    let mut out = Vec::new();
    // the stream length still to go to the next dam system, km (carried over from line to
    // line, so the spacing holds over the whole world)
    let mut draw = 0u32;
    let mut rnd = || {
        draw += 1;
        h2(f64::from(draw), 0.5, sd + 3575.0)
    };
    let mut to_go = r.spacing_km[0] + (r.spacing_km[1] - r.spacing_km[0]) * rnd();
    let win = ((r.slope_m / 1000.0 / 0.02).round() as usize).max(2);
    for line in &l.lines {
        if line.len() < 2 * win + 2 {
            continue;
        }
        // which points of the line could hold a dam
        let ok = |i: usize| -> bool {
            if i < win || i + win >= line.len() {
                return false;
            }
            let p = &line[i];
            if p.intermittent() || p.w < r.width_m[0] || p.w > r.width_m[1] {
                return false;
            }
            let Some(k) = cell(p.x, p.y) else {
                return false;
            };
            if !inside(k) || l.water[k] != STREAM && l.water[k] != DRY {
                return false;
            }
            let (a, b) = (&line[i - win], &line[i + win]);
            let run = (b.x - a.x).hypot(b.y - a.y).max(1e-6);
            (a.z - b.z) / run <= r.max_slope && r.biomes.iter().any(|bm| bm == l.biome_at(p.x, p.y))
        };
        let mut i = win;
        while i + win < line.len() {
            let step = (line[i].x - line[i - 1].x).hypot(line[i].y - line[i - 1].y);
            if !ok(i) {
                i += 1;
                continue;
            }
            to_go -= step;
            if to_go > 0.0 {
                i += 1;
                continue;
            }
            // a candidate: forest near, then a pond that holds
            let p = &line[i];
            if forest(p.x, p.y, r.forest_m / 1000.0) < r.min_forest {
                to_go = 0.2; // try again a little further down
                i += 1;
                continue;
            }
            let mut chain: Vec<Dam> = Vec::new();
            let chained = rnd() < r.chain_share;
            let mut at = i;
            loop {
                let h = r.height_m[0] + (r.height_m[1] - r.height_m[0]) * rnd();
                let Some(d) = dam(l, r, line, at, h, &used, &cell) else {
                    break;
                };
                // the next dam of a chain stands at the head of this pond
                let head = (0..at)
                    .rev()
                    .find(|&j| cell(line[j].x, line[j].y).is_some_and(|k| !d.pond.contains(&k)));
                for &k in &d.pond {
                    used.insert(k);
                }
                chain.push(d);
                if !chained || chain.len() >= r.chain_max {
                    break;
                }
                match head {
                    Some(j) if j > win + 3 && ok(j - 3) => at = j - 3,
                    _ => break,
                }
            }
            if !chain.is_empty() {
                // the ground the chain takes, with a margin, is not used again
                let ring: Vec<usize> = chain.iter().flat_map(|d| d.pond.iter().copied()).collect();
                for k in ring {
                    let (x, y) = (k % n, k / n);
                    for dy in 0..7 {
                        for dx in 0..7 {
                            let (a, b) = ((x + dx).saturating_sub(3), (y + dy).saturating_sub(3));
                            if a < n && b < n {
                                used.insert(l.k(a, b));
                            }
                        }
                    }
                }
                out.push(chain);
                to_go = r.spacing_km[0] + (r.spacing_km[1] - r.spacing_km[0]) * rnd();
            } else {
                to_go = 0.2;
            }
            i += 1;
        }
    }
    // the cap: drop whole systems at random until the dams fit
    let cap = (r.max_per_km * n as f64 * CELL_KM).floor() as usize;
    let mut total: usize = out.iter().map(Vec::len).sum();
    if total > cap {
        let mut order: Vec<(f64, usize)> = (0..out.len())
            .map(|i| (h2(i as f64, 1.5, sd + 3575.0), i))
            .collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut drop = vec![false; out.len()];
        for (_, i) in order {
            if total <= cap {
                break;
            }
            drop[i] = true;
            total -= out[i].len();
        }
        let mut it = drop.iter();
        out.retain(|_| !*it.next().unwrap());
    }
    out
}

/// A dam `h` metres high at point `i` of a line, and its pond, if they hold: the pond stays on
/// dry ground and small streams, closed within reach, clear of other ponds and of the stream's course
/// below the dam (water that reaches it runs round the dam), between its size limits;
/// the dam closes the valley within its longest length.
fn dam(
    l: &Land,
    r: &Rules,
    line: &[crate::worldgen::rivers::RPoint],
    i: usize,
    h: f64,
    used: &HashSet<usize>,
    cell: &dyn Fn(f64, f64) -> Option<usize>,
) -> Option<Dam> {
    let n = l.side;
    let p = &line[i];
    // the stream's direction at the dam (downstream)
    let (a, b) = (
        &line[i.saturating_sub(3)],
        &line[(i + 3).min(line.len() - 1)],
    );
    let (tx, ty) = {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let d = dx.hypot(dy).max(1e-9);
        (dx / d, dy / d)
    };
    let max_cells = (r.max_pond_ha / (CELL_KM * CELL_KM * 100.0)) as usize;
    // the stream's course below the dam, 1 km on: a pond that reaches it runs round the dam
    let below: HashSet<usize> = line[i + 1..]
        .iter()
        .scan(0.0, |run, q| {
            *run += 0.02;
            (*run < 1.0).then_some(q)
        })
        .filter_map(|q| cell(q.x, q.y))
        .collect();
    // a lower dam if the pond would be too big
    for hh in [h, 0.7 * h, 0.5 * h] {
        let level = p.z + hh / 1000.0;
        // the crest across the valley: out from the stream on each side to ground at its height
        let mut ends = [[0f32; 2]; 2];
        let mut closed = true;
        for (s, end) in [1.0f64, -1.0].iter().zip(ends.iter_mut()) {
            let (nx, ny) = (-ty * s, tx * s);
            let mut d = 0.0;
            loop {
                d += 0.005;
                let (x, y) = (p.x + nx * d, p.y + ny * d);
                match cell(x, y) {
                    Some(k) if f64::from(l.e[k]) < level => {}
                    Some(_) => break,
                    None => {
                        closed = false;
                        break;
                    }
                }
                if d * 2000.0 > r.max_dam_m {
                    closed = false;
                    break;
                }
            }
            *end = [(p.x + nx * d) as f32, (p.y + ny * d) as f32];
        }
        if !closed {
            continue;
        }
        let length_m =
            f64::from(ends[0][0] - ends[1][0]).hypot(f64::from(ends[0][1] - ends[1][1])) * 1000.0;
        // the pond: upstream of the dam, lower than the crest, on dry ground or small streams
        let seed = (2..12)
            .filter_map(|s| i.checked_sub(s))
            .find_map(|j| cell(line[j].x, line[j].y))?;
        let mut pond = Vec::new();
        let mut seen = HashSet::new();
        let mut q = VecDeque::from([seed]);
        seen.insert(seed);
        let mut ok = true;
        while let Some(k) = q.pop_front() {
            let (x, y) = l.pos(k);
            let (dx, dy) = (x - p.x, y - p.y);
            if dx * tx + dy * ty > -0.005 || f64::from(l.e[k]) >= level {
                continue;
            }
            // lower ground goes on past the reach: the pond would not close
            if dx.hypot(dy) * 1000.0 > r.reach_m {
                ok = false;
                break;
            }
            if (l.water[k] != DRY && l.water[k] != STREAM)
                || used.contains(&k)
                || below.contains(&k)
            {
                ok = false;
                break;
            }
            pond.push(k);
            if pond.len() > max_cells {
                ok = false;
                break;
            }
            let (cx, cy) = (k % n, k / n);
            for (ax, ay) in [(0i64, 1i64), (1, 0), (0, -1), (-1, 0)] {
                let (u, v) = (cx as i64 + ax, cy as i64 + ay);
                if u < 0 || v < 0 || u >= n as i64 || v >= n as i64 {
                    continue;
                }
                let kk = l.k(u as usize, v as usize);
                if seen.insert(kk) {
                    q.push_back(kk);
                }
            }
        }
        if !ok {
            continue;
        }
        if pond.len() < r.min_cells {
            return None;
        }
        return Some(Dam {
            x: p.x,
            y: p.y,
            level_m: level * 1000.0,
            height_m: hh,
            crest: ends,
            length_m,
            pond,
            stream_m: p.w,
        });
    }
    None
}
