//! The big shapes of a square, as its ground is seen from afar: water, glaciers, rock, forest and
//! open ground as flat, simplified areas; no streams, no small patches, no single features
//! (design "Seen far away"; sharp edges instead of a blur: user, 24 Dec).

use super::draw::{G_BAD, G_ICE, G_ICEFALL, G_LAP, G_LAVA, G_ROCK, G_SCREE, G_SNOW};
use super::draw::{V_FOREST, V_KRUMM, V_MANG, V_RAIN, V_SWAMP};
use super::input::Cover;

/// Cells looked at each way: patches much under 100 m across go to what surrounds them.
const REACH: i64 = 4;
/// A lake shows, with its true shore, where at least this many of the 49 cells around are water;
/// ponds do not.
const LAKE: u32 = 10;
/// One density for every forest, the middle tone.
const EVEN: u8 = 128;

/// Ground, plants, tree form and stand; the cells made so; the nearest one's distance and number.
type Made = ((u8, u8, u8, u8), u32, i64, usize);

/// 0 open ground, 1 water, 2 glacier, 3 snow, 4 rock, 5 badlands, 6 forest.
fn class(cv: &Cover, k: usize) -> usize {
    if matches!(cv.w[k], 3 | 4 | 7) {
        return 1;
    }
    match cv.g[k] {
        G_ICE | G_ICEFALL => return 2,
        G_SNOW => return 3,
        G_BAD => return 5,
        _ => {}
    }
    match cv.v[k] {
        V_FOREST | V_RAIN | V_KRUMM | V_SWAMP | V_MANG => 6,
        _ if matches!(cv.g[k], G_ROCK | G_SCREE | G_LAVA | G_LAP) => 4,
        _ => 0,
    }
}

impl Cover {
    /// The same square with its big shapes only.
    pub fn shapes(&self) -> Cover {
        let n = self.n;
        let ni = n as i64;
        let classes: Vec<usize> = (0..n * n).map(|k| class(self, k)).collect();
        // what a cell of a class is made of, to keep its most common ground and plants
        let made = |k: usize| {
            let stand = self.stand.as_ref().map_or(0, |s| s[k]);
            (self.g[k], self.v[k], self.f[k], stand)
        };
        let from: Vec<usize> = super::rows(n, true, |j| {
            let mut near = Vec::new();
            (0..n)
                .map(|i| {
                    let mut votes = [0u32; 7];
                    near.clear();
                    for dj in -REACH..=REACH {
                        for di in -REACH..=REACH {
                            let (a, b) = (i as i64 + di, j as i64 + dj);
                            let d = di * di + dj * dj;
                            if a < 0 || b < 0 || a >= ni || b >= ni || d > REACH * REACH {
                                continue;
                            }
                            let k = b as usize * n + a as usize;
                            votes[classes[k]] += 1;
                            near.push((d, k));
                        }
                    }
                    let mut top = classes[j * n + i];
                    if top != 1 || votes[1] < LAKE {
                        votes[1] = 0;
                        for (c, &v) in votes.iter().enumerate() {
                            if v > votes[top] {
                                top = c;
                            }
                        }
                    }
                    // the nearest cell of the commonest make-up of that class
                    let mut kinds: Vec<Made> = Vec::new();
                    for &(d, k) in near.iter().filter(|q| classes[q.1] == top) {
                        let m = made(k);
                        match kinds.iter_mut().find(|q| q.0 == m) {
                            Some(q) => {
                                q.1 += 1;
                                if d < q.2 {
                                    (q.2, q.3) = (d, k);
                                }
                            }
                            None => kinds.push((m, 1, d, k)),
                        }
                    }
                    kinds
                        .iter()
                        .max_by_key(|q| (q.1, q.0))
                        .map_or(j * n + i, |q| q.3)
                })
                .collect()
        });
        let mut c = self.crop(0, 0, n);
        let take = |v: &Vec<u8>| -> Vec<u8> { from.iter().map(|&k| v[k]).collect() };
        c.w = from
            .iter()
            .map(|&k| if classes[k] == 1 { self.w[k] } else { 0 })
            .collect();
        (c.g, c.v, c.f) = (take(&self.g), take(&self.v), take(&self.f));
        (c.t, c.a, c.r) = (take(&self.t), take(&self.a), take(&self.r));
        c.vd = from
            .iter()
            .map(|&k| if classes[k] == 6 { EVEN } else { self.vd[k] })
            .collect();
        c.shrub = self.shrub.as_ref().map(take);
        c.stand = self.stand.as_ref().map(take);
        c.bad = self.bad.as_ref().map(take);
        (c.rub, c.wet, c.co, c.geo, c.du, c.sl) = (None, None, None, None, None, None);
        (c.lf, c.rills, c.dol, c.falls, c.springs, c.spl) = (None, None, None, None, None, None);
        c.geom.clear();
        c.geol.clear();
        c.daml.clear();
        c.rivers.clear();
        c
    }
}
