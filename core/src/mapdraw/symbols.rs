//! The small signs the map draws at a place, in ink with a thin pale edge (user, 31 Dec): the
//! chevrons of the sinkholes, and the strokes the others are made of. `sc` is the size of a symbol
//! of the map, in pixels (`D::sc`).

use super::draw::{Pic, Rgb};
use super::js;

pub(super) const INK: Rgb = [43.0, 38.0, 34.0];
/// Water that goes underground.
pub(super) const SINKS: Rgb = [36.0, 104.0, 168.0];
pub(super) const HALO: Rgb = [222.0, 219.0, 207.0];

type Pt = (f64, f64);

/// A lone block of rock, round its middle: its outline, its lit top, the edge between them.
pub(super) const BLOCK: [Pt; 8] = [
    (-0.94, 0.56),
    (-0.86, -0.12),
    (-0.42, -0.72),
    (0.22, -0.8),
    (0.8, -0.34),
    (1.0, 0.36),
    (0.74, 0.66),
    (-0.94, 0.56),
];
pub(super) const BLOCK_TOP: [Pt; 6] = [
    (-0.86, -0.12),
    (-0.42, -0.72),
    (0.22, -0.8),
    (0.8, -0.34),
    (0.18, -0.04),
    (-0.86, -0.12),
];
pub(super) const BLOCK_RIDGE: [Pt; 4] =
    [(-0.86, -0.12), (0.18, -0.04), (0.8, -0.34), (0.18, -0.04)];

/// The width of the signs' lines, px.
pub(super) fn pen(sc: f64) -> f64 {
    0.9 + 0.26 * sc
}

/// Half the width of a chevron, px.
pub(super) fn chevron_size(sc: f64) -> f64 {
    2.2f64.max(1.25 * sc)
}

/// A line through these points, `wide` px, soft at its edges.
pub(super) fn stroke(pic: &mut Pic, pts: &[Pt], wide: f64, col: Rgb) {
    let out = wide / 2.0 + 1.0;
    let min = |f: fn(&Pt) -> f64| pts.iter().map(f).fold(f64::INFINITY, f64::min);
    let max = |f: fn(&Pt) -> f64| pts.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
    let (x0, x1) = ((min(|p| p.0) - out).floor(), (max(|p| p.0) + out).ceil());
    let (y0, y1) = ((min(|p| p.1) - out).floor(), (max(|p| p.1) + out).ceil());
    for y in y0 as i64..=y1 as i64 {
        for x in x0 as i64..=x1 as i64 {
            let (x, y) = (x as f64, y as f64);
            let mut d = f64::INFINITY;
            for s in pts.windows(2) {
                let ((ax, ay), (bx, by)) = (s[0], s[1]);
                let (dx, dy) = (bx - ax, by - ay);
                let t = ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(1e-12);
                let t = t.clamp(0.0, 1.0);
                d = d.min(js::hypot(ax + t * dx - x, ay + t * dy - y));
            }
            let a = (wide / 2.0 + 0.5 - d).clamp(0.0, 1.0);
            if a > 0.0 {
                pic.put(x, y, col, a);
            }
        }
    }
}

/// The inside of a closed line.
pub(super) fn fill(pic: &mut Pic, pts: &[Pt], col: Rgb) {
    let min = |f: fn(&Pt) -> f64| pts.iter().map(f).fold(f64::INFINITY, f64::min);
    let max = |f: fn(&Pt) -> f64| pts.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
    for y in min(|p| p.1).floor() as i64..=max(|p| p.1).ceil() as i64 {
        for x in min(|p| p.0).floor() as i64..=max(|p| p.0).ceil() as i64 {
            let (x, y) = (x as f64, y as f64);
            let crossed = pts.windows(2).filter(|s| {
                let ((ax, ay), (bx, by)) = (s[0], s[1]);
                (ay > y) != (by > y) && x < ax + (bx - ax) * (y - ay) / (by - ay)
            });
            if crossed.count() % 2 == 1 {
                pic.put(x, y, col, 1.0);
            }
        }
    }
}

/// Ground that goes down: a sinkhole in ink, water that sinks in blue.
pub(super) fn chevron(pic: &mut Pic, x: f64, y: f64, sc: f64, col: Rgb) {
    let r = chevron_size(sc);
    let v = [
        (x - r, y - 0.45 * r),
        (x, y + 0.55 * r),
        (x + r, y - 0.45 * r),
    ];
    stroke(pic, &v, pen(sc) + 2.0, HALO);
    stroke(pic, &v, pen(sc), col);
}
