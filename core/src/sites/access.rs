//! Where the explorer can get (user, 31 Dec): every place of the index one acts on is reached by
//! the game's own means. On foot everywhere but over cliffs and beside a stream shut in by them
//! (as `walk.rs`); over still water and open rivers by boat or swimming; along the bed of a stream
//! between cliffs, wading or swimming (decided, 24 Nov: water without banks), but not over a fall,
//! a face or a stretch no boat runs; along a ridge; up a climbing way, or down it on the rope; and
//! down a canyon, never up it. It starts from the widest ground of the world.
//!
//! What cannot be reached gets a climbing way of its own: the fewest and lowest of the lines
//! `walls` knows, else the shortest line over the closed ground. What no way leads to is left out.

use super::canyons::Canyon;
use super::land::Land;
use super::walls::Line;
use crate::worldgen::tile::{CELL_KM, DRY, RIVER, SEASONAL, STREAM};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

const NONE: u32 = u32::MAX;
/// The ends of a way touch the ground round them at most this much above or below, m.
const STEP: f64 = 30.0;

/// The cells of a square of `r` cells round one, itself included.
fn round(n: usize, k: usize, r: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (k % n, k / n);
    (y.saturating_sub(r)..=(y + r).min(n - 1))
        .flat_map(move |j| (x.saturating_sub(r)..=(x + r).min(n - 1)).map(move |i| j * n + i))
}

/// The nodes are the pieces of open ground, then the points of the streams, then the ridges.
pub struct Access<'a> {
    l: &'a Land,
    r: &'a super::rules::Access,
    cliff: &'a [bool],
    /// The piece of open ground each cell is in.
    lab: Vec<u32>,
    pieces: usize,
    /// The node of the first point of each line.
    first: Vec<usize>,
    reached: Vec<bool>,
    /// Whether one goes on along the bed from a stream point to the next.
    pass: Vec<bool>,
    /// The stream points of each piece, the pieces of each stream point, and the points by cell.
    points: Vec<Vec<u32>>,
    touch: Vec<Vec<u32>>,
    by_cell: HashMap<usize, Vec<u32>>,
    /// The ways out of a node besides these: climbing ways, ridges, canyons.
    more: HashMap<u32, Vec<u32>>,
}

impl<'a> Access<'a> {
    /// `cliff`: the cliff cells; `inside`: the map without its edge tiles; `shut`: the stretches
    /// of the lines no boat runs (line, first point, last point).
    pub fn new(
        l: &'a Land,
        rules: &'a super::rules::Rules,
        cliff: &'a [bool],
        inside: &dyn Fn(usize) -> bool,
        shut: &[(usize, usize, usize)],
    ) -> Access<'a> {
        let n = l.side;
        let (steep, drop_m) = (rules.canyon.max_bed_slope, rules.canyon.downclimb_m);
        let stream = |k: usize| matches!(l.water[k], STREAM | RIVER | SEASONAL);
        // no bank under a cliff: that bank, and the water beside it, are no ground to walk on
        let bank: Vec<bool> = (0..n * n)
            .map(|k| {
                l.water[k] == DRY
                    && !cliff[k]
                    && round(n, k, 1).any(stream)
                    && round(n, k, 1).any(|q| cliff[q])
            })
            .collect();
        let open: Vec<bool> = (0..n * n)
            .map(|k| {
                inside(k)
                    && !cliff[k]
                    && !bank[k]
                    && !(stream(k) && round(n, k, 1).any(|q| bank[q]))
            })
            .collect();
        drop(bank);
        let mut lab = vec![NONE; n * n];
        let mut size: Vec<usize> = Vec::new();
        for s in 0..n * n {
            if !open[s] || lab[s] != NONE {
                continue;
            }
            let id = size.len() as u32;
            lab[s] = id;
            let (mut stack, mut c) = (vec![s], 0);
            while let Some(k) = stack.pop() {
                c += 1;
                for q in round(n, k, 1) {
                    // (not through the corner between two closed cells)
                    if open[q]
                        && lab[q] == NONE
                        && (open[k / n * n + q % n] || open[q / n * n + k % n])
                    {
                        lab[q] = id;
                        stack.push(q);
                    }
                }
            }
            size.push(c);
        }
        let pieces = size.len();
        let c = |v: f64| ((v.max(0.0) / CELL_KM) as usize).min(n - 1);
        let mut a = Access {
            l,
            r: &rules.access,
            cliff,
            lab,
            pieces,
            first: Vec::with_capacity(l.lines.len()),
            reached: Vec::new(),
            pass: Vec::new(),
            points: vec![Vec::new(); pieces],
            touch: Vec::new(),
            by_cell: HashMap::new(),
            more: HashMap::new(),
        };
        for pts in &l.lines {
            a.first.push(pieces + a.pass.len());
            for (i, p) in pts.iter().enumerate() {
                let node = (pieces + a.pass.len()) as u32;
                let k = l.k(c(p.x), c(p.y));
                a.by_cell.entry(k).or_default().push(node);
                let mut v: Vec<u32> = round(n, k, 1)
                    .filter(|&q| {
                        a.lab[q] != NONE
                            && (f64::from(l.e[q]) - p.z).abs() * 1000.0 <= rules.access.bank_m
                    })
                    .map(|q| a.lab[q])
                    .collect();
                v.sort_unstable();
                v.dedup();
                for &q in &v {
                    a.points[q as usize].push(node);
                }
                a.touch.push(v);
                a.pass.push(pts.get(i + 1).is_some_and(|q| {
                    let (fall, run) = (p.z - q.z, (q.x - p.x).hypot(q.y - p.y));
                    fall * 1000.0 <= drop_m || fall <= steep * run
                }));
            }
        }
        for f in l.falls.iter().filter(|f| f.h > drop_m) {
            for q in round(n, l.k(c(f.lip.0), c(f.lip.1)), 2) {
                for &node in a.by_cell.get(&q).into_iter().flatten() {
                    let li = a.first.partition_point(|&s| s <= node as usize) - 1;
                    let p = &l.lines[li][node as usize - a.first[li]];
                    if (p.x - f.lip.0).hypot(p.y - f.lip.1) < 0.04 {
                        a.pass[node as usize - pieces] = false;
                    }
                }
            }
        }
        for &(li, p, q) in shut {
            for i in p..q {
                a.pass[a.first[li] - pieces + i] = false;
            }
        }
        a.reached = vec![false; pieces + a.pass.len()];
        if let Some(s) = (0..pieces).max_by_key(|&i| (size[i], usize::MAX - i)) {
            a.spread(vec![s as u32]);
        }
        a
    }

    fn cell(&self, x: f64, y: f64) -> usize {
        let c = |v: f64| ((v.max(0.0) / CELL_KM) as usize).min(self.l.side - 1);
        self.l.k(c(x), c(y))
    }

    fn height(&self, k: usize) -> f64 {
        f64::from(self.l.e[k]) * 1000.0
    }

    /// The pieces and the stream points within `r` cells of a cell, none more than `dz` m above or
    /// below it.
    fn at(&self, k: usize, r: usize, dz: f64) -> Vec<u32> {
        let z = self.height(k);
        let mut v = Vec::new();
        for q in round(self.l.side, k, r).filter(|&q| (self.height(q) - z).abs() <= dz) {
            if self.lab[q] != NONE {
                v.push(self.lab[q]);
            }
            v.extend(self.by_cell.get(&q).into_iter().flatten());
        }
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Where one gets from a node.
    fn next(&self, a: u32) -> Vec<u32> {
        let (i, p0) = (a as usize, self.pieces);
        let mut next: Vec<u32> = self.more.get(&a).cloned().unwrap_or_default();
        if i < p0 {
            next.extend(&self.points[i]);
        } else if i - p0 < self.touch.len() {
            next.extend(&self.touch[i - p0]);
            if self.pass[i - p0] {
                next.push(a + 1);
            }
            if i > p0 && self.pass[i - p0 - 1] {
                next.push(a - 1);
            }
        }
        next
    }

    /// Reaches these nodes, and goes as far as one can from them.
    fn spread(&mut self, mut stack: Vec<u32>) {
        while let Some(a) = stack.pop() {
            if !std::mem::replace(&mut self.reached[a as usize], true) {
                let next = self.next(a);
                stack.extend(next.into_iter().filter(|&q| !self.reached[q as usize]));
            }
        }
    }

    /// One gets from any of `a` to all of `b`.
    fn join(&mut self, a: &[u32], b: &[u32]) {
        for &f in a {
            self.more.entry(f).or_default().extend(b);
        }
        if a.iter().any(|&f| self.reached[f as usize]) {
            self.spread(b.to_vec());
        }
    }

    /// A climbing way joins its foot and its top, both ways. Its ends are nodes too: one may be on
    /// bare cliff, as the top of a needle.
    pub fn way(&mut self, foot: usize, top: usize) {
        let ends = [foot, top].map(|k| {
            let near = self.at(k, 1, STEP);
            let node = self.reached.len() as u32;
            self.reached.push(false);
            self.by_cell.entry(k).or_default().push(node);
            self.join(&near, &[node]);
            self.join(&[node], &near);
            node
        });
        self.join(&ends[..1], &ends[1..]);
        self.join(&ends[1..], &ends[..1]);
    }

    /// What is reached so far, by node.
    pub fn so_far(&self) -> Vec<bool> {
        self.reached.clone()
    }

    /// Whether a way is met at its top only: one gets there, and not to its foot, by what was
    /// reached `before` the ways.
    pub fn from_top(&self, before: &[bool], foot: usize, top: usize) -> bool {
        let on = |k: usize| {
            let near = self.at(k, 1, STEP);
            near.iter().any(|&q| before.get(q as usize) == Some(&true))
        };
        !on(foot) && on(top)
    }

    /// A ridge is followed along its crest (Ridge mode): its two ends, 60 m round, and the ground
    /// under its crest are joined. Gives its node.
    pub fn ridge(&mut self, ends: [usize; 2], crest: &[usize]) -> u32 {
        let node = self.reached.len() as u32;
        self.reached.push(false);
        let mut v: Vec<u32> = (crest.iter().map(|&k| self.lab[k]))
            .filter(|&c| c != NONE)
            .chain(ends.into_iter().flat_map(|e| self.at(e, 3, 2.0 * STEP)))
            .collect();
        v.sort_unstable();
        v.dedup();
        self.join(&v, &[node]);
        self.join(&[node], &v);
        node
    }

    pub fn is(&self, node: u32) -> bool {
        self.reached[node as usize]
    }

    /// Whether one gets near enough to a point to act there: a place in a wall hangs in reach of a
    /// rope from the ground above or below it.
    pub fn near(&self, x: f64, y: f64) -> bool {
        (self.touches(x, y).into_iter()).any(|q| self.is(q))
    }

    /// The pieces and the stream points a place is reached from.
    pub fn touches(&self, x: f64, y: f64) -> Vec<u32> {
        self.around(self.cell(x, y))
    }

    /// Whether one walks to the end of a span at (x, y), `z` m high: open ground that is reached,
    /// within 40 m, as high as a bank.
    pub fn stands(&self, x: f64, y: f64, z: f64) -> bool {
        round(self.l.side, self.cell(x, y), 2).any(|q| {
            let lab = self.lab[q];
            lab != NONE && self.is(lab) && (self.height(q) - z).abs() <= self.r.bank_m
        })
    }

    fn around(&self, k: usize) -> Vec<u32> {
        let r = (self.r.near_m / 1000.0 / CELL_KM).round() as usize;
        self.at(k, r, self.r.near_up_m)
    }

    /// Whether any of the points of a line of the map is reached.
    pub fn along(&self, line: &[[f32; 2]]) -> bool {
        line.iter().any(|q| {
            (self
                .at(self.cell(f64::from(q[0]), f64::from(q[1])), 1, 12.0)
                .into_iter())
            .any(|q| self.is(q))
        })
    }

    /// The ways to add for the places out of reach, each given by its nodes and its cell; none
    /// higher than `most` m. First those of `lines` that lead there, the fewest, then the lowest;
    /// for the places they do not lead to, the shortest line over the closed ground.
    pub fn open(&mut self, lines: &[Line], places: &[(Vec<u32>, usize)], most: f64) -> Vec<Line> {
        // the lines that leave each piece
        let mut out: HashMap<u32, Vec<(u32, u32)>> = HashMap::new();
        for (i, w) in lines.iter().enumerate().filter(|(_, w)| w.height <= most) {
            let (a, b) = (self.at(w.foot, 1, STEP), self.at(w.top, 1, STEP));
            for &x in &a {
                for &y in b.iter().filter(|&&y| y != x) {
                    out.entry(x).or_default().push((y, i as u32));
                    out.entry(y).or_default().push((x, i as u32));
                }
            }
        }
        let mut cost: Vec<u64> = (self.reached.iter())
            .map(|&r| if r { 0 } else { u64::MAX })
            .collect();
        let mut from: HashMap<u32, (u32, Option<u32>)> = HashMap::new();
        let mut heap: BinaryHeap<Reverse<(u64, u32)>> = (0..cost.len() as u32)
            .filter(|i| self.is(*i) && out.contains_key(i))
            .map(|i| Reverse((0, i)))
            .collect();
        while let Some(Reverse((c, a))) = heap.pop() {
            if c > cost[a as usize] {
                continue;
            }
            let free = self.next(a).into_iter().map(|q| (q, None));
            let by = (out.get(&a).into_iter().flatten()).map(|&(q, i)| (q, Some(i)));
            for (q, i) in free.chain(by) {
                // (one way more counts for more than any height)
                let t = c + i.map_or(0, |i| 100_000 + lines[i as usize].height as u64);
                if t < cost[q as usize] {
                    cost[q as usize] = t;
                    from.insert(q, (a, i));
                    heap.push(Reverse((t, q)));
                }
            }
        }
        let mut chosen: Vec<usize> = Vec::new();
        for (nodes, _) in places {
            let best = nodes.iter().copied().min_by_key(|&q| (cost[q as usize], q));
            let Some(mut at) = best.filter(|&q| cost[q as usize] < u64::MAX) else {
                continue;
            };
            while let Some(&(a, i)) = from.get(&at) {
                chosen.extend(i.map(|i| i as usize));
                at = a;
            }
        }
        chosen.sort_unstable();
        chosen.dedup();
        let mut added: Vec<Line> = chosen.into_iter().map(|i| lines[i].clone()).collect();
        for w in &added {
            self.way(w.foot, w.top);
        }
        for (nodes, k) in places {
            let mut near = self.around(*k).into_iter().chain(nodes.iter().copied());
            if !near.any(|q| self.is(q))
                && let Some(w) = self.cross(&[*k], most)
            {
                self.way(w.foot, w.top);
                added.extend(self.worth(w));
            }
        }
        added
    }

    /// A line that needs no rope is no climbing way.
    fn worth(&self, w: Line) -> Option<Line> {
        (w.height >= self.r.scramble_m).then_some(w)
    }

    /// The shortest line over closed ground, out of the water, between any of `cells` and ground
    /// that is reached, up to `most` m high. Heights count double, so a low side is preferred.
    fn cross(&self, cells: &[usize], most: f64) -> Option<Line> {
        let n = self.l.side;
        // (as far as a line of that height goes on ground of 45 degrees)
        let limit = 3.0 * most + 200.0;
        let mut cost: HashMap<usize, (u32, usize)> = cells.iter().map(|&k| (k, (0, k))).collect();
        let mut heap: BinaryHeap<_> = cells.iter().map(|&k| Reverse((0u32, k))).collect();
        while let Some(Reverse((c, k))) = heap.pop() {
            if c > cost[&k].0 {
                continue;
            }
            if c > 0 && self.lab[k] != NONE && self.is(self.lab[k]) {
                let mut path = vec![k];
                let mut at = k;
                while cost[&at].1 != at {
                    at = cost[&at].1;
                    path.push(at);
                }
                if self.height(k) > self.height(at) {
                    path.reverse();
                }
                let (foot, top) = (path[0], path[path.len() - 1]);
                let height = self.height(top) - self.height(foot);
                if height > most {
                    return None;
                }
                let steep = path.iter().filter(|&&q| self.cliff[q]).count() as f64
                    / (path.len() - 1).max(1) as f64;
                return Some(Line {
                    foot,
                    top,
                    height,
                    steep: steep.min(1.0),
                    cells: path,
                });
            }
            for q in round(n, k, 1).filter(|&q| q != k && self.l.water[q] == DRY) {
                let far = if q % n == k % n || q / n == k / n {
                    20.0
                } else {
                    28.0
                };
                let t = c + (far + 2.0 * (self.height(q) - self.height(k)).abs()) as u32;
                if f64::from(t) <= limit && cost.get(&q).is_none_or(|v| t < v.0) {
                    cost.insert(q, (t, k));
                    heap.push(Reverse((t, q)));
                }
            }
        }
        None
    }

    /// The ways added for each canyon so that it is entered near its head and left at its foot:
    /// down its side to its head, and out again at its foot where the water does not lead to open
    /// ground. None for a canyon no way of `rope_m` opens: it is not played.
    pub fn canyons(&mut self, cs: &[Canyon]) -> Vec<Option<Vec<Line>>> {
        let l = self.l;
        let mut all = Vec::with_capacity(cs.len());
        for c in cs {
            // its points, head first, how far each is from the head, m, and their nodes
            let pts: Vec<(usize, usize)> = (c.spans.iter())
                .flat_map(|&(li, p, q)| (p..=q).map(move |i| (li, i)))
                .collect();
            let at = |j: usize| &l.lines[pts[j].0][pts[j].1];
            let mut far = vec![0.0; pts.len()];
            for j in 1..pts.len() {
                far[j] = far[j - 1] + 1000.0 * (at(j).x - at(j - 1).x).hypot(at(j).y - at(j - 1).y);
            }
            let long = far[pts.len() - 1];
            let nodes: Vec<u32> = (pts.iter())
                .map(|&(li, i)| (self.first[li] + i) as u32)
                .collect();
            let head = |j: &usize| far[*j] <= self.r.canyon_in_m;
            let foot = |j: &usize| long - far[*j] <= self.r.canyon_in_m;
            // the water leads from the foot to open ground, over a last drop or two on the rope
            let (li, z) = pts[pts.len() - 1];
            let below = &l.lines[li][z..];
            let mut down = 0.0;
            let led = (0..below.len()).any(|i| {
                if i > 0 {
                    let (p, q) = (&below[i - 1], &below[i]);
                    down += 1000.0 * (p.x - q.x).hypot(p.y - q.y);
                }
                down <= self.r.canyon_out_m && self.is((self.first[li] + z + i) as u32)
            });
            let side = |a: &Access, end: &dyn Fn(&usize) -> bool, done: bool| {
                if done || (0..pts.len()).filter(end).any(|j| a.is(nodes[j])) {
                    return Some(None);
                }
                let cells: Vec<usize> = (0..pts.len())
                    .filter(end)
                    .map(|j| a.cell(at(j).x, at(j).y))
                    .collect();
                a.cross(&cells, a.r.rope_m).map(Some)
            };
            let ways = match (side(self, &head, false), side(self, &foot, led)) {
                (Some(a), Some(b)) => a.into_iter().chain(b).collect::<Vec<Line>>(),
                _ => {
                    all.push(None);
                    continue;
                }
            };
            for w in &ways {
                self.way(w.foot, w.top);
            }
            for q in nodes.windows(2) {
                self.join(&q[..1], &q[1..]);
            }
            all.push(Some(
                ways.into_iter().filter_map(|w| self.worth(w)).collect(),
            ));
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::rivers::RPoint;

    /// Flat ground at 100 m, a plateau 60 m higher beyond x = 60 cells, behind a wall of two cells,
    /// ringed by it on every side; and what the rules need.
    fn plateau() -> (Land, super::super::rules::Rules) {
        let up = |i: f64, j: f64| (60.0..100.0).contains(&i) && (20.0..60.0).contains(&j);
        let l = Land::test(120, |x, y| {
            if up(x / CELL_KM - 0.5, y / CELL_KM - 0.5) {
                0.16
            } else {
                0.1
            }
        });
        (l, super::super::rules::load().unwrap())
    }
    /// The cells of the plateau's rim, on its inner side.
    fn rim(k: usize) -> bool {
        let (i, j) = (k % 120, k / 120);
        (60..100).contains(&i)
            && (20..60).contains(&j)
            && (i.min(159 - i) < 62 || j.min(79 - j) < 22)
    }

    #[test]
    fn a_ringed_plateau_gets_one_way() {
        let (l, r) = plateau();
        let cliff: Vec<bool> = (0..120 * 120).map(rim).collect();
        let mut a = Access::new(&l, &r, &cliff, &|_| true, &[]);
        let (x, y) = l.pos(40 * 120 + 80);
        assert!(a.near(0.5, 0.5) && !a.near(x, y));
        // two places up there: one way opens both
        let k = |x: f64, y: f64| a.cell(x, y);
        let places = [
            (a.touches(x, y), k(x, y)),
            (a.touches(x + 0.1, y), k(x + 0.1, y)),
        ];
        let ways = a.open(&[], &places, 200.0);
        assert_eq!(ways.len(), 1);
        assert!((ways[0].height - 60.0).abs() < 1.0, "{}", ways[0].height);
        assert!(l.e[ways[0].foot] < l.e[ways[0].top]);
        assert!(a.near(x, y) && a.near(x + 0.1, y));
        // it is met at its foot; the other way round, at its top
        let before = Access::new(&l, &r, &cliff, &|_| true, &[]).so_far();
        assert!(!a.from_top(&before, ways[0].foot, ways[0].top));
        assert!(a.from_top(&before, ways[0].top, ways[0].foot));
        // too high for the rope: nothing leads there
        let mut b = Access::new(&l, &r, &cliff, &|_| true, &[]);
        assert!(b.open(&[], &places, 40.0).is_empty() && !b.near(x, y));
    }

    #[test]
    fn a_top_of_bare_cliff_is_reached() {
        let (l, r) = plateau();
        // no ground to stand on up there: the top of the way is the place
        let cliff: Vec<bool> = (0..120 * 120)
            .map(|k| (60..100).contains(&(k % 120)) && (20..60).contains(&(k / 120)))
            .collect();
        let mut a = Access::new(&l, &r, &cliff, &|_| true, &[]);
        let k = 40 * 120 + 70;
        let (x, y) = l.pos(k);
        assert!(!a.near(x, y));
        let ways = a.open(&[], &[(a.touches(x, y), k)], 200.0);
        assert_eq!((ways.len(), ways[0].top), (1, k));
        assert!(a.near(x, y));
        // and it is found again without another way
        assert!(a.open(&[], &[(Vec::new(), k)], 200.0).is_empty());
    }

    #[test]
    fn a_canyon_is_entered_from_its_side() {
        // a stream 40 m down between two walls, that starts and ends in the ground
        let (n, r) = (120, super::super::rules::load().unwrap());
        let deep = |j: f64, i: f64| j == 60.0 && (20.0..100.0).contains(&i);
        let mut l = Land::test(n, |x, y| {
            let (i, j) = (x / CELL_KM - 0.5, y / CELL_KM - 0.5);
            if deep(j.round(), i.round()) {
                0.06
            } else {
                0.1
            }
        });
        let bed = |k: usize| k / n == 60 && (20..100).contains(&(k % n));
        for k in (0..n * n).filter(|&k| bed(k)) {
            l.water[k] = STREAM;
        }
        l.lines = vec![
            (20..100)
                .map(|i| RPoint {
                    x: (i as f64 + 0.5) * CELL_KM,
                    y: 60.5 * CELL_KM,
                    z: 0.06,
                    w: 3.0,
                    f: 1.0,
                })
                .collect(),
        ];
        let cliff: Vec<bool> = (0..n * n)
            .map(|k| !bed(k) && round(n, k, 1).any(bed))
            .collect();
        let c = Canyon {
            spans: vec![(0, 5, 70)],
            length_m: 1300.0,
            drop_m: 0.0,
            wall_m: 40.0,
            wall_max_m: 40.0,
            width_m: 3.0,
            water: 2,
            flow: 1.0,
            drops: 0,
            big_drop_m: 0.0,
            exits: 0,
            rock: 0,
            grade: 1,
            cells: Vec::new(),
        };
        let mut a = Access::new(&l, &r, &cliff, &|_| true, &[]);
        let ways = a.canyons(std::slice::from_ref(&c));
        // down to its head; its foot is on the same quiet water, so the same way leads out
        let w = ways[0].as_ref().expect("a canyon with a way in");
        assert!((1..=2).contains(&w.len()), "{} ways", w.len());
        assert!(w.iter().all(|w| (w.height - 40.0).abs() < 1.0));
        assert!(w[0].foot % n <= 25 + 8, "near its head");
        // walls higher than the rope: no canyon to play
        let mut low = r.clone();
        low.access.rope_m = 30.0;
        let mut b = Access::new(&l, &low, &cliff, &|_| true, &[]);
        assert!(b.canyons(&[c])[0].is_none());
    }
}
