//! The cliffs as the map draws them, in small squares of 4 m: they and nothing else stop the walk
//! (user, 24 and 31 Dec). What is drawn cannot be crossed, what is blank can.

use crate::mapdraw::{self, Cover, Opts};
use crate::walk::CELL;

/// Small squares a side of a cell of 20 m.
pub const SIDE: usize = 5;
/// A whole cell of cliff.
const FULL: u32 = (1 << (SIDE * SIDE)) - 1;

/// The cliffs drawn on each cell: a bit for each of its small squares, row by row.
pub fn crags(cv: &Cover) -> Vec<u32> {
    let n = cv.n;
    let o = Opts {
        mpp: CELL / SIDE as f64,
        ground_symbols: true,
        labels: false,
        serial: false,
        js: false,
        paper: false,
        unlit: true,
        contours: false,
        masses: false,
        woods: false,
        cliffs: true,
        live: false,
        plants: false,
    };
    let (rgb, px) = mapdraw::draw(&mut cv.crop(0, 0, n), n as f64 * CELL / 1000.0, &o, None);
    let mut out = vec![0u32; n * n];
    for (q, p) in rgb.as_chunks::<3>().0.iter().enumerate() {
        let (x, y) = (q % px, q / px);
        out[y / SIDE * n + x / SIDE] |= u32::from(p[0] > 0) << (y % SIDE * SIDE + x % SIDE);
    }
    out
}

/// The share of each cell that they take, 0 to 255.
pub fn shares(crags: &[u32]) -> Vec<u8> {
    let share = |v: &u32| ((v & FULL).count_ones() * 255 / FULL.count_ones()) as u8;
    crags.iter().map(share).collect()
}

/// Whether a point, in cells from the corner of a square of `n` cells, is on a cliff.
pub fn on(crags: &[u32], n: usize, p: [f64; 2]) -> bool {
    let c = |v: f64| ((v * SIDE as f64).max(0.0) as usize).min(n * SIDE - 1);
    let (x, y) = (c(p[0]), c(p[1]));
    crags[y / SIDE * n + x / SIDE] >> (y % SIDE * SIDE + x % SIDE) & 1 == 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn the_cliffs_are_those_drawn() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sandbox/testmap");
        let cv = Cover::read(&dir, None).unwrap().crop(80, 230, 100);
        let all = crags(&cv);
        assert_eq!(shares(&all), mapdraw::cliffs(&cv));
        let part = |v: &&u32| **v != 0 && **v != FULL;
        assert!(all.iter().filter(part).count() > 100);
        // a point is on a cliff as its small square is
        let k = all.iter().position(|v| part(&v)).unwrap();
        for b in 0..SIDE * SIDE {
            let at = |c: usize, i: usize| c as f64 + (i as f64 + 0.5) / SIDE as f64;
            let p = [at(k % 100, b % SIDE), at(k / 100, b / SIDE)];
            assert_eq!(on(&all, 100, p), all[k] >> b & 1 == 1);
        }
    }
}
