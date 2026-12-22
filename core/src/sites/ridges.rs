//! Ridges (RJ1 to RJ4): the divides between the catchments of the streams, kept where the
//! ground falls steeply on both sides, as a graph of crest stretches between ends and junctions.
//!
//! RJ1: water is routed over the 20 m land (lowest way out first, so hollows spill over their
//! rim); each stream link (between two confluences) and the slopes draining to it form one
//! catchment, and a cell next to another catchment is on a divide (the higher of the two cells).
//! A divide cell is a landmark crest where the ground falls at least the side drop within the
//! side distance on both sides, along one of four axes; the biome's factor raises that drop
//! where ridges are rare. The crest cells are thinned to one-cell lines and traced into stretches.
//! RJ4: end branches rising less than `prune_rise` over their junction are dropped, and so are
//! ridges shorter than `min_length`.

use super::land::Land;
use super::par::{key, par_map, unkey};
use crate::worldgen::tile::{CELL_KM, DRY};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub const NONE: u32 = u32::MAX;

/// The water's way over the land: each cell's receiver (NONE at the sea and the map edge), and
/// the cells in the order they were reached (every receiver before its donors).
pub struct Flow {
    pub recv: Vec<u32>,
    pub order: Vec<u32>,
}

const D8: [(i64, i64); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (-1, -1),
    (1, -1),
    (-1, 1),
];

/// Lowest way out first from the sea and the map edge (priority flood).
pub fn flow(l: &Land) -> Flow {
    let n = l.side;
    let mut recv = vec![NONE; n * n];
    let mut seen = vec![false; n * n];
    let mut order = Vec::with_capacity(n * n);
    let mut heap: BinaryHeap<Reverse<u64>> = BinaryHeap::new();
    let push = |heap: &mut BinaryHeap<Reverse<u64>>, h: f32, k: usize| {
        heap.push(Reverse((u64::from(key(h)) << 32) | k as u64));
    };
    for k in 0..n * n {
        if l.sea(k) {
            seen[k] = true;
            continue;
        }
        let (x, y) = (k % n, k / n);
        let edge = x == 0 || y == 0 || x == n - 1 || y == n - 1;
        let shore = !edge
            && D8
                .iter()
                .any(|&(dx, dy)| l.sea((y as i64 + dy) as usize * n + (x as i64 + dx) as usize));
        if edge || shore {
            seen[k] = true;
            push(&mut heap, l.e[k], k);
        }
    }
    while let Some(Reverse(v)) = heap.pop() {
        let c = (v & 0xffff_ffff) as usize;
        let h = unkey((v >> 32) as u32);
        order.push(c as u32);
        let (x, y) = ((c % n) as i64, (c / n) as i64);
        for &(dx, dy) in &D8 {
            let (a, b) = (x + dx, y + dy);
            if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                continue;
            }
            let k = b as usize * n + a as usize;
            if seen[k] {
                continue;
            }
            seen[k] = true;
            recv[k] = c as u32;
            push(&mut heap, l.e[k].max(h), k);
        }
    }
    Flow { recv, order }
}

/// One crest stretch between two nodes, as cells.
pub struct Stretch {
    pub a: usize,
    pub b: usize,
    pub cells: Vec<usize>,
}

pub struct Ridge {
    pub stretches: Vec<Stretch>,
    /// The two ends farthest apart along the ridge (A and B).
    pub ends: (usize, usize),
    pub length_km: f64,
    /// Node cells and their kind: "end", "junction", "notch".
    pub nodes: Vec<(usize, &'static str)>,
    /// Steepest side drop along the crest, m over the side distance.
    pub sharp: f64,
}

/// Distance along a ridge's cells from one of them, km (cells touching by side or corner).
pub fn cell_dist(cells: &[usize], n: usize, from: usize) -> std::collections::HashMap<usize, f64> {
    let set: std::collections::HashSet<usize> = cells.iter().copied().collect();
    let mut dist: std::collections::HashMap<usize, f64> = Default::default();
    let mut hp = BinaryHeap::new();
    dist.insert(from, 0.0);
    hp.push(Reverse(((0.0f64).to_bits(), from)));
    while let Some(Reverse((db, u))) = hp.pop() {
        let du = f64::from_bits(db);
        if du > dist[&u] {
            continue;
        }
        let (x, y) = ((u % n) as i64, (u / n) as i64);
        for &(dx, dy) in &D8 {
            let (a, b) = (x + dx, y + dy);
            if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                continue;
            }
            let v = b as usize * n + a as usize;
            if !set.contains(&v) {
                continue;
            }
            let nd = du + step_len(u, v, n);
            if dist.get(&v).is_none_or(|&o| nd < o) {
                dist.insert(v, nd);
                hp.push(Reverse((nd.to_bits(), v)));
            }
        }
    }
    dist
}

fn step_len(a: usize, b: usize, n: usize) -> f64 {
    let d = (a % n).abs_diff(b % n) + (a / n).abs_diff(b / n);
    if d == 2 {
        CELL_KM * std::f64::consts::SQRT_2
    } else {
        CELL_KM
    }
}

/// The crest mask: landmark divide cells, and how sharp each is (m of drop over the side
/// distance, the lesser side, best axis).
fn crest(l: &Land, f: &Flow, r: &super::rules::Ridge) -> (Vec<bool>, Vec<f32>) {
    let n = l.side;
    let cells = (r.divide_area_km2 / (CELL_KM * CELL_KM)).round() as u32;
    // drainage, in cells
    let mut acc = vec![1u32; n * n];
    for &c in f.order.iter().rev() {
        let rc = f.recv[c as usize];
        if rc != NONE {
            acc[rc as usize] += acc[c as usize];
        }
    }
    let chan = |k: usize| acc[k] >= cells;
    let mut ndon = vec![0u8; n * n];
    for &c in &f.order {
        let rc = f.recv[c as usize];
        if rc != NONE && chan(c as usize) {
            ndon[rc as usize] = ndon[rc as usize].saturating_add(1);
        }
    }
    // the catchment of each stream link
    let mut label = vec![NONE; n * n];
    let mut next = 0u32;
    for &c in &f.order {
        let c = c as usize;
        let rc = f.recv[c];
        label[c] = if rc == NONE || (chan(c) && ndon[rc as usize] != 1) {
            next += 1;
            next
        } else {
            label[rc as usize]
        };
    }
    drop(acc);
    let factor = |k: usize| {
        let (x, y) = l.pos(k);
        r.biome_factor.get(l.biome_at(x, y)).copied().unwrap_or(1.0)
    };
    let s = (r.side_dist / 1000.0 / CELL_KM).round() as i64;
    let sd = (r.side_dist / 1000.0 / CELL_KM / std::f64::consts::SQRT_2).round() as i64;
    let rows: Vec<usize> = (0..n).collect();
    let out = par_map(&rows, |&y| {
        let mut row = Vec::with_capacity(n);
        for x in 0..n {
            let k = y * n + x;
            if l.water[k] != DRY || label[k] == NONE {
                row.push(-1.0f32);
                continue;
            }
            // on a divide: a neighbour in another catchment, lower (or as high with a higher index)
            let divide = [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| {
                    let (a, b) = (x as i64 + dx, y as i64 + dy);
                    if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                        return false;
                    }
                    let j = b as usize * n + a as usize;
                    label[j] != NONE
                        && label[j] != label[k]
                        && (l.e[j] < l.e[k] || (l.e[j] == l.e[k] && j > k))
                });
            if !divide {
                row.push(-1.0);
                continue;
            }
            let mut sharp = 0.0f64;
            for (dx, dy, d) in [(1i64, 0i64, s), (0, 1, s), (1, 1, sd), (1, -1, sd)] {
                let at = |t: i64| {
                    let (a, b) = (x as i64 + dx * t, y as i64 + dy * t);
                    (a >= 0 && b >= 0 && a < n as i64 && b < n as i64)
                        .then(|| f64::from(l.e[b as usize * n + a as usize]))
                };
                if let (Some(p), Some(m)) = (at(d), at(-d)) {
                    let h = f64::from(l.e[k]);
                    let len = d as f64
                        * CELL_KM
                        * (if dx != 0 && dy != 0 {
                            std::f64::consts::SQRT_2
                        } else {
                            1.0
                        });
                    // m of drop, brought to the side distance
                    let drop = (h - p).min(h - m) * 1000.0 * (r.side_dist / 1000.0) / len;
                    sharp = sharp.max(drop);
                }
            }
            row.push((sharp / factor(k)) as f32);
        }
        row
    })
    .into_iter()
    .flatten()
    .collect::<Vec<f32>>();
    // crests grow from the cells at full sharpness along the divide, as long as it keeps
    // `grow` of that sharpness (a crest runs on where one side eases for a while)
    let weak = r.side_drop * r.grow;
    let mut mask = vec![false; n * n];
    let mut stack: Vec<usize> = (0..n * n)
        .filter(|&k| f64::from(out[k]) >= r.side_drop)
        .collect();
    for &k in &stack {
        mask[k] = true;
    }
    while let Some(k) = stack.pop() {
        let (x, y) = ((k % n) as i64, (k / n) as i64);
        for &(dx, dy) in &D8 {
            let (a, b) = (x + dx, y + dy);
            if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                continue;
            }
            let j = b as usize * n + a as usize;
            if !mask[j] && f64::from(out[j]) >= weak {
                mask[j] = true;
                stack.push(j);
            }
        }
    }
    (mask, out)
}

/// Zhang-Suen thinning, on the listed cells only.
fn thin(mask: &mut [bool], n: usize) {
    let mut cells: Vec<usize> = (0..n * n).filter(|&k| mask[k]).collect();
    let at = |m: &[bool], k: usize, dx: i64, dy: i64| {
        let (x, y) = ((k % n) as i64 + dx, (k / n) as i64 + dy);
        x >= 0 && y >= 0 && x < n as i64 && y < n as i64 && m[y as usize * n + x as usize]
    };
    loop {
        let mut changed = false;
        for pass in 0..2 {
            let del: Vec<usize> = cells
                .iter()
                .copied()
                .filter(|&k| {
                    // P2..P9 clockwise from north
                    let p: [bool; 8] = [
                        at(mask, k, 0, -1),
                        at(mask, k, 1, -1),
                        at(mask, k, 1, 0),
                        at(mask, k, 1, 1),
                        at(mask, k, 0, 1),
                        at(mask, k, -1, 1),
                        at(mask, k, -1, 0),
                        at(mask, k, -1, -1),
                    ];
                    let b = p.iter().filter(|&&v| v).count();
                    let a = (0..8).filter(|&i| !p[i] && p[(i + 1) % 8]).count();
                    let ok = if pass == 0 {
                        !(p[0] && p[2] && p[4]) && !(p[2] && p[4] && p[6])
                    } else {
                        !(p[0] && p[2] && p[6]) && !(p[0] && p[4] && p[6])
                    };
                    (2..=6).contains(&b) && a == 1 && ok
                })
                .collect();
            for &k in &del {
                mask[k] = false;
            }
            changed |= !del.is_empty();
        }
        cells.retain(|&k| mask[k]);
        if !changed {
            break;
        }
    }
}

fn nbrs(mask: &[bool], n: usize, k: usize) -> Vec<usize> {
    let (x, y) = ((k % n) as i64, (k / n) as i64);
    D8.iter()
        .filter_map(|&(dx, dy)| {
            let (a, b) = (x + dx, y + dy);
            (a >= 0 && b >= 0 && a < n as i64 && b < n as i64 && mask[b as usize * n + a as usize])
                .then(|| b as usize * n + a as usize)
        })
        .collect()
}

/// A branch leaves the main line only when it goes this far from it, km.
const BRANCH: f64 = 0.15;

/// The crest as clean lines: the way from A to B along the crest cells, then the side branches
/// that go at least `BRANCH` from what is drawn already and rise over their junction (`rises`).
/// (The thinned crest is a net two or three cells wide, not a line.)
fn tree(
    cells: &[usize],
    n: usize,
    (a, b): (usize, usize),
    rises: &dyn Fn(usize, &[usize]) -> bool,
) -> Vec<Stretch> {
    // the shortest ways over the crest cells from a set of them: distance and the cell before
    let set: std::collections::HashSet<usize> = cells.iter().copied().collect();
    let ways = |from: &[usize]| {
        let mut d: std::collections::HashMap<usize, (f64, usize)> = Default::default();
        let mut hp = BinaryHeap::new();
        for &k in from {
            d.insert(k, (0.0, k));
            hp.push(Reverse((0u64, k)));
        }
        while let Some(Reverse((db, u))) = hp.pop() {
            let du = f64::from_bits(db);
            if du > d[&u].0 {
                continue;
            }
            for &(dx, dy) in &D8 {
                let (x, y) = ((u % n) as i64 + dx, (u / n) as i64 + dy);
                if x < 0 || y < 0 || x >= n as i64 || y >= n as i64 {
                    continue;
                }
                let v = y as usize * n + x as usize;
                if !set.contains(&v) {
                    continue;
                }
                let nd = du + step_len(u, v, n);
                if d.get(&v).is_none_or(|o| nd < o.0) {
                    d.insert(v, (nd, u));
                    hp.push(Reverse((nd.to_bits(), v)));
                }
            }
        }
        d
    };
    let back = |d: &std::collections::HashMap<usize, (f64, usize)>, to: usize| {
        let mut path = vec![to];
        while let Some(&(_, q)) = d.get(path.last().unwrap()) {
            if q == *path.last().unwrap() {
                break;
            }
            path.push(q);
        }
        path.reverse();
        path
    };
    let main = back(&ways(&[a]), b);
    let mut drawn = main.clone();
    let mut out = vec![Stretch { a, b, cells: main }];
    let mut passed: std::collections::HashSet<usize> = Default::default();
    loop {
        let d = ways(&drawn);
        let Some((&tip, _)) = d
            .iter()
            .filter(|(k, v)| v.0 >= BRANCH && !passed.contains(k))
            .max_by(|p, q| p.1.0.total_cmp(&q.1.0).then(q.0.cmp(p.0)))
        else {
            break;
        };
        let path = back(&d, tip);
        if rises(path[0], &path) {
            drawn.extend_from_slice(&path[1..]);
            out.push(Stretch {
                a: path[0],
                b: tip,
                cells: path,
            });
        } else {
            passed.extend(path);
        }
    }
    out
}

/// The landmark ridges of the world.
pub fn find(l: &Land, f: &Flow, r: &super::rules::Ridge) -> Vec<Ridge> {
    let n = l.side;
    let (mut mask, sharp) = crest(l, f, r);
    thin(&mut mask, n);
    let cells: Vec<usize> = (0..n * n).filter(|&k| mask[k]).collect();
    let deg = |k: usize| nbrs(&mask, n, k).len();
    let mut node = vec![false; n * n];
    for &k in &cells {
        node[k] = deg(k) != 2;
    }
    // stretches from every node; a closed loop with no node gets one
    let mut used = vec![false; n * n];
    let mut st: Vec<Stretch> = Vec::new();
    let trace = |start: usize, first: usize, used: &mut Vec<bool>, node: &[bool]| -> Stretch {
        let mut path = vec![start, first];
        let (mut prev, mut cur) = (start, first);
        while !node[cur] {
            used[cur] = true;
            let nx = nbrs(&mask, n, cur).into_iter().find(|&j| {
                j != prev && !path[..path.len() - 1].contains(&j) && (node[j] || !used[j])
            });
            match nx {
                Some(j) => {
                    path.push(j);
                    prev = cur;
                    cur = j;
                }
                None => break,
            }
        }
        Stretch {
            a: start,
            b: *path.last().unwrap(),
            cells: path,
        }
    };
    for pass in 0..2 {
        for &k in &cells {
            if !node[k] {
                if pass == 1 && !used[k] {
                    node[k] = true;
                } else {
                    continue;
                }
            }
            for j in nbrs(&mask, n, k) {
                if node[j] {
                    if k < j {
                        st.push(Stretch {
                            a: k,
                            b: j,
                            cells: vec![k, j],
                        });
                    }
                } else if !used[j] {
                    let s = trace(k, j, &mut used, &node);
                    st.push(s);
                }
            }
        }
    }
    // RJ4: drop end branches that rise too little over their junction, until none is left
    let h = |k: usize| f64::from(l.e[k]) * 1000.0;
    let mut alive = vec![true; st.len()];
    loop {
        let mut d: std::collections::HashMap<usize, u32> = std::collections::HashMap::new();
        for (i, s) in st.iter().enumerate() {
            if alive[i] {
                *d.entry(s.a).or_default() += 1;
                *d.entry(s.b).or_default() += 1;
            }
        }
        let mut changed = false;
        for (i, s) in st.iter().enumerate() {
            if !alive[i] {
                continue;
            }
            let (da, db) = (d[&s.a], d[&s.b]);
            let junction = match (da, db) {
                (1, x) if x >= 3 => s.b,
                (x, 1) if x >= 3 => s.a,
                _ => continue,
            };
            let top = s.cells.iter().map(|&k| h(k)).fold(f64::MIN, f64::max);
            if top - h(junction) < r.prune_rise {
                alive[i] = false;
                changed = true;
                *d.get_mut(&s.a).unwrap() -= 1;
                *d.get_mut(&s.b).unwrap() -= 1;
            }
        }
        if !changed {
            break;
        }
    }
    let st: Vec<Stretch> = st
        .into_iter()
        .zip(alive)
        .filter(|p| p.1)
        .map(|p| p.0)
        .collect();
    // ridges: stretches joined at their nodes
    let mut ids: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    for s in &st {
        for k in [s.a, s.b] {
            let len = ids.len();
            ids.entry(k).or_insert(len);
        }
    }
    let mut par: Vec<usize> = (0..ids.len()).collect();
    fn root(p: &mut [usize], mut a: usize) -> usize {
        while p[a] != a {
            p[a] = p[p[a]];
            a = p[a];
        }
        a
    }
    for s in &st {
        let (a, b) = (root(&mut par, ids[&s.a]), root(&mut par, ids[&s.b]));
        if a != b {
            par[a.max(b)] = a.min(b);
        }
    }
    let mut groups: std::collections::BTreeMap<usize, Vec<Stretch>> = Default::default();
    for s in st {
        let g = root(&mut par, ids[&s.a]);
        groups.entry(g).or_default().push(s);
    }
    let mut out = Vec::new();
    for (_, ss) in groups {
        let len = |s: &Stretch| {
            s.cells
                .windows(2)
                .map(|w| step_len(w[0], w[1], n))
                .sum::<f64>()
        };

        // A and B: the two ends farthest apart along the ridge (two searches)
        let mut adj: std::collections::HashMap<usize, Vec<(usize, f64)>> = Default::default();
        for s in &ss {
            let w = len(s);
            adj.entry(s.a).or_default().push((s.b, w));
            adj.entry(s.b).or_default().push((s.a, w));
        }
        let far = |from: usize| {
            let mut dist: std::collections::HashMap<usize, f64> = Default::default();
            let mut hp = BinaryHeap::new();
            dist.insert(from, 0.0);
            hp.push(Reverse(((0.0f64).to_bits(), from)));
            while let Some(Reverse((db, u))) = hp.pop() {
                let du = f64::from_bits(db);
                if du > dist[&u] {
                    continue;
                }
                for &(v, w) in &adj[&u] {
                    let nd = du + w;
                    if dist.get(&v).is_none_or(|&o| nd < o) {
                        dist.insert(v, nd);
                        hp.push(Reverse((nd.to_bits(), v)));
                    }
                }
            }
            dist.into_iter()
                .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
                .unwrap_or((from, 0.0))
        };
        // its length is the way from A to B along the crest (a knot of short stretches on a
        // tower's top is not a ridge)
        let start = *adj.keys().min().unwrap();
        let (a, _) = far(start);
        let (b, length_km) = far(a);
        if length_km * 1000.0 < r.min_length {
            continue;
        }
        let all: Vec<usize> = ss.iter().flat_map(|s| s.cells.iter().copied()).collect();
        let ss = tree(&all, n, (a, b), &|j, path| {
            path.iter().map(|&k| h(k)).fold(f64::MIN, f64::max) - h(j) >= r.prune_rise
        });
        let length_km = len(&ss[0]);
        if length_km * 1000.0 < r.min_length {
            continue;
        }
        let mut nodes: Vec<(usize, &'static str)> = vec![(a, "end"), (b, "end")];
        for s in &ss[1..] {
            nodes.push((s.a, "junction"));
            nodes.push((s.b, "end"));
        }
        // notches: lows along a stretch with a rise of notch_drop on both sides within it
        for s in &ss {
            let hs: Vec<f64> = s.cells.iter().map(|&k| h(k)).collect();
            for i in 1..hs.len().saturating_sub(1) {
                if hs[i] > hs[i - 1] || hs[i] > hs[i + 1] {
                    continue;
                }
                let lmax = hs[..i].iter().copied().fold(f64::MIN, f64::max);
                let rmax = hs[i + 1..].iter().copied().fold(f64::MIN, f64::max);
                let lowest = hs
                    .iter()
                    .enumerate()
                    .all(|(j, &v)| v >= hs[i] || j.abs_diff(i) > 10);
                if lowest && lmax - hs[i] >= r.notch_drop && rmax - hs[i] >= r.notch_drop {
                    nodes.push((s.cells[i], "notch"));
                }
            }
        }
        nodes.sort_unstable();
        nodes.dedup_by_key(|p| p.0);
        let sharp_max = ss
            .iter()
            .flat_map(|s| s.cells.iter())
            .map(|&k| f64::from(sharp[k]))
            .fold(0.0, f64::max);
        out.push(Ridge {
            stretches: ss,
            ends: (a.min(b), a.max(b)),
            length_km,
            nodes,
            sharp: sharp_max,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sharp_crest_is_a_ridge() {
        // a straight crest 3 km long falling at 40 degrees on both sides, in a 4 km square
        // with a gentle fall to the south so the valleys drain
        let l = Land::test(200, |x, y| {
            let along = (x - 2.0).abs().max(1.5) - 1.5;
            1.2 - 0.85 * (y - 2.0).abs() - 0.85 * along - 0.02 * x
        });
        let mut r = crate::sites::rules::load().unwrap().ridge;
        r.divide_area_km2 = 0.02;
        let f = flow(&l);
        let rs = find(&l, &f, &r);
        assert_eq!(rs.len(), 1, "one ridge");
        assert!(
            rs[0].length_km > 2.0,
            "most of the crest: {}",
            rs[0].length_km
        );
        // drawn as one line, not as a net of short pieces
        let drawn: f64 = rs[0]
            .stretches
            .iter()
            .flat_map(|s| s.cells.windows(2))
            .map(|w| step_len(w[0], w[1], 200))
            .sum();
        assert!(
            drawn < 1.6 * rs[0].length_km,
            "{drawn} km drawn for {} km",
            rs[0].length_km
        );
        // on a gentle swell no ridge
        let flat = Land::test(200, |x, y| 0.5 - 0.05 * (y - 2.0).abs() - 0.01 * x);
        assert!(find(&flat, &flow(&flat), &r).is_empty());
    }
}
