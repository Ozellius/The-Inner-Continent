//! Landscape units (user, 13 Dec, TRANSMISSION 345; values Proposed).
//!
//! Before, every landform decided alone from its own thresholds on a few smooth fields (rock
//! share, rain, warmth), so landforms showed up where they did not belong (tower karst on a
//! 1,200 m limestone ridge) and their borders were climate lines, straight where those fields
//! are smooth. Here the land is cut once, on the 100 m pass, into regions that follow the
//! drainage: each stretch of stream (a link, split every few km) with all the slopes that drain
//! straight into it, both banks together. Borders run along divides and valley floors, as
//! landscapes do. Each region gets one terrain style from its mean conditions: the climate at
//! its real height (not the world sheet's coarse ground), its rock, relief and height above
//! the regional base level. The landform builders then ask the region (`share`): tower karst
//! only in a tower-karst plain, rainforest domes only in dome country, and so on.
//!
//! Each region's threshold wavers a little (its own draw), so marginal regions go either way
//! and rare units turn up now and then (user, 12 Dec: keep oddities).

use super::global::Global;
use super::js::smoothc;
use super::noise::{fbm, h2};

/// The terrain styles.
pub const PLAIN: u8 = 0;
/// Eroded mountains: water-cut ridges and valleys, no other style.
pub const MOUNTAIN: u8 = 1;
/// Tower karst: towers over a low plain, limestone under hot, heavy rain, near base level.
pub const TOWER: u8 = 2;
/// Karst upland: limestone plateaus and ridges (dolines, dry valleys, cliffs), no towers.
pub const KARST: u8 = 3;
/// Rainforest dome country: deep-weathered low hills packed side by side.
pub const DOMES: u8 = 4;
/// Canyon country: a dry raised plateau cut by canyons, with mesas.
pub const CANYON: u8 = 5;
/// Badlands: dry soft beds broken into gullies.
pub const BADLAND: u8 = 6;
/// Glacial country: under ice now or in the last cold age.
pub const GLACIAL: u8 = 7;
/// Volcanic country.
pub const VOLCANIC: u8 = 8;
/// Cold plain: permafrost lowland.
pub const COLDPLAIN: u8 = 9;

pub const NAMES: [&str; 10] = [
    "plain",
    "mountain",
    "tower karst",
    "karst upland",
    "rainforest domes",
    "canyon country",
    "badlands",
    "glacial",
    "volcanic",
    "cold plain",
];

/// A stream starts its own region from this drainage area, km².
const LINK_AREA: f32 = 6.0;
/// A stretch of stream longer than this, cells, is split into several regions.
const LINK_CELLS: u32 = 35;
/// The regional base level: rivers draining this much, km², or the sea.
const BASE2_AREA: f32 = 80.0;

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct Units {
    n: usize,
    gk: f64,
    sd: f64,
    /// Per 100 m cell: the terrain style, and the region.
    pub kind: Vec<u8>,
    pub region: Vec<u32>,
    /// Per 100 m cell: how flat the land is, 0 to 1 (1 under 20 m of relief): there the
    /// regions' borders, drawn by the drainage, come out straight, so they waver more.
    flat: Vec<f32>,
}

impl Units {
    fn cell(&self, x: f64, y: f64) -> Option<usize> {
        if self.n == 0 {
            return None;
        }
        let i = ((x / self.gk).floor() as i64).clamp(0, self.n as i64 - 1) as usize;
        let j = ((y / self.gk).floor() as i64).clamp(0, self.n as i64 - 1) as usize;
        Some(j * self.n + i)
    }

    /// The style at (x, y). The border is read at a point moved by up to about 120 m, so it
    /// does not show the 100 m cells.
    pub fn kind_at(&self, x: f64, y: f64) -> u8 {
        let (wx, wy) = self.warp(x, y);
        self.cell(wx, wy).map_or(PLAIN, |k| self.kind[k])
    }

    fn warp(&self, x: f64, y: f64) -> (f64, f64) {
        // on flat land a wider sway (about 1.4 km at 2.5 km and 3 km at 6 km): a border
        // between two drainage regions crossing a plain runs dead straight (Q7, Mangrove G2
        // 70 15)
        let wide = self
            .cell(x, y)
            .and_then(|k| self.flat.get(k))
            .map_or(0.0, |&f| f64::from(f));
        let (mut wx, mut wy) = (
            x + 0.24 * (fbm(x / 0.35, y / 0.35, self.sd + 2101.0, 3) - 0.5),
            y + 0.24 * (fbm(x / 0.35, y / 0.35, self.sd + 2102.0, 3) - 0.5),
        );
        if wide > 0.0 {
            wx = wx
                + wide * 1.4 * (fbm(x / 2.5, y / 2.5, self.sd + 2103.0, 3) - 0.5)
                + wide * 6.0 * (fbm(x / 6.0, y / 6.0, self.sd + 2105.0, 2) - 0.5);
            wy = wy
                + wide * 1.4 * (fbm(x / 2.5, y / 2.5, self.sd + 2104.0, 3) - 0.5)
                + wide * 6.0 * (fbm(x / 6.0, y / 6.0, self.sd + 2106.0, 2) - 0.5);
        }
        (wx, wy)
    }

    /// How far (x, y) lies in a region of style `kind`, 0 to 1: the style's share of the four
    /// cells around the (moved) point, blended, so a landform fades out over about 100 m at
    /// its region's border instead of stopping on a cell edge. With no units (an empty model),
    /// 1 everywhere: the landforms keep their own rules.
    pub fn share(&self, kind: u8, x: f64, y: f64) -> f64 {
        self.share_in(1 << kind, x, y)
    }

    /// `share` for a set of styles (`set`).
    pub fn share_in(&self, mask: u16, x: f64, y: f64) -> f64 {
        if self.n == 0 {
            return 1.0;
        }
        let (wx, wy) = self.warp(x, y);
        let n = self.n;
        let fx = (wx / self.gk - 0.5).clamp(0.0, n as f64 - 1.0);
        let fy = (wy / self.gk - 0.5).clamp(0.0, n as f64 - 1.0);
        let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
        let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
        let v = |i: usize, j: usize| f64::from(u8::from(mask & (1 << self.kind[j * n + i]) != 0));
        let a = v(x0, y0) * (1.0 - tx) + v(x1, y0) * tx;
        let b = v(x0, y1) * (1.0 - tx) + v(x1, y1) * tx;
        a * (1.0 - ty) + b * ty
    }
}

/// A set of styles, one bit each.
pub const fn set(kinds: &[u8]) -> u16 {
    let mut m = 0u16;
    let mut i = 0;
    while i < kinds.len() {
        m |= 1 << kinds[i];
        i += 1;
    }
    m
}

/// Where each landform may stand: tower karst and rainforest domes only in their own country
/// (the incoherence the units were made for); canyons and badlands anywhere but in styles that
/// contradict them (a canyon rim may run on from canyon country into the mountains beside it).
pub const TOWER_IN: u16 = set(&[TOWER]);
pub const DOMES_IN: u16 = set(&[DOMES]);
pub const CANYON_IN: u16 = set(&[PLAIN, MOUNTAIN, KARST, CANYON, BADLAND, VOLCANIC]);
pub const BADLAND_IN: u16 = set(&[PLAIN, MOUNTAIN, CANYON, BADLAND]);
/// Ravined edges of wet plateaus (E13): never mountains, domes or towers.
pub const RAVINE_IN: u16 = set(&[PLAIN, KARST, CANYON, BADLAND]);

impl Units {
    /// How far (x, y) lies among the styles of `mask`, read over a disc of about 400 m, so a
    /// landform thins out over a few hundred metres at a border (scattered outliers) rather
    /// than along the border line. With no units, 1 everywhere.
    pub fn share_soft(&self, mask: u16, x: f64, y: f64) -> f64 {
        self.disc(mask, x, y)
    }

    /// `k` (0 or more) times `share_soft`, which reads some thirty noises: not where `k` is 0.
    pub fn times_soft(&self, k: f64, mask: u16, x: f64, y: f64) -> f64 {
        if k == 0.0 {
            return 0.0;
        }
        k * self.disc(mask, x, y)
    }

    fn disc(&self, mask: u16, x: f64, y: f64) -> f64 {
        if self.n == 0 {
            return 1.0;
        }
        const R: f64 = 0.4;
        let mut s = self.share_in(mask, x, y);
        for q in 0..8 {
            let a = f64::from(q) * std::f64::consts::FRAC_PI_4;
            s += self.share_in(mask, x + R * libm::cos(a), y + R * libm::sin(a));
        }
        s / 9.0
    }
}

/// What a cell offers each style, 0 to 1 (and its relief, km), from the conditions at the
/// cell: the climate at its own height, rock, relief, and height above the regional base.
struct Offer {
    tower: f64,
    karst: f64,
    domes: f64,
    canyon: f64,
    badland: f64,
    glacial: f64,
    volcanic: f64,
    cold: f64,
    rel: f64,
}

fn offer(g: &Global, k: usize, above_base: f64) -> Offer {
    let n = g.n;
    let gk = g.m / 1000.0;
    let (x, y) = (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
    let geo = g.geo.at(x, y);
    let e = f64::from(g.e[k]);
    // the warmth at the cell's own height (g.t is at the world sheet's coarse ground)
    let t = f64::from(g.t[k]) - 6.5 * (e - f64::from(g.t_at[k]));
    let p = f64::from(g.p_eff[k]);
    let rel = f64::from(g.relief[k]);
    let no_ash = 1.0 - smoothc(0.2, 0.6, geo.ash);
    let no_till = 1.0 - smoothc(0.3, 0.7, geo.till);
    let lime = geo.limestone * no_ash;
    let warm_wet = smoothc(16.0, 21.0, t) * smoothc(1100.0, 1700.0, p);
    // towers stand over a low plain: within about 250 m of the regional base level
    let low = smoothc(0.3, 0.12, above_base);
    let tower = lime * warm_wet * low;
    let karst = lime * (1.0 - 0.8 * tower);
    let domes = smoothc(19.0, 23.0, t)
        * smoothc(1400.0, 2000.0, p)
        * smoothc(0.7, 0.3, rel)
        * (1.0 - geo.limestone);
    let canyon = smoothc(520.0, 320.0, p)
        * (geo.limestone + geo.soft + 0.35 * geo.crystalline).min(1.0)
        * no_ash
        * smoothc(0.12, 0.3, rel)
        * smoothc(-1.0, 5.0, t)
        * no_till
        * smoothc(0.8, 1.4, e + 0.3 * rel);
    let badland = geo.soft
        * no_ash
        * no_till
        * smoothc(700.0, 350.0, p)
        * smoothc(0.04, 0.2, rel)
        // (none in frost country, as canyons: frost and soil creep smear the gullies)
        * smoothc(-2.0, 3.0, t)
        * (1.0 - smoothc(0.15, 0.3, canyon));
    // the ground the glaciers carved, or left till on (not the whole extent of the last cold
    // age's ice, which reached over slopes it never shaped)
    let glacial = f64::from(g.glac[k]).max(geo.till);
    let cold = smoothc(-1.5, -5.0, t) * smoothc(0.6, 0.25, rel);
    Offer {
        tower,
        karst,
        domes,
        canyon,
        badland,
        glacial,
        volcanic: geo.volcanic,
        cold,
        rel,
    }
}

/// The units of a world's 100 m pass.
pub fn build(g: &Global, sd: f64) -> Units {
    // (debug: UNITS_OFF=1 builds no units, so every landform keeps its own rules)
    if std::env::var("UNITS_OFF").is_ok() {
        return Units::default();
    }
    let n = g.n;
    let nn = n * n;
    let gk = g.m / 1000.0;
    let land = |k: usize| g.sea[k] == 0;
    // cells from upstream to downstream (drainage area only grows downstream)
    let mut order: Vec<usize> = (0..nn).filter(|&k| land(k)).collect();
    order.sort_by(|&a, &b| g.area[a].total_cmp(&g.area[b]).then(a.cmp(&b)));
    // the regional base level and each cell's height above it
    let mut base2 = vec![u32::MAX; nn];
    for &k in order.iter().rev() {
        let d = g.down[k];
        base2[k] = if g.area[k] >= BASE2_AREA || d < 0 || !land(d as usize) {
            k as u32
        } else {
            base2[d as usize]
        };
    }
    let above = |k: usize| {
        let b = base2[k] as usize;
        f64::from(g.e[k] - g.e[b].max(0.0)).max(0.0)
    };
    // stream links: a new region at every stream head and junction, and every few km
    let chan = |k: usize| land(k) && g.area[k] >= LINK_AREA;
    let mut ups = vec![0u8; nn];
    let mut parent = vec![u32::MAX; nn];
    for &k in &order {
        let d = g.down[k];
        if chan(k) && d >= 0 && chan(d as usize) {
            let d = d as usize;
            ups[d] = ups[d].saturating_add(1);
            parent[d] = k as u32;
        }
    }
    let mut region = vec![u32::MAX; nn];
    let mut run = vec![0u32; nn];
    let mut next = 0u32;
    for &k in &order {
        if !chan(k) {
            continue;
        }
        let p = parent[k];
        if ups[k] == 1 && run[p as usize] < LINK_CELLS {
            region[k] = region[p as usize];
            run[k] = run[p as usize] + 1;
        } else {
            region[k] = next;
            next += 1;
        }
    }
    // every other cell joins the stretch it drains into; one that reaches no stream (a short
    // slope to the sea or the map edge) joins its outlet's own region
    for &k in order.iter().rev() {
        if region[k] != u32::MAX {
            continue;
        }
        let d = g.down[k];
        if d >= 0 && land(d as usize) && region[d as usize] != u32::MAX {
            region[k] = region[d as usize];
        } else {
            region[k] = next;
            next += 1;
        }
    }
    // each region's mean offer
    let nr = next as usize;
    let mut sum = vec![[0f64; 10]; nr];
    let mut phys = vec![0u8; nn];
    for &k in &order {
        let o = offer(g, k, above(k));
        // ice and volcanoes are facts of the cell, not of its whole region (a valley under a
        // glaciated ridge is not glacial country): they are kept per cell, and the region's
        // style comes from its other cells
        if o.volcanic > 0.5 {
            phys[k] = VOLCANIC;
            continue;
        }
        if o.glacial > 0.45 {
            phys[k] = GLACIAL;
            continue;
        }
        let s = &mut sum[region[k] as usize];
        for (a, v) in s.iter_mut().zip([
            1.0, o.tower, o.karst, o.domes, o.canyon, o.badland, o.glacial, o.volcanic, o.cold,
            o.rel,
        ]) {
            *a += v;
        }
    }
    // the region's style: the landform styles over their (wavering) thresholds, the strongest
    // first, then mountains and cold plains
    let style: Vec<u8> = sum
        .iter()
        .enumerate()
        .map(|(r, s)| {
            let c = s[0].max(1.0);
            let m = |i: usize| s[i] / c;
            let jit = |q: f64| 0.12 * (h2(r as f64, q, sd + 2100.0) - 0.5);
            let cands = [
                (TOWER, m(1), 0.18),
                (DOMES, m(3), 0.3),
                (CANYON, m(4), 0.18),
                (BADLAND, m(5), 0.16),
                (KARST, m(2), 0.5),
            ];
            let best = cands
                .iter()
                .enumerate()
                .filter(|(q, c)| c.1 > c.2 + jit(3.0 + *q as f64))
                .max_by(|a, b| (a.1.1 - a.1.2).total_cmp(&(b.1.1 - b.1.2)));
            if let Some((_, c)) = best {
                return c.0;
            }
            if m(9) > 0.45 + jit(9.0) {
                MOUNTAIN
            } else if m(8) > 0.5 + jit(10.0) {
                COLDPLAIN
            } else {
                PLAIN
            }
        })
        .collect();
    let kind = (0..nn)
        .map(|k| {
            if phys[k] != 0 {
                phys[k]
            } else if land(k) {
                style[region[k] as usize]
            } else {
                PLAIN
            }
        })
        .collect();
    let flat = (0..nn)
        .map(|k| super::js::smoothc(0.08, 0.02, f64::from(g.relief[k])) as f32)
        .collect();
    Units {
        n,
        gk,
        sd,
        kind,
        region,
        flat,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::{biomes, global, world};

    #[test]
    fn units_cover_the_land_and_keep_towers_low() {
        // a hot, wet world with limestone, where tower karst can form
        let code = "G2_S40_R3_T28_P1800_C1_W1_Acollision_D0.6_Y0.5";
        let ws = world::WorldSettings::parse(code).unwrap();
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let g = global::build(&w, ws.size_km, ws.seed * 101.0, global::Fabric::Strike);
        let u = &g.units;
        let n = g.n;
        let gk = g.m / 1000.0;
        for k in 0..n * n {
            if g.sea[k] == 0 {
                assert!(
                    u.region[k] != u32::MAX,
                    "{code}: land cell {k} has no region"
                );
                assert!((u.kind[k] as usize) < NAMES.len(), "{code}: cell {k} style");
            }
        }
        // tower karst only in a tower-karst plain, never on high ground
        let mut towers = 0;
        for j in (0..n).step_by(7) {
            for i in (0..n).step_by(7) {
                let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
                let tk = super::super::karst::tower_k(&g, x, y);
                if tk > 0.08 {
                    towers += 1;
                    assert!(
                        u.share_soft(TOWER_IN, x, y) > 0.0,
                        "{code}: tower karst at {x:.1} {y:.1} km outside a tower plain"
                    );
                }
            }
        }
        // where towers stand, the plain lies low over its base level on the whole
        let plains: Vec<usize> = (0..n * n).filter(|&k| u.kind[k] == TOWER).collect();
        if !plains.is_empty() {
            let mean = plains.iter().map(|&k| f64::from(g.e[k])).sum::<f64>() / plains.len() as f64;
            assert!(mean < 0.6, "{code}: tower plains average {mean:.2} km high");
        }
        eprintln!(
            "{code}: {towers} tower samples, {} tower-plain cells",
            plains.len()
        );
    }
}
