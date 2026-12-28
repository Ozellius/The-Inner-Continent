//! Where the water of a sheet runs: its hollows filled up to their lip, the cell each cell drains
//! to, the order of the cells along the water, and how many cells drain through each.
//!
//! Atlas `route`: a flood from the outlets, always from its lowest place (flats rise by `EPS`; a
//! hollow is filled from its lip through a plain queue, Barnes' Priority-Flood+ε), then descent
//! over the 8 neighbours on the filled heights. The flood sets a height only in the hollows, so
//! only they and their rims are flooded one by one in the order of their heights; the cells that
//! run down to an outlet are found on all cores (TRANSMISSION 575, the same values as before).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering::AcqRel, Ordering::Relaxed};

use super::detail::{par_each, par_map};

/// Priority-flood rise across flats, km (the Atlas's 1 mm).
pub(super) const EPS: f64 = 1e-6;
/// The 8 neighbours, in the order they are looked at.
pub(super) const NB: [(i64, i64); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];
/// No weight given to `route` is above this (`rho8`: 1.6, a little more once rounded).
const WEIGHT_MAX: f64 = 1.61;
/// Sheets of at least this many cells are worked on all cores (the others belong to work that
/// already is).
const WIDE: usize = 1 << 18;
/// Rows a core takes at a time.
const ROWS: usize = 32;

/// A grid for routing: priority-flood filled heights, receivers, an order in which every cell
/// comes after its receiver.
pub(super) struct Route {
    pub(super) h: Vec<f64>,
    pub(super) r: Vec<u32>,
    pub(super) ord: Vec<u32>,
}

/// A height as an integer with the same order.
fn okey(v: f64) -> u64 {
    let b = v.to_bits();
    if b >> 63 == 1 { !b } else { b | (1 << 63) }
}

/// The neighbours of cell k inside the sheet, with their place in `NB`.
#[inline]
fn around(k: usize, nx: usize, ny: usize) -> impl Iterator<Item = (usize, usize)> {
    let (i, j) = ((k % nx) as i64, (k / nx) as i64);
    NB.into_iter().enumerate().filter_map(move |(q, (di, dj))| {
        let (a, b) = (i + di, j + dj);
        let inside = a >= 0 && b >= 0 && a < nx as i64 && b < ny as i64;
        inside.then(|| (q, b as usize * nx + a as usize))
    })
}

/// Runs `f` on bands of rows (first and last cell), on all cores for a wide sheet; the results in
/// the order of the bands.
fn bands<T: Send>(nx: usize, ny: usize, f: impl Fn(usize, usize) -> T + Sync) -> Vec<T> {
    let from: Vec<usize> = (0..ny).step_by(ROWS).collect();
    let band = |&j: &usize| f(j * nx, (j + ROWS).min(ny) * nx);
    if nx * ny >= WIDE {
        par_map(&from, band)
    } else {
        from.iter().map(band).collect()
    }
}

/// The cell runs down to an outlet, always falling.
const RUNS: u8 = 1;
/// The flood has reached it.
const SEEN: u8 = 2;
/// It lay at or under the water that reached it and is filled.
const RAISED: u8 = 4;
/// In a hollow, above the water that reached it: the flood goes on from it at its own height.
const WAITS: u8 = 8;

/// The cells from which the ground always falls to an outlet, along some way.
fn running(f: &[f64], out: &[u8], nx: usize, ny: usize) -> Vec<AtomicU8> {
    let st: Vec<AtomicU8> = out
        .iter()
        .map(|&o| AtomicU8::new(u8::from(o != 0)))
        .collect();
    // upstream from every outlet (a cell taken by one core is not taken by another)
    bands(nx, ny, |a, b| {
        let mut todo: Vec<u32> = Vec::new();
        for k in (a..b).filter(|&k| out[k] != 0) {
            todo.push(k as u32);
            while let Some(c) = todo.pop() {
                let c = c as usize;
                for (_, kk) in around(c, nx, ny) {
                    if st[kk].load(Relaxed) == 0 && f[kk] > f[c] && st[kk].swap(RUNS, Relaxed) == 0
                    {
                        todo.push(kk as u32);
                    }
                }
            }
        }
    });
    st
}

/// The heights with every hollow filled up to its lip, rising by `EPS` a cell from there.
fn filled(f: &[f64], out: &[u8], nx: usize, ny: usize) -> Vec<f64> {
    let mut h = f.to_vec();
    let st = running(f, out, nx, ny);
    let is = |k: usize, flag: u8| st[k].load(Relaxed) & flag != 0;
    let mark = |k: usize, flags: u8| st[k].store(st[k].load(Relaxed) | flags, Relaxed);
    // the hollows and their rims, from the lowest cell up
    let mut line: Vec<(u64, u32)> = bands(nx, ny, |a, b| {
        (a..b)
            .filter(|&k| !is(k, RUNS) || around(k, nx, ny).any(|(_, kk)| !is(kk, RUNS)))
            .map(|k| (okey(f[k]), k as u32))
            .collect::<Vec<_>>()
    })
    .concat();
    line.sort_unstable();
    let mut pit: VecDeque<u32> = VecDeque::new();
    for &now in &line {
        let c = now.1 as usize;
        // (a cell of a hollow the flood has not reached is filled later, from a higher lip)
        if is(c, RAISED) || !is(c, RUNS | WAITS) {
            continue;
        }
        for (_, kk) in around(c, nx, ny) {
            if is(kk, RUNS) {
                // (never at or under this cell: the flood came to it from below before)
                mark(kk, SEEN);
            } else if !is(kk, SEEN) {
                if h[kk] <= h[c] {
                    h[kk] = h[c] + EPS;
                    mark(kk, SEEN | RAISED);
                    pit.push_back(kk as u32);
                } else {
                    mark(kk, SEEN | WAITS);
                }
            }
        }
        while let Some(p) = pit.pop_front() {
            let p = p as usize;
            for (_, kk) in around(p, nx, ny) {
                if is(kk, SEEN) || out[kk] != 0 {
                    continue;
                }
                let runs = is(kk, RUNS);
                if h[kk] > h[p] {
                    mark(kk, if runs { SEEN } else { SEEN | WAITS });
                    continue;
                }
                // a cell that runs to an outlet is under this water by a few `EPS` only: filled
                // too, unless the flood came to it before, from one of its neighbours
                let before =
                    |k: usize| is(k, RUNS) && !is(k, RAISED) && (okey(f[k]), k as u32) <= now;
                if runs && around(kk, nx, ny).any(|(_, k)| before(k)) {
                    mark(kk, SEEN);
                    continue;
                }
                h[kk] = h[p] + EPS;
                mark(kk, SEEN | RAISED);
                pit.push_back(kk as u32);
            }
        }
    }
    h
}

/// The routing of the heights `f` to the outlets `out`; the drop towards neighbour q of cell k is
/// weighed by `wt(k, q)`, above 0 and at most `WEIGHT_MAX`.
pub(super) fn route(
    f: &[f64],
    out: &[u8],
    nx: usize,
    ny: usize,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
) -> Route {
    let n = nx * ny;
    let h = filled(f, out, nx, ny);
    let none = out.iter().all(|&o| o == 0);
    // each cell's receiver: the steepest weighted drop
    let steepest = |k: usize| {
        if none || out[k] != 0 {
            return k as u32;
        }
        let mut near = [(0usize, 0.0f64, 0.0f64); 8];
        let (mut m, mut top) = (0, 0);
        for (q, k2) in around(k, nx, ny) {
            let drop = h[k] - h[k2];
            if drop <= 0.0 {
                continue;
            }
            let (di, dj) = NB[q];
            let len = if di != 0 && dj != 0 { 1.414 } else { 1.0 };
            near[m] = (q, drop, len);
            if drop / len > near[top].1 / near[top].2 {
                top = m;
            }
            m += 1;
        }
        let pull = |a: usize| wt(k, near[a].0) * near[a].1 / near[a].2;
        // (a weight costs a sine: only for those that can pull more than the steepest)
        let least = pull(top);
        let (mut best, mut bs) = (0, 0.0);
        for (a, &(q, drop, len)) in near[..m].iter().enumerate() {
            if a != top && WEIGHT_MAX * drop / len < least {
                continue;
            }
            let s = if a == top { least } else { pull(a) };
            if s > bs {
                (best, bs) = (q, s);
            }
        }
        let (di, dj) = NB[best];
        (k as i64 + dj * nx as i64 + di) as u32
    };
    let mut r = vec![0u32; n];
    if n >= WIDE {
        par_each(&mut r, |k, v| *v = steepest(k));
    } else {
        r.iter_mut().enumerate().for_each(|(k, v)| *v = steepest(k));
    }
    // the order: from the roots up through the donors (every cell after its receiver)
    let mut cnt = vec![0u32; n + 1];
    for k in 0..n {
        if r[k] as usize != k {
            cnt[r[k] as usize + 1] += 1;
        }
    }
    for k in 0..n {
        cnt[k + 1] += cnt[k];
    }
    let mut don = vec![0u32; cnt[n] as usize];
    let mut fill = cnt.clone();
    for (k, &d) in r.iter().enumerate() {
        let d = d as usize;
        if d != k {
            don[fill[d] as usize] = k as u32;
            fill[d] += 1;
        }
    }
    let mut ord: Vec<u32> = Vec::with_capacity(n);
    ord.extend((0..n as u32).filter(|&k| r[k as usize] == k));
    let mut i = 0;
    while i < ord.len() {
        let c = ord[i] as usize;
        ord.extend_from_slice(&don[cnt[c] as usize..cnt[c + 1] as usize]);
        i += 1;
    }
    Route { h, r, ord }
}

/// Drainage area in cells, from the routing.
pub(super) fn area(rt: &Route) -> Vec<f32> {
    let n = rt.r.len();
    if n < WIDE {
        return area_in_order(rt);
    }
    // down from every head, on all cores: a cell goes on once all that drains to it is counted
    let fresh = |v: u32| -> Vec<AtomicU32> { (0..n).map(|_| AtomicU32::new(v)).collect() };
    let (count, left) = (fresh(1), fresh(0));
    let runs = |k: usize| rt.r[k] as usize != k;
    const PART: usize = 1 << 16;
    let from: Vec<usize> = (0..n).step_by(PART).collect();
    par_map(&from, |&a| {
        for k in (a..(a + PART).min(n)).filter(|&k| runs(k)) {
            left[rt.r[k] as usize].fetch_add(1, Relaxed);
        }
    });
    let head: Vec<bool> = left.iter().map(|v| v.load(Relaxed) == 0).collect();
    par_map(&from, |&a| {
        for k in (a..(a + PART).min(n)).filter(|&k| head[k]) {
            let mut c = k;
            while runs(c) {
                let d = rt.r[c] as usize;
                count[d].fetch_add(count[c].load(Relaxed), Relaxed);
                if left[d].fetch_sub(1, AcqRel) != 1 {
                    break;
                }
                c = d;
            }
        }
    });
    // (a count past 2^24 is rounded at each step in this type: then in the order of the water)
    if count.iter().any(|v| v.load(Relaxed) > 1 << 24) {
        return area_in_order(rt);
    }
    count.into_iter().map(|v| v.into_inner() as f32).collect()
}

fn area_in_order(rt: &Route) -> Vec<f32> {
    let mut a = vec![1.0f32; rt.r.len()];
    for &k in rt.ord.iter().rev() {
        let d = rt.r[k as usize] as usize;
        if d != k as usize {
            a[d] += a[k as usize];
        }
    }
    a
}

#[cfg(test)]
mod tests {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;

    use super::super::detail::par_cells;
    use super::super::js::Stream;
    use super::*;

    const NONE: u32 = u32::MAX;

    /// The routing as the Atlas does it, cell after cell from one heap: what `route` must give.
    fn plain(
        f: &[f64],
        out: &[u8],
        nx: usize,
        ny: usize,
        wt: &(dyn Fn(usize, usize) -> f64 + Sync),
    ) -> Route {
        let n = nx * ny;
        let mut h = f.to_vec();
        let mut par = vec![NONE; n];
        let mut seen = vec![false; n];
        let mut heap: BinaryHeap<Reverse<(u64, u32)>> = BinaryHeap::new();
        let mut pit: VecDeque<u32> = VecDeque::new();
        for k in 0..n {
            if out[k] != 0 {
                seen[k] = true;
                heap.push(Reverse((okey(h[k]), k as u32)));
            }
        }
        loop {
            let c = if let Some(c) = pit.pop_front() {
                c as usize
            } else if let Some(Reverse((_, c))) = heap.pop() {
                c as usize
            } else {
                break;
            };
            let (ci, cj) = ((c % nx) as i64, (c / nx) as i64);
            for (di, dj) in NB {
                let (i, j) = (ci + di, cj + dj);
                if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                    continue;
                }
                let kk = j as usize * nx + i as usize;
                if seen[kk] {
                    continue;
                }
                seen[kk] = true;
                par[kk] = c as u32;
                if h[kk] <= h[c] {
                    h[kk] = h[c] + EPS;
                    pit.push_back(kk as u32);
                } else {
                    heap.push(Reverse((okey(h[kk]), kk as u32)));
                }
            }
        }
        // each cell's receiver: the steepest weighted drop
        let (h_ref, par_ref) = (&h, &par);
        let r: Vec<u32> = par_cells(nx, ny, |ki, kj| {
            let k = kj * nx + ki;
            if out[k] != 0 || par_ref[k] == NONE {
                return k as u32;
            }
            let (ki, kj) = (ki as i64, kj as i64);
            let (mut best, mut bs) = (NONE, 0.0);
            for (q, (di, dj)) in NB.into_iter().enumerate() {
                let (i, j) = (ki + di, kj + dj);
                if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                    continue;
                }
                let k2 = j as usize * nx + i as usize;
                let drop = h_ref[k] - h_ref[k2];
                if drop <= 0.0 {
                    continue;
                }
                let s = wt(k, q) * drop / if di != 0 && dj != 0 { 1.414 } else { 1.0 };
                if s > bs {
                    bs = s;
                    best = k2 as u32;
                }
            }
            if best != NONE { best } else { par_ref[k] }
        });
        // the order: from the roots up through the donors (every cell after its receiver)
        let mut cnt = vec![0u32; n + 1];
        for k in 0..n {
            if r[k] as usize != k {
                cnt[r[k] as usize + 1] += 1;
            }
        }
        for k in 0..n {
            cnt[k + 1] += cnt[k];
        }
        let mut don = vec![0u32; cnt[n] as usize];
        let mut fill = cnt.clone();
        for (k, &d) in r.iter().enumerate() {
            let d = d as usize;
            if d != k {
                don[fill[d] as usize] = k as u32;
                fill[d] += 1;
            }
        }
        let mut ord: Vec<u32> = (0..n as u32).filter(|&k| r[k as usize] == k).collect();
        let mut i = 0;
        while i < ord.len() {
            let c = ord[i] as usize;
            ord.extend_from_slice(&don[cnt[c] as usize..cnt[c + 1] as usize]);
            i += 1;
        }
        Route { h, r, ord }
    }

    /// Grounds made to be hard to fill: rough, terraced (whole flats of one height), dug with
    /// wide hollows, stepped by a few `EPS`; outlets along the border, scattered, one or none.
    fn ground(kind: usize, nx: usize, ny: usize) -> (Vec<f64>, Vec<u8>) {
        let mut s = Stream::new(7.0 + kind as f64);
        let n = nx * ny;
        let mut f: Vec<f64> = (0..n)
            .map(|k| {
                let (i, j) = ((k % nx) as f64, (k / nx) as f64);
                0.02 * i + 0.3 * (i / 9.0).sin() * (j / 7.0).cos() + 0.05 * s.next()
            })
            .collect();
        match kind % 4 {
            1 => f.iter_mut().for_each(|v| *v = (*v * 12.0).floor() / 12.0),
            2 => f.iter_mut().for_each(|v| *v = (*v - 0.3).max(-0.05)),
            3 => f
                .iter_mut()
                .for_each(|v| *v = (*v * 6.0).floor() / 6.0 + *v * 4e-6),
            _ => {}
        }
        let out = (0..n)
            .map(|k| {
                let (i, j) = (k % nx, k / nx);
                let border = i == 0 || j == 0 || i == nx - 1 || j == ny - 1;
                u8::from(match kind / 4 {
                    0 => border,
                    1 => s.next() < 0.01,
                    2 => k == n / 3,
                    _ => false,
                })
            })
            .collect();
        (f, out)
    }

    #[test]
    fn the_same_ways_as_a_plain_flood() {
        // (small sheets on one core, one wide enough for all of them)
        let sheets = (0..16)
            .map(|kind| (kind, 61, 47))
            .chain([(1, 700, 400), (7, 700, 400)]);
        for (kind, nx, ny) in sheets {
            let (f, out) = ground(kind, nx, ny);
            let wt = |k: usize, q: usize| 0.4 + 1.2 * (((k * 31 + q * 17) % 97) as f64 / 96.0);
            let (a, b) = (route(&f, &out, nx, ny, &wt), plain(&f, &out, nx, ny, &wt));
            assert!(a.h == b.h, "ground {kind}: the filled heights");
            assert!(a.r == b.r, "ground {kind}: the receivers");
            assert!(a.ord == b.ord, "ground {kind}: the order");
            assert!(area(&a) == area_in_order(&b), "ground {kind}: the areas");
        }
    }
}
