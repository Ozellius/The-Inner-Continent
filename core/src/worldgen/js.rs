//! Helpers that behave exactly like the JavaScript the Biome Atlas prototype was written in.
//!
//! The world generator is a port of the Atlas (M1). To build the same worlds, every random
//! draw, rounding and math function must give the same result as in the browser.
//! Math goes through `libm` (a portable library) so Windows and Linux agree bit for bit.

/// The Atlas's random stream (the "mulberry32" generator): each call returns a number in [0, 1).
///
/// In JavaScript it works on 32-bit integers with wrapping arithmetic; `u32` with
/// `wrapping_*` operations gives the same bits.
#[derive(Clone, Debug)]
pub struct Stream {
    state: u32,
}

impl Stream {
    /// `seed` is the JavaScript number the Atlas passes in (for example `sd * 7919 + S`).
    pub fn new(seed: f64) -> Self {
        Stream {
            state: to_u32(seed),
        }
    }

    /// The next number in [0, 1). Not an `Iterator`: the stream never ends.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6D2B_79F5);
        let a = self.state;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// JavaScript's conversion of a number to a 32-bit integer (`x | 0`, `x >>> 0`): keep the
/// whole part, wrap it modulo 2^32.
pub fn to_u32(x: f64) -> u32 {
    if !x.is_finite() {
        return 0;
    }
    let whole = x.trunc();
    (whole.rem_euclid(4_294_967_296.0)) as u32
}

/// The whole part, rounded down. The plain x86-64 instructions have none for it, and the call
/// to the system's took as long as the noise around it.
#[inline]
pub fn floor(x: f64) -> f64 {
    let i = x as i64 as f64;
    if x.abs() >= 1e15 || x.is_nan() {
        x.floor()
    } else if i > x {
        i - 1.0
    } else {
        i
    }
}

/// JavaScript's `Math.round`: halves round up (towards +infinity), `-2.5` becomes `-2`.
pub fn round(x: f64) -> f64 {
    let r = x.floor();
    if x - r >= 0.5 { r + 1.0 } else { r }
}

/// JavaScript's `Math.hypot(x, y)`, following V8's own algorithm (scaled, with a
/// compensated sum) rather than the C library's, so results match the browser.
pub fn hypot(x: f64, y: f64) -> f64 {
    let (ax, ay) = (x.abs(), y.abs());
    let max = ax.max(ay);
    if max == 0.0 {
        return 0.0;
    }
    let (mut sum, mut compensation) = (0.0_f64, 0.0_f64);
    for v in [ax, ay] {
        let n = v / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    libm::sqrt(sum) * max
}

/// Whether a step (x, y) is surely longer than `d`: spares most of the exact lengths where only
/// the shortest, or those under a limit, count.
#[inline]
pub fn farther((x, y): (f64, f64), d: f64) -> bool {
    // (the margin is far above the rounding of either side)
    x * x + y * y > d * d * (1.0 + 1e-9)
}

/// The Atlas's `smoothc(a, b, x)`: 0 before `a`, 1 after `b`, a smooth S-curve between.
/// Works the other way round too (a > b).
pub fn smoothc(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// Math functions, all through libm. Short names keep the ported formulas readable.
pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}
pub fn sqrt(x: f64) -> f64 {
    libm::sqrt(x)
}
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}
pub fn log10(x: f64) -> f64 {
    libm::log10(x)
}

/// A min-heap of (cell, value) pairs that pops in exactly the order of the Atlas's
/// hand-written heap (`push`/`pop` in `erode`, `hpush`/`hpop` in `genWorld`).
/// The order of equal values decides how hollows fill, so a standard library heap
/// (which breaks ties differently) would change the rivers.
#[derive(Default)]
pub struct AtlasHeap {
    keys: Vec<usize>,
    vals: Vec<f64>,
}

impl AtlasHeap {
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    pub fn push(&mut self, k: usize, v: f64) {
        self.keys.push(k);
        self.vals.push(v);
        let mut c = self.keys.len() - 1;
        while c > 0 {
            let p = (c - 1) >> 1;
            if self.vals[p] <= self.vals[c] {
                break;
            }
            self.keys.swap(p, c);
            self.vals.swap(p, c);
            c = p;
        }
    }

    pub fn pop(&mut self) -> (usize, f64) {
        let (k, v) = (self.keys[0], self.vals[0]);
        let lk = self.keys.pop().unwrap();
        let lv = self.vals.pop().unwrap();
        if !self.keys.is_empty() {
            self.keys[0] = lk;
            self.vals[0] = lv;
            let n = self.keys.len();
            let mut c = 0;
            loop {
                let l = 2 * c + 1;
                let r = l + 1;
                let mut m = c;
                if l < n && self.vals[l] < self.vals[m] {
                    m = l;
                }
                if r < n && self.vals[r] < self.vals[m] {
                    m = r;
                }
                if m == c {
                    break;
                }
                self.keys.swap(m, c);
                self.vals.swap(m, c);
                c = m;
            }
        }
        (k, v)
    }
}

/// `AtlasHeap` for `f32` values and cells below 2^32, half its size: it pops in the same
/// order, equal values included.
#[derive(Default)]
pub struct CellHeap(Vec<(f32, u32)>);

impl CellHeap {
    pub fn push(&mut self, k: usize, v: f32) {
        let mut c = self.0.len();
        self.0.push((v, k as u32));
        while c > 0 {
            let p = (c - 1) >> 1;
            let up = self.0[p];
            if up.0 <= v {
                break;
            }
            self.0[c] = up;
            c = p;
        }
        self.0[c] = (v, k as u32);
    }

    pub fn pop(&mut self) -> Option<(usize, f32)> {
        let last = self.0.pop()?;
        let heap = &mut self.0[..];
        let Some(&(v, k)) = heap.first() else {
            return Some((last.1 as usize, last.0));
        };
        let mut c = 0;
        loop {
            // (the smaller of the two under it, the first if they are equal)
            let mut m = 2 * c + 1;
            let Some(&(mut least)) = heap.get(m) else {
                break;
            };
            if let Some(&right) = heap.get(m + 1)
                && right.0 < least.0
            {
                (m, least) = (m + 1, right);
            }
            if least.0 >= last.0 {
                break;
            }
            heap[c] = least;
            c = m;
        }
        heap[c] = last;
        Some((k as usize, v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_matches_the_atlas() {
        // First values of the Atlas stream for seed 1 * 101 * 7919 + 100, printed by Node.
        let mut s = Stream::new(101.0 * 7919.0 + 100.0);
        assert_eq!(s.next(), 0.5907249879091978);
        assert_eq!(s.next(), 0.0909887261223048);
        assert_eq!(s.next(), 0.1960297073237598);
    }

    #[test]
    fn math_matches_the_browser() {
        // Values printed by Node (V8). A last-digit difference here is what the parity
        // tolerance absorbs; these are expected to match exactly.
        assert_eq!(hypot(3.3, 4.1), 5.263078946776306);
        assert_eq!(exp(-1.3), 0.2725317930340126);
        assert_eq!(atan2(-0.4, 2.2), -0.17985349979247828);
        assert_eq!(log10(873.2), 2.9411137270371017);
        assert!((pow(2.7, 1.7) - 5.411509174472324).abs() < 1e-14);
        assert_eq!(super::super::noise::h2(3.0, 7.0, 101.0), 0.9541898424504325);
        assert_eq!(
            super::super::noise::h2(-12.0, 40.0, 9901.0),
            0.8038219221562031
        );
    }

    #[test]
    fn js_round() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(2.4), 2.0);
    }

    #[test]
    fn heap_pops_in_order() {
        let mut h = AtlasHeap::default();
        for (k, v) in [(0, 3.0), (1, 1.0), (2, 2.0), (3, 1.0)] {
            h.push(k, v);
        }
        let order: Vec<f64> = (0..4).map(|_| h.pop().1).collect();
        assert_eq!(order, vec![1.0, 1.0, 2.0, 3.0]);
    }

    #[test]
    fn the_light_heap_pops_as_the_atlas_heap() {
        let mut s = Stream::new(17.0);
        let (mut a, mut b) = (AtlasHeap::default(), CellHeap::default());
        for k in 0..20000 {
            // (few different values: many are equal)
            let v = (s.next() * 60.0).floor() as f32 / 7.0;
            a.push(k, f64::from(v));
            b.push(k, v);
            if s.next() < 0.45 {
                let (k, v) = a.pop();
                assert_eq!(b.pop(), Some((k, v as f32)));
            }
        }
        while !a.is_empty() {
            let (k, v) = a.pop();
            assert_eq!(b.pop(), Some((k, v as f32)));
        }
        assert_eq!(b.pop(), None);
    }

    #[test]
    fn quick_floor_and_length() {
        let mut s = Stream::new(19.0);
        let odd = [
            0.0,
            -0.0,
            0.5,
            -0.5,
            1.0,
            -1.0,
            1e14 + 0.5,
            -1e14 - 0.5,
            9e15,
            -3e18,
            1e300,
        ];
        for v in odd.into_iter().chain([f64::INFINITY, f64::NEG_INFINITY]) {
            assert_eq!(floor(v), v.floor(), "{v}");
        }
        assert!(floor(f64::NAN).is_nan());
        for _ in 0..20000 {
            let v = (s.next() - 0.5) * pow(10.0, 12.0 * s.next());
            assert_eq!(floor(v), v.floor(), "{v}");
            // (never said of a step that is not longer)
            let (x, y, d) = (s.next(), s.next(), 1.5 * s.next());
            assert!(!farther((x, y), d) || hypot(x, y) > d);
            assert!(!farther((x, y), hypot(x, y)));
        }
    }
}
