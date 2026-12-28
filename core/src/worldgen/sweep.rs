//! Measures over a whole sheet that go cell after cell: the distance to the nearest of some
//! cells, and means over a box.

use super::detail::{par_chunks, par_fill, par_map};

/// The order the four neighbours already swept are looked at: of two seeds equally far, the first
/// one seen gives its value.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum See {
    /// The two at the sides, then the two at the corners.
    SidesFirst,
    /// One after the other around the cell.
    Around,
}

/// Distance to the nearest seed (`d` 0 at seeds, large elsewhere), and the seed's value carried
/// along (`v`): two chamfer sweeps over the 8 neighbours, `step` to a side and to a corner.
pub(super) fn chamfer<T, V>(d: &mut [T], v: &mut [V], nx: usize, step: (T, T), see: See)
where
    T: Copy + PartialOrd + std::ops::Add<Output = T>,
    V: Copy,
{
    if nx == 0 {
        return;
    }
    let mut before: Option<(&[T], &[V])> = None;
    for (d, v) in d.chunks_mut(nx).zip(v.chunks_mut(nx)) {
        row::<T, V, false>(d, v, before, step, see);
        before = Some((d, v));
    }
    let mut before: Option<(&[T], &[V])> = None;
    for (d, v) in d.chunks_mut(nx).zip(v.chunks_mut(nx)).rev() {
        row::<T, V, true>(d, v, before, step, see);
        before = Some((d, v));
    }
}

/// One row of a sweep, after the row before it; `BACK`: from its end to its start.
fn row<T, V, const BACK: bool>(
    d: &mut [T],
    v: &mut [V],
    before: Option<(&[T], &[V])>,
    (side, corner): (T, T),
    see: See,
) where
    T: Copy + PartialOrd + std::ops::Add<Output = T>,
    V: Copy,
{
    let n = d.len();
    let mut last: Option<(T, V)> = None;
    for t in 0..n {
        let i = if BACK { n - 1 - t } else { t };
        let mut here = (d[i], v[i]);
        let mut look = |far: T, val: V| {
            if far < here.0 {
                here = (far, val);
            }
        };
        if let Some((a, b)) = last {
            look(a + side, b);
        }
        if let Some((pd, pv)) = before {
            // (the corner beside the cell just swept, and the one ahead)
            let (near, ahead) = if BACK {
                (i + 1, i.wrapping_sub(1))
            } else {
                (i.wrapping_sub(1), i + 1)
            };
            if see == See::SidesFirst {
                look(pd[i] + side, pv[i]);
            }
            if near < n {
                look(pd[near] + corner, pv[near]);
            }
            if see == See::Around {
                look(pd[i] + side, pv[i]);
            }
            if ahead < n {
                look(pd[ahead] + corner, pv[ahead]);
            }
        }
        (d[i], v[i]) = here;
        last = Some(here);
    }
}

/// Columns summed together in `box_mean`.
const STRIP: usize = 64;

/// A box mean of radius r cells, by running sums along the rows then the columns, on all cores.
pub(super) fn box_mean(v: &[f64], nx: usize, ny: usize, r: usize) -> Vec<f64> {
    if v.is_empty() {
        return Vec::new();
    }
    let along = |line: &[f64]| -> Vec<f64> {
        let mut pre = vec![0.0; nx + 1];
        for i in 0..nx {
            pre[i + 1] = pre[i] + line[i];
        }
        (0..nx)
            .map(|i| {
                let (a, b) = (i.saturating_sub(r), (i + r).min(nx - 1));
                (pre[b + 1] - pre[a]) / (b - a + 1) as f64
            })
            .collect()
    };
    let rows: Vec<Vec<f64>> = par_map(&(0..ny).collect::<Vec<_>>(), |&j| {
        along(&v[j * nx..(j + 1) * nx])
    });
    let strips: Vec<Vec<f64>> = par_map(&(0..nx).step_by(STRIP).collect::<Vec<_>>(), |&i0| {
        let w = STRIP.min(nx - i0);
        // (the running sums of the strip's columns, a row of them after each row of cells)
        let mut pre = vec![0.0; (ny + 1) * w];
        for j in 0..ny {
            let (done, next) = pre.split_at_mut((j + 1) * w);
            let (done, line) = (&done[j * w..], &rows[j][i0..i0 + w]);
            for (o, (a, b)) in next.iter_mut().zip(done.iter().zip(line)) {
                *o = a + b;
            }
        }
        let mut o = Vec::with_capacity(ny * w);
        for j in 0..ny {
            let (a, b) = (j.saturating_sub(r), (j + r).min(ny - 1));
            let (lo, hi) = (&pre[a * w..(a + 1) * w], &pre[(b + 1) * w..(b + 2) * w]);
            let len = (b - a + 1) as f64;
            o.extend(lo.iter().zip(hi).map(|(lo, hi)| (hi - lo) / len));
        }
        o
    });
    drop(rows);
    par_fill(nx * ny, |k| {
        let (i, j) = (k % nx, k / nx);
        let (s, w) = (i / STRIP, STRIP.min(nx - i / STRIP * STRIP));
        strips[s][j * w + i % STRIP]
    })
}

/// Passes of a cross that weighs the cell 4 and its sides 1 each, over 8, the sheet's border kept
/// (Atlas `blurF`), on all cores.
pub(super) fn blur5(v: &[f64], nx: usize, ny: usize, passes: usize) -> Vec<f64> {
    let mut a = v.to_vec();
    let mut b = v.to_vec();
    for _ in 0..passes {
        par_chunks(&mut b, nx.max(1), |j, o| {
            if j == 0 || j == ny - 1 {
                return;
            }
            let k = j * nx;
            let (up, at, down) = (&a[k - nx..k], &a[k..k + nx], &a[k + nx..k + 2 * nx]);
            for i in 1..nx - 1 {
                o[i] = (4.0 * at[i] + at[i - 1] + at[i + 1] + up[i] + down[i]) / 8.0;
            }
        });
        std::mem::swap(&mut a, &mut b);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::super::js::Stream;
    use super::*;

    /// The sweeps cell after cell, the neighbours looked at in this order.
    fn plain(d: &mut [f64], v: &mut [f64], nx: usize, ny: usize, near: [(i64, i64, f64); 4]) {
        let n = nx * ny;
        for pass in 0..2 {
            for t in 0..n {
                let k = if pass == 0 { t } else { n - 1 - t };
                let (i, j) = ((k % nx) as i64, (k / nx) as i64);
                for (di, dj, step) in near {
                    let (a, b) = if pass == 0 {
                        (i + di, j + dj)
                    } else {
                        (i - di, j - dj)
                    };
                    if a < 0 || b < 0 || a >= nx as i64 || b >= ny as i64 {
                        continue;
                    }
                    let q = b as usize * nx + a as usize;
                    if d[q] + step < d[k] {
                        (d[k], v[k]) = (d[q] + step, v[q]);
                    }
                }
            }
        }
    }

    #[test]
    fn the_nearest_seed_as_cell_after_cell() {
        let (s1, s2) = (0.02, 0.02 * std::f64::consts::SQRT_2);
        let sides = [(-1, 0, s1), (0, -1, s1), (-1, -1, s2), (1, -1, s2)];
        let around = [(-1, 0, s1), (-1, -1, s2), (0, -1, s1), (1, -1, s2)];
        let mut s = Stream::new(3.0);
        for (nx, ny) in [(1, 9), (9, 1), (40, 31), (133, 90)] {
            for (see, near) in [(See::SidesFirst, sides), (See::Around, around)] {
                let d: Vec<f64> = (0..nx * ny)
                    .map(|_| if s.next() < 0.02 { 0.0 } else { 1e9 })
                    .collect();
                let v: Vec<f64> = (0..nx * ny).map(|k| k as f64).collect();
                let (mut a, mut b) = ((d.clone(), v.clone()), (d, v));
                chamfer(&mut a.0, &mut a.1, nx, (s1, s2), see);
                plain(&mut b.0, &mut b.1, nx, ny, near);
                assert!(a == b, "{nx} x {ny}");
            }
        }
    }

    #[test]
    fn means_as_cell_after_cell() {
        let mut s = Stream::new(5.0);
        for (nx, ny, r) in [(1, 1, 2), (7, 90, 3), (150, 41, 8), (129, 64, 50)] {
            let v: Vec<f64> = (0..nx * ny).map(|_| 300.0 * s.next()).collect();
            // along lines of `len` cells, `step` apart, the next line `to` further
            let lines = |v: &[f64], len: usize, step: usize, n: usize, to: usize| {
                let mut o = vec![0.0; v.len()];
                for line in 0..n {
                    let mut pre = vec![0.0];
                    for t in 0..len {
                        pre.push(pre[t] + v[line * to + t * step]);
                    }
                    for t in 0..len {
                        let (a, b) = (t.saturating_sub(r), (t + r).min(len - 1));
                        o[line * to + t * step] = (pre[b + 1] - pre[a]) / (b - a + 1) as f64;
                    }
                }
                o
            };
            let plain = lines(&lines(&v, nx, 1, ny, nx), ny, nx, nx, 1);
            assert!(box_mean(&v, nx, ny, r) == plain, "{nx} x {ny}, {r}");
        }
        let (nx, ny) = (60, 45);
        let v: Vec<f64> = (0..nx * ny).map(|_| 300.0 * s.next()).collect();
        let mut plain = v.clone();
        for _ in 0..3 {
            let a = plain.clone();
            for k in 0..nx * ny {
                let (i, j) = (k % nx, k / nx);
                if i > 0 && j > 0 && i < nx - 1 && j < ny - 1 {
                    plain[k] = (4.0 * a[k] + a[k - 1] + a[k + 1] + a[k - nx] + a[k + nx]) / 8.0;
                }
            }
        }
        assert!(blur5(&v, nx, ny, 3) == plain);
    }
}
