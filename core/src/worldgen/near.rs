//! Which segments of the world's lines (rivers' valleys, glaciers) can reach a place. A tile lists
//! whole lines, hundreds of segments, and every 20 m cell looks at them: the few that reach each
//! quarter of a km are listed the first time a cell there asks, and kept in memory only. Read
//! only once the lines are final (after `landforms::place`).

use std::sync::OnceLock;

use super::rivers::{Network, bank};
use super::tile::{CELL_KM, CELLS};

/// Blocks along a km.
const SIDE: usize = 4;

/// A segment: its line, and its place on it.
pub(super) type Segment = [u32; 2];

/// A segment with the box it reaches (west, north, east, south, km): a cell outside that box must
/// have nothing to do with it.
pub(super) type Reaching = ([f64; 4], Segment);

/// What reaches a tile, and which of it reaches each of its blocks, row by row.
struct Tile {
    all: Vec<Reaching>,
    blocks: [Vec<u32>; SIDE * SIDE],
}

/// The kept lists: each tile's, on first use.
#[derive(Default)]
pub(super) struct Near(OnceLock<Vec<OnceLock<Tile>>>);

impl Near {
    /// The segments whose box holds (x, y), km, on a map of `nt` tiles a side. `list` gives those
    /// of a tile, in the order they are to be looked at.
    pub(super) fn at(
        &self,
        nt: usize,
        (x, y): (f64, f64),
        list: impl FnOnce(usize) -> Vec<Reaching>,
    ) -> impl Iterator<Item = Segment> {
        let place = |v: f64| {
            let t = (v.max(0.0) as usize).min(nt - 1);
            let b = ((v - t as f64) * SIDE as f64).max(0.0) as usize;
            (t, b.min(SIDE - 1))
        };
        let ((ti, a), (tj, b)) = (place(x), place(y));
        let tiles = self
            .0
            .get_or_init(|| (0..nt * nt).map(|_| OnceLock::new()).collect());
        let tile = tiles[tj * nt + ti].get_or_init(|| {
            // from where to where a block goes (without end past the border of the map)
            let span = |t: usize, b: usize| {
                let from = t as f64 + b as f64 / SIDE as f64;
                (
                    if t * SIDE + b == 0 { f64::MIN } else { from },
                    if t * SIDE + b == nt * SIDE - 1 {
                        f64::MAX
                    } else {
                        from + 1.0 / SIDE as f64
                    },
                )
            };
            let meets = |[w, n, e, s]: [f64; 4], x: (f64, f64), y: (f64, f64)| {
                x.1 >= w && x.0 <= e && y.1 >= n && y.0 <= s
            };
            let whole = |t: usize| (span(t, 0).0, span(t, SIDE - 1).1);
            // (a tile's lines run on far beyond it)
            let mut all = list(tj * nt + ti);
            all.retain(|r| meets(r.0, whole(ti), whole(tj)));
            all.shrink_to_fit();
            let blocks = std::array::from_fn(|q| {
                let (x, y) = (span(ti, q % SIDE), span(tj, q / SIDE));
                let one = |&i: &u32| meets(all[i as usize].0, x, y);
                (0..all.len() as u32).filter(one).collect()
            });
            Tile { all, blocks }
        });
        tile.blocks[b * SIDE + a]
            .iter()
            .map(|&i| &tile.all[i as usize])
            .filter(move |([w, n, e, s], _)| x >= *w && x <= *e && y >= *n && y <= *s)
            .map(|&(_, segment)| segment)
    }
}

/// The water near the cells of a small block of a sheet: the stretches of river or stream whose
/// banks reach it, and those within `Water::FAR` of it.
pub(super) struct Water {
    /// In the order of the tile's own list (`Network::near`).
    pub(super) channels: Vec<Segment>,
    /// In the order of the lists of the 3 × 3 tiles around, each line once.
    pub(super) streams: Vec<Segment>,
}

impl Water {
    /// Cells along a block: a whole number of them make a tile.
    pub(super) const SIDE: usize = 10;
    /// How far streams are looked for, km.
    pub(super) const FAR: f64 = 0.25;

    /// The water near block (bi, bj) of the world.
    pub(super) fn of(net: &Network, bi: usize, bj: usize) -> Water {
        let side = Self::SIDE as f64 * CELL_KM;
        let (x0, y0) = (bi as f64 * side, bj as f64 * side);
        let (ti, tj) = (bi * Self::SIDE / CELLS, bj * Self::SIDE / CELLS);
        // the stretches of a line whose box, `out(wider width)` wider, touches the block
        let add = |list: &mut Vec<Segment>, ri: u32, out: &dyn Fn(f64) -> f64| {
            for (i, s) in net.reaches[ri as usize].pts.windows(2).enumerate() {
                let (p, q) = (&s[0], &s[1]);
                let out = out(p.w.max(q.w)) + 1e-6;
                if p.x.min(q.x) - out <= x0 + side
                    && p.x.max(q.x) + out >= x0
                    && p.y.min(q.y) - out <= y0 + side
                    && p.y.max(q.y) + out >= y0
                {
                    list.push([ri, i as u32]);
                }
            }
        };
        let (mut channels, mut streams) = (Vec::new(), Vec::new());
        for &ri in net.near(ti, tj) {
            add(&mut channels, ri, &|w| w / 2000.0 + bank(w));
        }
        let mut seen = std::collections::HashSet::new();
        for b in tj.saturating_sub(1)..=(tj + 1).min(net.nt - 1) {
            for a in ti.saturating_sub(1)..=(ti + 1).min(net.nt - 1) {
                for &ri in net.near(a, b) {
                    if seen.insert(ri) {
                        add(&mut streams, ri, &|_| Self::FAR);
                    }
                }
            }
        }
        Water { channels, streams }
    }
}

#[cfg(test)]
mod tests {
    use super::super::js::Stream;
    use super::super::rivers::RPoint;
    use super::*;

    #[test]
    fn a_place_lists_what_reaches_it() {
        let mut s = Stream::new(11.0);
        let nt = 3;
        // boxes of up to 2 km, some past the border of the map
        let all: Vec<Reaching> = (0..200)
            .map(|i| {
                let (x, y) = (4.0 * s.next() - 0.5, 4.0 * s.next() - 0.5);
                ([x, y, x + s.next(), y + 2.0 * s.next()], [i, 2 * i])
            })
            .collect();
        let near = Near::default();
        for _ in 0..3000 {
            let (x, y) = (3.4 * s.next() - 0.2, 3.4 * s.next() - 0.2);
            let found: Vec<Segment> = near.at(nt, (x, y), |_| all.clone()).collect();
            let holds = |b: &[f64; 4]| x >= b[0] && y >= b[1] && x <= b[2] && y <= b[3];
            let plain = all.iter().filter(|(b, _)| holds(b)).map(|&(_, g)| g);
            assert_eq!(found, plain.collect::<Vec<_>>(), "at {x} {y}");
        }
    }

    #[test]
    fn a_block_lists_the_water_near_it() {
        let mut s = Stream::new(13.0);
        let nt = 4;
        let lines: Vec<Vec<RPoint>> = (0..40)
            .map(|_| {
                let (mut x, mut y) = (4.0 * s.next(), 4.0 * s.next());
                let w = 200.0 * s.next().powi(4);
                let pts = |_| {
                    (x, y) = (x + 0.04 * (s.next() - 0.4), y + 0.04 * (s.next() - 0.6));
                    let (x, y) = (x.clamp(0.0, 4.0), y.clamp(0.0, 4.0));
                    let (z, f) = (0.0, 1.0);
                    RPoint { x, y, z, w, f }
                };
                (0..60).map(pts).collect()
            })
            .collect();
        let empty = Network {
            reaches: Vec::new(),
            nt,
            index: vec![Vec::new(); nt * nt],
            trunk: Vec::new(),
        };
        let net = empty.with_routed(&lines);
        let block = Water::SIDE as f64 * CELL_KM;
        for _ in 0..4000 {
            let (x, y) = (4.0 * s.next(), 4.0 * s.next());
            let (bi, bj) = ((x / block) as usize, (y / block) as usize);
            let water = Water::of(&net, bi, bj);
            // every stretch as near as that, among those the lists of the tiles give
            let gap = |r: u32, i: u32| {
                let p = &net.reaches[r as usize].pts[i as usize..i as usize + 2];
                let (dx, dy) = (p[1].x - p[0].x, p[1].y - p[0].y);
                let l2 = (dx * dx + dy * dy).max(1e-12);
                let t = (((x - p[0].x) * dx + (y - p[0].y) * dy) / l2).clamp(0.0, 1.0);
                (x - p[0].x - dx * t).hypot(y - p[0].y - dy * t)
            };
            let (ti, tj) = (x as usize, y as usize);
            for (r, reach) in net.reaches.iter().enumerate() {
                let r = r as u32;
                let w = reach.pts[0].w;
                for i in 0..reach.pts.len() as u32 - 1 {
                    let d = gap(r, i);
                    if d <= w / 2000.0 + bank(w) && net.near(ti, tj).contains(&r) {
                        assert!(water.channels.contains(&[r, i]), "channel at {x} {y}");
                    }
                    let listed =
                        |a: usize, b: usize| a < nt && b < nt && net.near(a, b).contains(&r);
                    let around = |t: usize| t.saturating_sub(1)..=t + 1;
                    if d <= Water::FAR && around(tj).any(|b| around(ti).any(|a| listed(a, b))) {
                        assert!(water.streams.contains(&[r, i]), "stream at {x} {y}");
                    }
                }
            }
        }
    }
}
