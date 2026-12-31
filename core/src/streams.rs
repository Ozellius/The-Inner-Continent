//! The streams where the map draws them. The generator gives each as a line through its cells of
//! 20 m; the drawing rounds it and lets it wander a few metres (`mapdraw::marks`, "the routed
//! streams", and `mapdraw::join` for its ends). The walk wades a stream where it meets that very
//! line, so that a crossing and its mark are on the water one sees (user, 31 Dec, TRANSMISSION
//! 610), as it stops at the cliffs that are drawn (`crag.rs`).

use crate::mapdraw::{Cover, js};
use std::collections::{BTreeMap, HashMap};

type P = [f64; 4];
type At = [f64; 2];

/// Cells a km.
const PER_KM: f64 = 50.0;
/// An end this near to another line, in cells, runs into it; a beginning, leaves it. Its last
/// stretch, km, bends there. (As in `mapdraw::join`.)
const JOINS: [f64; 2] = [0.75, 1.0];
const BEND: f64 = 0.05;
/// Crossings of a step this near each other are one, cells.
const SAME: f64 = 0.05;

/// The lines of the streams, cut in pieces of a few metres.
#[derive(Default)]
pub struct Streams {
    n: usize,
    /// By the cells of their ends: both ends, in cells.
    by: HashMap<usize, Vec<[At; 2]>>,
}

fn away(a: &P, b: &P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn mix(a: P, b: P, t: f64) -> P {
    [0, 1, 2, 3].map(|c| {
        if c == 3 {
            a[c]
        } else {
            a[c] + (b[c] - a[c]) * t
        }
    })
}

/// The point of a line nearest to one, and how far it is.
fn onto(p: &P, line: &[P]) -> Option<(f64, At)> {
    let near = |w: &[P]| {
        let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
        let long = d[0] * d[0] + d[1] * d[1];
        let t = ((p[0] - w[0][0]) * d[0] + (p[1] - w[0][1]) * d[1]) / long.max(1e-18);
        let q = [0, 1].map(|c| w[0][c] + d[c] * t.clamp(0.0, 1.0));
        ((q[0] - p[0]).hypot(q[1] - p[1]), q)
    };
    line.windows(2).map(near).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// A line of the generator as it is drawn: its corners cut three times, a point every 4 m at
/// most, and a slow wandering of a few metres that leaves its ends in place.
fn drawn(raw: &[P], corner: At) -> Vec<P> {
    let mut l = raw.to_vec();
    for _ in 0..3 {
        if l.len() < 3 {
            break;
        }
        let cut = (l.windows(2)).flat_map(|w| [0.25, 0.75].map(|t| mix(w[0], w[1], t)));
        l = std::iter::once(l[0])
            .chain(cut)
            .chain(l.last().copied())
            .collect();
    }
    let mut fine = vec![l[0]];
    for w in l.windows(2) {
        let parts = (away(&w[0], &w[1]) / 0.004).ceil();
        fine.extend((1..=parts as usize).map(|i| mix(w[0], w[1], i as f64 / parts)));
    }
    let mut far = vec![0.0];
    for w in fine.windows(2) {
        far.push(far[far.len() - 1] + away(&w[0], &w[1]));
    }
    let long = far[far.len() - 1];
    let last = fine.len() - 1;
    (0..=last)
        .map(|i| {
            let p = fine[i];
            let fade = (far[i].min(long - far[i]) / 0.03).min(1.0);
            if fade <= 0.0 {
                return p;
            }
            let (a, b) = (fine[i.saturating_sub(1)], fine[(i + 1).min(last)]);
            let d = away(&a, &b).max(1e-12);
            let w = [corner[0] + p[0], corner[1] + p[1]].map(|v| v / 0.06);
            let off = (js::fbm(w[0], w[1], 1301.0, 3) - 0.5) * 2.0 * 0.0045 * fade;
            [
                p[0] - (b[1] - a[1]) / d * off,
                p[1] + (b[0] - a[0]) / d * off,
                p[2],
                p[3],
            ]
        })
        .collect()
}

/// Bends the last stretch of a line so that its end (`from` 1, or its beginning: 0) comes to a
/// point.
fn bend(l: &mut [P], from: usize, to: At) {
    let last = l.len() - 1;
    let long: f64 = l.windows(2).map(|w| away(&w[0], &w[1])).sum();
    let reach = BEND.min(long).max(1e-9);
    let of = |i: usize| if from == 0 { i } else { last - i };
    let by = [0, 1].map(|c| to[c] - l[of(0)][c]);
    let (mut far, mut before) = (0.0, l[of(0)]);
    for i in 0..=last {
        let p = &mut l[of(i)];
        far += away(p, &before);
        before = *p;
        if far >= reach {
            break;
        }
        let t = (1.0 - far / reach).powi(2);
        (p[0], p[1]) = (p[0] + by[0] * t, p[1] + by[1] * t);
    }
}

impl Streams {
    pub fn drawn(cv: &Cover) -> Streams {
        let raw: Vec<&Vec<P>> = cv.rivers.iter().filter(|l| l.len() > 1).collect();
        let mut lines: Vec<Vec<P>> = raw.iter().map(|l| drawn(l, [cv.x0, cv.y0])).collect();
        // the line each end runs into
        let place = |p: &P| [0, 1].map(|c| (p[c] * PER_KM).floor() as i64);
        let mut by: BTreeMap<[i64; 2], Vec<usize>> = BTreeMap::new();
        for (q, l) in lines.iter().enumerate() {
            for p in l {
                let v = by.entry(place(p)).or_default();
                if v.last() != Some(&q) {
                    v.push(q);
                }
            }
        }
        let meets = |q: usize, e: usize| -> Option<usize> {
            let p = if e == 0 { raw[q][0] } else { *raw[q].last()? };
            // (the beginning of a seasonal stream stays where it is)
            if e == 0 && p[3] != 0.0 {
                return None;
            }
            let [i, j] = place(&p);
            let mut near: Vec<usize> = (-1..=1)
                .flat_map(|a| (-1..=1).map(move |b| [i + a, j + b]))
                .filter_map(|c| by.get(&c))
                .flatten()
                .copied()
                .filter(|&k| k != q)
                .collect();
            near.sort_unstable();
            near.dedup();
            (near.into_iter())
                .filter_map(|k| Some((onto(&p, raw[k])?.0, k)))
                .filter(|v| v.0 <= JOINS[e] / PER_KM)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|v| v.1)
        };
        let into: Vec<[Option<usize>; 2]> = (0..raw.len())
            .map(|q| [0, 1].map(|e| meets(q, e)))
            .collect();
        let mut bends = Vec::new();
        for (q, to) in into.iter().enumerate() {
            for (e, k) in to.iter().enumerate() {
                // (of two lines that meet end to end only one bends)
                let Some(k) = k.filter(|&k| k > q || !into[k].contains(&Some(q))) else {
                    continue;
                };
                let end = lines[q][if e == 0 { 0 } else { lines[q].len() - 1 }];
                bends.extend(onto(&end, &lines[k]).map(|(_, at)| (q, e, at)));
            }
        }
        for (q, e, at) in bends {
            bend(&mut lines[q], e, at);
        }
        let mut s = Streams {
            n: cv.n,
            by: HashMap::new(),
        };
        for w in lines.iter().flat_map(|l| l.windows(2)) {
            let piece = [w[0], w[1]].map(|p| [p[0] * PER_KM, p[1] * PER_KM]);
            let mut cells: Vec<usize> = piece.iter().filter_map(|p| s.cell(*p)).collect();
            cells.dedup();
            for k in cells {
                s.by.entry(k).or_default().push(piece);
            }
        }
        s
    }

    fn cell(&self, p: At) -> Option<usize> {
        let on = p.iter().all(|v| (0.0..self.n as f64).contains(v));
        on.then(|| p[1] as usize * self.n + p[0] as usize)
    }

    /// The pieces in the cells from one corner to another, and one more all round.
    fn within(&self, a: At, b: At) -> impl Iterator<Item = &[At; 2]> {
        let low = |c: usize| (a[c].min(b[c]).floor() - 1.0).max(0.0) as usize;
        let high =
            |c: usize| ((a[c].max(b[c]).floor() + 1.0).max(0.0) as usize).min(self.n.max(1) - 1);
        let across = (low(0), high(0));
        (low(1)..=high(1))
            .flat_map(move |j| (across.0..=across.1).map(move |i| j * self.n + i))
            .filter_map(|k| self.by.get(&k))
            .flatten()
    }

    /// Whether a stream is drawn in a cell or in one beside it: there the line counts, not the
    /// cells.
    pub fn near(&self, k: usize) -> bool {
        if self.by.is_empty() {
            return false;
        }
        let p = [(k % self.n) as f64 + 0.5, (k / self.n) as f64 + 0.5];
        self.within(p, p).next().is_some()
    }

    /// Where a step (in cells) meets the streams: the shares of its length, in order.
    pub fn met(&self, p: At, q: At) -> Vec<f64> {
        let d = [q[0] - p[0], q[1] - p[1]];
        let long = d[0].hypot(d[1]);
        if self.by.is_empty() || long < 1e-9 {
            return Vec::new();
        }
        let hits = self.within(p, q).filter_map(|[a, b]| {
            let e = [b[0] - a[0], b[1] - a[1]];
            let turn = d[0] * e[1] - d[1] * e[0];
            let o = [a[0] - p[0], a[1] - p[1]];
            let (t, u) = (
                (o[0] * e[1] - o[1] * e[0]) / turn,
                (o[0] * d[1] - o[1] * d[0]) / turn,
            );
            let on = |v: f64| (-1e-9..=1.0 + 1e-9).contains(&v);
            (turn != 0.0 && on(t) && on(u)).then_some(t.clamp(0.0, 1.0))
        });
        let mut all: Vec<f64> = hits.collect();
        all.sort_by(f64::total_cmp);
        all.dedup_by(|b, a| (*b - *a) * long < SAME);
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// A step over a stream meets it once, one beside it never, and the step that ends on it is
    /// the one that counts.
    #[test]
    fn a_step_meets_the_stream_where_it_is_drawn() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sandbox/testmap");
        let mut cv = Cover::read(&dir, None).unwrap();
        // from north to south along the middle of the cells of column 100, a tributary from the west
        let line = |at: &dyn Fn(f64) -> At, n: i32| -> Vec<P> {
            let points = (0..n).map(|i| at(f64::from(i)));
            points
                .map(|p| [p[0] / 50.0, p[1] / 50.0, 3.0, 0.0])
                .collect()
        };
        let main = line(&|j| [100.5, j + 100.5], 80);
        let side = line(&|i| [i + 80.5, 140.5], 20);
        cv.rivers = vec![main, side];
        let s = Streams::drawn(&cv);
        let across = s.met([99.0, 120.0], [102.0, 120.0]);
        assert_eq!(across.len(), 1);
        // (within the few metres it wanders)
        assert!((across[0] * 3.0 - 1.5).abs() < 0.23, "{across:?}");
        assert!(s.met([102.0, 120.0], [102.0, 150.0]).is_empty());
        assert!(s.near(120 * 500 + 101) && !s.near(120 * 500 + 103));
        // the tributary ends on the river as it is drawn, not at the middle of its last cell
        let end = s.met([100.0, 139.0], [100.0, 142.0]);
        assert_eq!(end.len(), 1);
        assert!(s.met([101.0, 139.0], [101.0, 142.0]).is_empty());
    }

    /// On the test map every stream is drawn over its own cells or right beside them.
    #[test]
    fn the_streams_drawn_lie_on_their_cells() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sandbox/testmap");
        let cv = Cover::read(&dir, None).unwrap();
        let s = Streams::drawn(&cv);
        let cells = (0..cv.n * cv.n).filter(|&k| crate::ford::is_stream(cv.w[k]));
        let (mut all, mut near) = (0, 0);
        for k in cells {
            all += 1;
            near += usize::from(s.near(k));
        }
        assert!(all > 1000 && near * 100 >= all * 97, "{near} of {all}");
    }
}
