//! What the explorer has seen of the whole world (user, 29 Dec, TRANSMISSION 585). The game runs
//! on a square of 10 km that follows them (`land.rs`); what they know of the ground left behind
//! is kept here, tile by tile, and comes back with it. From a height they also see far beyond
//! the square, up to 20 km: big shapes only, kept by cells of 100 m.

use crate::know::{Know, UNIT, smooth};
use crate::sky::Ranges;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

/// Cells of 20 m a side of a tile of 1 km, and of a far cell.
const TILE: usize = 50;
const COARSE: usize = 5;
/// Far cells a km.
pub const FAR_PER_KM: usize = TILE / COARSE;

/// The heights of a whole world by cells of 100 m, m.
pub struct Far {
    pub n: usize,
    pub e: Vec<f32>,
}

impl Far {
    /// From the heights of a baked world (`e.f32`, km, cells of 20 m).
    pub fn read(bake: &Path, world_km: f64) -> Result<Far, String> {
        use std::io::Read;
        let (m, n) = (world_km as usize * TILE, world_km as usize * FAR_PER_KM);
        let f = bake.join("e.f32");
        let bad = |e: std::io::Error| format!("{}: {e}", f.display());
        let mut h = std::io::BufReader::new(std::fs::File::open(&f).map_err(bad)?);
        let mut row = vec![0u8; m * 4];
        let mut e = vec![0.0f32; n * n];
        for j in 0..n * COARSE {
            h.read_exact(&mut row).map_err(bad)?;
            for (i, b) in row.as_chunks::<4>().0.iter().enumerate() {
                e[j / COARSE * n + i / COARSE] += f32::from_le_bytes(*b);
            }
        }
        let share = 1000.0 / (COARSE * COARSE) as f32;
        e.iter_mut().for_each(|v| *v *= share);
        Ok(Far { n, e })
    }
}

/// Runs of one value: the value, then how many times it comes.
pub type Runs = Vec<(u8, usize)>;

pub fn runs(v: &[u8]) -> Runs {
    let mut out = Runs::new();
    for &v in v {
        match out.last_mut() {
            Some((u, many)) if *u == v => *many += 1,
            _ => out.push((v, 1)),
        }
    }
    out
}

/// The values of runs, if there are `n` of them.
pub fn unrolled(r: &Runs, n: usize) -> Result<Vec<u8>, String> {
    let many = r.iter().fold(0usize, |t, r| t.saturating_add(r.1));
    if many != n {
        return Err("the known ground is of another map".into());
    }
    Ok((r.iter())
        .flat_map(|&(v, many)| std::iter::repeat_n(v, many))
        .collect())
}

/// The knowledge of the world as a game keeps it: tiles by their column and row, then the far
/// cells.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeptAtlas {
    tiles: Vec<(usize, usize, Runs)>,
    #[serde(default)]
    far: Option<Runs>,
}

/// One tile: what was truly seen, and the same with its small pockets filled in, to draw.
struct Tile {
    seen: Vec<u8>,
    best: Vec<u8>,
}

#[derive(Default)]
pub struct Atlas {
    tiles: BTreeMap<(usize, usize), Tile>,
    far: Option<Arc<Far>>,
    /// The clearest each far cell was seen: up to the big shapes.
    glimpsed: Vec<u8>,
    /// The far cells in view, and their distance, m.
    view: Vec<(usize, f64)>,
}

impl Atlas {
    pub fn new(far: Option<Arc<Far>>) -> Atlas {
        Atlas {
            glimpsed: vec![0; far.as_ref().map_or(0, |f| f.n * f.n)],
            far,
            ..Atlas::default()
        }
    }

    pub fn far(&self) -> Option<&Far> {
        self.far.as_deref()
    }

    pub fn forget(&mut self) {
        self.tiles.clear();
        self.glimpsed.fill(0);
    }

    /// Keeps what is known of the square whose corner is at (`x0`, `y0`), whole km.
    pub fn put(&mut self, know: &Know, x0: usize, y0: usize) {
        let side = know.side() / TILE;
        for (i, j) in (0..side * side).map(|t| (t % side, t / side)) {
            let of = |v: &[u8]| -> Vec<u8> {
                (0..TILE)
                    .flat_map(|y| {
                        let s = (j * TILE + y) * know.side() + i * TILE;
                        v[s..s + TILE].iter().copied()
                    })
                    .collect()
            };
            let (seen, best) = (of(know.kept()), of(&know.best));
            if best.iter().any(|&v| v > 0) {
                self.tiles.insert((x0 + i, y0 + j), Tile { seen, best });
            } else {
                self.tiles.remove(&(x0 + i, y0 + j));
            }
        }
    }

    /// What was seen of a square of `n` cells a side, and the same as it was drawn.
    pub fn window(&self, x0: usize, y0: usize, n: usize) -> [Vec<u8>; 2] {
        let mut seen: Vec<u8> = match &self.far {
            Some(f) => (0..n * n)
                .map(|k| {
                    let at = |v: usize, o: usize| (o * TILE + v) / COARSE;
                    let q = at(k / n, y0) * f.n + at(k % n, x0);
                    self.glimpsed.get(q).copied().unwrap_or(0)
                })
                .collect(),
            None => vec![0; n * n],
        };
        let mut best = seen.clone();
        for (&(i, j), t) in &self.tiles {
            if i < x0 || j < y0 || (i - x0) * TILE >= n || (j - y0) * TILE >= n {
                continue;
            }
            for q in 0..TILE * TILE {
                let k = ((j - y0) * TILE + q / TILE) * n + (i - x0) * TILE + q % TILE;
                seen[k] = seen[k].max(t.seen[q]);
                best[k] = best[k].max(t.best[q]);
            }
        }
        [seen, best]
    }

    /// The far cells in view from where the explorer stands (`see::beyond`).
    pub fn stand(&mut self, view: Vec<(usize, f64)>) {
        self.view = view;
    }

    /// Looks far with these distances; whether something new was seen.
    pub fn look(&mut self, [shapes, ..]: Ranges) -> bool {
        let mut more = false;
        for &(k, m) in &self.view {
            let there = 1.0 - smooth(0.75 * shapes, 1.15 * shapes, m);
            let v = (there * UNIT).round() as u8;
            if v > self.glimpsed[k] {
                self.glimpsed[k] = v;
                more = true;
            }
        }
        more
    }

    /// The tiles known, their columns and rows, and their cells one tile after the other.
    pub fn drawn(&self) -> (Vec<[usize; 2]>, Vec<u8>) {
        let at = self.tiles.keys().map(|&(i, j)| [i, j]).collect();
        let cells = self.tiles.values().flat_map(|t| t.best.iter().copied());
        (at, cells.collect())
    }

    /// The far cells, `Far::n` a side; none without a baked world.
    pub fn glimpsed(&self) -> &[u8] {
        &self.glimpsed
    }

    pub fn keep(&self) -> KeptAtlas {
        KeptAtlas {
            tiles: (self.tiles.iter())
                .map(|(&(i, j), t)| (i, j, runs(&t.seen)))
                .collect(),
            far: self.far.as_ref().map(|_| runs(&self.glimpsed)),
        }
    }

    pub fn recall(&mut self, k: &KeptAtlas) -> Result<(), String> {
        let mut tiles = BTreeMap::new();
        for (i, j, r) in &k.tiles {
            let seen = unrolled(r, TILE * TILE)?;
            let best = seen.clone();
            tiles.insert((*i, *j), Tile { seen, best });
        }
        if let (Some(f), Some(r)) = (&self.far, &k.far) {
            self.glimpsed = unrolled(r, f.n * f.n)?;
        } else {
            self.glimpsed.fill(0);
        }
        self.tiles = tiles;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ground known in one square is known in the next where they overlap, comes back when
    /// the first is entered again, and is kept in a file.
    #[test]
    fn what_is_known_follows_from_square_to_square() {
        let n = 10 * TILE;
        let mut k = Know::new(n);
        let clear = |far: f64| -> Vec<u8> {
            (0..n * n)
                .map(|k| {
                    let d = ((k % n) as f64 - 400.0).hypot((k / n) as f64 - 250.0);
                    if d < far { 255 } else { 0 }
                })
                .collect()
        };
        k.stand(8.0, 5.0, &clear(60.0), &vec![0; n * n]);
        k.look([20000.0, 3200.0, 480.0]);
        let mut a = Atlas::new(None);
        a.put(&k, 20, 30);
        assert_eq!(a.window(20, 30, n), [k.kept(), &k.best]);
        // 2 km further east: the same cells, 100 columns to the left
        let [next, _] = a.window(22, 30, n);
        let at = |v: &[u8], i: usize, j: usize| v[j * n + i];
        assert!((0..n * (n - 100)).all(|q| {
            let (i, j) = (q % (n - 100), q / (n - 100));
            j >= n || at(&next, i, j) == at(k.kept(), i + 100, j)
        }));
        assert!(at(&next, 300, 250) > 0);
        assert!(a.window(40, 30, n).iter().flatten().all(|&v| v == 0));
        let text = serde_json::to_string(&a.keep()).unwrap();
        let mut b = Atlas::new(None);
        b.recall(&serde_json::from_str(&text).unwrap()).unwrap();
        assert_eq!(b.window(20, 30, n)[0], k.kept());
        assert!(unrolled(&vec![(1, usize::MAX), (1, 2)], 5).is_err());
    }
}
