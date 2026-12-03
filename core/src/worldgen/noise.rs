//! Value noise of the Atlas world map (`h2`, `vn`, `fbm`, `rid` in biomes.html, overview part).
//!
//! These are pure functions of position and seed: no random stream is used, so they can be
//! called anywhere and in any order without changing other values.

use super::js::sin;

/// A pseudo-random value in [0, 1) for a grid corner (i, j) and a seed s.
pub fn h2(i: f64, j: f64, s: f64) -> f64 {
    let x = sin(i * 127.1 + j * 311.7 + s * 74.7) * 43758.5453;
    x - x.floor()
}

/// Smooth value noise at (x, y): the four corner values blended with an S-curve.
pub fn vn(x: f64, y: f64, s: f64) -> f64 {
    let i = x.floor();
    let j = y.floor();
    let mut u = x - i;
    let mut v = y - j;
    u = u * u * (3.0 - 2.0 * u);
    v = v * v * (3.0 - 2.0 * v);
    let a = h2(i, j, s);
    let b = h2(i + 1.0, j, s);
    let c = h2(i, j + 1.0, s);
    let d = h2(i + 1.0, j + 1.0, s);
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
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
