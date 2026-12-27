//! Value noise of the Atlas world map (`h2`, `vn`, `fbm`, `rid` in biomes.html, overview part).
//!
//! These are pure functions of position and seed: no random stream is used, so they can be
//! called anywhere and in any order without changing other values.

use super::js::{floor, sin};
use std::cell::Cell;

/// A pseudo-random value in [0, 1) for a grid corner (i, j) and a seed s.
pub fn h2(i: f64, j: f64, s: f64) -> f64 {
    let x = sin(i * 127.1 + j * 311.7 + s * 74.7) * 43758.5453;
    x - floor(x)
}

/// A grid square of a noise: its corner (i, j) and seed, and what `vn` blends, worked out from
/// the four corner values.
#[derive(Clone, Copy)]
struct Square {
    i: f64,
    j: f64,
    s: f64,
    /// a, b - a, c - a, a - b - c + d
    v: [f64; 4],
}

/// How many squares each thread keeps (2 to this power).
const KEPT: u32 = 11;

thread_local! {
    /// The squares read last, each at the place its corner and seed give it: the cells of a map
    /// ask for the same ones over and over, and a corner value costs a sine.
    static SQUARES: [Cell<Square>; 1 << KEPT] = const {
        [const { Cell::new(Square { i: f64::NAN, j: 0.0, s: 0.0, v: [0.0; 4] }) }; 1 << KEPT]
    };
}

/// What `vn` blends in the grid square (i, j) of seed s.
#[inline]
fn square(i: f64, j: f64, s: f64) -> [f64; 4] {
    let key = (i as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (j as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ s.to_bits().wrapping_mul(0x1656_67B1_9E37_79F9);
    let place = (key.wrapping_mul(0xFF51_AFD7_ED55_8CCD) >> (64 - KEPT)) as usize;
    SQUARES.with(|kept| {
        let q = kept[place].get();
        if q.i == i && q.j == j && q.s == s {
            return q.v;
        }
        let a = h2(i, j, s);
        let b = h2(i + 1.0, j, s);
        let c = h2(i, j + 1.0, s);
        let d = h2(i + 1.0, j + 1.0, s);
        let v = [a, b - a, c - a, a - b - c + d];
        kept[place].set(Square { i, j, s, v });
        v
    })
}

/// Smooth value noise at (x, y): the four corner values blended with an S-curve.
pub fn vn(x: f64, y: f64, s: f64) -> f64 {
    let i = floor(x);
    let j = floor(y);
    let mut u = x - i;
    let mut v = y - j;
    u = u * u * (3.0 - 2.0 * u);
    v = v * v * (3.0 - 2.0 * v);
    let q = square(i, j, s);
    q[0] + q[1] * u + q[2] * v + q[3] * u * v
}

/// Fractal noise: `o` layers of value noise, each twice as fine and half as strong.
pub fn fbm(x: f64, y: f64, s: f64, o: u32) -> f64 {
    let (mut t, mut a, mut f, mut n) = (0.0, 0.5, 1.0, 0.0);
    for k in 0..o {
        t += a * vn(x * f, y * f, s + f64::from(k) * 17.0);
        n += a;
        a *= 0.5;
        f *= 2.0;
    }
    t / n
}

/// Ridged fractal noise: sharp crests where the noise crosses its middle value.
pub fn rid(x: f64, y: f64, s: f64, o: u32) -> f64 {
    let (mut t, mut a, mut f, mut n) = (0.0, 0.5, 1.0, 0.0);
    for k in 0..o {
        t += a * (1.0 - (2.0 * vn(x * f, y * f, s + f64::from(k) * 31.0) - 1.0).abs());
        n += a;
        a *= 0.5;
        f *= 2.0;
    }
    t / n
}

/// The point read by the grid-free noises: bent by up to a quarter of a cell. Value noise draws
/// straight ridges and lens shapes along its square grid (its corners joined two by two), which
/// showed on flat ground as east-west and north-south steps, contours and clearings (v8).
fn bent(x: f64, y: f64, s: f64) -> (f64, f64) {
    (
        x + 0.5 * (vn(x / 0.9, y / 0.9, s + 0.37) - 0.5),
        y + 0.5 * (vn(x / 0.9 + 9.0, y / 0.9, s + 0.61) - 0.5),
    )
}

/// The direction (cosine, sine) of each layer's grid in the grid-free noises: no two line up.
const TURNS: [(f64, f64); 4] = [
    (0.866_025_4, 0.5),
    (0.267_498_8, 0.963_558_2),
    (0.955_336_5, -0.295_520_2),
    (0.698_4, 0.715_706_6),
];

/// `fbm` without its grid's directions: same range and grain (v8).
pub fn fbm_free(x: f64, y: f64, s: f64, o: u32) -> f64 {
    layers(x, y, s, o, 17.0, |v| v)
}

/// `rid` without its grid's directions: same range and grain, winding crests (v8).
pub fn rid_free(x: f64, y: f64, s: f64, o: u32) -> f64 {
    layers(x, y, s, o, 31.0, |v| 1.0 - (2.0 * v - 1.0).abs())
}

fn layers(x: f64, y: f64, s: f64, o: u32, ds: f64, g: impl Fn(f64) -> f64) -> f64 {
    let (x, y) = bent(x, y, s);
    let (mut t, mut a, mut f, mut n) = (0.0, 0.5, 1.0, 0.0);
    for k in 0..o {
        let (c, d) = TURNS[k as usize % 4];
        let (u, v) = ((x * c - y * d) * f, (x * d + y * c) * f);
        t += a * g(vn(u, v, s + f64::from(k) * ds));
        n += a;
        a *= 0.5;
        f *= 2.0;
    }
    t / n
}

/// An oriented texture that turns smoothly with its direction. Writing the texture as
/// `f(x cos a + y sin a, ...)` with a direction `a` that varies over the map makes far points
/// jump through the noise (at 50 km from the origin, 1° moves the point by 870 m), so it turns
/// to grit. Instead, `f(cos, sin)` is evaluated at the two fixed directions (every 7.5°) on
/// either side of `ang` and blended, and the blend keeps the texture's contrast around `mean`.
/// Directions are read modulo π.
pub fn steer(ang: f64, mean: f64, f: impl Fn(f64, f64) -> f64) -> f64 {
    use super::js::cos;
    const N: f64 = 24.0;
    let step = std::f64::consts::PI / N;
    let t = ang.rem_euclid(std::f64::consts::PI) / step;
    let i0 = t.floor();
    let w = t - i0;
    let (a0, a1) = ((i0 % N) * step, ((i0 + 1.0) % N) * step);
    let v = f(cos(a0), sin(a0)) * (1.0 - w) + f(cos(a1), sin(a1)) * w;
    mean + (v - mean) / ((1.0 - w) * (1.0 - w) + w * w).sqrt()
}

#[cfg(test)]
mod tests {
    use super::super::js::Stream;
    use super::*;

    #[test]
    fn a_kept_square_gives_the_same_noise() {
        // (far more squares than are kept, read again and again in a mixed order)
        let mut s = Stream::new(23.0);
        for _ in 0..60000 {
            let (x, y) = (90.0 * s.next() - 30.0, 70.0 * s.next() - 20.0);
            let sd = 101.0 + 17.0 * (4.0 * s.next()).floor();
            let (i, j) = (x.floor(), y.floor());
            let (u, v) = (x - i, y - j);
            let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
            let (a, b) = (h2(i, j, sd), h2(i + 1.0, j, sd));
            let (c, d) = (h2(i, j + 1.0, sd), h2(i + 1.0, j + 1.0, sd));
            let plain = a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
            assert_eq!(vn(x, y, sd), plain, "at {x} {y}, seed {sd}");
        }
    }
}
