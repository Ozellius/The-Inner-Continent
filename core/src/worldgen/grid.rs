//! Reads of the 100 m pass at a place given in km, and the lists kept by tile of 1 km: what the
//! landforms, the cold land, the relics and the valleys share.

use super::cover::lin;
use super::global::{Global, cubic};

/// A 100 m field at a point, bilinear.
pub(super) fn linear(g: &Global, v: &[f32], x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    lin(v, g.n, x / gk - 0.5, y / gk - 0.5)
}

/// Ground height at a point, km, smooth between the 100 m cells.
pub(super) fn height(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    cubic(&g.e, g.n, x / gk - 0.5, y / gk - 0.5)
}

/// Which way the ground rises, over `h` km.
pub(super) fn grad(g: &Global, x: f64, y: f64, h: f64) -> (f64, f64) {
    (
        (height(g, x + h, y) - height(g, x - h, y)) / (2.0 * h),
        (height(g, x, y + h) - height(g, x, y - h)) / (2.0 * h),
    )
}

/// The 100 m cell under a point.
pub(super) fn cell_of(g: &Global, x: f64, y: f64) -> usize {
    let gk = g.m / 1000.0;
    let i = ((x / gk).max(0.0) as usize).min(g.n - 1);
    let j = ((y / gk).max(0.0) as usize).min(g.n - 1);
    j * g.n + i
}

/// Water (sea or lake) within `r` km of a point, at the 100 m cells.
pub(super) fn water_near(g: &Global, x: f64, y: f64, r: f64) -> bool {
    [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)]
        .iter()
        .any(|&(dx, dy)| {
            let k = cell_of(g, x + dx, y + dy);
            g.sea[k] != 0 || g.lake[k] != 0
        })
}

/// The tile under a point, on a map of `nt` tiles a side.
pub(super) fn tile_of(nt: usize, x: f64, y: f64) -> usize {
    let ti = (x.max(0.0) as usize).min(nt - 1);
    let tj = (y.max(0.0) as usize).min(nt - 1);
    tj * nt + ti
}

/// Lists item `q` in every tile its box [x0, y0, x1, y1] touches.
pub(super) fn mark(index: &mut [Vec<u32>], nt: usize, q: u32, b: [f64; 4]) {
    let c = |v: f64| (v.max(0.0) as usize).min(nt - 1);
    for tj in c(b[1])..=c(b[3]) {
        for ti in c(b[0])..=c(b[2]) {
            let l = &mut index[tj * nt + ti];
            if l.last() != Some(&q) {
                l.push(q);
            }
        }
    }
}
