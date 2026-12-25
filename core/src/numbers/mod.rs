//! The altitude numbers of the big paper map (`place`) and of the 20 m map, the test map and the
//! live view (`place_live`) (user, 25 Dec; the style is that of the v70 entry of the design
//! reference): written along the contours, sparse, the top of the figures uphill.
//!
//! The pictures are not touched: this module only says where the numbers go, and the viewers
//! (client/src/paper.ts, client/src/skymap.ts) write them, sharp at any zoom. Each number has the
//! zoom it appears from; closer views keep the numbers of the farther ones and add more between
//! them. A number goes only where the map shows its contour, on a fairly straight stretch, where
//! the lines are far enough apart to leave it readable.

use crate::sites::par::par_map;

/// Stamp of this module's code (core/build.rs): kept numbers are placed again when it changes.
pub const STAMP: &str = env!("NUMBERS_STAMP");

/// Side of a cell and of a pixel of the paper map, km.
const CELL: f64 = 0.02;
/// Zooms (screen pixels a map pixel) at which more numbers appear.
const ZOOMS: [f64; 8] = [0.6, 0.85, 1.2, 1.7, 2.4, 3.4, 4.8, 6.8];
/// The same on the 20 m map (screen pixels a cell), from the whole 10 km to the closest view.
const ZOOMS_LIVE: [f64; 12] = [
    0.9, 1.3, 1.8, 2.6, 3.6, 5.0, 7.0, 10.0, 15.0, 22.0, 33.0, 50.0,
];
/// Least distance between two numbers on screen, pixels; and for a number on an ordinary
/// contour, which only fills the country without index contours.
const APART: f64 = 150.0;
const APART_THIN: f64 = 200.0;
/// Metres between the contours of the 20 m map, and between its index ones
/// (client/src/skymap.ts).
const LIVE: (i32, i32) = (20, 100);
/// Least distance between index contours at a number of the 20 m map, screen pixels: it hides
/// the ordinary ones it covers.
const ROOM_INDEX: f64 = 16.0;
/// Least distance on each side of an ordinary contour with a number, on the 20 m map.
const ROOM_THIN: f64 = 8.0;
/// Rise over run from which the 20 m map draws no contours (client/src/skymap.ts), less a margin.
const STEEP: f64 = 1.1;
/// Half the height of the figures with a little air, screen pixels.
const TALL: f64 = 6.0;
/// Width of a figure and of the gap at both ends of a number, screen pixels (the text of
/// client/src/paper.ts).
const FIGURE: f64 = 6.6;
const GAP: f64 = 3.0;
/// Least distance between neighbouring contours at a number, screen pixels.
const ROOM: f64 = 5.0;
/// How far the contour may leave the straight line of its number, screen pixels.
const BEND: f64 = 1.8;
/// Share of the contour's points under a number that the picture must show.
const SHOWN: f64 = 0.8;

/// One number: its middle in map pixels, its turn in degrees, the altitude in metres, the zoom it
/// appears from, the kind of contour (0 brown, 1 grey on rock, 2 blue on ice) and the colour of
/// the ground round it, which hides the line behind the figures.
#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub x: f64,
    pub y: f64,
    pub turn: f64,
    pub alt: i32,
    pub zoom: f64,
    pub ink: u8,
    pub ground: [u8; 3],
}

/// The heights of a world (km, `n` cells a side), read as the map drawing reads them: a cubic
/// B-spline through the cells.
struct Land<'a> {
    e: &'a [f32],
    n: usize,
}

impl Land<'_> {
    /// Height, and its slope to the east and to the south, at a point in map pixels.
    fn at(&self, x: f64, y: f64) -> (f64, f64, f64) {
        let w = |t: f64| {
            let a = 1.0 - t;
            [
                a * a * a / 6.0,
                (3.0 * t * t * t - 6.0 * t * t + 4.0) / 6.0,
                (-3.0 * t * t * t + 3.0 * t * t + 3.0 * t + 1.0) / 6.0,
                t * t * t / 6.0,
            ]
        };
        let d = |t: f64| {
            let a = 1.0 - t;
            [
                -a * a / 2.0,
                (3.0 * t * t - 4.0 * t) / 2.0,
                (-3.0 * t * t + 2.0 * t + 1.0) / 2.0,
                t * t / 2.0,
            ]
        };
        let (fx, fy) = (x - 0.5, y - 0.5);
        let (i, j) = (fx.floor(), fy.floor());
        let (wx, wy, dx, dy) = (w(fx - i), w(fy - j), d(fx - i), d(fy - j));
        let n1 = self.n as i64 - 1;
        let (mut h, mut gx, mut gy) = (0.0, 0.0, 0.0);
        for b in 0..4 {
            for a in 0..4 {
                let (p, q) = (i as i64 - 1 + a as i64, j as i64 - 1 + b as i64);
                let v =
                    f64::from(self.e[q.clamp(0, n1) as usize * self.n + p.clamp(0, n1) as usize]);
                h += wx[a] * wy[b] * v;
                gx += dx[a] * wy[b] * v;
                gy += wx[a] * dy[b] * v;
            }
        }
        (h, gx / CELL, gy / CELL)
    }

    /// The nearest point of the contour `level` from a point close to it.
    fn onto(&self, mut x: f64, mut y: f64, level: f64) -> Option<(f64, f64)> {
        for _ in 0..4 {
            let (h, gx, gy) = self.at(x, y);
            let g2 = gx * gx + gy * gy;
            if g2 < 1e-6 {
                return None;
            }
            let s = ((level - h) / g2 / CELL).clamp(-1.0 / g2.sqrt(), 1.0 / g2.sqrt());
            x += gx * s;
            y += gy * s;
        }
        ((self.at(x, y).0 - level).abs() < 5e-4).then_some((x, y))
    }

    /// The contour followed from a point, `half` map pixels each way, a point every half pixel.
    fn follow(&self, x: f64, y: f64, level: f64, half: f64) -> Option<Vec<(f64, f64)>> {
        // (at least four points each way, in the closest views)
        let step = if half < 1.0 { half / 4.0 } else { 0.5 };
        let steps = (half / step).ceil() as usize;
        let side = self.n as f64;
        let go = |sign: f64| {
            let (mut p, mut out) = ((x, y), Vec::with_capacity(steps));
            for _ in 0..steps {
                let (_, gx, gy) = self.at(p.0, p.1);
                let g = gx.hypot(gy);
                if g < 1e-3 {
                    return None;
                }
                p = self.onto(
                    p.0 - gy / g * sign * step,
                    p.1 + gx / g * sign * step,
                    level,
                )?;
                if p.0 < 2.0 || p.1 < 2.0 || p.0 > side - 2.0 || p.1 > side - 2.0 {
                    return None;
                }
                out.push(p);
            }
            Some(out)
        };
        let mut line = go(-1.0)?;
        line.reverse();
        line.push((x, y));
        line.extend(go(1.0)?);
        Some(line)
    }
}

/// How bright a colour is, 0 to 255.
fn light(c: [u8; 3]) -> f64 {
    0.3 * f64::from(c[0]) + 0.59 * f64::from(c[1]) + 0.11 * f64::from(c[2])
}

/// The colour of the ground round a line, and the contour's kind, when the picture shows the
/// line under it.
fn shown(line: &[(f64, f64)], pic: &impl Fn(i64, i64) -> [u8; 3]) -> Option<([u8; 3], u8)> {
    let mut round = Vec::new();
    for &(x, y) in line.iter().step_by(2) {
        let (i, j) = (x.floor() as i64, y.floor() as i64);
        for b in -3..=3 {
            for a in -3..=3 {
                round.push(pic(i + a, j + b));
            }
        }
    }
    // (the lines are darker than the ground: the ground is taken a little over the middle)
    round.sort_by(|a, b| light(*a).total_cmp(&light(*b)));
    let ground = round[round.len() * 6 / 10];
    let warm = |c: [u8; 3]| (f64::from(c[0]) - f64::from(c[2])) / light(c).max(1.0);
    let mut seen = Vec::new();
    for &(x, y) in line {
        let (i, j) = (x.floor() as i64, y.floor() as i64);
        let c = (-1..=1)
            .flat_map(|b| (-1..=1).map(move |a| (a, b)))
            .map(|(a, b)| pic(i + a, j + b))
            .min_by(|a, b| light(*a).total_cmp(&light(*b)))?;
        if light(c) < 0.93 * light(ground) {
            seen.push(warm(c) - warm(ground));
        }
    }
    if seen.is_empty() || (seen.len() as f64) < SHOWN * line.len() as f64 {
        return None;
    }
    // a brown line is warmer than its ground, the grey of rock is not; blue is a contour on ice
    // only, elsewhere it is water
    seen.sort_by(f64::total_cmp);
    let ink = match seen[seen.len() / 2] {
        v if v > 0.05 => 0,
        _ if ground[2] >= ground[0] => 2,
        // (a river is far colder than rock)
        v if v > -0.12 && v + warm(ground) > -0.02 => 1,
        _ => return None,
    };
    Some((ground, ink))
}

/// A place a number could go: a cell a contour crosses.
#[derive(Clone, Copy)]
struct Spot {
    x: f32,
    y: f32,
    /// altitude, m; whether the contour is an index one
    alt: i16,
    index: bool,
    /// metres between contours here
    every: u8,
    /// a poor place: only where no other is near (trees over the contours)
    poor: bool,
    order: u32,
}

/// The numbers of a world of `n` x `n` cells of heights `e` (km). `fine` says where the map draws
/// contours every 10 m (index 50 m) instead of 50 (index 250); `pic` reads the paper map.
pub fn place(
    e: &[f32],
    n: usize,
    fine: impl Fn(f64, f64) -> bool + Sync,
    pic: impl Fn(i64, i64) -> [u8; 3],
) -> Vec<Number> {
    // the 100 m blocks where the contours are finer, as the map drawing reads them
    let nb = n.div_ceil(5);
    let blocks: Vec<usize> = (0..nb).collect();
    let finer: Vec<bool> = par_map(&blocks, |&bj| {
        let at = |b: usize| (b * 5 + 2) as f64 * CELL;
        (0..nb).map(|bi| fine(at(bi), at(bj))).collect::<Vec<_>>()
    })
    .concat();
    let steps = |i: usize, j: usize| {
        if finer[j / 5 * nb + i / 5] {
            (10, 50)
        } else {
            (50, 250)
        }
    };
    // (where contours are fine, the index ones are enough)
    let spots = spots(e, n, steps, |s| s.every != 10 || s.index);
    let room = |_: &Spot, gap: f64| gap >= ROOM;
    spread(&Land { e, n }, spots, &ZOOMS, room, |line, _| {
        shown(line, &pic)
    })
}

/// The numbers of a 20 m map of `n` x `n` cells of heights `e` (km), whose contours the graphics
/// card draws (client/src/skymap.ts): zooms in screen pixels a cell; the page chooses the colours.
/// `bare` tells the cells without contours (water, cliffs), `poor` those with trees over them.
pub fn place_live(e: &[f32], n: usize, bare: &[bool], poor: &[bool]) -> Vec<Number> {
    let mut spots = spots(e, n, |_, _| LIVE, |_| true);
    for s in &mut spots {
        s.poor = poor[s.y as usize * n + s.x as usize];
    }
    spots.sort_by_key(|s| (!s.index, s.poor, s.order));
    let land = Land { e, n };
    let room = |s: &Spot, gap: f64| {
        if s.index {
            gap * f64::from(LIVE.1 / LIVE.0) >= ROOM_INDEX
        } else {
            gap >= ROOM_THIN
        }
    };
    spread(&land, spots, &ZOOMS_LIVE, room, |line, zoom| {
        // (nothing without contours under the figures, nor right beside them)
        let r = (TALL / zoom).max(0.5);
        let clear = line.iter().all(|&(x, y)| {
            let (_, gx, gy) = land.at(x, y);
            let c = |v: f64| (v.max(0.0) as usize).min(n - 1);
            gx.hypot(gy) < STEEP
                && (c(y - r)..=c(y + r)).all(|j| (c(x - r)..=c(x + r)).all(|i| !bare[j * n + i]))
        });
        clear.then_some(([0; 3], 0))
    })
}

/// The places a number could go: every cell a contour crosses, the index contours first, each in
/// an order that has nothing to do with the place. `steps` gives the metres between contours and
/// between index contours at a cell.
fn spots(
    e: &[f32],
    n: usize,
    steps: impl Fn(usize, usize) -> (i32, i32) + Sync,
    kept: impl Fn(&Spot) -> bool + Sync,
) -> Vec<Spot> {
    let rows: Vec<usize> = (2..n.saturating_sub(3)).collect();
    let mut spots: Vec<Spot> = par_map(&rows, |&j| {
        let mut out = Vec::new();
        for i in 2..n - 3 {
            let (every, index) = steps(i, j);
            let m = |k: usize| f64::from(e[k]) * 1000.0;
            let (a, r, b) = (m(j * n + i), m(j * n + i + 1), m((j + 1) * n + i));
            let band = |v: f64| (v / f64::from(every)).floor() as i32;
            let other = if band(a) != band(r) { band(r) } else { band(b) };
            if band(a) == other {
                continue;
            }
            let alt = band(a).max(other) * every;
            let s = Spot {
                x: i as f32 + 0.75,
                y: j as f32 + 0.75,
                alt: alt as i16,
                index: alt % index == 0,
                every: every as u8,
                poor: false,
                order: mixed(i as u32, j as u32),
            };
            // (never the sea's own line)
            if alt > 0 && kept(&s) {
                out.push(s);
            }
        }
        out
    })
    .concat();
    spots.sort_by_key(|s| (!s.index, s.order));
    spots
}

/// Numbers on the spots, in their order, zoom after zoom. `room` tells whether the contours,
/// `gap` screen pixels apart, leave room for a number; `look` gives the ground's colour and the
/// kind of contour under a line at a zoom, or nothing where the map does not show it.
fn spread(
    land: &Land,
    spots: Vec<Spot>,
    zooms: &[f64],
    room: impl Fn(&Spot, f64) -> bool,
    look: impl Fn(&[(f64, f64)], f64) -> Option<([u8; 3], u8)>,
) -> Vec<Number> {
    let n = land.n;
    let mut out: Vec<Number> = Vec::new();
    for &zoom in zooms {
        // (in map pixels at this zoom)
        let apart = APART / zoom;
        let side = (n as f64 / apart).ceil() as usize + 1;
        let mut near: Vec<Vec<(f64, f64)>> = vec![Vec::new(); side * side];
        let square = |x: f64, y: f64| ((x / apart) as usize, (y / apart) as usize);
        for o in &out {
            let (a, b) = square(o.x, o.y);
            near[b * side + a].push((o.x, o.y));
        }
        for s in &spots {
            let (x, y) = (f64::from(s.x), f64::from(s.y));
            let least = if s.index { APART } else { APART_THIN } / zoom;
            let (a, b) = square(x, y);
            let r = (least / apart).ceil() as usize;
            let taken = (b.saturating_sub(r)..=(b + r).min(side - 1)).any(|q| {
                (a.saturating_sub(r)..=(a + r).min(side - 1)).any(|p| {
                    (near[q * side + p].iter()).any(|&(u, v)| (u - x).hypot(v - y) < least)
                })
            });
            if taken {
                continue;
            }
            let (_, gx, gy) = land.at(x, y);
            let rise = gx.hypot(gy);
            if !room(
                s,
                f64::from(s.every) / 1000.0 / rise.max(1e-6) / CELL * zoom,
            ) {
                continue;
            }
            let level = f64::from(s.alt) / 1000.0;
            let half = (f64::from(s.alt.ilog10() + 1) * FIGURE / 2.0 + GAP) / zoom;
            let Some(line) = (land.onto(x, y, level))
                .filter(|p| (p.0 - x).hypot(p.1 - y) < 3.0)
                .and_then(|p| land.follow(p.0, p.1, level, half))
            else {
                continue;
            };
            let (p, q) = (line[0], line[line.len() - 1]);
            let long = (q.0 - p.0).hypot(q.1 - p.1);
            if long < 1.9 * half {
                continue;
            }
            let (ux, uy) = ((q.0 - p.0) / long, (q.1 - p.1) / long);
            let off = |c: &(f64, f64)| (c.0 - p.0) * -uy + (c.1 - p.1) * ux;
            let (lo, hi) =
                (line.iter().map(off)).fold((0f64, 0f64), |(l, h), v| (l.min(v), h.max(v)));
            if (hi - lo) * zoom > BEND {
                continue;
            }
            let Some((ground, ink)) = look(&line, zoom) else {
                continue;
            };
            // on the middle of the stretch; the figures' top uphill
            let mid = (lo + hi) / 2.0;
            let (cx, cy) = ((p.0 + q.0) / 2.0 - uy * mid, (p.1 + q.1) / 2.0 + ux * mid);
            // (the up of a text turned so that it runs along (ux, uy) is (uy, -ux))
            let (_, gx, gy) = land.at(cx, cy);
            let (ux, uy) = if uy * gx - ux * gy < 0.0 {
                (-ux, -uy)
            } else {
                (ux, uy)
            };
            near[b * side + a].push((cx, cy));
            out.push(Number {
                x: cx,
                y: cy,
                turn: uy.atan2(ux).to_degrees(),
                alt: i32::from(s.alt),
                zoom,
                ink,
                ground,
            });
        }
    }
    out
}

/// A number with no visible order, from a cell.
fn mixed(i: u32, j: u32) -> u32 {
    let mut h = i.wrapping_mul(0x9E37_79B1) ^ j.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0xC2B2_AE3D);
    h ^ (h >> 13)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A round hill of 900 m, 10 km wide, on a map that draws its contours or not.
    fn hill(n: usize) -> Vec<f32> {
        (0..n * n)
            .map(|k| {
                let c = |v: usize| (v as f64 + 0.5 - n as f64 / 2.0) * CELL;
                (0.9 * (-(c(k % n).powi(2) + c(k / n).powi(2)) / 8.0).exp()) as f32
            })
            .collect()
    }

    fn drawn(e: &[f32], n: usize) -> impl Fn(i64, i64) -> [u8; 3] {
        move |x, y| {
            let at = |x: i64, y: i64| {
                let c = |v: i64| v.clamp(0, n as i64 - 1) as usize;
                (f64::from(e[c(y) * n + c(x)]) / 0.05).floor()
            };
            if at(x, y) != at(x + 1, y) || at(x, y) != at(x, y + 1) {
                [165, 118, 74]
            } else {
                [235, 230, 210]
            }
        }
    }

    #[test]
    fn numbers_lie_on_their_contour_with_their_top_uphill() {
        let n = 500;
        let e = hill(n);
        let all = place(&e, n, |_, _| false, drawn(&e, n));
        assert!(all.len() > 20, "{} numbers", all.len());
        assert!(all.iter().any(|o| o.alt % 250 == 0) && all.iter().any(|o| o.alt % 250 != 0));
        let land = Land { e: &e, n };
        for o in &all {
            let (h, gx, gy) = land.at(o.x, o.y);
            assert!((h * 1000.0 - f64::from(o.alt)).abs() < 12.0, "{o:?} at {h}");
            let (s, c) = o.turn.to_radians().sin_cos();
            // up the text, up the hill; and along the line
            let g = gx.hypot(gy);
            assert!((s * gx - c * gy) / g > 0.95, "{o:?}");
            assert_eq!((o.ink, o.ground), (0, [235, 230, 210]));
        }
    }

    #[test]
    fn numbers_keep_their_distance_at_every_zoom() {
        let n = 500;
        let e = hill(n);
        let all = place(&e, n, |_, _| false, drawn(&e, n));
        for (i, a) in all.iter().enumerate() {
            for b in &all[..i] {
                let d = (a.x - b.x).hypot(a.y - b.y) * a.zoom.max(b.zoom);
                assert!(d > 0.9 * APART, "{a:?} {b:?}: {d}");
            }
        }
    }

    #[test]
    fn no_number_where_the_map_draws_no_contour() {
        let n = 300;
        let e = hill(n);
        assert!(place(&e, n, |_, _| false, |_, _| [169, 208, 224]).is_empty());
    }

    #[test]
    fn the_20_m_map_numbers_every_100_m_first() {
        let n = 500;
        let e = hill(n);
        let none = vec![false; n * n];
        let all = place_live(&e, n, &none, &none);
        assert!(all.iter().all(|o| o.alt % 20 == 0 && o.alt > 0));
        let far: Vec<_> = all.iter().filter(|o| o.zoom < 2.0).collect();
        let index = far.iter().filter(|o| o.alt % 100 == 0).count();
        assert!(far.len() > 5 && 2 * index > far.len(), "{far:?}");
        assert!(all.iter().any(|o| o.zoom > 20.0));
        let land = Land { e: &e, n };
        for o in &all {
            let (h, gx, gy) = land.at(o.x, o.y);
            assert!((h * 1000.0 - f64::from(o.alt)).abs() < 6.0, "{o:?} at {h}");
            let (s, c) = o.turn.to_radians().sin_cos();
            assert!((s * gx - c * gy) / gx.hypot(gy) > 0.95, "{o:?}");
        }
    }

    #[test]
    fn no_number_on_water_and_few_under_trees() {
        let n = 500;
        let e = hill(n);
        let west: Vec<bool> = (0..n * n).map(|k| k % n < n / 2).collect();
        let none = vec![false; n * n];
        let half = |v: &[Number]| v.iter().filter(|o| o.x < n as f64 / 2.0).count();
        let dry = place_live(&e, n, &west, &none);
        assert!(half(&dry) == 0 && dry.len() > 20);
        // trees do not empty their side: the numbers there only come last
        let wooded = place_live(&e, n, &none, &west);
        assert!(half(&wooded) > 20);
    }

    #[test]
    fn finer_contours_are_numbered_every_50_m() {
        let n = 500;
        let e: Vec<f32> = hill(n).iter().map(|h| h / 9.0).collect();
        let all = place(
            &e,
            n,
            |_, _| true,
            |x, y| {
                let at = |x: i64, y: i64| {
                    let c = |v: i64| v.clamp(0, n as i64 - 1) as usize;
                    (f64::from(e[c(y) * n + c(x)]) / 0.01).floor()
                };
                if at(x, y) != at(x + 1, y) || at(x, y) != at(x, y + 1) {
                    [168, 124, 82]
                } else {
                    [235, 230, 210]
                }
            },
        );
        assert!(all.iter().any(|o| o.alt == 50), "{all:?}");
    }
}
