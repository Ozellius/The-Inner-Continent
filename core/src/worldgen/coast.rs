//! Coasts (M1 step 2c-4e), ported from the Biome Atlas coast stage (biomes.html ~3513 to
//! ~3536; landmark references "Coast", "Sea cliffs and rocky shore", "Sand barrier and lagoon",
//! "Estuary", "Delta"). A detail-pass step after the surface features and before the hollows,
//! as in the Atlas (stage 7, before the water of stage 8).
//!
//! **Coast style** (Atlas ~3518): from the mean height and the hard-rock share (crystalline,
//! limestone, volcanic) of the land within 400 m of the sea: a sand barrier and lagoon where
//! that land is under 18 m and less than half hard (on about 70% of such coasts), sea cliffs
//! where it is above 25 m or mostly hard, beaches otherwise. The Atlas sets one style per sheet;
//! here the style is read around each point of the world (the land within about 1.5 km), on the
//! 100 m grid, so it changes along the coast and every window agrees (Proposed).
//!
//! **Sea cliffs** (~3520): the land within 150 m of the sea rises to `clamp(0.8 × coast
//! height, 20, 90)` m, reached 50 m from the shore, noisy along it. Proposed: the raise fades
//! from 150 to 300 m inland (the Atlas stops it at once), and opens into a V notch at every
//! stream that drains 0.05 km² or more and at every river, so streams reach the sea through
//! the cliff instead of ending on its top (landmark reference: must hold).
//!
//! **Sand barrier and lagoon** (~3519): a sand bar about 50 m wide, 175 to 325 m off the
//! shore, swinging in and out over a few hundred metres, broken in places (and, Proposed, open
//! at every river mouth); the water behind it is a shallow lagoon (at most 2 m deep).
//!
//! **River mouths** (~3523): each traced river with a catchment of 20 km² or more that reaches
//! the sea gets a delta, with chance `0.35 + 0.4 × soft rock` (volcanic counts half) and never
//! on a cliff coast, otherwise an estuary.
//!
//! - Estuary (~3528): over the last `1.1 + 0.04 √A` km of the river (A in km²) the tide floods a
//!   funnel from 30 m to `0.23 + 0.0125 √A` km wide (half-widths), only on ground up to 3 m
//!   above the river far upstream and 15 m at the mouth, so it follows the valley floor.
//! - Delta (~3529): a fan of new land from an apex set back `0.45 R` up the river, `R = 0.35 +
//!   0.02 √A` km, pointing out to sea, ±1.3 rad wide, to a radius of `1.5 R`, lobed at its front
//!   (2 to 4 lobes). Its land rises from 0.5 m at the front to 3.5 m at the apex (Proposed: on
//!   the sea it takes that slope; the Atlas lays it flat at sea level there). 3 to 5
//!   distributaries fan out from the apex to the sea, and the river itself carries on from its
//!   old mouth to the new front. The new land is marsh where the climate is wet enough.
//!
//! **Fjords** (part 2, Proposed; landmark reference "Fjord and hanging valleys"): a river of
//! 3 km² or more reaching the sea in a trough of the last cold age, among mountains (ground
//! above 600 m within 3 km), is drowned along the trough for up to 3 + 0.5 √A km (14 km at
//! most): a sill at the mouth (30 % of the depth), a basin 80 to 220 m deep inside, shoaling at
//! the head; about 120 m + 12 m √A wide each side at the mouth, narrowing inland; walls of
//! about 55 degrees above the water. Estuaries and deltas keep the 20 km² threshold.

use super::detail::{area, chamfer, route};
use super::global::Global;
use super::js::{hypot, smoothc};
use super::noise::{fbm, h2};
use super::rivers::{Network, RPoint, resample, smooth};
use super::tile::{CELL_KM, CellOut, DRY, LAKE, OXBOW, POND, RIVER, SEA, STREAM};
use super::v2;

/// No delta or estuary at a river mouth with today's glacier ice this close, km.
const ICE_MOUTH_KM: f64 = 1.5;

/// Coast styles.
pub const BEACH: u8 = 1;
pub const CLIFF: u8 = 2;
pub const LAGOON: u8 = 3;

/// The coast style of each 100 m cell near a shore (0 elsewhere), and the coast height, m.
pub struct Styles {
    pub style: Vec<u8>,
    pub height: Vec<f32>,
}

/// Distance to the nearest `seed` cell on a grid of `n × n`, in cells (two chamfer passes).
fn grid_dist(seed: &[bool], n: usize) -> Vec<f32> {
    let mut d: Vec<f32> = seed.iter().map(|&s| if s { 0.0 } else { 1e9 }).collect();
    for pass in 0..2 {
        for t in 0..n * n {
            let k = if pass == 0 { t } else { n * n - 1 - t };
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            let nb: [(i64, i64, f32); 4] = if pass == 0 {
                [(-1, 0, 1.0), (0, -1, 1.0), (-1, -1, 1.414), (1, -1, 1.414)]
            } else {
                [(1, 0, 1.0), (0, 1, 1.0), (1, 1, 1.414), (-1, 1, 1.414)]
            };
            for (di, dj, st) in nb {
                let (ii, jj) = (i + di, j + dj);
                if ii < 0 || jj < 0 || ii >= n as i64 || jj >= n as i64 {
                    continue;
                }
                let q = jj as usize * n + ii as usize;
                if d[q] + st < d[k] {
                    d[k] = d[q] + st;
                }
            }
        }
    }
    d
}

/// The coast styles of the whole world (cheap: a few passes over the 100 m grid).
pub fn styles(g: &Global, sd: f64) -> Styles {
    let n = g.n;
    let gk = g.m / 1000.0;
    let land: Vec<bool> = g.sea.iter().map(|&s| s == 0).collect();
    let sea: Vec<bool> = land.iter().map(|&l| !l).collect();
    let d_sea = grid_dist(&sea, n); // for land cells
    let d_land = grid_dist(&land, n); // for sea cells
    // the coastal land: within 400 m of the sea
    let near = (0.4 / gk) as f32;
    // prefix sums (n + 1)² of the count, the height (m) and the hard rock of the coastal land
    let m = n + 1;
    let (mut pc, mut ph, mut pr) = (vec![0f64; m * m], vec![0f64; m * m], vec![0f64; m * m]);
    for j in 0..n {
        for i in 0..n {
            let k = j * n + i;
            let on = land[k] && d_sea[k] <= near;
            let (c, h, r) = if on {
                let hard = matches!(g.lith[k], v2::CRYSTALLINE | v2::LIMESTONE | v2::VOLCANIC);
                (1.0, f64::from(g.e[k]) * 1000.0, f64::from(u8::from(hard)))
            } else {
                (0.0, 0.0, 0.0)
            };
            let q = (j + 1) * m + i + 1;
            pc[q] = c + pc[q - 1] + pc[q - m] - pc[q - m - 1];
            ph[q] = h + ph[q - 1] + ph[q - m] - ph[q - m - 1];
            pr[q] = r + pr[q - 1] + pr[q - m] - pr[q - m - 1];
        }
    }
    let rad = (1.5 / gk).round() as usize;
    let reach = 2.0 / gk;
    let mut style = vec![0u8; n * n];
    let mut height = vec![0f32; n * n];
    for j in 0..n {
        for i in 0..n {
            let k = j * n + i;
            let d = if land[k] { d_sea[k] } else { d_land[k] };
            if f64::from(d) > reach {
                continue;
            }
            let (i0, i1) = (i.saturating_sub(rad), (i + rad + 1).min(n));
            let (j0, j1) = (j.saturating_sub(rad), (j + rad + 1).min(n));
            let sum = |p: &[f64]| p[j1 * m + i1] - p[j0 * m + i1] - p[j1 * m + i0] + p[j0 * m + i0];
            let cnt = sum(&pc);
            if cnt < 0.5 {
                continue;
            }
            let (h, hard) = (sum(&ph) / cnt, sum(&pr) / cnt);
            let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
            style[k] = if h < 18.0 && hard < 0.5 && fbm(x / 5.0, y / 5.0, sd + 1520.0, 2) < 0.56 {
                LAGOON
            } else if h > 25.0 || hard > 0.5 {
                CLIFF
            } else {
                BEACH
            };
            height[k] = h as f32;
        }
    }
    Styles { style, height }
}

impl Styles {
    /// The style and coast height (m) at world point (x, y), km.
    pub(super) fn at(&self, g: &Global, x: f64, y: f64) -> (u8, f64) {
        let gk = g.m / 1000.0;
        let i = ((x / gk).max(0.0) as usize).min(g.n - 1);
        let j = ((y / gk).max(0.0) as usize).min(g.n - 1);
        let k = j * g.n + i;
        (self.style[k], f64::from(self.height[k]))
    }
}

/// A river reaching the sea: its points down to the mouth (the last one), its catchment km²
/// and its width at the mouth, m.
struct Mouth {
    pts: Vec<RPoint>,
    area: f64,
    w: f64,
}

/// The trunks that reach the sea near the box (km), each with about 14 km of its course.
fn mouths(g: &Global, net: &Network, bx: (f64, f64, f64, f64)) -> Vec<Mouth> {
    let key = |p: &RPoint| ((p.x * 1e5).round() as i64, (p.y * 1e5).round() as i64);
    let gk = g.m / 1000.0;
    let mut ends: std::collections::HashMap<(i64, i64), Vec<usize>> =
        std::collections::HashMap::new();
    for (ri, r) in net.reaches.iter().enumerate() {
        ends.entry(key(r.pts.last().unwrap())).or_default().push(ri);
    }
    let mut out = Vec::new();
    for (ri, r) in net.reaches.iter().enumerate() {
        if !net.trunk.get(ri).copied().unwrap_or(false) {
            continue;
        }
        let last = r.pts[r.pts.len() - 1];
        if last.z != 0.0 || last.x < bx.0 || last.y < bx.1 || last.x > bx.2 || last.y > bx.3 {
            continue;
        }
        let i = ((last.x / gk) as usize).min(g.n - 1);
        let j = ((last.y / gk) as usize).min(g.n - 1);
        if g.sea[j * g.n + i] == 0 {
            continue; // ends at the world's edge or in a lake
        }
        // the course upstream: the widest reach at each junction
        let mut pts = r.pts.clone();
        let len = |p: &[RPoint]| {
            p.windows(2)
                .map(|s| hypot(s[1].x - s[0].x, s[1].y - s[0].y))
                .sum::<f64>()
        };
        let mut guard = 0;
        while len(&pts) < 14.0 && guard < 200 {
            guard += 1;
            let Some(up) = ends.get(&key(&pts[0])) else {
                break;
            };
            let best = up.iter().copied().filter(|&u| u != ri).max_by(|&a, &b| {
                let wa = net.reaches[a].pts.last().unwrap().w;
                let wb = net.reaches[b].pts.last().unwrap().w;
                wa.total_cmp(&wb)
            });
            let Some(u) = best else { break };
            let mut p = net.reaches[u].pts.clone();
            p.pop();
            p.extend(pts);
            pts = p;
        }
        // the catchment just above the mouth
        let pb = pts[pts.len().saturating_sub(3)];
        let i = ((pb.x / gk) as usize).min(g.n - 1);
        let j = ((pb.y / gk) as usize).min(g.n - 1);
        let area = f64::from(g.area[j * g.n + i]);
        out.push(Mouth {
            w: pts[pts.len() - 2].w,
            pts,
            area,
        });
    }
    out
}

/// The highest ground within 3 km of (x, y), km.
pub fn relief_near(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    let r = (3.0 / gk) as i64;
    let (ci, cj) = ((x / gk) as i64, (y / gk) as i64);
    let mut m = 0.0f64;
    for dj in (-r..=r).step_by(2) {
        for di in (-r..=r).step_by(2) {
            let (i, j) = (ci + di, cj + dj);
            if i < 0 || j < 0 || i >= g.n as i64 || j >= g.n as i64 || di * di + dj * dj > r * r {
                continue;
            }
            let k = j as usize * g.n + i as usize;
            if g.sea[k] == 0 {
                m = m.max(f64::from(g.e[k]));
            }
        }
    }
    m
}

/// The soft-rock share of the land within 2 km (volcanic counts half), from the 100 m grid.
fn soft_share(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    let r = (2.0 / gk) as i64;
    let (ci, cj) = ((x / gk) as i64, (y / gk) as i64);
    let (mut s, mut c) = (0.0, 0.0);
    for dj in (-r..=r).step_by(2) {
        for di in (-r..=r).step_by(2) {
            let (i, j) = (ci + di, cj + dj);
            if i < 0 || j < 0 || i >= g.n as i64 || j >= g.n as i64 || di * di + dj * dj > r * r {
                continue;
            }
            let k = j as usize * g.n + i as usize;
            if g.sea[k] != 0 {
                continue;
            }
            c += 1.0;
            s += match g.lith[k] {
                v2::SOFT => 1.0,
                v2::VOLCANIC => 0.5,
                _ => 0.0,
            };
        }
    }
    if c > 0.0 { s / c } else { 0.0 }
}

/// A box blur of radius `r` cells (rows, then columns), with running sums.
fn blur(v: &[f64], nx: usize, ny: usize, r: usize) -> Vec<f64> {
    let mut t = vec![0.0; v.len()];
    for j in 0..ny {
        let row = &v[j * nx..(j + 1) * nx];
        let mut acc: f64 = row[..r.min(nx)].iter().sum();
        for i in 0..nx {
            if i + r < nx {
                acc += row[i + r];
            }
            if i > r {
                acc -= row[i - r - 1];
            }
            let c = (i + r).min(nx - 1) - i.saturating_sub(r) + 1;
            t[j * nx + i] = acc / c as f64;
        }
    }
    let mut o = vec![0.0; v.len()];
    for i in 0..nx {
        let mut acc: f64 = (0..r.min(ny)).map(|j| t[j * nx + i]).sum();
        for j in 0..ny {
            if j + r < ny {
                acc += t[(j + r) * nx + i];
            }
            if j > r {
                acc -= t[(j - r - 1) * nx + i];
            }
            let c = (j + r).min(ny - 1) - j.saturating_sub(r) + 1;
            o[j * nx + i] = acc / c as f64;
        }
    }
    o
}

/// Wraps an angle to (-π, π].
fn wrap(a: f64) -> f64 {
    let t = std::f64::consts::TAU;
    let mut a = a % t;
    if a > std::f64::consts::PI {
        a -= t;
    } else if a <= -std::f64::consts::PI {
        a += t;
    }
    a
}

/// The coast step on a detail sheet. Returns the delta distributaries, as stream lines.
pub fn build(
    g: &Global,
    net: &Network,
    cells: &mut [CellOut],
    blk: super::detail::Area,
    sd: f64,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
    lf: &super::landforms::Landforms,
) -> Vec<Vec<RPoint>> {
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    let n = nx * ny;
    let ck = CELL_KM;
    let (x0, y0) = (cx0 as f64 * ck, cy0 as f64 * ck);
    let (x1, y1) = (x0 + nx as f64 * ck, y0 + ny as f64 * ck);
    let pos = |k: usize| {
        (
            x0 + ((k % nx) as f64 + 0.5) * ck,
            y0 + ((k / nx) as f64 + 0.5) * ck,
        )
    };
    let cell = |x: f64, y: f64| -> Option<usize> {
        let (i, j) = (((x - x0) / ck).floor(), ((y - y0) / ck).floor());
        (i >= 0.0 && j >= 0.0 && i < nx as f64 && j < ny as f64)
            .then(|| j as usize * nx + i as usize)
    };
    // cells within r km of (x, y), clipped to the sheet
    let around = |x: f64, y: f64, r: f64| {
        let i0 = (((x - r - x0) / ck).floor().max(0.0) as usize).min(nx);
        let i1 = (((x + r - x0) / ck).ceil().max(0.0) as usize).min(nx);
        let j0 = (((y - r - y0) / ck).floor().max(0.0) as usize).min(ny);
        let j1 = (((y + r - y0) / ck).ceil().max(0.0) as usize).min(ny);
        (j0..j1).flat_map(move |j| (i0..i1).map(move |i| j * nx + i))
    };
    // the sea near: in the sheet, or on the 100 m grid within 4 km (a delta may come in)
    let gk = g.m / 1000.0;
    let sea_near = cells.iter().any(|c| c.water == SEA) || {
        let (gi0, gj0) = (
            ((x0 - 4.0) / gk).max(0.0) as usize,
            ((y0 - 4.0) / gk).max(0.0) as usize,
        );
        let (gi1, gj1) = (
            (((x1 + 4.0) / gk) as usize).min(g.n),
            (((y1 + 4.0) / gk) as usize).min(g.n),
        );
        (gj0..gj1).any(|j| (gi0..gi1).any(|i| g.sea[j * g.n + i] != 0))
    };
    if !sea_near {
        return Vec::new();
    }
    let st = styles(g, sd);
    let is_sea = |c: &CellOut| c.water == SEA;
    // distances to the sea (land cells) and to the land (sea cells), km
    let dist = |cells: &[CellOut], seed: &dyn Fn(&CellOut) -> bool| {
        let mut d: Vec<f64> = cells
            .iter()
            .map(|c| if seed(c) { 0.0 } else { 1e9 })
            .collect();
        let mut v = vec![0.0; n];
        chamfer(&mut d, &mut v, nx, ny);
        d
    };
    let dl = dist(cells, &is_sea);
    let ds = dist(cells, &|c: &CellOut| c.water != SEA);
    // the bar follows the distance to the land smoothed over about 150 m, so it runs in a
    // smooth line, not along every bend of the ragged shore
    let dsm = blur(
        &blur(
            &ds.iter().map(|&d| d.min(1.0)).collect::<Vec<_>>(),
            nx,
            ny,
            4,
        ),
        nx,
        ny,
        4,
    );
    let mo = mouths(g, net, (x0 - 4.0, y0 - 4.0, x1 + 4.0, y1 + 4.0));

    // sand barrier and lagoon
    for k in 0..n {
        if cells[k].water != SEA || dsm[k] > 0.6 {
            continue;
        }
        let (x, y) = pos(k);
        if st.at(g, x, y).0 != LAGOON {
            continue;
        }
        let b_off =
            0.175 + 0.15 * ((fbm(x / 10.0, y / 10.0, sd + 1521.0, 2) - 0.3) / 0.4).clamp(0.0, 1.0);
        let bk = (b_off + 0.25 * (fbm(x / 1.2, y / 1.2, sd + 1522.0, 2) - 0.5) * 2.0).max(0.09);
        let eb = (dsm[k] - bk).abs();
        // the bar tapers into its gaps and towards river mouths, and its width changes along
        // it (Proposed, user 6 Dec: progressive sand banks, not blunt pieces)
        let d_mouth = mo
            .iter()
            .map(|m| hypot(m.pts[m.pts.len() - 1].x - x, m.pts[m.pts.len() - 1].y - y))
            .fold(f64::MAX, f64::min);
        let taper = smoothc(0.78, 0.6, fbm(x / 0.45, y / 0.45, sd + 1523.0, 2))
            * smoothc(0.2, 0.45, d_mouth);
        let hw = (0.014 + 0.022 * fbm(x / 0.8, y / 0.8, sd + 1535.0, 2)) * taper;
        if hw > 0.006 && eb < hw {
            let c = &mut cells[k];
            c.water = DRY;
            let top = 0.6 + (1.4 + 1.5 * fbm(x / 0.1, y / 0.1, sd + 1524.0, 2)) * taper;
            c.e = ((top * (1.0 - 0.5 * eb / hw)) / 1000.0) as f32;
            c.beach = true;
        } else if dsm[k] < bk - 0.02 {
            cells[k].e = cells[k].e.max(-0.002);
        }
    }

    // sea cliffs, open at the streams
    let cliff_k: Vec<usize> = (0..n)
        .filter(|&k| {
            let c = &cells[k];
            c.water == DRY && c.ice == 0 && dl[k] < 0.3 && {
                let (x, y) = pos(k);
                st.at(g, x, y).0 == CLIFF
            }
        })
        .collect();
    if !cliff_k.is_empty() {
        let e0: Vec<f64> = cells.iter().map(|c| f64::from(c.e)).collect();
        let out: Vec<u8> = (0..n)
            .map(|k| {
                let (i, j) = (k % nx, k / nx);
                u8::from(cells[k].water != DRY || i == 0 || j == 0 || i == nx - 1 || j == ny - 1)
            })
            .collect();
        let rt = route(&e0, &out, nx, ny, wt);
        let a = area(&rt);
        let thr = (0.05 / (ck * ck)) as f32;
        let mut dch: Vec<f64> = (0..n)
            .map(|k| {
                let w = cells[k].water;
                if (a[k] >= thr && w == DRY) || matches!(w, RIVER | STREAM) {
                    0.0
                } else {
                    1e9
                }
            })
            .collect();
        let mut v = vec![0.0; n];
        chamfer(&mut dch, &mut v, nx, ny);
        for &k in &cliff_k {
            let (x, y) = pos(k);
            let ch = st.at(g, x, y).1;
            let c_h = (0.8 * ch).clamp(20.0, 90.0);
            let raise = c_h
                * smoothc(-0.005, 0.05, dl[k])
                * smoothc(0.3, 0.15, dl[k])
                * (0.7 + 0.4 * fbm(x / 0.15, y / 0.15, sd + 1525.0, 2))
                * smoothc(0.02, 0.1, dch[k]);
            let c = &mut cells[k];
            c.e = c.e.max((raise / 1000.0) as f32);
            // the face by the water is bare rock, drawn as a cliff (the mesa cap's cliff)
            if dl[k] < 0.045 && raise > 12.0 && f64::from(c.e) > 0.012 {
                c.cliff = true;
                c.cap = c.e;
            }
        }
    }

    // the shore: no dry land below the sea beside it (the 20 m shore is ragged over the 100 m
    // surface), and on low coasts a beach band along the water (Atlas beachM: under 4.5 m, wider
    // on a lagoon coast)
    for k in 0..n {
        let c = &cells[k];
        if c.water != DRY || dl[k] > 0.3 || c.ice != 0 {
            continue;
        }
        let (x, y) = pos(k);
        let style = st.at(g, x, y).0;
        let c = &mut cells[k];
        if c.e < 0.0003 {
            c.e = (0.0003 + 0.0006 * smoothc(0.0, 0.3, dl[k])) as f32;
        }
        let band = match style {
            LAGOON => 0.07,
            BEACH => 0.05,
            _ => 0.0,
        } * (0.7 + 0.6 * fbm(x / 0.3, y / 0.3, sd + 1536.0, 2));
        if dl[k] < band && c.e < 0.0045 && !c.cliff {
            c.beach = true;
        }
    }

    // river mouths
    let mut lines: Vec<Vec<RPoint>> = Vec::new();
    for (mi, m) in mo.iter().enumerate() {
        let p = &m.pts;
        let last = p.len() - 1;
        if last < 8 || m.area < 3.0 {
            continue;
        }
        let mouth = p[last];
        let sa = (mouth.x * 997.0).round() + (mouth.y * 991.0).round() * 0.001;
        let chance = 0.35 + 0.4 * soft_share(g, mouth.x, mouth.y);
        let delta = h2(sa, 1.0, sd + 1526.0) < chance && st.at(g, mouth.x, mouth.y).0 != CLIFF;
        let spc = 0.02; // the traced points are 20 m apart
        let sqa = m.area.sqrt();
        // fjord (2c-4e part 2; landmark reference "Fjord and hanging valleys", Proposed): a
        // trough the glaciers of the last cold age cut down to the sea is drowned. The glacier
        // dug its floor below sea level and left a sill of rock and moraine at its mouth, so the
        // fjord is shallow at the mouth, deep inside, and shoals at its head where the river
        // comes in; its walls stay steep. It runs up the trough as long as the trough lasts,
        // at most 3 + 0.5 √A km (A in km²), 14 km.
        // only among mountains: glaciers confined in deep valleys dig below sea level, while
        // ice spreading over low country leaves a low, broken coast instead
        let tr0 = lf.cold.ice_at(g, mouth.x, mouth.y).1;
        if tr0 > 0.4 && relief_near(g, mouth.x, mouth.y) > 0.6 {
            let mut lf_n = 0usize;
            let mut acc = 0.0;
            let lmax = (3.0 + 0.5 * sqa).min(14.0);
            while lf_n < last {
                let a = p[last - lf_n];
                let b = p[last - lf_n - 1];
                acc += hypot(a.x - b.x, a.y - b.y);
                if acc > lmax || lf.cold.ice_at(g, b.x, b.y).1 < 0.3 {
                    break;
                }
                lf_n += 1;
            }
            if std::env::var("COAST_DBG").is_ok() {
                eprintln!(
                    "fjord mouth ({:.2},{:.2}) A {:.0} trough {tr0:.2} length {acc:.1} km",
                    mouth.x, mouth.y, m.area
                );
            }
            if acc > 1.0 {
                let dmax = (80.0 + 160.0 * tr0).min(220.0) / 1000.0;
                let mut jj = last - lf_n;
                while jj <= last {
                    let pp = p[jj];
                    // s: 0 at the mouth, 1 at the head
                    let s4 = (last - jj) as f64 / lf_n.max(1) as f64;
                    let depth =
                        dmax * (0.3 + 0.7 * smoothc(0.0, 0.2, s4)) * (1.0 - smoothc(0.7, 1.0, s4))
                            + 0.003;
                    let half = (0.12 + 0.012 * sqa) * (1.0 - 0.55 * s4);
                    for k in around(pp.x, pp.y, half * 3.0) {
                        let (x, y) = pos(k);
                        let c = &cells[k];
                        if matches!(c.water, SEA | LAKE) || c.ice != 0 {
                            continue;
                        }
                        let w = half * (0.85 + 0.3 * fbm(x / 0.4, y / 0.4, sd + 3308.0, 2));
                        let d = hypot(x - pp.x, y - pp.y);
                        // under water a rounded floor; above, walls of about 55 degrees
                        let target = if d < w {
                            -depth * (1.0 - (d / w) * (d / w))
                        } else {
                            (d - w) * 1.4
                        };
                        if target < f64::from(c.e) {
                            let c = &mut cells[k];
                            c.e = target as f32;
                            if target <= 0.0 {
                                c.water = SEA;
                                c.e = c.e.min(-0.0015);
                                c.beach = false;
                            }
                        }
                    }
                    jj += 2;
                }
                continue;
            }
        }
        if m.area < 20.0 {
            continue;
        }
        // a glacier ending at or near the sea (user, 20 Dec): the ice meets the water in a
        // calving front, or its river runs over bare outwash gravel to the beach; the tide
        // builds no delta and floods no estuary among the ice and its rubble
        if lf.cold.ice_dist(g, mouth.x, mouth.y) < ICE_MOUTH_KM {
            continue;
        }
        if std::env::var("COAST_DBG").is_ok() && !delta {
            eprintln!(
                "estuary mouth ({:.2},{:.2}) A {:.0} w {:.1}",
                mouth.x, mouth.y, m.area, m.w
            );
        }
        if !delta {
            // estuary: a funnel the tide floods, only on low ground
            let l0 = (((1.1 + 0.04 * sqa) / spc) as usize).min(last);
            let stp = 2;
            let mut jj = last - l0;
            while jj <= last {
                let pp = p[jj];
                let s4 = (jj - (last - l0)) as f64 / l0.max(1) as f64;
                let wd = 0.03 + s4 * s4 * (0.2 + 0.0125 * sqa);
                for k in around(pp.x, pp.y, wd * 1.2) {
                    let (x, y) = pos(k);
                    let d = hypot(x - pp.x, y - pp.y);
                    let c = &cells[k];
                    if matches!(c.water, SEA | LAKE | POND | OXBOW) || c.ice != 0 {
                        continue;
                    }
                    if d < wd * (0.8 + 0.4 * fbm(x / 0.15, y / 0.15, sd + 1527.0, 2))
                        && (d < 0.02 + 0.03 * s4
                            || f64::from(c.e) < pp.z.max(0.0) + (3.0 + 12.0 * s4) / 1000.0)
                    {
                        let c = &mut cells[k];
                        c.water = SEA;
                        c.e = c.e.min(-0.0015);
                        c.beach = false;
                    }
                }
                jj += stp;
            }
            continue;
        }
        // delta: the direction out to sea, from the sea cells around the mouth
        let (mut sx, mut sy) = (0.0, 0.0);
        let gr = (1.5 / gk) as i64;
        let (ci, cj) = ((mouth.x / gk) as i64, (mouth.y / gk) as i64);
        for dj in -gr..=gr {
            for di in -gr..=gr {
                let (i, j) = (ci + di, cj + dj);
                if i < 0 || j < 0 || i >= g.n as i64 || j >= g.n as i64 {
                    continue;
                }
                if g.sea[j as usize * g.n + i as usize] != 0 && (di != 0 || dj != 0) {
                    let d = ((di * di + dj * dj) as f64).sqrt();
                    if d <= gr as f64 {
                        sx += di as f64 / d;
                        sy += dj as f64 / d;
                    }
                }
            }
        }
        let pl = p[last - 6];
        let a0 = if hypot(sx, sy) > 1e-6 {
            sy.atan2(sx)
        } else {
            (mouth.y - pl.y).atan2(mouth.x - pl.x)
        };
        let r = 0.35 + 0.02 * sqa;
        let (mut ia, mut back) = (last, 0.0);
        while ia > 6 && back < r * 0.45 {
            back += hypot(p[ia].x - p[ia - 1].x, p[ia].y - p[ia - 1].y);
            ia -= 1;
        }
        let apex = p[ia];
        let rr = r * 1.5;
        if std::env::var("COAST_DBG").is_ok() {
            eprintln!(
                "delta mouth ({:.2},{:.2}) apex ({:.2},{:.2}) a0 {:.2} rr {:.2} A {:.0} w {:.1}",
                mouth.x, mouth.y, apex.x, apex.y, a0, rr, m.area, m.w
            );
        }
        let lob_n = 2.0 + (h2(sa, 2.0, sd + 1528.0) * 3.0).floor();
        let lob_ph = h2(sa, 3.0, sd + 1529.0) * 6.28;
        for k in around(apex.x, apex.y, rr * 1.3) {
            let (x, y) = pos(k);
            let (dx, dy) = (x - apex.x, y - apex.y);
            let dd = hypot(dx, dy);
            if dd > rr * 1.3 {
                continue;
            }
            let an = wrap(dy.atan2(dx) - a0);
            let da = an.abs();
            if da > 1.3 {
                continue;
            }
            let edge = rr
                * (1.0 - (da / 1.3).powi(2))
                * (0.88
                    + 0.1 * (an * lob_n * 2.4 + lob_ph).cos()
                    + 0.12 * (fbm(an * 3.0, mi as f64, sd + 1530.0, 2) - 0.5)
                    // Proposed: a ragged shore at 100 m (the Atlas front is smooth)
                    + 0.16 * (fbm(x / 0.12, y / 0.12, sd + 1534.0, 2) - 0.5));
            if dd > edge {
                continue;
            }
            let tlev =
                0.5 + 3.0 * (1.0 - dd / edge) + 0.5 * fbm(x / 0.075, y / 0.075, sd + 1531.0, 2);
            let c = &mut cells[k];
            let em = f64::from(c.e) * 1000.0;
            if c.ice != 0 || matches!(c.water, LAKE | POND | OXBOW | RIVER | STREAM) {
                continue;
            }
            if c.water == SEA || em < tlev + 2.0 {
                let ne = if c.water == SEA { tlev } else { em.min(tlev) };
                c.water = DRY;
                c.e = (ne / 1000.0) as f32;
                c.delta = true;
                c.beach = false;
            }
        }
        // distributaries: from the apex out to sea, and the river on from its old mouth
        let n_ch = 3 + (h2(sa, 4.0, sd + 1532.0) * 3.0).floor() as usize;
        let w_ch = (m.w / (n_ch as f64).sqrt()).max(2.0);
        let mut starts: Vec<(RPoint, RPoint, f64, usize)> = Vec::new();
        for ch in 0..n_ch {
            let aa = a0 + (ch as f64 / (n_ch - 1) as f64 - 0.5) * 1.5;
            if (aa - a0).abs() < 0.2 {
                continue; // the river itself runs that way
            }
            starts.push((p[ia.saturating_sub(4)], apex, aa, ch));
        }
        starts.push((p[last - 1], mouth, a0, n_ch));
        for (pre, s0, aa, ch) in starts {
            // the river itself keeps its width to the new front
            let wc = if ch == n_ch { m.w } else { w_ch };
            let mut pts = vec![pre, s0];
            let (mut px, mut py) = (s0.x, s0.y);
            let len = rr * 1.4 / 40.0;
            for stp in 0..40 {
                let wb = (fbm(
                    stp as f64 / 5.0,
                    ch as f64 * 3.1 + mi as f64 * 7.0,
                    sd + 1533.0,
                    2,
                ) - 0.5)
                    * 2.2;
                px += (aa + wb).cos() * len;
                py += (aa + wb).sin() * len;
                pts.push(RPoint {
                    x: px,
                    y: py,
                    z: 0.0,
                    w: wc,
                    f: 1.0,
                });
                let wet = match cell(px, py) {
                    Some(k) => cells[k].water == SEA,
                    None => {
                        let i = ((px / gk).max(0.0) as usize).min(g.n - 1);
                        let j = ((py / gk).max(0.0) as usize).min(g.n - 1);
                        g.sea[j * g.n + i] != 0 && hypot(px - apex.x, py - apex.y) > rr * 1.1
                    }
                };
                if stp > 2 && wet {
                    break;
                }
            }
            let mut pts = resample(&smooth(&smooth(&pts)), 0.02);
            // the water level falls from the start to the sea
            let za = s0.z.max(0.0);
            let nn = pts.len().max(2) - 1;
            for (i, q) in pts.iter_mut().enumerate() {
                q.z = if i == 0 {
                    pre.z.max(za)
                } else {
                    za * (1.0 - i as f64 / nn as f64)
                };
                q.w = wc;
                q.f = 1.0;
            }
            for q in &pts[1..] {
                for k in around(q.x, q.y, (q.w / 2000.0).max(0.011)) {
                    let (x, y) = pos(k);
                    if hypot(x - q.x, y - q.y) > (q.w / 2000.0).max(0.011) {
                        continue;
                    }
                    let c = &mut cells[k];
                    if c.water != DRY {
                        continue;
                    }
                    c.water = STREAM;
                    c.e = c.e.min((q.z - (0.3 + 0.05 * q.w) / 1000.0) as f32);
                }
            }
            lines.push(pts);
        }
    }
    hot_coasts(g, &st, cells, blk, sd, wt);
    // sand, lagoon and mangrove coasts shelve gently (user, 12 Dec): the sea floor goes down no
    // faster than 20 m in the first kilometre from the land, so the last 20 m of the drop spread
    // over a kilometre at least, never a step at the shore; further out the limit steepens and
    // gives way to the sea floor of the 100 m pass by about 1.5 km
    let ds = dist(cells, &|c: &CellOut| c.water != SEA);
    for k in 0..n {
        if cells[k].water != SEA {
            continue;
        }
        let (x, y) = pos(k);
        if !matches!(st.at(g, x, y).0, BEACH | LAGOON) {
            continue;
        }
        let d = ds[k];
        let floor = -(0.02 * d + 0.06 * (d - 1.0).max(0.0).powi(2));
        if f64::from(cells[k].e) < floor {
            cells[k].e = floor as f32;
        }
    }
    lines
}

/// The farthest the mangrove reaches inland, km.
const MANGROVE_MAX: f64 = 15.0;

/// Hot coasts (2c-4e part 2; landmark reference "Mangrove coast and reef flat", Atlas test
/// sheet ~1990; Proposed): on hot (19 to 22 °C and up), wet (700 to 1000 mm and up), low coasts
/// that are not cliff coasts, mudflats about 170 m wide on the sea side, mangrove forest over
/// all the low ground the spring tides reach (kilometres wide on a flat coast or delta, a
/// fringe on a steeper shore), salt flats in patches just above it (not on the wettest
/// coasts), tidal creeks branching through mud and mangrove, and a fringing reef about 470 m
/// offshore where the sea is warmest (22 °C and up), never off a river mouth (river silt
/// kills coral).
fn hot_coasts(
    g: &Global,
    st: &Styles,
    cells: &mut [CellOut],
    blk: super::detail::Area,
    sd: f64,
    wt: &(dyn Fn(usize, usize) -> f64 + Sync),
) {
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    let n = nx * ny;
    let ck = CELL_KM;
    let (x0, y0) = (cx0 as f64 * ck, cy0 as f64 * ck);
    let pos = |k: usize| {
        (
            x0 + ((k % nx) as f64 + 0.5) * ck,
            y0 + ((k / nx) as f64 + 0.5) * ck,
        )
    };
    let gk = g.m / 1000.0;
    let clim = |x: f64, y: f64| {
        let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
        (
            super::cover::lin(&g.t, g.n, fx, fy),
            super::cover::lin(&g.p_eff, g.n, fx, fy),
        )
    };
    let mk: Vec<f64> = (0..n)
        .map(|k| {
            let (x, y) = pos(k);
            if st.at(g, x, y).0 == CLIFF {
                return 0.0;
            }
            let (t, p) = clim(x, y);
            smoothc(19.0, 22.0, t) * smoothc(700.0, 1000.0, p)
        })
        .collect();
    if mk.iter().all(|&v| v < 0.5) {
        return;
    }
    let dist = |cells: &[CellOut], seed: &dyn Fn(&CellOut) -> bool| {
        let mut d: Vec<f64> = cells
            .iter()
            .map(|c| if seed(c) { 0.0 } else { 1e9 })
            .collect();
        let mut v = vec![0.0; n];
        chamfer(&mut d, &mut v, nx, ny);
        d
    };
    let dl = dist(cells, &|c: &CellOut| c.water == SEA);
    let ds = dist(cells, &|c: &CellOut| c.water != SEA);
    let dr = dist(cells, &|c: &CellOut| c.water == RIVER);
    // 1. mudflats on the sea side of the shore
    for k in 0..n {
        let (x, y) = pos(k);
        if cells[k].water == SEA
            && mk[k] > 0.5
            && ds[k] < 0.17 * (0.7 + 0.6 * fbm(x / 0.4, y / 0.4, sd + 1560.0, 2))
        {
            let c = &mut cells[k];
            c.water = DRY;
            c.e = 0.0001;
            c.coast = 2;
            c.beach = false;
        }
    }
    // 2. mangrove (user, 7 Dec: kilometres wide where the land allows): the forest fills the
    // ground the spring tides reach (TD2: high spring water about 2.1 m above the sea on an
    // open coast, up to 3.5 m within 2 km of a river, where the estuary raises the tide),
    // filled from the sea over the low land, up to `MANGROVE_MAX` km; on a steeper shore a
    // fringe up to about 550 m from the sea on land under 4 m (Proposed)
    let hw = |k: usize| {
        let (x, y) = pos(k);
        0.0021
            + 0.0014 * smoothc(2.0, 0.5, dr[k])
            + 0.0004 * (fbm(x / 0.5, y / 0.5, sd + 1561.0, 2) - 0.5)
    };
    let open = |c: &CellOut| c.water == DRY && c.coast == 0 && c.ice == 0 && !c.cliff;
    let mut tide = vec![false; n];
    let mut queue: Vec<usize> = cells
        .iter()
        .enumerate()
        .filter(|(_, c)| c.water == SEA || c.coast == 2)
        .map(|(k, _)| k)
        .collect();
    let mut qi = 0;
    while qi < queue.len() {
        let k = queue[qi];
        qi += 1;
        let (i, j) = ((k % nx) as i64, (k / nx) as i64);
        for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (ii, jj) = (i + di, j + dj);
            if ii < 0 || jj < 0 || ii >= nx as i64 || jj >= ny as i64 {
                continue;
            }
            let q = jj as usize * nx + ii as usize;
            let c = &cells[q];
            if tide[q]
                || !open(c)
                || mk[q] <= 0.5
                || f64::from(c.e) >= hw(q)
                || dl[q] > MANGROVE_MAX
            {
                continue;
            }
            tide[q] = true;
            queue.push(q);
        }
    }
    for k in 0..n {
        let c = &cells[k];
        let (x, y) = pos(k);
        let fringe =
            c.e < 0.004 && dl[k] < 0.55 * (0.75 + 0.5 * fbm(x / 0.45, y / 0.45, sd + 1564.0, 2));
        if open(c) && mk[k] > 0.5 && (tide[k] || fringe) {
            let c = &mut cells[k];
            c.coast = 1;
            c.beach = false;
            if fringe {
                c.e = c.e.min((0.0003 + 0.0025 * dl[k] / 0.55) as f32);
            }
            c.e = c.e.max(0.0003);
        }
    }
    // 3. salt flats on the land just above the spring tides beside the mangrove, flooded only
    // by the highest tides
    let dm = dist(cells, &|c: &CellOut| c.coast == 1);
    for k in 0..n {
        let (x, y) = pos(k);
        let c = &cells[k];
        if open(c)
            && mk[k] > 0.5
            && dm[k] < 0.35
            && f64::from(c.e) < hw(k) + 0.0015
            && clim(x, y).1 < 2200.0
            && fbm(x / 0.4, y / 0.4, sd + 1562.0, 2) > 0.45
        {
            cells[k].pan = true;
        }
    }
    // 4. tidal creeks: the drainage of the mud and mangrove, with a little noise so it
    // branches; a creek where it passes 0.008 km², wider from 0.04 km²
    let zone = |c: &CellOut| matches!(c.coast, 1 | 2) && c.water == DRY;
    let h: Vec<f64> = (0..n)
        .map(|k| {
            let (x, y) = pos(k);
            let e = f64::from(cells[k].e);
            if zone(&cells[k]) {
                e + 0.0008 * fbm(x / 0.07, y / 0.07, sd + 1563.0, 3)
            } else {
                e
            }
        })
        .collect();
    let out: Vec<u8> = cells
        .iter()
        .enumerate()
        .map(|(k, c)| {
            let (i, j) = (k % nx, k / nx);
            u8::from(c.water != DRY || i == 0 || j == 0 || i == nx - 1 || j == ny - 1)
        })
        .collect();
    let rt = route(&h, &out, nx, ny, wt);
    let a = area(&rt);
    let mut creek = vec![false; n];
    for k in 0..n {
        if !zone(&cells[k]) {
            continue;
        }
        let ak = f64::from(a[k]) * ck * ck;
        if ak < 0.008 {
            continue;
        }
        creek[k] = true;
        if ak >= 0.04 {
            let (i, j) = ((k % nx) as i64, (k / nx) as i64);
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (ii, jj) = (i + di, j + dj);
                if ii >= 0 && jj >= 0 && ii < nx as i64 && jj < ny as i64 {
                    let q = jj as usize * nx + ii as usize;
                    if zone(&cells[q]) {
                        creek[q] = true;
                    }
                }
            }
        }
    }
    for k in 0..n {
        if creek[k] {
            let c = &mut cells[k];
            c.water = SEA;
            c.e = -0.0008;
            c.coast = 0;
        }
    }
    // 5. a fringing reef offshore, never within 1.5 km of a river
    for k in 0..n {
        let (x, y) = pos(k);
        if cells[k].water != SEA || mk[k] < 0.5 || dr[k] < 1.5 || clim(x, y).0 < 22.0 {
            continue;
        }
        let at = 0.47 + 0.08 * (fbm(x / 0.5, y / 0.5, sd + 1564.0, 2) - 0.5);
        if (ds[k] - at).abs() < 0.012 {
            cells[k].coast = 3;
        }
    }
}
