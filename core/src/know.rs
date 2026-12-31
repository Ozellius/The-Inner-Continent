//! What the explorer sees and knows of the ground (design v65 to v69; user, 23 and 24 Dec): from
//! the ground in view (`see.rs`) and the distances of the moment (`sky.rs`), how clearly each
//! cell shows now, and the clearest it was ever seen, which stays on the map for good. Clarity:
//! 0 nothing, 1 big shapes, 2 map detail, 3 every symbol.

use crate::sites::par::par_map;
use crate::sky::Ranges;

/// Clarity 0 to 3 in a byte.
pub const UNIT: f64 = 84.0;
/// Unknown pockets of so few cells (2 ha) are cleared: they show as clearly as the ground around
/// them (user, 23 and 24 Dec; the prototype cleared 4 cells).
const POCKET: usize = 50;
/// Known ground of so few cells (1 ha) lost in the unknown is not drawn, though it is kept.
const SPECK: usize = 25;
/// The edge of the known ground is smoothed over so many cells each way, twice.
const ROUND: usize = 2;
/// The known ground ends at this cover (skymap.ts draws the line at .42).
const EDGE: u8 = 107;
/// The map detail and the symbols are drawn from these clarities on (user, 24 Dec: sharp edges,
/// no blur between the levels).
const DETAIL: u8 = (1.55 * UNIT) as u8 + 1;
const SYMBOLS: u8 = (2.5 * UNIT) as u8;
/// Metres of a cell.
const CELL: f64 = 20.0;

pub(crate) fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How clearly a cell shows, from its clarity in a byte: 0 nothing, 1 big shapes, 2 map detail,
/// 3 every symbol.
pub fn level(v: u8) -> u8 {
    u8::from(v > 0) + u8::from(v >= DETAIL) + u8::from(v >= SYMBOLS)
}

pub struct Know {
    n: usize,
    /// How clearly each cell shows now.
    pub now: Vec<u8>,
    /// The clearest each cell was ever seen, the cleared pockets filled in.
    pub best: Vec<u8>,
    /// The same without the pockets: only what was truly seen.
    seen: Vec<u8>,
    /// To draw: the ground known, known at map detail and known at every symbol, each with a
    /// smooth edge (0 to 255, the edge at 107).
    pub cover: Vec<u8>,
    pub detail: Vec<u8>,
    pub symbols: Vec<u8>,
    /// The cell the explorer stands on.
    at: usize,
    /// The cells in view: their number, how far each seems (m; 0 by one's feet) and the share of
    /// a level that the plants in between take away.
    view: Vec<(usize, f64, f64)>,
    stale: bool,
}

impl Know {
    pub fn new(n: usize) -> Know {
        let v = || vec![0; n * n];
        Know {
            n,
            now: v(),
            best: v(),
            seen: v(),
            cover: v(),
            detail: v(),
            symbols: v(),
            at: 0,
            view: Vec::new(),
            stale: true,
        }
    }

    /// The ground in view from a point, km from the square's corner: how clearly each cell shows
    /// (`Land::look`), and how much farther it seems.
    pub fn stand(&mut self, x: f64, y: f64, clear: &[u8], stretch: &[u8]) {
        let n = self.n;
        let (x0, y0) = (x * 1000.0 / CELL - 0.5, y * 1000.0 / CELL - 0.5);
        let c = |v: f64| v.round().clamp(0.0, n as f64 - 1.0) as usize;
        self.at = c(y0) * n + c(x0);
        self.stale = true;
        self.view = (clear.iter().enumerate())
            .filter(|v| *v.1 > 0)
            .map(|(k, &v)| {
                let d = ((k % n) as f64 - x0).hypot((k / n) as f64 - y0);
                // the distance is stretched by a slow noise, so the zones are never circles
                let far = d * CELL * (0.75 + 0.5 * f64::from(stretch[k]) / 255.0);
                let less = smooth(0.85, 0.5, f64::from(v) / 255.0);
                (k, if d <= 2.3 { 0.0 } else { far }, less)
            })
            .collect();
        self.now.fill(0);
    }

    /// Cells a side.
    pub fn side(&self) -> usize {
        self.n
    }

    pub fn forget(&mut self) {
        self.best.fill(0);
        self.seen.fill(0);
        self.stale = true;
    }

    /// Looks round with these distances (m): big shapes, map detail, every symbol.
    pub fn look(&mut self, [shapes, detail, symbols]: Ranges) {
        let mut more = self.stale;
        for &(k, m, less) in &self.view {
            let mut c = 3.0;
            if m > 0.0 {
                let there = 1.0 - smooth(0.75 * shapes, 1.15 * shapes, m);
                c = there
                    * (3.0
                        - smooth(0.75 * detail, 1.2 * detail, m)
                        - smooth(0.67 * symbols, 1.54 * symbols, m));
                // through plants, up to one level less, never below big shapes
                if c > 1.0 {
                    c = (c - less).max(1.0);
                }
            }
            let v = (c * UNIT).round() as u8;
            self.now[k] = v;
            if v > self.seen[k] {
                self.seen[k] = v;
                self.best[k] = self.best[k].max(v);
                more = true;
            }
        }
        if more {
            self.tidy();
        }
        self.stale = false;
    }

    /// What was truly seen, to keep with the game.
    pub fn kept(&self) -> &[u8] {
        &self.seen
    }

    /// Knows again what was kept, with the pockets as they were cleared (`best`).
    pub fn recall(&mut self, seen: &[u8], best: &[u8]) -> Result<(), String> {
        if seen.len() != self.n * self.n || best.len() != seen.len() {
            return Err("the known ground is of another map".into());
        }
        self.seen.copy_from_slice(seen);
        self.best.copy_from_slice(best);
        self.stale = true;
        Ok(())
    }

    /// Clears the small pockets of unknown, then draws the edges of the three levels.
    fn tidy(&mut self) {
        // (the pockets cleared before again too: the ground around them may show more clearly now)
        let mut pockets = vec![false; self.n * self.n];
        for k in self.small(|q| self.seen[q] == 0, POCKET) {
            pockets[k] = true;
        }
        for (k, p) in pockets.iter_mut().enumerate() {
            *p |= self.best[k] > 0 && self.seen[k] == 0;
        }
        let list = |v: &[bool]| (0..v.len()).filter(|&k| v[k]).collect::<Vec<_>>();
        self.fill(list(&pockets));
        // (rounding the edge shrinks some pockets under the limit: those are cleared as well)
        for turn in 0..3 {
            self.cover = self.round(1);
            let left = self.small(|q| self.cover[q] < EDGE, POCKET);
            if left.is_empty() {
                break;
            }
            self.fill(
                (left.iter().copied())
                    .filter(|&k| self.best[k] == 0)
                    .collect(),
            );
            if turn == 2 {
                for k in left {
                    self.cover[k] = self.cover[k].max(EDGE + 10);
                }
            }
        }
        let mut both = par_map(&[SYMBOLS, DETAIL], |&least| self.round(least)).into_iter();
        self.detail = both.next_back().unwrap_or_default();
        self.symbols = both.next().unwrap_or_default();
    }

    /// Fills cells from the known ground around them inward: each as clear as the mean of its
    /// known neighbours, never less than it was.
    fn fill(&mut self, mut open: Vec<usize>) {
        let n = self.n;
        let mut is_open = vec![false; n * n];
        for &k in &open {
            is_open[k] = true;
        }
        while !open.is_empty() {
            let mut ring = Vec::new();
            for &k in &open {
                let (i, j) = (k % n, k / n);
                let (mut sum, mut count) = (0.0, 0.0);
                for y in j.saturating_sub(1)..(j + 2).min(n) {
                    for x in i.saturating_sub(1)..(i + 2).min(n) {
                        let q = y * n + x;
                        if !is_open[q] && self.best[q] > 0 {
                            sum += f64::from(self.best[q]);
                            count += 1.0;
                        }
                    }
                }
                if count > 0.0 {
                    ring.push((k, (sum / count).round() as u8));
                }
            }
            if ring.is_empty() {
                break;
            }
            for (k, v) in ring {
                self.best[k] = self.best[k].max(v);
                is_open[k] = false;
            }
            open.retain(|&k| is_open[k]);
        }
    }

    /// The ground known at least this clearly, without its specks, its edge smoothed.
    fn round(&self, least: u8) -> Vec<u8> {
        let (n, best) = (self.n, &self.best);
        let mut v: Vec<f32> = (best.iter())
            .map(|&b| if b >= least { 255.0 } else { 0.0 })
            .collect();
        for k in self.small(|q| best[q] >= least, SPECK) {
            v[k] = 0.0;
        }
        // (inside the known ground, small dimmer pockets are drawn as clearly as around them)
        if least > 1 {
            for k in self.small(|q| v[q] == 0.0, POCKET) {
                v[k] = 255.0;
            }
        }
        let mut to = vec![0.0f32; n * n];
        let wide = (2 * ROUND + 1) as f32;
        for step in [1, n, 1, n] {
            for a in 0..n {
                let first = if step == 1 { a * n } else { a };
                let last = first + step * (n - 1);
                // a running sum along the row or the column; the border cells count again past
                // the end
                let mut t = v[first] * (ROUND + 1) as f32;
                t += (1..=ROUND).map(|d| v[first + step * d]).sum::<f32>();
                for b in 0..n {
                    let k = first + step * b;
                    to[k] = t / wide;
                    let on = if b + ROUND + 1 < n {
                        k + step * (ROUND + 1)
                    } else {
                        last
                    };
                    let off = if b >= ROUND { k - step * ROUND } else { first };
                    t += v[on] - v[off];
                }
            }
            std::mem::swap(&mut v, &mut to);
        }
        v.iter().map(|&v| v as u8).collect()
    }

    /// The cells of the patches of at most `most` cells where `is` holds (diagonals touch), but
    /// never the patch the explorer stands on.
    fn small(&self, is: impl Fn(usize) -> bool, most: usize) -> Vec<usize> {
        let n = self.n;
        // whether it holds; false once visited
        let mut left: Vec<bool> = (0..n * n).map(is).collect();
        let (mut queue, mut out) = (Vec::new(), Vec::new());
        for c in 0..n * n {
            if !std::mem::take(&mut left[c]) {
                continue;
            }
            queue.clear();
            queue.push(c);
            let (mut q, mut here) = (0, false);
            while q < queue.len() {
                let k = queue[q];
                q += 1;
                here |= k == self.at;
                let (i, j) = (k % n, k / n);
                for y in j.saturating_sub(1)..(j + 2).min(n) {
                    let row = y * n + i.saturating_sub(1)..y * n + (i + 2).min(n);
                    for (m, l) in row.clone().zip(&mut left[row]) {
                        if std::mem::take(l) {
                            queue.push(m);
                        }
                    }
                }
            }
            if queue.len() <= most && !here {
                out.extend(&queue);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = 100;
    const FAR: Ranges = [20000.0, 3200.0, 480.0];

    /// All the ground in view but for some cells.
    fn seen(hidden: &[(usize, usize)]) -> Know {
        let mut clear = vec![255u8; N * N];
        for (i, j) in hidden {
            clear[j * N + i] = 0;
        }
        let mut k = Know::new(N);
        k.stand(1.0, 1.0, &clear, &vec![128; N * N]);
        k.look(FAR);
        k
    }

    #[test]
    fn what_was_seen_stays_known() {
        let mut k = seen(&[]);
        let at = |i: usize, j: usize| j * N + i;
        // every symbol by one's feet, map detail farther
        assert_eq!(k.now[at(50, 50)], 252);
        assert!(
            (160..250).contains(&k.now[at(50, 5)]),
            "{}",
            k.now[at(50, 5)]
        );
        let before = k.best.clone();
        // the night falls: less shows now, nothing is forgotten
        k.look([250.0, 100.0, 40.0]);
        assert!(k.now[at(50, 5)] == 0 && k.best == before);
        // from elsewhere with nothing in view, the same
        k.stand(0.1, 0.1, &vec![0; N * N], &vec![128; N * N]);
        k.look(FAR);
        assert!(k.now.iter().all(|&v| v == 0) && k.best == before);
        // kept with a game, it comes back; forgotten, it goes
        let kept = k.kept().to_vec();
        k.forget();
        assert!(k.best.iter().all(|&v| v == 0));
        k.recall(&kept, &kept).unwrap();
        k.look(FAR);
        assert!(k.best == before && k.recall(&kept[1..], &kept).is_err());
    }

    #[test]
    fn small_pockets_are_cleared_and_large_ones_stay() {
        let block = |i: usize, j: usize, side: usize| {
            (0..side * side).map(move |q| (i + q % side, j + q / side))
        };
        let hidden: Vec<_> = block(10, 10, 6).chain(block(60, 70, 20)).collect();
        let k = seen(&hidden);
        // 36 cells: as clear as around them; 400 cells: unknown, with a smooth edge
        assert!(block(10, 10, 6).all(|(i, j)| k.best[j * N + i] > 80 && k.cover[j * N + i] > EDGE));
        assert!(block(60, 70, 20).all(|(i, j)| k.best[j * N + i] == 0));
        assert_eq!(k.cover[80 * N + 70], 0);
        let edge = (55..70).map(|i| k.cover[80 * N + i]);
        assert!(
            edge.clone().filter(|v| (1..255).contains(v)).count() >= 4,
            "{edge:?}"
        );
        // and a cleared pocket is not counted as seen
        assert_eq!(k.kept()[12 * N + 12], 0);
    }
}
