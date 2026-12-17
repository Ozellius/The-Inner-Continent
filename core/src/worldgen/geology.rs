//! The geology model (user, 6 Dec, TRANSMISSION 279): one geological reading of the world,
//! built once at the end of the 100 m pass, that every landform block reads, so landforms
//! follow the rock and what lies on it instead of each deciding alone from a few samples.
//!
//! **Bedrock:** the share of each rock (crystalline, limestone, soft beds, volcanic) around each
//! point, read over about 300 m, so a landform fades across a rock contact instead of stepping
//! at the 100 m cells. The bedding (strike and dip) is the global pass's fabric.
//!
//! **Deposits** laid on the bedrock by what happened there (0 to 1, thickness-like):
//! - volcanic apron: ash, tuff and lahar debris around each vent, out to about twice its
//!   radius, thick around young vents, thinner around dormant ones, mostly worn away around
//!   extinct ones;
//! - glacial till: where the ice of the last cold age lay on gentle ground;
//! - alluvium: valley floors, within a few metres of a river draining 2 km² or more;
//! - coastal plain: low ground (under about 12 m) near the sea.
//!
//! **Base level:** the height above the water the ground drains to (sea, lake, or a river
//! draining 2 km² or more), km. Karst needs the water table well below the surface; valley
//! floors sit close to it.
//!
//! **Rules** (`allow`): which landform may form on what, as a smooth factor 0 to 1, in one
//! table (Proposed values, see `allow`).

use super::js::smoothc;
use super::noise::fbm;

/// Land cells draining at least this much are a base level, km².
const BASE_AREA: f64 = 2.0;

/// The geology at the 100 m cells.
#[derive(serde::Serialize, serde::Deserialize, Clone, Default)]
pub struct Geology {
    n: usize,
    gk: f64,
    /// Rock shares over about 300 m: crystalline, limestone, soft, volcanic.
    share: [Vec<f32>; 4],
    ash: Vec<f32>,
    till: Vec<f32>,
    alluvium: Vec<f32>,
    coastal: Vec<f32>,
    /// Height above the base level, km.
    hand: Vec<f32>,
    /// Height above the water table that big water holds, km (see `big_water_table`).
    above: Vec<f32>,
}

/// A river this wide (m) sets the level of the country's groundwater.
const BIG_W: f64 = 10.0;
/// How the water table rises away from big water, km per km (Proposed).
const TABLE_RISE: f64 = 0.003;
/// How far big water holds the table up, km.
const TABLE_REACH: f64 = 10.0;

/// The water table that big water holds under the country around, km: the level of the nearest
/// sea or big river (a braided river always is one), rising slowly with the distance from it;
/// none (far below) beyond `TABLE_REACH`. Limestone hardly above it holds water to its surface,
/// so nothing sinks there (user, 17 Dec: dolines need some height over big water, which may be
/// 10 km away).
pub fn big_water_table(n: usize, gk: f64, e: &[f32], sea: &[u8], q: &[f32]) -> Vec<f64> {
    // (distance km, level km) of the nearest big water
    let mut z: Vec<(f64, f64)> = (0..n * n)
        .map(|k| {
            if sea[k] != 0 {
                (0.0, 0.0)
            } else if super::global::channel_width(f64::from(q[k])) >= BIG_W {
                (0.0, f64::from(e[k]))
            } else {
                (1e9, 0.0)
            }
        })
        .collect();
    let (a, b) = (gk, gk * std::f64::consts::SQRT_2);
    for back in [false, true] {
        for s in 0..n * n {
            let k = if back { n * n - 1 - s } else { s };
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            let f: i64 = if back { 1 } else { -1 };
            for (di, dj, c) in [(f, 0, a), (0, f, a), (-1, f, b), (1, f, b)] {
                let (u, v) = (i + di, j + dj);
                if u >= 0 && v >= 0 && u < n as i64 && v < n as i64 {
                    let o = z[v as usize * n + u as usize];
                    if o.0 + c < z[k].0 {
                        z[k] = (o.0 + c, o.1);
                    }
                }
            }
        }
    }
    z.iter()
        .map(|&(d, l)| {
            if d > TABLE_REACH {
                -9.0
            } else {
                l + TABLE_RISE * d
            }
        })
        .collect()
}

/// The geology at one point.
#[derive(Clone, Copy, Debug, Default)]
pub struct Geo {
    pub crystalline: f64,
    pub limestone: f64,
    pub soft: f64,
    pub volcanic: f64,
    pub ash: f64,
    pub till: f64,
    pub alluvium: f64,
    pub coastal: f64,
    /// Height above the base level, km.
    pub hand: f64,
    /// Height above the water table held by big water, km.
    pub above: f64,
}

/// The landforms the rules cover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Feature {
    Badlands,
    Mesa,
    Canyon,
    Doline,
    TowerKarst,
    MultiConvex,
}

/// How far a landform may form on this geology, 0 to 1 (Proposed, user 6 Dec):
/// - badlands: bare soft beds only; not under a volcanic apron (coarse, permeable ash and
///   debris) nor under glacial till;
/// - mesas: flat-lying soft beds or limestone, not under an apron or till;
/// - canyons: limestone and soft beds (crystalline a third), not under an apron;
/// - dolines: limestone with the water table at least 12 m down (full from 30 m), standing at
///   least 30 m (full from 65 m) above the level of big water within some 10 km, not under
///   an apron, rarer under till;
/// - tower karst: limestone, not under an apron.
pub fn allow(f: Feature, s: &Geo) -> f64 {
    let no_ash = 1.0 - smoothc(0.2, 0.6, s.ash);
    let no_till = 1.0 - smoothc(0.3, 0.7, s.till);
    match f {
        Feature::Badlands => s.soft * no_ash * no_till,
        Feature::Mesa => (s.soft + s.limestone).min(1.0) * no_ash * no_till,
        Feature::Canyon => (s.limestone + s.soft + 0.35 * s.crystalline).min(1.0) * no_ash,
        Feature::Doline => {
            s.limestone
                * smoothc(0.012, 0.03, s.hand)
                * smoothc(0.03, 0.065, s.above)
                * no_ash
                * (1.0 - 0.6 * smoothc(0.3, 0.7, s.till))
        }
        Feature::TowerKarst => s.limestone * no_ash,
        // multi-convex hills (2c-4g): deep weathering of any rock but limestone (Atlas jgK)
        Feature::MultiConvex => 1.0 - s.limestone,
    }
}

/// A box blur of radius `r` cells on an n × n grid (rows, then columns).
fn blur(v: &[f32], n: usize, r: usize) -> Vec<f32> {
    let mut t = vec![0f32; v.len()];
    for j in 0..n {
        for i in 0..n {
            let (a, b) = (i.saturating_sub(r), (i + r).min(n - 1));
            t[j * n + i] = v[j * n + a..=j * n + b].iter().sum::<f32>() / (b - a + 1) as f32;
        }
    }
    let mut o = vec![0f32; v.len()];
    for j in 0..n {
        let (a, b) = (j.saturating_sub(r), (j + r).min(n - 1));
        for i in 0..n {
            o[j * n + i] = (a..=b).map(|q| t[q * n + i]).sum::<f32>() / (b - a + 1) as f32;
        }
    }
    o
}

impl Geology {
    /// No geology (an empty model; `at` gives zeros).
    pub fn none() -> Geology {
        Geology::default()
    }

    /// The model for a world at 100 m.
    #[allow(clippy::too_many_arguments)]
    pub fn build(
        n: usize,
        gk: f64,
        e: &[f32],
        sea: &[u8],
        lith: &[u8],
        lake: &[u8],
        relief: &[f32],
        ice: &[f32],
        down: &[i32],
        area: &[f32],
        q: &[f32],
        vents: &[super::volcano::Vent],
    ) -> Geology {
        let nn = n * n;
        // bedrock shares over about 300 m (two passes of a 100 m box)
        let share = std::array::from_fn(|r| {
            let ind: Vec<f32> = (0..nn)
                .map(|k| f32::from(u8::from(lith[k] == r as u8 && sea[k] == 0)))
                .collect();
            blur(&blur(&ind, n, 1), n, 1)
        });
        // the volcanic apron
        let mut ash = vec![0f32; nn];
        for v in vents {
            let thick = match v.age {
                0 => 1.0,
                1 => 0.75,
                _ => 0.35,
            };
            let reach = 2.0 * v.r;
            let (i0, i1) = (
                ((v.x - reach) / gk).floor().max(0.0) as usize,
                (((v.x + reach) / gk).ceil().max(0.0) as usize).min(n),
            );
            let (j0, j1) = (
                ((v.y - reach) / gk).floor().max(0.0) as usize,
                (((v.y + reach) / gk).ceil().max(0.0) as usize).min(n),
            );
            for j in j0..j1 {
                for i in i0..i1 {
                    let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
                    let d = (x - v.x).hypot(y - v.y);
                    let a = thick * smoothc(reach, 0.9 * v.r, d);
                    let k = j * n + i;
                    if sea[k] == 0 {
                        ash[k] = ash[k].max(a as f32);
                    }
                }
            }
        }
        let ash = blur(&ash, n, 1);
        // the height above the base level: follow the drainage down to the sea, a lake or a
        // river draining `BASE_AREA` or more
        let is_base = |k: usize| sea[k] != 0 || lake[k] != 0 || f64::from(area[k]) >= BASE_AREA;
        let mut base = vec![u32::MAX; nn];
        let mut path = Vec::new();
        for s in 0..nn {
            if base[s] != u32::MAX {
                continue;
            }
            let mut c = s;
            path.clear();
            let found = loop {
                if base[c] != u32::MAX {
                    break base[c];
                }
                if is_base(c) || down[c] < 0 || path.len() > nn {
                    break c as u32;
                }
                path.push(c);
                c = down[c] as usize;
            };
            base[c] = found;
            for &p in &path {
                base[p] = found;
            }
        }
        let hand: Vec<f32> = (0..nn)
            .map(|k| (e[k] - e[base[k] as usize].max(0.0)).max(0.0))
            .collect();
        let above: Vec<f32> = big_water_table(n, gk, e, sea, q)
            .iter()
            .zip(e)
            .map(|(&z, &e)| (f64::from(e) - z).clamp(0.0, 9.0) as f32)
            .collect();
        // glacial till: the last cold age's ice on gentle ground
        let till: Vec<f32> = (0..nn)
            .map(|k| {
                if sea[k] != 0 {
                    0.0
                } else {
                    (f64::from(ice[k]) * smoothc(0.3, 0.1, f64::from(relief[k]))) as f32
                }
            })
            .collect();
        // alluvium: near the level of a real river
        let alluvium: Vec<f32> = (0..nn)
            .map(|k| {
                let b = base[k] as usize;
                if sea[k] != 0 || lake[k] != 0 || (sea[b] != 0 && f64::from(area[k]) < BASE_AREA) {
                    0.0
                } else {
                    smoothc(0.008, 0.002, f64::from(hand[k])) as f32
                }
            })
            .collect();
        let alluvium = blur(&alluvium, n, 1);
        // the coastal plain: low ground near the sea
        let near_sea = {
            let s: Vec<f32> = sea.iter().map(|&v| f32::from(v)).collect();
            blur(&blur(&s, n, 6), n, 6)
        };
        let coastal: Vec<f32> = (0..nn)
            .map(|k| {
                if sea[k] != 0 {
                    0.0
                } else {
                    (smoothc(0.012, 0.004, f64::from(e[k]))
                        * smoothc(0.0, 0.02, f64::from(near_sea[k]))) as f32
                }
            })
            .collect();
        Geology {
            n,
            gk,
            share,
            ash,
            till,
            alluvium,
            coastal,
            hand,
            above,
        }
    }

    /// The height above the base level at a 100 m cell, km.
    pub fn hand_at(&self, k: usize) -> f32 {
        self.hand.get(k).copied().unwrap_or(0.0)
    }

    /// The geology at (x, y), km, read smoothly (bilinear).
    pub fn at(&self, x: f64, y: f64) -> Geo {
        if self.n == 0 {
            return Geo::default();
        }
        let n = self.n;
        let fx = (x / self.gk - 0.5).clamp(0.0, n as f64 - 1.0);
        let fy = (y / self.gk - 0.5).clamp(0.0, n as f64 - 1.0);
        let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
        let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
        let r = |v: &[f32]| {
            let a = f64::from(v[y0 * n + x0]) * (1.0 - tx) + f64::from(v[y0 * n + x1]) * tx;
            let b = f64::from(v[y1 * n + x0]) * (1.0 - tx) + f64::from(v[y1 * n + x1]) * tx;
            a * (1.0 - ty) + b * ty
        };
        Geo {
            crystalline: r(&self.share[0]),
            limestone: r(&self.share[1]),
            soft: r(&self.share[2]),
            volcanic: r(&self.share[3]),
            ash: r(&self.ash),
            till: r(&self.till),
            alluvium: r(&self.alluvium),
            coastal: r(&self.coastal),
            hand: r(&self.hand),
            above: r(&self.above),
        }
    }
}

/// The kind of soft beds (Proposed, user 6 Dec: soft beds come in kinds that colour the
/// badlands): 0 clay and shale (grey and cream), 1 marl (pink and cream), 2 red beds of
/// sandstone and siltstone (red and ochre). A slow field, so one badland country keeps one
/// family of colours and changes over kilometres; red beds only in hot arid country (iron
/// oxidised in dry ground), clay where wetter, marl in cool basins. Returns the three weights.
pub fn soft_beds(x: f64, y: f64, t: f64, p: f64, sd: f64) -> [f64; 3] {
    let n = |o: f64| fbm(x / 7.0, y / 7.0, sd + o, 3);
    // red beds need a hot, arid basin (iron oxidised in dry ground); under about 450 mm of
    // rain the beds stay grey or cream clay and shale, marl in cool basins
    let clay = n(1170.0) + 0.2 * smoothc(380.0, 550.0, p);
    let marl = n(1171.0) + 0.25 * smoothc(10.0, 4.0, t) * smoothc(350.0, 600.0, p);
    let red = n(1172.0) + 0.35 * smoothc(12.0, 18.0, t) * smoothc(450.0, 280.0, p)
        - 0.3 * smoothc(400.0, 520.0, p);
    [clay, marl, red]
}

/// Crystalline rock that is schist or gneiss rather than granite (E5 review, 14 Dec; Proposed):
/// the crystalline ground splits into regions of about 5 to 15 km, more often foliated where
/// the world's fabric is clear (deformed belts), with ragged, unblended borders. Read by the
/// drawing, which gives schist its own ink and foliation along the strike (design "Terrain
/// personality": foliated dark schist, fine hatching).
pub fn schist(g: &super::global::Global, x: f64, y: f64, sd: f64) -> bool {
    let gk = g.m / 1000.0;
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    let fab =
        super::cover::lin(&g.fab_c, g.n, fx, fy).hypot(super::cover::lin(&g.fab_s, g.n, fx, fy));
    let v = fbm(x / 8.0, y / 8.0, sd + 2990.0, 3)
        + 0.12 * (fbm(x / 0.6, y / 0.6, sd + 2991.0, 2) - 0.5)
        + 0.15 * smoothc(0.2, 0.7, fab);
    v > 0.63
}

/// The rock at a point: the 100 m cell's rock read at a point jittered by up to about 150 m
/// (two scales), so the borders, set on the 100 m grid, are ragged instead of running along
/// the cells' straight edges (review fault, 14 Dec: they showed as straight lines in the
/// drawing and in the 20 m texture).
pub fn rock_at(g: &super::global::Global, x: f64, y: f64, sd: f64) -> u8 {
    let n = g.n;
    let gk = g.m / 1000.0;
    let jx = x
        + 0.2 * (fbm(x / 0.4, y / 0.4, sd + 520.0, 3) - 0.5) * 2.0
        + 0.05 * (fbm(x / 0.1, y / 0.1, sd + 2992.0, 2) - 0.5) * 2.0;
    let jy = y
        + 0.2 * (fbm(x / 0.4 + 3.0, y / 0.4, sd + 521.0, 3) - 0.5) * 2.0
        + 0.05 * (fbm(x / 0.1 + 3.0, y / 0.1, sd + 2993.0, 2) - 0.5) * 2.0;
    let gi = ((jx / gk).floor().max(0.0) as usize).min(n - 1);
    let gj = ((jy / gk).floor().max(0.0) as usize).min(n - 1);
    g.lith[gj * n + gi]
}
