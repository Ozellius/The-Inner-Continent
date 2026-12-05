//! The detail pass (M1 step 2, TRANSMISSION 256, proposed): water and erosion at 20 m, in the
//! Atlas tile order.
//!
//! 1. The solid relief (`Stage::Pre`): 100 m surface, rugged mountains, mesa beds, 20 m texture,
//!    with only the trunks (reaches of 6 m and more, and all below them) cut in.
//! 2. Erosion: the Atlas `evolve` (implicit stream power and hillslope diffusion, 10 rounds),
//!    with the sea, lakes, trunks and the sheet's edge as fixed outlets.
//! 3. The surface features on the eroded ground (`Stage::Post`): landforms, valley styles,
//!    dunes, cold features, the trunks again.
//! 4. Hollows: shallow or small ones are filled flat, deeper ones hold a pond in wet country;
//!    dry country fills them all.
//! 5. Every stream smaller than a trunk is routed on that final surface (Atlas heads, pruning
//!    and held smoothing), and its cells take only the channel's depth: the line already runs in
//!    the lowest ground, so there are no banks to cut.
//!
//! A sheet is any block of cells. The whole world as one sheet has no seam; a window with a
//! margin of a few km is a preview (catchments crossing its edge are cut).

use super::global::{Global, channel_width, dry_k};
use super::js::hypot;
use super::landforms::Landforms;
use super::noise::{fbm, h2, vn};
use super::rivers::{Network, RPoint};
use super::tile::{self, CELL_KM, CellOut, DRY, POND, SEASONAL, STREAM, Stage};
use super::v2;

/// Erosion settings: rounds, stream-power factor and exponent, hillslope diffusion. The Atlas
/// tile sheets use 10 rounds, K 0.012, D 0.07 on a base much rougher than the 20 m surface;
/// proposed: 20 rounds, K 0.02, D 0.12, so the even slopes of the 100 m pass get gullies too.
const ITERS: usize = 20;
const K: f64 = 0.02;
const M: f64 = 0.5;
const D: f64 = 0.12;
/// Priority-flood rise across flats, km (the Atlas's 1 mm).
const EPS: f64 = 1e-6;
/// A hollow deeper than this keeps its pit during erosion (Atlas `keepPits`: 1 cm), km.
const KEEP_PIT: f64 = 1e-5;
/// Stream heads: discharge (area km² × runoff) from this (Atlas tile sheets).
const HEAD: f64 = 0.07;
/// A pond: a hollow deeper than this (km) over at least `POND_CELLS` cells, in wet country.
const POND_DEPTH: f64 = 0.001;
const POND_CELLS: usize = 8;
/// Shortest first-order brook kept, km, and the distance under which a brook running beside
/// another is removed, cells (Atlas pruning).
const MIN_LEN: f64 = 0.15;
const PAR_CELLS: i64 = 2;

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

/// Runs `f(a, b)` on every cell of an nx × ny block, rows shared among the cores.
fn par_cells<T: Send, F: Fn(usize, usize) -> T + Sync>(nx: usize, ny: usize, f: F) -> Vec<T> {
    let threads = std::thread::available_parallelism().map_or(4, |v| v.get());
    let rows_per = ny.div_ceil(threads).max(1);
    let f = &f;
    let mut parts: Vec<Vec<T>> = Vec::new();
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..ny)
            .step_by(rows_per)
            .map(|b0| {
                s.spawn(move || {
                    let mut v = Vec::with_capacity(rows_per * nx);
                    for b in b0..(b0 + rows_per).min(ny) {
                        for a in 0..nx {
                            v.push(f(a, b));
                        }
                    }
                    v
                })
            })
            .collect();
        for h in hs {
            parts.push(h.join().expect("detail worker"));
        }
    });
    parts.into_iter().flatten().collect()
}

/// A grid for routing: priority-flood filled heights, receivers, order from the outlets up.
struct Route {
    h: Vec<f64>,
    r: Vec<usize>,
    ord: Vec<usize>,
}

/// Where a sheet sits in the world, for the fixed random weights of the routing.
#[derive(Clone, Copy)]
struct Place {
    cx0: usize,
    cy0: usize,
    sd: f64,
}

/// Atlas `route`: priority flood from the outlets (flats rise by `EPS`), descent over the 8
/// neighbours on the filled heights, else the flood's parent. Proposed: each drop is weighed by
/// a fixed random factor of the cell and direction (Rho8), so flow paths do not line up with
/// the grid's 8 directions on even slopes (straight 45° grooves).
fn route(f: &[f64], out: &[u8], nx: usize, ny: usize, pl: Place) -> Route {
    let n = nx * ny;
    let mut h = f.to_vec();
    let mut par = vec![usize::MAX; n];
    let mut seen = vec![false; n];
    let mut ord = Vec::with_capacity(n);
    let mut heap = std::collections::BinaryHeap::new();
    // min-heap on height, ties by index (deterministic)
    let key = |v: f64| std::cmp::Reverse(OrdF(v));
    for k in 0..n {
        if out[k] != 0 {
            seen[k] = true;
            heap.push((key(h[k]), std::cmp::Reverse(k)));
        }
    }
    while let Some((_, std::cmp::Reverse(c))) = heap.pop() {
        ord.push(c);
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
            par[kk] = c;
            if h[kk] <= h[c] {
                h[kk] = h[c] + EPS;
            }
            heap.push((key(h[kk]), std::cmp::Reverse(kk)));
        }
    }
    let mut r = vec![0usize; n];
    for k in 0..n {
        if out[k] != 0 || par[k] == usize::MAX {
            r[k] = k;
            continue;
        }
        let (ki, kj) = ((k % nx) as i64, (k / nx) as i64);
        let (mut best, mut bs) = (usize::MAX, 0.0);
        let (wx, wy) = ((pl.cx0 as i64 + ki) as f64, (pl.cy0 as i64 + kj) as f64);
        for (q, (di, dj)) in NB.into_iter().enumerate() {
            let (i, j) = (ki + di, kj + dj);
            if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                continue;
            }
            let k2 = j as usize * nx + i as usize;
            let wt = 0.4 + 1.2 * h2(wx * 8.0 + q as f64, wy, pl.sd + 1600.0);
            let s = wt * (h[k] - h[k2]) / if di != 0 && dj != 0 { 1.414 } else { 1.0 };
            if s > bs {
                bs = s;
                best = k2;
            }
        }
        r[k] = if best != usize::MAX { best } else { par[k] };
    }
    Route { h, r, ord }
}

/// A float with a total order (heights are never NaN).
#[derive(Clone, Copy)]
struct OrdF(f64);
impl PartialEq for OrdF {
    fn eq(&self, o: &Self) -> bool {
        self.0.total_cmp(&o.0).is_eq()
    }
}
impl Eq for OrdF {}
impl PartialOrd for OrdF {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for OrdF {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&o.0)
    }
}

/// Drainage area in cells, from the routing.
fn area(rt: &Route) -> Vec<f64> {
    let mut a = vec![1.0; rt.r.len()];
    for &k in rt.ord.iter().rev() {
        let d = rt.r[k];
        if d != k {
            a[d] += a[k];
        }
    }
    a
}

fn dist(k: usize, d: usize, nx: usize) -> f64 {
    let dd = k.abs_diff(d);
    if dd == 1 || dd == nx { 1.0 } else { 1.414 }
}

/// Atlas `evolve`: each round, implicit stream power along the routing (from the outlets up)
/// then hillslope diffusion. `ek` is the rock's erodibility, `dk` the diffusion.
#[allow(clippy::too_many_arguments)]
fn evolve(f: &mut [f64], out: &[u8], nx: usize, ny: usize, ek: &[f64], dk: &[f64], pl: Place) {
    for _ in 0..ITERS {
        let rt = route(f, out, nx, ny, pl);
        let a = area(&rt);
        let mut h = rt.h.clone();
        let mut pit = vec![false; h.len()];
        for k in 0..h.len() {
            if h[k] > f[k] + KEEP_PIT {
                pit[k] = true;
                h[k] = f[k];
            }
        }
        for &k in &rt.ord {
            if pit[k] || out[k] != 0 {
                continue;
            }
            let rk = rt.r[k];
            if rk == k {
                continue;
            }
            let fk = K * ek[k] * a[k].powf(M) / dist(k, rk, nx);
            h[k] = (h[k] + fk * h[rk]) / (1.0 + fk);
        }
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
    }
}

/// Radius of the box blur (two passes) giving the change's local mean, cells.
const MEAN_R: usize = 3;

/// Box blur of radius r (cells), edges clamped.
fn box_blur(v: &[f64], nx: usize, ny: usize, r: usize) -> Vec<f64> {
    let mut t = vec![0.0; v.len()];
    for j in 0..ny {
        for i in 0..nx {
            let (a, b) = (i.saturating_sub(r), (i + r).min(nx - 1));
            t[j * nx + i] = (a..=b).map(|q| v[j * nx + q]).sum::<f64>() / (b - a + 1) as f64;
        }
    }
    let mut o = vec![0.0; v.len()];
    for j in 0..ny {
        let (a, b) = (j.saturating_sub(r), (j + r).min(ny - 1));
        for i in 0..nx {
            o[j * nx + i] = (a..=b).map(|q| t[q * nx + i]).sum::<f64>() / (b - a + 1) as f64;
        }
    }
    o
}

/// Rain (mm) and temperature at a world point, from the 100 m grids (nearest cell).
fn climate(g: &Global, x: f64, y: f64) -> (f64, f64) {
    let gk = g.m / 1000.0;
    let i = ((x / gk) as usize).min(g.n - 1);
    let j = ((y / gk) as usize).min(g.n - 1);
    (f64::from(g.p[j * g.n + i]), f64::from(g.t[j * g.n + i]))
}

/// Yearly runoff, metres (as the global pass).
fn runoff_m(p: f64, t: f64) -> f64 {
    let pet = (300.0 + 35.0 * t).max(300.0);
    (p - 0.7 * pet).max(0.05 * p) / 1000.0
}

/// Builds the sheet of nx × ny cells from world cell (cx0, cy0).
#[allow(clippy::too_many_arguments)]
pub fn build(
    g: &Global,
    net: &Network,
    lf: &Landforms,
    cx0: usize,
    cy0: usize,
    nx: usize,
    ny: usize,
    sd: f64,
) -> Sheet {
    let n = nx * ny;
    let pos = |k: usize| {
        (
            (cx0 + k % nx) as f64 * CELL_KM + CELL_KM / 2.0,
            (cy0 + k / nx) as f64 * CELL_KM + CELL_KM / 2.0,
        )
    };
    // 1. the solid relief
    let pre = par_cells(nx, ny, |a, b| {
        tile::cell_stage(g, net, lf, cx0 + a, cy0 + b, sd, Stage::Pre)
    });
    // 2. erosion
    let mut f: Vec<f64> = pre.iter().map(|c| f64::from(c.e)).collect();
    let mut out = vec![0u8; n];
    let (mut ek, mut dk) = (vec![0.0; n], vec![0.0; n]);
    for k in 0..n {
        let (i, j) = (k % nx, k / nx);
        if pre[k].water != DRY || i == 0 || j == 0 || i == nx - 1 || j == ny - 1 {
            out[k] = 1;
        }
        let e = match pre[k].rock {
            v2::SOFT => 1.6,
            v2::LIMESTONE => 0.35,
            v2::VOLCANIC => 0.5,
            _ => 0.22,
        };
        ek[k] = e;
        // in mesa country hillslopes wear slowly (Atlas: caps last, buttes stand alone)
        // (explicit diffusion is stable under 0.25)
        dk[k] = (D * (1.0 - 0.6 * f64::from(pre[k].mk)) * e).min(0.24);
    }
    let pl = Place { cx0, cy0, sd };
    evolve(&mut f, &out, nx, ny, &ek, &dk, pl);
    // only the detail the 100 m pass cannot hold (proposed): the change's mean over about
    // 150 m is taken back, so the validated 100 m heights stay and gullies and spurs remain
    {
        let d: Vec<f64> = (0..n)
            .map(|k| {
                if out[k] != 0 {
                    0.0
                } else {
                    f[k] - f64::from(pre[k].e)
                }
            })
            .collect();
        let low = box_blur(&box_blur(&d, nx, ny, MEAN_R), nx, ny, MEAN_R);
        for k in 0..n {
            if out[k] == 0 {
                f[k] -= low[k];
            }
        }
    }
    let eroded: Vec<f32> = f.iter().map(|&v| v as f32).collect();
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
    // 4. hollows
    let mut out = vec![0u8; n];
    for k in 0..n {
        let (i, j) = (k % nx, k / nx);
        let w = cells[k].water;
        if (w != DRY && w != POND) || i == 0 || j == 0 || i == nx - 1 || j == ny - 1 {
            out[k] = 1;
        }
    }
    let e0: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
    let rt = route(&e0, &out, nx, ny, pl);
    let mut comp = vec![usize::MAX; n];
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for s in 0..n {
        if comp[s] != usize::MAX || rt.h[s] - e0[s] <= EPS * 0.5 || out[s] != 0 {
            continue;
        }
        let id = groups.len();
        let mut q = vec![s];
        comp[s] = id;
        let mut qi = 0;
        while qi < q.len() {
            let c = q[qi];
            qi += 1;
            let (ci, cj) = ((c % nx) as i64, (c / nx) as i64);
            for (di, dj) in NB {
                let (i, j) = (ci + di, cj + dj);
                if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                    continue;
                }
                let kk = j as usize * nx + i as usize;
                if comp[kk] == usize::MAX && out[kk] == 0 && rt.h[kk] - e0[kk] > EPS * 0.5 {
                    comp[kk] = id;
                    q.push(kk);
                }
            }
        }
        groups.push(q);
    }
    for grp in &groups {
        let (x, y) = pos(grp[0]);
        let (p, _) = climate(g, x, y);
        let deep: Vec<usize> = grp
            .iter()
            .copied()
            .filter(|&k| rt.h[k] - e0[k] > POND_DEPTH)
            .collect();
        let level = grp.iter().map(|&k| rt.h[k]).fold(f64::MAX, f64::min);
        let pond = dry_k(p) < 0.5 && deep.len() >= POND_CELLS && cells[grp[0]].ice == 0;
        for &k in grp {
            if pond && rt.h[k] - e0[k] > POND_DEPTH {
                cells[k].e = level as f32;
                cells[k].water = POND;
            } else if cells[k].water == DRY {
                cells[k].e = rt.h[k] as f32;
            }
        }
    }
    // 5. streams on the final surface
    let fin: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
    let rt = route(&fin, &out, nx, ny, pl);
    let cell_km2 = CELL_KM * CELL_KM;
    // discharge (km² × m of runoff, as the global pass) and the Atlas head measure
    let (mut q, mut hq) = (vec![0.0; n], vec![0.0; n]);
    for k in 0..n {
        let (x, y) = pos(k);
        let (p, t) = climate(g, x, y);
        q[k] = cell_km2 * runoff_m(p, t);
        hq[k] = cell_km2 * (p / 1500.0).clamp(0.08, 1.5);
    }
    for &k in rt.ord.iter().rev() {
        let d = rt.r[k];
        if d != k {
            q[d] += q[k];
            hq[d] += hq[k];
        }
    }
    let a = area(&rt);
    // no channel on ice or on dunes: water soaks into the sand (Atlas `noChan: dunes`)
    let no_ch = |k: usize| cells[k].ice > 0 || cells[k].dune >= 2.0;
    let mut inn = vec![false; n];
    for k in 0..n {
        if out[k] == 0 && hq[k] >= HEAD && !no_ch(k) {
            inn[k] = true;
        }
    }
    for k in 0..n {
        if !inn[k] {
            continue;
        }
        let mut c = k;
        for _ in 0..n {
            let d = rt.r[c];
            if d == c || out[d] != 0 || no_ch(d) || inn[d] {
                break;
            }
            inn[d] = true;
            c = d;
        }
    }
    // networks ending on ice or in sand are dropped (their water comes out at the snout or
    // soaks away)
    {
        let mut end = vec![usize::MAX; n];
        for &k in &rt.ord {
            if !inn[k] {
                continue;
            }
            let d = rt.r[k];
            end[k] = if d != k && inn[d] { end[d] } else { d };
        }
        for k in 0..n {
            if inn[k] && end[k] != usize::MAX && no_ch(end[k]) && out[end[k]] == 0 {
                inn[k] = false;
            }
        }
    }
    // stems: from a head down to a junction or an outlet; the main upstream is the largest
    let stems_of = |inn: &[bool]| -> (Vec<Vec<usize>>, Vec<usize>, Vec<usize>) {
        let mut up = vec![usize::MAX; n];
        for k in 0..n {
            if inn[k] {
                let d = rt.r[k];
                if d != k && inn[d] && (up[d] == usize::MAX || a[k] > a[up[d]]) {
                    up[d] = k;
                }
            }
        }
        let mut stems = Vec::new();
        let mut sid = vec![usize::MAX; n];
        for k in 0..n {
            if !inn[k] || up[k] != usize::MAX {
                continue;
            }
            let mut nodes = vec![k];
            let mut c = k;
            loop {
                let d = rt.r[c];
                if d == c || !inn[d] || up[d] != c {
                    break;
                }
                nodes.push(d);
                c = d;
            }
            for &nd in &nodes {
                sid[nd] = stems.len();
            }
            stems.push(nodes);
        }
        (stems, sid, up)
    };
    // pruning: short first-order brooks, and brooks running beside another
    for _ in 0..4 {
        let (stems, sid, _) = stems_of(&inn);
        let mut trib = vec![0usize; stems.len()];
        for s in &stems {
            let last = *s.last().unwrap();
            let d = rt.r[last];
            if d != last && inn[d] {
                trib[sid[d]] += 1;
            }
        }
        let mut cand: Vec<usize> = (0..stems.len())
            .filter(|&i| trib[i] == 0 && channel_width(q[*stems[i].last().unwrap()]) < 6.0)
            .collect();
        cand.sort_by(|&x, &y| {
            a[*stems[x].last().unwrap()].total_cmp(&a[*stems[y].last().unwrap()])
        });
        let mut changed = false;
        for i in cand {
            let s = &stems[i];
            let last = *s.last().unwrap();
            let junction = rt.r[last] != last && inn[rt.r[last]];
            let len = s.len() as f64 * CELL_KM;
            let mut kill = (junction && len < MIN_LEN) || len < MIN_LEN * 0.5;
            if !kill && s.len() > 3 {
                let mut near = 0;
                for &nd in &s[..s.len() - 3] {
                    let (ni, nj) = ((nd % nx) as i64, (nd / nx) as i64);
                    let mut hit = false;
                    'o: for dj in -PAR_CELLS..=PAR_CELLS {
                        for di in -PAR_CELLS..=PAR_CELLS {
                            let (ii, jj) = (ni + di, nj + dj);
                            if ii < 0 || jj < 0 || ii >= nx as i64 || jj >= ny as i64 {
                                continue;
                            }
                            let kk = jj as usize * nx + ii as usize;
                            if inn[kk] && sid[kk] != i {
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
                    inn[nd] = false;
                }
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let (stems, _, up) = stems_of(&inn);
    // water level: never rises downstream
    let mut z = fin.clone();
    for &k in rt.ord.iter().rev() {
        if inn[k] {
            let d = rt.r[k];
            if d != k {
                z[d] = z[d].min(z[k]);
            }
        }
    }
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
    let mut ps: Vec<(f64, f64)> = (0..n).map(pos).collect();
    let pass = |p: &[(f64, f64)], held: bool| -> Vec<(f64, f64)> {
        let mut o = p.to_vec();
        for k in 0..n {
            if !inn[k] {
                continue;
            }
            let (u, d) = (up[k], rt.r[k]);
            if u == usize::MAX || d == k || !inn[d] {
                continue;
            }
            let nq = (
                (p[u].0 + 2.0 * p[k].0 + p[d].0) / 4.0,
                (p[u].1 + 2.0 * p[k].1 + p[d].1) / 4.0,
            );
            if (held && bil(nq.0, nq.1) > fin[k] + 0.0015) || wet(nq.0, nq.1) {
                continue;
            }
            o[k] = nq;
        }
        o
    };
    for _ in 0..16 {
        ps = pass(&ps, false);
    }
    for _ in 0..40 {
        ps = pass(&ps, true);
    }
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
    let mut disp = vec![(0.0f64, 0.0f64); n];
    let mut order: Vec<usize> = (0..stems.len()).collect();
    order.sort_by(|&x, &y| a[*stems[y].last().unwrap()].total_cmp(&a[*stems[x].last().unwrap()]));
    for &si in &order {
        let st = &stems[si];
        let l = st.len();
        let last = st[l - 1];
        let tail = rt.r[last];
        let junction = tail != last && inn[tail];
        let tail_p = if junction { pf[tail] } else { pos(tail) };
        let mut sdist = vec![0.0; l];
        let mut acc = 0.0;
        let mut prev = tail_p;
        for i in (0..l).rev() {
            let k = st[i];
            acc += hypot(ps[k].0 - prev.0, ps[k].1 - prev.1);
            sdist[i] = acc;
            prev = ps[k];
        }
        let total = acc;
        let dt = if junction { disp[tail] } else { (0.0, 0.0) };
        let (hx, hy) = pos(st[0]);
        let seed = (h2(hx * 50.0, hy * 50.0, sd + 1620.0) * 900.0).floor();
        let mut phase = h2(hx * 50.0, hy * 50.0, sd + 1621.0) * 6.0;
        let mut phase2 = h2(hx * 50.0, hy * 50.0, sd + 1622.0) * 6.0;
        for i in (0..l).rev() {
            let k = st[i];
            let w = channel_width(q[k]);
            let small = w < 1.6 * 5.0;
            let fp = 1.0 - super::js::smoothc(0.01, 0.08, slope_at(k));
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
            let pa = if i > 0 { ps[st[i - 1]] } else { ps[k] };
            let pb = if i < l - 1 { ps[st[i + 1]] } else { tail_p };
            let (tx, ty) = (pb.0 - pa.0, pb.1 - pa.1);
            let tl = hypot(tx, ty).max(1e-9);
            let (nxv, nyv) = (-ty / tl, tx / tl);
            let tau = std::f64::consts::TAU;
            let nv = 0.72 * (tau * phase + 1.6 * vn(phase * 0.3, 0.0, seed)).sin()
                + if small { 0.25 } else { 0.1 } * (tau * phase2 + seed).sin()
                + if small { 0.3 } else { 0.1 }
                    * (2.0 * fbm(sdist[i] / (lam0 * 0.18), 0.5, 13.0 + seed % 50.0, 2) - 1.0);
            let taper = super::js::smoothc(0.0, lam0 * 0.5, sdist[i])
                * super::js::smoothc(0.0, lam0 * 0.3, total - sdist[i]);
            let inh = (1.0 - sdist[i] / (30.0 * px)).max(0.0);
            let mut v = nv * amp * taper;
            let sg = if v >= 0.0 { 1.0 } else { -1.0 };
            v = sg * v.abs().min(0.42 * room(ps[k].0, ps[k].1, nxv, nyv, sg));
            let mut d = (nxv * v + dt.0 * inh, nyv * v + dt.1 * inh);
            let mut p = (ps[k].0 + d.0, ps[k].1 + d.1);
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
                d = (p.0 - ps[k].0, p.1 - ps[k].1);
            }
            disp[k] = d;
            pf[k] = p;
        }
    }
    let ps = pf;
    // the lines, and their cells cut by the channel's depth
    let mut streams = Vec::new();
    let flow_need = |k: usize| {
        let (x, y) = pos(k);
        let (p, _) = climate(g, x, y);
        let lime = cells[k].rock == v2::LIMESTONE;
        (if lime { 1.0 } else { 0.15 }) + 1.6 * dry_k(p)
    };
    for s in &stems {
        let last = *s.last().unwrap();
        let tail = rt.r[last];
        let mut pts: Vec<RPoint> = s
            .iter()
            .map(|&k| RPoint {
                x: ps[k].0,
                y: ps[k].1,
                z: z[k],
                w: channel_width(q[k]),
                f: if q[k] / flow_need(k) >= 1.0 { 1.0 } else { 0.5 },
            })
            .collect();
        if tail != last {
            let (tx, ty) = if inn[tail] { ps[tail] } else { pos(tail) };
            let lp = pts[pts.len() - 1];
            pts.push(RPoint {
                x: tx,
                y: ty,
                z: z[tail].min(lp.z),
                ..lp
            });
        }
        if pts.len() >= 2 {
            streams.push(pts);
        }
    }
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
                        c.dune = 0.0;
                        c.slip = 0;
                        c.cliff = false;
                        c.cap = 0.0;
                        c.bed = false;
                        c.fan = false;
                        c.moraine = false;
                        c.drained = false;
                        c.polygons = false;
                        c.debris = false;
                        c.outwash = false;
                    }
                }
            }
        }
    }
    Sheet {
        cx0,
        cy0,
        nx,
        ny,
        cells,
        eroded,
        streams,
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
        let net = rivers::trace(&g, sd);
        let lf = landforms::place(&g, &net, sd);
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
        let s = build(&g, &net, &lf, cx0, cy0, m, m, sd);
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
        let rt = route(&e, &out, m, m, Place { cx0, cy0, sd });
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
