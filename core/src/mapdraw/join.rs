//! The ends of the river lines. A line comes from the 20 m cells and stops at the middle of its
//! last one: beside the river it runs into, or short of a lake whose drawn shore is rounded off
//! the cells. The drawing brings each end where it belongs (user, 24 Dec: "some river does not
//! connect"), on every map alike.

use super::draw::D;
use super::js;
use std::collections::HashMap;

/// A point of a line: x, y (km from the points' corner), width m, seasonal 1.
type Line = Vec<[f64; 4]>;

const CELL_KM: f64 = 0.02;
/// An end this near to a cell of still water, in cells, belongs to it.
const LAKE: f64 = 1.6;
/// An end this near to another line, in cells, runs into it; a beginning, leaves it.
const RIVER: [f64; 2] = [0.75, 1.0];
/// Steps looked at inside a lake for its open water; less than the margin of the sheets.
const DEEP: usize = 8;
/// The last stretch of a line bends to its new end, km.
const BEND: f64 = 0.05;

/// Nearest point to `p` on the piece from `a` to `b`, and its distance (km).
fn nearest(p: [f64; 4], a: [f64; 4], b: [f64; 4]) -> (f64, [f64; 2]) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx * dx + dy * dy;
    let t = if l > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let q = [a[0] + dx * t, a[1] + dy * t];
    (js::hypot(q[0] - p[0], q[1] - p[1]), q)
}

fn onto(p: [f64; 4], l: &[[f64; 4]]) -> Option<(f64, [f64; 2])> {
    l.windows(2)
        .map(|w| nearest(p, w[0], w[1]))
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

impl D<'_> {
    /// Points from beside a lake to its open water, through its cells.
    fn to_open_water(&self, p: [f64; 4]) -> Vec<[f64; 4]> {
        let n = self.n as i64;
        let wet = |i: i64, j: i64| {
            i >= 0 && j >= 0 && i < n && j < n && self.is_water((j * n + i) as usize)
        };
        let (x, y) = (self.ptx(p[0]) / self.scale, self.pty(p[1]) / self.scale);
        let at = |cx: f64, cy: f64| {
            [
                p[0] + (cx - x) * CELL_KM,
                p[1] + (cy - y) * CELL_KM,
                p[2],
                p[3],
            ]
        };
        let (ci, cj) = (x.floor() as i64, y.floor() as i64);
        let mut first: Option<(f64, i64, i64)> = None;
        for j in cj - 2..=cj + 2 {
            for i in ci - 2..=ci + 2 {
                let d = js::hypot(i as f64 + 0.5 - x, j as f64 + 0.5 - y);
                if d <= LAKE && wet(i, j) && first.is_none_or(|f| d < f.0) {
                    first = Some((d, i, j));
                }
            }
        }
        let Some((_, i, j)) = first else {
            return Vec::new();
        };
        // the nearest corner with water all round it, cell by cell from there
        let mut from: Vec<(i64, i64, usize)> = vec![(i, j, usize::MAX)];
        let (mut k, mut ring, mut steps) = (0, 1, 0);
        while k < from.len() && steps <= DEEP {
            let (i, j, _) = from[k];
            let open = [(-1, -1), (0, -1), (-1, 0), (0, 0)]
                .into_iter()
                .find(|&(a, b)| (0..4).all(|q| wet(i + a + q % 2, j + b + q / 2)));
            if let Some((a, b)) = open {
                let mut way = vec![at((i + a + 1) as f64, (j + b + 1) as f64)];
                let mut q = k;
                while q != usize::MAX {
                    way.push(at(from[q].0 as f64 + 0.5, from[q].1 as f64 + 0.5));
                    q = from[q].2;
                }
                way.reverse();
                return way;
            }
            for b in -1..=1 {
                for a in -1..=1 {
                    let (i, j) = (i + a, j + b);
                    if wet(i, j) && !from.iter().any(|f| (f.0, f.1) == (i, j)) {
                        from.push((i, j, k));
                    }
                }
            }
            k += 1;
            if k == ring {
                (ring, steps) = (from.len(), steps + 1);
            }
        }
        // (a thin water: into its nearest cell)
        vec![at(i as f64 + 0.5, j as f64 + 0.5)]
    }

    /// The river lines as the map draws them: smoothed, and their ends joined.
    pub(super) fn river_lines(&self, smooth: impl Fn(&[[f64; 4]]) -> Line) -> Vec<Line> {
        let raw = &self.cv.rivers;
        if self.opts.js {
            let some = raw.iter().filter(|l| !l.is_empty());
            return some.map(|l| smooth(l)).collect();
        }
        let cell = |p: &[f64; 4]| {
            let c = |v: f64| (v / CELL_KM).floor() as i64;
            (c(p[0]), c(p[1]))
        };
        // the ends in the picture, and the lines passing by each
        let shown = |p: &[f64; 4]| {
            let (x, y) = (self.ptx(p[0]), self.pty(p[1]));
            let m = 4.0 * self.scale;
            x > -m && y > -m && x < self.px as f64 + m && y < self.px as f64 + m
        };
        let ends = |l: &Line| [l[0], l[l.len() - 1]];
        let mut by: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for l in raw.iter().filter(|l| l.len() > 1) {
            for p in ends(l).iter().filter(|p| shown(p)) {
                let (i, j) = cell(p);
                for k in 0..9 {
                    by.entry((i + k % 3 - 1, j + k / 3 - 1)).or_default();
                }
            }
        }
        for (q, l) in raw.iter().enumerate() {
            for w in l.windows(2) {
                let long = js::hypot(w[1][0] - w[0][0], w[1][1] - w[0][1]);
                let parts = (long / (CELL_KM / 4.0)).ceil().max(1.0);
                for s in 0..=parts as usize {
                    let t = s as f64 / parts;
                    let mut p = w[0];
                    p[0] += (w[1][0] - w[0][0]) * t;
                    p[1] += (w[1][1] - w[0][1]) * t;
                    if let Some(v) = by.get_mut(&cell(&p))
                        && !v.contains(&q)
                    {
                        v.push(q);
                    }
                }
            }
        }
        // the line each end runs into, and the ends brought into the lakes
        let mut into: Vec<[Option<usize>; 2]> = vec![[None; 2]; raw.len()];
        let mut lines = Vec::with_capacity(raw.len());
        for (q, l) in raw.iter().enumerate() {
            if l.len() < 2 {
                lines.push(if l.is_empty() { Vec::new() } else { smooth(l) });
                continue;
            }
            let (mut head, mut tail) = (Vec::new(), Vec::new());
            for (e, p) in ends(l).into_iter().enumerate() {
                // (the dashes of a seasonal stream are counted from its beginning: it stays)
                if !shown(&p) || e == 0 && p[3] != 0.0 {
                    continue;
                }
                let (i, j) = cell(&p);
                let mut best: Option<(f64, usize)> = None;
                for k in (0..9)
                    .filter_map(|k| by.get(&(i + k % 3 - 1, j + k / 3 - 1)))
                    .flatten()
                {
                    if *k == q {
                        continue;
                    }
                    if let Some((d, _)) = onto(p, &raw[*k])
                        && d <= RIVER[e] * CELL_KM
                        && best.is_none_or(|b| d < b.0 || d == b.0 && *k < b.1)
                    {
                        best = Some((d, *k));
                    }
                }
                into[q][e] = best.map(|b| b.1);
                // (a river that leaves a lake begins in it, even with another beside it)
                if e == 0 || best.is_none() {
                    let way = self.to_open_water(p);
                    if !way.is_empty() {
                        into[q][e] = None;
                    }
                    *(if e == 0 { &mut head } else { &mut tail }) = way;
                }
            }
            head.reverse();
            head.extend_from_slice(l);
            head.extend(tail);
            lines.push(smooth(&head));
        }
        // of two lines that meet end to end only one bends
        for q in 0..raw.len() {
            for e in 0..2 {
                if let Some(k) = into[q][e]
                    && into[k].contains(&Some(q))
                {
                    let other = usize::from(into[k][1] == Some(q));
                    if e < other || e == other && q > k {
                        into[q][e] = None;
                    }
                }
            }
        }
        // each end that runs into another line bends onto it, as that one is drawn
        let bends: Vec<[Option<[f64; 2]>; 2]> = into
            .iter()
            .enumerate()
            .map(|(q, to)| {
                let e = |e: usize| {
                    let p = ends(&lines[q])[e];
                    onto(p, &lines[to[e]?]).map(|(_, t)| [t[0] - p[0], t[1] - p[1]])
                };
                [
                    if to[0].is_some() { e(0) } else { None },
                    if to[1].is_some() { e(1) } else { None },
                ]
            })
            .collect();
        for (l, b) in lines.iter_mut().zip(bends) {
            for (e, by) in b.into_iter().enumerate() {
                let Some(by) = by else { continue };
                let m = l.len();
                let long: f64 = l
                    .windows(2)
                    .map(|w| js::hypot(w[1][0] - w[0][0], w[1][1] - w[0][1]))
                    .sum();
                let reach = BEND.min(long);
                let (mut far, mut last) = (0.0, None::<[f64; 4]>);
                for s in 0..m {
                    let p = &mut l[if e == 0 { s } else { m - 1 - s }];
                    if let Some(o) = last {
                        far += js::hypot(p[0] - o[0], p[1] - o[1]);
                    }
                    last = Some(*p);
                    if far >= reach {
                        break;
                    }
                    let t = 1.0 - far / reach;
                    p[0] += by[0] * t * t;
                    p[1] += by[1] * t * t;
                }
            }
        }
        lines
    }
}
