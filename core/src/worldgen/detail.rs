//! The detail pass (M1 step 2, TRANSMISSION 256 to 258): water and erosion at 20 m, in the
//! Atlas tile order.
//!
//! 1. The solid relief (`Stage::Pre`): 100 m surface, rugged mountains, 20 m texture, with only
//!    the trunks (reaches of 6 m and more, and all below them) cut in.
//! 2. Erosion: the Atlas `evolve` (implicit stream power and hillslope diffusion), with the sea,
//!    lakes and trunks as fixed outlets; only the detail under about 150 m is kept, so the 100 m
//!    heights stay. It runs in fixed blocks of the world (5 km, 1 km overlap, cross-faded), so a
//!    cell's eroded height depends on its place alone: any sheet, a preview or the whole
//!    world, gets the same heights, and the blocks run on all cores.
//! 3. The surface features on the eroded ground (`Stage::Post`): landforms, mesa beds, valley
//!    styles, dunes, cold features, the trunks again.
//! 4. Hollows: shallow or small ones are filled flat, deeper ones hold a pond in wet country;
//!    dry country fills them all.
//! 5. Every stream smaller than a trunk is routed on that final surface (Atlas heads, pruning,
//!    held smoothing and wander), and its cells take only the channel's depth: the line already
//!    runs in the lowest ground, so there are no banks to cut.
//!
//! Steps 4 and 5 need whole catchments: the whole world as one sheet is exact (`bake`); a
//! window with a margin of a few km is a preview (catchments crossing its edge are cut).

use std::collections::{BinaryHeap, VecDeque};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::global::{Global, channel_width, dry_k, runoff_m};
use super::js::{hypot, smoothc};
use super::landforms::Landforms;
use super::noise::{fbm, h2, vn};
use super::rivers::{Network, RPoint};
use super::tile::{self, CELL_KM, CELLS, CellOut, DRY, POND, SEASONAL, STREAM, Stage};
use super::v2;

/// Erosion settings: rounds, stream-power factor and exponent, hillslope diffusion. The Atlas
/// tile sheets use 10 rounds, K 0.012, D 0.07 on a base much rougher than the 20 m surface;
/// proposed: 20 rounds, K 0.02, D 0.12, so the even slopes of the 100 m pass get gullies too.
const ITERS: usize = 20;
const K: f64 = 0.02;
const M: f64 = 0.5;
const D: f64 = 0.12;
/// Creep steps a round.
const CREEP: usize = 2;
/// Erosion blocks: core side and overlap on each side, cells (5 km and 1 km).
pub const BLOCK: usize = 250;
pub const OVER: usize = 50;
/// Priority-flood rise across flats, km (the Atlas's 1 mm).
const EPS: f64 = 1e-6;
/// A hollow deeper than this keeps its pit during erosion (Atlas `keepPits`: 1 cm), km.
const KEEP_PIT: f64 = 1e-5;
/// Stream heads: discharge (area km² × runoff) from this (Atlas tile sheets).
const HEAD: f64 = 0.07;
/// The rain factor of the stream heads stops growing here (p / 1500 mm; the Atlas: 1.5).
const WET_HEAD_CAP: f64 = 0.55;
/// The least catchment of a stream running all year, km² (headwaters above are seasonal).
const PERM_AREA: f64 = 0.3;
/// A pond: a hollow deeper than this (km) over at least `POND_CELLS` cells, in wet country.
const POND_DEPTH: f64 = 0.001;
const POND_CELLS: usize = 8;
/// A salt pan: a closed hollow of at least this many cells (1 ha), filled flat, in country
/// under `PAN_RAIN` mm a year (Atlas: every hollow filled below 280 mm), clear of dunes.
const PAN_CELLS: usize = 25;
pub(super) const PAN_RAIN: f64 = 280.0;
const PAN_DEPTH: f64 = 0.0005;
/// Salt pans only form where the year averages at least this, °C.
pub(super) const PAN_WARM: f64 = 4.0;
/// Depth from which a hollow of cold, dry country holds water, km.
const POND_DEPTH_COLD: f64 = 0.006;
/// A canyon begins where a stream drains this much, km². The Atlas uses 0.12 on its smoother
/// sheet; on the eroded 20 m ground that cut nearly every gully. Canyon rework (user, 6 Dec:
/// canyons too aggressive): main canyons from 1 km², about 1 to 2 km apart as on real canyon
/// plateaus, with short side canyons.
const CANYON_AREA: f64 = 1.0;
/// Side canyons: streams over 0.25 km² that join a main canyon within 700 m.
const BRANCH_AREA: f64 = 0.25;
const BRANCH_LEN: f64 = 0.7;
/// Knickpoints (waterfalls, TRANSMISSION 285): a stream stretch steeper than this (drop over
/// run) can gather its drop into ledges: on hard rock, and down the wall of a trough of the
/// last cold age (a hanging valley).
const KNICK_SLOPE: f64 = 0.45;
const KNICK_SLOPE_TROUGH: f64 = 0.15;
/// The longest run one knickpoint gathers, km.
const KNICK_RUN: f64 = 0.12;
/// The least distance between two ledges along a stream, km.
const KNICK_GAP: f64 = 0.4;
/// The least drop of such a stretch, m.
const KNICK_MIN: f64 = 25.0;
/// The least catchment above a ledge, km².
const KNICK_AREA: f64 = 0.03;
/// Slope of the bench between two ledges.
const KNICK_BENCH: f64 = 0.03;
/// A knickpoint stretch: (cell, old level, new level) along the stream, km.
type Knick = Vec<(usize, f64, f64)>;
/// Half-width of the gorge floor below a ledge (km), and the slope of its walls.
const KNICK_FLOOR: f64 = 0.01;
const KNICK_WALL: f64 = 2.7;
/// Shortest first-order brook kept, km, and the distance under which a brook running beside
/// another is removed, cells (Atlas pruning).
const MIN_LEN: f64 = 0.15;
const PAR_CELLS: i64 = 2;
/// Radius of the box blur (two passes) giving the erosion change's local mean, cells.
const MEAN_R: usize = 3;
/// Courses from the 100 m pass that the 20 m streams are guided along: reaches draining this
/// much, km² (the Atlas: only rivers draining 3 km² or more shape the valleys, and valleys
/// follow the traced course).
const GUIDE_AREA: f64 = 3.0;
/// The guide's depth on the routing surface only (never on the ground), km, full within
/// `GUIDE_IN` of the course and gone at `GUIDE_OUT`, km.
const GUIDE_DEPTH: f64 = 0.0025;
const GUIDE_IN: f64 = 0.015;
const GUIDE_OUT: f64 = 0.045;
/// Along a guided course the routing surface is also made to descend (the Atlas makes the
/// course the lowest, always descending, before tracing), unless the ground rises more than
/// this over the course's level, km: such a ridge is not cut.
const GUIDE_HOLD: f64 = 0.010;
/// From v8 the course lets go where the ground 40 to 80 m to its side lies lower than it by more
/// than this, km: on a rib or an open slope the water finds its own way down.
const GUIDE_SIDE: f64 = 0.005;
/// How much lower the ground 40 to 100 m to both sides makes a rib, km.
const RIB_SIDE: f64 = 0.003;

const NB: [(i64, i64); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];
const NONE: u32 = u32::MAX;

/// A block of finished cells and the streams routed on them.
pub struct Sheet {
    pub cx0: usize,
    pub cy0: usize,
    pub nx: usize,
    pub ny: usize,
    pub cells: Vec<CellOut>,
    /// The height after erosion, before the surface features (km).
    pub eroded: Vec<f32>,
    /// The routed streams: points in world km, water level km, width m, flow (1 all year,
    /// 0.5 seasonal). A line ends at a junction (on the other line's point), a trunk, a lake,
    /// the sea or the sheet's edge.
    pub streams: Vec<Vec<RPoint>>,
    /// Badland rills (2c-4b): the small gullies as lines, world km.
    pub rills: Vec<Vec<(f64, f64)>>,
    /// Dolines (2c-4c): centre and radius, km, and 1 where a stream sinks (swallow hole).
    pub dolines: Vec<[f64; 4]>,
    /// Waterfalls made by the knickpoints (lip and foot in world km).
    pub falls: Vec<super::falls::Fall>,
    /// Resurgences (`karst::resurgences`): [x, y, a point a little downstream, width m], km.
    pub springs: Vec<[f64; 5]>,
}

impl Sheet {
    /// The finished cell at world cell (cx, cy), if the sheet holds it.
    pub fn at(&self, cx: usize, cy: usize) -> Option<&CellOut> {
        if cx < self.cx0 || cy < self.cy0 || cx >= self.cx0 + self.nx || cy >= self.cy0 + self.ny {
            return None;
        }
        Some(&self.cells[(cy - self.cy0) * self.nx + cx - self.cx0])
    }
}

/// A block of 20 m cells: the column and row of its top-left cell, and its width and height
/// in cells (code review, 15 Dec: one value instead of four inputs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub cx0: usize,
    pub cy0: usize,
    pub nx: usize,
    pub ny: usize,
}

fn threads() -> usize {
    std::thread::available_parallelism().map_or(4, |v| v.get())
}

/// Runs `f(a, b)` on every cell of an nx × ny block, rows shared among the cores. Each core
/// takes the next row as it gets free (rows differ a lot in cost: sea or mountains), and the
/// cells come back in row order, so the result does not depend on the number of cores.
pub(super) fn par_cells<T: Send, F: Fn(usize, usize) -> T + Sync>(
    nx: usize,
    ny: usize,
    f: F,
) -> Vec<T> {
    let rows: Vec<usize> = (0..ny).collect();
    // (row by row into one list, each row freed once copied: never two whole copies at once)
    let mut out = Vec::with_capacity(nx * ny);
    for r in par_map(&rows, |&b| (0..nx).map(|a| f(a, b)).collect::<Vec<T>>()) {
        out.extend(r);
    }
    out
}

/// Cells a core takes at a time in `par_fill` and `par_each`.
const CHUNK: usize = 1 << 14;

/// `f(k)` for every k below n, on all cores, written straight into one list. `f` must depend on
/// nothing but k, so the result is the one a single core would give.
pub(super) fn par_fill<T: Send + Default, F: Fn(usize) -> T + Sync>(n: usize, f: F) -> Vec<T> {
    let mut v: Vec<T> = Vec::new();
    v.resize_with(n, T::default);
    par_each(&mut v, |k, o| *o = f(k));
    v
}

/// `f(k, &mut v[k])` for every cell of `v`, on all cores: each cell changed on its own.
pub(super) fn par_each<T: Send, F: Fn(usize, &mut T) + Sync>(v: &mut [T], f: F) {
    let f = &f;
    let work = Mutex::new(v.chunks_mut(CHUNK).enumerate());
    let work = &work;
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads())
            .map(|_| {
                s.spawn(move || {
                    loop {
                        let next = work.lock().expect("the list of chunks").next();
                        let Some((c, part)) = next else { break };
                        for (i, o) in part.iter_mut().enumerate() {
                            f(c * CHUNK + i, o);
                        }
                    }
                })
            })
            .collect();
        for h in hs {
            if let Err(payload) = h.join() {
                std::panic::resume_unwind(payload);
            }
        }
    });
}

/// Runs `f` on every item on all cores and returns the results in the items' order. Each core
/// takes the next item as it gets free. `f` must not depend on the order the items run in.
pub(super) fn par_map<I: Sync, T: Send, F: Fn(&I) -> T + Sync>(items: &[I], f: F) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let (f, next) = (&f, &next);
    let mut parts: Vec<(usize, T)> = Vec::with_capacity(items.len());
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads().min(items.len()).max(1))
            .map(|_| {
                s.spawn(move || {
                    let mut v = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= items.len() {
                            break;
                        }
                        v.push((i, f(&items[i])));
                    }
                    v
                })
            })
            .collect();
        // a worker that failed passes its own failure on (with its message), for `guarded`
        for h in hs {
            match h.join() {
                Ok(v) => parts.extend(v),
                Err(payload) => std::panic::resume_unwind(payload),
            }
        }
    });
    parts.sort_unstable_by_key(|p| p.0);
    parts.into_iter().map(|p| p.1).collect()
}

/// Where a sheet sits in the world, for the fixed random weights of the routing.
#[derive(Clone, Copy)]
struct Place {
    cx0: usize,
    cy0: usize,
    sd: f64,
}

/// The routing weight of a cell's drop towards neighbour q (Rho8, proposed): a fixed random
/// factor of the world cell and direction, so flow paths do not line up with the grid's 8
/// directions on even slopes (straight 45° grooves).
fn rho8(pl: Place, nx: usize, k: usize, q: usize) -> f64 {
    let (wx, wy) = ((pl.cx0 + k % nx) as f64, (pl.cy0 + k / nx) as f64);
    0.4 + 1.2 * h2(wx * 8.0 + q as f64, wy, pl.sd + 1600.0)
}

/// A height as an integer with the same order (for a fast heap).
fn okey(v: f64) -> u64 {
    let b = v.to_bits();
    if b >> 63 == 1 { !b } else { b | (1 << 63) }
}

/// A grid for routing: priority-flood filled heights, receivers, an order in which every cell
/// comes after its receiver.
pub(super) struct Route {
    pub(super) h: Vec<f64>,
    pub(super) r: Vec<u32>,
    pub(super) ord: Vec<u32>,
}

/// Atlas `route`: priority flood from the outlets (flats rise by `EPS`; cells raised in a
/// hollow go through a plain queue, Barnes' Priority-Flood+ε, which spares the heap), descent
/// over the 8 neighbours on the filled heights weighed by `wt(k, q)`, else the flood's parent.
pub(super) fn route(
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
    let mut heap: BinaryHeap<std::cmp::Reverse<(u64, u32)>> = BinaryHeap::new();
    let mut pit: VecDeque<u32> = VecDeque::new();
    for k in 0..n {
        if out[k] != 0 {
            seen[k] = true;
            heap.push(std::cmp::Reverse((okey(h[k]), k as u32)));
        }
    }
    loop {
        let c = if let Some(c) = pit.pop_front() {
            c as usize
        } else if let Some(std::cmp::Reverse((_, c))) = heap.pop() {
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
                heap.push(std::cmp::Reverse((okey(h[kk]), kk as u32)));
            }
        }
    }
    // each cell's receiver: the steepest weighted drop (on all cores: a cell reads only the
    // filled heights)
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

/// Drainage area in cells, from the routing.
pub(super) fn area(rt: &Route) -> Vec<f32> {
    let mut a = vec![1.0f32; rt.r.len()];
    for &k in rt.ord.iter().rev() {
        let d = rt.r[k as usize] as usize;
        if d != k as usize {
            a[d] += a[k as usize];
        }
    }
    a
}

fn dist(k: usize, d: usize, nx: usize) -> f64 {
    let dd = k.abs_diff(d);
    if dd == 1 || dd == nx { 1.0 } else { 1.414 }
}

/// Atlas `evolve`: each round, implicit stream power along the routing (from the outlets up)
/// then hillslope diffusion. `ek` is the rock's erodibility, `dk` the diffusion, `wts` the
/// routing weights.
fn evolve(
    f: &mut [f64],
    out: &[u8],
    nx: usize,
    ny: usize,
    ek: &[f64],
    dk: &[f64],
    wts: &[[f32; 8]],
) {
    let wt = |k: usize, q: usize| f64::from(wts[k][q]);
    for _ in 0..ITERS {
        let rt = route(f, out, nx, ny, &wt);
        let a = area(&rt);
        let mut h = rt.h;
        let mut pit = vec![false; h.len()];
        for k in 0..h.len() {
            // a hollow keeps its pit (Atlas `keepPits`)
            if h[k] > f[k] + KEEP_PIT {
                h[k] = f[k];
                pit[k] = true;
            }
        }
        for &k in &rt.ord {
            let k = k as usize;
            let rk = rt.r[k] as usize;
            if pit[k] || out[k] != 0 || rk == k {
                continue;
            }
            let fk = K * ek[k] * f64::from(a[k]).powf(M) / dist(k, rk, nx);
            h[k] = (h[k] + fk * h[rk]) / (1.0 + fk);
        }
        // the slopes creep twice a round, so the brooks run in soft V's and not in sharp
        // notches (user, 10 Dec)
        for _ in 0..CREEP {
            for j in 1..ny - 1 {
                for i in 1..nx - 1 {
                    let k = j * nx + i;
                    if out[k] != 0 {
                        continue;
                    }
                    let lap = h[k - 1] + h[k + 1] + h[k - nx] + h[k + nx] - 4.0 * h[k];
                    f[k] = h[k] + dk[k] * lap;
                }
            }
            h.copy_from_slice(f);
        }
    }
}

/// Box blur of radius r (cells), edges clamped, on all cores.
pub(super) fn box_blur(v: &[f64], nx: usize, ny: usize, r: usize) -> Vec<f64> {
    let t = par_fill(v.len(), |k| row_mean(v, nx, r, k));
    par_fill(v.len(), |k| column_mean(&t, nx, ny, r, k))
}

/// `box_blur` on the calling thread, for work that already runs on all cores.
fn box_blur_here(v: &[f64], nx: usize, ny: usize, r: usize) -> Vec<f64> {
    let t: Vec<f64> = (0..v.len()).map(|k| row_mean(v, nx, r, k)).collect();
    (0..v.len())
        .map(|k| column_mean(&t, nx, ny, r, k))
        .collect()
}

/// Mean of the cells within r of cell k along its row.
fn row_mean(v: &[f64], nx: usize, r: usize, k: usize) -> f64 {
    let (i, j) = (k % nx, k / nx);
    let (a, b) = (i.saturating_sub(r), (i + r).min(nx - 1));
    v[j * nx + a..=j * nx + b].iter().sum::<f64>() / (b - a + 1) as f64
}

/// Mean of the cells within r of cell k along its column.
fn column_mean(v: &[f64], nx: usize, ny: usize, r: usize, k: usize) -> f64 {
    let (i, j) = (k % nx, k / nx);
    let (a, b) = (j.saturating_sub(r), (j + r).min(ny - 1));
    (a..=b).map(|q| v[q * nx + i]).sum::<f64>() / (b - a + 1) as f64
}

/// One erosion block: the eroded heights of world cells [x0, x0 + w) × [y0, y0 + h).
#[allow(clippy::too_many_arguments)]
fn erode_block(
    g: &Global,
    net: &Network,
    lf: &Landforms,
    sd: f64,
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
) -> Vec<f32> {
    let n = w * h;
    let mut f = vec![0.0; n];
    let mut out = vec![0u8; n];
    let (mut ek, mut dk) = (vec![0.0; n], vec![0.0; n]);
    let mut e0 = vec![0.0; n];
    for k in 0..n {
        let (i, j) = (k % w, k / w);
        let c = tile::cell_stage(g, net, lf, x0 + i, y0 + j, sd, Stage::Pre);
        f[k] = f64::from(c.e);
        e0[k] = f[k];
        if c.water != DRY || i == 0 || j == 0 || i == w - 1 || j == h - 1 {
            out[k] = 1;
        }
        let e = match c.rock {
            v2::SOFT => 1.6,
            v2::LIMESTONE => 0.35,
            v2::VOLCANIC => 0.5,
            _ => 0.22,
        };
        // no erosion under today's ice (the glacier keeps its own bed), fading over 200 m
        let (wx, wy) = (
            (x0 + i) as f64 * CELL_KM + CELL_KM / 2.0,
            (y0 + j) as f64 * CELL_KM + CELL_KM / 2.0,
        );
        let free = smoothc(0.0, 0.2, lf.cold.ice_dist(g, wx, wy));
        // (the walls and heads of glacial valleys are young: ice-smoothed rock, few gullies; user,
        // 11 Dec: no star of gullies in a cirque)
        let young = match g
            .lith
            .get((wy * 1000.0 / g.m) as usize * g.n + ((wx * 1000.0 / g.m) as usize).min(g.n - 1))
        {
            Some(&l) if l != v2::SOFT => super::global::cubic(
                &g.glac,
                g.n,
                wx * 1000.0 / g.m - 0.5,
                wy * 1000.0 / g.m - 0.5,
            )
            .clamp(0.0, 1.0),
            _ => 0.0,
        };
        ek[k] = e * free * (1.0 - 0.75 * young);
        // in mesa country hillslopes wear slowly (Atlas: caps last, buttes stand alone);
        // explicit diffusion is stable under 0.25
        dk[k] = (D * (1.0 - 0.6 * f64::from(c.mk)) * e).min(0.24) * free;
    }
    let pl = Place {
        cx0: x0,
        cy0: y0,
        sd,
    };
    let wts: Vec<[f32; 8]> = (0..n)
        .map(|k| std::array::from_fn(|q| rho8(pl, w, k, q) as f32))
        .collect();
    evolve(&mut f, &out, w, h, &ek, &dk, &wts);
    // only the detail the 100 m pass cannot hold: the change's mean over about 150 m is taken
    // back, so the validated 100 m heights stay and gullies and spurs remain
    let d: Vec<f64> = (0..n)
        .map(|k| if out[k] != 0 { 0.0 } else { f[k] - e0[k] })
        .collect();
    let low = box_blur_here(&box_blur_here(&d, w, h, MEAN_R), w, h, MEAN_R);
    (0..n)
        .map(|k| {
            if out[k] == 0 {
                (f[k] - low[k]) as f32
            } else {
                f[k] as f32
            }
        })
        .collect()
}

/// A block's weight at world cell u along one axis (block index b): 1 in its core, easing to
/// 0 across the overlap, and the weights of two neighbouring blocks add up to 1.
fn block_w(u: usize, b: usize) -> f64 {
    let t = u as f64 - (b * BLOCK) as f64 + OVER as f64 + 0.5;
    let ramp = (2 * OVER) as f64;
    let full = (BLOCK + 2 * OVER) as f64;
    let s = |x: f64| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    if t < ramp {
        s(t / ramp)
    } else if t > full - ramp {
        s((full - t) / ramp)
    } else {
        1.0
    }
}

/// The eroded height of every cell of a sheet, from the world's fixed blocks (all cores; the
/// blocks nearest `start`, world km, first).
pub fn eroded(
    g: &Global,
    net: &Network,
    lf: &Landforms,
    sd: f64,
    blk: Area,
    start: Option<(f64, f64)>,
) -> Vec<f32> {
    let Area { cx0, cy0, nx, ny } = blk;
    let world = net.nt * CELLS;
    let span = |b: usize| {
        let a = (b * BLOCK).saturating_sub(OVER);
        (a, (b * BLOCK + BLOCK + OVER).min(world))
    };
    let mut blocks = Vec::new();
    for by in 0..world.div_ceil(BLOCK) {
        let (y0, y1) = span(by);
        if y1 <= cy0 || y0 >= cy0 + ny {
            continue;
        }
        for bx in 0..world.div_ceil(BLOCK) {
            let (x0, x1) = span(bx);
            if x1 <= cx0 || x0 >= cx0 + nx {
                continue;
            }
            blocks.push((bx, by));
        }
    }
    let centre = |b: &(usize, usize)| {
        (
            ((b.0 * BLOCK + BLOCK / 2) as f64) * CELL_KM,
            ((b.1 * BLOCK + BLOCK / 2) as f64) * CELL_KM,
        )
    };
    let near_start = |b: &(usize, usize)| {
        start.map_or(0.0, |(sx, sy)| {
            let (x, y) = centre(b);
            hypot(x - sx, y - sy)
        })
    };
    blocks.sort_by(|a, b| near_start(a).total_cmp(&near_start(b)));
    // the blocks within 5 km of the start: when they are done, the start area is ready
    let first = blocks.iter().filter(|b| near_start(b) < 5.0).count();
    // each block's result is kept, then the blocks are summed in their fixed order: summing
    // them as the threads finish gave different last bits from one run to the next (17 Dec)
    let done: Mutex<(Vec<Option<Vec<f32>>>, usize)> = Mutex::new((vec![None; blocks.len()], 0));
    let next = AtomicUsize::new(0);
    let t0 = std::time::Instant::now();
    std::thread::scope(|s| {
        for _ in 0..threads().min(blocks.len()) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= blocks.len() {
                        break;
                    }
                    let (bx, by) = blocks[i];
                    let ((x0, x1), (y0, y1)) = (span(bx), span(by));
                    let e = erode_block(g, net, lf, sd, x0, y0, x1 - x0, y1 - y0);
                    let mut d = done.lock().expect("erosion blocks");
                    d.0[i] = Some(e);
                    d.1 += 1;
                    if start.is_some() && first > 0 && d.1 == first {
                        eprintln!(
                            "  start area ready ({first} blocks within 5 km): {:.1} s",
                            t0.elapsed().as_secs_f64()
                        );
                    }
                }
            });
        }
    });
    let (done, _) = done.into_inner().expect("erosion blocks");
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_by_key(|&i| (blocks[i].1, blocks[i].0));
    let (mut acc, mut wsum) = (vec![0.0f64; nx * ny], vec![0.0f32; nx * ny]);
    for i in order {
        let (bx, by) = blocks[i];
        let ((x0, x1), (y0, y1)) = (span(bx), span(by));
        let e = done[i].as_ref().expect("every erosion block is done");
        for y in y0.max(cy0)..y1.min(cy0 + ny) {
            let wy = block_w(y, by);
            for x in x0.max(cx0)..x1.min(cx0 + nx) {
                let wv = block_w(x, bx) * wy;
                let k = (y - cy0) * nx + x - cx0;
                acc[k] += wv * f64::from(e[(y - y0) * (x1 - x0) + x - x0]);
                wsum[k] += wv as f32;
            }
        }
    }
    acc.iter()
        .zip(&wsum)
        .map(|(&v, &w)| (v / f64::from(w).max(1e-12)) as f32)
        .collect()
}

/// Effective rain (mm: how wet the ground is, `Global::p_eff`) and temperature at a world point,
/// from the 100 m grids (nearest cell).
fn climate(g: &Global, x: f64, y: f64) -> (f64, f64) {
    let gk = g.m / 1000.0;
    let i = ((x / gk) as usize).min(g.n - 1);
    let j = ((y / gk) as usize).min(g.n - 1);
    (f64::from(g.p_eff[j * g.n + i]), f64::from(g.t[j * g.n + i]))
}

/// Builds the sheet of the block's nx × ny cells from world cell (cx0, cy0).
pub fn build(g: &Global, net: &Network, lf: &Landforms, blk: Area, sd: f64) -> Sheet {
    build_from(g, net, lf, blk, sd, None)
}

/// `build`, the erosion blocks nearest `start` (world km) first.
pub fn build_from(
    g: &Global,
    net: &Network,
    lf: &Landforms,
    blk: Area,
    sd: f64,
    start: Option<(f64, f64)>,
) -> Sheet {
    let Area { cx0, cy0, nx, ny } = blk;
    let n = nx * ny;
    let pos = |k: usize| {
        (
            (cx0 + k % nx) as f64 * CELL_KM + CELL_KM / 2.0,
            (cy0 + k / nx) as f64 * CELL_KM + CELL_KM / 2.0,
        )
    };
    // DETAIL_TIME=1: the time of each step, for profiling
    let timing = std::env::var("DETAIL_TIME").is_ok();
    let t0 = std::cell::Cell::new(std::time::Instant::now());
    let tick = |what: &str| {
        if timing {
            eprintln!("  {what}: {:.1} s", t0.get().elapsed().as_secs_f64());
            t0.set(std::time::Instant::now());
        }
    };
    let pl = Place { cx0, cy0, sd };
    let wt = |k: usize, q: usize| rho8(pl, nx, k, q);
    // 1 and 2. the solid relief, eroded
    let eroded = eroded(g, net, lf, sd, blk, start);
    tick("solid relief and erosion");
    // 3. the surface features
    let mut cells = par_cells(nx, ny, |a, b| {
        let k = b * nx + a;
        tile::cell_stage(
            g,
            net,
            lf,
            cx0 + a,
            cy0 + b,
            sd,
            Stage::Post(f64::from(eroded[k])),
        )
    });
    tick("surface features");
    // dunes leave steep ground (C2 review, 12 Dec): the dunes are laid from the 100 m slope,
    // so a scarp that only the 20 m ground carries had linear dunes running up and over it; on
    // the bare ground's 20 m slope the sand thins out from about 8° and is gone by 14°
    dunes_off_steep(&mut cells, nx, ny);
    // 3b. canyon networks on raised dry plateaus (before the hollows, so the streams are
    // routed along the canyon floors)
    let cany = canyons(g, lf, &mut cells, blk, sd, &wt);
    tick("canyons");
    // 3c. badlands under a rim (soft rock, dry, some relief), on the ground as the canyons left it
    let bad = super::badlands::build(g, lf, &mut cells, blk, sd, &wt, &cany);
    tick("badlands");
    // 3c2. multi-convex hills and swampy creek floors in the humid tropics (2c-4g)
    let swamp = super::tropical::hills(g, &mut cells, blk, sd, &wt);
    for (c, s) in cells.iter_mut().zip(&swamp) {
        c.swamp = *s && c.water == DRY;
    }
    drop(swamp);
    tick("multi-convex hills");
    // 3c3. short ravines in the edges of wet, soft plateaus (E13)
    super::ravines::build(g, &mut cells, blk, sd, &wt);
    tick("ravined edges");
    // 3d. dolines on limestone (2c-4c): sinks for the hollows and the streams
    let mut dol = super::karst::dolines(g, &mut cells, blk, sd, &wt);
    tick("dolines");
    // 3e. blind valleys: streams coming onto a limestone mass sink at a swallow hole
    let sinks: Vec<usize> = dol.iter().map(|d| d.sink).collect();
    let blind = super::karst::blind_valleys(g, &mut cells, blk, sd, &wt, &sinks);
    drop(sinks);
    tick("blind valleys");
    // 3e'. seasonal lakes (B6): shallow closed hollows on dry plains, sinks for the streams
    let lag = super::wetlands::lagunas(g, &mut cells, blk, sd, &wt);
    tick("seasonal lakes");
    // 3f. coasts (2c-4e, Atlas stage 7): cliffs, sand barriers and lagoons, estuaries, deltas
    let delta_lines = super::coast::build(g, net, &mut cells, blk, sd, &wt, lf);
    tick("coasts");
    // 3g. the ice's borders smoothed (user, 11 Dec)
    smooth_ice(&mut cells, nx, ny);
    tick("ice borders");
    // 3h. scree cones under the cliffs
    super::scree::build(g, &mut cells, blk, sd);
    tick("scree cones");
    // 4. hollows (a doline is a sink: it stays open)
    let mut out: Vec<u8> = (0..n)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            let w = cells[k].water;
            u8::from((w != DRY && w != POND) || i == 0 || j == 0 || i == nx - 1 || j == ny - 1)
        })
        .collect();
    for d in &dol {
        out[d.sink] = 1;
    }
    for &k in blind.iter().chain(&lag) {
        out[k] = 1;
    }
    {
        let e0: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
        let rt = route(&e0, &out, nx, ny, &wt);
        let deep = |k: usize| rt.h[k] - e0[k] > EPS * 0.5;
        let mut comp = vec![false; n];
        for s in 0..n {
            if comp[s] || out[s] != 0 || !deep(s) {
                continue;
            }
            let mut grp = vec![s as u32];
            comp[s] = true;
            let mut qi = 0;
            while qi < grp.len() {
                let c = grp[qi] as usize;
                qi += 1;
                let (ci, cj) = ((c % nx) as i64, (c / nx) as i64);
                for (di, dj) in NB {
                    let (i, j) = (ci + di, cj + dj);
                    if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                        continue;
                    }
                    let kk = j as usize * nx + i as usize;
                    if !comp[kk] && out[kk] == 0 && deep(kk) {
                        comp[kk] = true;
                        grp.push(kk as u32);
                    }
                }
            }
            let (x, y) = pos(s);
            let (p, t) = climate(g, x, y);
            // (cold country dries out little: its hollows hold water however little it rains, and
            // no salt gathers; in cold dry country only their deep parts, the rest is tundra:
            // user, 11 Dec)
            let cold = t < PAN_WARM;
            let deep_min = if cold && dry_k(p) >= 0.5 {
                POND_DEPTH_COLD
            } else {
                POND_DEPTH
            };
            let n_deep = grp
                .iter()
                .filter(|&&k| rt.h[k as usize] - e0[k as usize] > deep_min)
                .count();
            let level = grp
                .iter()
                .map(|&k| rt.h[k as usize])
                .fold(f64::MAX, f64::min);
            // limestone drains underground (Atlas karstFill, design v46): its hollows are
            // filled dry, except a large one (700 cells, 28 ha) that may hold a lake, as a
            // flooded polje
            let lime = grp
                .iter()
                .filter(|&&k| cells[k as usize].rock == v2::LIMESTONE)
                .count();
            let karst = lime * 10 > grp.len() * 4 && grp.len() < 700;
            // no pond in badlands: the clay sheds water and the washes drain (geology model)
            // nor on high crystalline crests: their lakes are the glacial valleys' (user, 11 Dec)
            let gc = (y * 1000.0 / g.m) as usize * g.n + (x * 1000.0 / g.m) as usize;
            let high = cells[s].rock == v2::CRYSTALLINE
                && cells[s].e > 1.5
                && g.relief.get(gc).is_some_and(|&r| r > 0.4);
            let in_bad = grp.iter().any(|&k| bad.zone[k as usize]);
            let pond = (dry_k(p) < 0.5 || cold)
                && n_deep >= POND_CELLS
                && cells[s].ice == 0
                && !karst
                && !in_bad
                && !high;
            // a salt pan: the flat floor of a closed hollow in desert, away from the dunes
            // (Atlas panM: no salt in the corridors between dunes)
            // a salt pan (design: closed hollows become pans where washes end): a real basin,
            // at least half a metre deep, clear of dune fields (Atlas panM: no salt in the
            // corridors between dunes) and of rivers that run all year (no river crosses a pan)
            let pan = p < PAN_RAIN
                && !cold
                && grp.len() >= PAN_CELLS
                && grp
                    .iter()
                    .any(|&k| rt.h[k as usize] - e0[k as usize] > PAN_DEPTH)
                && grp.iter().all(|&k| {
                    let k = k as usize;
                    let c = &cells[k];
                    let (ci, cj) = ((k % nx) as i64, (k / nx) as i64);
                    let river_by = NB.iter().any(|&(di, dj)| {
                        let (i, j) = (ci + di, cj + dj);
                        i >= 0
                            && j >= 0
                            && i < nx as i64
                            && j < ny as i64
                            && matches!(
                                cells[j as usize * nx + i as usize].water,
                                STREAM | tile::RIVER
                            )
                    });
                    c.dune < 0.5
                        && c.ice == 0
                        && c.water == DRY
                        && !river_by
                        && !cany[k]
                        && !bad.zone[k]
                })
                && grp.iter().step_by(7).all(|&k| {
                    let (x, y) = pos(k as usize);
                    lf.dry.fields(g, x, y).0 < 0.12
                });
            for &k in &grp {
                let k = k as usize;
                if pond && rt.h[k] - e0[k] > deep_min {
                    cells[k].e = level as f32;
                    cells[k].water = POND;
                } else if cells[k].water == DRY {
                    cells[k].e = rt.h[k] as f32;
                    // a desert lake already dried to a pan (tile.rs) keeps it
                    cells[k].pan = pan || cells[k].pan;
                    cells[k].kdry = karst;
                }
            }
        }
    }
    tick("hollows");
    // 5. streams on the final surface. Water passes through lakes and ponds as the 100 m pass
    // lets it (every lake spills), so a lake's outflow carries the whole basin above it
    // (TRANSMISSION 262); the sea, the trunks (which carry their own flow) and the sheet's
    // edge end a course.
    let fin: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
    let mut out: Vec<u8> = (0..n)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            let w = cells[k].water;
            u8::from(
                (w != DRY && w != tile::LAKE && w != POND)
                    || i == 0
                    || j == 0
                    || i == nx - 1
                    || j == ny - 1,
            )
        })
        .collect();
    // streams end in dolines and blind valleys (swallow holes)
    for d in &dol {
        out[d.sink] = 1;
    }
    for &k in blind.iter().chain(&lag) {
        out[k] = 1;
    }
    // the routing surface: the ground, with a shallow groove along every 100 m course that
    // shapes a valley (not the trunks, already cut), so the routed river keeps to its valley
    let (guide, floor) = course_guide(g, net, blk, &fin, &cells);
    let rsurf: Vec<f64> = (0..n)
        // (no water crosses the land a glacier pushes up: it runs round it, user, 11 Dec)
        .map(|k| {
            if cells[k].push > 0.0015 {
                fin[k] + PUSH_WALL
            } else {
                (fin[k] - GUIDE_DEPTH * f64::from(guide[k])).min(floor[k])
            }
        })
        .collect();
    drop(guide);
    drop(floor);
    let rt = route(&rsurf, &out, nx, ny, &wt);
    tick("streams: routed");
    drop(rsurf);
    let rr = |k: usize| rt.r[k] as usize;
    let cell_km2 = CELL_KM * CELL_KM;
    // discharge (km² × m of runoff, as the global pass) and the Atlas head measure
    let (mut q, mut hq) = (vec![0.0f32; n], vec![0.0f32; n]);
    for k in 0..n {
        let (x, y) = pos(k);
        // (the rain itself: `runoff_m` takes the evaporation off)
        let gk = g.m / 1000.0;
        let gc = ((y / gk) as usize).min(g.n - 1) * g.n + ((x / gk) as usize).min(g.n - 1);
        let (p, t) = (f64::from(g.p[gc]), f64::from(g.t[gc]));
        q[k] = (cell_km2 * runoff_m(p, t)) as f32;
        // flow over number (user, 7 Dec, Proposed): past about 800 mm more rain no longer
        // starts more streams (forest and deep soil take it in); the streams carry it
        hq[k] = (cell_km2 * (p / 1500.0).clamp(0.08, WET_HEAD_CAP)) as f32;
    }
    for &k in rt.ord.iter().rev() {
        let (k, d) = (k as usize, rr(k as usize));
        if d != k {
            q[d] += q[k];
            hq[d] += hq[k];
        }
    }
    let qk = |k: usize| f64::from(q[k]);
    let a = area(&rt);
    // no channel on ice or on dunes (water soaks into the sand, Atlas `noChan: dunes`), nor on
    // other water (lakes, trunks, ponds), which the flow crosses without a line
    // nor on land pushed up by a glacier: the water the ice holds behind it seeps through the
    // rubble and comes out at its foot
    // nor on a salt pan: a flood spreads over the level floor and dries there (user, 22 Dec:
    // the washes crossed it in straight parallel lines)
    let no_ch = |k: usize| {
        cells[k].ice > 0
            || cells[k].dune >= 2.0
            || cells[k].water != DRY
            || cells[k].push > 0.0015
            || cells[k].pan
    };
    let mut inn: Vec<bool> = (0..n)
        .map(|k| out[k] == 0 && f64::from(hq[k]) >= HEAD && !no_ch(k))
        .collect();
    for k in 0..n {
        if !inn[k] {
            continue;
        }
        let mut c = k;
        for _ in 0..n {
            let d = rr(c);
            if d == c || out[d] != 0 || no_ch(d) || inn[d] {
                break;
            }
            inn[d] = true;
            c = d;
        }
    }
    // a wash stops where the sand begins and soaks away there; the network above it stays
    // (the Atlas drops the whole network, which on a world drops every stream of a basin that
    // ends in a dune field, TRANSMISSION 259)
    // stems: from a head down to a junction or an outlet; the main upstream is the largest
    let stems_of = |inn: &[bool]| -> (Vec<Vec<u32>>, Vec<u32>, Vec<u32>) {
        let mut up = vec![NONE; n];
        for k in 0..n {
            if inn[k] {
                let d = rr(k);
                if d != k && inn[d] && (up[d] == NONE || a[k] > a[up[d] as usize]) {
                    up[d] = k as u32;
                }
            }
        }
        let mut stems = Vec::new();
        let mut sid = vec![NONE; n];
        for k in 0..n {
            if !inn[k] || up[k] != NONE {
                continue;
            }
            let mut nodes = vec![k as u32];
            let mut c = k;
            loop {
                let d = rr(c);
                if d == c || !inn[d] || up[d] as usize != c {
                    break;
                }
                nodes.push(d as u32);
                c = d;
            }
            for &nd in &nodes {
                sid[nd as usize] = stems.len() as u32;
            }
            stems.push(nodes);
        }
        (stems, sid, up)
    };
    let last_of = |s: &Vec<u32>| *s.last().unwrap() as usize;
    tick("streams: discharge, heads");
    // a headwater begins in a hollow, never on a rib: from v8 its head moves down past the
    // last place, in its first 60 %, where the ground falls away on both its sides
    if g.version >= 8 {
        let rib = |s: &[u32], i: usize| {
            let at = |q: usize| ((s[q] as usize % nx) as f64, (s[q] as usize / nx) as f64);
            let (x, y) = at(i);
            let ((ax, ay), (bx, by)) = (at(i.saturating_sub(2)), at((i + 2).min(s.len() - 1)));
            let l = hypot(bx - ax, by - ay).max(1e-9);
            let (ux, uy) = ((ay - by) / l, (bx - ax) / l);
            [1.0, -1.0].iter().all(|side| {
                (2..=5).any(|r| {
                    let (i2, j2) = (
                        (x + side * f64::from(r) * ux).round(),
                        (y + side * f64::from(r) * uy).round(),
                    );
                    i2 >= 0.0
                        && j2 >= 0.0
                        && i2 < nx as f64
                        && j2 < ny as f64
                        && fin[j2 as usize * nx + i2 as usize] < fin[s[i] as usize] - RIB_SIDE
                })
            })
        };
        let (stems, sid, _) = stems_of(&inn);
        // where the first side stream joins each stem: above it only its own water runs
        let mut first = vec![usize::MAX; stems.len()];
        let mut place = vec![0u32; n];
        for s in &stems {
            for (i, &k) in s.iter().enumerate() {
                place[k as usize] = i as u32;
            }
        }
        for (q, s) in stems.iter().enumerate() {
            let d = rr(last_of(s));
            if inn[d] && sid[d] as usize != q {
                let o = sid[d] as usize;
                first[o] = first[o].min(place[d] as usize);
            }
        }
        for (q, s) in stems.iter().enumerate() {
            let end = (s.len() * 3 / 5).min(first[q]);
            // (only headwaters too small to run all year, and none a lake or a glacier feeds)
            let (hi, hj) = ((s[0] as usize % nx) as i64, (s[0] as usize / nx) as i64);
            let fed = NB.iter().any(|&(di, dj)| {
                let (i, j) = (hi + di, hj + dj);
                i >= 0 && j >= 0 && i < nx as i64 && j < ny as i64 && {
                    let c = &cells[j as usize * nx + i as usize];
                    c.water != DRY || c.ice > 0
                }
            });
            let small = f64::from(a[s[end.min(s.len() - 1)] as usize]) * cell_km2 < PERM_AREA;
            if fed || !small {
                continue;
            }
            if let Some(i) = (0..end).rev().find(|&i| rib(s, i)) {
                for &k in &s[..=i] {
                    inn[k as usize] = false;
                }
            }
        }
        tick("streams: heads off ribs");
    }
    // pruning: short first-order brooks, and brooks running beside another
    for _ in 0..4 {
        let (stems, sid, _) = stems_of(&inn);
        let mut trib = vec![0usize; stems.len()];
        for s in &stems {
            let last = last_of(s);
            let d = rr(last);
            if d != last && inn[d] {
                trib[sid[d] as usize] += 1;
            }
        }
        let mut cand: Vec<usize> = (0..stems.len())
            .filter(|&i| trib[i] == 0 && channel_width(qk(last_of(&stems[i]))) < 6.0)
            .collect();
        cand.sort_by(|&x, &y| a[last_of(&stems[x])].total_cmp(&a[last_of(&stems[y])]));
        let mut changed = false;
        for i in cand {
            let s = &stems[i];
            let last = last_of(s);
            let junction = rr(last) != last && inn[rr(last)];
            let len = s.len() as f64 * CELL_KM;
            let mut kill = (junction && len < MIN_LEN) || len < MIN_LEN * 0.5;
            if !kill && s.len() > 3 {
                let mut near = 0;
                for &nd in &s[..s.len() - 3] {
                    let nd = nd as usize;
                    let (ni, nj) = ((nd % nx) as i64, (nd / nx) as i64);
                    let mut hit = false;
                    'o: for dj in -PAR_CELLS..=PAR_CELLS {
                        for di in -PAR_CELLS..=PAR_CELLS {
                            let (ii, jj) = (ni + di, nj + dj);
                            if ii < 0 || jj < 0 || ii >= nx as i64 || jj >= ny as i64 {
                                continue;
                            }
                            let kk = jj as usize * nx + ii as usize;
                            if inn[kk] && sid[kk] as usize != i {
                                hit = true;
                                break 'o;
                            }
                        }
                    }
                    near += usize::from(hit);
                }
                kill = near as f64 / (s.len() - 3) as f64 > 0.45;
            }
            if kill {
                for &nd in s {
                    inn[nd as usize] = false;
                }
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let (stems, _, up) = stems_of(&inn);
    tick("streams: pruned");
    // the stream cells, numbered: positions and levels are kept for them only
    let mut idx = vec![NONE; n];
    let mut nodes: Vec<u32> = Vec::new();
    for (k, &v) in inn.iter().enumerate() {
        if v {
            idx[k] = nodes.len() as u32;
            nodes.push(k as u32);
        }
    }
    let ix = |k: usize| idx[k] as usize;
    // water level: never rises downstream
    let mut z: Vec<f64> = nodes.iter().map(|&k| fin[k as usize]).collect();
    for &k in rt.ord.iter().rev() {
        let k = k as usize;
        if inn[k] {
            let d = rr(k);
            if d != k && inn[d] {
                z[ix(d)] = z[ix(d)].min(z[ix(k)]);
            }
        }
    }
    tick("streams: levels");
    // 5a. knickpoints (waterfalls, user 7 Dec, TRANSMISSION 285): where a stream runs steeply
    // over hard rock, or comes down the wall of a trough of the last cold age (a hanging
    // valley), its drop gathers into one or a few ledges with a gentle bench between them
    // (layered rock gives tiers). The bed is only lowered, never raised: below each ledge the
    // stream runs in a short gorge where the fall has worn back. `knick`: the stretches, as
    // (x, y, old level, new level) points, for the gorge cut once the lines are drawn.
    let flow_need = |k: usize| {
        let (x, y) = pos(k);
        let (p, t) = climate(g, x, y);
        let gk = g.m / 1000.0;
        let gc = ((y / gk) as usize).min(g.n - 1) * g.n + ((x / gk) as usize).min(g.n - 1);
        super::global::perm_need(
            cells[k].rock,
            p,
            t,
            super::global::dry_year(g.version, g.warm[gc]),
        )
    };
    // running all year: enough water, and (user, 7 Dec: water to find and to cross) a
    // catchment of at least `PERM_AREA`, so short headwater branches are seasonal even in
    // wet country (Proposed); once a stream runs all year, it does downstream too (design:
    // flow only grows downstream)
    let mut perm = vec![false; n];
    for &k in rt.ord.iter().rev() {
        let k = k as usize;
        if !inn[k] {
            continue;
        }
        perm[k] =
            perm[k] || (qk(k) / flow_need(k) >= 1.0 && f64::from(a[k]) * cell_km2 >= PERM_AREA);
        let d = rr(k);
        // (but in a desert a small stream from wetter country soon sinks in the sand)
        let (x, y) = pos(d);
        let desert = climate(g, x, y).0 < 185.0 && qk(d) / flow_need(d) < 1.0;
        if perm[k] && d != k && inn[d] && !desert {
            perm[d] = true;
        }
    }
    let perennial = |k: usize| perm[k];
    // (points, ledges)
    let mut knick: Vec<(Knick, usize)> = Vec::new();
    for s in &stems {
        let l = s.len();
        if l < 3 {
            continue;
        }
        let zs: Vec<f64> = s.iter().map(|&k| z[ix(k as usize)]).collect();
        let mut sacc = vec![0.0; l];
        for t in 1..l {
            let (p, q) = (pos(s[t - 1] as usize), pos(s[t] as usize));
            sacc[t] = sacc[t - 1] + hypot(q.0 - p.0, q.1 - p.1);
        }
        let mut last_ledge = -1e9;
        let len = |i: usize| {
            let (p, q) = (pos(s[i] as usize), pos(s[i + 1] as usize));
            hypot(q.0 - p.0, q.1 - p.1)
        };
        // the gentler test where the stream comes down into a trough
        let tr_at = |i: usize| {
            let (x, y) = pos(s[i] as usize);
            lf.cold.ice_at(g, x, y).1
        };
        let steep = |i: usize| {
            let lim = if tr_at(i + 1) > 0.3 {
                KNICK_SLOPE_TROUGH
            } else {
                KNICK_SLOPE
            };
            (zs[i] - zs[i + 1]) / len(i) >= lim
        };
        let mut i = 0;
        while i + 1 < l {
            if !steep(i) {
                i += 1;
                continue;
            }
            let (i0, mut j, mut gap, mut i1) = (i, i, 0, i + 1);
            while j + 1 < l {
                if steep(j) {
                    i1 = j + 1;
                    gap = 0;
                } else {
                    gap += 1;
                    if gap > 1 {
                        break;
                    }
                }
                j += 1;
            }
            i = i1 + 1;
            let (run0, run1) = (i0, i1);
            // a knickpoint is local: a long steep run is taken in pieces of at most
            // `KNICK_RUN`, each with its own ledges
            let mut i0 = run0;
            while i0 < run1 {
                let mut i1 = i0 + 1;
                let mut run = len(i0);
                while i1 < run1 && run + len(i1) <= KNICK_RUN {
                    run += len(i1);
                    i1 += 1;
                }
                let w0 = i0;
                i0 = i1;
                let i0 = w0;
                let d = zs[i0] - zs[i1];
                let k0 = s[i0] as usize;
                if d * 1000.0 < KNICK_MIN || f64::from(a[k0]) * cell_km2 < KNICK_AREA {
                    continue;
                }
                let (x0, y0) = pos(k0);
                let trough = tr_at(i1);
                let hanging = trough > 0.3 && tr_at(i0) < 0.5;
                // only streams that run all year wear ledges (a seasonal one falls only over
                // the cliffs already there), but for a stream entering a glacial trough (a
                // hanging valley) or in cold country (under 2 °C), whose snowmelt floods wear
                // its bed (A7, Proposed); at most one every `KNICK_GAP` along a stream
                let melt = climate(g, x0, y0).1 < 2.0;
                if !(perennial(k0) || hanging || melt) || sacc[i0] - last_ledge < KNICK_GAP {
                    continue;
                }
                let rock = cells[k0].rock;
                let hard = matches!(rock, v2::CRYSTALLINE | v2::LIMESTONE | v2::VOLCANIC);
                let r = h2(x0 * 50.0, y0 * 50.0, sd + 1640.0);
                // broken rock and soft beds mostly keep a cascading torrent
                if !(hanging || (hard && r < 0.4) || (d > 0.05 && r < 0.12)) {
                    continue;
                }
                let layered = matches!(rock, v2::LIMESTONE | v2::SOFT | v2::VOLCANIC);
                let r2 = h2(x0 * 50.0, y0 * 50.0, sd + 1641.0);
                let tiers = if layered {
                    (1 + (d * 1000.0 / 70.0 * (0.4 + 0.8 * r2)) as usize).min(3)
                } else if d > 0.16 {
                    2
                } else {
                    1
                };
                let total: f64 = (i0..i1).map(len).sum();
                let span = total / tiers as f64;
                let mut st = Vec::with_capacity(i1 - i0 + 1);
                let mut c = 0.0;
                for t in i0..=i1 {
                    if t > i0 {
                        c += len(t - 1);
                    }
                    let zn = if t == i0 {
                        zs[i0]
                    } else {
                        // ledges passed: one at each `span` from the lip, the first at the lip
                        let m = (((c - 1e-9) / span).floor() as usize + 1).min(tiers);
                        let bench = zs[i0] - m as f64 * d / tiers as f64;
                        let next = (m as f64 * span).min(total);
                        (bench + KNICK_BENCH * (next - c).max(0.0)).min(zs[t])
                    };
                    z[ix(s[t] as usize)] = zn;
                    st.push((s[t] as usize, zs[t], zn));
                }
                knick.push((st, tiers));
                last_ledge = sacc[i0];
            }
        }
    }
    let level = |k: usize| if inn[k] { z[ix(k)] } else { fin[k] };
    tick("streams: falls, all year");
    // geometry: cell centres smoothed together, then held on low ground (Atlas smoothHeld)
    let bil = |x: f64, y: f64| -> f64 {
        let fx = (x / CELL_KM - 0.5 - cx0 as f64).clamp(0.0, nx as f64 - 1.001);
        let fy = (y / CELL_KM - 0.5 - cy0 as f64).clamp(0.0, ny as f64 - 1.001);
        let (i, j) = (fx as usize, fy as usize);
        let (tx, ty) = (fx - i as f64, fy - j as f64);
        let v = |a: usize, b: usize| fin[b * nx + a];
        (v(i, j) * (1.0 - tx) + v(i + 1, j) * tx) * (1.0 - ty)
            + (v(i, j + 1) * (1.0 - tx) + v(i + 1, j + 1) * tx) * ty
    };
    // other water (trunks, lakes, oxbows, ponds) at a point: a line never moves onto it
    let wet = |x: f64, y: f64| {
        let (i, j) = (
            (x / CELL_KM).floor() as i64 - cx0 as i64,
            (y / CELL_KM).floor() as i64 - cy0 as i64,
        );
        i >= 0
            && j >= 0
            && (i as usize) < nx
            && (j as usize) < ny
            && cells[j as usize * nx + i as usize].water != DRY
    };
    let mut ps: Vec<(f64, f64)> = nodes.iter().map(|&k| pos(k as usize)).collect();
    let pass = |p: &[(f64, f64)], held: bool| -> Vec<(f64, f64)> {
        let mut o = p.to_vec();
        for (ni, &k) in nodes.iter().enumerate() {
            let k = k as usize;
            let (u, d) = (up[k], rr(k));
            if u == NONE || d == k || !inn[d] {
                continue;
            }
            let (pu, pd) = (p[ix(u as usize)], p[ix(d)]);
            let nq = (
                (pu.0 + 2.0 * p[ni].0 + pd.0) / 4.0,
                (pu.1 + 2.0 * p[ni].1 + pd.1) / 4.0,
            );
            if (held && bil(nq.0, nq.1) > fin[k] + 0.0015) || wet(nq.0, nq.1) {
                continue;
            }
            o[ni] = nq;
        }
        o
    };
    for _ in 0..16 {
        ps = pass(&ps, false);
    }
    for _ in 0..40 {
        ps = pass(&ps, true);
    }
    tick("streams: geometry");
    // the wander (Atlas hydroNet geometry): a bend length drifting along the course, a short
    // second wave and a wobble, larger on flat ground; each bank limits the swing to the room
    // before the ground rises 4 m, a point never moves onto ground 1.5 m above its cell, and a
    // tributary takes on the shift of the stream it joins near the junction
    let px = 0.005; // the Atlas's pixel, km
    let slope_at = |k: usize| {
        let (i, j) = (k % nx, k / nx);
        let (a0, a1) = (i.saturating_sub(1), (i + 1).min(nx - 1));
        let (b0, b1) = (j.saturating_sub(1), (j + 1).min(ny - 1));
        let gx = (fin[j * nx + a1] - fin[j * nx + a0]) / ((a1 - a0).max(1) as f64 * CELL_KM);
        let gy = (fin[b1 * nx + i] - fin[b0 * nx + i]) / ((b1 - b0).max(1) as f64 * CELL_KM);
        hypot(gx, gy)
    };
    let room = |x: f64, y: f64, nxv: f64, nyv: f64, sg: f64| {
        let h0 = bil(x, y);
        let mut t = 2.0 * px;
        while t < 90.0 * px {
            if bil(x + nxv * t * sg, y + nyv * t * sg) > h0 + 0.004 {
                return t;
            }
            t += 2.0 * px;
        }
        90.0 * px
    };
    let mut pf = ps.clone();
    let mut disp = vec![(0.0f64, 0.0f64); nodes.len()];
    let mut order: Vec<usize> = (0..stems.len()).collect();
    order.sort_by(|&x, &y| a[last_of(&stems[y])].total_cmp(&a[last_of(&stems[x])]));
    for &si in &order {
        let st = &stems[si];
        let l = st.len();
        let last = st[l - 1] as usize;
        let tail = rr(last);
        let junction = tail != last && inn[tail];
        let tail_p = if junction { pf[ix(tail)] } else { pos(tail) };
        let mut sdist = vec![0.0; l];
        let mut acc = 0.0;
        let mut prev = tail_p;
        for i in (0..l).rev() {
            let p = ps[ix(st[i] as usize)];
            acc += hypot(p.0 - prev.0, p.1 - prev.1);
            sdist[i] = acc;
            prev = p;
        }
        let total = acc;
        let dt = if junction { disp[ix(tail)] } else { (0.0, 0.0) };
        let (hx, hy) = pos(st[0] as usize);
        let seed = (h2(hx * 50.0, hy * 50.0, sd + 1620.0) * 900.0).floor();
        let mut phase = h2(hx * 50.0, hy * 50.0, sd + 1621.0) * 6.0;
        let mut phase2 = h2(hx * 50.0, hy * 50.0, sd + 1622.0) * 6.0;
        for i in (0..l).rev() {
            let k = st[i] as usize;
            let ni = ix(k);
            let w = channel_width(qk(k));
            let small = w < 1.6 * 5.0;
            let fp = 1.0 - smoothc(0.01, 0.08, slope_at(k));
            let lam0 = if small {
                (16.0 + 14.0 * fp) * px
            } else {
                (11.0 * w / 5.0).clamp(30.0, 420.0) * px
            };
            let lam = lam0 * (0.6 + 0.8 * vn(sdist[i] / (lam0 * 2.5), 5.0, seed));
            let amp = if small {
                (1.0 + 3.0 * fp) * px
            } else {
                lam0 * (0.05 + 0.22 * fp)
            } * (0.45 + 1.1 * vn(sdist[i] / (lam0 * 1.7), 7.0, seed));
            let ds = if i < l - 1 {
                sdist[i] - sdist[i + 1]
            } else {
                sdist[i]
            };
            phase += ds / lam;
            phase2 += ds / (lam0 * 0.31);
            let pa = if i > 0 {
                ps[ix(st[i - 1] as usize)]
            } else {
                ps[ni]
            };
            let pb = if i < l - 1 {
                ps[ix(st[i + 1] as usize)]
            } else {
                tail_p
            };
            let (tx, ty) = (pb.0 - pa.0, pb.1 - pa.1);
            let tl = hypot(tx, ty).max(1e-9);
            let (nxv, nyv) = (-ty / tl, tx / tl);
            let tau = std::f64::consts::TAU;
            let nv = 0.72 * (tau * phase + 1.6 * vn(phase * 0.3, 0.0, seed)).sin()
                + if small { 0.25 } else { 0.1 } * (tau * phase2 + seed).sin()
                + if small { 0.3 } else { 0.1 }
                    * (2.0 * fbm(sdist[i] / (lam0 * 0.18), 0.5, 13.0 + seed % 50.0, 2) - 1.0);
            let taper =
                smoothc(0.0, lam0 * 0.5, sdist[i]) * smoothc(0.0, lam0 * 0.3, total - sdist[i]);
            let inh = (1.0 - sdist[i] / (30.0 * px)).max(0.0);
            let mut v = nv * amp * taper;
            let sg = if v >= 0.0 { 1.0 } else { -1.0 };
            v = sg * v.abs().min(0.42 * room(ps[ni].0, ps[ni].1, nxv, nyv, sg));
            let mut d = (nxv * v + dt.0 * inh, nyv * v + dt.1 * inh);
            let mut p = (ps[ni].0 + d.0, ps[ni].1 + d.1);
            let top = fin[k] + 0.0015;
            if bil(p.0, p.1) > top || wet(p.0, p.1) {
                let (cxk, cyk) = pos(k);
                let (ex, ey) = (p.0 - cxk, p.1 - cyk);
                let mut tk = 0.0;
                let mut tb = 0.8;
                while tb > 0.01 {
                    let (qx, qy) = (cxk + ex * tb, cyk + ey * tb);
                    if bil(qx, qy) <= top && !wet(qx, qy) {
                        tk = tb;
                        break;
                    }
                    tb -= 0.2;
                }
                p = (cxk + ex * tk, cyk + ey * tk);
                d = (p.0 - ps[ni].0, p.1 - ps[ni].1);
            }
            disp[ni] = d;
            pf[ni] = p;
        }
    }
    let ps = pf;
    tick("streams: wander");
    // the lines, and their cells cut by the channel's depth
    let mut streams = Vec::new();
    for s in &stems {
        let last = last_of(s);
        let tail = rr(last);
        let mut pts: Vec<RPoint> = s
            .iter()
            .map(|&k| {
                let k = k as usize;
                RPoint {
                    x: ps[ix(k)].0,
                    y: ps[ix(k)].1,
                    z: z[ix(k)],
                    w: channel_width(qk(k)),
                    f: if perennial(k) { 1.0 } else { 0.5 },
                }
            })
            .collect();
        if tail != last {
            let (tx, ty) = if inn[tail] { ps[ix(tail)] } else { pos(tail) };
            let lp = pts[pts.len() - 1];
            pts.push(RPoint {
                x: tx,
                y: ty,
                z: level(tail).min(lp.z),
                ..lp
            });
        }
        if pts.len() >= 2 {
            streams.push(pts);
        }
    }
    tick("streams: lines cut");
    // the falls the knickpoints made: one free fall at the lip, or a tiered fall down the
    // stretch (all on streams running all year)
    let mut falls: Vec<super::falls::Fall> = knick
        .iter()
        .map(|(st, tiers)| {
            use super::falls::{Fall, Kind};
            let (k0, o0, _) = st[0];
            let (kf, of, _) = st[st.len() - 1];
            let (kind, h, foot) = match *tiers {
                1 => (Kind::Plunge, (o0 - st[1].2) * 1000.0, pos(st[1].0)),
                _ => (Kind::Tiered, (o0 - of) * 1000.0, pos(kf)),
            };
            Fall {
                lip: pos(k0),
                foot,
                h,
                tiers: *tiers as u32,
                kind,
                w: channel_width(qk(k0)),
                label: true,
            }
        })
        .collect();
    drop(idx);
    tick("streams: falls placed");
    // resurgences: on limestone a permanent stream can come out at a slope's foot, its course
    // above a dry valley (user, 15 Dec)
    let springs = super::karst::resurgences(g, &cells, blk, &mut streams, &dol, sd);
    tick("streams: springs");
    let mut routed = vec![false; n];
    for line in &streams {
        for seg in line.windows(2) {
            let (p, qq) = (seg[0], seg[1]);
            let l = hypot(qq.x - p.x, qq.y - p.y);
            let steps = (l / 0.005).ceil().max(1.0) as usize;
            for st in 0..=steps {
                let t = st as f64 / steps as f64;
                let (x, y) = (p.x + (qq.x - p.x) * t, p.y + (qq.y - p.y) * t);
                let (zl, w, fl) = (p.z + (qq.z - p.z) * t, p.w, p.f);
                let (ci, cj) = (
                    (x / CELL_KM) as i64 - cx0 as i64,
                    (y / CELL_KM) as i64 - cy0 as i64,
                );
                for dj in -1..=1 {
                    for di in -1..=1 {
                        let (i, j) = (ci + di, cj + dj);
                        if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                            continue;
                        }
                        let k = j as usize * nx + i as usize;
                        let (kx, ky) = pos(k);
                        if hypot(kx - x, ky - y) > (w / 2000.0).max(0.0145) {
                            continue;
                        }
                        let c = &mut cells[k];
                        // other water keeps its own level; a cell two lines share takes the lower
                        if c.water != DRY && !routed[k] {
                            continue;
                        }
                        c.e = c.e.min((zl - (0.3 + 0.05 * w) / 1000.0) as f32);
                        if !routed[k] || fl >= 1.0 {
                            c.water = if fl >= 1.0 { STREAM } else { SEASONAL };
                        }
                        routed[k] = true;
                        clear_flags(c);
                    }
                }
            }
        }
    }
    tick("streams: beds cut");
    // 5b. the gorge below each ledge: a floor at the new level, about 20 m wide, walls of
    // about 70 degrees up to the old ground (only dry ground is cut). Where a resurgence took the
    // stream, its dry course above keeps neither fall nor gorge (22 Dec: stubby dry trenches)
    let wet = |x: f64, y: f64| {
        let (ci, cj) = (
            (x / CELL_KM) as i64 - cx0 as i64,
            (y / CELL_KM) as i64 - cy0 as i64,
        );
        (-2..=2).any(|dj| {
            (-2..=2).any(|di| {
                let (i, j) = (ci + di, cj + dj);
                i >= 0
                    && j >= 0
                    && i < nx as i64
                    && j < ny as i64
                    && routed[j as usize * nx + i as usize]
            })
        })
    };
    falls.retain(|f| wet(f.lip.0, f.lip.1));
    for (st, _) in &knick {
        for w2 in st.windows(2) {
            let ((ka, oa, na), (kb, ob, nb)) = (w2[0], w2[1]);
            let (pa, pb) = (pos(ka), pos(kb));
            if !wet(pa.0, pa.1) && !wet(pb.0, pb.1) {
                continue;
            }
            for sub in 0..=4 {
                let t = f64::from(sub) / 4.0;
                let (x, y) = (pa.0 + (pb.0 - pa.0) * t, pa.1 + (pb.1 - pa.1) * t);
                let (zo, zn) = (oa + (ob - oa) * t, na + (nb - na) * t);
                let deep = zo - zn;
                if deep < 0.002 {
                    continue;
                }
                let rad = KNICK_FLOOR + deep / KNICK_WALL + CELL_KM;
                let (ci, cj) = (
                    (x / CELL_KM) as i64 - cx0 as i64,
                    (y / CELL_KM) as i64 - cy0 as i64,
                );
                let rc = (rad / CELL_KM).ceil() as i64;
                for dj in -rc..=rc {
                    for di in -rc..=rc {
                        let (i, j) = (ci + di, cj + dj);
                        if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                            continue;
                        }
                        let k = j as usize * nx + i as usize;
                        let (kx, ky) = pos(k);
                        let dd = hypot(kx - x, ky - y);
                        let c = &mut cells[k];
                        if dd > rad || c.water != DRY {
                            continue;
                        }
                        let tg = zn + 0.0004 + (dd - KNICK_FLOOR).max(0.0) * KNICK_WALL;
                        if f64::from(c.e) > tg {
                            let top = c.e;
                            c.e = tg as f32;
                            clear_flags(c);
                            // the wall a ledge has worn back is bare rock, drawn as a cliff
                            if dd > KNICK_FLOOR && f64::from(top) - tg > 0.006 {
                                c.cliff = true;
                                c.cap = top;
                            }
                        }
                    }
                }
            }
        }
    }
    tick("streams: gorges below falls");
    // 5b'. small valleys of earth pinnacles opening on a river (on the finished ground, so the
    // hollows between the spikes are not filled as ponds; the streams keep their beds)
    {
        let mut keep = vec![false; n];
        for p in streams.iter().flatten() {
            let (ci, cj) = (
                (p.x / CELL_KM) as i64 - cx0 as i64,
                (p.y / CELL_KM) as i64 - cy0 as i64,
            );
            for q in 0..9 {
                let (i, j) = (ci + q % 3 - 1, cj + q / 3 - 1);
                if i >= 0 && j >= 0 && i < nx as i64 && j < ny as i64 {
                    keep[j as usize * nx + i as usize] = true;
                }
            }
        }
        super::badlands::pinnacles(g, &mut cells, blk, sd, &keep);
    }
    tick("streams: pinnacles");
    // 5c. waterholes beside the savanna's sand rivers (2c-4f)
    super::savanna::waterholes(g, &mut cells, blk, &streams, sd);
    tick("streams: waterholes");
    // 5d. wetlands (2c-4h): drawn on the finished ground, ponds as open water
    let creeks = super::wetlands::build(g, net, &mut cells, blk, sd, &wt);
    tick("streams: wetlands");
    // an oxbow lake that touches a pond (the hollows' or the wetlands'), or comes within 40 m of it (its drawn crescent is
    // wider than its cells), joins it (B5, Proposed): one water body at the pond's level, with
    // one shore round both
    {
        let mut seen = vec![false; n];
        for s0 in 0..n {
            if seen[s0] || !matches!(cells[s0].water, POND | tile::OXBOW) {
                continue;
            }
            let mut grp = vec![s0];
            seen[s0] = true;
            let mut qi = 0;
            while qi < grp.len() {
                let c = grp[qi];
                qi += 1;
                let (ci, cj) = ((c % nx) as i64, (c / nx) as i64);
                for dj in -2i64..=2 {
                    for di in -2i64..=2 {
                        let (i, j) = (ci + di, cj + dj);
                        if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                            continue;
                        }
                        let kk = j as usize * nx + i as usize;
                        if !seen[kk] && matches!(cells[kk].water, POND | tile::OXBOW) {
                            seen[kk] = true;
                            grp.push(kk);
                        }
                    }
                }
            }
            // (every oxbow is drawn as a lake now, with or without a pond: C1/C6, 12 Dec)
            let has = |w: u8| grp.iter().any(|&k| cells[k].water == w);
            if !has(tile::OXBOW) {
                continue;
            }
            let wl = if has(POND) { POND } else { tile::OXBOW };
            let level = grp
                .iter()
                .filter(|&&k| cells[k].water == wl)
                .map(|&k| cells[k].e)
                .fold(f32::MIN, f32::max);
            for k in grp {
                cells[k].water = POND;
                cells[k].e = level;
            }
        }
    }
    tick("streams: oxbows joined");
    // lahar floors below young and dormant volcanoes (2c-4d), along the routed valleys
    super::volcano::lahar(&g.volc, &mut cells, blk, &a);
    // swallow holes: dolines where a routed stream ends
    for d in &mut dol {
        d.swallow = streams.iter().any(|l| {
            l.last()
                .is_some_and(|p| (p.x - d.x).hypot(p.y - d.y) < d.r + 0.03)
        });
    }
    // [x, y, radius, kind]: kind 0 a doline, 1 a doline with a swallow hole, 2 the swallow hole
    // of a blind valley (no doline outline)
    let dolines = dol
        .iter()
        .map(|d| [d.x, d.y, d.r, f64::from(u8::from(d.swallow))])
        .chain(blind.iter().filter_map(|&k| {
            let (x, y) = pos(k);
            streams
                .iter()
                .any(|l| l.last().is_some_and(|p| (p.x - x).hypot(p.y - y) < 0.05))
                .then_some([x, y, 0.03, 2.0])
        }))
        .collect();
    streams.extend(delta_lines);
    streams.extend(creeks);
    Sheet {
        cx0,
        cy0,
        nx,
        ny,
        cells,
        eroded,
        streams,
        rills: bad.rills,
        dolines,
        falls,
        springs,
    }
}

/// How much higher land pushed up by a glacier counts when the water finds its way, km: enough
/// to send it round the ridge.
const PUSH_WALL: f64 = 0.06;

/// The guide of each sheet cell, 0 to 1: how close it lies to a 100 m course draining
/// `GUIDE_AREA` or more that is not a trunk; and the course's floor on the routing surface
/// (km; infinite off the course): its level never rising downstream, held below small rises.
fn course_guide(
    g: &Global,
    net: &Network,
    blk: Area,
    fin: &[f64],
    cells: &[CellOut],
) -> (Vec<f32>, Vec<f64>) {
    let Area { cx0, cy0, nx, ny } = blk;
    let mut gd = vec![0f32; nx * ny];
    let mut floor = vec![f64::INFINITY; nx * ny];
    let area = |x: f64, y: f64| {
        let n = g.n;
        let (i, j) = (
            ((x * 1000.0 / g.m) as usize).min(n - 1),
            ((y * 1000.0 / g.m) as usize).min(n - 1),
        );
        f64::from(g.area[j * n + i])
    };
    let (x0, y0) = (cx0 as f64 * CELL_KM, cy0 as f64 * CELL_KM);
    let (x1, y1) = (x0 + nx as f64 * CELL_KM, y0 + ny as f64 * CELL_KM);
    let r = (GUIDE_OUT / CELL_KM).ceil() as i64;
    for (ri, rc) in net.reaches.iter().enumerate() {
        if net.trunk[ri] || !rc.pts.iter().any(|p| area(p.x, p.y) >= GUIDE_AREA) {
            continue;
        }
        let mut lev = f64::INFINITY;
        for sg in rc.pts.windows(2) {
            let (p, q) = (sg[0], sg[1]);
            if p.x.max(q.x) < x0 - GUIDE_OUT
                || p.x.min(q.x) > x1 + GUIDE_OUT
                || p.y.max(q.y) < y0 - GUIDE_OUT
                || p.y.min(q.y) > y1 + GUIDE_OUT
                || area(p.x, p.y).max(area(q.x, q.y)) < GUIDE_AREA
            {
                continue;
            }
            let l = hypot(q.x - p.x, q.y - p.y);
            let steps = (l / (CELL_KM / 2.0)).ceil().max(1.0) as usize;
            for st in 0..=steps {
                let t = st as f64 / steps as f64;
                let (x, y) = (p.x + (q.x - p.x) * t, p.y + (q.y - p.y) * t);
                let (ci, cj) = (
                    (x / CELL_KM).floor() as i64 - cx0 as i64,
                    (y / CELL_KM).floor() as i64 - cy0 as i64,
                );
                if ci >= 0 && cj >= 0 && ci < nx as i64 && cj < ny as i64 {
                    // the course snaps to the lowest cell beside the line (the 100 m line can
                    // sit a little up the side of the 20 m valley floor)
                    let mut k = cj as usize * nx + ci as usize;
                    for (di, dj) in NB {
                        let (i, j) = (ci + di, cj + dj);
                        if i >= 0 && j >= 0 && i < nx as i64 && j < ny as i64 {
                            let kk = j as usize * nx + i as usize;
                            if fin[kk] < fin[k] {
                                k = kk;
                            }
                        }
                    }
                    if g.version >= 8 {
                        let (ux, uy) = ((p.y - q.y) / l.max(1e-9), (q.x - p.x) / l.max(1e-9));
                        let low = [-4.0, -3.0, -2.0, 2.0, 3.0, 4.0].iter().any(|s: &f64| {
                            let (i, j) =
                                (ci + (s * ux).round() as i64, cj + (s * uy).round() as i64);
                            i >= 0
                                && j >= 0
                                && i < nx as i64
                                && j < ny as i64
                                && fin[j as usize * nx + i as usize] < fin[k] - GUIDE_SIDE
                        });
                        if low {
                            lev = f64::INFINITY;
                            continue;
                        }
                    }
                    // the course's level: the lowest ground met so far around the course (so the
                    // course lies below the ground beside it and the water cannot leave it),
                    // unless the ground stands more than GUIDE_HOLD above it (then the course
                    // starts afresh: a ridge is not cut)
                    let (ki, kj) = ((k % nx) as i64, (k / nx) as i64);
                    let mut m3 = fin[k];
                    for (di, dj) in NB {
                        let (i, j) = (ki + di, kj + dj);
                        if i >= 0 && j >= 0 && i < nx as i64 && j < ny as i64 {
                            m3 = m3.min(fin[j as usize * nx + i as usize]);
                        }
                    }
                    // (nor the land a glacier pushes up)
                    if cells[k].push > 0.0015 {
                        lev = f64::INFINITY;
                        continue;
                    }
                    if fin[k] - lev > GUIDE_HOLD {
                        lev = m3;
                    }
                    lev = lev.min(m3);
                    floor[k] = floor[k].min(lev - GUIDE_DEPTH);
                } else {
                    lev = f64::INFINITY;
                }
                for dj in -r..=r {
                    for di in -r..=r {
                        let (i, j) = (ci + di, cj + dj);
                        if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                            continue;
                        }
                        let k = j as usize * nx + i as usize;
                        let (kx, ky) = (
                            (cx0 + i as usize) as f64 * CELL_KM + CELL_KM / 2.0,
                            (cy0 + j as usize) as f64 * CELL_KM + CELL_KM / 2.0,
                        );
                        let v = smoothc(GUIDE_OUT, GUIDE_IN, hypot(kx - x, ky - y)) as f32;
                        if v > gd[k] {
                            gd[k] = v;
                        }
                    }
                }
            }
        }
    }
    (gd, floor)
}

/// Canyon networks (Atlas ~3427; landmark reference "Canyon network"; user, 6 Dec: canyons
/// may cut below the 100 m surface; canyon rework, user 6 Dec). On raised dry plateaus in mild
/// country, streams draining more than `CANYON_AREA` (side canyons from `BRANCH_AREA` near a
/// main one) cut a canyon as deep as the cut has climbed up the world's drainage
/// (`dry::canyon_cut`), carried up each branch until it ends at a head wall. The walls rise from
/// a flat floor through the beds, hard beds standing as cliffs and soft ones weathered back to
/// slopes, the rim rock marked as a cliff; laid along a gently warped copy of the stream paths
/// so canyons wind and their junctions curve. Water cells are never cut: a canyon reaching a
/// river or lake is a hollow that the next step fills up to the water. Returns the cells cut.
fn canyons(
    g: &Global,
    lf: &Landforms,
    cells: &mut [CellOut],
    blk: Area,
    sd: f64,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
) -> Vec<bool> {
    let Area { cx0, cy0, nx, ny } = blk;
    let n = nx * ny;
    let mut cut = vec![false; n];
    let pos = |k: usize| {
        (
            (cx0 + k % nx) as f64 * CELL_KM + CELL_KM / 2.0,
            (cy0 + k / nx) as f64 * CELL_KM + CELL_KM / 2.0,
        )
    };
    // the strength on a coarse grid of 5 cells (100 m), read bilinearly
    let (gx, gy) = (nx / 5 + 2, ny / 5 + 2);
    let ck: Vec<f64> = par_fill(gx * gy, |q| {
        let (i, j) = (q % gx, q / gx);
        let x = (cx0 + i * 5) as f64 * CELL_KM;
        let y = (cy0 + j * 5) as f64 * CELL_KM;
        super::dry::canyon_k(&lf.dry, g, x, y)
    });
    if ck.iter().all(|&v| v <= 0.15) {
        return cut;
    }
    let ck_at = |k: usize| {
        let (fi, fj) = ((k % nx) as f64 / 5.0, (k / nx) as f64 / 5.0);
        let (i, j) = ((fi as usize).min(gx - 2), (fj as usize).min(gy - 2));
        let (u, v) = (fi - i as f64, fj - j as f64);
        let a = |i: usize, j: usize| ck[j * gx + i];
        (a(i, j) * (1.0 - u) + a(i + 1, j) * u) * (1.0 - v)
            + (a(i, j + 1) * (1.0 - u) + a(i + 1, j + 1) * u) * v
    };
    // drainage on the ground as it stands
    let e0: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
    let out: Vec<u8> = (0..n)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            let w = cells[k].water;
            u8::from((w != DRY && w != POND) || i == 0 || j == 0 || i == nx - 1 || j == ny - 1)
        })
        .collect();
    let rt = route(&e0, &out, nx, ny, wt);
    let a = area(&rt);
    let cell_km2 = CELL_KM * CELL_KM;
    // side branches (Atlas: every stream over 0.12 km² cuts, so canyons ramify): a smaller
    // stream cuts too where it joins a main canyon within `BRANCH_LEN` down its course, so
    // the network branches while parallel gullies running alone down an even slope do not
    // how densely the plateau is cut, by region (canyon rework, user 13 Dec, Proposed): from a
    // web of canyons (from about 0.35 km², short side canyons from 0.03 km² into the walls) to
    // a few lone canyons (from about 1.9 km², side canyons from 0.9 km²), in patches of 4 km
    let dens = par_fill(n, |k| {
        let (x, y) = pos(k);
        0.35 + 1.55 * smoothc(0.3, 0.7, fbm(x / 4.0, y / 4.0, sd + 2125.0, 2))
    });
    let mut to_main = vec![f64::MAX; n];
    for &k in &rt.ord {
        let k = k as usize;
        if f64::from(a[k]) * cell_km2 > CANYON_AREA * dens[k] {
            to_main[k] = 0.0;
        } else {
            let d = rt.r[k] as usize;
            if d != k && to_main[d] < f64::MAX {
                to_main[k] = to_main[d] + dist(k, d, nx) * CELL_KM;
            }
        }
    }
    // the canyon streams, and how deep each cuts (canyon rework, user 6 Dec: canyons too
    // aggressive): the depth the cut has reached nearby comes from the whole world's drainage
    // (`dry::canyon_cut`, the knickpoint climbing upstream); a small stream carries it up its
    // own branch, fading over a length that grows with its catchment (about 1 km at 0.12 km²,
    // 2 km at 0.4 km²); where it falls under 12 m the canyon ends at a head wall and the
    // plateau above stays whole. No cut goes below the water near (below).
    // the depth the canyons reached here, from the whole world's drainage (the sheet's own
    // streams only carry it up their branches, so sheets agree)
    let pot = |k: usize, _kk: f64| -> f64 {
        let (x, y) = pos(k);
        super::dry::canyon_cut_near(&lf.dry, g, x, y)
    };
    let mut seed = vec![false; n];
    let mut river = vec![false; n];
    for k in 0..n {
        let ak = f64::from(a[k]) * cell_km2;
        let dk = dens[k];
        if out[k] == 0
            && (ak > CANYON_AREA * dk
                || (ak > BRANCH_AREA * dk * dk && to_main[k] < BRANCH_LEN / dk.sqrt()))
            && ck_at(k) > 0.15
        {
            seed[k] = true;
        }
        // a river lowered into canyon country (Network::incise) runs in a canyon too, cut down
        // to its water (the water floor below keeps the cut at its level)
        if matches!(cells[k].water, STREAM | SEASONAL | tile::RIVER) && ck_at(k) > 0.15 {
            seed[k] = true;
            river[k] = true;
        }
    }
    let mut dep = vec![0.0f64; n];
    let mut reach = vec![0.0f64; n];
    for &k in &rt.ord {
        let k = k as usize;
        if !seed[k] {
            continue;
        }
        let p = pot(k, ck_at(k));
        let d = rt.r[k] as usize;
        reach[k] = if river[k] || d == k || !seed[d] {
            1.0
        } else {
            let ak = f64::from(a[k]) * cell_km2;
            let l = (3.0 * ak.sqrt()).clamp(0.3, 12.0);
            reach[d] * (-dist(k, d, nx) * CELL_KM / l).exp()
        };
        dep[k] = p * reach[k];
        if dep[k] < 0.012 && !river[k] {
            dep[k] = 0.0;
            seed[k] = false;
        }
    }
    // side canyons eaten back into the plateau (headward sapping; canyon rework, user 13 Dec,
    // from the Colorado plateau map; Proposed): from a canyon at least 30 m deep, every 250 to
    // 700 m of its length (closer where the plateau is cut densely), a short canyon leaves it
    // square to its course, winding a little, 150 to 700 m long, shallower toward its head,
    // and stops before another canyon, water or the sheet's edge. It is cut by the same walls.
    // Chosen at world cells, so neighbouring sheets agree where both see the canyon.
    let main: Vec<usize> = (0..n).filter(|&k| seed[k] && dep[k] > 0.03).collect();
    let mut side: Vec<(usize, f64)> = Vec::new();
    for &k in &main {
        let (i, j) = (k % nx, k / nx);
        let (wi, wj) = ((cx0 + i) as f64, (cy0 + j) as f64);
        let (x, y) = pos(k);
        let dk = dens[k];
        let spacing = 0.25 + 0.45 * smoothc(0.35, 1.9, dk);
        if h2(wi, wj, sd + 2127.0) > 2.0 * CELL_KM / spacing {
            continue;
        }
        // the canyon's course here, and the side to go
        let r = rt.r[k] as usize;
        if r == k {
            continue;
        }
        let (ci, cj) = ((r % nx) as f64 - i as f64, (r / nx) as f64 - j as f64);
        let sgn = if h2(wi, wj, sd + 2128.0) < 0.5 {
            1.0
        } else {
            -1.0
        };
        let mut ang = libm::atan2(sgn * ci, -sgn * cj);
        let len = 0.15 + 0.55 * h2(wi, wj, sd + 2129.0).powf(1.5);
        let steps = (len / CELL_KM) as usize;
        let (mut fx, mut fy) = (i as f64, j as f64);
        let mut path: Vec<usize> = Vec::new();
        for st in 0..steps {
            ang += 0.35 * (fbm(x / 0.2 + st as f64 * 0.07, y / 0.2, sd + 2130.0, 2) - 0.5);
            fx += libm::cos(ang);
            fy += libm::sin(ang);
            if fx < 1.0 || fy < 1.0 || fx > nx as f64 - 2.0 || fy > ny as f64 - 2.0 {
                break;
            }
            let q = (fy.round() as usize) * nx + fx.round() as usize;
            if out[q] != 0 || cells[q].water != DRY || (st > 3 && seed[q]) {
                break;
            }
            path.push(q);
        }
        let m = path.len();
        if m < 6 {
            continue;
        }
        for (t, &q) in path.iter().enumerate() {
            let f = t as f64 / m as f64;
            side.push((
                q,
                dep[k] * (1.0 - 0.75 * f) * (0.6 + 0.4 * smoothc(0.0, 0.3, f)),
            ));
        }
    }
    for (q, dq) in side {
        if !seed[q] || dq > dep[q] {
            seed[q] = true;
            dep[q] = dep[q].max(dq);
        }
    }
    // distance to the nearest canyon stream (km), carrying the stream cell: two chamfer sweeps
    let mut dc = vec![1e9f64; n];
    let mut src = vec![-1.0f64; n];
    for k in 0..n {
        if seed[k] {
            dc[k] = 0.0;
            src[k] = k as f64;
        }
    }
    chamfer(&mut dc, &mut src, nx, ny);
    // the water near (rivers, lakes, the sea): within 300 m no cut goes below its level, easing
    // off by 600 m, so a river crossing canyon country never stands on a causeway over a canyon
    let mut dw = vec![1e9f64; n];
    let mut wl = vec![0.0f64; n];
    for k in 0..n {
        // (lakes, ponds, the sea and rivers only: small streams of differing levels made the
        // floor jump along straight lines between them, 13 Dec)
        if cells[k].water != DRY && !matches!(cells[k].water, STREAM | SEASONAL) {
            dw[k] = 0.0;
            wl[k] = e0[k];
        }
    }
    chamfer(&mut dw, &mut wl, nx, ny);
    // the warped copy: canyons wind (150 m displacement over 600 m; less fine wobble, so the
    // walls do not writhe)
    let amp = 0.15;
    let read = |v: &[f64], fx: f64, fy: f64| {
        let fx = fx.clamp(0.0, nx as f64 - 1.001);
        let fy = fy.clamp(0.0, ny as f64 - 1.001);
        let (i, j) = (fx as usize, fy as usize);
        let (u, w) = (fx - i as f64, fy - j as f64);
        let k = j * nx + i;
        (v[k] * (1.0 - u) + v[k + 1] * u) * (1.0 - w)
            + (v[k + nx] * (1.0 - u) + v[k + nx + 1] * u) * w
    };
    let warped: Vec<(f64, i64)> = par_fill(n, |k| {
        let (x, y) = pos(k);
        let wx = x
            + amp * 2.0 * (fbm(x / 0.6, y / 0.6, sd + 1125.0, 3) - 0.5)
            + 0.15 * amp * 2.0 * (fbm(x / 0.15, y / 0.15, sd + 1127.0, 2) - 0.5);
        let wy = y
            + amp * 2.0 * (fbm(x / 0.6 + 9.0, y / 0.6, sd + 1126.0, 3) - 0.5)
            + 0.15 * amp * 2.0 * (fbm(x / 0.15 + 9.0, y / 0.15, sd + 1128.0, 2) - 0.5);
        let (fx, fy) = (
            (wx - cx0 as f64 * CELL_KM) / CELL_KM - 0.5,
            (wy - cy0 as f64 * CELL_KM) / CELL_KM - 0.5,
        );
        let d = read(&dc, fx, fy);
        let q = (fy.round().clamp(0.0, ny as f64 - 1.0) as usize) * nx
            + fx.round().clamp(0.0, nx as f64 - 1.0) as usize;
        (d, src[q] as i64)
    });
    // the walls from the beds (canyon rework): beds of 15 to 40 m, the same at a given height
    // across the whole sheet, each hard (a cliff, about 80°) or soft (a slope of about 33°,
    // weathered back); the harder the rock the more hard beds (limestone, basalt and granite
    // stand in walls, soft basin beds open out). The top bed is always the rim rock, so the
    // rim is a sharp edge. A cell's height is where the stepped wall, rising from a flat floor,
    // reaches its distance from the canyon's axis.
    let bed_lo = |m: i64| -> f64 {
        // bed m spans [bed_lo(m), bed_lo(m + 1)), km; thickness 15 to 40 m by a hash
        (m as f64) * 0.0275 + 0.006 * (h2(m as f64, 3.0, sd + 1131.0) - 0.5)
    };
    // the floor under each cell: its canyon stream's ground less the depth, smoothed over about
    // 80 m (taken from the nearest stream cell alone, a wide floor along a sloping stream broke
    // into flat strips with straight edges, 13 Dec)
    let raw: Vec<f64> = par_fill(n, |k| {
        let (d, sk) = warped[k];
        if d > 0.6 || sk < 0 {
            return f64::NAN;
        }
        let sk = sk as usize;
        let dp = if river[sk] { 0.0 } else { dep[sk] };
        e0[sk] - dp
    });
    let smooth_floor = {
        let r = 4i64;
        let blur = |v: &[f64], dx: i64, dy: i64| -> Vec<f64> {
            par_fill(n, |k| {
                if v[k].is_nan() {
                    return f64::NAN;
                }
                let (i, j) = ((k % nx) as i64, (k / nx) as i64);
                let (mut s, mut c) = (0.0, 0.0);
                for t in -r..=r {
                    let (a, b) = (i + t * dx, j + t * dy);
                    if a < 0 || b < 0 || a >= nx as i64 || b >= ny as i64 {
                        continue;
                    }
                    let q = v[(b as usize) * nx + a as usize];
                    if !q.is_nan() {
                        s += q;
                        c += 1.0;
                    }
                }
                s / c
            })
        };
        blur(&blur(&raw, 1, 0), 0, 1)
    };
    // (each cell on its own: its new height, and whether it is the rim rock's cliff)
    let dug: Vec<Option<(f32, bool)>> = par_fill(n, |k| {
        let (d, sk) = warped[k];
        if d > 0.6 || sk < 0 || cells[k].water != DRY || cells[k].ice != 0 {
            return None;
        }
        let sk = sk as usize;
        if dep[sk] <= 0.0 {
            return None;
        }
        // (a river already runs at the bottom of its canyon: digging it again left a wide flat
        // floor at the water's level, stepped across the river: user, 11 Dec)
        let dp = if river[sk] { 0.0 } else { dep[sk] };
        let (x, y) = pos(k);
        let ak = f64::from(a[sk]) * cell_km2;
        let la = (1.0 + ak / CANYON_AREA).log10();
        let geo = g.geo.at(x, y);
        // a wet canyon (canyon rework, user 13 Dec, Proposed): a deep V with forested slopes,
        // only a few hard beds standing out as cliff bands, no cap rock rim, a narrow floor
        let wet = super::dry::canyon_wet(g, x, y);
        let hard_frac =
            (0.75 * geo.limestone + 0.3 * geo.soft + 0.85 * geo.crystalline + 0.75 * geo.volcanic)
                .clamp(0.2, 0.9)
                * (1.0 - 0.85 * wet);
        // the floor: about 10 m each side of the axis, wider downstream
        let mut fw = (0.008 + 0.014 * la) * (1.0 - 0.6 * wet);
        // some dry plateaus are cut by wide flat-floored wadis between cliff-rimmed mesas
        // (Proposed, from the user's Saharan plateau maps), in patches of about 5 km
        fw += (0.03 + 0.09 * smoothc(0.5, 0.9, la))
            * smoothc(0.55, 0.7, fbm(x / 5.0, y / 5.0, sd + 2126.0, 2))
            * (1.0 - wet);
        if river[sk] {
            // a river's floor opens into flats and closes between walls
            fw += 0.09 * smoothc(0.4, 0.7, fbm(x / 0.8, y / 0.8, sd + 1134.0, 2));
        }
        // alcoves and spurs: the walls wander in and out by a quarter
        let dn = d * (1.0 + 0.5 * (fbm(x / 0.12, y / 0.12, sd + 1124.0, 2) - 0.5));
        // the floor is the stream's ground less the canyon's depth; the wall rises from it and
        // cuts the ground only where it passes under it
        let rim = e0[k];
        let fl = if smooth_floor[k].is_nan() {
            e0[sk] - dp
        } else {
            // (never above the stream's own floor nearer the stream, so the stream stays in it)
            smooth_floor[k].min(e0[sk] - dp + 0.004)
        };
        if fl >= rim {
            return None;
        }
        let mut z = fl;
        let mut r = fw;
        let mut h = rim;
        let mut on_cliff = false;
        if dn <= fw {
            h = fl;
        } else {
            let mut m = ((z / 0.0275).floor() as i64) - 1;
            while bed_lo(m + 1) <= z {
                m += 1;
            }
            while z < rim {
                let top = bed_lo(m + 1).min(rim);
                let cap = rim - z < 0.012 && wet < 0.5;
                let hard = cap || h2(m as f64, 7.0, sd + 1132.0) < hard_frac;
                let cot = if hard {
                    0.18 + 0.25 * wet
                } else {
                    1.5 + 0.35 * wet
                };
                let tz = top - z;
                if r + cot * tz >= dn {
                    h = z + (dn - r) / cot;
                    on_cliff = cap;
                    break;
                }
                r += cot * tz;
                z = top;
                m += 1;
            }
        }
        if h >= rim - 0.0005 {
            return None;
        }
        // (none beyond 600 m: 1 km under the nearest water however far, a lake high in the
        // mountains kept every canyon of the lowland shut on a whole sheet, 22 Dec)
        let floor = if dw[k] < 0.6 {
            wl[k] - smoothc(0.3, 0.6, dw[k])
        } else {
            f64::MIN
        };
        // the rim rock is drawn as a cliff (Atlas: cliff hachures on both rims): a cliff under
        // a 20 m cell stays below the slope threshold, so the cell is marked as a cap's cliff
        Some((
            h.max(floor).min(e0[k]) as f32,
            on_cliff && h > floor + 0.002,
        ))
    });
    for (k, d) in dug.into_iter().enumerate() {
        let Some((e, cliff)) = d else { continue };
        cells[k].e = e;
        cut[k] = true;
        if cliff {
            cells[k].cliff = true;
            cells[k].cap = e;
        }
    }
    cut
}

/// Dunes thin out on steep 20 m ground: from a bare-ground slope of 0.14 (about 8°), gone by
/// 0.25 (14°), read as the steepest over the cell's 8 neighbours so a dune stops short of the
/// scarp's foot and lip.
fn dunes_off_steep(cells: &mut [CellOut], nx: usize, ny: usize) {
    if !cells.iter().any(|c| c.dune > 0.0) {
        return;
    }
    let bare: Vec<f64> = cells
        .iter()
        .map(|c| f64::from(c.e) - f64::from(c.dune) / 1000.0)
        .collect();
    let n = nx * ny;
    let mut sl = vec![0.0f64; n];
    for (k, slk) in sl.iter_mut().enumerate() {
        let (i, j) = (k % nx, k / nx);
        let (i0, i1) = (i.saturating_sub(1), (i + 1).min(nx - 1));
        let (j0, j1) = (j.saturating_sub(1), (j + 1).min(ny - 1));
        let gx = (bare[j * nx + i1] - bare[j * nx + i0]) / ((i1 - i0).max(1) as f64 * CELL_KM);
        let gy = (bare[j1 * nx + i] - bare[j0 * nx + i]) / ((j1 - j0).max(1) as f64 * CELL_KM);
        *slk = hypot(gx, gy);
    }
    for k in 0..n {
        let du = f64::from(cells[k].dune);
        if du <= 0.0 {
            continue;
        }
        let (i, j) = ((k % nx) as i64, (k / nx) as i64);
        let mut m = 0.0f64;
        for dj in -1..=1i64 {
            for di in -1..=1i64 {
                let (a, b) = (i + di, j + dj);
                if a >= 0 && b >= 0 && (a as usize) < nx && (b as usize) < ny {
                    m = m.max(sl[b as usize * nx + a as usize]);
                }
            }
        }
        let keep = smoothc(0.25, 0.14, m);
        if keep >= 1.0 {
            continue;
        }
        let c = &mut cells[k];
        c.e = (bare[k] + du * keep / 1000.0) as f32;
        c.dune = (du * keep) as f32;
        if c.dune < 0.5 {
            c.slip = 0;
        }
    }
}

/// Distance to the nearest seed (`d` 0 at seeds, large elsewhere), km, and the seed's value
/// carried along (`v`): two chamfer sweeps over the 8 neighbours.
pub(super) fn chamfer(d: &mut [f64], v: &mut [f64], nx: usize, ny: usize) {
    let n = nx * ny;
    let (s1, s2) = (CELL_KM, CELL_KM * std::f64::consts::SQRT_2);
    for pass in 0..2 {
        for t in 0..n {
            let k = if pass == 0 { t } else { n - 1 - t };
            let (i, j) = ((k % nx) as i64, (k / nx) as i64);
            let nb: [(i64, i64, f64); 4] = if pass == 0 {
                [(-1, 0, s1), (0, -1, s1), (-1, -1, s2), (1, -1, s2)]
            } else {
                [(1, 0, s1), (0, 1, s1), (1, 1, s2), (-1, 1, s2)]
            };
            for (di, dj, st) in nb {
                let (ii, jj) = (i + di, j + dj);
                if ii < 0 || jj < 0 || ii >= nx as i64 || jj >= ny as i64 {
                    continue;
                }
                let q = jj as usize * nx + ii as usize;
                if d[q] + st < d[k] {
                    d[k] = d[q] + st;
                    v[k] = v[q];
                }
            }
        }
    }
}

/// A routed stream's cell holds no dune, cliff or other ground mark.
pub(super) fn clear_flags(c: &mut CellOut) {
    c.dune = 0.0;
    c.slip = 0;
    c.cliff = false;
    c.cap = 0.0;
    c.bed = false;
    c.fan = false;
    c.moraine = false;
    c.drained = false;
    c.pan = false;
    c.kdry = false;
    c.trampled = false;
    c.swamp = false;
    c.ravine = 0;
    c.lahar = false;
    c.scree = false;
    c.beach = false;
    c.coast = 0;
    c.wet = 0;
    c.bad = 0;
    c.badu = super::badlands::NO_BED;
    c.polygons = false;
    c.tmark = 0;
    c.relic = 0;
    c.debris = false;
    c.outwash = false;
}

/// A baked sheet (the whole world, built once and kept on disk): the eroded height, the final
/// height and water of each cell, and the routed streams. The rest of a cell is rebuilt from
/// the eroded height (`Stage::Post`), which is fast.
pub struct Baked {
    pub cx0: usize,
    pub cy0: usize,
    pub nx: usize,
    pub ny: usize,
    pub eroded: Vec<f32>,
    pub e: Vec<f32>,
    pub water: Vec<u8>,
    /// Salt pan cells (1), limestone hollows filled dry (2) and lahar floors (3); absent
    /// in older bakes.
    pub pan: Vec<u8>,
    /// Wetlands (kind × 4 + part); absent in older bakes.
    pub wet: Vec<u8>,
    /// Badland colour set (0 none) and tilted-bed coordinate, and the rills; absent in older
    /// bakes.
    pub bad: Vec<u8>,
    pub badu: Vec<f32>,
    /// Dune heights, m, after they left steep ground; absent in older bakes.
    pub dune: Vec<f32>,
    pub rills: Vec<Vec<(f64, f64)>>,
    /// Dolines (x, y, r km, swallow); absent in older bakes.
    pub dolines: Vec<[f64; 4]>,
    /// Waterfalls of the knickpoints; absent in older bakes.
    pub falls: Vec<super::falls::Fall>,
    /// Resurgences; absent in older bakes.
    pub springs: Vec<[f64; 5]>,
    pub streams: Vec<Vec<RPoint>>,
}

fn f32s(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn read_f32s(b: &[u8]) -> Vec<f32> {
    b.as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect()
}

impl Baked {
    /// Writes a sheet to a folder: meta.json, eroded.f32, e.f32, water.u8, streams.f32 (per
    /// line: point count, then x, y, z, w, f per point).
    pub fn write(s: &Sheet, code: &str, dir: &std::path::Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        std::fs::write(dir.join("eroded.f32"), f32s(&s.eroded))?;
        let e: Vec<f32> = s.cells.iter().map(|c| c.e).collect();
        std::fs::write(dir.join("e.f32"), f32s(&e))?;
        let w: Vec<u8> = s.cells.iter().map(|c| c.water).collect();
        std::fs::write(dir.join("water.u8"), w)?;
        // 1 salt pan, 2 limestone hollow filled dry, 3 lahar floor, 4 delta land, 5 barrier sand,
        // 6 sea cliff face, 7 to 9 mangrove, mudflat, reef, 10 trampled ground by a waterhole,
        // 11 swampy creek floor under rainforest, 12 scree cone,
        // 13 to 20 ravine of a wet plateau, rim to floor
        let pan: Vec<u8> = s
            .cells
            .iter()
            .map(|c| {
                if c.pan {
                    1
                } else if c.kdry {
                    2
                } else if c.scree {
                    12
                } else if c.lahar {
                    3
                } else if c.delta {
                    4
                } else if c.beach {
                    5
                } else if c.trampled {
                    10
                } else if c.swamp {
                    11
                } else if c.coast != 0 {
                    6 + c.coast
                } else if c.cliff && c.water == DRY && c.mk == 0.0 {
                    6
                } else if c.ravine != 0 {
                    12 + c.ravine
                } else {
                    0
                }
            })
            .collect();
        std::fs::write(dir.join("pan.u8"), pan)?;
        let wet: Vec<u8> = s.cells.iter().map(|c| c.wet).collect();
        std::fs::write(dir.join("wet.u8"), wet)?;
        let bad: Vec<u8> = s.cells.iter().map(|c| c.bad).collect();
        std::fs::write(dir.join("bad.u8"), bad)?;
        let badu: Vec<f32> = s.cells.iter().map(|c| c.badu).collect();
        std::fs::write(dir.join("badu.f32"), f32s(&badu))?;
        let dune: Vec<f32> = s.cells.iter().map(|c| c.dune).collect();
        std::fs::write(dir.join("dune.f32"), f32s(&dune))?;
        // rills: per line, point count, then x, y per point
        let mut rl: Vec<f32> = vec![s.rills.len() as f32];
        for l in &s.rills {
            rl.push(l.len() as f32);
            for p in l {
                rl.extend([p.0 as f32, p.1 as f32]);
            }
        }
        std::fs::write(dir.join("rills.f32"), f32s(&rl))?;
        let dl: Vec<f32> = s.dolines.iter().flatten().map(|&v| v as f32).collect();
        std::fs::write(dir.join("dolines.f32"), f32s(&dl))?;
        let fl: Vec<f32> = s
            .falls
            .iter()
            .flat_map(|f| f.row())
            .map(|v| v as f32)
            .collect();
        std::fs::write(dir.join("falls.f32"), f32s(&fl))?;
        let sp: Vec<f32> = s.springs.iter().flatten().map(|&v| v as f32).collect();
        std::fs::write(dir.join("springs.f32"), f32s(&sp))?;
        let mut st: Vec<f32> = vec![s.streams.len() as f32];
        for l in &s.streams {
            st.push(l.len() as f32);
            for p in l {
                st.extend([p.x as f32, p.y as f32, p.z as f32, p.w as f32, p.f as f32]);
            }
        }
        std::fs::write(dir.join("streams.f32"), f32s(&st))?;
        std::fs::write(
            dir.join("meta.json"),
            format!(
                "{{\"code\":\"{code}\",\"stamp\":\"{}\",\"cx0\":{},\"cy0\":{},\"nx\":{},\"ny\":{}}}\n",
                super::cache::STAMP,
                s.cx0,
                s.cy0,
                s.nx,
                s.ny
            ),
        )
    }

    /// Reads a baked folder, if it was baked for this world code by this generator code (the
    /// stamp of `worldgen::cache`: a bake made by other code no longer matches the tiles).
    pub fn read(dir: &std::path::Path, code: &str) -> std::io::Result<Baked> {
        let meta = std::fs::read_to_string(dir.join("meta.json"))?;
        let num = |key: &str| -> std::io::Result<usize> {
            let at = meta
                .find(&format!("\"{key}\":"))
                .ok_or_else(|| std::io::Error::other(format!("no {key} in meta.json")))?;
            let rest = &meta[at + key.len() + 3..];
            let end = rest.find([',', '}']).unwrap_or(rest.len());
            rest[..end]
                .trim()
                .parse()
                .map_err(|_| std::io::Error::other(format!("bad {key} in meta.json")))
        };
        if !meta.contains(&format!("\"code\":\"{code}\"")) {
            return Err(std::io::Error::other(format!(
                "{} was baked for another world than {code}",
                dir.display()
            )));
        }
        if !meta.contains(&format!("\"stamp\":\"{}\"", super::cache::STAMP)) {
            return Err(std::io::Error::other(format!(
                "{} was baked by another version of the generator: bake it again",
                dir.display()
            )));
        }
        let st = read_f32s(&std::fs::read(dir.join("streams.f32"))?);
        let mut streams = Vec::new();
        let mut i = 1;
        for _ in 0..st[0] as usize {
            let m = st[i] as usize;
            i += 1;
            let line = (0..m)
                .map(|j| {
                    let p = &st[i + 5 * j..i + 5 * j + 5];
                    RPoint {
                        x: f64::from(p[0]),
                        y: f64::from(p[1]),
                        z: f64::from(p[2]),
                        w: f64::from(p[3]),
                        f: f64::from(p[4]),
                    }
                })
                .collect();
            i += 5 * m;
            streams.push(line);
        }
        Ok(Baked {
            cx0: num("cx0")?,
            cy0: num("cy0")?,
            nx: num("nx")?,
            ny: num("ny")?,
            eroded: read_f32s(&std::fs::read(dir.join("eroded.f32"))?),
            e: read_f32s(&std::fs::read(dir.join("e.f32"))?),
            water: std::fs::read(dir.join("water.u8"))?,
            pan: std::fs::read(dir.join("pan.u8")).unwrap_or_default(),
            wet: std::fs::read(dir.join("wet.u8")).unwrap_or_default(),
            bad: std::fs::read(dir.join("bad.u8")).unwrap_or_default(),
            badu: std::fs::read(dir.join("badu.f32"))
                .map(|b| read_f32s(&b))
                .unwrap_or_default(),
            dune: std::fs::read(dir.join("dune.f32"))
                .map(|b| read_f32s(&b))
                .unwrap_or_default(),
            rills: std::fs::read(dir.join("rills.f32"))
                .map(|b| {
                    let v = read_f32s(&b);
                    let mut out = Vec::new();
                    let mut i = 1;
                    for _ in 0..v.first().map_or(0, |&c| c as usize) {
                        let m = v[i] as usize;
                        i += 1;
                        out.push(
                            (0..m)
                                .map(|j| (f64::from(v[i + 2 * j]), f64::from(v[i + 2 * j + 1])))
                                .collect(),
                        );
                        i += 2 * m;
                    }
                    out
                })
                .unwrap_or_default(),
            dolines: std::fs::read(dir.join("dolines.f32"))
                .map(|b| {
                    read_f32s(&b)
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|c| c.map(f64::from))
                        .collect()
                })
                .unwrap_or_default(),
            falls: std::fs::read(dir.join("falls.f32"))
                .map(|b| {
                    read_f32s(&b)
                        .as_chunks::<9>()
                        .0
                        .iter()
                        .map(|c| {
                            let r: Vec<f64> = c.iter().map(|&v| f64::from(v)).collect();
                            super::falls::Fall::from_row(&r)
                        })
                        .collect()
                })
                .unwrap_or_default(),
            springs: std::fs::read(dir.join("springs.f32"))
                .map(|b| {
                    read_f32s(&b)
                        .as_chunks::<5>()
                        .0
                        .iter()
                        .map(|c| c.map(f64::from))
                        .collect()
                })
                .unwrap_or_default(),
            streams,
        })
    }

    /// The finished cells of a window, rebuilt from the bake (all cores), as a sheet holding
    /// every baked stream.
    pub fn sheet(&self, g: &Global, net: &Network, lf: &Landforms, sd: f64, blk: Area) -> Sheet {
        let Area { cx0, cy0, nx, ny } = blk;
        let k_of = |a: usize, b: usize| (cy0 + b - self.cy0) * self.nx + cx0 + a - self.cx0;
        let cells = par_cells(nx, ny, |a, b| {
            let k = k_of(a, b);
            let mut c = tile::cell_stage(
                g,
                net,
                lf,
                cx0 + a,
                cy0 + b,
                sd,
                Stage::Post(f64::from(self.eroded[k])),
            );
            if c.water == DRY && matches!(self.water[k], STREAM | SEASONAL) {
                clear_flags(&mut c);
            }
            c.e = self.e[k];
            c.water = self.water[k];
            c.pan = self.pan.get(k).is_some_and(|&v| v == 1);
            c.kdry = self.pan.get(k).is_some_and(|&v| v == 2);
            c.lahar = self.pan.get(k).is_some_and(|&v| v == 3);
            c.scree = self.pan.get(k).is_some_and(|&v| v == 12);
            c.delta = self.pan.get(k).is_some_and(|&v| v == 4);
            c.beach = self.pan.get(k).is_some_and(|&v| v == 5);
            c.trampled = self.pan.get(k).is_some_and(|&v| v == 10);
            c.swamp = self.pan.get(k).is_some_and(|&v| v == 11);
            c.ravine = match self.pan.get(k) {
                Some(&v) if (13..=20).contains(&v) => v - 12,
                _ => 0,
            };
            c.coast = match self.pan.get(k) {
                Some(&v) if (7..=9).contains(&v) => v - 6,
                _ => 0,
            };
            if self.pan.get(k).is_some_and(|&v| v == 6) {
                c.cliff = true;
                c.cap = c.e;
            }
            c.bad = self.bad.get(k).copied().unwrap_or(0);
            c.wet = self.wet.get(k).copied().unwrap_or(0);
            c.badu = self.badu.get(k).copied().unwrap_or(super::badlands::NO_BED);
            if let Some(&du) = self.dune.get(k) {
                c.dune = du;
                if du < 0.5 {
                    c.slip = 0;
                }
            }
            c
        });
        let eroded = (0..nx * ny)
            .map(|i| self.eroded[k_of(i % nx, i / nx)])
            .collect();
        Sheet {
            cx0,
            cy0,
            nx,
            ny,
            cells,
            eroded,
            streams: self.streams.clone(),
            rills: self.rills.clone(),
            dolines: self.dolines.clone(),
            falls: self.falls.clone(),
            springs: self.springs.clone(),
        }
    }
}

/// Smooths the borders of the ice over about 60 m: a dry cell is ice where most of the cells
/// around it are, so ragged edges, specks of rock in the firn and specks of firn on the rock
/// go, and the real rock islands stay. Heights stay as they are.
fn smooth_ice(cells: &mut [CellOut], nx: usize, ny: usize) {
    const R: i64 = 3;
    if cells.iter().all(|c| c.ice == 0) {
        return;
    }
    for _ in 0..2 {
        let m: Vec<u8> = cells.iter().map(|c| c.ice).collect();
        for j in R..ny as i64 - R {
            for i in R..nx as i64 - R {
                let k = j as usize * nx + i as usize;
                // (far from any border: the corners of the window agree)
                let o = |di: i64, dj: i64| m[(j + dj) as usize * nx + (i + di) as usize];
                if cells[k].water != DRY {
                    continue;
                }
                let (mut ice, mut all) = (0, 0);
                for dj in -R..=R {
                    for di in -R..=R {
                        if di * di + dj * dj <= R * R + 1 {
                            all += 1;
                            ice += i32::from(o(di, dj) != 0);
                        }
                    }
                }
                let c = &mut cells[k];
                if m[k] == 0 && ice * 2 > all {
                    c.ice = 1;
                    c.cliff = false;
                    c.moraine = false;
                } else if m[k] != 0 && ice * 2 < all {
                    c.ice = 0;
                    c.debris = false;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::global::{self, Fabric};
    use crate::worldgen::{biomes, landforms, rivers, world};

    /// A dry world with dunes and mesas, and a wet one.
    const CODES: [&str; 2] = [
        "G2_S30_R3_T25_P150_C1_W3_Acollision_D0.6_Y0.5",
        "G2_S30_R3_T6_P1100_C1_W2_Acollision_D0.6_Y0.5",
    ];

    /// The erosion of an area spanning several blocks comes out the same, to the last bit,
    /// every time (the blocks used to be summed in the order the threads finished).
    #[test]
    fn erosion_is_the_same_every_run() {
        let ws = world::WorldSettings::parse(CODES[1]).unwrap();
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let sd = ws.seed * 101.0;
        let g = global::build(&w, ws.size_km, sd, Fabric::Strike);
        let mut net = rivers::trace(&g, sd);
        let lf = landforms::place(&g, &mut net, sd);
        // 3 × 3 blocks, so every cell of the middle block is shared with its neighbours
        let blk = Area {
            cx0: BLOCK - OVER,
            cy0: BLOCK - OVER,
            nx: BLOCK + 2 * OVER,
            ny: BLOCK + 2 * OVER,
        };
        let first = eroded(&g, &net, &lf, sd, blk, None);
        for _ in 0..3 {
            let again = eroded(&g, &net, &lf, sd, blk, None);
            assert!(
                first
                    .iter()
                    .zip(&again)
                    .all(|(a, b)| a.to_bits() == b.to_bits()),
                "the erosion changed between two runs"
            );
        }
    }

    #[test]
    fn routed_streams_follow_the_ground() {
        for code in CODES {
            check(code);
        }
    }

    fn check(code: &str) {
        let ws = world::WorldSettings::parse(code).unwrap();
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let sd = ws.seed * 101.0;
        let g = global::build(&w, ws.size_km, sd, Fabric::Strike);
        let mut net = rivers::trace(&g, sd);
        let lf = landforms::place(&g, &mut net, sd);
        // the 4 km square crossed by the most reaches smaller than trunks
        let mut best = (0, 0, 0);
        for tj in 0..net.nt - 4 {
            for ti in 0..net.nt - 4 {
                let c: usize = (0..16)
                    .map(|q| {
                        let l = net.near(ti + q % 4, tj + q / 4);
                        l.iter().filter(|&&r| !net.trunk[r as usize]).count()
                    })
                    .sum();
                if c > best.2 {
                    best = (ti, tj, c);
                }
            }
        }
        // with a 2 km margin, so catchments are not cut by the sheet's edge
        let world = net.nt * 50;
        let m = 400;
        let cx0 = (best.0 * 50).saturating_sub(100).min(world - m);
        let cy0 = (best.1 * 50).saturating_sub(100).min(world - m);
        let s = build(
            &g,
            &net,
            &lf,
            Area {
                cx0,
                cy0,
                nx: m,
                ny: m,
            },
            sd,
        );
        assert!(
            !s.streams.is_empty(),
            "{code}: no routed stream at {cx0} {cy0}"
        );
        let cell_of = |x: f64, y: f64| {
            let (i, j) = ((x / CELL_KM) as usize, (y / CELL_KM) as usize);
            s.at(i, j)
        };
        let starts: Vec<(f64, f64)> = s
            .streams
            .iter()
            .flat_map(|l| l.iter().map(|p| (p.x, p.y)))
            .collect();
        for (li, line) in s.streams.iter().enumerate() {
            for q in line.windows(2) {
                assert!(
                    q[1].z <= q[0].z + 1e-9,
                    "{code}: routed stream {li} rises from {:.4} to {:.4} km at {:.3} {:.3}",
                    q[0].z,
                    q[1].z,
                    q[1].x,
                    q[1].y
                );
            }
            for p in &line[..line.len() - 1] {
                if let Some(c) = cell_of(p.x, p.y) {
                    assert!(
                        c.water != DRY && f64::from(c.e) <= p.z + 1e-6,
                        "{code}: routed stream {li} at {:.3} {:.3} runs over dry or higher ground (water {}, ground {:.4} km, level {:.4} km, point {} of {})",
                        p.x,
                        p.y,
                        c.water,
                        c.e,
                        p.z,
                        line.iter().position(|o| o == p).unwrap_or(0),
                        line.len()
                    );
                }
            }
            // a line ends on another line, on water, or at the sheet's edge
            let end = line[line.len() - 1];
            let on_line = starts
                .iter()
                .filter(|&&(x, y)| hypot(x - end.x, y - end.y) < 1e-9)
                .count()
                > 1;
            let (ei, ej) = ((end.x / CELL_KM) as usize, (end.y / CELL_KM) as usize);
            let edge = ei <= cx0 || ej <= cy0 || ei + 1 >= cx0 + m || ej + 1 >= cy0 + m;
            let water = s.at(ei, ej).is_some_and(|c| c.water != DRY);
            assert!(
                on_line || edge || water,
                "{code}: routed stream {li} stops on dry ground at {:.3} {:.3}",
                end.x,
                end.y
            );
        }
        // no dry hollow is left
        let e: Vec<f64> = s.cells.iter().map(|c| f64::from(c.e)).collect();
        let out: Vec<u8> = (0..m * m)
            .map(|k| {
                let (i, j) = (k % m, k / m);
                let w = s.cells[k].water;
                u8::from((w != DRY && w != POND) || i == 0 || j == 0 || i == m - 1 || j == m - 1)
            })
            .collect();
        let pl = Place { cx0, cy0, sd };
        let rt = route(&e, &out, m, m, &|k, q| rho8(pl, m, k, q));
        let deep = (0..m * m)
            .filter(|&k| s.cells[k].water == DRY)
            .map(|k| rt.h[k] - e[k])
            .fold(0.0, f64::max);
        assert!(
            deep < 0.001,
            "{code}: a dry hollow {:.1} m deep is left in the sheet at {cx0} {cy0}",
            deep * 1000.0
        );
    }
}
