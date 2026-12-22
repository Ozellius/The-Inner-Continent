//! Cliff cells: the faces the map draws (tools/parity/cover_draw.mjs, "the face"): bare rock or
//! scree steeper than the cliff slope (a little less in high mountains), or a cap's cliff (mesas)
//! steeper than the cap slope, up to its top edge. They block paths and hold the plants and
//! animals of cliffs; the climbing walls on them are found in `walls`.

use super::land::Land;
use super::par::par_map;
use crate::worldgen::tile::{CELL_KM, DRY};

/// The height gradient at a cell (not on the map edge), km per km.
pub fn slope(l: &Land, x: usize, y: usize) -> (f64, f64) {
    let n = l.side;
    let e = |a: usize, b: usize| f64::from(l.e[b * n + a]);
    let gx = (e(x + 1, y) - e(x - 1, y)) / (2.0 * CELL_KM);
    let gy = (e(x, y + 1) - e(x, y - 1)) / (2.0 * CELL_KM);
    (gx, gy)
}

/// The cliff cells.
pub fn mask(l: &Land, r: &super::rules::Cliff) -> Vec<bool> {
    let n = l.side;
    let rows: Vec<usize> = (1..n - 1).collect();
    let mut mask = vec![false; n * n];
    let part = par_map(&rows, |&y| {
        (1..n - 1)
            .filter(|&x| {
                let k = y * n + x;
                if l.water[k] != DRY || l.ground[k] == 3 {
                    return false;
                }
                let (gx, gy) = slope(l, x, y);
                let sl = gx.hypot(gy);
                let rocky = l.ground[k] == 1 || l.ground[k] == 2;
                let lim = if l.high_at(k) { r.slope_high } else { r.slope };
                if rocky && sl >= lim {
                    return true;
                }
                let cap = [k, k + 1, k - 1, k + n, k - n]
                    .iter()
                    .map(|&j| l.cap[j])
                    .find(|&c| c > 0.0);
                cap.is_some_and(|c| sl >= r.cap_slope && l.e[k] <= c + 0.0015)
            })
            .map(|x| y * n + x)
            .collect::<Vec<usize>>()
    });
    for k in part.into_iter().flatten() {
        mask[k] = true;
    }
    mask
}
