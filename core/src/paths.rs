//! Paths worn by walking (design, Movement, Paths; user, 24 Dec, TRANSMISSION 554, 556): none at
//! world creation. A purposeful trip leaves one crossing on each cell it passes, once a game
//! day; crossings add up to four levels, which fade a season at a time once nobody comes. A trip
//! close beside a path counts for that path, so tracks merge instead of running side by side.
//!
//! A cell keeps where the path runs in it and which neighbours it goes on to, so a path is
//! always a continuous line, drawn and walked along the same course.

use crate::mapdraw::Cover;
use crate::walk::{CELL, table};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::Path;

/// Days of a year.
const YEAR: f64 = 365.0;
/// Links followed at most between two points of a trip that merged into a path.
const HOPS: usize = 8;
/// A path shows from this many links on: shorter pieces are not a line yet.
const SHOWN: usize = 3;
/// The eight neighbours of a cell; the opposite of `d` is `d + 4`.
const ROUND: [(i64, i64); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

/// A point in cells from the corner of the map.
type At = [f64; 2];

fn far(p: At, q: At) -> f64 {
    (q[0] - p[0]).hypot(q[1] - p[1])
}

/// What a level of path does (`move/path_levels.csv`).
pub struct Level {
    /// Crossings from which a path has this level.
    pub crossings: u32,
    /// Speed, against the same ground without its slowing.
    pub speed: f64,
    /// Share of the slowing from plants and rough ground that is gone.
    pub eased: f64,
    /// What its fatigue counts for when the way is chosen: under 1, paths draw the walker.
    pub choice: f64,
    /// Share of the speed that is kept at night, at least.
    pub night: f64,
    /// Share of the drift that is left on it.
    pub drift: f64,
}

pub struct Rules {
    pub levels: Vec<Level>,
    /// The highest level each ground takes.
    most: Vec<usize>,
    /// How long a season of neglect lasts under each kind of plants, against a season.
    slow: Vec<f64>,
    season: f64,
    least: f64,
    straight: f64,
    /// A trip this near a path counts for it, cells.
    pub merge: f64,
    /// Snow from which the ground below takes no wear, cm.
    snow: f64,
}

impl Rules {
    /// `get`: a number of `walk_rules.csv`.
    pub fn load(root: &Path, get: &dyn Fn(&str) -> Result<f64, String>) -> Result<Rules, String> {
        let levels = table(root, "move/path_levels.json")?
            .iter()
            .map(|v| {
                let n = |c: &str| v[c].as_f64().ok_or_else(|| format!("path_levels: no {c}"));
                Ok(Level {
                    crossings: n("crossings")? as u32,
                    speed: n("speed")?,
                    eased: n("eased")?,
                    choice: n("choice")?,
                    night: n("night")?,
                    drift: n("drift")?,
                })
            })
            .collect::<Result<_, String>>()?;
        // for each row of a table of the world, the value of the row here that lists it
        let of = |world: &str, own: &str, list: &str, col: &str| -> Result<Vec<f64>, String> {
            let rows = table(root, &format!("move/{own}.json"))?;
            let find = |id: &str| {
                let row = rows.iter().find(|r| {
                    let l = r[list].as_str().unwrap_or("");
                    l.split(';').any(|s| s.trim() == id)
                });
                row.and_then(|r| r[col].as_f64())
                    .ok_or_else(|| format!("{own}.csv: nothing for {id}"))
            };
            (table(root, &format!("world/{world}.json"))?.iter())
                .map(|v| find(v["id"].as_str().unwrap_or("")))
                .collect()
        };
        Ok(Rules {
            levels,
            most: of("ground_types", "path_grounds", "grounds", "highest")?
                .iter()
                .map(|&v| v as usize)
                .collect(),
            slow: of("vegetation_types", "path_regrowth", "plants", "seasons")?,
            season: get("path_season")?,
            least: get("trip_least")?,
            straight: get("trip_straight")?,
            merge: get("path_merge")? / CELL,
            snow: get("snow_free")?,
        })
    }

    /// The highest level a path takes on a ground.
    pub fn most(&self, ground: u8) -> usize {
        self.most[usize::from(ground)]
    }

    /// The level so many crossings make.
    fn level(&self, n: u32) -> usize {
        self.levels.iter().take_while(|l| n >= l.crossings).count()
    }
}

/// The path in one cell.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Node {
    at: At,
    crossings: u32,
    /// Day of the year of the last crossing.
    day: f64,
    /// A bit for each neighbour (`ROUND`) the path goes on to.
    links: u8,
}

/// The paths of a map, by cell. As JSON: `[cell, x, y, crossings, day, links]` a cell.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "Vec<Row>", into = "Vec<Row>")]
pub struct Paths(BTreeMap<usize, Node>);

type Row = (usize, f64, f64, u32, f64, u8);

impl From<Vec<Row>> for Paths {
    fn from(v: Vec<Row>) -> Paths {
        let node = |(k, x, y, crossings, day, links)| {
            let at = [x, y];
            (
                k,
                Node {
                    at,
                    crossings,
                    day,
                    links,
                },
            )
        };
        Paths(v.into_iter().map(node).collect())
    }
}

impl From<Paths> for Vec<Row> {
    fn from(p: Paths) -> Vec<Row> {
        let r = |v: f64| (v * 1000.0).round() / 1000.0;
        p.0.into_iter()
            .map(|(k, n)| (k, r(n.at[0]), r(n.at[1]), n.crossings, n.day, n.links))
            .collect()
    }
}

/// Why a trip left no wear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Why {
    /// Too short, or too winding, to be going somewhere.
    Short,
    Winding,
    /// Only rock, snow or water, or walked already today.
    Ground,
}

/// A stretch of path of one level, to draw: km from the world's corner.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub level: usize,
    /// How much of the season before the next level is lost has gone, 0 to 1.
    pub pale: f64,
    pub points: Vec<[f64; 2]>,
}

impl Line {
    /// The parts of it where `keep` holds, each up to the first point past it.
    pub fn parts(&self, keep: &dyn Fn(&[f64; 2]) -> bool) -> Vec<Line> {
        let p = &self.points;
        let on =
            |i: usize| keep(&p[i]) || (i > 0 && keep(&p[i - 1])) || p.get(i + 1).is_some_and(keep);
        let mut out = Vec::new();
        let mut i = 0;
        while i < p.len() {
            let end = (i..p.len()).find(|&k| !on(k)).unwrap_or(p.len());
            if end > i + 1 {
                out.push(Line {
                    points: p[i..end].to_vec(),
                    ..*self
                });
            }
            i = end + 1;
        }
        out
    }
}

/// The paths as the walker meets them on a day.
#[derive(Default)]
pub struct Trod {
    /// Level of each cell, or empty when there is no path at all.
    pub level: Vec<u8>,
    nodes: HashMap<usize, Node>,
    n: usize,
}

fn cell(p: At, n: usize) -> usize {
    let c = |v: f64| v.floor().clamp(0.0, n as f64 - 1.0) as usize;
    c(p[1]) * n + c(p[0])
}

/// The neighbour of a cell in a direction, on a map of `n` cells a side.
fn beside(k: usize, d: usize, n: usize) -> Option<usize> {
    let (i, j) = ((k % n) as i64 + ROUND[d].0, (k / n) as i64 + ROUND[d].1);
    let on = |v: i64| v >= 0 && v < n as i64;
    (on(i) && on(j)).then(|| j as usize * n + i as usize)
}

fn towards(a: usize, b: usize, n: usize) -> Option<usize> {
    (0..8).find(|&d| beside(a, d, n) == Some(b))
}

/// The cells a line passes, each with the middle of its stretch there.
fn cells(line: &[At], n: usize) -> Vec<(usize, At)> {
    let mut out: Vec<(usize, At)> = Vec::new();
    let mut run: Vec<At> = Vec::new();
    let mut now = usize::MAX;
    let mut put = |k: usize, run: &mut Vec<At>| {
        if !run.is_empty() {
            out.push((k, run[run.len() / 2]));
            run.clear();
        }
    };
    let steps = |p: At, q: At| (far(p, q) * 10.0).ceil().max(1.0) as usize;
    let first = line.first().map(|&p| (p, p)).into_iter();
    for (p, q) in first.chain(line.windows(2).map(|w| (w[0], w[1]))) {
        let s = steps(p, q);
        for i in 1..=s {
            let t = i as f64 / s as f64;
            let at = [0, 1].map(|c| p[c] + (q[c] - p[c]) * t);
            let k = cell(at, n);
            if k != now {
                put(now, &mut run);
                now = k;
            }
            run.push(at);
        }
    }
    put(now, &mut run);
    out
}

impl Paths {
    /// Takes out the cells of the square of `m` cells a side whose corner is at (`i0`, `j0`) of
    /// these, `n` a side; numbered from that corner, as a map of its own.
    pub fn cut(&mut self, n: usize, (i0, j0): (usize, usize), m: usize) -> Paths {
        let on = |k: usize| {
            let (i, j) = (k % n, k / n);
            (i >= i0 && j >= j0 && i < i0 + m && j < j0 + m).then(|| (j - j0) * m + i - i0)
        };
        let (mut all, mut own) = (BTreeMap::new(), BTreeMap::new());
        for (k, mut v) in std::mem::take(&mut self.0) {
            match on(k) {
                Some(q) => {
                    v.at = [v.at[0] - i0 as f64, v.at[1] - j0 as f64];
                    own.insert(q, v);
                }
                None => {
                    all.insert(k, v);
                }
            }
        }
        self.0 = all;
        Paths(own)
    }

    /// Puts back what `cut` gave, as it is now. (The links between the two sides were left as
    /// they were on each.)
    pub fn put(&mut self, n: usize, (i0, j0): (usize, usize), m: usize, own: Paths) {
        for (k, mut v) in own.0 {
            v.at = [v.at[0] + i0 as f64, v.at[1] + j0 as f64];
            self.0.insert((k / m + j0) * n + k % m + i0, v);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The level of a cell on a day, how near it is to losing one, and whether the path is gone.
    fn today(r: &Rules, cv: &Cover, k: usize, v: &Node, day: f64) -> (usize, f64, bool) {
        let age = (day.round() - v.day).rem_euclid(YEAR);
        let left = (age - r.season) / (r.season * r.slow[usize::from(cv.v[k])]);
        let lost = left.max(0.0).floor() as usize;
        let most = r.level(v.crossings).min(r.most[usize::from(cv.g[k])]);
        let pale = left.max(0.0).fract();
        (most.saturating_sub(lost), pale, lost > 0 && lost >= most)
    }

    /// A trip walked on a day leaves its crossing on the cells it passes; says how many took it.
    /// `line`: cells from the corner; `shut`: the cells nobody walks on; `snow`: cm, that day.
    pub fn walked(
        &mut self,
        r: &Rules,
        cv: &Cover,
        shut: &dyn Fn(usize) -> bool,
        snow: &[f32],
        line: &[At],
        day: f64,
    ) -> Result<usize, Why> {
        let n = cv.n;
        let (Some(&a), Some(&b)) = (line.first(), line.last()) else {
            return Err(Why::Short);
        };
        let long: f64 = line.windows(2).map(|w| far(w[0], w[1])).sum();
        if long * CELL < r.least {
            return Err(Why::Short);
        }
        if far(a, b) * CELL < r.least || far(a, b) < r.straight * long {
            return Err(Why::Winding);
        }
        let day = day.round();
        // (what has grown over is no path to merge into any more)
        self.0.retain(|&k, v| !Paths::today(r, cv, k, v, day).2);
        let old = &self.0;
        let open = |p: At, q: At| cells(&[p, q], n).iter().all(|c| !shut(c.0));
        let reach = r.merge.ceil() as i64;
        // the cell a point counts for: that of the nearest path there was, else its own
        let own = |&(k, p): &(usize, At)| {
            let mut best = (r.merge, k, p, false);
            for (dj, di) in (-reach..=reach).flat_map(|j| (-reach..=reach).map(move |i| (j, i))) {
                let (i, j) = ((k % n) as i64 + di, (k / n) as i64 + dj);
                if i < 0 || j < 0 || i >= n as i64 || j >= n as i64 {
                    continue;
                }
                let q = j as usize * n + i as usize;
                if let Some(v) = old.get(&q) {
                    let d = far(p, v.at);
                    if d < best.0 && open(p, v.at) {
                        best = (d, q, v.at, true);
                    }
                }
            }
            (best.1, best.2, best.3)
        };
        // the cells of the trip in order, without a gap
        let mut way: Vec<(usize, At)> = Vec::new();
        let mut merged = false;
        for c in &cells(line, n) {
            let (k, p, on) = own(c);
            let Some(&(last, from)) = way.last() else {
                way.push((k, p));
                merged = on;
                continue;
            };
            if k == last {
                continue;
            }
            let along = if merged && on {
                follow(old, last, k, n)
            } else {
                None
            };
            match along {
                Some(v) => way.extend(v.into_iter().map(|q| (q, old[&q].at))),
                None if towards(last, k, n).is_some() => way.push((k, p)),
                None => {
                    let fill = cells(&[from, p], n);
                    way.extend(fill.into_iter().filter(|q| q.0 != last && q.0 != k));
                    way.push((k, p));
                }
            }
            merged = on;
        }
        let takes = |k: usize| {
            let still = matches!(cv.w[k], 3 | 4 | 6 | 7);
            let bare = f64::from(snow[k]) < r.snow;
            !shut(k) && !still && bare && r.most[usize::from(cv.g[k])] > 0
        };
        let (mut seen, mut count, mut last) = (HashSet::new(), 0, None);
        for (k, p) in way {
            if !takes(k) {
                last = None;
                continue;
            }
            if seen.insert(k) {
                let before = self.0.get(&k).copied();
                let mut v = before.unwrap_or(Node {
                    at: p,
                    crossings: 0,
                    day: -1.0,
                    links: 0,
                });
                if v.day != day {
                    let left = before.map_or(0, |v| {
                        let l = Paths::today(r, cv, k, &v, day).0;
                        if l < r.level(v.crossings).min(r.most[usize::from(cv.g[k])]) {
                            r.levels[l - 1].crossings
                        } else {
                            v.crossings
                        }
                    });
                    v.crossings = left + 1;
                    v.day = day;
                    count += 1;
                }
                self.0.insert(k, v);
            }
            if let Some(q) = last
                && let Some(d) = towards(q, k, n)
            {
                for (c, d) in [(q, d), (k, (d + 4) % 8)] {
                    if let Some(v) = self.0.get_mut(&c) {
                        v.links |= 1 << d;
                    }
                }
            }
            last = Some(k);
        }
        if count == 0 {
            Err(Why::Ground)
        } else {
            Ok(count)
        }
    }

    /// The paths as a walker meets them on a day.
    pub fn trod(&self, r: &Rules, cv: &Cover, day: f64) -> Trod {
        if self.0.is_empty() {
            return Trod::default();
        }
        let mut t = Trod {
            level: vec![0; cv.n * cv.n],
            nodes: HashMap::new(),
            n: cv.n,
        };
        for (&k, v) in self.0.iter().filter(|(k, _)| **k < cv.n * cv.n) {
            let l = Paths::today(r, cv, k, v, day).0;
            if l > 0 {
                t.level[k] = l as u8;
                t.nodes.insert(k, *v);
            }
        }
        t
    }

    /// The lines to draw on a day: runs of one level, from one end or fork to the next.
    pub fn lines(&self, r: &Rules, cv: &Cover, day: f64) -> Vec<Line> {
        let n = cv.n;
        let now: BTreeMap<usize, (usize, f64)> = self
            .0
            .iter()
            .filter(|(k, _)| **k < n * n)
            .map(|(&k, v)| (k, Paths::today(r, cv, k, v, day)))
            .filter(|(_, t)| t.0 > 0)
            .map(|(k, t)| (k, (t.0, t.1)))
            .collect();
        let next = |k: usize| {
            let links = self.0[&k].links;
            (0..8usize)
                .filter(move |d| links >> d & 1 == 1)
                .filter_map(move |d| beside(k, d, n))
                .filter(|q| now.contains_key(q))
                .collect::<Vec<_>>()
        };
        // the pieces of path that are long enough to be a line
        let mut piece: HashMap<usize, usize> = HashMap::new();
        let mut size: Vec<usize> = Vec::new();
        for &k in now.keys() {
            if piece.contains_key(&k) {
                continue;
            }
            let (mut todo, mut links) = (vec![k], 0);
            piece.insert(k, size.len());
            while let Some(a) = todo.pop() {
                for b in next(a) {
                    links += 1;
                    piece.entry(b).or_insert_with(|| {
                        todo.push(b);
                        size.len()
                    });
                }
            }
            size.push(links / 2);
        }
        let level = |a: usize, b: usize| now[&a].0.min(now[&b].0);
        let mut done: HashSet<(usize, usize)> = HashSet::new();
        let mut out = Vec::new();
        // from the ends and forks first, then the rings that have none
        let plain = |k: usize| {
            let v = next(k);
            v.len() == 2 && level(k, v[0]) == level(k, v[1])
        };
        let order = (now.keys().copied().filter(|&k| !plain(k)))
            .chain(now.keys().copied().filter(|&k| plain(k)));
        for k in order.collect::<Vec<_>>() {
            if size[piece[&k]] < SHOWN {
                continue;
            }
            for b in next(k) {
                if done.contains(&(k, b)) {
                    continue;
                }
                let l = level(k, b);
                let mut run = vec![k, b];
                done.extend([(k, b), (b, k)]);
                while let (a, e) = (run[run.len() - 2], run[run.len() - 1])
                    && plain(e)
                    && let Some(q) = next(e).into_iter().find(|&q| q != a)
                    && !done.contains(&(e, q))
                {
                    done.extend([(e, q), (q, e)]);
                    run.push(q);
                }
                let pale = run.iter().map(|k| now[k].1).sum::<f64>() / run.len() as f64;
                let at = run.iter().map(|k| self.0[k].at).collect();
                let km = |v: f64, o: f64| ((o + v * CELL / 1000.0) * 1e5).round() / 1e5;
                out.push(Line {
                    level: l,
                    pale: (pale * 100.0).round() / 100.0,
                    points: round_off(at)
                        .iter()
                        .map(|p| [km(p[0], cv.x0), km(p[1], cv.y0)])
                        .collect(),
                });
            }
        }
        out
    }
}

/// The cells from one to another along a path, if it leads there in a few steps.
fn follow(old: &BTreeMap<usize, Node>, a: usize, b: usize, n: usize) -> Option<Vec<usize>> {
    let mut from = HashMap::from([(a, a)]);
    let mut todo = VecDeque::from([(a, 0)]);
    while let Some((k, far)) = todo.pop_front() {
        if k == b {
            let mut out = vec![b];
            while from[&out[out.len() - 1]] != a {
                out.push(from[&out[out.len() - 1]]);
            }
            out.reverse();
            return Some(out);
        }
        if far == HOPS {
            continue;
        }
        let links = old.get(&k).map_or(0, |v| v.links);
        for d in (0..8).filter(|d| links >> d & 1 == 1) {
            if let Some(q) = beside(k, d, n).filter(|q| old.contains_key(q))
                && !from.contains_key(&q)
            {
                from.insert(q, k);
                todo.push_back((q, far + 1));
            }
        }
    }
    None
}

/// The corners of a line rounded, its ends kept.
fn round_off(mut p: Vec<At>) -> Vec<At> {
    for _ in 0..2 {
        if p.len() < 3 {
            return p;
        }
        let mut q = vec![p[0]];
        for (i, w) in p.windows(2).enumerate() {
            let on = |t: f64| [0, 1].map(|c| w[0][c] + (w[1][c] - w[0][c]) * t);
            if i > 0 {
                q.push(on(0.25));
            }
            if i + 2 < p.len() {
                q.push(on(0.75));
            }
        }
        q.push(p[p.len() - 1]);
        p = q;
    }
    p
}

impl Trod {
    /// Lays lines (cells from the corner) over these as paths of the first level, on the ground
    /// that takes a path and has none (`most`: the highest level of a cell).
    pub fn lay(&mut self, n: usize, lines: &[Vec<At>], most: &dyn Fn(usize) -> usize) {
        if lines.is_empty() {
            return;
        }
        if self.level.is_empty() {
            (self.level, self.n) = (vec![0; n * n], n);
        }
        for line in lines {
            let mut last = None;
            for (k, at) in cells(line, n) {
                if most(k) == 0 {
                    last = None;
                    continue;
                }
                if self.level[k] == 0 {
                    self.level[k] = 1;
                    let (crossings, day, links) = (0, 0.0, 0);
                    self.nodes.insert(
                        k,
                        Node {
                            at,
                            crossings,
                            day,
                            links,
                        },
                    );
                }
                if let Some(q) = last
                    && let Some(d) = towards(q, k, n)
                {
                    for (c, d) in [(q, d), (k, (d + 4) % 8)] {
                        if let Some(v) = self.nodes.get_mut(&c) {
                            v.links |= 1 << d;
                        }
                    }
                }
                last = Some(k);
            }
        }
    }

    /// The level of a cell, 0 without a path.
    pub fn at(&self, k: usize) -> usize {
        self.level.get(k).map_or(0, |&l| usize::from(l))
    }

    /// Whether a path runs within so many cells of a straight line.
    pub fn near(&self, a: At, b: At, reach: f64) -> bool {
        let r = reach.ceil() as i64;
        !self.nodes.is_empty()
            && cells(&[a, b], self.n).iter().any(|&(k, _)| {
                (-r..=r).any(|dj| {
                    (-r..=r).any(|di| {
                        let (i, j) = ((k % self.n) as i64 + di, (k / self.n) as i64 + dj);
                        let on = |v: i64| v >= 0 && v < self.n as i64;
                        on(i) && on(j) && self.at(j as usize * self.n + i as usize) > 0
                    })
                })
            })
    }

    /// The place on a path beside `p`, for a walker who goes about the same way as it does
    /// (`dir`): what makes the line walked and the line drawn one.
    pub fn onto(&self, p: At, dir: At) -> Option<At> {
        /// How far from the path, cells, and how nearly along it (cosine).
        const REACH: f64 = 0.75;
        const ALONG: f64 = 0.7;
        if self.nodes.is_empty() {
            return None;
        }
        let k = cell(p, self.n);
        let long = dir[0].hypot(dir[1]).max(1e-9);
        let mut best = (REACH, None);
        for a in std::iter::once(Some(k))
            .chain((0..8).map(|d| beside(k, d, self.n)))
            .flatten()
        {
            let Some(v) = self.nodes.get(&a) else {
                continue;
            };
            for d in (0..8).filter(|d| v.links >> d & 1 == 1) {
                let Some(w) = beside(a, d, self.n).and_then(|b| self.nodes.get(&b)) else {
                    continue;
                };
                let s = [w.at[0] - v.at[0], w.at[1] - v.at[1]];
                let l2 = s[0] * s[0] + s[1] * s[1];
                if l2 < 1e-9 || (s[0] * dir[0] + s[1] * dir[1]).abs() < ALONG * l2.sqrt() * long {
                    continue;
                }
                let t = ((p[0] - v.at[0]) * s[0] + (p[1] - v.at[1]) * s[1]) / l2;
                let q = [0, 1].map(|c| v.at[c] + s[c] * t.clamp(0.0, 1.0));
                if far(p, q) < best.0 {
                    best = (far(p, q), Some(q));
                }
            }
        }
        best.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::walk::tests::{N, land, plain, rules};
    use crate::walk::{Ask, way};
    use crate::worldgen::cover;

    fn straight(from: At, to: At) -> Vec<At> {
        let on = |t: f64| [0, 1].map(|c| from[c] + (to[c] - from[c]) * t);
        (0..=50).map(|i| on(f64::from(i) / 50.0)).collect()
    }
    fn walk(p: &mut Paths, cv: &Cover, line: &[At], day: f64) -> Result<usize, Why> {
        p.walked(
            &rules().paths,
            cv,
            &|k| cv.w[k] == 3,
            &vec![0.0; N * N],
            line,
            day,
        )
    }
    fn levels(p: &Paths, cv: &Cover, day: f64) -> Vec<usize> {
        let l = p.lines(&rules().paths, cv, day);
        l.iter().map(|l| l.level).collect()
    }

    /// An animal trail laid over the paths: a faint path where the ground takes one, and never
    /// less than the path there is.
    #[test]
    fn a_trail_laid_over_the_paths() {
        let mut t = Trod::default();
        let line = vec![[2.5, 5.5], [12.5, 5.5]];
        t.lay(N, std::slice::from_ref(&line), &|k| {
            if k % N == 7 { 0 } else { 4 }
        });
        let row = |t: &Trod| (0..14).map(|i| t.at(5 * N + i)).collect::<Vec<_>>();
        assert_eq!(row(&t), [0, 0, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 0]);
        assert!(t.onto([4.4, 5.4], [1.0, 0.0]).is_some());
        assert!(
            t.onto([7.4, 5.4], [1.0, 0.0])
                .is_none_or(|p| p[0] < 7.0 || p[0] > 8.0)
        );
        t.level[5 * N + 3] = 3;
        t.lay(N, &[line], &|_| 4);
        assert_eq!(row(&t), [0, 0, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0]);
    }

    /// A line cut where a square ends keeps the point past the cut, so the parts still join.
    #[test]
    fn a_line_in_parts() {
        let l = Line {
            level: 2,
            pale: 0.5,
            points: (0..10).map(|i| [f64::from(i), 0.0]).collect(),
        };
        let xs = |keep: &dyn Fn(&[f64; 2]) -> bool| -> Vec<Vec<f64>> {
            let of = |l: &Line| l.points.iter().map(|p| p[0]).collect();
            l.parts(keep).iter().map(of).collect()
        };
        assert_eq!(xs(&|p| p[0] < 2.0), [[0.0, 1.0, 2.0]]);
        assert_eq!(
            xs(&|p| p[0] < 1.0 || p[0] > 7.0),
            [vec![0.0, 1.0], vec![7.0, 8.0, 9.0]]
        );
        assert!(xs(&|_| false).is_empty() && xs(&|_| true)[0].len() == 10);
    }

    #[test]
    fn crossings_make_levels_once_a_day_and_fade_by_seasons() {
        let mut cv = land(|_, _| 500.0);
        cv.v.fill(cover::V_GRASS);
        let line = straight([20.5, 50.5], [70.5, 60.5]);
        let mut p = Paths::default();
        let mut at = Vec::new();
        for day in 1..=60 {
            walk(&mut p, &cv, &line, f64::from(day)).unwrap();
            // the same day again: nothing more
            assert_eq!(walk(&mut p, &cv, &line, f64::from(day)), Err(Why::Ground));
            at.push(levels(&p, &cv, f64::from(day)));
        }
        let of = |n: usize| at[n - 1].clone();
        assert!(of(3).is_empty());
        assert_eq!([of(4), of(9), of(10)], [vec![1], vec![1], vec![2]]);
        assert_eq!(
            [of(24), of(25), of(59), of(60)],
            [vec![2], vec![3], vec![3], vec![4]]
        );
        // one season without a sign, then a level a season
        let on = |days: f64| p.lines(&rules().paths, &cv, 60.0 + days)[0].clone();
        assert_eq!((on(91.0).level, on(91.0).pale), (4, 0.0));
        assert!(on(150.0).level == 4 && on(150.0).pale > 0.5);
        assert_eq!([on(190.0).level, on(280.0).level], [3, 2]);
        // walked again, it goes on from the level it has left
        let mut late = p.clone();
        walk(&mut late, &cv, &line, 250.0).unwrap();
        assert_eq!(levels(&late, &cv, 250.0), [3]);
        assert!(late.0.values().all(|v| v.crossings == 26));
        // faster under a rainforest, slower on the tundra
        let mut other = cv.crop(0, 0, N);
        other.v.fill(cover::V_RAINFOREST);
        assert_eq!(levels(&p, &other, 60.0 + 160.0), [3]);
        other.v.fill(cover::V_TUNDRA);
        assert_eq!(levels(&p, &other, 60.0 + 190.0), [4]);
        // kept and read again, the same
        let text = serde_json::to_string(&p).unwrap();
        let q: Paths = serde_json::from_str(&text).unwrap();
        assert_eq!(text, serde_json::to_string(&q).unwrap());
        assert_eq!(levels(&q, &cv, 60.0), [4]);
    }

    #[test]
    fn only_a_trip_that_goes_somewhere_wears_soft_ground() {
        let mut cv = land(|_, _| 500.0);
        let mut p = Paths::default();
        let a = [20.5, 50.5];
        let short = walk(&mut p, &cv, &straight(a, [35.5, 50.5]), 1.0);
        assert_eq!(short, Err(Why::Short));
        let mut back = straight(a, [80.5, 50.5]);
        back.extend(straight([80.5, 52.5], [45.5, 52.5]));
        assert_eq!(walk(&mut p, &cv, &back, 1.0), Err(Why::Winding));
        let line = straight(a, [80.5, 50.5]);
        cv.g.fill(cover::G_ROCK);
        assert_eq!(walk(&mut p, &cv, &line, 1.0), Err(Why::Ground));
        cv.g.fill(0);
        let snow = p.walked(
            &rules().paths,
            &cv,
            &|_| false,
            &vec![30.0; N * N],
            &line,
            1.0,
        );
        assert_eq!(snow, Err(Why::Ground));
        assert_eq!(p, Paths::default());
        // on dunes it never gets past the second level; over rock it stops and starts again
        for (k, g) in cv.g.iter_mut().enumerate() {
            *g = match k % N {
                0..40 => cover::G_SAND,
                40..50 => cover::G_ROCK,
                _ => 0,
            };
        }
        for day in 1..=30 {
            walk(&mut p, &cv, &line, f64::from(day)).unwrap();
        }
        assert_eq!(levels(&p, &cv, 30.0), [2, 3]);
    }

    #[test]
    fn a_trip_close_beside_a_path_counts_for_it() {
        let cv = land(|_, _| 500.0);
        let mut p = Paths::default();
        let line = straight([20.5, 50.5], [90.5, 50.5]);
        for day in 1..=5 {
            walk(&mut p, &cv, &line, f64::from(day)).unwrap();
        }
        let size = p.0.len();
        // 30 m aside: the same path; 100 m aside: another one
        let near = straight([20.5, 52.0], [90.5, 52.0]);
        walk(&mut p, &cv, &near, 6.0).unwrap();
        assert_eq!(p.0.len(), size);
        assert!(p.0.values().all(|v| v.crossings == 6));
        let mut two = p.clone();
        walk(&mut two, &cv, &straight([20.5, 55.5], [90.5, 55.5]), 7.0).unwrap();
        assert_eq!(two.0.len(), 2 * size);
        // away from it at a slant: one fork, and nothing beside the path
        for day in 7..=10 {
            let away = straight([20.5, 51.0], [90.5, 85.5]);
            walk(&mut p, &cv, &away, f64::from(day)).unwrap();
        }
        let forks = p.0.values().filter(|v| v.links.count_ones() == 3).count();
        assert_eq!((forks, levels(&p, &cv, 10.0).len()), (1, 3));
        // water between: they stay apart
        let mut wet = cv.crop(0, 0, N);
        for i in 0..N {
            wet.w[51 * N + i] = 3;
        }
        let mut q = Paths::default();
        walk(&mut q, &wet, &line, 1.0).unwrap();
        walk(&mut q, &wet, &straight([20.5, 52.2], [90.5, 52.2]), 2.0).unwrap();
        assert_eq!(q.0.len(), 2 * size);
    }

    #[test]
    fn a_path_draws_the_walker_and_speeds_them_up() {
        let (mut cv, r) = (land(|_, _| 500.0), rules());
        cv.v.fill(cover::V_FOREST);
        cv.vd.fill(200);
        // a path that bows 60 m off the straight line, over 1.2 km
        let bow: Vec<At> = (0..=60)
            .map(|i| {
                let x = 30.0 + f64::from(i);
                [
                    x,
                    60.5 + 3.0 * (f64::from(i) / 60.0 * std::f64::consts::PI).sin(),
                ]
            })
            .collect();
        let km = |p: At| p.map(|v| v * CELL / 1000.0);
        let ask = |to: At| Ask {
            at: km([30.0, 60.5]),
            from: km([30.0, 60.5]),
            to: vec![km(to)],
            rig: true,
            straight: false,
            heading: None,
        };
        let mut now = plain(&cv, &r);
        let go = |now: &crate::walk::Now, to: At| way(&cv, now, &r, None, &ask(to)).unwrap();
        let before = go(&now, [90.0, 60.5]);
        let mut p = Paths::default();
        let mut last = before.points[before.points.len() - 1].hours;
        for day in 1..=60 {
            walk(&mut p, &cv, &bow, f64::from(day)).unwrap();
            if ![4, 10, 25, 60].contains(&day) {
                continue;
            }
            now.paths = p.trod(&r.paths, &cv, f64::from(day));
            let w = go(&now, [90.0, 60.5]);
            // every step on the very line of the path, faster at each level
            for q in &w.points[1..w.points.len() - 1] {
                let at = [q.x, q.y].map(|v| v * 1000.0 / CELL);
                let off = (bow.windows(2))
                    .map(|b| {
                        let t = ((at[0] - b[0][0]) / (b[1][0] - b[0][0])).clamp(0.0, 1.0);
                        far(at, [0, 1].map(|c| b[0][c] + (b[1][c] - b[0][c]) * t))
                    })
                    .fold(f64::INFINITY, f64::min);
                assert!(off * CELL < 2.0, "day {day}: {:.1} m off", off * CELL);
            }
            let end = &w.points[w.points.len() - 1];
            assert!(end.hours < 0.97 * last, "day {day}");
            last = end.hours;
        }
        // a trail through a dark forest: its own speed, nearly all of it at night
        let w = go(&now, [90.0, 60.5]);
        let end = &w.points[w.points.len() - 1];
        assert!((end.m / 1000.0 / end.hours / (1.3 * 9.0) - 1.0).abs() < 0.03);
        now.pace = vec![[0.4; 2]; 25];
        let dark = go(&now, [90.0, 60.5]);
        let night = &dark.points[dark.points.len() - 1];
        assert!((end.hours / night.hours - 0.85).abs() < 0.03);
        // a line that turns well away from the path leaves it, however long it is
        now.pace = vec![[1.0; 2]; 25];
        for to in [[60.0, 90.5], [90.0, 120.5]] {
            let w = go(&now, to);
            let on = |q: &crate::walk::Point| {
                now.paths.at(cell([q.x, q.y].map(|v| v * 1000.0 / CELL), N)) > 0
            };
            let share = w.points.iter().filter(|q| on(q)).count() as f64 / w.points.len() as f64;
            assert!(share < 0.2, "{share}");
        }
    }
}
