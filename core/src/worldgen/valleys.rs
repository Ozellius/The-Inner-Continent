//! Valley styles (M1 step 2c-3): the shape of the ground across a river, decided once per world
//! along every river line, and the small features of valley floors: oxbow lakes, braid threads
//! and alluvial fans.
//!
//! Design (detail sheet table): valley style from main river size, relief, temperature, rain
//! and river gradient: gorge, glacial trough, braided gravel floor, meanders with floodplain and
//! oxbows, plain valley floor; alluvial fans where steep side streams reach a flat floor.
//! Rules kept from the Atlas: oxbows only on the flat floor beside a river that runs all year,
//! clear of the river, streams, lakes and sea; braid side channels are lenses that leave and
//! rejoin the main channel tangentially and stay inside the bed; a fan forms where a stream
//! comes down a steep feeder onto much flatter ground, its apex up in the gully at the height of
//! the fan's top, nothing behind the apex, the feeder crossing it in a shallow channel.
//!
//! On the continent the style is not one per sheet: each river point has its own, from its
//! surroundings, held over about a kilometre so it changes slowly along the river.
//!
//! Water first: the river lines never move. Every style only cuts the ground down to a floor
//! just above the water, except gorge walls and fans, which raise it; the raise fades on every
//! side drainage line, and channels are cut after it (in `tile::cell`), so no water is blocked.

use super::global::{Global, cubic};
use super::js::{cos, farther, hypot, sin, smoothc};
use super::near::{Near, Reaching};
use super::noise::{fbm, h2};
use super::rivers::Network;
use super::v2;

pub const PLAIN: u8 = 0;
pub const GORGE: u8 = 1;
pub const TROUGH: u8 = 2;
pub const BRAIDED: u8 = 3;
pub const FLOODPLAIN: u8 = 4;
pub const NAMES: [&str; 5] = [
    "plain valley floor",
    "gorge",
    "glacial trough",
    "braided gravel floor",
    "floodplain",
];

/// The valley at one river point.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct VPoint {
    pub style: u8,
    /// How clearly the style holds there, 0 to 1.
    pub k: f32,
    /// Floor width beyond the channel on the left and right of the flow, km.
    pub fl: f32,
    pub fr: f32,
    /// Gorges: the rim height on the left and right, km, and the rim distance from the line.
    pub rl: f32,
    pub rr: f32,
    pub wv: f32,
}

/// An oxbow lake: a meander loop cut off beside the river (C6 review, user 12 Dec: no more
/// arcs of a circle), along the line `pts` (km, evenly spaced), its neck facing the river;
/// (x, y) and r bound it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Oxbow {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub pts: Vec<(f64, f64)>,
    /// Bays along the crescent: (x, y, radius), km. The old channel was scoured unevenly, so the
    /// lake's shore bulges here and there (C1/C6, 12 Dec, Proposed).
    pub lobes: Vec<(f64, f64, f64)>,
    /// How far the bays reach past the crescent's ring, km.
    pub ext: f64,
    /// Half-width of the water, km, and its level, km.
    pub hw: f64,
    pub level: f64,
    /// The drawn half-width, km: narrower than the river that left it (C1, Proposed), even
    /// where the cells keep a whole cell of water.
    pub dw: f64,
}

impl Oxbow {
    /// The point a share `u` (0 to 1) along the loop.
    pub fn point(&self, u: f64) -> (f64, f64) {
        let n = self.pts.len() - 1;
        let f = (u.clamp(0.0, 1.0) * n as f64).min(n as f64 - 1e-9);
        let i = f as usize;
        let t = f - i as f64;
        let (a, b) = (self.pts[i], self.pts[i + 1]);
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    }

    /// Distance from (x, y) to the loop's line, km, and the share along it of the nearest point.
    pub fn nearest(&self, x: f64, y: f64) -> (f64, f64) {
        let n = self.pts.len() - 1;
        let mut best = (f64::MAX, 0.0);
        for i in 0..n {
            let (a, b) = (self.pts[i], self.pts[i + 1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((x - a.0) * dx + (y - a.1) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = hypot(x - a.0 - dx * t, y - a.1 - dy * t);
            if d < best.0 {
                best = (d, (i as f64 + t) / n as f64);
            }
        }
        best
    }
}

/// An alluvial fan: a cone from its apex (x, y, z) opening along (dx, dy).
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Fan {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub dx: f64,
    pub dy: f64,
    pub r: f64,
    pub slope: f64,
    /// The feeder: its reach, which crosses the fan in a shallow channel.
    pub reach: u32,
}

/// A side channel of a braided bed: points (x, y, water level km), width m, runs part of the year.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Thread {
    pub pts: Vec<[f64; 3]>,
    pub w: f64,
    pub dry: bool,
}

/// An island in a big river (C11, Proposed): a long lens of land splitting the river into two
/// arms. Per point of its stretch of the river (`ri`, from `i0`): the lens's middle line
/// (x, y), the water level, the lens's half-width and each arm's width, km.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Island {
    /// The river points the arms replace: (reach, first, last index), one per reach crossed.
    pub spans: Vec<(usize, usize, usize)>,
    pub pts: Vec<[f64; 5]>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Valleys {
    /// Per reach, one point per river point; empty where the whole reach is a plain valley.
    pub at: Vec<Vec<VPoint>>,
    pub oxbows: Vec<Oxbow>,
    pub fans: Vec<Fan>,
    pub threads: Vec<Thread>,
    pub islands: Vec<Island>,
    /// Per reach, the valley's own line: the river's course without its bends, and how far the
    /// bends swing from it around there, km. The walls follow it, not each bend.
    axis: Vec<Vec<(f64, f64, f64)>>,
    /// The world seed (gorge wall noise).
    sd: f64,
    nt: usize,
    rindex: Vec<Vec<u32>>,
    oindex: Vec<Vec<u32>>,
    findex: Vec<Vec<u32>>,
    tindex: Vec<Vec<u32>>,
    iindex: Vec<Vec<u32>>,
    /// The stretches whose shapes reach each place, kept in memory only.
    #[serde(skip)]
    near: Near,
}

/// What the valleys give one cell.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VAt {
    /// The height after the valley shapes, km, and the bounds that set it: the ground is
    /// raised to `lo` (gorge sides, fans) and cut down to `hi` (floors and walls).
    pub e: f64,
    pub lo: f64,
    pub hi: f64,
    /// How much of a valley floor the cell is, 0 to 1 (the ground texture calms there).
    pub flat: f64,
    /// In a gorge, 0 to 1: the river banks there are as steep as the walls.
    pub gorge: f64,
    /// On a braided gravel bed.
    pub bed: bool,
    /// On an alluvial fan (raised by more than half a metre).
    pub fan: bool,
    /// The fan's feeder and the fan surface there: the feeder's water follows the fan.
    pub feeder: Option<(u32, f64)>,
    /// In an oxbow lake: its level.
    pub oxbow: Option<f64>,
    /// In a braid thread: (water level km, width m, runs part of the year).
    pub thread: Option<(f64, f64, bool)>,
    /// By a river island: (water level km, on the island itself rather than in an arm).
    pub isle: Option<(f64, bool)>,
    /// Beside an island's arm, within 100 m of its outer edge: (water level km, distance from
    /// the edge km, the arm's width m). The ground there is cut down to a bank.
    pub isle_bank: Option<(f64, f64, f64)>,
}

impl Valleys {
    pub fn none(nt: usize) -> Valleys {
        Valleys {
            at: Vec::new(),
            oxbows: Vec::new(),
            fans: Vec::new(),
            threads: Vec::new(),
            islands: Vec::new(),
            axis: Vec::new(),
            sd: 0.0,
            nt,
            rindex: vec![Vec::new(); nt * nt],
            oindex: vec![Vec::new(); nt * nt],
            findex: vec![Vec::new(); nt * nt],
            tindex: vec![Vec::new(); nt * nt],
            iindex: vec![Vec::new(); nt * nt],
            near: Near::default(),
        }
    }

    fn tile(&self, x: f64, y: f64) -> usize {
        let ti = (x.max(0.0) as usize).min(self.nt - 1);
        let tj = (y.max(0.0) as usize).min(self.nt - 1);
        tj * self.nt + ti
    }

    /// Lists item q in every tile its box [x0, y0, x1, y1] touches.
    fn mark(index: &mut [Vec<u32>], nt: usize, q: u32, b: [f64; 4]) {
        let c = |v: f64| (v.max(0.0) as usize).min(nt - 1);
        for tj in c(b[1])..=c(b[3]) {
            for ti in c(b[0])..=c(b[2]) {
                let l = &mut index[tj * nt + ti];
                if l.last() != Some(&q) {
                    l.push(q);
                }
            }
        }
    }

    /// Length of river (km) in each style, for the command line and tests.
    pub fn lengths(&self) -> [f64; 5] {
        let mut l = [0.0; 5];
        for r in &self.at {
            for p in r {
                if p.k > 0.5 {
                    l[p.style as usize] += 0.02;
                }
            }
        }
        l
    }

    /// The style at a point of a reach (plain where the reach has none).
    pub fn style(&self, ri: usize, i: usize) -> VPoint {
        self.at
            .get(ri)
            .and_then(|r| r.get(i))
            .copied()
            .unwrap_or_default()
    }
}

/// How deep a gorge would like its river below the ground, km (Atlas ~3406: (0.6 + 0.4 k) ×
/// clamp(0.6 × relief, 180, 450) m), where the valley style is a gorge of strength k; 0
/// elsewhere. `Network::incise` bounds it by the river's fall below the gorge.
pub fn gorge_depth(v: &Valleys, g: &Global, ri: usize, i: usize, q: &super::rivers::RPoint) -> f64 {
    let o = v.style(ri, i);
    if o.style != GORGE || o.k <= 0.0 {
        return 0.0;
    }
    let k = f64::from(o.k);
    let rel = 1000.0 * field(g, &g.relief, q.x, q.y);
    k * (0.6 + 0.4 * k) * (0.6 * rel).clamp(180.0, 450.0) / 1000.0
}

/// Where rivers cut deeper gorges than their size gives, 0 to 1: a few places a world (v8,
/// Proposed; true gorges are to stay as rare sights).
pub fn gorge_rare(v: &Valleys, x: f64, y: f64) -> f64 {
    smoothc(0.52, 0.6, fbm(x / 9.0, y / 9.0, v.sd + 3869.0, 2))
}

/// Bilinear read of a 100 m field at a point in km.
fn field(g: &Global, v: &[f32], x: f64, y: f64) -> f64 {
    let n = g.n;
    let gk = g.m / 1000.0;
    let fx = (x / gk - 0.5).clamp(0.0, n as f64 - 1.0);
    let fy = (y / gk - 0.5).clamp(0.0, n as f64 - 1.0);
    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
    let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
    let a = f64::from(v[y0 * n + x0]) * (1.0 - tx) + f64::from(v[y0 * n + x1]) * tx;
    let b = f64::from(v[y1 * n + x0]) * (1.0 - tx) + f64::from(v[y1 * n + x1]) * tx;
    a * (1.0 - ty) + b * ty
}

fn height(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    cubic(&g.e, g.n, x / gk - 0.5, y / gk - 0.5)
}

fn slope100(g: &Global, x: f64, y: f64) -> f64 {
    let h = 0.15;
    let sx = (height(g, x + h, y) - height(g, x - h, y)) / (2.0 * h);
    let sy = (height(g, x, y + h) - height(g, x, y - h)) / (2.0 * h);
    hypot(sx, sy)
}

fn cell_of(g: &Global, x: f64, y: f64) -> usize {
    let gk = g.m / 1000.0;
    let i = ((x / gk).max(0.0) as usize).min(g.n - 1);
    let j = ((y / gk).max(0.0) as usize).min(g.n - 1);
    j * g.n + i
}

fn water_near(g: &Global, x: f64, y: f64, r: f64) -> bool {
    [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)]
        .iter()
        .any(|&(dx, dy)| {
            let k = cell_of(g, x + dx, y + dy);
            g.sea[k] != 0 || g.lake[k] != 0
        })
}

/// Box average along a line, over ±r points.
fn smooth_along(v: &[f64], r: usize) -> Vec<f64> {
    let n = v.len();
    let mut pre = vec![0.0; n + 1];
    for i in 0..n {
        pre[i + 1] = pre[i] + v[i];
    }
    (0..n)
        .map(|i| {
            let (a, b) = (i.saturating_sub(r), (i + r + 1).min(n));
            (pre[b] - pre[a]) / (b - a) as f64
        })
        .collect()
}

/// Unit normal to the left of the flow at point i.
fn normal(p: &[super::rivers::RPoint], i: usize) -> (f64, f64) {
    let (a, b) = (p[i.saturating_sub(2)], p[(i + 2).min(p.len() - 1)]);
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l = hypot(dx, dy).max(1e-9);
    (-dy / l, dx / l)
}

/// How much a river point (width m, gradient) suits a braided gravel floor, 0 to 1: a big river
/// on a steady gradient in an open valley, fed by cold or ice, or in dry country. Also read by
/// the river tracing, which switches the wander off on braided beds (design: braided rivers).
pub fn braid_score(g: &Global, x: f64, y: f64, w: f64, grad: f64) -> f64 {
    let feed = smoothc(5.0, 1.0, field(g, &g.t, x, y))
        .max(smoothc(0.1, 0.3, field(g, &g.ice, x, y)))
        .max(smoothc(500.0, 300.0, field(g, &g.p_eff, x, y)));
    smoothc(6.0, 15.0, w)
        * smoothc(0.0015, 0.004, grad)
        * smoothc(0.03, 0.012, grad)
        * feed
        * smoothc(0.06, 0.02, slope100(g, x, y))
}

/// Decides the valleys of a world (`sd`: the world's stream base). `open`: where a river that
/// lies well below its ground opens a valley of its own (v8, on the lowered rivers only).
pub fn build(
    g: &Global,
    net: &Network,
    cold: &super::cold::Cold,
    sd: f64,
    open: Option<&dyn Fn(f64, f64) -> bool>,
) -> Valleys {
    let nt = net.nt;
    let mut v = Valleys::none(nt);
    v.sd = sd;
    v.at = vec![Vec::new(); net.reaches.len()];
    for (ri, r) in net.reaches.iter().enumerate() {
        let p = &r.pts;
        let n = p.len();
        if n < 6 || p.iter().all(|q| q.w < 3.0) {
            continue;
        }
        let rs = sd + 960.0 + ri as f64 * 0.37;
        let mut s_at = vec![0.0; n];
        for i in 1..n {
            s_at[i] = s_at[i - 1] + hypot(p[i].x - p[i - 1].x, p[i].y - p[i - 1].y);
        }
        // raw scores per point: gorge, trough, braided, floodplain
        let mut sc = vec![vec![0.0; n]; 4];
        for i in 0..n {
            let q = p[i];
            let (a, b) = (i.saturating_sub(10), (i + 10).min(n - 1));
            let grad = (p[a].z - p[b].z) / (s_at[b] - s_at[a]).max(0.02);
            let relief = field(g, &g.relief, q.x, q.y);
            let ice = field(g, &g.ice, q.x, q.y);
            let open = smoothc(0.06, 0.02, slope100(g, q.x, q.y));
            let rock = match g.lith[cell_of(g, q.x, q.y)] {
                v2::LIMESTONE => 1.0,
                v2::SOFT => 0.8,
                v2::VOLCANIC => 0.9,
                // (crystalline rock holds gorges too, less often: A3, 11 Dec, Proposed; at
                // 0.5 almost no river of a crystalline massif ever had one)
                _ => 0.75,
            };
            // gorges come in stretches along a river, not everywhere the ground allows
            let patch = smoothc(0.3, 0.45, fbm(s_at[i] / 2.5, rs, 3.0, 2));
            // troughs: the main valleys the old glaciers filled, not every side stream
            let trough = smoothc(0.35, 0.6, ice)
                * smoothc(0.4, 0.8, relief)
                * smoothc(5.0, 10.0, q.w)
                * smoothc(0.1, 0.05, grad);
            let gorge = smoothc(0.3, 0.6, relief)
                * smoothc(0.005, 0.015, grad)
                // (a torrent tumbling down a slope cuts a V, not a floor between walls)
                * smoothc(0.12, 0.07, grad)
                * smoothc(3.0, 6.0, q.w)
                * rock
                * patch
                * (1.0 - trough);
            let braided = braid_score(g, q.x, q.y, q.w, grad) * (1.0 - trough);
            // floodplain: a river that runs all year on a gentle gradient in an open valley
            let flood = smoothc(6.0, 12.0, q.w)
                * smoothc(0.004, 0.0015, grad)
                * smoothc(0.6, 1.0, q.f)
                * open
                * (1.0 - braided);
            let dry_land = if water_near(g, q.x, q.y, 0.04) {
                0.0
            } else {
                1.0
            };
            // under today's glaciers no river shapes the valley; in the last cold age's troughs
            // there is no gorge
            let (under_ice, old_trough) = cold.ice_at(g, q.x, q.y);
            let dry_land = if under_ice { 0.0 } else { dry_land };
            let gorge = gorge * (1.0 - old_trough);
            let (gorge, trough, braided, flood) = (
                gorge * dry_land,
                trough * dry_land,
                braided * dry_land,
                flood * dry_land,
            );
            sc[0][i] = gorge;
            sc[1][i] = trough;
            sc[2][i] = braided;
            sc[3][i] = flood;
        }
        let sc: Vec<Vec<f64>> = sc.iter().map(|s| smooth_along(s, 25)).collect();
        let mut out = vec![VPoint::default(); n];
        let mut any = false;
        for i in 0..n {
            let (mut best, mut bs) = (PLAIN, 0.3);
            for (j, s) in sc.iter().enumerate() {
                if s[i] > bs {
                    (best, bs) = (j as u8 + 1, s[i]);
                }
            }
            if best != PLAIN {
                out[i].style = best;
                out[i].k = smoothc(0.3, 0.6, bs) as f32;
                any = true;
            }
        }
        if !any {
            continue;
        }
        // floor widths: as far as the 100 m ground stays near the water
        // gorges come in three kinds (user, 6 Dec: all must exist): slots with a floor of 6 to
        // 20 m, medium gorges of 30 to 80 m, and wide gorges with a walkable floor of 100 to
        // 250 m beyond the channel on each side (the Atlas gorge: a corridor cut 180 m and more
        // into a plateau, its river winding on a meadow floor). A slot keeps a rim restored up to
        // the brink; the others are cut into the ground as it stands.
        let kind = h2(ri as f64, rs, 7.0);
        let slot = kind < 0.35;
        let (g0, g1) = if slot {
            (0.006, 0.02)
        } else if kind < 0.7 {
            (0.03, 0.08)
        } else {
            (0.1, 0.25)
        };
        let gw = g0 + (g1 - g0) * h2(ri as f64, rs, 5.0);
        let gw_at = |i: usize| {
            if slot {
                gw
            } else {
                // the floor widens and narrows along the gorge
                gw * (0.6 + 0.8 * fbm(s_at[i] / 1.2, rs, 8.0, 2))
            }
        };
        let wv0 = 0.08 + 0.12 * h2(ri as f64, rs, 6.0);
        let (mut fl, mut fr) = (vec![0.0; n], vec![0.0; n]);
        for i in 0..n {
            let q = p[i];
            let hw = q.w / 2000.0;
            let (lim, max) = match out[i].style {
                FLOODPLAIN => (0.006, (0.1 + 10.0 * q.w / 1000.0).min(0.6)),
                BRAIDED => (0.004, (0.05 + 6.0 * q.w / 1000.0).min(0.5)),
                TROUGH => (0.03, 0.35),
                _ => continue,
            };
            let (nx, ny) = normal(p, i);
            for (side, f) in [(1.0, &mut fl), (-1.0, &mut fr)] {
                let mut d = hw + 0.02;
                while d < hw + max
                    && height(g, q.x + nx * side * d, q.y + ny * side * d) - q.z < lim
                {
                    d += 0.02;
                }
                f[i] = d - 0.02 - hw;
            }
        }
        // (an old glacier's floor is straight-sided: it does not narrow at each bend)
        let wide = if out.iter().any(|o| o.style == TROUGH) {
            40
        } else {
            10
        };
        let (fl, fr) = (smooth_along(&fl, wide), smooth_along(&fr, wide));
        // gorge rims: the ground's height over the water at the rim distance (a slot's), or just
        // beyond the floor's edge (a cut gorge's wall top), smoothed along the river
        let wv_at = |i: usize| {
            if slot {
                p[i].w / 2000.0 + gw + wv0
            } else {
                p[i].w / 2000.0 + gw_at(i) + 0.04
            }
        };
        let (mut rl, mut rr) = (vec![0.0; n], vec![0.0; n]);
        for i in 0..n {
            let q = p[i];
            let (nx, ny) = normal(p, i);
            let wv = wv_at(i);
            rl[i] = height(g, q.x + nx * wv, q.y + ny * wv) - q.z;
            rr[i] = height(g, q.x - nx * wv, q.y - ny * wv) - q.z;
        }
        let (rl, rr) = (smooth_along(&rl, 15), smooth_along(&rr, 15));
        for i in 0..n {
            let q = p[i];
            let o = &mut out[i];
            match o.style {
                GORGE => {
                    o.fl = gw_at(i) as f32;
                    o.fr = gw_at(i) as f32;
                    // the rim distance where a slot's plateau is restored; none for a cut gorge
                    o.wv = if slot && g.version < 8 {
                        wv_at(i) as f32
                    } else {
                        0.0
                    };
                    o.rl = (q.z + rl[i]) as f32;
                    o.rr = (q.z + rr[i]) as f32;
                    // no gorge where the rims stand less than 8 m over the water (user, 12 Dec:
                    // was 15 m, which left a few km of gorge per world)
                    let wall = f64::from(o.rl.min(o.rr)) - q.z;
                    o.k *= smoothc(0.008, 0.02, wall) as f32;
                }
                TROUGH => {
                    o.fl = fl[i].max(0.06) as f32;
                    o.fr = fr[i].max(0.06) as f32;
                    // (kept in `rl`: how far it is a real glacier trough, between high sides
                    // both ways; elsewhere the valley is a worn, open V)
                    let (nx, ny) = normal(p, i);
                    let up = |d: f64| height(g, q.x + nx * d, q.y + ny * d) - q.z;
                    let rise = up(0.8).min(up(-0.8)).max(up(1.2).min(up(-1.2)));
                    o.rl = smoothc(0.12, 0.3, rise) as f32;
                }
                _ => {
                    o.fl = fl[i] as f32;
                    o.fr = fr[i] as f32;
                    // no floor to speak of: a plain valley
                    o.k *= smoothc(0.01, 0.03, fl[i].max(fr[i])) as f32;
                }
            }
        }
        v.at[ri] = out;
    }

    // a style fades in and out over 800 m at the ends of its reach, unless the reach upstream
    // (or downstream) carries it on
    {
        let key = |p: &super::rivers::RPoint| (p.x.to_bits(), p.y.to_bits());
        let mut starts = std::collections::HashMap::new();
        let mut ends: std::collections::HashMap<(u64, u64), Vec<usize>> =
            std::collections::HashMap::new();
        for (ri, r) in net.reaches.iter().enumerate() {
            starts.insert(key(&r.pts[0]), ri);
            ends.entry(key(&r.pts[r.pts.len() - 1]))
                .or_default()
                .push(ri);
        }
        let style_at = |ri: usize, first: bool| {
            let vp = &v.at[ri];
            let o = if first { vp.first() } else { vp.last() };
            o.filter(|o| o.k > 0.5).map(|o| o.style)
        };
        let mut ramps = Vec::new();
        for (ri, r) in net.reaches.iter().enumerate() {
            if v.at[ri].is_empty() {
                continue;
            }
            let p = &r.pts;
            let (s0, s1) = (v.at[ri][0].style, v.at[ri][p.len() - 1].style);
            let up = ends
                .get(&key(&p[0]))
                .is_some_and(|l| l.iter().any(|&u| style_at(u, false) == Some(s0)));
            let down = starts
                .get(&key(&p[p.len() - 1]))
                .is_some_and(|&d| style_at(d, true) == Some(s1));
            ramps.push((ri, up, down));
        }
        for (ri, up, down) in ramps {
            let n = v.at[ri].len();
            for (i, o) in v.at[ri].iter_mut().enumerate() {
                let mut f = 1.0;
                if !up {
                    f *= smoothc(0.0, 40.0, i as f64);
                }
                if !down {
                    f *= smoothc(0.0, 40.0, (n - 1 - i) as f64);
                }
                o.k *= f as f32;
            }
        }
    }

    // from v8 every river that lies well below its ground, in a gorge or not, runs in one kind of
    // deep valley, the same all along (shaped in `at`): with the gorges' own strength, floor and
    // rims, its sides changed from one point of the river to the next, two even bands of cliff
    // here, blunt round ends and grooves there (user, 23 Dec)
    if let Some(open) = open.filter(|_| g.version >= 8) {
        for (ri, r) in net.reaches.iter().enumerate() {
            for (i, q) in r.pts.iter().enumerate() {
                let o = v.style(ri, i);
                let plain = o.style == PLAIN || o.k <= 0.0 || o.style == GORGE;
                if !plain
                    || height(g, q.x, q.y) - q.z < OPEN_MIN
                    || cold.ice_at(g, q.x, q.y).0
                    || water_near(g, q.x, q.y, 0.04)
                    || !open(q.x, q.y)
                {
                    if o.style == GORGE {
                        v.at[ri][i] = VPoint::default();
                    }
                    continue;
                }
                if v.at[ri].is_empty() {
                    v.at[ri] = vec![VPoint::default(); r.pts.len()];
                }
                v.at[ri][i] = VPoint {
                    style: GORGE,
                    k: 1.0,
                    ..VPoint::default()
                };
            }
        }
    }

    // a gravel bed widens and narrows over 600 m where its braided stretch begins and ends
    // within a reach, instead of ending in a round cap (user, 12 Dec; Proposed)
    for vp in v.at.iter_mut() {
        let n = vp.len();
        let braided = |o: &VPoint| o.style == BRAIDED && o.k > 0.5;
        let mut i0 = 0;
        while i0 < n {
            if !braided(&vp[i0]) {
                i0 += 1;
                continue;
            }
            let mut i1 = i0;
            while i1 + 1 < n && braided(&vp[i1 + 1]) {
                i1 += 1;
            }
            let (open0, open1) = (i0 > 0, i1 + 1 < n);
            for (j, o) in vp[i0..=i1].iter_mut().enumerate() {
                let mut f = 1.0;
                if open0 {
                    f *= smoothc(0.0, 30.0, j as f64);
                }
                if open1 {
                    f *= smoothc(0.0, 30.0, (i1 - i0 - j) as f64);
                }
                let f = (0.1 + 0.9 * f) as f32;
                o.fl *= f;
                o.fr *= f;
            }
            i0 = i1 + 1;
        }
    }

    // oxbow lakes, on floodplains: old loops cut off beside the river
    for (ri, r) in net.reaches.iter().enumerate() {
        let vp = &v.at[ri];
        if vp.is_empty() {
            continue;
        }
        let p = &r.pts;
        let mut i = 10;
        while i + 10 < p.len() {
            let q = p[i];
            let lam = (11.0 * q.w / 1000.0).max(0.15);
            let step = ((lam / 0.02) as usize).max(8);
            let o = vp[i];
            let hh = |s: f64| h2(ri as f64 * 7.0 + i as f64, sd, 970.0 + s);
            // none among rainforest domes, where rivers do not meander (user, 7 Dec)
            if o.style == FLOODPLAIN
                && o.k > 0.7
                && q.f >= 1.0
                && hh(0.0) < 0.7
                && super::tropical::k(g, q.x, q.y) < 0.15
            {
                let side = if hh(1.0) < 0.5 { 1.0 } else { -1.0 };
                let room = f64::from(if side > 0.0 { o.fl } else { o.fr });
                let hw = q.w / 2000.0;
                // never narrower than a cell, so the crescent holds together at 20 m
                let ow = (0.4 * q.w / 1000.0).clamp(0.0145, 0.03);
                // (from a tight ring to a wide, loose loop: C1, Proposed)
                let rr = ((0.14 + 0.36 * hh(2.0).powi(2)) * lam).clamp(0.03, 0.28);
                let (nx, ny) = normal(p, i);
                // the crescent, from a third of a ring to a near-closed one
                let a0 = 6.2832 * hh(3.0);
                let span = 2.0 + 3.0 * hh(4.0).powf(0.8);
                let off = hw + 0.03 + ow + rr;
                let depth = 2.0 * rr;
                let (cx0, cy0) = (q.x + nx * side * off, q.y + ny * side * off);
                let pts: Vec<(f64, f64)> = (0..=32)
                    .map(|k| {
                        let ang = a0 + span * k as f64 / 32.0;
                        (cx0 + rr * cos(ang), cy0 + rr * sin(ang))
                    })
                    .collect();
                let off = hw + 0.03 + ow;
                if off + depth + ow <= 0.9 * room {
                    let mut ox = Oxbow {
                        x: cx0,
                        y: cy0,
                        r: rr,
                        pts,
                        lobes: Vec::new(),
                        ext: 0.0,
                        hw: ow,
                        level: q.z + 0.0008,
                        dw: ((0.6 + 0.2 * h2(ri as f64 * 7.0 + i as f64, sd, 1990.0)) * hw)
                            .max(0.007)
                            .min(0.9 * hw),
                    };
                    let fits = |x: f64, y: f64, w: f64| {
                        !water_near(g, x, y, 0.03 + w - ow)
                            && super::landforms::stream_distance(net, x, y, 0.2) > 0.03 + w
                            && height(g, x, y) - q.z < 0.005
                    };
                    let clear = (0..24).all(|a| {
                        let (x, y) = ox.point(a as f64 / 23.0);
                        fits(x, y, ow)
                    }) && v
                        .oxbows
                        .iter()
                        .all(|b| hypot(b.x - cx0, b.y - cy0) > b.r + rr + b.hw + ow + 0.05);
                    if clear {
                        // two to six bays, each on one side of the crescent, from a slight
                        // swell to a round bay three times the channel's width: the old channel
                        // was scoured unevenly, so the lake's shore bulges (C1/C6, 12 Dec,
                        // Proposed); a bay with no room is left out
                        let nl = 2 + (5.0 * hh(9.0)) as usize;
                        for k in 0..nl {
                            let hk = |s: f64| hh(10.0 + 3.0 * k as f64 + s);
                            let ang = a0 + span * (0.1 + 0.8 * hk(0.0));
                            let lr = (1.0 + 2.2 * hk(1.0).powi(2)) * ow.max(0.016);
                            let sgn = if hk(2.0) < 0.5 { -1.0 } else { 1.0 };
                            let rad = rr + sgn * (0.6 * lr).min(0.8 * rr);
                            let (lx, ly) = (cx0 + rad * cos(ang), cy0 + rad * sin(ang));
                            if fits(lx, ly, lr) {
                                ox.lobes.push((lx, ly, lr));
                                ox.ext = ox.ext.max(rad + lr - rr);
                            }
                        }
                        v.oxbows.push(ox);
                    }
                }
            }
            i += step;
        }
    }

    // braid threads (C10, Proposed): along each braided stretch, two to six threads weave
    // across the whole gravel bed, following the bed's own line, not the main channel's
    // kinks; they cross one another (where they meet and part again) and the main channel,
    // and leave it and rejoin it at both ends of the stretch
    for (ri, r) in net.reaches.iter().enumerate() {
        let vp = &v.at[ri];
        if vp.is_empty() {
            continue;
        }
        let p = &r.pts;
        let n = p.len();
        let braided = |i: usize| vp[i].style == BRAIDED && vp[i].k >= 0.3;
        let mut i0 = 0;
        while i0 < n {
            if !braided(i0) {
                i0 += 1;
                continue;
            }
            // (a gap under 300 m does not break the stretch)
            let mut i1 = i0;
            loop {
                while i1 + 1 < n && braided(i1 + 1) {
                    i1 += 1;
                }
                match (i1 + 2..(i1 + 16).min(n)).find(|&j| braided(j)) {
                    Some(j) => i1 = j,
                    None => break,
                }
            }
            let run = i1 - i0;
            let (a0, a1) = (i0, i1);
            i0 = i1 + 1;
            if run < 25 {
                continue;
            }
            // the bed's own line, the course averaged over 500 m each way
            let axis: Vec<(f64, f64)> = (a0..=a1)
                .map(|i| {
                    let w = 25.min(i - a0).min(a1 - i).max(1);
                    let (lo, hi) = (i.saturating_sub(w), (i + w).min(n - 1));
                    let (mut sx, mut sy) = (0.0, 0.0);
                    for q in &p[lo..=hi] {
                        sx += q.x;
                        sy += q.y;
                    }
                    let m = (hi - lo + 1) as f64;
                    (sx / m, sy / m)
                })
                .collect();
            let m = axis.len();
            let anorm = |j: usize| {
                let (a, b) = (axis[j.saturating_sub(3)], axis[(j + 3).min(m - 1)]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let l = hypot(dx, dy).max(1e-9);
                (-dy / l, dx / l)
            };
            // the bed across the line: from its right edge to its left one, km from the line;
            // the main channel's own place on it
            let mut lim = Vec::with_capacity(m);
            for j in 0..m {
                let q = p[a0 + j];
                let (nx, ny) = anorm(j);
                let c = (q.x - axis[j].0) * nx + (q.y - axis[j].1) * ny;
                let hw = q.w / 2000.0;
                let o = vp[a0 + j];
                lim.push((
                    c - hw - 0.75 * f64::from(o.fr),
                    c + hw + 0.75 * f64::from(o.fl),
                    c,
                ));
            }
            let mut widths: Vec<f64> = lim.iter().map(|l| l.1 - l.0).collect();
            widths.sort_by(f64::total_cmp);
            let bed = widths[m / 2];
            let hr = |s: f64| h2(ri as f64 * 3.0 + a0 as f64, sd, 1992.0 + s);
            let k_n = ((bed / 0.08).round() as usize).clamp(2, 6);
            let tw0 = (0.35 * p[a0 + m / 2].w).clamp(4.0, 25.0);
            let mut s_run = 0.0;
            let mut s_at = vec![0.0; m];
            for j in 1..m {
                s_run += hypot(axis[j].0 - axis[j - 1].0, axis[j].1 - axis[j - 1].1);
                s_at[j] = s_run;
            }
            for k in 0..k_n {
                let kk = k as f64;
                // (each thread keeps to its own lane of the bed, and wanders out of it on its
                // own length, one and a half to three bed widths, across its neighbours')
                let lam = bed.max(0.05) * (1.5 + 1.5 * hr(10.0 + kk));
                let lane = (kk + 0.5) / k_n as f64;
                let mut pts = Vec::with_capacity(m);
                for j in 0..m {
                    let s = s_at[j];
                    let t = (lane + 2.4 * (fbm(s / lam, kk * 7.3, sd + 1993.0, 2) - 0.5))
                        .clamp(0.04, 0.96);
                    let (lo, hi, c) = lim[j];
                    // leaves the main channel and rejoins it at each end, over 300 m or a
                    // sixth of the stretch
                    let e = smoothc(0.0, (s_run / 6.0).min(0.3), s.min(s_run - s));
                    let off = c + (lo + t * (hi - lo) - c) * e;
                    let (nx, ny) = anorm(j);
                    pts.push([axis[j].0 + nx * off, axis[j].1 + ny * off, p[a0 + j].z]);
                }
                let w = tw0 * (0.45 + 0.55 * hr(20.0 + kk));
                v.threads.push(Thread {
                    pts,
                    w,
                    // (one thread in four runs only part of the year)
                    dry: p[a0].f < 1.0 || hr(30.0 + kk) < 0.25,
                });
            }
        }
    }

    // islands in big rivers (C11, Proposed): on open floors, a long lens of land, forested or
    // swampy as the ground around, splits the river into two arms; the bigger the river, the
    // more often and the longer
    // (along a river's whole course, past side streams under half its width: a reach ends at
    // every junction, and a jungle river has one every kilometre or so)
    let key = |p: &super::rivers::RPoint| (p.x.to_bits(), p.y.to_bits());
    let mut starts: std::collections::HashMap<(u64, u64), Vec<usize>> =
        std::collections::HashMap::new();
    let mut ends: std::collections::HashMap<(u64, u64), Vec<usize>> =
        std::collections::HashMap::new();
    for (ri, r) in net.reaches.iter().enumerate() {
        starts.entry(key(&r.pts[0])).or_default().push(ri);
        ends.entry(key(&r.pts[r.pts.len() - 1]))
            .or_default()
            .push(ri);
    }
    let last_w = |ri: usize| net.reaches[ri].pts[net.reaches[ri].pts.len() - 1].w;
    // each reach carries on the reach that starts at its end if it is the widest coming there
    let mut next: Vec<Option<usize>> = vec![None; net.reaches.len()];
    let mut has_prev = vec![false; net.reaches.len()];
    for (ri, r) in net.reaches.iter().enumerate() {
        let e = key(&r.pts[r.pts.len() - 1]);
        let main = ends[&e]
            .iter()
            .copied()
            .max_by(|&a, &b| last_w(a).total_cmp(&last_w(b)).then(b.cmp(&a)));
        if main != Some(ri) {
            continue;
        }
        if let Some(&d) = starts.get(&e).and_then(|v| v.first())
            && d != ri
            && !has_prev[d]
        {
            next[ri] = Some(d);
            has_prev[d] = true;
        }
    }
    for (first, &prev) in has_prev.iter().enumerate() {
        if prev {
            continue;
        }
        // the chain's line, and for each point its reach and index there, and the width of
        // the widest side stream joining at it
        let mut p: Vec<super::rivers::RPoint> = Vec::new();
        let mut at: Vec<(usize, usize)> = Vec::new();
        let mut side: Vec<f64> = Vec::new();
        let mut ri = first;
        let mut seen = 0;
        loop {
            let pts = &net.reaches[ri].pts;
            for (i, q) in pts.iter().enumerate() {
                if i == 0 && !p.is_empty() {
                    continue;
                }
                p.push(*q);
                at.push((ri, i));
                side.push(0.0);
            }
            seen += 1;
            let e = key(&pts[pts.len() - 1]);
            let sw = ends[&e]
                .iter()
                .filter(|&&o| o != ri)
                .fold(0.0f64, |m, &o| m.max(last_w(o)));
            if let Some(d) = next[ri].filter(|_| seen < 10_000) {
                *side.last_mut().unwrap() = sw;
                ri = d;
            } else {
                break;
            }
        }
        let n = p.len();
        if n < 60 {
            continue;
        }
        // (a reach with no style of its own has no list: a plain valley)
        let ok = |c: usize| {
            let (ri, i) = at[c];
            let (c0, c1) = (c.saturating_sub(5), (c + 5).min(n - 1));
            let run = hypot(p[c1].x - p[c0].x, p[c1].y - p[c0].y).max(1e-6);
            v.at[ri]
                .get(i)
                .is_none_or(|o| matches!(o.style, FLOODPLAIN | PLAIN))
                // (on a gentle gradient: under 3 m a km)
                && (p[c0].z - p[c1].z) / run < 0.003
                && p[c].w >= 40.0
                && p[c].f >= 1.0
                && side[c] < 0.5 * p[c].w
        };
        // (some rivers are rich in islands, others have very few: user, 12 Dec)
        let rich = 0.15 + 1.4 * h2(first as f64, sd, 1994.5).powi(2);
        let mut i = 20;
        let mut q = 0.0;
        while i + 20 < n {
            if !ok(i) {
                i += 5;
                continue;
            }
            q += 1.0;
            let hi = |s: f64| h2(first as f64 * 5.0 + q, sd, 1995.0 + s);
            let w = p[i].w;
            let len = ((6.0 + 6.0 * hi(0.0)) * w / 1000.0)
                .clamp(0.4, 3.5)
                .min(0.02 * (n - i - 21) as f64);
            let m = (len / 0.02) as usize;
            if m < 15 {
                break;
            }
            let chance = ((0.25 + 0.5 * smoothc(40.0, 300.0, w)) * rich).min(0.9);
            if i + m + 20 >= n || hi(1.0) > chance || !(i..=i + m).all(ok) {
                i += ((0.3 + 1.5 * hi(7.0)) * m as f64).max(10.0) as usize;
                continue;
            }
            let bmax = (0.25 + 0.35 * hi(2.0)) * w / 1000.0;
            let shift = 0.4 * (hi(3.0) - 0.5) * w / 1000.0;
            let arm = (0.5 + 0.15 * hi(4.0)) * w / 1000.0;
            // (not on a bend tighter than about twice the split river's width)
            let need = 1.8 * (bmax + arm);
            // (the bend read over 300 m: the river's small wiggles are not bends)
            let tight = (i + 15..i + m.max(31) - 15).step_by(5).any(|j| {
                let (na, nb) = (normal(&p, j - 15), normal(&p, j + 15));
                let turn = (na.0 * nb.1 - na.1 * nb.0).abs();
                let l = hypot(p[j + 15].x - p[j - 15].x, p[j + 15].y - p[j - 15].y);
                turn > 1e-9 && l / turn < need
            }) || {
                // (nor where the river turns more than about 35 degrees along the island: it
                // would wrap round the bend as a loop)
                let (na, nb) = (normal(&p, i + 3), normal(&p, i + m - 3));
                na.0 * nb.0 + na.1 * nb.1 < 0.82
            };
            if tight {
                i += 10;
                continue;
            }
            let pts: Vec<[f64; 5]> = (0..=m)
                .map(|j| {
                    let u = j as f64 / m as f64;
                    // a lens, blunt upstream and tapering long downstream
                    let lens = sin(std::f64::consts::PI * u.powf(0.8)).max(0.0).powf(0.7);
                    let (nx, ny) = normal(&p, i + j);
                    let c = shift * lens;
                    let qp = p[i + j];
                    [
                        qp.x + nx * c,
                        qp.y + ny * c,
                        qp.z,
                        bmax * lens,
                        (w / 1000.0) + (arm - w / 1000.0) * lens,
                    ]
                })
                .collect();
            // the river points the island's arms replace, reach by reach
            let mut spans: Vec<(usize, usize, usize)> = Vec::new();
            for &(ri, k) in &at[i + 1..i + m] {
                match spans.last_mut() {
                    Some(sp) if sp.0 == ri => sp.2 = k,
                    _ => spans.push((ri, k, k)),
                }
            }
            v.islands.push(Island { spans, pts });
            // the gap to the next: a third of islands have another close behind (a series);
            // the rest a gap of half to several island lengths, now and then very long
            let gap = if hi(6.0) < 0.35 {
                0.05 + 0.25 * hi(5.0)
            } else {
                0.5 + 8.0 * hi(5.0).powi(3)
            };
            i += m + (gap * m as f64) as usize;
        }
    }

    // alluvial fans: a steep feeder opening onto much flatter ground
    for (ri, r) in net.reaches.iter().enumerate() {
        let p = &r.pts;
        let n = p.len();
        if n < 25 || p[n - 1].w > 15.0 {
            continue;
        }
        let mut s_at = vec![0.0; n];
        for i in 1..n {
            s_at[i] = s_at[i - 1] + hypot(p[i].x - p[i - 1].x, p[i].y - p[i - 1].y);
        }
        for i in 12..n.saturating_sub(10) {
            let (up, dn) = (i - 10, i + 10);
            let g_up = (p[up].z - p[i].z) / (s_at[i] - s_at[up]).max(0.02);
            let g_dn = (p[i].z - p[dn].z) / (s_at[dn] - s_at[i]).max(0.02);
            let top = i.saturating_sub(50);
            let drop = p[top].z - p[i].z;
            if g_up < 0.12 || g_dn > 0.04 || g_dn > g_up / 4.0 || drop < 0.04 {
                continue;
            }
            let q = p[dn];
            if slope100(g, q.x, q.y) > 0.06 || water_near(g, q.x, q.y, 0.1) {
                continue;
            }
            // never on a braided bed
            if v.at[ri].get(i).is_some_and(|o| o.style == BRAIDED) {
                break;
            }
            let a = p[i - 8];
            let (dx, dy) = (p[i + 3].x - a.x, p[i + 3].y - a.y);
            let l = hypot(dx, dy).max(1e-9);
            let area = f64::from(g.area[cell_of(g, p[i].x, p[i].y)]);
            v.fans.push(Fan {
                x: a.x,
                y: a.y,
                z: a.z,
                dx: dx / l,
                dy: dy / l,
                r: (1.2 * drop + 0.12 * area.sqrt()).clamp(0.08, 0.6),
                slope: (0.4 * g_up).clamp(0.05, 0.16),
                reach: ri as u32,
            });
            break;
        }
    }

    // the index by tile
    for (ri, vp) in v.at.iter().enumerate() {
        for (i, o) in vp.iter().enumerate() {
            if o.style == PLAIN || o.k <= 0.0 {
                continue;
            }
            let q = net.reaches[ri].pts[i];
            let ext = q.w / 2000.0
                + f64::from(o.fl.max(o.fr))
                + reach_out(o.style, g.version)
                + f64::from(o.wv);
            Valleys::mark(
                &mut v.rindex,
                nt,
                ri as u32,
                [q.x - ext, q.y - ext, q.x + ext, q.y + ext],
            );
        }
    }
    for (q, o) in v.oxbows.iter().enumerate() {
        let e = o.r + o.ext + o.hw + 0.02;
        Valleys::mark(
            &mut v.oindex,
            nt,
            q as u32,
            [o.x - e, o.y - e, o.x + e, o.y + e],
        );
    }
    for (q, f) in v.fans.iter().enumerate() {
        let e = f.r + 0.02;
        Valleys::mark(
            &mut v.findex,
            nt,
            q as u32,
            [f.x - e, f.y - e, f.x + e, f.y + e],
        );
    }
    for (q, t) in v.threads.iter().enumerate() {
        let e = 0.03;
        let (mut b0, mut b1) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in &t.pts {
            b0 = [b0[0].min(p[0]), b0[1].min(p[1])];
            b1 = [b1[0].max(p[0]), b1[1].max(p[1])];
        }
        Valleys::mark(
            &mut v.tindex,
            nt,
            q as u32,
            [b0[0] - e, b0[1] - e, b1[0] + e, b1[1] + e],
        );
    }
    for (q, isl) in v.islands.iter().enumerate() {
        let (mut b0, mut b1) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in &isl.pts {
            let e = p[3] + p[4] + 0.11;
            b0 = [b0[0].min(p[0] - e), b0[1].min(p[1] - e)];
            b1 = [b1[0].max(p[0] + e), b1[1].max(p[1] + e)];
        }
        Valleys::mark(&mut v.iindex, nt, q as u32, [b0[0], b0[1], b1[0], b1[1]]);
    }
    // the valleys' own lines: the courses averaged over 0.7 km each way, less near the ends
    v.axis = net
        .reaches
        .iter()
        .zip(&v.at)
        .map(|(r, at)| {
            if at.is_empty() {
                return Vec::new();
            }
            let p = &r.pts;
            let n = p.len();
            let mean = |i: usize| {
                let w = 35.min(i).min(n - 1 - i);
                let (mut sx, mut sy) = (0.0, 0.0);
                for q in &p[i - w..=i + w] {
                    sx += q.x;
                    sy += q.y;
                }
                let m = (2 * w + 1) as f64;
                (sx / m, sy / m)
            };
            let line: Vec<(f64, f64)> = (0..n).map(mean).collect();
            let off: Vec<f64> = line
                .iter()
                .zip(p)
                .map(|(a, q)| hypot(a.0 - q.x, a.1 - q.y))
                .collect();
            let most: Vec<f64> = (0..n)
                .map(|i| {
                    off[i.saturating_sub(25)..(i + 26).min(n)]
                        .iter()
                        .fold(0.0, |a: f64, &b| a.max(b))
                })
                .collect();
            let most = smooth_along(&most, 25);
            line.iter()
                .zip(&most)
                .map(|(a, &m)| (a.0, a.1, m))
                .collect()
        })
        .collect();
    v
}

/// The least depth below its ground that gives a river a deep valley of its own, km (v8).
const OPEN_MIN: f64 = 0.012;
/// How far from its river the side of a deep valley runs at most, km (v8).
const SIDE_OUT: f64 = 0.5;

/// How far beyond its floor a style's walls can reach, km.
fn reach_out(style: u8, version: u32) -> f64 {
    match style {
        // (from v8 the sides lean back above the cliffs)
        GORGE if version >= 8 => SIDE_OUT,
        GORGE => 0.08,
        TROUGH => 0.55,
        _ => 0.2,
    }
}

/// The side of a deep river valley from v8 (user, 23 Dec: smoother than two even bands of cliff),
/// at a place whose ground stands `deep` km over the water and `d` km from the river's edge: its
/// height over the water, km. A flat floor in places, a wooded slope, here and there a cliff part
/// way up it, a slope again; every measure from noise on the ground, so nothing changes from one
/// point of the river to the next.
fn deep_side(v: &Valleys, x: f64, y: f64, deep: f64, d: f64) -> f64 {
    let nz = |l: f64, o: f64| fbm(x / l, y / l, v.sd + o, 2);
    // (longer and higher cliffs in the rare deep gorges)
    let big = gorge_rare(v, x, y) * smoothc(0.09, 0.16, deep);
    let floor = 0.004 + 0.06 * smoothc(0.52, 0.72, nz(0.9, 3868.0));
    let lean = 0.55 + 0.5 * nz(0.28, 3866.0);
    let gap = 0.5 - 0.08 * big;
    let sheer = smoothc(gap, gap + 0.12, nz(0.35, 3867.0)) * smoothc(0.03, 0.07, deep);
    let steep = lean + (4.5 - lean) * sheer;
    // the wooded foot, then the cliff
    let foot = deep * (0.1 + 0.6 * nz(0.4, 3886.0));
    let face = deep * (0.2 + 0.2 * big);
    let u = (d - floor).max(0.0);
    let a = foot / lean;
    let b = face / steep;
    let up = if u < a {
        lean * u
    } else if u < a + b {
        foot + steep * (u - a)
    } else {
        foot + face + lean * (u - a - b)
    };
    // (nothing is left to cut where the side ends)
    up + 1.2 * deep * smoothc(0.6 * SIDE_OUT, SIDE_OUT, d)
}

/// Distance from (x, y) to the nearest side drainage line (100 m cells draining between 1 km²,
/// where streams begin, and a third of `own`, km²), searched over 2 cells around.
fn side_drainage(g: &Global, x: f64, y: f64, own: f64) -> f64 {
    let n = g.n as i64;
    let gk = g.m / 1000.0;
    let (ci, cj) = ((x / gk) as i64, (y / gk) as i64);
    let mut best = 1.0f64;
    for j in cj - 2..=cj + 2 {
        for i in ci - 2..=ci + 2 {
            if i < 0 || j < 0 || i >= n || j >= n {
                continue;
            }
            let k = (j * n + i) as usize;
            let a = f64::from(g.area[k]);
            let d = g.down[k];
            if d < 0 || a < 1.0 || a > own / 3.0 {
                continue;
            }
            let d = d as usize;
            let (ax, ay) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
            let (bx, by) = (((d % g.n) as f64 + 0.5) * gk, ((d / g.n) as f64 + 0.5) * gk);
            let (dx, dy) = (bx - ax, by - ay);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((x - ax) * dx + (y - ay) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            best = best.min(hypot(x - ax - dx * t, y - ay - dy * t));
        }
    }
    best
}

/// Distance from (x, y) to the nearest stream other than reach `own`, km (at most 0.1).
fn other_stream(net: &Network, own: u32, x: f64, y: f64) -> f64 {
    let mut best = 0.1f64;
    let (ti, tj) = (x.max(0.0) as i64, y.max(0.0) as i64);
    for dj in -1..=1 {
        for di in -1..=1 {
            let (a, b) = (ti + di, tj + dj);
            if a < 0 || b < 0 || a >= net.nt as i64 || b >= net.nt as i64 {
                continue;
            }
            for &ri in net.near(a as usize, b as usize) {
                if ri == own {
                    continue;
                }
                for s in net.reaches[ri as usize].pts.windows(2) {
                    let (p, q) = (s[0], s[1]);
                    if x < p.x.min(q.x) - best
                        || x > p.x.max(q.x) + best
                        || y < p.y.min(q.y) - best
                        || y > p.y.max(q.y) + best
                    {
                        continue;
                    }
                    let (dx, dy) = (q.x - p.x, q.y - p.y);
                    let l2 = dx * dx + dy * dy;
                    let t = if l2 > 0.0 {
                        (((x - p.x) * dx + (y - p.y) * dy) / l2).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    best = best
                        .min((hypot(x - p.x - dx * t, y - p.y - dy * t) - p.w / 2000.0).max(0.0));
                }
            }
        }
    }
    best
}

impl Valleys {
    /// Whether (x, y), km, lies on the land of a river island (C11): side streams stop at its
    /// shore.
    pub fn on_island(&self, x: f64, y: f64) -> bool {
        let Some(list) = self.iindex.get(self.tile(x, y)) else {
            return false;
        };
        list.iter().any(|&q| {
            self.islands[q as usize].pts.windows(2).any(|s| {
                let (a, b) = (s[0], s[1]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l2 = dx * dx + dy * dy;
                let t = if l2 > 0.0 {
                    (((x - a[0]) * dx + (y - a[1]) * dy) / l2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let bh = a[3] + (b[3] - a[3]) * t;
                bh > 0.0145 && hypot(x - a[0] - dx * t, y - a[1] - dy * t) < bh
            })
        })
    }
}

/// What a reach as a whole gives a point.
#[derive(Clone, Copy)]
struct Along {
    /// How far the point lies beyond either end of the reach, km.
    ov: f64,
    /// The water level at the nearest point of the reach, km.
    zn: f64,
    /// The distance to the valley's own line, km, less the swing of the bends there.
    da: f64,
}

impl Valleys {
    /// The shape of stretch i of a reach and how far it reaches from the river's line, km; none
    /// on a plain valley.
    fn shape(&self, g: &Global, net: &Network, ri: u32, i: usize) -> Option<(VPoint, f64)> {
        let vp = &self.at[ri as usize];
        let (o, o2) = (vp[i], vp[i + 1]);
        let plain = |o: VPoint| o.style == PLAIN || o.k <= 0.0;
        if plain(o) && plain(o2) {
            return None;
        }
        let o = if plain(o) { o2 } else { o };
        // a gorge's wall line wanders out to 1.3 times its floor width
        let jag_out = if o.style == GORGE { 1.3 } else { 1.0 };
        let ext = net.reaches[ri as usize].pts[i].w / 2000.0
            + jag_out * f64::from(o.fl.max(o.fr))
            + reach_out(o.style, g.version)
            + f64::from(o.wv);
        Some((o, ext))
    }

    /// The shaped stretches of a tile, each with the box it reaches (`Near::at`).
    fn stretches(&self, g: &Global, net: &Network, tk: usize) -> Vec<Reaching> {
        let mut all = Vec::new();
        for &ri in &self.rindex[tk] {
            let p = &net.reaches[ri as usize].pts;
            for i in 0..p.len() - 1 {
                if let Some((_, ext)) = self.shape(g, net, ri, i) {
                    let (a, b) = (p[i], p[i + 1]);
                    let from = [a.x.min(b.x) - ext, a.y.min(b.y) - ext];
                    let to = [a.x.max(b.x) + ext, a.y.max(b.y) + ext];
                    all.push(([from[0], from[1], to[0], to[1]], [ri, i as u32]));
                }
            }
        }
        all
    }

    /// Reads a reach whole from the point (x, y), km.
    fn along(&self, net: &Network, ri: u32, x: f64, y: f64) -> Along {
        let p = &net.reaches[ri as usize].pts;
        // how far the point lies beyond either end of the reach, km
        let beyond = |a: usize, b: usize| {
            let (dx, dy) = (p[a].x - p[b].x, p[a].y - p[b].y);
            let l = hypot(dx, dy).max(1e-9);
            ((x - p[a].x) * dx + (y - p[a].y) * dy) / l
        };
        let m = p.len() - 1;
        let ov = beyond(0, 3.min(m))
            .max(beyond(m, m.saturating_sub(3)))
            .max(0.0);
        // the water level at the nearest point of the reach: a floor is cut to it, never
        // to the level of a lower stretch further down that also reaches here (the floor beside
        // the river would sink below it and leave the river on a ridge: user, 6 Dec)
        let mut zn = (f64::MAX, 0.0);
        for s in p.windows(2) {
            let (a, b) = (s[0], s[1]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((x - a.x) * dx + (y - a.y) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let to = (x - a.x - dx * t, y - a.y - dy * t);
            if farther(to, zn.0) {
                continue;
            }
            let d = hypot(to.0, to.1);
            if d < zn.0 {
                zn = (d, a.z + (b.z - a.z) * t);
            }
        }
        let (dn, zn) = zn;
        // the distance to the valley's own line, less the swing of the bends there
        let mut da = f64::MAX;
        if let Some(ax) = self.axis.get(ri as usize) {
            for s in ax.windows(2) {
                let (a, b) = (s[0], s[1]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let l2 = dx * dx + dy * dy;
                let t = if l2 > 0.0 {
                    (((x - a.0) * dx + (y - a.1) * dy) / l2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let to = (x - a.0 - dx * t, y - a.1 - dy * t);
                let swing = a.2 + (b.2 - a.2) * t;
                if farther(to, da + swing) {
                    continue;
                }
                da = da.min((hypot(to.0, to.1) - swing).max(0.0));
            }
        }
        // (never further than the river itself)
        Along {
            ov,
            zn,
            da: da.min(dn),
        }
    }
}

/// The valleys at a point (x, y) km whose ground (before rivers are cut) is `e` km.
pub fn at(v: &Valleys, g: &Global, net: &Network, x: f64, y: f64, e: f64) -> VAt {
    let mut out = VAt {
        e,
        lo: f64::MIN,
        hi: f64::MAX,
        ..VAt::default()
    };
    if v.at.is_empty() {
        return out;
    }
    let tk = v.tile(x, y);
    // lower bound (raises: gorge rims, fans) and upper bound (cuts: floors and walls)
    let (mut lo, mut hi) = (f64::MIN, f64::MAX);
    let mut drain: Option<f64> = None;
    let mut along: Option<(u32, Along)> = None;
    let stretches = v.near.at(v.nt, (x, y), |tk| v.stretches(g, net, tk));
    for [ri, i] in stretches {
        let i = i as usize;
        let p = &net.reaches[ri as usize].pts;
        let (a, b) = (p[i], p[i + 1]);
        let Some((o, ext)) = v.shape(g, net, ri, i) else {
            continue;
        };
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let l2 = dx * dx + dy * dy;
        let t = if l2 > 0.0 {
            (((x - a.x) * dx + (y - a.y) * dy) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d = hypot(x - a.x - dx * t, y - a.y - dy * t);
        if d > ext {
            continue;
        }
        // (the reach is read whole only for the few places its shapes come to)
        let Along { ov, zn, da } = match along {
            Some((r, al)) if r == ri => al,
            _ => along.insert((ri, v.along(net, ri, x, y))).1,
        };
        let left = dx * (y - a.y) - dy * (x - a.x) > 0.0;
        // (never below the river at the nearest point, for every kind of floor: user, 11 Dec)
        let z = (a.z + (b.z - a.z) * t).max(zn);
        let hw = (a.w + (b.w - a.w) * t) / 2000.0;
        let k = f64::from(o.k);
        // past a reach end the floor narrows and rises: a rounded valley head
        let fw = f64::from(if left { o.fl } else { o.fr }) * (1.0 - smoothc(0.0, 0.25, ov));
        let soft = 0.4 * ov;
        // a cut of strength k moves the ground k of the way down to its profile
        // A river floods the low ground beside it: the floor is levelled only where the
        // ground is already within a few metres of it (full under 5 m, gone at 35 m), and
        // the valley sides keep their own V (user, 10 Dec: no flat strip cut into slopes)
        let low = |prof: f64| smoothc(0.05, 0.0, e - prof);
        let cut_low = |prof: f64| {
            if e > prof {
                e - k * low(prof) * (e - prof)
            } else {
                prof
            }
        };
        let cut = |prof: f64| if e > prof { e - k * (e - prof) } else { prof };
        match o.style {
            GORGE => {
                // the wall line is irregular: spurs and bays of 100 to 200 m, and a ragged
                // edge of a few tens of metres (Atlas: the floor edge from a noisy
                // distance); the floor narrows where the gorge fades
                let jag = 0.7 + 0.6 * fbm(x / 0.12, y / 0.12, v.sd + 975.0, 3);
                let rag = 0.024 * (fbm(x / 0.035, y / 0.035, v.sd + 976.0, 2) - 0.5);
                let wg = hw + (fw * jag * k + rag * smoothc(0.01, 0.03, fw)).max(0.0);
                let wv = f64::from(o.wv);
                let rim = f64::from(if left { o.rl } else { o.rr });
                // the walls, cut at full strength (a part cut would round them into a U,
                // which belongs to glacial troughs): a talus foot at about 35 degrees on
                // gorges with a floor, then a near-vertical cliff to the brink; where the
                // gorge fades the cliff leans back instead of the cut weakening
                let xw = (d - wg).max(0.0);
                let tal = if fw > 0.02 {
                    (0.25 * fw).min(0.06) * (0.5 + fbm(x / 0.08, y / 0.08, v.sd + 977.0, 2))
                } else {
                    0.0
                };
                let cliff = 0.8 + 5.2 * k;
                if g.version >= 8 {
                    let deep = (e - zn).max(0.0);
                    let prof = zn + 0.001 + soft + deep_side(v, x, y, deep, (d - hw).max(0.0));
                    // a rounded brink
                    let r = (0.4 * deep).min(0.02);
                    let h = ((r - (e - prof).abs()) / r.max(1e-9)).max(0.0);
                    hi = hi.min(e.min(prof) - 0.25 * r * h * h);
                    out.gorge = out.gorge.max(0.3 * smoothc(0.008, 0.03, deep));
                    continue;
                }
                let wall = if xw < tal {
                    0.7 * xw
                } else {
                    0.7 * tal + cliff * (xw - tal)
                };
                hi = hi.min(zn + 0.001 + wall + soft);
                // a slot: the sides up to the rim, rounding over towards the brink, faded
                // where a side stream comes down, and never above the ground further out
                // (the plateau is restored up to the brink, no ridge is built: user, 6 Dec)
                let foot = (a.x + dx * t, a.y + dy * t);
                let out_e = if d > 1e-6 && wv > d {
                    let (ux, uy) = ((x - foot.0) / d, (y - foot.1) / d);
                    height(g, foot.0 + ux * wv, foot.1 + uy * wv)
                } else {
                    f64::MIN
                };
                let rim = (rim - 0.1 * (wv - d).max(0.0)).min(out_e);
                if wv > 0.0 && d < wv && rim > e && ov < 0.05 {
                    let dr = *drain.get_or_insert_with(|| {
                        side_drainage(g, x, y, f64::from(g.area[cell_of(g, a.x, a.y)]))
                            .min(other_stream(net, ri, x, y))
                    });
                    let keep = smoothc(0.015, 0.045, dr)
                        * k
                        * (1.0 - smoothc(0.7 * wv, wv, d))
                        * (1.0 - smoothc(0.0, 0.05, ov));
                    lo = lo.max(e + (rim - e) * keep);
                }
                if d < wg {
                    out.flat = out.flat.max(k);
                }
                out.gorge = out.gorge.max(k);
            }
            TROUGH => {
                // spurs and bays along the walls, steeper here and gentler there
                let bay = 0.16 * (fbm(x / 0.45, y / 0.45, v.sd + 978.0, 3) - 0.5);
                let lean2 = 0.3 + 1.4 * smoothc(0.3, 0.7, fbm(x / 0.8, y / 0.8, v.sd + 979.0, 2));
                let x2 = lean2 * (da - hw - fw + bay * smoothc(0.0, 0.06, fw)).max(0.0);
                // a U: the wall curves up from the floor
                // (the floor leans to a steep river, so side streams come down to it)
                // (and rises unevenly to the foot of the sides: old banks, slope wash)
                let lean = 0.004
                    + 0.04 * smoothc(0.35, 0.7, fbm(x / 0.5, y / 0.5, v.sd + 982.0, 2))
                    + 0.6 * ((a.z - b.z) / l2.sqrt().max(1e-6)).clamp(0.0, 0.1);
                let in_floor = (d - hw).clamp(0.0, fw);
                let u = f64::from(o.rl);
                let steep = 0.12 + 0.3 * fbm(x / 0.6, y / 0.6, v.sd + 980.0, 3);
                let far = (x2 - 0.25).max(0.0);
                let prof = z
                    + 0.002
                    + lean * in_floor
                    + u * (3.0 * x2 * x2 + 0.1 * x2)
                    + (1.0 - u) * (steep * x2 * x2 / (x2 + 0.1) + 4.0 * far * far);
                // its brink rounds into the slope above, no hard edge
                let prof = prof + soft;
                // (the trough deepens the valley the ground already has, it does not dig a
                // new one into a mountainside: at most 30 m in a worn, open valley and 150 m
                // between high sides; deeper cuts left walls and flooded floors, E9 review)
                let prof = prof.max(e - (0.03 + 0.12 * u));
                let w = 0.06 * smoothc(0.01, 0.1, prof - z);
                let gap = (e - prof).abs();
                hi = hi.min(if gap < w {
                    let h = 1.0 - gap / w;
                    e - k * (e - (e.min(prof) - 0.25 * w * h * h))
                } else {
                    cut(prof)
                });
                out.flat = out
                    .flat
                    .max(k * (1.0 - smoothc(hw + fw, hw + fw + 0.05, da)));
            }
            BRAIDED => {
                let x2 = (d - hw - fw).max(0.0);
                let prof = z + 0.0006 + 0.5 * x2 + soft;
                hi = hi.min(cut_low(prof));
                if d < hw + fw && k > 0.5 && low(prof) > 0.5 {
                    out.bed = true;
                }
                out.flat = out
                    .flat
                    .max(k * low(prof) * (1.0 - smoothc(hw + fw, hw + fw + 0.03, d)));
            }
            FLOODPLAIN => {
                let bay = 0.1 * (fbm(x / 0.45, y / 0.45, v.sd + 978.0, 3) - 0.5);
                let x2 = (da - hw - fw + bay * smoothc(0.02, 0.1, fw)).max(0.0);
                let bump = smoothc(0.35, 0.7, fbm(x / 0.5, y / 0.5, v.sd + 982.0, 2));
                let rise = (0.002 + 0.006 * bump) * ((d - hw).max(0.0) / fw.max(0.02)).min(1.0);
                let steep = 0.15 + 0.4 * fbm(x / 0.3, y / 0.3, v.sd + 981.0, 2);
                let prof = z + 0.0015 + rise + steep * x2 * x2 / (x2 + 0.06) + soft;
                hi = hi.min(cut_low(prof));
                out.flat = out
                    .flat
                    .max(k * low(prof) * (1.0 - smoothc(hw + fw, hw + fw + 0.03, da)));
            }
            _ => {}
        }
    }
    // fans: a cone over the lower ground in front of the apex
    for &q in &v.findex[tk] {
        let f = &v.fans[q as usize];
        let (rx, ry) = (x - f.x, y - f.y);
        let dist = hypot(rx, ry);
        if dist > f.r {
            continue;
        }
        let ca = if dist > 1e-9 {
            (rx * f.dx + ry * f.dy) / dist
        } else {
            1.0
        };
        let taper = (1.0 - smoothc(0.75 * f.r, f.r, dist)) * smoothc(0.17, 0.45, ca);
        if taper <= 0.0 {
            continue;
        }
        let cone = f.z - f.slope * dist;
        if cone > e {
            let raised = e + (cone - e) * taper;
            if raised > lo {
                lo = raised;
            }
            if raised - e > 0.0005 {
                out.fan = true;
            }
            out.feeder = Some((f.reach, cone));
        }
    }
    let e2 = e.max(lo).min(hi);
    (out.e, out.lo, out.hi) = (e2, lo, hi);
    if out.fan && hi < e.max(lo) - 0.0005 {
        out.fan = false;
    }
    // oxbow lakes
    for &q in &v.oindex[tk] {
        let o = &v.oxbows[q as usize];
        if hypot(x - o.x, y - o.y) > o.r + o.ext + o.hw + 0.03 {
            continue;
        }
        let (d, u) = o.nearest(x, y);
        // a low bank holds the water: the ground around the loop stays just above it
        if d <= o.hw + 0.03 {
            let bank = o.level + 0.0005;
            out.lo = out.lo.max(bank);
            out.hi = out.hi.max(bank);
            out.e = out.e.max(bank);
        }
        // blunt, rounded ends, not pointed tips (user, 7 Dec)
        let w = o.hw * (0.65 + 0.35 * sin(std::f64::consts::PI * u));
        if d <= w.max(0.0145) || o.lobes.iter().any(|l| hypot(x - l.0, y - l.1) <= l.2) {
            out.oxbow = Some(o.level);
        }
    }
    // river islands: land in the lens, water in the arms on either side
    for &q in &v.iindex[tk] {
        let isl = &v.islands[q as usize];
        let bm = isl.pts.iter().fold(1e-9f64, |m, p| m.max(p[3]));
        for s in isl.pts.windows(2) {
            let (a, b) = (s[0], s[1]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((x - a[0]) * dx + (y - a[1]) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = hypot(x - a[0] - dx * t, y - a[1] - dy * t);
            let (z, bh, aw) = (
                a[2] + (b[2] - a[2]) * t,
                a[3] + (b[3] - a[3]) * t,
                a[4] + (b[4] - a[4]) * t,
            );
            if bh > 0.0145 && d < bh {
                out.isle = Some((z, true));
                break;
            }
            let outer = (bh + aw) * (bh / bm).sqrt() + aw / 2.0 * (1.0 - (bh / bm).sqrt());
            if d < outer && out.isle.is_none() {
                out.isle = Some((z, false));
            } else if d >= outer && d - outer < 0.1 && out.isle_bank.is_none_or(|o| d - outer < o.1)
            {
                out.isle_bank = Some((z, d - outer, 1000.0 * aw));
            }
        }
    }
    if out.isle.is_some() {
        out.isle_bank = None;
    }
    // braid threads
    for &q in &v.tindex[tk] {
        let th = &v.threads[q as usize];
        let hw = (th.w / 2000.0).max(0.0145);
        for s in th.pts.windows(2) {
            let (a, b) = (s[0], s[1]);
            if x < a[0].min(b[0]) - hw
                || x > a[0].max(b[0]) + hw
                || y < a[1].min(b[1]) - hw
                || y > a[1].max(b[1]) + hw
            {
                continue;
            }
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((x - a[0]) * dx + (y - a[1]) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            if hypot(x - a[0] - dx * t, y - a[1] - dy * t) <= hw {
                let z = a[2] + (b[2] - a[2]) * t;
                if out.thread.is_none_or(|(z0, _, _)| z < z0) {
                    out.thread = Some((z, th.w, th.dry));
                }
            }
        }
    }
    out
}
