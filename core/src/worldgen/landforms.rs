//! Landforms that break the slope (M1 step 2c-2), ported from the Biome Atlas prototype
//! (`landforms`, `landformLayers` and the sheet's step 5): hard rock that erosion left standing,
//! or that ice shaped.
//!
//! Design, "Landforms that break the slope": dike (a wall of hard rock along a line, in
//! segments, cut by every stream), hogback (a tilted hard bed, gentle dip slope and a scarp),
//! tor (a cluster of rock stacks on a granite upland), inselberg (a bare dome rising alone from
//! a plain), roche moutonnée (a knob smoothed up-ice, steep down-ice) and erratic (a lone
//! boulder left by ice). They rise out of the slope on a broad swell with a narrower crest,
//! vary along their length, and show bare rock only on their highest parts.
//!
//! Water first: rivers are traced once on the 100 m pass and every tile cuts them in, so a
//! landform can never move a stream. Its height fades to nothing along every stream line and
//! every 100 m drainage line it crosses (water gaps), and over lakes and the sea, so no
//! drainage is blocked; a test checks it.
//!
//! Placement is decided once for the whole world, from the 100 m pass, on hashed grids (one per
//! kind, each with its own seed), with the prototype's conditions: rock, relief, rain, cold.
//! Tiles only read the list, so they stay seamless.

use super::global::Global;
use super::js::{atan2, cos, exp, farther, hypot, pow, sin, smoothc, sqrt};
use super::noise::{fbm, h2};
use super::rivers::Network;

pub const DIKE: u8 = 0;
pub const HOGBACK: u8 = 1;
pub const TOR: u8 = 2;
pub const INSELBERG: u8 = 3;
pub const ROCHE: u8 = 4;
/// Rocky desert (2c-4b, Atlas ~3487, landmark reference "Rocky desert: rock ridges and sand
/// tails"): a long narrow ridge of tilted hard beds standing over the plain.
pub const RIDGE: u8 = 5;
/// An eroded ring structure (landmark reference): an old dome worn into concentric ridges.
pub const RING: u8 = 6;
/// A tepui, a jungle mesa (review E3 follow-up, user's references, 13 Dec, Proposed): a big
/// sandstone table standing alone over hot, wet hill country, with sheer rims cut by bays,
/// a forested talus and a rough top. Rare: a special place.
pub const TEPUI: u8 = 7;

/// Kind names, for the drawings and the logs.
pub const NAMES: [&str; 10] = [
    "dike",
    "hogback",
    "tor",
    "inselberg",
    "roche moutonnee",
    "rock ridge",
    "ring structure",
    "tepui",
    "drumlin",
    "esker",
];

/// How far downwind sand gathers behind a rock ridge, km (Atlas: 260 px).
const TAIL: f64 = 1.3;

/// Drainage lines of the 100 m pass that get a gap: from this area up, km².
pub const GAP_AREA: f64 = 0.3;
/// A gap is fully open within this distance of a stream or drainage line (beyond the stream's
/// half-width), km, and closes by `GAP_OUT`.
pub const GAP_IN: f64 = 0.015;
pub const GAP_OUT: f64 = 0.045;

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Landform {
    pub kind: u8,
    /// Centre, km.
    pub x: f64,
    pub y: f64,
    /// Height, km.
    pub h: f64,
    /// Radius (tor, inselberg, roche), km.
    pub r: f64,
    /// Width scale of a wall (dike, hogback), km.
    pub w: f64,
    /// Direction: a wall's strike, or the old ice flow over a roche, radians.
    pub ang: f64,
    /// Hogback: which side the scarp faces (+1 or -1).
    pub side: f64,
    /// Wall: length scale of its segments, km.
    pub seg: f64,
    /// Wall: the line, as (x, y, distance along) in km, every 10 m.
    pub line: Vec<[f64; 3]>,
    /// Tor: its stacks, as (x, y, radius, height) in km.
    pub knobs: Vec<[f64; 4]>,
    /// Rock ridge: offset along its strike from the centre, offset across, bend (1/km),
    /// length, km.
    pub par: [f64; 4],
    /// Bounding box of its reach: x0, y0, x1, y1, km.
    pub bbox: [f64; 4],
    /// Its own number, for its noise.
    pub id: f64,
}

impl Landform {
    /// A landform with its place only.
    pub(super) fn new(kind: u8, x: f64, y: f64) -> Landform {
        Landform {
            kind,
            x,
            y,
            h: 0.0,
            r: 0.0,
            w: 0.0,
            ang: 0.0,
            side: 1.0,
            seg: 0.0,
            line: Vec::new(),
            knobs: Vec::new(),
            par: [0.0; 4],
            bbox: [0.0; 4],
            id: 0.0,
        }
    }
}

/// Every landform of a world, with an index by 1 km tile.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Landforms {
    pub items: Vec<Landform>,
    /// Lone boulders: erratics, and the blocks around tors and inselbergs: (x, y, size m).
    pub boulders: Vec<[f64; 3]>,
    /// Valley styles, oxbows, braid threads and fans (2c-3).
    pub valleys: super::valleys::Valleys,
    /// Glaciers, moraines, cirques, tarns and permafrost basins (2c-4a).
    pub cold: super::cold::Cold,
    /// High rugged mountains: sharpened crests, towers, horns, couloirs (2c-4a, high mountains).
    pub rugged: super::rugged::Rugged,
    /// Dry lands: dunes (2c-4b).
    pub dry: super::dry::Dry,
    /// Terraces, past landslides, avalanche tracks (v8).
    pub relics: super::relics::Relics,
    nt: usize,
    index: Vec<Vec<u32>>,
    bindex: Vec<Vec<u32>>,
}

/// What the landforms give one point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct At {
    /// Height added, km.
    pub add: f64,
    /// Bare rock, 0 to 1 (bare above 0.5).
    pub rock: f64,
    /// A boulder stands in the 20 m cell around the point.
    pub boulder: bool,
    /// Sand gathered downwind of a rock ridge, m (Atlas SHD; sand from 1 m).
    pub tail: f64,
    /// On a tepui's top or wall, 0 to 1: no tower karst there (user, 14 Dec).
    pub tepui: f64,
}

impl Landforms {
    /// No landforms (for tests of the terrain without them).
    pub fn none(nt: usize) -> Landforms {
        Landforms {
            items: Vec::new(),
            boulders: Vec::new(),
            valleys: super::valleys::Valleys::none(nt),
            cold: super::cold::Cold::none(nt),
            rugged: super::rugged::Rugged::none(nt),
            dry: super::dry::Dry::none(),
            relics: super::relics::Relics::default(),
            nt,
            index: vec![Vec::new(); nt * nt],
            bindex: vec![Vec::new(); nt * nt],
        }
    }

    /// The landforms reaching into tile (ti, tj).
    pub fn near(&self, ti: usize, tj: usize) -> &[u32] {
        &self.index[tj.min(self.nt - 1) * self.nt + ti.min(self.nt - 1)]
    }

    fn tile_of(&self, x: f64, y: f64) -> usize {
        let ti = (x.max(0.0) as usize).min(self.nt - 1);
        let tj = (y.max(0.0) as usize).min(self.nt - 1);
        tj * self.nt + ti
    }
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

/// The 100 m cell under a point.
fn cell_of(g: &Global, x: f64, y: f64) -> usize {
    let gk = g.m / 1000.0;
    let i = ((x / gk).max(0.0) as usize).min(g.n - 1);
    let j = ((y / gk).max(0.0) as usize).min(g.n - 1);
    j * g.n + i
}

/// Water (sea or lake) within `r` km of a point, at the 100 m cells.
pub fn water_near(g: &Global, x: f64, y: f64, r: f64) -> bool {
    [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)]
        .iter()
        .any(|&(dx, dy)| {
            let k = cell_of(g, x + dx, y + dy);
            g.sea[k] != 0 || g.lake[k] != 0
        })
}

/// Distance from a point to the nearest stream line, beyond its half-width, km (searched over
/// the 3 × 3 tiles around, so up to about 1 km).
pub fn stream_distance(net: &Network, x: f64, y: f64, r: f64) -> f64 {
    let (ti, tj) = (x.max(0.0) as i64, y.max(0.0) as i64);
    let mut best = f64::MAX;
    let mut seen: Vec<u32> = Vec::new();
    for dj in -1..=1 {
        for di in -1..=1 {
            let (a, b) = (ti + di, tj + dj);
            if a < 0 || b < 0 || a >= net.nt as i64 || b >= net.nt as i64 {
                continue;
            }
            for &ri in net.near(a as usize, b as usize) {
                if seen.contains(&ri) {
                    continue;
                }
                seen.push(ri);
                for s in net.reaches[ri as usize].pts.windows(2) {
                    let (p, q) = (s[0], s[1]);
                    if p.x.min(q.x) - x > r
                        || x - p.x.max(q.x) > r
                        || p.y.min(q.y) - y > r
                        || y - p.y.max(q.y) > r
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
                    let w = p.w + (q.w - p.w) * t;
                    let to = (x - (p.x + dx * t), y - (p.y + dy * t));
                    if farther(to, best + w / 2000.0) {
                        continue;
                    }
                    let d = hypot(to.0, to.1) - w / 2000.0;
                    best = best.min(d.max(0.0));
                }
            }
        }
    }
    best
}

/// Distance from a point to the nearest drainage line of the 100 m pass (a cell of at least
/// `GAP_AREA` km² to the cell it drains to), km, searched over 2 cells around.
pub fn drainage_distance(g: &Global, x: f64, y: f64) -> f64 {
    let n = g.n as i64;
    let gk = g.m / 1000.0;
    let (ci, cj) = ((x / gk) as i64, (y / gk) as i64);
    let mut best = f64::MAX;
    for dj in -2..=2 {
        for di in -2..=2 {
            let (i, j) = (ci + di, cj + dj);
            if i < 0 || j < 0 || i >= n || j >= n {
                continue;
            }
            let k = (j * n + i) as usize;
            let d = g.down[k];
            if d < 0 || f64::from(g.area[k]) < GAP_AREA {
                continue;
            }
            let d = d as usize;
            let (px, py) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
            let (qx, qy) = (((d % g.n) as f64 + 0.5) * gk, ((d / g.n) as f64 + 0.5) * gk);
            let (dx, dy) = (qx - px, qy - py);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((x - px) * dx + (y - py) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            best = best.min(hypot(x - (px + dx * t), y - (py + dy * t)));
        }
    }
    best
}

/// How open the water gap is at a point, 0 to 1: 1 on streams, drainage lines, lakes and sea.
/// `h` is the landform's height there, km: a gap opens like a small valley, its sides no
/// steeper than about 1 in 3, so a high wall gets a wider gap.
pub fn gap(g: &Global, net: &Network, x: f64, y: f64, h: f64) -> f64 {
    if water_near(g, x, y, 0.03) {
        return 1.0;
    }
    let out = GAP_IN + (GAP_OUT - GAP_IN).max(3.0 * h);
    let d = stream_distance(net, x, y, out).min(drainage_distance(g, x, y));
    1.0 - smoothc(GAP_IN, out, d)
}

/// The gap for ground that is dug, not raised: on streams, lakes and sea only. A drainage line
/// may be dug with its sides (left out, it stands as a narrow ridge down the middle of its own
/// hollow: user, 11 Dec).
pub fn gap_dug(g: &Global, net: &Network, x: f64, y: f64, h: f64) -> f64 {
    if water_near(g, x, y, 0.03) {
        return 1.0;
    }
    let out = GAP_IN + (GAP_OUT - GAP_IN).max(3.0 * h);
    1.0 - smoothc(GAP_IN, out, stream_distance(net, x, y, out))
}

/// Places the landforms of a world (`sd`: the world's stream base, as for the global pass).
pub fn place(g: &Global, net: &mut Network, sd: f64) -> Landforms {
    let mut tm = super::timing::Steps::new("landforms");
    let size = g.n as f64 * g.m / 1000.0;
    let nt = size.ceil() as usize;
    let mut items: Vec<Landform> = Vec::new();
    let mut boulders: Vec<[f64; 3]> = Vec::new();
    let land = |x: f64, y: f64| {
        x > 0.3 && y > 0.3 && x < size - 0.3 && y < size - 0.3 && !water_near(g, x, y, 0.15)
    };
    let slope = |x: f64, y: f64| {
        let h = 0.1;
        let ex = (field(g, &g.e, x + h, y) - field(g, &g.e, x - h, y)) / (2.0 * h);
        let ey = (field(g, &g.e, x, y + h) - field(g, &g.e, x, y - h)) / (2.0 * h);
        hypot(ex, ey)
    };
    let strike = |x: f64, y: f64| 0.5 * atan2(field(g, &g.fab_s, x, y), field(g, &g.fab_c, x, y));
    let lith = |x: f64, y: f64| g.lith[cell_of(g, x, y)];
    // cold country, now or in the last cold age (prototype: cold sheets and cirques)
    let cold = |x: f64, y: f64| {
        smoothc(7.0, 2.0, field(g, &g.t, x, y)) * smoothc(0.25, 0.6, field(g, &g.relief, x, y))
            + 0.5 * field(g, &g.ice, x, y)
    };
    // a hashed grid: cell size km, seed; yields (i, j, x, y) at a jittered point of each cell
    let grid = |l: f64, s: f64| {
        let m = (size / l).ceil() as i64;
        (0..m * m).map(move |q| {
            let (i, j) = ((q % m) as f64, (q / m) as f64);
            (i, j, (i + h2(i, j, s)) * l, (j + h2(i, j, s + 1.0)) * l)
        })
    };
    fn push(items: &mut Vec<Landform>, mut lf: Landform) {
        lf.id = items.len() as f64;
        items.push(lf);
    }
    let blank = Landform::new;

    // tors: crystalline uplands of modest relief, away from the valleys
    let s = sd + 800.0;
    for (i, j, x, y) in grid(1.5, s) {
        if h2(i, j, s + 2.0) > 0.25 || !land(x, y) || lith(x, y) != 0 {
            continue;
        }
        if field(g, &g.relief, x, y) > 0.45 || slope(x, y) > 0.25 {
            continue;
        }
        if stream_distance(net, x, y, 0.3) < 0.3 || drainage_distance(g, x, y) < 0.15 {
            continue;
        }
        let mut lf = blank(TOR, x, y);
        lf.r = 0.07 + 0.05 * h2(i, j, s + 3.0);
        lf.h = 0.010 + 0.008 * h2(i, j, s + 4.0);
        let nk = 3 + (h2(i, j, s + 5.0) * 4.0) as usize;
        for q in 0..nk {
            let qf = q as f64;
            let a = h2(i * 7.0 + qf, j, s + 6.0) * 6.283;
            let rr = lf.r * sqrt(h2(i * 7.0 + qf, j, s + 7.0)) * 0.8;
            lf.knobs.push([
                x + cos(a) * rr,
                y + sin(a) * rr,
                lf.r * (0.22 + 0.2 * h2(i * 7.0 + qf, j, s + 8.0)),
                lf.h * (0.55 + 0.45 * h2(i * 7.0 + qf, j, s + 9.0)),
            ]);
        }
        for b in 0..10 {
            let bf = b as f64;
            let a = h2(i * 11.0 + bf, j, s + 10.0) * 6.283;
            let rr = lf.r * (0.6 + 0.9 * h2(i * 11.0 + bf, j, s + 11.0));
            boulders.push([
                x + cos(a) * rr,
                y + sin(a) * rr,
                1.5 + 3.0 * h2(i * 11.0 + bf, j, s + 12.0),
            ]);
        }
        let reach = lf.r * 3.0;
        lf.bbox = [x - reach, y - reach, x + reach, y + reach];
        push(&mut items, lf);
    }

    // inselbergs: a bare dome alone on a low crystalline plain, not too wet
    let s = sd + 820.0;
    for (i, j, x, y) in grid(6.0, s) {
        if h2(i, j, s + 2.0) > 0.5 || !land(x, y) || lith(x, y) != 0 {
            continue;
        }
        if field(g, &g.relief, x, y) > 0.25 || field(g, &g.p_eff, x, y) > 1000.0 {
            continue;
        }
        if stream_distance(net, x, y, 0.4) < 0.4 {
            continue;
        }
        let mut lf = blank(INSELBERG, x, y);
        lf.r = 0.13 + 0.07 * h2(i, j, s + 3.0);
        lf.h = 0.07 + 0.06 * h2(i, j, s + 4.0);
        lf.ang = strike(x, y);
        for b in 0..14 {
            let bf = b as f64;
            let a = h2(i * 17.0 + bf, j, s + 10.0) * 6.283;
            let rr = lf.r * (1.0 + 0.6 * h2(i * 17.0 + bf, j, s + 11.0));
            boulders.push([
                x + cos(a) * rr,
                y + sin(a) * rr,
                2.0 + 4.0 * h2(i * 17.0 + bf, j, s + 12.0),
            ]);
        }
        let reach = lf.r * 3.0;
        lf.bbox = [x - reach, y - reach, x + reach, y + reach];
        push(&mut items, lf);
    }

    // tepuis: in hot, wet country with some relief, on high ground, clear of big rivers
    let s = sd + 2975.0;
    for (i, j, x, y) in grid(14.0, s) {
        if h2(i, j, s + 2.0) > 0.45 || !land(x, y) {
            continue;
        }
        let rel = field(g, &g.relief, x, y);
        if field(g, &g.t, x, y) < 20.0 || field(g, &g.p_eff, x, y) < 1500.0 || rel < 0.06 {
            continue;
        }
        let el = 1.0 + 1.2 * h2(i, j, s + 4.0);
        let r = 0.9 + 1.4 * h2(i, j, s + 3.0);
        let mid = field(g, &g.e, x, y);
        let ring = (0..8)
            .map(|q| {
                let a = q as f64 * std::f64::consts::FRAC_PI_4;
                field(g, &g.e, x + r * 1.4 * cos(a), y + r * 1.4 * sin(a))
            })
            .sum::<f64>()
            / 8.0;
        if mid < ring {
            continue;
        }
        // no big river under it: its streams rise on it and fall over the rim
        let gk = g.m / 1000.0;
        let rc = (r * el.sqrt() / gk).ceil() as i64;
        let (gi, gj) = ((x / gk) as i64, (y / gk) as i64);
        let n = g.n as i64;
        let big = (-rc..=rc).any(|q| {
            (-rc..=rc).any(|p| {
                let (a, b) = (gi + p, gj + q);
                a >= 0
                    && b >= 0
                    && a < n
                    && b < n
                    && ((p * p + q * q) as f64).sqrt() * gk <= r * el.sqrt()
                    && g.area[(b * n + a) as usize] > 4.0
            })
        });
        if big {
            continue;
        }
        let mut lf = blank(TEPUI, x, y);
        lf.r = r;
        lf.h = 0.18 + 0.32 * h2(i, j, s + 5.0);
        lf.ang = h2(i, j, s + 6.0) * std::f64::consts::PI;
        lf.par = [el, 0.0, 0.0, 0.0];
        let reach = r * el.sqrt() * 2.2 + lf.h * 2.5;
        lf.bbox = [x - reach, y - reach, x + reach, y + reach];
        push(&mut items, lf);
    }

    // dikes and limestone bars (user, 22 Dec, TRANSMISSION 472; values Proposed): a narrow bump
    // with a broken rock line on its crest, in groups. Swarms of near-parallel dikes round
    // volcanoes and on old crystalline rock; one to three bars, each a bent arc, on limestone
    // near mountains.
    let mut walls: Vec<[f64; 6]> = Vec::new(); // x, y, direction, length, bend, 1 for a bar
    let sw = sd + 3700.0;
    for (i, j, x, y) in grid(15.0, sw) {
        let r = |q: f64| h2(i, j, sw + q);
        if !land(x, y) || lith(x, y) != 0 && lith(x, y) != 3 {
            continue;
        }
        let near = g
            .volc
            .vents
            .iter()
            .any(|v| hypot(v.x - x, v.y - y) < v.r + 9.0);
        let old = smoothc(0.35, 0.7, field(g, &g.age, x, y));
        if r(2.0) > if near { 0.85 } else { 0.12 + 0.45 * old } {
            continue;
        }
        let ang = strike(x, y) + (r(3.0) - 0.5) * 0.8;
        let cnt = 3 + (r(4.0) * 4.0) as usize;
        let (c, sn) = (cos(ang), sin(ang));
        for q in 0..cnt {
            let rq = |v: f64| h2(i * 31.0 + q as f64, j, sw + 10.0 + v);
            let off = (q as f64 - (cnt as f64 - 1.0) / 2.0) * (0.8 + 0.9 * rq(0.0));
            let along = (rq(1.0) - 0.5) * 5.0;
            walls.push([
                x + along * c - off * sn,
                y + along * sn + off * c,
                ang + (rq(2.0) - 0.5) * 0.25,
                1.8 + 4.0 * rq(3.0) * rq(4.0) + rq(5.0),
                (rq(6.0) - 0.5) * 0.03,
                0.0,
            ]);
        }
    }
    let sb = sd + 3730.0;
    for (i, j, x, y) in grid(8.0, sb) {
        let r = |q: f64| h2(i, j, sb + q);
        if !land(x, y) || lith(x, y) != 1 {
            continue;
        }
        // (near relief: the more there is around, the likelier)
        let near = [(0.0, 0.0), (4.0, 0.0), (-4.0, 0.0), (0.0, 4.0), (0.0, -4.0)]
            .iter()
            .map(|&(a, b)| field(g, &g.relief, x + a, y + b))
            .fold(0.0, f64::max);
        if r(2.0) > 0.7 * smoothc(0.1, 0.35, near) {
            continue;
        }
        let ang = strike(x, y) + (r(3.0) - 0.5) * 0.4;
        let cnt = 1 + (r(4.0) * 2.6) as usize;
        let gapb = 0.9 + 0.9 * r(5.0);
        let bend = (r(6.0) - 0.5) * 0.14;
        let (c, sn) = (cos(ang), sin(ang));
        for q in 0..cnt {
            let rq = |v: f64| h2(i * 31.0 + q as f64, j, sb + 10.0 + v);
            let (off, along) = (q as f64 * gapb, (rq(1.0) - 0.5) * 2.5);
            walls.push([
                x + along * c - off * sn,
                y + along * sn + off * c,
                ang,
                2.2 + 3.6 * rq(3.0),
                bend,
                1.0,
            ]);
        }
    }
    for (q, &[x, y, ang, len, bend, bar]) in walls.iter().enumerate() {
        let r = |v: f64| h2(q as f64, 5.0, sd + 3760.0 + v);
        if !land(x, y) || slope(x, y) > 0.3 {
            continue;
        }
        let mut lf = blank(DIKE, x, y);
        lf.ang = ang;
        // 150 to 400 m across at the foot, 30 to 100 m high, no side steeper than about 35°
        lf.w = 0.065 + 0.075 * r(0.0);
        lf.h = (lf.w * (0.42 + 0.33 * r(1.0))).clamp(0.030, 0.100);
        lf.seg = 0.8;
        lf.side = if r(2.0) < 0.5 { 1.0 } else { -1.0 };
        let (c, sn) = (cos(ang), sin(ang));
        let id = items.len() as f64;
        let wob = 0.05 + 0.09 * bar;
        let steps = (len / 0.01).round() as usize;
        let mut line: Vec<[f64; 3]> = Vec::with_capacity(steps + 1);
        for k in 0..=steps {
            let along = k as f64 * 0.01;
            let u = along - len / 2.0;
            let o = bend * u * u
                + 2.0 * wob * (2.0 * fbm(along / 1.1, id, sd + 805.0, 2) - 1.0)
                + 0.25 * wob * (2.0 * fbm(along / 0.18, id + 0.5, sd + 806.0, 2) - 1.0);
            line.push([x + u * c - o * sn, y + u * sn + o * c, along]);
        }
        // (a wall on open ground: none running over the tables, gullies and towers of canyon,
        // badland, tower karst and dome country, where it overlapped the relief: E11 review,
        // user)
        if line.iter().step_by(20).any(|p| {
            matches!(
                g.units.kind_at(p[0], p[1]),
                super::units::CANYON
                    | super::units::BADLAND
                    | super::units::TOWER
                    | super::units::DOMES
            )
        }) {
            continue;
        }
        let reach = lf.w * 3.2;
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for p in &line {
            x0 = x0.min(p[0]);
            y0 = y0.min(p[1]);
            x1 = x1.max(p[0]);
            y1 = y1.max(p[1]);
        }
        lf.bbox = [x0 - reach, y0 - reach, x1 + reach, y1 + reach];
        lf.line = line;
        push(&mut items, lf);
    }

    // the big hogbacks of the 100 m pass (G7): the hard bed shows on their crests as a low
    // broken bar of rock
    for (q, crest) in g.crests.iter().enumerate() {
        let r = |v: f64| h2(q as f64, 7.0, sd + 3760.0 + v);
        // a point every 10 m
        let mut line: Vec<[f64; 3]> = Vec::new();
        let (mut along, mut left) = (0.0, 0.0);
        for w in crest.windows(2) {
            let (dx, dy) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let l = hypot(dx, dy);
            while left < l {
                let f = left / l;
                line.push([w[0][0] + dx * f, w[0][1] + dy * f, along]);
                along += 0.01;
                left += 0.01;
            }
            left -= l;
        }
        if line.len() < 60 {
            continue;
        }
        // onto the crest the erosion left, up to 200 m aside, the shift read over 400 m
        let m = line.len();
        let dir = |k: usize| {
            let (a, b) = (line[k.saturating_sub(15)], line[(k + 15).min(m - 1)]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = hypot(dx, dy).max(1e-9);
            (-dy / l, dx / l)
        };
        let off: Vec<f64> = (0..m)
            .map(|k| {
                let (nx, ny) = dir(k);
                let mut best = (f64::MIN, 0.0);
                for o in -10..=10 {
                    let o = f64::from(o) * 0.02;
                    let z = field(g, &g.e, line[k][0] + nx * o, line[k][1] + ny * o);
                    if z > best.0 {
                        best = (z, o);
                    }
                }
                best.1
            })
            .collect();
        let moved: Vec<[f64; 3]> = (0..m)
            .map(|k| {
                let (a, b) = (k.saturating_sub(20), (k + 21).min(m));
                let o = off[a..b].iter().sum::<f64>() / (b - a) as f64;
                let (nx, ny) = dir(k);
                [line[k][0] + nx * o, line[k][1] + ny * o, line[k][2]]
            })
            .collect();
        let mid = moved[m / 2];
        let mut lf = blank(DIKE, mid[0], mid[1]);
        lf.w = 0.05 + 0.03 * r(0.0);
        lf.h = 0.022 + 0.022 * r(1.0);
        lf.seg = 1.1;
        lf.side = 1.0;
        let reach = lf.w * 3.2;
        let edge = |f: fn(f64, f64) -> f64, a: usize, s: f64| moved.iter().map(|p| p[a]).fold(s, f);
        lf.bbox = [
            edge(f64::min, 0, f64::MAX) - reach,
            edge(f64::min, 1, f64::MAX) - reach,
            edge(f64::max, 0, f64::MIN) + reach,
            edge(f64::max, 1, f64::MIN) + reach,
        ];
        lf.line = moved;
        push(&mut items, lf);
    }

    // small hogbacks only in the belt a rising crystalline
    // massif tilted and folded, on soft rock and limestone whose beds are not flat, along its
    // front (user, 14 Dec: they were in too many biomes; Proposed values)
    {
        let (kind, s, p_keep) = (HOGBACK, sd + 860.0, 0.8);
        for (i, j, x, y) in grid(5.0, s) {
            if h2(i, j, s + 2.0) > p_keep || !land(x, y) {
                continue;
            }
            let rel = field(g, &g.relief, x, y);
            let fr = field(g, &g.front, x, y);
            {
                // the belt from about 2 to 20 km off the massif's front, thinning out
                let belt = smoothc(1.0, 3.0, fr) * smoothc(22.0, 10.0, fr);
                if !matches!(lith(x, y), 1 | 2)
                    || !(0.08..=0.6).contains(&rel)
                    || field(g, &g.flat, x, y) > 0.5
                    || h2(i, j, s + 8.0) > belt
                {
                    continue;
                }
            }
            let mut lf = blank(kind, x, y);
            lf.ang = {
                // along the front: across the way its distance grows
                let gx = field(g, &g.front, x + 0.5, y) - field(g, &g.front, x - 0.5, y);
                let gy = field(g, &g.front, x, y + 0.5) - field(g, &g.front, x, y - 0.5);
                atan2(gy, gx) + std::f64::consts::FRAC_PI_2
            } + (h2(i, j, s + 3.0) - 0.5) * 0.3;
            let len = 2.5 + 2.5 * h2(i, j, s + 4.0);
            // (wider and higher than the Atlas's, so they read at the map's scale: E12)
            lf.w = 0.060 + 0.050 * h2(i, j, s + 5.0);
            lf.h = 0.040 + 0.050 * h2(i, j, s + 6.0);
            lf.seg = 0.45;
            lf.side = if h2(i, j, s + 7.0) < 0.5 { 1.0 } else { -1.0 };
            let wob = 0.09;
            let (c, sn) = (cos(lf.ang), sin(lf.ang));
            let id = items.len() as f64;
            let steps = (len / 0.01).round() as usize;
            let mut line: Vec<[f64; 3]> = Vec::with_capacity(steps + 1);
            for q in 0..=steps {
                let along = q as f64 * 0.01;
                let u = along - len / 2.0;
                // sinuous: a slow wave and a quicker one, across the line
                let o = wob * (2.0 * fbm(along / 0.35, id, sd + 805.0, 2) - 1.0)
                    + 0.35 * wob * (2.0 * fbm(along / 0.11, id + 0.5, sd + 806.0, 2) - 1.0);
                line.push([x + u * c - o * sn, y + u * sn + o * c, along]);
            }
            let reach = lf.w * 14.0 + 0.02;
            let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
            for p in &line {
                x0 = x0.min(p[0]);
                y0 = y0.min(p[1]);
                x1 = x1.max(p[0]);
                y1 = y1.max(p[1]);
            }
            lf.bbox = [x0 - reach, y0 - reach, x1 + reach, y1 + reach];
            lf.line = line;
            // a hogback comes in a series: the same hard bed (or the next) again, one or two
            // ridges set back down the dip, 450 to 750 m apart (E12, Proposed)
            let rows = 1 + (2.0 * h2(i, j, s + 9.0)) as usize;
            let gap = 0.45 + 0.3 * h2(i, j, s + 10.0);
            for r in 0..rows {
                let mut it = lf.clone();
                if r > 0 {
                    let o = r as f64 * gap * lf.side;
                    // (each set off along the strike, so the trough between two opens at
                    // its ends and drains, instead of holding a lake: E12 review)
                    let sh = (0.5 + 0.7 * h2(i + r as f64, j, s + 12.0))
                        * if h2(i + r as f64, j, s + 13.0) < 0.5 {
                            1.0
                        } else {
                            -1.0
                        };
                    let (dx, dy) = (-sn * o + c * sh, c * o + sn * sh);
                    for p in &mut it.line {
                        p[0] += dx;
                        p[1] += dy;
                    }
                    it.bbox = [
                        it.bbox[0] + dx,
                        it.bbox[1] + dy,
                        it.bbox[2] + dx,
                        it.bbox[3] + dy,
                    ];
                    it.h *= 0.7 + 0.5 * h2(i + r as f64, j, s + 11.0);
                    it.x += dx;
                    it.y += dy;
                }
                push(&mut items, it);
            }
        }
    }

    // the dry lands' fields (dunes, mesas), also used below for canyons and gorges
    tm.tick("tors to walls");
    let dry = super::dry::build(g, sd);
    tm.tick("dry fields");
    // rocky desert (Atlas ~3487): the Atlas fires on 45% of sheets under about 250 mm, less on
    // soft rock, and draws 2 to 5 ridges along the grain (each 2 to 5 km long, 20 to 65 m
    // high, 30 to 70 m wide, gently bent, in segments); here per region of 5 km, as a sheet.
    // A ring structure on a tenth of these regions (Proposed: the Atlas's half of its sheets
    // would put dozens on a world, the design calls it rare)
    // sandy mountains (user, 22 Dec, TRANSMISSION 472; values Proposed): the ridges below need
    // gentle ground, so mountains under sand had no rock. Knobs and short ribs stand out of the
    // sand on slopes, in groups
    let sm = sd + 3790.0;
    for (i, j, x, y) in grid(1.1, sm) {
        let r = |q: f64| h2(i, j, sm + q);
        let crowd = smoothc(0.42, 0.6, fbm(x / 3.5, y / 3.5, sm + 9.0, 2));
        if r(2.0) > 0.12 + 0.7 * crowd || !land(x, y) || lith(x, y) == 3 {
            continue;
        }
        let (sl, rel) = (slope(x, y), field(g, &g.relief, x, y));
        let sand = super::dry::Dry::fields(&dry, g, x, y).1;
        let k = smoothc(320.0, 220.0, field(g, &g.p_eff, x, y))
            * smoothc(0.05, 0.1, sl)
            * smoothc(0.6, 0.45, sl)
            * smoothc(0.1, 0.25, rel)
            * smoothc(0.05, 0.15, sand);
        if r(3.0) > k || super::dry::canyon_k(&dry, g, x, y) > 0.15 || water_near(g, x, y, 0.25) {
            continue;
        }
        let mut lf = blank(TOR, x, y);
        let ang = strike(x, y) + 0.6 * (r(4.0) - 0.5);
        // a rib is a row of knobs along the strike; a knob group is a loose heap
        let rib = r(5.0) < 0.5;
        let cnt = 3 + (r(6.0) * 5.0) as usize;
        for b in 0..cnt {
            let rb = |q: f64| h2(i * 23.0 + b as f64, j, sm + 20.0 + q);
            let (u, v) = if rib {
                (
                    (b as f64 - cnt as f64 / 2.0) * (0.09 + 0.05 * rb(0.0)),
                    0.05 * (rb(1.0) - 0.5),
                )
            } else {
                (0.5 * (rb(0.0) - 0.5), 0.5 * (rb(1.0) - 0.5))
            };
            lf.knobs.push([
                x + u * cos(ang) - v * sin(ang),
                y + u * sin(ang) + v * cos(ang),
                0.035 + 0.075 * rb(2.0) * rb(3.0) + 0.02 * rb(4.0),
                0.012 + 0.05 * rb(5.0) * rb(2.0) + 0.01 * rb(6.0),
            ]);
        }
        lf.bbox = [x - 0.75, y - 0.75, x + 0.75, y + 0.75];
        push(&mut items, lf);
    }
    let s = sd + 1180.0;
    for (i, j, cx, cy) in grid(5.0, s) {
        if h2(i, j, s + 2.0) >= 0.45 || !land(cx, cy) {
            continue;
        }
        let soft = if lith(cx, cy) == 2 { 1.0 } else { 0.0 };
        let rk = smoothc(250.0, 120.0, field(g, &g.p_eff, cx, cy)) * (1.0 - 0.6 * soft);
        if rk <= 0.3 {
            continue;
        }
        let ang = strike(cx, cy) + 0.5 * (h2(i, j, s + 3.0) - 0.5);
        let (rc, rs) = (cos(ang), sin(ang));
        let nr = 2 + (h2(i, j, s + 4.0) * 4.0) as usize;
        for r in 0..nr {
            let rf = i * 13.0 + r as f64;
            let rd = |k: f64| h2(rf, j, s + k);
            let mut lf = blank(RIDGE, cx, cy);
            lf.ang = ang;
            let off = (rd(5.0) - 0.5) * 4.5;
            let len = 2.0 + 3.0 * rd(6.0);
            let mid = (rd(7.0) - 0.5) * 3.1;
            lf.h = 0.020 + 0.045 * rd(8.0);
            lf.w = 0.030 + 0.040 * rd(9.0);
            let bend = (rd(10.0) - 0.5) * 0.4;
            // only on ground that suits it (A2): kept to its longest stretch at least 350 m
            // from the sea and lakes, on gentle ground, off mesas and canyons, and clear of the
            // landforms already placed; dropped if under 800 m are left
            let ok = |a: f64| {
                let (u, v) = (a + mid, off + bend * a * a);
                let (px, py) = (cx + u * rc - v * rs, cy + u * rs + v * rc);
                land(px, py)
                    && !water_near(g, px, py, 0.35)
                    && slope(px, py) < 0.2
                    && super::dry::mesa_fields(&dry, g, px, py).0 < 0.1
                    && super::dry::canyon_k(&dry, g, px, py) < 0.15
                    && !items.iter().any(|it| {
                        px > it.bbox[0]
                            && px < it.bbox[2]
                            && py > it.bbox[1]
                            && py < it.bbox[3]
                            && shape(it, px, py, sd).0 > 0.003
                    })
            };
            let n_s = (len / 0.05).round() as usize;
            let (mut run, mut best) = ((0usize, 0usize), (0usize, 0usize));
            for q in 0..=n_s {
                if ok(q as f64 * 0.05 - len / 2.0) {
                    run = if run.1 == q && q > 0 {
                        (run.0, q + 1)
                    } else {
                        (q, q + 1)
                    };
                    if run.1 - run.0 > best.1 - best.0 {
                        best = run;
                    }
                }
            }
            let (a_lo, a_hi) = (
                best.0 as f64 * 0.05 - len / 2.0,
                (best.1 as f64 - 1.0) * 0.05 - len / 2.0,
            );
            if best.1 == best.0 || a_hi - a_lo < 0.8 {
                continue;
            }
            let (mid, len) = (mid + (a_lo + a_hi) / 2.0, a_hi - a_lo);
            lf.par = [mid, off, bend, len];
            lf.seg = 0.3;
            let id = items.len() as f64;
            let steps = ((len + 0.3) / 0.01).round() as usize;
            let mut line: Vec<[f64; 3]> = Vec::with_capacity(steps + 1);
            for q in 0..=steps {
                let a = q as f64 * 0.01 - (len + 0.3) / 2.0;
                let b = off + bend * a * a + ridge_wob(a, id, sd);
                let (u, v) = (a + mid, b);
                line.push([cx + u * rc - v * rs, cy + u * rs + v * rc, q as f64 * 0.01]);
            }
            let reach = lf.w * 3.0 + TAIL;
            let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
            for p in &line {
                x0 = x0.min(p[0]);
                y0 = y0.min(p[1]);
                x1 = x1.max(p[0]);
                y1 = y1.max(p[1]);
            }
            lf.bbox = [x0 - reach, y0 - reach, x1 + reach, y1 + reach];
            lf.line = line;
            push(&mut items, lf);
        }
        if h2(i, j, s + 11.0) < 0.25 {
            // on the flattest open ground of the region, where its rings can be read (not
            // among mesa or canyon walls): the best of 7 × 7 points within 2 km
            let (mut rx, mut ry, mut best) = (cx, cy, f64::MAX);
            for q in 0..49 {
                let (px, py) = (
                    cx + ((q % 7) as f64 - 3.0) * 0.6,
                    cy + ((q / 7) as f64 - 3.0) * 0.6,
                );
                if !land(px, py) || super::dry::mesa_fields(&dry, g, px, py).0 >= 0.1 {
                    continue;
                }
                // the whole ring on land, clear of the sea and lakes (A2: rings cut by the sea)
                if (0..12).any(|t| {
                    let t = f64::from(t) * std::f64::consts::TAU / 12.0;
                    !land(px + 1.8 * cos(t), py + 1.8 * sin(t))
                }) {
                    continue;
                }
                let rel = field(g, &g.relief, px, py);
                if rel < best {
                    (rx, ry, best) = (px, py, rel);
                }
            }
            if best < 0.3 {
                let mut lf = blank(RING, rx, ry);
                lf.r = 0.6 + 0.5 * h2(i, j, s + 14.0);
                lf.h = 0.035;
                // the crest lines: the two ring crests (cos peaks at 0.625 and 1.25 radii),
                // broken by a point at the flat centre
                for (n, rr) in [0.625, 1.25].into_iter().enumerate() {
                    if n > 0 {
                        lf.line.push([rx, ry, 0.0]);
                    }
                    for q in 0..=180 {
                        let t = q as f64 / 180.0 * std::f64::consts::TAU;
                        // the crest where the ring stands: its wandering radius
                        let rw = (rr - ring_wob(t, items.len() as f64, sd)) * lf.r;
                        lf.line
                            .push([rx + rw * cos(t), ry + rw * sin(t) / 1.15, 0.0]);
                    }
                }
                let reach = lf.r * 1.6 + TAIL;
                lf.bbox = [rx - reach, ry - reach, rx + reach, ry + reach];
                push(&mut items, lf);
            }
        }
    }

    // ice-shaped ground: roches moutonnees and erratics where it is cold or was glaciated
    let s = sd + 880.0;
    for (i, j, x, y) in grid(0.8, s) {
        let ck = smoothc(0.35, 0.5, cold(x, y));
        if ck <= 0.0 || h2(i, j, s + 2.0) > 0.13 * ck || !land(x, y) || slope(x, y) > 0.35 {
            continue;
        }
        if stream_distance(net, x, y, 0.1) < 0.1 {
            continue;
        }
        let mut lf = blank(ROCHE, x, y);
        // (D10 review, 13 Dec, Proposed: taller, so a contour rings them; they were 8 to 14 m
        // and read as pale blobs)
        lf.r = 0.07 + 0.05 * h2(i, j, s + 3.0);
        lf.h = 0.010 + 0.016 * h2(i, j, s + 4.0);
        // the old ice flowed down the land (the 100 m surface, smoothed over 0.5 km)
        let hh = 0.5;
        let gx = field(g, &g.e, x + hh, y) - field(g, &g.e, x - hh, y);
        let gy = field(g, &g.e, x, y + hh) - field(g, &g.e, x, y - hh);
        lf.ang = atan2(-gy, -gx) + (h2(i, j, s + 5.0) - 0.5) * 0.6;
        let reach = lf.r * 4.0;
        lf.bbox = [x - reach, y - reach, x + reach, y + reach];
        push(&mut items, lf);
    }
    let s = sd + 900.0;
    for (i, j, x, y) in grid(0.35, s) {
        let ck = smoothc(0.35, 0.5, cold(x, y));
        if ck <= 0.0 || h2(i, j, s + 2.0) > 0.12 * ck || !land(x, y) || slope(x, y) > 0.3 {
            continue;
        }
        boulders.push([x, y, 2.0 + 4.0 * h2(i, j, s + 3.0)]);
    }

    // drumlins and eskers of the last cold age (v8)
    for lf in super::relics::glacial(g, net, sd) {
        push(&mut items, lf);
    }

    // the index by tile; the cold features first: the valley styles keep gorges and
    // floodplains out from under the glaciers
    tm.tick("rocky desert, ice-shaped ground");
    let cold = super::cold::build(g, net, sd);
    // (a lake lies between the drumlins, never on top of one)
    items.retain(|lf| {
        lf.kind != super::relics::DRUMLIN
            || !cold
                .basins
                .iter()
                .any(|b| hypot(b.x - lf.x, b.y - lf.y) < 0.6 * lf.r + b.a)
    });
    tm.tick("cold features");
    // the rivers sink into canyon country and into their gorges (TRANSMISSION 264, 265), then
    // the valley styles are read again on the lowered rivers
    let v0 = super::valleys::build(g, net, &cold, sd, None);
    tm.tick("valley styles, first");
    // (and, from v8, some larger ones into their own plains, leaving terraces)
    let before: Vec<Vec<f64>> = if g.version >= super::relics::FROM {
        let z = |r: &super::rivers::Reach| r.pts.iter().map(|p| p.z).collect();
        net.reaches.iter().map(z).collect()
    } else {
        Vec::new()
    };
    net.incise(
        g,
        &|ri, i, q| {
            (
                super::dry::canyon_depth(&dry, g, q.x, q.y).max(super::relics::sunk(g, q, sd)),
                super::valleys::gorge_depth(&v0, g, ri, i, q),
            )
        },
        &|q| super::valleys::gorge_rare(&v0, q.x, q.y),
    );
    super::relics::join_sides(g, net, &before, sd);
    tm.tick("rivers sunk");
    // past landslides (a few hold back a river), avalanche tracks, terraces (v8)
    let relics = super::relics::build(g, net, &cold, &before, sd);
    tm.tick("marks of the past");
    // (in canyon country the canyons shape the sides themselves)
    let open = |x: f64, y: f64| super::dry::canyon_depth(&dry, g, x, y) <= 0.0;
    let valleys = super::valleys::build(g, net, &cold, sd, Some(&open));
    tm.tick("valley styles, again");
    let rugged = super::rugged::build(g, sd);
    tm.tick("high mountains");
    let mut lfs = Landforms {
        items,
        boulders,
        valleys,
        cold,
        rugged,
        dry,
        relics,
        nt,
        index: vec![Vec::new(); nt * nt],
        bindex: vec![Vec::new(); nt * nt],
    };
    for (q, lf) in lfs.items.iter().enumerate() {
        let [x0, y0, x1, y1] = lf.bbox;
        let (i0, j0) = (x0.max(0.0) as usize, y0.max(0.0) as usize);
        let (i1, j1) = (
            (x1.max(0.0) as usize).min(nt - 1),
            (y1.max(0.0) as usize).min(nt - 1),
        );
        for tj in j0..=j1.max(j0) {
            for ti in i0..=i1.max(i0) {
                if ti < nt && tj < nt {
                    lfs.index[tj * nt + ti].push(q as u32);
                }
            }
        }
    }
    // boulders on water or on streams are dropped
    let keep: Vec<[f64; 3]> = lfs
        .boulders
        .iter()
        .copied()
        .filter(|b| {
            !water_near(g, b[0], b[1], 0.02) && stream_distance(net, b[0], b[1], 0.03) > 0.02
        })
        .collect();
    lfs.boulders = keep;
    for (q, b) in lfs.boulders.iter().enumerate() {
        let t = lfs.tile_of(b[0], b[1]);
        lfs.bindex[t].push(q as u32);
    }
    tm.tick("index, boulders");
    lfs
}

/// A rock ridge's sideways wobble at `a` km along it (Atlas: 30 px over 200 px).
fn ridge_wob(a: f64, id: f64, sd: f64) -> f64 {
    // plus a quicker, smaller wave (user, 6 Dec: more natural)
    0.15 * (fbm(a / 1.0, id, sd + 1183.0, 2) - 0.5)
        + 0.06 * (fbm(a / 0.18, id + 0.5, sd + 1193.0, 2) - 0.5)
}

/// A ring's radius wanders around it (user, 6 Dec: rings more irregular), as a share of its
/// radius: a slow wave of about ±12% around the ring.
fn ring_wob(t: f64, id: f64, sd: f64) -> f64 {
    0.24 * (fbm(cos(t) * 1.4 + id * 3.7, sin(t) * 1.4, sd + 1186.0, 2) - 0.5)
}

/// How much of ring n stands at angle t (user, 6 Dec: rings breached): the height varies
/// along it, gaps open where a slow noise is low, and one breach is always cut (so the
/// centre drains instead of filling as a pan).
fn ring_keep(t: f64, n: f64, id: f64, sd: f64) -> f64 {
    let (c, s) = (cos(t), sin(t));
    let vary = 0.55 + 0.6 * fbm(c * 2.0 + n * 5.0, s * 2.0 + id, sd + 1187.0, 2);
    let gaps = smoothc(
        0.24,
        0.33,
        fbm(c * 2.6 + n * 9.0, s * 2.6 + id, sd + 1188.0, 2),
    );
    let tb = h2(id, n, sd + 1189.0) * std::f64::consts::TAU;
    let d = (t - tb).rem_euclid(std::f64::consts::TAU);
    let d = d.min(std::f64::consts::TAU - d);
    let breach = smoothc(0.12, 0.3, d);
    (vary * gaps * breach).min(1.0)
}

/// Height of the rocky-desert ridges and rings at a point, km, before the gaps.
fn rkh(lfs: &Landforms, x: f64, y: f64, sd: f64) -> f64 {
    let (ti, tj) = (x.max(0.0) as usize, y.max(0.0) as usize);
    let mut h = 0.0f64;
    for &q in lfs.near(ti, tj) {
        let it = &lfs.items[q as usize];
        if matches!(it.kind, RIDGE | RING) {
            h = h.max(shape(it, x, y, sd).0);
        }
    }
    h
}

/// The shape of one landform at a point, before the water gaps: (height km, bare rock 0 to 1).
fn shape(lf: &Landform, x: f64, y: f64, sd: f64) -> (f64, f64) {
    let [x0, y0, x1, y1] = lf.bbox;
    if x < x0 || x > x1 || y < y0 || y > y1 {
        return (0.0, 0.0);
    }
    let si = lf.id;
    match lf.kind {
        super::relics::DRUMLIN | super::relics::ESKER => (super::relics::shape(lf, x, y, sd), 0.0),
        DIKE | HOGBACK => {
            // nearest point of the line, and the signed distance across it
            let (mut bi, mut bd) = (0, f64::MAX);
            for (q, p) in lf.line.iter().enumerate() {
                let d = (p[0] - x) * (p[0] - x) + (p[1] - y) * (p[1] - y);
                if d < bd {
                    (bi, bd) = (q, d);
                }
            }
            let last = lf.line.len() - 1;
            let (p, pr, nx) = (
                lf.line[bi],
                lf.line[bi.saturating_sub(1)],
                lf.line[(bi + 1).min(last)],
            );
            let (tx, ty) = (nx[0] - pr[0], nx[1] - pr[1]);
            let tl = hypot(tx, ty).max(1e-9);
            let sdist = ((x - p[0]) * -ty + (y - p[1]) * tx) / tl;
            let (along, total) = (p[2], lf.line[last][2]);
            // fading in and out along its length, in segments
            let strength = smoothc(0.0, 0.225, along)
                * smoothc(0.0, 0.225, total - along)
                * smoothc(0.22, 0.48, fbm(along / lf.seg, si * 3.1, sd + 801.0, 2))
                * (0.6 + 0.7 * fbm(along / 0.09, si, sd + 803.0, 2));
            let wv = lf.w * (0.6 + 0.8 * fbm(along / 0.25, si, sd + 807.0, 2));
            let hh = lf.h * strength * (0.85 + 0.3 * fbm(x / 0.05, y / 0.05, sd + 809.0, 2));
            let ad = sdist.abs();
            if lf.kind == DIKE {
                // the bump: fades in over its ends, sags and breaks in a few places, sides
                // uneven; the rock on its crest is a thin line, broken more often than the bump
                let ends = smoothc(0.0, 0.5, along) * smoothc(0.0, 0.5, total - along);
                let sag = 0.45 + 0.85 * fbm(along / 0.6, si, sd + 3780.0, 2);
                let cut = smoothc(0.27, 0.4, fbm(along / lf.seg, si * 3.1, sd + 3781.0, 2));
                let hb = lf.h * ends * sag.min(1.1) * cut;
                let half = lf.w
                    * (0.75 + 0.5 * fbm(along / 0.4, si + 7.0, sd + 3782.0, 2))
                    * if sdist * lf.side > 0.0 { 1.2 } else { 0.85 };
                let rough = 0.85 + 0.3 * fbm(x / 0.07, y / 0.07, sd + 3783.0, 2);
                let bump = hb * exp(-pow(ad / half, 1.7)) * rough;
                let teeth = smoothc(0.4, 0.5, fbm(along / 0.13, si, sd + 3784.0, 2))
                    * smoothc(0.35, 0.6, hb / lf.h);
                let core = 0.014 + 0.012 * fbm(along / 0.1, si, sd + 3785.0, 2);
                let on = 1.0 - smoothc(core * 0.8, core * 1.4, ad);
                return (bump + (0.006 + 0.1 * hb) * teeth * on, teeth * on);
            }
            // a narrow crest on a broad swell, so the ridge rises out of the slope
            let v = if sdist * lf.side >= 0.0 {
                hh * exp(-pow(ad / (wv * 3.2), 1.6))
            } else {
                hh * (0.7 * exp(-pow(ad / (wv * 0.6), 2.5)) + 0.3 * exp(-pow(ad / (wv * 2.2), 2.0)))
            };
            let core = 0.5 * wv;
            let rock = smoothc(0.4, 0.6, hh / lf.h)
                * (1.0 - smoothc(core * 0.8, core * 1.1, ad))
                * smoothc(0.33, 0.43, fbm(x / 0.06, y / 0.06, sd + 811.0, 2));
            (v, rock)
        }
        RIDGE => {
            let (rc, rs) = (cos(lf.ang), sin(lf.ang));
            let (du, dv) = (x - lf.x, y - lf.y);
            let [mid, off, bend, len] = lf.par;
            let a = du * rc + dv * rs - mid;
            if a.abs() > len / 2.0 + 0.2 {
                return (0.0, 0.0);
            }
            let b = -du * rs + dv * rc - off - bend * a * a - ridge_wob(a, si, sd);
            // width and height vary along the ridge (user, 6 Dec: more natural), and the crest
            // is rough
            let wv = lf.w * (0.55 + 0.9 * fbm(a / 0.35, si * 2.3, sd + 1190.0, 2));
            if b.abs() > wv * 3.0 {
                return (0.0, 0.0);
            }
            let end = smoothc(len / 2.0 + 0.15, len / 2.0 - 0.3, a.abs());
            let seg = smoothc(0.32, 0.4, fbm(a / lf.seg, si * 5.0, sd + 1184.0, 2));
            let prof = (1.0 - pow(b.abs() / (wv * 1.6), 1.5)).max(0.0);
            let vary = (0.5 + 1.0 * fbm(a / 0.45, si * 1.7, sd + 1191.0, 2))
                * (0.8 + 0.4 * fbm(x / 0.06, y / 0.06, sd + 1192.0, 2));
            let hh = lf.h * end * seg * prof * vary;
            (hh, smoothc(0.002, 0.008, hh))
        }
        RING => {
            let (dx, dy) = (x - lf.x, (y - lf.y) * 1.15);
            let t = atan2(dy, dx);
            let rr = hypot(dx, dy) / lf.r
                + ring_wob(t, si, sd)
                + 0.06 * (fbm(x / 0.2, y / 0.2, sd + 1185.0, 2) - 0.5);
            if rr > 1.6 {
                return (0.0, 0.0);
            }
            let rings = cos(rr * std::f64::consts::PI * 3.2).max(0.0)
                * smoothc(1.5, 1.1, rr)
                * smoothc(0.15, 0.4, rr);
            // which ring (0 inner, 1 outer): each varies in height and is breached
            let n = if rr < 0.94 { 0.0 } else { 1.0 };
            let hr = lf.h * pow(rings, 2.5) * ring_keep(t, n, si, sd);
            (hr, smoothc(0.003, 0.012, hr))
        }
        TOR => {
            let nd = 0.12 * (fbm(x / 0.045, y / 0.045, sd + 820.0 + si, 2) - 0.5);
            let (mut v, mut rock) = (0.0f64, 0.0f64);
            for kb in &lf.knobs {
                let d = hypot(x - kb[0], y - kb[1]) / kb[2] + nd * 2.0;
                v = v.max(kb[3] * exp(-pow(d.max(0.0), 4.0)));
                rock = rock.max(1.0 - smoothc(0.8, 1.0, d));
            }
            (v, rock)
        }
        INSELBERG => {
            let nd = 0.12 * (fbm(x / 0.045, y / 0.045, sd + 820.0 + si, 2) - 0.5);
            let (ca, sa) = (cos(lf.ang), sin(lf.ang));
            let (dx, dy) = (x - lf.x, y - lf.y);
            let d = hypot(dx * (1.0 + 0.25 * ca), dy * (1.0 + 0.25 * sa)) / lf.r + nd;
            (
                lf.h * exp(-pow(d.max(0.0), 3.0)),
                1.0 - smoothc(0.85, 1.05, d),
            )
        }
        TEPUI => {
            // drawn out along its axis, lobed, cut by deep bays, a rough rim
            let (ca, sa) = (cos(lf.ang), sin(lf.ang));
            let (dx, dy) = (x - lf.x, y - lf.y);
            let el = lf.par[0];
            let (pu, pw) = (dx * ca + dy * sa, -dx * sa + dy * ca);
            let rad = hypot(pu / el.sqrt(), pw * el.sqrt()) / lf.r;
            let mut rr = rad
                + 0.5 * (fbm(x / (lf.r * 0.6), y / (lf.r * 0.6), sd + 2977.0 + si, 2) - 0.5)
                + 0.2 * (fbm(x / (lf.r * 0.2), y / (lf.r * 0.2), sd + 2978.0 + si, 2) - 0.5)
                + 0.05 * (fbm(x / 0.04, y / 0.04, sd + 2979.0, 2) - 0.5);
            let bay = fbm(x / (lf.r * 0.4), y / (lf.r * 0.4), sd + 2981.0 + si, 3);
            rr += 1.3 * smoothc(0.56, 0.72, bay) * smoothc(0.25, 0.7, rad);
            let u = (rr - 1.0) * lf.r;
            if u > lf.h * 2.5 + 0.05 {
                return (0.0, 0.0);
            }
            // the top: rough, with swells of tens of metres and a tilt
            let top = lf.h
                * (1.0
                    + 0.25 * (fbm(x / 0.6, y / 0.6, sd + 2982.0 + si, 3) - 0.5)
                    + 0.15 * pu / (lf.r * el.sqrt()))
                + 0.012 * (fbm(x / 0.12, y / 0.12, sd + 2983.0, 2) - 0.5);
            // a sheer wall of about half the height, then a steep forested talus
            let v = if u <= 0.0 {
                top
            } else {
                top - 0.5 * lf.h * (u / 0.06).min(1.0) - 0.6 * (u - 0.06).max(0.0)
            };
            let wall = smoothc(-0.01, 0.0, u) * (1.0 - smoothc(0.06, 0.08, u));
            // bare sandstone in patches on the top
            let bare = if u <= 0.0 {
                smoothc(0.5, 0.62, fbm(x / 0.15, y / 0.15, sd + 2984.0, 2))
            } else {
                0.0
            };
            (v.max(0.0), wall.max(bare))
        }
        _ => {
            // roche moutonnee: gentle up-ice (u < 0), plucked and steep down-ice; two to three
            // times longer than wide along the old ice flow, with a ragged outline (D10 review,
            // 13 Dec, Proposed: they were nearly round)
            let (ca, sa) = (cos(lf.ang), sin(lf.ang));
            let (dx, dy) = (x - lf.x, y - lf.y);
            let nd = 0.25 * (fbm(x / 0.04, y / 0.04, sd + 885.0 + si, 2) - 0.5);
            let (u, w) = (dx * ca + dy * sa, -dx * sa + dy * ca);
            let pu = if u < 0.0 {
                exp(-pow(u / (lf.r * 2.2), 2.0))
            } else {
                exp(-pow(u / (lf.r * 0.35), 4.0))
            };
            let pw = exp(-pow(w / (lf.r * (0.55 + nd)), 2.0));
            (lf.h * pu * pw, smoothc(0.35, 0.55, pu * pw))
        }
    }
}

/// What the landforms give a point: height, bare rock and boulders, with the water gaps.
pub fn at(lfs: &Landforms, g: &Global, net: &Network, x: f64, y: f64, sd: f64) -> At {
    let (ti, tj) = (x.max(0.0) as usize, y.max(0.0) as usize);
    let (mut add, mut rock) = (0.0f64, 0.0f64);
    let (mut tep, mut trock, mut ttop) = (0.0f64, 0.0f64, 0.0f64);
    let mut desert = false;
    for &q in lfs.near(ti, tj) {
        let it = &lfs.items[q as usize];
        desert |= matches!(it.kind, RIDGE | RING);
        let (v, r) = shape(it, x, y, sd);
        // (a tepui keeps no water gap: its streams rise on it and fall over the rim)
        if it.kind == TEPUI {
            tep = tep.max(v);
            trock = trock.max(r);
            ttop = ttop.max(smoothc(0.3 * it.h, 0.6 * it.h, v));
            continue;
        }
        add = add.max(v);
        rock = rock.max(r);
    }
    // sand tails (Atlas SHD): off the rock, sand gathers behind the first ridge met upwind
    // within 1.3 km, deeper the closer it is (up to 6 m). Nine rays fanned out, averaged, so
    // the tail thins out at its sides and behind the ridge's ends instead of stopping on the
    // wind's line, and cast from a point scattered by up to about 200 m, so its edge wanders
    // (user, 11 Dec: no straight edges between regions)
    let mut tail = 0.0;
    if desert && rock < 0.5 {
        let w0 = lfs.dry.wind(x, y);
        let jx = 0.2 * (fbm(x / 0.45, y / 0.45, sd + 1197.0, 3) - 0.5) * 2.0
            + 0.05 * (fbm(x / 0.1, y / 0.1, sd + 1199.0, 2) - 0.5) * 2.0;
        let jy = 0.2 * (fbm(x / 0.45, y / 0.45, sd + 1198.0, 3) - 0.5) * 2.0
            + 0.05 * (fbm(x / 0.1, y / 0.1, sd + 1199.5, 2) - 0.5) * 2.0;
        let (xs, ys) = (x + jx, y + jy);
        let mut sum = 0.0;
        // (the rays fan out, so the tail widens and frays downwind, as eddies spread the sand)
        for (turn, wt) in [
            (-0.32, 0.3),
            (-0.24, 0.6),
            (-0.16, 0.9),
            (-0.08, 1.0),
            (0.0, 1.0),
            (0.08, 1.0),
            (0.16, 0.9),
            (0.24, 0.6),
            (0.32, 0.3),
        ] {
            let (wx, wy) = (cos(w0 + turn), sin(w0 + turn));
            let mut ds = 0.04;
            let mut best = 0.0f64;
            while ds < TAIL {
                // (the ridge's height, which tapers to its ends, not its rock, which stops)
                let rv = rkh(lfs, xs - wx * ds, ys - wy * ds, sd);
                best = best.max((1.0 - ds / TAIL) * smoothc(0.002, 0.02, rv));
                if rv > 0.02 {
                    break;
                }
                ds += 0.04;
            }
            sum += wt * best / 6.6;
        }
        // (deeper and shallower patches)
        sum *= 0.5 + fbm(x / 0.4, y / 0.4, sd + 1196.0, 2);
        // (and the sand thins out over the last metres to the rock's foot)
        tail = 6.0 * sum * smoothc(0.5, 0.15, rock);
        add += tail / 1000.0;
    }
    if add > 0.0 || rock > 0.0 {
        let open = gap(g, net, x, y, add);
        add *= 1.0 - open;
        rock *= 1.0 - open;
        tail *= 1.0 - open;
    }
    add = add.max(tep);
    rock = rock.max(trock);
    let half = 0.01;
    let boulder = lfs.bindex[lfs.tile_of(x, y)].iter().any(|&q| {
        let b = lfs.boulders[q as usize];
        (b[0] - x).abs() <= half && (b[1] - y).abs() <= half
    });
    At {
        add,
        rock,
        boulder,
        tail,
        tepui: ttop,
    }
}

/// The crest lines to draw: runs of a wall's line that stand at least half its height after the
/// gaps, as (kind, scarp side, points).
pub fn crests(
    lfs: &Landforms,
    g: &Global,
    net: &Network,
    sd: f64,
    bbox: [f64; 4],
) -> Vec<(u8, f64, Vec<[f64; 2]>)> {
    let mut out = Vec::new();
    for lf in &lfs.items {
        if !matches!(lf.kind, DIKE | HOGBACK | RIDGE | RING) {
            continue;
        }
        let [a0, b0, a1, b1] = lf.bbox;
        if a1 < bbox[0] || a0 > bbox[2] || b1 < bbox[1] || b0 > bbox[3] {
            continue;
        }
        let mut run: Vec<[f64; 2]> = Vec::new();
        for p in &lf.line {
            let (v, rk) = shape(lf, p[0], p[1], sd);
            let open = gap(g, net, p[0], p[1], v);
            // a ring's outer crest stands lower (Atlas: the dome's cosine fades outward)
            let keep = if lf.kind == RING { 0.2 } else { 0.5 };
            let on = if lf.kind == DIKE {
                rk * (1.0 - open) > 0.5
            } else {
                v * (1.0 - open) > lf.h * keep
            };
            if on {
                run.push([p[0], p[1]]);
            } else {
                if run.len() > 4 {
                    out.push((lf.kind, lf.side, std::mem::take(&mut run)));
                }
                run.clear();
            }
        }
        if run.len() > 4 {
            out.push((lf.kind, lf.side, run));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::global::{self, Fabric};
    use crate::worldgen::{biomes, rivers, world};

    // a cold, varied world: walls, knobs and ice-shaped ground
    const CODE: &str = "G2_S30_R3_T6_P1100_C1_W2_Acollision_D0.6_Y0.5";

    /// Water first (design, "Landforms that break the slope"): no stream and no drainage line
    /// is blocked. Every stream line point and every 100 m drainage line of `GAP_AREA` or more,
    /// sampled every 5 m inside a landform's reach, carries no landform height at all.
    #[test]
    fn landforms_block_no_water() {
        let ws = world::WorldSettings::parse(CODE).unwrap();
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let sd = ws.seed * 101.0;
        let g = global::build(&w, ws.size_km, sd, Fabric::Strike);
        let mut net = rivers::trace(&g, sd);
        let lf = place(&g, &mut net, sd);
        assert!(
            lf.items.iter().any(|it| matches!(it.kind, DIKE | HOGBACK)),
            "{CODE}: no walls placed"
        );
        let inside = |x: f64, y: f64| {
            lf.items.iter().any(|it| {
                let b = it.bbox;
                x >= b[0] && x <= b[2] && y >= b[1] && y <= b[3]
            })
        };
        let (mut blocked, mut crossings) = (0, 0);
        let mut check = |ax: f64, ay: f64, bx: f64, by: f64| {
            let steps = (hypot(bx - ax, by - ay) / 0.005).ceil().max(1.0) as usize;
            for q in 0..=steps {
                let t = q as f64 / steps as f64;
                let (x, y) = (ax + (bx - ax) * t, ay + (by - ay) * t);
                if !inside(x, y) {
                    continue;
                }
                // the raw shape there: does a landform stand on this line before its gap?
                let raw = lf
                    .items
                    .iter()
                    .map(|it| shape(it, x, y, sd).0)
                    .fold(0.0, f64::max);
                if raw > 0.001 {
                    crossings += 1;
                }
                if at(&lf, &g, &net, x, y, sd).add > 0.0 {
                    blocked += 1;
                    eprintln!("{CODE}: water blocked at ({x:.3}, {y:.3}) km");
                }
            }
        };
        for r in &net.reaches {
            for s in r.pts.windows(2) {
                check(s[0].x, s[0].y, s[1].x, s[1].y);
            }
        }
        let gk = g.m / 1000.0;
        for k in 0..g.n * g.n {
            let d = g.down[k];
            if d < 0 || f64::from(g.area[k]) < GAP_AREA || g.sea[k] != 0 {
                continue;
            }
            let d = d as usize;
            let c = |q: usize| (((q % g.n) as f64 + 0.5) * gk, ((q / g.n) as f64 + 0.5) * gk);
            let ((ax, ay), (bx, by)) = (c(k), c(d));
            check(ax, ay, bx, by);
        }
        assert!(
            crossings > 0,
            "{CODE}: no landform crosses any water: the check checks nothing"
        );
        assert_eq!(
            blocked, 0,
            "{CODE}: {blocked} water points blocked by landforms"
        );
    }

    /// Landforms stand: every wall keeps crests, every knob rises, and placement repeats.
    #[test]
    fn landforms_stand_and_repeat() {
        let ws = world::WorldSettings::parse(CODE).unwrap();
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let sd = ws.seed * 101.0;
        let g = global::build(&w, ws.size_km, sd, Fabric::Strike);
        let mut net = rivers::trace(&g, sd);
        let a = place(&g, &mut net, sd);
        let b = place(&g, &mut net, sd);
        assert_eq!(a.items.len(), b.items.len(), "{CODE}: placement differs");
        assert_eq!(a.boulders, b.boulders, "{CODE}: boulders differ");
        let size = g.n as f64 * gk(&g);
        assert!(
            !crests(&a, &g, &net, sd, [0.0, 0.0, size, size]).is_empty(),
            "{CODE}: no wall keeps a crest"
        );
        for it in a
            .items
            .iter()
            .filter(|it| !matches!(it.kind, DIKE | HOGBACK | RIDGE | RING))
        {
            let top = if it.kind == TOR {
                it.knobs
                    .iter()
                    .map(|k| shape(it, k[0], k[1], sd).0)
                    .fold(0.0, f64::max)
            } else {
                shape(it, it.x, it.y, sd).0
            };
            assert!(
                top > 0.4 * it.h,
                "{CODE}: {} at ({:.2}, {:.2}) does not rise ({top} km)",
                NAMES[it.kind as usize],
                it.x,
                it.y
            );
        }
    }

    fn gk(g: &Global) -> f64 {
        g.m / 1000.0
    }
}
