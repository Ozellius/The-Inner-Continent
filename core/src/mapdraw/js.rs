//! The arithmetic of the JavaScript drawing (tools/parity/cover_draw.mjs), reproduced to the
//! bit where it matters: the integer hash, value noise, `Math.round`, V8's `Math.hypot`, and the
//! fdlibm functions (through `libm`, as V8 uses fdlibm for sin, cos, exp and atan2).

/// JavaScript's ToInt32 for the values the drawing passes (finite, well inside 2^63).
#[inline]
pub fn i32of(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    (x.trunc() as i64) as i32
}

/// The drawing's integer hash of a grid point and a seed, in [0, 1).
#[inline]
pub fn hash(i: f64, j: f64, s: f64) -> f64 {
    hashi(i32of(i), i32of(j), i32of(s))
}

#[inline]
pub fn hashi(i: i32, j: i32, s: i32) -> f64 {
    let h = i
        .wrapping_mul(374_761_393)
        .wrapping_add(j.wrapping_mul(668_265_263))
        .wrapping_add(s.wrapping_mul(2_246_822_519u32 as i32));
    let hu = h as u32;
    let h = ((hu ^ (hu >> 13)) as i32).wrapping_mul(1_274_126_177);
    let hu = h as u32;
    f64::from(hu ^ (hu >> 16)) / 4_294_967_296.0
}

/// Smooth value noise on a unit grid.
#[inline]
pub fn vnoise(x: f64, y: f64, s: f64) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (x - i, y - j);
    let u = fx * fx * (3.0 - 2.0 * fx);
    let v = fy * fy * (3.0 - 2.0 * fy);
    let (ii, jj, ss) = (i32of(i), i32of(j), i32of(s));
    let a = hashi(ii, jj, ss);
    let b = hashi(ii.wrapping_add(1), jj, ss);
    let c = hashi(ii, jj.wrapping_add(1), ss);
    let d = hashi(ii.wrapping_add(1), jj.wrapping_add(1), ss);
    (a * (1.0 - u) + b * u) * (1.0 - v) + (c * (1.0 - u) + d * u) * v
}

/// Fractal sum of `oct` octaves of value noise.
#[inline]
pub fn fbm(x: f64, y: f64, s: f64, oct: u32) -> f64 {
    let (mut t, mut a, mut f, mut n) = (0.0, 0.5, 1.0, 0.0);
    for o in 0..oct {
        t += a * vnoise(x * f, y * f, s + f64::from(o) * 17.0);
        n += a;
        a *= 0.5;
        f *= 2.0;
    }
    t / n
}

/// Value noise read along a row of pixels: it keeps the corners of the grid square last read, so
/// the next pixel, most often in the same one, costs no hashing. The values are `vnoise`'s own.
#[derive(Clone, Copy, Default)]
pub struct Near {
    at: Option<(i32, i32, i32)>,
    c: [f64; 4],
}

impl Near {
    /// The hashes of the corners of a grid square: (i, j), (i + 1, j), (i, j + 1), both.
    #[inline]
    pub fn corners(&mut self, i: f64, j: f64, s: f64) -> [f64; 4] {
        let (i, j, s) = (i32of(i), i32of(j), i32of(s));
        if self.at != Some((i, j, s)) {
            self.at = Some((i, j, s));
            self.c = [(0, 0), (1, 0), (0, 1), (1, 1)]
                .map(|(a, b)| hashi(i.wrapping_add(a), j.wrapping_add(b), s));
        }
        self.c
    }
    /// `vnoise`.
    #[inline]
    pub fn vnoise(&mut self, x: f64, y: f64, s: f64) -> f64 {
        let (i, j) = (x.floor(), y.floor());
        let (fx, fy) = (x - i, y - j);
        let u = fx * fx * (3.0 - 2.0 * fx);
        let v = fy * fy * (3.0 - 2.0 * fy);
        let [a, b, c, d] = self.corners(i, j, s);
        (a * (1.0 - u) + b * u) * (1.0 - v) + (c * (1.0 - u) + d * u) * v
    }
}

/// `Near` for `N` noises of different seeds read at the same places.
#[derive(Clone, Copy)]
pub struct Nears<const N: usize> {
    at: Option<(i32, i32)>,
    c: [[f64; N]; 4],
}

impl<const N: usize> Default for Nears<N> {
    fn default() -> Self {
        Nears {
            at: None,
            c: [[0.0; N]; 4],
        }
    }
}

impl<const N: usize> Nears<N> {
    /// `vnoise` of each seed; the seeds must be the same at every call.
    #[inline]
    pub fn vnoise(&mut self, x: f64, y: f64, seeds: &[f64; N]) -> [f64; N] {
        let (i, j) = (x.floor(), y.floor());
        let (fx, fy) = (x - i, y - j);
        let u = fx * fx * (3.0 - 2.0 * fx);
        let v = fy * fy * (3.0 - 2.0 * fy);
        let at = (i32of(i), i32of(j));
        if self.at != Some(at) {
            self.at = Some(at);
            for (c, (a, b)) in self.c.iter_mut().zip([(0, 0), (1, 0), (0, 1), (1, 1)]) {
                *c = seeds.map(|s| hashi(at.0.wrapping_add(a), at.1.wrapping_add(b), i32of(s)));
            }
        }
        let [a, b, c, d] = &self.c;
        let mut out = [0.0; N];
        for q in 0..N {
            out[q] = (a[q] * (1.0 - u) + b[q] * u) * (1.0 - v) + (c[q] * (1.0 - u) + d[q] * u) * v;
        }
        out
    }
}

/// `fbm` of as many octaves, one `Near` each.
#[inline]
pub fn fbm_near(near: &mut [Near], x: f64, y: f64, s: f64) -> f64 {
    let (mut t, mut a, mut f, mut n) = (0.0, 0.5, 1.0, 0.0);
    for (o, near) in near.iter_mut().enumerate() {
        t += a * near.vnoise(x * f, y * f, s + o as f64 * 17.0);
        n += a;
        a *= 0.5;
        f *= 2.0;
    }
    t / n
}

/// `Math.round`: the nearest integer, halves up.
#[inline]
pub fn round(x: f64) -> f64 {
    let r = x.floor();
    if x - r >= 0.5 { r + 1.0 } else { r }
}

/// V8's `Math.hypot` of two values (normalised by the larger, Kahan-summed).
#[inline]
pub fn hypot(a: f64, b: f64) -> f64 {
    hypot_n(&[a, b])
}

/// V8's `Math.hypot` of any number of values.
pub fn hypot_n(v: &[f64]) -> f64 {
    let mut max = 0f64;
    let mut nan = false;
    for &x in v {
        if x.is_nan() {
            nan = true;
        } else if x.abs() > max {
            max = x.abs();
        }
    }
    if max == f64::INFINITY {
        return f64::INFINITY;
    }
    if nan {
        return f64::NAN;
    }
    if max == 0.0 {
        return 0.0;
    }
    let (mut sum, mut comp) = (0.0f64, 0.0f64);
    for &x in v {
        let n = x.abs() / max;
        let summand = n * n - comp;
        let pre = sum + summand;
        comp = (pre - sum) - summand;
        sum = pre;
    }
    sum.sqrt() * max
}

#[inline]
pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}
#[inline]
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}
#[inline]
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}
#[inline]
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}
#[inline]
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

/// `a + (b - a) * t` per channel (the drawing's `mix`).
#[inline]
pub fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// A "#RRGGBB" colour.
pub fn hex(s: &str) -> [f64; 3] {
    let p =
        |i: usize| f64::from(u8::from_str_radix(s.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0));
    [p(1), p(3), p(5)]
}

/// A Uint8Array store: the value cut toward zero, kept in 0..=255.
#[inline]
pub fn u8of(v: f64) -> u8 {
    if v.is_nan() {
        0
    } else {
        (v.trunc() as i64).rem_euclid(256) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Noise read along rows is the noise itself, wherever the row goes.
    #[test]
    fn noise_along_a_row_is_the_noise() {
        let (mut one, mut three) = (Near::default(), [Near::default(); 3]);
        let mut many = Nears::<2>::default();
        for q in 0..4000 {
            let (x, y) = (
                f64::from(q % 400) * 0.037 - 7.0,
                f64::from(q / 400) * 0.61 - 3.0,
            );
            let s = f64::from(q / 1000);
            assert_eq!(one.vnoise(x, y, s), vnoise(x, y, s));
            assert_eq!(fbm_near(&mut three, x, y, 31.0), fbm(x, y, 31.0, 3));
            assert_eq!(
                many.vnoise(x, y, &[3.0, 48.0]),
                [vnoise(x, y, 3.0), vnoise(x, y, 48.0)]
            );
        }
    }

    #[test]
    fn hash_and_round_match_javascript() {
        // values printed by Node for the same calls (cover_draw.mjs hash)
        assert_eq!(hash(0.0, 0.0, 0.0), 0.0);
        assert_eq!(hash(12.0, -7.0, 21.0), 0.122_771_321_563_050_15);
        assert_eq!(hash(123_456.0, -98_765.0, 3551.0), 0.721_973_914_885_893_5);
        assert_eq!(vnoise(1.3, -2.7, 5.0), 0.778_752_918_559_149_1);
        assert_eq!(fbm(1017.25, -333.5, 2911.0, 4), 0.625_816_522_400_903_8);
        assert_eq!(hypot(0.1, 0.7), 0.707_106_781_186_547_6);
        assert_eq!(hypot_n(&[1e-3, 2e-3, 3e-3]), 0.003_741_657_386_773_941_2);
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(0.499_999_999_999_999_94), 0.0);
        assert_eq!(hypot(3.0, 4.0), 5.0);
        assert_eq!(u8of(255.9), 255);
        assert_eq!(u8of(12.7), 12);
    }
}
