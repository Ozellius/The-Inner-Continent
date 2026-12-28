//! Marks left by the past (generator G8, part 3; user, 22 Dec, TRANSMISSION 480 and 485; the
//! values are Proposed).
//!
//! - **Glacier plains**: swarms of drumlins, eskers and (in `cold`) kettle lakes, on about a
//!   third of the plains the ice of the last cold age covered.
//! - **Terraces**: old river floors left as flat steps above about a third of the larger rivers,
//!   and old raised beaches above some coasts.
//! - **Landslides**: a crown scarp, a hollow and a bumpy lobe, about one for 150 km² of steep
//!   land, most of them grown over; one in ten holds back a lake.
//! - **Avalanche tracks**: corridors without big trees down steep, snowy, wooded slopes.
//!
//! Everything is placed once for the world; the cells only read it, so no tile edge shows.

use super::global::{Global, cubic};
use super::js::{atan2, cos, hypot, sin, smoothc};
use super::landforms::{Landform, stream_distance, water_near};
use super::noise::{fbm, fbm_free, h2};
use super::rivers::Network;
use super::v2;

/// From this version worlds carry these marks.
pub const FROM: u32 = 8;

/// What a cell's cover reads (`CellOut::relic`): a landslide's bare scar, its young trees, an
/// avalanche track, the rubble at its end.
pub const SCAR: u8 = 1;
pub const YOUNG: u8 = 2;
pub const TRACK: u8 = 3;
pub const DEPOSIT: u8 = 4;
/// An old river floor or the plain's rim above a river that sank: well drained, no marsh.
pub const TREAD: u8 = 5;

/// Narrowest river with terraces, m, and how far from the bank they reach at most, km.
const TERRACE_W: f64 = 12.0;
const TERRACE_OUT: f64 = 1.1;
/// How far inland raised beaches reach, km, and the step of the sea distance grid, km.
const BEACH_IN: f64 = 2.2;
const SEA_STEP: f64 = 0.5;
/// Steep land for one past landslide, km².
const SLIDE_LAND: f64 = 150.0;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Slide {
    /// The crown's middle, the direction down the slope (unit), length and width, km.
    pub x: f64,
    pub y: f64,
    pub dx: f64,
    pub dy: f64,
    pub len: f64,
    pub wid: f64,
    /// Depth of the hollow, km; 0 grown over, 1 young trees, 2 still bare.
    pub deep: f64,
    pub age: u8,
    pub id: f64,
    /// The level of the lake it holds back, km.
    pub dam: Option<f64>,
}

impl Slide {
    /// What it does at a point (see `Relics::slide`); none outside it.
    fn at(&self, x: f64, y: f64, sd: f64) -> Option<(f64, f64, u8)> {
        let (px, py) = (x - self.x, y - self.y);
        let n1 = fbm(x / 0.22, y / 0.22, sd + 3863.0, 3) - 0.5;
        let along = px * self.dx + py * self.dy;
        let u = (along + 0.12 * self.wid * n1) / self.len;
        let hw = 0.5 * self.wid * (0.8 + 0.5 * u.clamp(0.0, 1.0));
        let c = (py * self.dx - px * self.dy).abs() / hw + 0.6 * n1;
        // (the crown is an arc: it starts lower at the sides)
        let u0 = u - 0.16 * c * c;
        if u0 <= 0.0 || u > 1.15 || c >= 1.0 {
            return None;
        }
        let hollow = smoothc(0.0, 0.07, u0) * smoothc(0.55, 0.12, u) * smoothc(1.0, 0.75, c);
        let bumps = 0.45 + 1.1 * fbm(x / 0.07, y / 0.07, sd + 3864.0, 3);
        let lobe = smoothc(0.4, 0.68, u) * smoothc(1.14, 0.96, u) * smoothc(1.0, 0.6, c) * bumps;
        let add = self.deep * (0.6 * lobe - hollow);
        let mut lo = f64::MIN;
        if let Some(level) = self.dam {
            let k = smoothc(0.75, 0.85, u) * smoothc(1.12, 1.0, u) * smoothc(0.95, 0.6, c);
            if k > 0.5 {
                lo = level + 0.002 + 0.003 * bumps;
            }
        }
        let look = match self.age {
            2 if hollow > 0.25 => SCAR,
            1 | 2 => YOUNG,
            _ => 0,
        };
        Some((add, lo, look))
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Track {
    /// The line down the slope, km, and its half-width, km.
    pub pts: Vec<[f64; 2]>,
    pub half: f64,
}

/// A lake behind a landslide: its level, km, and the 100 m cells it fills.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct DamLake {
    pub level: f64,
    i0: usize,
    j0: usize,
    nx: usize,
    fill: Vec<u8>,
}

/// Every mark of a world, with indexes by 1 km tile.
#[derive(serde::Serialize, serde::Deserialize, Default)]
pub struct Relics {
    pub slides: Vec<Slide>,
    pub tracks: Vec<Track>,
    pub lakes: Vec<DamLake>,
    /// Terraced river pieces: x, y, water level (km), width (m) and how far the river sank (km)
    /// at both ends.
    terr: Vec<[f64; 10]>,
    /// Distance to the sea, km, on a coarse grid (empty: no raised beaches).
    sea: Vec<f32>,
    ns: usize,
    sd: f64,
    nt: usize,
    slide_ix: Vec<Vec<u32>>,
    track_ix: Vec<Vec<u32>>,
    lake_ix: Vec<Vec<u32>>,
    terr_ix: Vec<Vec<u32>>,
}

fn height(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    cubic(&g.e, g.n, x / gk - 0.5, y / gk - 0.5)
}

/// Which way the ground rises, over `h` km.
fn grad(g: &Global, x: f64, y: f64, h: f64) -> (f64, f64) {
    (
        (height(g, x + h, y) - height(g, x - h, y)) / (2.0 * h),
        (height(g, x, y + h) - height(g, x, y - h)) / (2.0 * h),
    )
}

fn field(g: &Global, v: &[f32], x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    super::cover::lin(v, g.n, x / gk - 0.5, y / gk - 0.5)
}

fn cell_of(g: &Global, x: f64, y: f64) -> usize {
    let gk = g.m / 1000.0;
    let i = ((x / gk).max(0.0) as usize).min(g.n - 1);
    let j = ((y / gk).max(0.0) as usize).min(g.n - 1);
    j * g.n + i
}

/// Lists `q` in every tile its box touches.
fn mark(ix: &mut [Vec<u32>], nt: usize, q: usize, b: [f64; 4]) {
    let c = |v: f64| (v.max(0.0) as usize).min(nt - 1);
    for j in c(b[1])..=c(b[3]) {
        for i in c(b[0])..=c(b[2]) {
            ix[j * nt + i].push(q as u32);
        }
    }
}

/// How much a place is a plain once under the ice, 0 to 1, in the third or so of them the ice
/// left marked.
pub fn ice_plain(g: &Global, x: f64, y: f64, sd: f64) -> f64 {
    let iced = field(g, &g.ice, x, y).max(smoothc(6.0, 1.0, field(g, &g.t, x, y)));
    let k = smoothc(0.35, 0.7, iced) * smoothc(0.4, 0.2, field(g, &g.relief, x, y));
    if k <= 0.0 {
        return 0.0;
    }
    k * smoothc(0.5, 0.58, fbm_free(x / 11.0, y / 11.0, sd + 3811.0, 3))
}

/// The way the old ice flowed: down the broad fall of the land, turning slowly where it is level.
fn flow(g: &Global, x: f64, y: f64, sd: f64) -> f64 {
    let (gx, gy) = grad(g, x, y, 2.5);
    let a0 = std::f64::consts::TAU * fbm(x / 25.0, y / 25.0, sd + 3812.0, 2);
    let s = 0.004;
    atan2(-gy + s * sin(a0), -gx + s * cos(a0))
}

/// Drumlins and eskers, for the landforms' list.
pub fn glacial(g: &Global, net: &Network, sd: f64) -> Vec<Landform> {
    let size = g.n as f64 * g.m / 1000.0;
    let mut out = Vec::new();
    if g.version < FROM {
        return out;
    }
    let land = |x: f64, y: f64, r: f64| {
        x > 0.5 && y > 0.5 && x < size - 0.5 && y < size - 0.5 && !water_near(g, x, y, r)
    };
    // drumlins: long low hills, steep end up-ice, all pointing the way the ice moved, crowded in
    // the middle of a swarm and thinning out to its sides
    let l = 0.42;
    let m = (size / l).ceil() as i64;
    let s = sd + 3820.0;
    for q in 0..m * m {
        let (i, j) = ((q % m) as f64, (q / m) as f64);
        let (x, y) = ((i + h2(i, j, s)) * l, (j + h2(i, j, s + 1.0)) * l);
        let k = ice_plain(g, x, y, sd);
        let swarm = smoothc(0.42, 0.6, fbm_free(x / 4.5, y / 4.5, sd + 3813.0, 2));
        if h2(i, j, s + 2.0) > 0.75 * k * swarm {
            continue;
        }
        let big = h2(i, j, s + 3.0);
        // (a few giants: twice the size)
        let f = if h2(i, j, s + 4.0) < 0.03 { 2.0 } else { 1.0 };
        let half = f * (0.17 + 0.28 * big);
        let (gx, gy) = grad(g, x, y, 0.2);
        if !land(x, y, 0.1 + 0.4 * half)
            || hypot(gx, gy) > 0.05
            || stream_distance(net, x, y, 0.15) < 0.06
        {
            continue;
        }
        let mut lf = Landform::new(DRUMLIN, x, y);
        lf.r = half;
        lf.w = half * (0.26 + 0.16 * h2(i, j, s + 5.0));
        lf.h = f * (0.009 + 0.021 * h2(i, j, s + 6.0) * (0.5 + 0.5 * big));
        lf.ang = flow(g, x, y, sd) + 0.22 * (h2(i, j, s + 7.0) - 0.5);
        let r = 1.5 * half;
        lf.bbox = [x - r, y - r, x + r, y + r];
        out.push(lf);
    }
    // eskers: the gravel beds of rivers that ran under the ice, winding ridges along its flow
    let l = 7.0;
    let m = (size / l).ceil() as i64;
    let s = sd + 3830.0;
    for q in 0..m * m {
        let (i, j) = ((q % m) as f64, (q / m) as f64);
        let (x0, y0) = ((i + h2(i, j, s)) * l, (j + h2(i, j, s + 1.0)) * l);
        if h2(i, j, s + 2.0) > 0.9 || ice_plain(g, x0, y0, sd) < 0.3 {
            continue;
        }
        let long = 2.5 + 6.0 * h2(i, j, s + 3.0) + 14.0 * h2(i, j, s + 4.0).powi(6);
        let id = i * 31.0 + j * 7.3 + 1000.0;
        let (mut x, mut y, mut a) = (x0, y0, 0.0);
        let mut line = Vec::new();
        while a < long {
            if !land(x, y, 0.06) || field(g, &g.relief, x, y) > 0.45 {
                break;
            }
            line.push([x, y, a]);
            // (bends of about 1 km and 300 m around the ice's way)
            let t = flow(g, x, y, sd)
                + 2.2 * (fbm(a / 1.1, id, sd + 3814.0, 2) - 0.5)
                + 1.3 * (fbm(a / 0.3, id, sd + 3815.0, 2) - 0.5);
            x += 0.02 * cos(t);
            y += 0.02 * sin(t);
            a += 0.02;
        }
        if a < 1.5 {
            continue;
        }
        let (h, w) = (
            0.007 + 0.013 * h2(i, j, s + 5.0),
            0.028 + 0.022 * h2(i, j, s + 6.0),
        );
        // (in pieces of 1 km, each knowing the whole length, so a cell reads only the near one)
        for c in line.chunks(50) {
            let mut lf = Landform::new(ESKER, c[0][0], c[0][1]);
            (lf.h, lf.w, lf.seg) = (h, w, a);
            lf.par = [id, 0.0, 0.0, 0.0];
            lf.line = c.to_vec();
            let b = c.iter().fold([1e9, 1e9, -1e9, -1e9f64], |b, p| {
                [
                    b[0].min(p[0]),
                    b[1].min(p[1]),
                    b[2].max(p[0]),
                    b[3].max(p[1]),
                ]
            });
            let r = 3.0 * w;
            lf.bbox = [b[0] - r, b[1] - r, b[2] + r, b[3] + r];
            out.push(lf);
        }
    }
    out
}

/// The landform kinds this module adds.
pub const DRUMLIN: u8 = 8;
pub const ESKER: u8 = 9;

/// The height a drumlin or an esker adds at a point, km.
pub fn shape(lf: &Landform, x: f64, y: f64, sd: f64) -> f64 {
    if lf.kind == DRUMLIN {
        let (c, s) = (cos(lf.ang), sin(lf.ang));
        let (dx, dy) = (x - lf.x, y - lf.y);
        // (u runs down-ice: a blunt head, a long tapering tail)
        let u = (dx * c + dy * s) / lf.r + 0.25;
        let v = (-dx * s + dy * c) / lf.w;
        let u = if u < 0.0 { u / 0.75 } else { u / 1.25 };
        let v = v * (1.0 + 0.35 * u.max(0.0));
        let d = u * u + v * v + 0.25 * (fbm(x / 0.12, y / 0.12, sd + 3816.0, 2) - 0.5);
        return if d < 1.0 {
            lf.h * (1.0 - d.max(0.0)).powf(1.2)
        } else {
            0.0
        };
    }
    let (mut b, mut p) = (f64::MAX, lf.line[0]);
    for q in &lf.line {
        let d = (q[0] - x) * (q[0] - x) + (q[1] - y) * (q[1] - y);
        if d < b {
            (b, p) = (d, *q);
        }
    }
    let (a, id) = (p[2], lf.par[0]);
    let ends = smoothc(0.0, 0.3, a) * smoothc(0.0, 0.3, lf.seg - a);
    let keep = smoothc(0.27, 0.36, fbm(a / 0.9, id, sd + 3817.0, 2));
    let w = lf.w * (0.7 + 0.6 * fbm(a / 0.4, id, sd + 3818.0, 2));
    let d = b.sqrt() / w;
    if d > 2.0 {
        return 0.0;
    }
    lf.h * ends * keep * (0.6 + 0.8 * fbm(a / 0.25, id, sd + 3819.0, 2)) * (1.0 - d / 2.0).powf(1.3)
}

/// The height above the sea after its steps, in units of the first step's height: the shore, two
/// treads with short steep risers, then the ground as it was. It never turns
/// a slope round, so no hollow appears.
fn stair(h: f64) -> f64 {
    const K: [(f64, f64); 8] = [
        (0.0, 0.0),
        (0.6, 0.12),
        (0.7, 0.95),
        (1.7, 1.1),
        (1.82, 2.5),
        (3.3, 2.75),
        (3.5, 3.5),
        (9.0, 9.0),
    ];
    if h <= 0.0 || h >= 9.0 {
        return h;
    }
    let i = K.iter().rposition(|k| h >= k.0).unwrap_or(0).min(6);
    let (a, b) = (K[i], K[i + 1]);
    a.1 + (b.1 - a.1) * (h - a.0) / (b.0 - a.0)
}

/// Places the marks. A landslide's lake raises the river that fills it (`net`).
/// `before` holds the rivers' levels before they sank (`sunk`).
pub fn build(
    g: &Global,
    net: &mut Network,
    cold: &super::cold::Cold,
    before: &[Vec<f64>],
    sd: f64,
) -> Relics {
    let size = g.n as f64 * g.m / 1000.0;
    let nt = size.ceil() as usize;
    let none = || vec![Vec::new(); nt * nt];
    let mut r = Relics {
        sd,
        nt,
        ..Relics::default()
    };
    if g.version < FROM {
        return r;
    }
    (r.slide_ix, r.track_ix, r.lake_ix, r.terr_ix) = (none(), none(), none(), none());
    slides(&mut r, g, net, cold, size);
    tracks(&mut r, g, cold, size);
    // the terraced rivers, in stretches of several km
    for (ri, reach) in net.reaches.iter().enumerate() {
        if !net.trunk[ri] || reach.pts.iter().all(|p| p.w < TERRACE_W) {
            continue;
        }
        let mut a = 0;
        while a + 1 < reach.pts.len() {
            let mut b = a + 1;
            let p = reach.pts[a];
            while b + 1 < reach.pts.len()
                && hypot(reach.pts[b].x - p.x, reach.pts[b].y - p.y) < 0.06
            {
                b += 1;
            }
            let q = reach.pts[b];
            let (sp, sq) = (before[ri][a] - p.z, before[ri][b] - q.z);
            a = b;
            if p.w < TERRACE_W || sp.max(sq) < SUNK_MIN || steps_k(p.x, p.y, sd) <= 0.0 {
                continue;
            }
            let o = TERRACE_OUT;
            mark(
                &mut r.terr_ix,
                nt,
                r.terr.len(),
                [
                    p.x.min(q.x) - o,
                    p.y.min(q.y) - o,
                    p.x.max(q.x) + o,
                    p.y.max(q.y) + o,
                ],
            );
            r.terr
                .push([p.x, p.y, p.z, p.w, sp, q.x, q.y, q.z, q.w, sq]);
        }
    }
    r.sea_distance(g, size);
    r
}

/// Least sinking that leaves terraces, km.
const SUNK_MIN: f64 = 0.004;

/// How far a larger river sank into its own plain since the last cold age, km: 10 to 25 m, a
/// rare one 45 m, on about a third of them (`incise` keeps it running downhill).
pub fn sunk(g: &Global, p: &super::rivers::RPoint, sd: f64) -> f64 {
    if g.version < FROM || p.w < TERRACE_W {
        return 0.0;
    }
    let v = smoothc(0.25, 0.75, fbm(p.x / 20.0, p.y / 20.0, sd + 3843.0, 2));
    steps_k(p.x, p.y, sd)
        * smoothc(TERRACE_W, 1.5 * TERRACE_W, p.w)
        * (0.010 + 0.015 * v + 0.02 * v.powi(8))
}

/// How far up a side stream follows a river that sank, km, and the most it follows it down, km:
/// a deeper step (a canyon's or a gorge's) stays a step, and the stream falls over it.
const JOIN_RUN: f64 = 1.5;
const JOIN_MAX: f64 = 0.045;

/// The side streams of a river that sank follow it down: each comes to its level at the junction,
/// the lowering fading out over `JOIN_RUN` upstream, instead of hanging over the river's banks (a
/// canyon's may hang). The stream above keeps its bed: held to a gentle slope instead, whole
/// mountain streams were cut into slots hundreds of metres deep (user, 23 Dec).
pub fn join_sides(g: &Global, net: &mut Network, before: &[Vec<f64>], sd: f64) {
    if g.version < FROM {
        return;
    }
    let key = |p: &super::rivers::RPoint| ((p.x * 1e5).round() as i64, (p.y * 1e5).round() as i64);
    let mut into: std::collections::HashMap<(i64, i64), Vec<usize>> = Default::default();
    let mut start = std::collections::HashMap::new();
    for (ri, r) in net.reaches.iter().enumerate() {
        let last = r.pts[r.pts.len() - 1];
        into.entry(key(&last)).or_default().push(ri);
        start.entry(key(&r.pts[0])).or_insert(ri);
    }
    // the rivers that sank, and those below them until they are back at their old level
    let mut low = vec![false; net.reaches.len()];
    for ri in 0..low.len() {
        if !net.reaches[ri].pts.iter().any(|p| sunk(g, p, sd) > 0.0) {
            continue;
        }
        let mut c = ri;
        while !low[c] {
            low[c] = true;
            let last = net.reaches[c].pts.len() - 1;
            match start.get(&key(&net.reaches[c].pts[last])) {
                Some(&d) if before[c][last] - net.reaches[c].pts[last].z > SUNK_MIN => c = d,
                _ => break,
            }
        }
    }
    // (from each of their junctions up, and on up the streams that join higher: the stream, how
    // far it is lowered at its end and how far that end is from the river, km)
    let mut todo: Vec<(usize, f64, f64)> = Vec::new();
    for (ri, r) in net.reaches.iter().enumerate() {
        let p = r.pts[0];
        let drop = before[ri][0] - p.z;
        if low[ri] && drop > 0.5 * SUNK_MIN {
            for &up in into.get(&key(&p)).into_iter().flatten() {
                todo.push((up, drop.min(JOIN_MAX), 0.0));
            }
        }
    }
    while let Some((ri, drop, s0)) = todo.pop() {
        let old = &before[ri];
        let pts = &mut net.reaches[ri].pts;
        // how far up it reaches: a lake on the way keeps its level, so it ends below it
        let m = pts.len();
        let mut at = vec![s0; m];
        let mut run = JOIN_RUN;
        for i in (0..m - 1).rev() {
            at[i] = at[i + 1] + hypot(pts[i].x - pts[i + 1].x, pts[i].y - pts[i + 1].y);
            let k = cell_of(g, pts[i].x, pts[i].y);
            if g.lake[k] != 0 || g.sea[k] != 0 {
                run = run.min(at[i]);
                break;
            }
            if at[i] >= run {
                break;
            }
        }
        for i in (0..m).rev() {
            if at[i] >= run || (i + 1 < m && at[i] <= s0) {
                break;
            }
            pts[i].z = pts[i].z.min(old[i] - drop * smoothc(run, 0.0, at[i]));
        }
        if m > 1 && at[0] > s0 && at[0] < run {
            let p = pts[0];
            for &up in into.get(&key(&p)).into_iter().flatten() {
                todo.push((up, drop, at[0]));
            }
        }
    }
}

/// Where the rivers and coasts kept their steps: about a third of them, 0 to 1.
fn steps_k(x: f64, y: f64, sd: f64) -> f64 {
    smoothc(0.54, 0.6, fbm_free(x / 8.0, y / 8.0, sd + 3840.0, 2))
}

/// Past landslides (TRANSMISSION 480): on steep ground, soft and volcanic rock first; not on
/// limestone nor cliffs, so no cave, canyon or climbing wall is buried.
fn slides(r: &mut Relics, g: &Global, net: &mut Network, cold: &super::cold::Cold, size: f64) {
    let s = r.sd + 3850.0;
    let m = (size / 0.5).floor() as i64;
    // (every likely place, best first: how many are kept follows from how much steep land there
    // is, whatever the tests below refuse)
    let mut steep_land = 0.0;
    let mut cand: Vec<(f64, Slide)> = Vec::new();
    for q in 0..m * m {
        let (i, j) = ((q % m) as f64, (q / m) as f64);
        let (x, y) = (0.5 * (i + h2(i, j, s)), 0.5 * (j + h2(i, j, s + 1.0)));
        let (gx, gy) = grad(g, x, y, 0.3);
        let sl = hypot(gx, gy);
        if sl >= 0.22 {
            steep_land += 0.25;
        }
        let k = match g.lith[cell_of(g, x, y)] {
            v2::SOFT => 1.8,
            v2::VOLCANIC => 1.5,
            v2::LIMESTONE => 0.0,
            _ => 0.8,
        };
        if k <= 0.0 || x < 1.5 || y < 1.5 {
            continue;
        }
        let len = 0.4 + 0.6 * h2(i, j, s + 3.0) + 1.6 * h2(i, j, s + 4.0).powi(8);
        if !(0.22..0.75).contains(&sl) || x > size - 3.0 || y > size - 3.0 {
            continue;
        }
        let (dx, dy) = (-gx / sl, -gy / sl);
        let at = |a: f64| (x + dx * a, y + dy * a);
        let (tx, ty) = at(len);
        let steps = (len / 0.1) as i64 + 2;
        let steep = (0..=steps).any(|a| {
            let (u, v) = at(a as f64 * 0.1);
            let (gx, gy) = grad(g, u, v, 0.1);
            hypot(gx, gy) > 1.0 || water_near(g, u, v, 0.1) || cold.ice_dist(g, u, v) < 0.4
        });
        if steep || height(g, x, y) - height(g, tx, ty) < 0.17 * len {
            continue;
        }
        let a = h2(i, j, s + 5.0);
        let slide = Slide {
            x,
            y,
            dx,
            dy,
            len,
            wid: len * (0.35 + 0.35 * h2(i, j, s + 6.0)),
            deep: len * (0.035 + 0.02 * h2(i, j, s + 7.0)),
            age: if a < 0.05 {
                2
            } else if a < 0.25 {
                1
            } else {
                0
            },
            id: i * 13.0 + j * 5.7,
            dam: None,
        };
        cand.push((h2(i, j, s + 2.0) / k, slide));
    }
    cand.sort_by(|a, b| a.0.total_cmp(&b.0));
    let keep = (steep_land / SLIDE_LAND).round() as usize;
    let mut rest = Vec::new();
    for (_, c) in cand {
        let apart = r.slides.iter().all(|o| hypot(o.x - c.x, o.y - c.y) > 3.0);
        if apart && r.slides.len() < keep {
            r.slides.push(c);
        } else if apart {
            rest.push(c);
        }
    }
    // one in ten holds back a lake: those whose foot comes down to a river small enough, if need
    // be one of the places left out above
    let want = r.slides.len().div_ceil(10);
    for q in 0..r.slides.len() {
        if r.lakes.len() < want
            && let Some(lake) = dam(&mut r.slides[q], g, net, r.sd)
        {
            r.add_lake(g, lake);
        }
    }
    for mut c in rest {
        if r.lakes.len() >= want {
            break;
        }
        if r.slides.iter().all(|o| hypot(o.x - c.x, o.y - c.y) > 3.0)
            && let Some(lake) = dam(&mut c, g, net, r.sd)
        {
            r.slides.push(c);
            r.add_lake(g, lake);
        }
    }
    for (q, s) in r.slides.iter().enumerate() {
        let (cx, cy) = (s.x + 0.55 * s.len * s.dx, s.y + 0.55 * s.len * s.dy);
        let o = 0.8 * s.len + 0.3 * s.wid;
        mark(&mut r.slide_ix, r.nt, q, [cx - o, cy - o, cx + o, cy + o]);
    }
}

/// Tries to let a landslide close the valley at its foot: its lobe crosses the river, the valley
/// fills behind it, and the river leaves over the lobe in a short steep run.
fn dam(s: &mut Slide, g: &Global, net: &mut Network, sd: f64) -> Option<DamLake> {
    // the river below: the nearest trunk point ahead of the foot
    let mut best: Option<(f64, usize, usize)> = None;
    let nt = net.nt;
    let (fx, fy) = (s.x + s.dx * s.len, s.y + s.dy * s.len);
    for dj in -1i64..=1 {
        for di in -1i64..=1 {
            let (a, b) = (fx as i64 + di, fy as i64 + dj);
            if a < 0 || b < 0 || a >= nt as i64 || b >= nt as i64 {
                continue;
            }
            for &ri in net.near(a as usize, b as usize) {
                if !net.trunk[ri as usize] {
                    continue;
                }
                for (i, p) in net.reaches[ri as usize].pts.iter().enumerate() {
                    let along = (p.x - s.x) * s.dx + (p.y - s.y) * s.dy;
                    let off = ((p.y - s.y) * s.dx - (p.x - s.x) * s.dy).abs();
                    if p.w < 25.0
                        && off < 0.06
                        && (0.35..s.len + 0.7).contains(&along)
                        && best.is_none_or(|b| along < b.0)
                    {
                        best = Some((along, ri as usize, i));
                    }
                }
            }
        }
    }
    let (along, ri, i) = best?;
    let pts = &net.reaches[ri].pts;
    let p = pts[i];
    let rest: f64 = pts[i..]
        .windows(2)
        .map(|w| hypot(w[1].x - w[0].x, w[1].y - w[0].y))
        .sum();
    let up = pts[i.saturating_sub(15)];
    let (ux, uy) = (up.x - p.x, up.y - p.y);
    let ul = hypot(ux, uy);
    if rest < 0.5 || ul < 0.1 || height(g, s.x, s.y) - p.z < 0.12 {
        return None;
    }
    let (ux, uy) = (ux / ul, uy / ul);
    // (many small lakes, a few that fill a valley)
    let most = 0.03 * h2(s.id, 1.0, 3860.0).powi(2);
    // the valley filled behind it, on the 100 m ground
    let gk = g.m / 1000.0;
    let half = 25usize;
    let (ci, cj) = ((p.x / gk) as usize, (p.y / gk) as usize);
    if ci < half || cj < half || ci + half >= g.n || cj + half >= g.n {
        return None;
    }
    let (i0, j0, nx) = (ci - half, cj - half, 2 * half + 1);
    // (the slide as it will lie; a lower lake or a wider slide where the water would run round)
    let mut it = Slide {
        len: along + 0.12,
        ..*s
    };
    let mut found = None;
    'tries: for wide in [1.0, 1.5] {
        for low in [1.0, 0.5, 0.0] {
            let level = p.z + 0.006 + most * low;
            it.wid = (s.wid.max(0.36) * wide).min(1.1 * it.len.max(0.36));
            it.dam = Some(level);
            if let Some(fill) = flood(&it, g, &pts[..i], (p.x, p.y), (ux, uy), (i0, j0, nx), sd) {
                found = Some((level, fill));
                break 'tries;
            }
        }
    }
    let (level, fill) = found?;
    // the rivers in the lake stand at its level, and the one leaving it runs down off the lobe
    let inside = |x: f64, y: f64| {
        let (a, b) = ((x / gk) as i64 - i0 as i64, (y / gk) as i64 - j0 as i64);
        a >= 0
            && b >= 0
            && a < nx as i64
            && b < nx as i64
            && fill[b as usize * nx + a as usize] != 0
    };
    for (q, r) in net.reaches.iter_mut().enumerate() {
        // (from the dam on, the river that leaves is dealt with below)
        let n = if q == ri { i } else { r.pts.len() };
        for w in &mut r.pts[..n] {
            if inside(w.x, w.y) {
                w.z = w.z.max(level);
            }
        }
    }
    // (down to its old bed within the lobe: past it the river would run on a bank above its own
    // valley; user, 22 Dec)
    let wid = it.wid;
    let end = (0.42 * wid).min(0.3);
    let rise = level - p.z;
    let mut a = 0.0;
    let pts = &mut net.reaches[ri].pts;
    for q in i..pts.len() {
        if q > i {
            a += hypot(pts[q].x - pts[q - 1].x, pts[q].y - pts[q - 1].y);
        }
        pts[q].z += rise * smoothc(end, 0.03, a);
    }
    for w in pts[..i].iter_mut().rev() {
        if inside(w.x, w.y) || w.z >= level {
            break;
        }
        w.z = level;
    }
    *s = it;
    Some(DamLake {
        level,
        i0,
        j0,
        nx,
        fill,
    })
}

/// The 100 m cells a landslide's lake fills, from the river above it (`up`) over all the ground
/// lower than the lake, the slide itself holding the water; none when it leaks past the slide
/// (`p` the river under it, `u` the way upstream) or fills too little or too much.
fn flood(
    s: &Slide,
    g: &Global,
    up: &[super::rivers::RPoint],
    p: (f64, f64),
    u: (f64, f64),
    (i0, j0, nx): (usize, usize, usize),
    sd: f64,
) -> Option<Vec<u8>> {
    let level = s.dam?;
    let gk = g.m / 1000.0;
    let mut fill = vec![0u8; nx * nx];
    let mut todo: Vec<usize> = Vec::new();
    for w in up.iter().rev() {
        let (a, b) = ((w.x / gk) as i64 - i0 as i64, (w.y / gk) as i64 - j0 as i64);
        if w.z >= level || a < 1 || b < 1 || a >= nx as i64 - 1 || b >= nx as i64 - 1 {
            break;
        }
        let k = b as usize * nx + a as usize;
        if fill[k] == 0 && ground(s, g, i0 + a as usize, j0 + b as usize, sd) < level {
            fill[k] = 1;
            todo.push(k);
        }
    }
    while let Some(k) = todo.pop() {
        for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
            let (a, b) = ((k % nx) as i64 + di, (k / nx) as i64 + dj);
            // (it runs out of the window: too big a lake for one landslide)
            if a < 0 || b < 0 || a >= nx as i64 || b >= nx as i64 {
                return None;
            }
            let (a, b) = (a as usize, b as usize);
            let q = b * nx + a;
            if fill[q] != 0 || ground(s, g, i0 + a, j0 + b, sd) >= level {
                continue;
            }
            let (x, y) = (((i0 + a) as f64 + 0.5) * gk, ((j0 + b) as f64 + 0.5) * gk);
            if (x - p.0) * u.0 + (y - p.1) * u.1 < -0.05 {
                return None;
            }
            fill[q] = 1;
            todo.push(q);
        }
    }
    (fill.iter().filter(|&&v| v != 0).count() >= 2).then_some(fill)
}

/// The ground of a 100 m cell with a landslide on it, km.
fn ground(s: &Slide, g: &Global, i: usize, j: usize, sd: f64) -> f64 {
    let gk = g.m / 1000.0;
    let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
    let e = f64::from(g.e[j * g.n + i]);
    s.at(x, y, sd).map_or(e, |(add, lo, _)| (e + add).max(lo))
}

/// Avalanche tracks (TRANSMISSION 480): from steep snowy ground at or above the tree line, down
/// the slope into the forest, until it eases off.
fn tracks(r: &mut Relics, g: &Global, cold: &super::cold::Cold, size: f64) {
    let s = r.sd + 3870.0;
    let l = 0.45;
    let m = (size / l).floor() as i64;
    let temp = |x: f64, y: f64| {
        field(g, &g.t, x, y) - 6.5 * (height(g, x, y) - field(g, &g.t_at, x, y)).max(0.0)
    };
    for q in 0..m * m {
        let (i, j) = ((q % m) as f64, (q / m) as f64);
        let (mut x, mut y) = ((i + h2(i, j, s)) * l, (j + h2(i, j, s + 1.0)) * l);
        if h2(i, j, s + 2.0) > 0.5 || x < 0.5 || y < 0.5 || x > size - 0.5 || y > size - 0.5 {
            continue;
        }
        let tl = super::climate::tree_line(field(g, &g.t, x, y));
        let t0 = temp(x, y);
        // (starting at the last trees or in the upper forest: higher up nothing shows)
        if !(tl - 0.6..tl + 2.2).contains(&t0) || field(g, &g.p_snow, x, y) < 400.0 {
            continue;
        }
        let (gx, gy) = grad(g, x, y, 0.1);
        if !(0.42..0.95).contains(&hypot(gx, gy)) {
            continue;
        }
        let e0 = height(g, x, y);
        let mut pts = vec![[x, y]];
        while pts.len() < 80 {
            let (gx, gy) = grad(g, x, y, 0.06);
            let sl = hypot(gx, gy);
            // (it runs out on the flat, at water or at the ice)
            if sl < 0.16 || water_near(g, x, y, 0.03) || cold.ice_dist(g, x, y) < 0.05 {
                break;
            }
            x -= 0.025 * gx / sl;
            y -= 0.025 * gy / sl;
            pts.push([x, y]);
        }
        if e0 - height(g, x, y) < 0.2 || temp(x, y) < tl + 1.5 {
            continue;
        }
        let half = 0.026 + 0.045 * h2(i, j, s + 3.0).powi(2);
        let b = pts.iter().fold([1e9, 1e9, -1e9, -1e9f64], |b, p| {
            [
                b[0].min(p[0]),
                b[1].min(p[1]),
                b[2].max(p[0]),
                b[3].max(p[1]),
            ]
        });
        let o = 3.0 * half;
        mark(
            &mut r.track_ix,
            r.nt,
            r.tracks.len(),
            [b[0] - o, b[1] - o, b[2] + o, b[3] + o],
        );
        r.tracks.push(Track { pts, half });
    }
}

impl Relics {
    /// The terraced rivers' points, km, for the listings.
    pub fn terraced(&self) -> impl Iterator<Item = (f64, f64, f64, f64)> + '_ {
        self.terr.iter().map(|t| (t[0], t[1], t[2], t[3]))
    }

    fn add_lake(&mut self, g: &Global, lake: DamLake) {
        let gk = g.m / 1000.0;
        let ny = lake.fill.len() / lake.nx;
        mark(
            &mut self.lake_ix,
            self.nt,
            self.lakes.len(),
            [
                (lake.i0 as f64 - 1.0) * gk,
                (lake.j0 as f64 - 1.0) * gk,
                ((lake.i0 + lake.nx) as f64 + 1.0) * gk,
                ((lake.j0 + ny) as f64 + 1.0) * gk,
            ],
        );
        self.lakes.push(lake);
    }

    fn near<'a>(&self, ix: &'a [Vec<u32>], x: f64, y: f64) -> &'a [u32] {
        if ix.is_empty() {
            return &[];
        }
        let c = |v: f64| (v.max(0.0) as usize).min(self.nt - 1);
        &ix[c(y) * self.nt + c(x)]
    }

    /// The distance to the sea on a coarse grid, for the raised beaches.
    fn sea_distance(&mut self, g: &Global, size: f64) {
        let n = (size / SEA_STEP).ceil() as usize + 1;
        let mut d = vec![99.0f32; n * n];
        let mut any = false;
        for j in 0..n {
            for i in 0..n {
                let (x, y) = (i as f64 * SEA_STEP, j as f64 * SEA_STEP);
                if g.sea[cell_of(g, x, y)] != 0 {
                    d[j * n + i] = 0.0;
                    any = true;
                }
            }
        }
        if !any {
            return;
        }
        let (a, b) = (SEA_STEP as f32, (SEA_STEP * 1.414) as f32);
        let mut relax = |i: usize, j: usize, s: i64| {
            let mut v = d[j * n + i];
            for (di, dj, c) in [(-s, 0, a), (0, -s, a), (-s, -s, b), (s, -s, b)] {
                let (p, q) = (i as i64 + di, j as i64 + dj);
                if p >= 0 && q >= 0 && p < n as i64 && q < n as i64 {
                    v = v.min(d[q as usize * n + p as usize] + c);
                }
            }
            d[j * n + i] = v;
        };
        for j in 0..n {
            for i in 0..n {
                relax(i, j, 1);
            }
        }
        for j in (0..n).rev() {
            for i in (0..n).rev() {
                relax(i, j, -1);
            }
        }
        (self.sea, self.ns) = (d, n);
    }

    /// The ground with its old river floors and raised beaches cut in: `e` km, `slope` the 100 m
    /// ground's; and whether it stands dry above its river.
    pub fn steps(&self, g: &Global, x: f64, y: f64, e: f64, slope: f64) -> (f64, bool) {
        let gentle = smoothc(0.16, 0.09, slope);
        if gentle <= 0.0 || self.nt == 0 {
            return (e, false);
        }
        let sd = self.sd;
        // (their edges wander a little)
        let wob = |u: f64| 0.3 * u * (fbm(x / 0.16, y / 0.16, sd + 3841.0, 3) - 0.5);
        // (the rivers' levels around, the nearest counting most: at a junction one level passes
        // into the other, no seam between them)
        let mut near: Vec<[f64; 5]> = Vec::new();
        let mut d = f64::MAX;
        for &q in self.near(&self.terr_ix, x, y) {
            let [ax, ay, az, aw, sa, bx, by, bz, bw, sb] = self.terr[q as usize];
            let (dx, dy) = (bx - ax, by - ay);
            let t =
                (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
            let w = aw + (bw - aw) * t;
            let di = hypot(x - ax - dx * t, y - ay - dy * t) - w / 2000.0;
            d = d.min(di);
            let kept = steps_k(ax + dx * t, ay + dy * t, sd);
            near.push([di, az + (bz - az) * t, w, sa + (sb - sa) * t, kept]);
        }
        if d < TERRACE_OUT {
            let r = 0.02 + 0.15 * d.max(0.0);
            let (mut z, mut w, mut sunk, mut kept, mut ww) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for q in &near {
                let k = (-(q[0] - d) / r).exp();
                (z, w, sunk) = (z + k * q[1], w + k * q[2], sunk + k * q[3]);
                (kept, ww) = (kept + k * q[4], ww + k);
            }
            let (z, w, sunk) = (z / ww, w / ww, sunk / ww);
            // the river cut down in two or three goes and swung from side to side in between:
            // each time it left a strip of its old floor, wide here, worn away there
            let u = sunk / 2.6;
            if u < SUNK_MIN / 2.6 {
                return (e, false);
            }
            let big = 0.7 + 0.6 * (w / 60.0).min(1.0);
            let far = |s: f64| fbm(x / 1.1, y / 1.1, sd + s, 3) + 0.15 * wob(1.0);
            let d1 = big * (0.05 + 0.33 * smoothc(0.35, 0.75, far(3842.0)));
            let d2 = big * (0.04 + 0.62 * smoothc(0.35, 0.75, far(3845.0)));
            let scarp = |at: f64| smoothc(at, at + 0.035, d);
            // (each old floor leans a little to the river)
            let cap = z
                + 0.0012
                + 0.003 * d.max(0.0)
                + u * scarp(d1).max(scarp(d2))
                + 1.6 * u * scarp(d1.max(d2));
            // (hills beside it stand: only the plain it sank in is cut)
            // (and the old floors fade out where the terraced stretch ends)
            let k = gentle
                * smoothc(0.0, 0.5, kept / ww)
                * smoothc(TERRACE_OUT, 0.7 * TERRACE_OUT, d)
                * smoothc(3.5 * u, 2.0 * u, e - cap);
            // (the old floors and the rim of the plain drain well)
            let new = e - k * (e - cap).max(0.0);
            return (new, k > 0.3 && d < 0.6 * TERRACE_OUT && new - z > 0.7 * u);
        }
        // raised beaches: the same steps above the sea, where the land rose once the ice left
        if self.sea.is_empty() || !(0.002..0.05).contains(&e) {
            return (e, false);
        }
        let ds = super::cover::lin(&self.sea, self.ns, x / SEA_STEP, y / SEA_STEP);
        let k = gentle
            * smoothc(BEACH_IN, 0.6 * BEACH_IN, ds)
            * smoothc(0.002, 0.004, e)
            * smoothc(9.0, 6.0, field(g, &g.t, x, y))
            * steps_k(x + 500.0, y, sd);
        if k <= 0.0 {
            return (e, false);
        }
        let u = (5.0 + 4.0 * h2(1.0, 2.0, sd + 3844.0)) / 1000.0;
        let new = e + k * (u * stair(((e + wob(u)) / u).max(0.0)) - e).clamp(-u, 1.5 * u);
        (new, false)
    }

    /// The landslides at a point: the height they moved, km, the lowest their dams stand, and
    /// their look (`SCAR`, `YOUNG` or 0).
    pub fn slide(&self, x: f64, y: f64) -> (f64, f64, u8) {
        let (mut add, mut lo, mut look) = (0.0, f64::MIN, 0);
        for &q in self.near(&self.slide_ix, x, y) {
            if let Some((a, l, k)) = self.slides[q as usize].at(x, y, self.sd) {
                add += a;
                lo = f64::max(lo, l);
                if k != 0 {
                    look = k;
                }
            }
        }
        (add, lo, look)
    }

    /// The level of a landslide's lake over a point, km.
    pub fn lake(&self, g: &Global, x: f64, y: f64) -> Option<f64> {
        let gk = g.m / 1000.0;
        for &q in self.near(&self.lake_ix, x, y) {
            let l = &self.lakes[q as usize];
            let ny = l.fill.len() / l.nx;
            // (its own 100 m cells and a little round them, smoothed: the 20 m ground draws the
            // shore, and where it does not, no square corner shows)
            let at = |a: i64, b: i64| {
                let inside = a >= 0 && b >= 0 && a < l.nx as i64 && b < ny as i64;
                f64::from(u8::from(
                    inside && l.fill[b as usize * l.nx + a as usize] != 0,
                ))
            };
            let (u, v) = (x / gk - 0.5 - l.i0 as f64, y / gk - 0.5 - l.j0 as f64);
            let (a, b) = (u.floor(), v.floor());
            let (fu, fv) = (u - a, v - b);
            let (a, b) = (a as i64, b as i64);
            let k = (at(a, b) * (1.0 - fu) + at(a + 1, b) * fu) * (1.0 - fv)
                + (at(a, b + 1) * (1.0 - fu) + at(a + 1, b + 1) * fu) * fv;
            let near = k > 0.01 + 0.1 * fbm_free(x / 0.12, y / 0.12, self.sd + 3865.0, 2);
            if near {
                return Some(l.level);
            }
        }
        None
    }

    /// An avalanche track at a point: `TRACK`, `DEPOSIT` at its end, or 0.
    pub fn track(&self, x: f64, y: f64) -> u8 {
        for &q in self.near(&self.track_ix, x, y) {
            let t = &self.tracks[q as usize];
            let (mut b, mut at) = (f64::MAX, 0);
            for (i, p) in t.pts.iter().enumerate() {
                let d = hypot(p[0] - x, p[1] - y);
                if d < b {
                    (b, at) = (d, i);
                }
            }
            let left = t.pts.len() - 1 - at;
            // (ragged sides; it widens where it runs out)
            let w = t.half
                * (0.55 + 0.9 * fbm(x / 0.09, y / 0.09, self.sd + 3879.0, 2))
                * if left < 5 { 1.7 } else { 1.0 };
            if b < w {
                return if left < 4 { DEPOSIT } else { TRACK };
            }
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The steps of a terrace never turn a slope round, and end on the ground as it was.
    #[test]
    fn steps_never_make_a_hollow() {
        let mut last = 0.0;
        for i in 1..1000 {
            let s = stair(f64::from(i) * 0.01);
            assert!(s >= last, "the ground falls at {i}");
            last = s;
        }
        assert_eq!(stair(4.0), 4.0);
    }

    /// Below a landslide's lake the river is back in its bed within 400 m: it never runs on a
    /// bank above its own valley (user, 22 Dec).
    #[test]
    fn a_dammed_river_comes_back_to_its_bed() {
        use crate::worldgen::{biomes, global, landforms, rivers, world};
        let mut seen = 0;
        for code in [
            "G8_S40_R3_T6_P1300_C1_W2_Acollision_D0.6_Y0.5",
            "G8_S40_R3_T10_P900_C1_W3_Acollision_D0.6_Y0.5",
            "G8_S60_R4_T8_P1100_C1_W6_Acollision_D0.6_Y0.5",
        ] {
            let ws = world::WorldSettings::parse(code).unwrap();
            let w = world::generate(&ws, &biomes::load_default().unwrap());
            let sd = ws.seed * 101.0;
            let g = global::build(&w, ws.size_km, sd, global::Fabric::Strike);
            let mut net = rivers::trace(&g, sd);
            let lf = landforms::place(&g, &mut net, sd);
            for s in lf.relics.slides.iter().filter(|s| s.dam.is_some()) {
                let foot = (s.x + s.dx * (s.len - 0.12), s.y + s.dy * (s.len - 0.12));
                for r in &net.reaches {
                    let Some(i) = r
                        .pts
                        .iter()
                        .position(|p| hypot(p.x - foot.0, p.y - foot.1) < 0.07)
                    else {
                        continue;
                    };
                    let mut a = 0.0;
                    for q in r.pts[i..].windows(2) {
                        a += hypot(q[1].x - q[0].x, q[1].y - q[0].y);
                        assert!(
                            q[1].z <= q[0].z + 1e-9,
                            "{code}: a river climbs at {a:.2} km"
                        );
                        if (0.4..1.5).contains(&a) {
                            // (above the ground on both its sides, 100 m off)
                            let l = hypot(q[1].x - q[0].x, q[1].y - q[0].y).max(1e-9);
                            let (nx, ny) =
                                (0.1 * (q[0].y - q[1].y) / l, 0.1 * (q[1].x - q[0].x) / l);
                            let side = |k: f64| height(&g, q[1].x + k * nx, q[1].y + k * ny);
                            let over = q[1].z - f64::max(side(1.0), side(-1.0));
                            assert!(
                                over < 0.003,
                                "{code}: {:.0} m over the ground {a:.2} km below the dam",
                                1000.0 * over
                            );
                            seen += 1;
                        }
                    }
                }
            }
            // the ground or the slide holds the lake all round: no shore cut off in the open
            for l in &lf.relics.lakes {
                for k in (0..l.fill.len()).filter(|&k| l.fill[k] != 0) {
                    for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                        let (a, b) = ((k % l.nx) as i64 + di, (k / l.nx) as i64 + dj);
                        if l.fill[b as usize * l.nx + a as usize] == 0 {
                            let (i, j) = (l.i0 + a as usize, l.j0 + b as usize);
                            let at = |v: usize| (v as f64 + 0.5) * g.m / 1000.0;
                            let (add, lo, _) = lf.relics.slide(at(i), at(j));
                            let e = (f64::from(g.e[j * g.n + i]) + add).max(lo);
                            assert!(e >= l.level - 1e-9, "{code}: a lake held by nothing");
                        }
                    }
                }
            }
            // no stream drops into a terraced river from a height at its last step
            let ends: Vec<_> = net.reaches.iter().map(|r| r.pts[0]).collect();
            for r in &net.reaches {
                let n = r.pts.len();
                let p = r.pts[n - 1];
                let main = ends.iter().find(|q| hypot(q.x - p.x, q.y - p.y) < 1e-6);
                if n > 2 && main.is_some_and(|q| sunk(&g, q, sd) > 0.005) {
                    let drop = r.pts[n - 2].z - p.z;
                    assert!(
                        drop < 0.004,
                        "{code}: a stream hangs {:.0} m up",
                        1000.0 * drop
                    );
                }
            }
        }
        assert!(seen > 0, "no dammed river to check");
    }

    /// A side stream follows a sunken river down near the junction only: held to a gentle slope,
    /// it was once cut into a slot hundreds of metres deep, up to its source (user, 23 Dec).
    #[test]
    fn side_streams_keep_their_beds() {
        use crate::worldgen::{biomes, global, landforms, rivers, world};
        let mut lowered = 0;
        for code in [
            "G8_S40_R3_T10_P900_C1_W3_Acollision_D0.6_Y0.5",
            "G8_S40_R3_T27_P2000_C1_W2_Astable_D0.6_Y0.5",
        ] {
            let ws = world::WorldSettings::parse(code).unwrap();
            let w = world::generate(&ws, &biomes::load_default().unwrap());
            let sd = ws.seed * 101.0;
            let g = global::build(&w, ws.size_km, sd, global::Fabric::Strike);
            let mut net = rivers::trace(&g, sd);
            let old: Vec<Vec<f64>> = net
                .reaches
                .iter()
                .map(|r| r.pts.iter().map(|p| p.z).collect())
                .collect();
            let lf = landforms::place(&g, &mut net, sd);
            for (r, o) in net.reaches.iter().zip(&old) {
                for (i, p) in r.pts.iter().enumerate() {
                    // (off canyon country; the last point stands at the level of the river it
                    // joins)
                    if i + 1 == r.pts.len()
                        || super::super::dry::canyon_depth(&lf.dry, &g, p.x, p.y) > 0.0
                    {
                        continue;
                    }
                    // a stream under 3 m has no gorge of its own; a wider one has a gorge as
                    // deep as it can cut (user, 23 Dec: a brook ran in a slot 250 m deep)
                    let own = if p.w < 3.0 {
                        0.0
                    } else {
                        super::super::rivers::GORGE_DEEP * 2.5 * p.w
                    };
                    let cut = o[i] - p.z;
                    assert!(
                        cut <= JOIN_MAX + own + 1e-9,
                        "{code}: a stream {:.0} m wide cut {:.0} m deep at {:.1}, {:.1}",
                        p.w,
                        1000.0 * cut,
                        p.x,
                        p.y
                    );
                    lowered += usize::from(cut > SUNK_MIN);
                }
            }
        }
        assert!(lowered > 20, "no side stream to check");
    }
}
