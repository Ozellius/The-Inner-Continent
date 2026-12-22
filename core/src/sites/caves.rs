//! Caves, karst springs, lava tubes and rock shelters (slice 2; design PL3, PL4, PL4a, WS2).
//! Placed places (PL2): the land explains them without showing them. Rules in the `cave`
//! section of `data/game/sites/land_index.json` (Proposed values).
//!
//! - Underground rivers (PL3): every swallow hole of the bake drains through its limestone body
//!   to a spring lower down: a resurgence the map already shows, or the place where that body
//!   meets a river, a lake or the sea. Every sunk stream has its spring.
//! - Dry entrances on limestone: shafts (dry dolines high above their spring) and windows at
//!   the foot of limestone cliffs, picked to a density per km² of limestone standing above its
//!   base level (user, PL4a: hundreds on a limestone-rich 100 km world).
//! - Networks (PL4a): some dry entrances join the system of their spring, others join near
//!   neighbours on the same limestone; a network with an open spring and a top or side
//!   entrance is a through network, the others are blind.
//! - Rare caves in sandstone, schist and granite cliffs (user note, TRANSMISSION 381).
//! - Sandstone shelters in rocky desert, as dense as limestone caves (user, PL4a; WS2).
//! - Lava tubes on gentle volcanic ground, at the same density (user, PL4a).
//!
//! The world keeps each cave's entrances, depth, length, water and links; passages are drawn
//! when a cave is first opened (PL4).

use super::land::Land;
use super::par::par_map;
use super::rules::Cave as Rules;
use crate::worldgen::js::smoothc;
use crate::worldgen::tile::{CELL_KM, DRY, SEA};
use std::collections::HashMap;

/// Rock codes of the generator (`worldgen::v2`).
pub const CRYSTALLINE: u8 = 0;
pub const LIMESTONE: u8 = 1;
pub const SOFT: u8 = 2;
pub const VOLCANIC: u8 = 3;

/// The 100 m world the finder reads: rock, height, open water and height above base level.
pub struct Ground<'a> {
    /// Cells per side and km per cell.
    pub n: usize,
    pub km: f64,
    pub lith: &'a [u8],
    /// Height, km.
    pub e: &'a [f32],
    /// A river carrying water all year, a lake or the sea.
    pub open_water: Vec<bool>,
    /// Height above the base level, m, per cell.
    pub hand: Vec<f32>,
    /// The rock at a point (ragged borders, as the map draws it).
    pub rock_at: &'a (dyn Fn(f64, f64) -> u8 + Sync),
    /// Crystalline rock that is schist rather than granite.
    pub schist: &'a (dyn Fn(f64, f64) -> bool + Sync),
}

/// Ways in (PL4a): from above (a shaft, a swallow hole, a skylight), from the side (a window
/// or porch in a cliff), from below (a spring).
pub const TOP: u8 = 1;
pub const SIDE: u8 = 2;
pub const BOTTOM: u8 = 3;

#[derive(Clone, Debug)]
pub struct Entrance {
    /// 20 m cell.
    pub k: usize,
    pub way: u8,
    pub what: &'static str,
    pub rock: u8,
    /// Water flows through it (a sinking stream, a spring).
    pub active: bool,
    /// The cave it opens: depth below the entrance, m; its spread on the map (the longest
    /// straight span, m); its floors (levels) and ways (branches); its length, m (a real-world size index, user 18 Dec), as a survey
    /// gives it: every passage of every floor and branch, pitches included.
    pub depth: f64,
    pub extent: f64,
    pub floors: u32,
    pub ways: u32,
    pub length: f64,
    /// The spring its water reaches, for a swallow hole.
    pub spring: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Spring {
    /// 20 m cell.
    pub k: usize,
    /// A resurgence the map already shows (a stream starts there).
    pub on_map: bool,
    /// The entrance it is, when a caver can go in.
    pub cave: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Network {
    pub entrances: Vec<usize>,
    pub springs: Vec<usize>,
    pub through: bool,
    pub active: bool,
    pub depth: f64,
    /// The fall of its water from the highest entrance to its lowest spring, m (0 for none).
    pub drop: f64,
    /// Spread on the map, floors, ways and survey length, as for a cave.
    pub extent: f64,
    pub floors: u32,
    pub ways: u32,
    pub length: f64,
    /// A lava tube, with its course (km).
    pub tube: Vec<(f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct Shelter {
    pub k: usize,
    /// How far back the overhang reaches, its width and its height, m.
    pub depth: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Default)]
pub struct Caves {
    pub entrances: Vec<Entrance>,
    pub springs: Vec<Spring>,
    pub networks: Vec<Network>,
    pub shelters: Vec<Shelter>,
    /// Areas the densities were taken over, km².
    pub area: [f64; 4],
}

/// A number in [0, 1) from the world seed, a tag and a position.
fn unit(sd: f64, tag: &str, x: f64, y: f64) -> f64 {
    (super::seed(sd, tag, x, y) >> 11) as f64 / (1u64 << 53) as f64
}

/// A normal number (mean 0, deviation 1) from two units.
fn normal(sd: f64, tag: &str, x: f64, y: f64) -> f64 {
    let a = unit(sd, tag, x, y).max(1e-12);
    let b = unit(sd, tag, x + 0.5, y + 0.25);
    (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
}

struct Uf(Vec<usize>);
impl Uf {
    fn find(&mut self, mut a: usize) -> usize {
        while self.0[a] != a {
            self.0[a] = self.0[self.0[a]];
            a = self.0[a];
        }
        a
    }
    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if a != b {
            self.0[a.max(b)] = a.min(b);
        }
    }
}

/// Keeps up to `n` candidates, the heavier more often (weighted sampling without replacement:
/// the largest u^(1/w)), none closer than `gap` km to another kept one or to `taken`.
fn pick(
    l: &Land,
    cands: &[(usize, f64, f64)],
    n: usize,
    gap: f64,
    taken: &mut HashMap<(i64, i64), Vec<(f64, f64)>>,
) -> Vec<usize> {
    let mut order: Vec<(f64, usize)> = cands
        .iter()
        .enumerate()
        .filter(|c| c.1.1 > 0.0)
        .map(|(i, &(_, w, u))| (u.max(1e-300).ln() / w, i))
        .collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut out = Vec::new();
    for (_, i) in order {
        if out.len() >= n {
            break;
        }
        let (x, y) = l.pos(cands[i].0);
        if !free(taken, x, y, gap) {
            continue;
        }
        mark(taken, x, y, gap);
        out.push(i);
    }
    out
}

fn free(taken: &HashMap<(i64, i64), Vec<(f64, f64)>>, x: f64, y: f64, gap: f64) -> bool {
    let c = 0.5;
    let (i, j) = ((x / c).floor() as i64, (y / c).floor() as i64);
    let r = (gap / c).ceil() as i64;
    (j - r..=j + r).all(|b| {
        (i - r..=i + r).all(|a| {
            taken
                .get(&(a, b))
                .is_none_or(|v| v.iter().all(|&(px, py)| (px - x).hypot(py - y) >= gap))
        })
    })
}

fn mark(taken: &mut HashMap<(i64, i64), Vec<(f64, f64)>>, x: f64, y: f64, _gap: f64) {
    let c = 0.5;
    taken
        .entry(((x / c).floor() as i64, (y / c).floor() as i64))
        .or_default()
        .push((x, y));
}

/// Finds the caves of a world.
pub fn find(
    l: &Land,
    gr: &Ground,
    r: &Rules,
    cmask: &[bool],
    inside: &(dyn Fn(usize) -> bool + Sync),
    closed: &(dyn Fn(usize) -> bool + Sync),
    sd: f64,
) -> Caves {
    let mut out = Caves::default();
    let n = l.side;
    let gn = gr.n;
    let per = ((gr.km / CELL_KM).round() as usize).max(1);
    let gcell = |x: f64, y: f64| {
        let i = ((x / gr.km) as usize).min(gn - 1);
        let j = ((y / gr.km) as usize).min(gn - 1);
        j * gn + i
    };
    let gpos = |c: usize| {
        (
            ((c % gn) as f64 + 0.5) * gr.km,
            ((c / gn) as f64 + 0.5) * gr.km,
        )
    };
    let k_at = |x: f64, y: f64| {
        let i = ((x / CELL_KM) as usize).min(n - 1);
        let j = ((y / CELL_KM) as usize).min(n - 1);
        j * n + i
    };
    let z_m = |k: usize| f64::from(l.e[k]) * 1000.0;
    // no glacier caves (user): no entrance on ice or within 40 m of it
    let iced = |k: usize| {
        let (x, y) = (k % n, k / n);
        (y.saturating_sub(2)..=(y + 2).min(n - 1))
            .any(|b| (x.saturating_sub(2)..=(x + 2).min(n - 1)).any(|a| l.ground[b * n + a] == 3))
    };
    // nor in a canyon's floor or walls: no canyon leads into a cave (PL5)
    let shut = |k: usize| iced(k) || closed(k);
    // a 100 m cell is inside when all its 20 m cells are
    let ginside = |c: usize| {
        let (i, j) = (c % gn, c / gn);
        let (x0, y0) = (i * per, j * per);
        x0 + per <= n
            && y0 + per <= n
            && inside(y0 * n + x0)
            && inside((y0 + per - 1) * n + x0 + per - 1)
    };
    let cell_km2 = gr.km * gr.km;

    // limestone bodies: 4-connected limestone cells
    let mut body = vec![u32::MAX; gn * gn];
    let mut nb = 0u32;
    for s in 0..gn * gn {
        if gr.lith[s] != LIMESTONE || body[s] != u32::MAX {
            continue;
        }
        body[s] = nb;
        let mut st = vec![s];
        while let Some(c) = st.pop() {
            let (i, j) = (c % gn, c / gn);
            let mut nbr = |q: usize| {
                if gr.lith[q] == LIMESTONE && body[q] == u32::MAX {
                    body[q] = nb;
                    st.push(q);
                }
            };
            if i > 0 {
                nbr(c - 1);
            }
            if i + 1 < gn {
                nbr(c + 1);
            }
            if j > 0 {
                nbr(c - gn);
            }
            if j + 1 < gn {
                nbr(c + gn);
            }
        }
        nb += 1;
    }
    let body_of = |x: f64, y: f64| {
        let c = gcell(x, y);
        let (i, j) = ((c % gn) as i64, (c / gn) as i64);
        let mut best = None;
        for (di, dj) in [
            (0, 0),
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
        ] {
            let (a, b) = (i + di, j + dj);
            if a < 0 || b < 0 || a >= gn as i64 || b >= gn as i64 {
                continue;
            }
            let q = b as usize * gn + a as usize;
            if body[q] != u32::MAX {
                best = Some(body[q]);
                break;
            }
        }
        best
    };

    // where a body's water can come out: its cells on or beside open water (the lowest of each
    // 500 m square), the resurgences the map shows, and its lowest edge cell
    let mut outlets: Vec<Vec<(usize, f64, bool)>> = vec![Vec::new(); nb as usize];
    {
        let mut low: HashMap<(u32, usize, usize), (usize, f64)> = HashMap::new();
        let mut edge_low: Vec<Option<(usize, f64)>> = vec![None; nb as usize];
        for c in 0..gn * gn {
            let bd = body[c];
            if bd == u32::MAX || !ginside(c) {
                continue;
            }
            let (i, j) = (c % gn, c / gn);
            let nbrs = [
                (i > 0).then(|| c - 1),
                (i + 1 < gn).then(|| c + 1),
                (j > 0).then(|| c - gn),
                (j + 1 < gn).then(|| c + gn),
            ];
            let z = f64::from(gr.e[c]) * 1000.0;
            let wet = gr.open_water[c] || nbrs.iter().flatten().any(|&q| gr.open_water[q]);
            let edge = wet || nbrs.iter().any(|q| q.is_none_or(|q| body[q] != bd));
            if wet {
                let key = (bd, i / 5, j / 5);
                let e = low.entry(key).or_insert((c, z));
                if z < e.1 || (z == e.1 && c < e.0) {
                    *e = (c, z);
                }
            }
            if edge {
                let e = &mut edge_low[bd as usize];
                if e.is_none_or(|(q, ez)| z < ez || (z == ez && c < q)) {
                    *e = Some((c, z));
                }
            }
        }
        type Low = ((u32, usize, usize), (usize, f64));
        let mut lows: Vec<Low> = low.into_iter().collect();
        lows.sort_by_key(|a| a.0);
        for ((bd, _, _), (c, z)) in lows {
            outlets[bd as usize].push((c, z, false));
        }
        for (bd, e) in edge_low.into_iter().enumerate() {
            if let Some((c, z)) = e {
                outlets[bd].push((c, z, false));
            }
        }
    }
    // the springs: one per 100 m cell; a mapped resurgence keeps its own point
    let mut spring_of: HashMap<usize, usize> = HashMap::new();
    for sp in &l.springs {
        let (x, y) = (sp[0], sp[1]);
        let k = k_at(x, y);
        if !inside(k) {
            continue;
        }
        let c = gcell(x, y);
        if spring_of.contains_key(&c) {
            continue;
        }
        spring_of.insert(c, out.springs.len());
        out.springs.push(Spring {
            k,
            on_map: true,
            cave: None,
        });
        if let Some(bd) = body_of(x, y) {
            outlets[bd as usize].push((c, z_m(k), true));
        }
    }
    // the lowest dry cell of a 100 m cell (or of its neighbours) for a placed spring
    let spring_cell = |c: usize| {
        let (i, j) = (c % gn, c / gn);
        for ring in 0..=1usize {
            let mut best: Option<usize> = None;
            for b in j.saturating_sub(ring)..=(j + ring).min(gn - 1) {
                for a in i.saturating_sub(ring)..=(i + ring).min(gn - 1) {
                    for y in b * per..((b + 1) * per).min(n) {
                        for x in a * per..((a + 1) * per).min(n) {
                            let k = y * n + x;
                            if l.water[k] == DRY
                                && inside(k)
                                && !iced(k)
                                && best.is_none_or(|q| l.e[k] < l.e[q])
                            {
                                best = Some(k);
                            }
                        }
                    }
                }
            }
            if best.is_some() {
                return best;
            }
        }
        None
    };
    // the outlet a point drains to: the steepest way down to an outlet of its body within
    // reach; for a sinking stream, failing that, the lowest outlet of the body
    let outlet = |x: f64, y: f64, z: f64, force: bool| -> Option<(usize, f64)> {
        let bd = body_of(x, y)? as usize;
        let mut best: Option<(usize, f64, f64)> = None;
        for &(c, oz, mapped) in &outlets[bd] {
            let drop = z - oz;
            let (ox, oy) = gpos(c);
            let d = (ox - x).hypot(oy - y);
            if drop < r.sink_min_drop || d > r.reach_km {
                continue;
            }
            // the highest ground drains to the lowest springs (Scialet 46, Gervanne traces: sinks
            // reach springs 3 to 14 km away and 360 to 700 m lower), so distance counts little
            let s = drop / (d + r.reach_ease_km) * if mapped { 1.5 } else { 1.0 };
            if best.is_none_or(|b| s > b.2 || (s == b.2 && c < b.0)) {
                best = Some((c, drop, s));
            }
        }
        if best.is_none() && force {
            // the nearest lower outlet of the body
            best = outlets[bd]
                .iter()
                .filter(|o| o.1 < z - 1.0)
                .map(|&(c, oz, _)| {
                    let (ox, oy) = gpos(c);
                    (c, z - oz, -(ox - x).hypot(oy - y))
                })
                .max_by(|a, b| a.2.total_cmp(&b.2).then(b.0.cmp(&a.0)));
        }
        if best.is_none() && force {
            // the body holds nothing lower: the nearest open water below the sink, off the
            // limestone (within 5 km)
            let c0 = gcell(x, y);
            let (i0, j0) = ((c0 % gn) as i64, (c0 / gn) as i64);
            let rr = (5.0 / gr.km).ceil() as i64;
            let mut near: Option<(usize, f64)> = None;
            for j in (j0 - rr).max(0)..=(j0 + rr).min(gn as i64 - 1) {
                for i in (i0 - rr).max(0)..=(i0 + rr).min(gn as i64 - 1) {
                    let c = j as usize * gn + i as usize;
                    let oz = f64::from(gr.e[c]) * 1000.0;
                    if !gr.open_water[c] || oz >= z - 1.0 || !ginside(c) {
                        continue;
                    }
                    let (ox, oy) = gpos(c);
                    let d = (ox - x).hypot(oy - y);
                    if d <= 5.0 && near.is_none_or(|nr| d < nr.1) {
                        near = Some((c, d));
                    }
                }
            }
            best = near.map(|(c, _)| (c, z - f64::from(gr.e[c]) * 1000.0, 0.0));
        }
        best.map(|(c, d, _)| (c, d))
    };
    let mut spring_at = |c: usize, springs: &mut Vec<Spring>| -> Option<usize> {
        if let Some(&s) = spring_of.get(&c) {
            return Some(s);
        }
        let k = spring_cell(c)?;
        spring_of.insert(c, springs.len());
        springs.push(Spring {
            k,
            on_map: false,
            cave: None,
        });
        Some(springs.len() - 1)
    };

    let mut taken: HashMap<(i64, i64), Vec<(f64, f64)>> = HashMap::new();
    // how deep a caver gets: a part of the way down to the spring, eased so that depths over
    // depth_scale stay rare (a cave reaches the water's whole fall only in exceptional karst)
    let deep = |raw: f64| r.depth_scale * (1.0 - (-raw.max(0.0) / r.depth_scale).exp());
    let lognormal = |tag: &str, x: f64, y: f64, median: f64, spread: f64| {
        median * (spread * normal(sd, tag, x, y)).exp()
    };
    // the shape of a cave (Scialet 46 topos: Jeunesse d'Automne spreads about 200 m on the map
    // for 1,374 m surveyed and 499 m deep; the Pullis about 550 m for 2,394 m and 682 m; the
    // Cholet spring about 950 m for 4,331 m; a maze can hold 150 km under 1 km, user):
    // spread = a lognormal part plus a part of the depth; floors grow with the fall of the
    // water and the spread; ways (branches) with the spread; survey length = depth + spread x
    // winding x floors and ways factors, times a maze factor in a few caves
    let shape = |tag: &str, x: f64, y: f64, depth: f64, drop: f64, ext_med: f64| {
        let u = |t: &str| unit(sd, &format!("{tag} {t}"), x, y);
        let extent = ext_med * (r.extent_spread * normal(sd, &format!("{tag} spread"), x, y)).exp()
            + depth * (r.extent_depth[0] + (r.extent_depth[1] - r.extent_depth[0]) * u("lean"));
        let floors = (1.0
            + u("floors").powf(1.3)
                * (1.0 + drop.max(0.0) / r.floor_drop)
                * (extent / 100.0).min(1.0))
        .floor()
        .min(r.max_floors) as u32;
        let ways = (1.0 - u("ways").max(1e-9).ln() * (0.3 + extent / r.way_span))
            .floor()
            .min(r.max_ways) as u32;
        let wind = r.tortuosity[0] + (r.tortuosity[1] - r.tortuosity[0]) * u("winding");
        let mut length = depth
            + extent
                * wind
                * (1.0 + r.floor_gain * f64::from(floors - 1))
                * (1.0 + r.way_gain * f64::from(ways - 1));
        if u("maze") < r.maze_share {
            let f = (r.maze_factor
                * (r.maze_spread * normal(sd, &format!("{tag} maze"), x, y)).exp())
            .min(r.maze_max);
            length = (length * f).min(depth + extent.min(r.maze_spread_m) * r.maze_max);
        }
        (extent, floors, ways, length)
    };

    // 1. swallow holes: every stream that sinks reaches a spring (PL3)
    for d in &l.dolines {
        if d[3] < 0.5 {
            continue;
        }
        let (x, y) = (d[0], d[1]);
        let k = k_at(x, y);
        if !inside(k) || shut(k) {
            continue;
        }
        let z = z_m(k);
        let Some((c, drop)) = outlet(x, y, z, true) else {
            continue;
        };
        let Some(s) = spring_at(c, &mut out.springs) else {
            continue;
        };
        // (a hollow below the sea by the coast: its water joins the sea, no cave)
        if z_m(out.springs[s].k) >= z - 1.0 {
            continue;
        }
        let u = unit(sd, "cave depth", x, y);
        let depth = deep(drop.max(0.0) * (0.4 + 0.6 * u)).max(5.0);
        let (extent, floors, ways, length) = shape("cave", x, y, depth, drop, r.extent_m * 2.0);
        out.entrances.push(Entrance {
            k,
            way: TOP,
            what: "swallow hole",
            rock: LIMESTONE,
            active: true,
            depth,
            extent,
            floors,
            ways,
            length,
            spring: Some(s),
        });
        mark(&mut taken, x, y, r.min_gap / 1000.0);
    }

    // 2. dry entrances on limestone, and the candidates in other rock
    let lime_km2 = (0..gn * gn)
        .filter(|&c| gr.lith[c] == LIMESTONE && ginside(c) && f64::from(gr.hand[c]) >= r.min_hand)
        .count() as f64
        * cell_km2;
    let mut dry: Vec<(usize, f64, f64)> = Vec::new();
    let mut dry_what: Vec<(u8, &'static str, f64)> = Vec::new();
    for d in &l.dolines {
        if d[3] >= 0.5 {
            continue;
        }
        let (x, y) = (d[0], d[1]);
        let k = k_at(x, y);
        if !inside(k) || shut(k) || (gr.rock_at)(x, y) != LIMESTONE {
            continue;
        }
        let drop = outlet(x, y, z_m(k), false).map_or(0.0, |o| o.1);
        if drop < r.shaft_min_drop {
            continue;
        }
        let w = smoothc(r.shaft_min_drop, 400.0, drop).max(0.05);
        dry.push((k, w, unit(sd, "cave pick", x, y)));
        dry_what.push((TOP, "shaft", drop));
    }
    // cliff feet: per 100 m square, the lowest bare-rock cliff cell with open ground below it
    let squares: Vec<usize> = (0..gn * gn).filter(|&c| ginside(c)).collect();
    let feet: Vec<Option<usize>> = par_map(&squares, |&c| {
        let (i, j) = (c % gn, c / gn);
        let mut best: Option<usize> = None;
        for y in j * per..(j + 1) * per {
            for x in i * per..(i + 1) * per {
                let k = y * n + x;
                if !cmask[k] || l.ground[k] != 1 || x < 2 || y < 2 || x + 2 >= n || y + 2 >= n {
                    continue;
                }
                let open = [k - 1, k + 1, k - n, k + n]
                    .iter()
                    .any(|&q| !cmask[q] && l.water[q] == DRY && l.e[q] < l.e[k]);
                if open && !iced(k) && best.is_none_or(|b| l.e[k] < l.e[b]) {
                    best = Some(k);
                }
            }
        }
        best
    });
    let desert = |x: f64, y: f64| r.shelter_biomes.iter().any(|b| b == l.biome_at(x, y));
    let mut rare: [Vec<(usize, f64, f64)>; 3] = Default::default();
    let mut shelter_c: Vec<(usize, f64, f64)> = Vec::new();
    for k in feet.into_iter().flatten() {
        let (x, y) = l.pos(k);
        let u = unit(sd, "cave pick", x, y);
        // (a shelter may stand in a canyon wall; a cave may not)
        let rock = (gr.rock_at)(x, y);
        if closed(k) && !(rock == SOFT && desert(x, y)) {
            continue;
        }
        match rock {
            LIMESTONE => {
                let drop = outlet(x, y, z_m(k), false).map_or(0.0, |o| o.1);
                dry.push((k, 0.3 + 0.7 * smoothc(20.0, 300.0, drop), u));
                dry_what.push((SIDE, "window", drop));
            }
            SOFT if desert(x, y) => shelter_c.push((k, 1.0, u)),
            SOFT => rare[0].push((k, 1.0, u)),
            CRYSTALLINE if (gr.schist)(x, y) => rare[1].push((k, 1.0, u)),
            CRYSTALLINE => rare[2].push((k, 1.0, u)),
            _ => {}
        }
    }
    // holes and cracks in the rocky limestone ground (neither shafts nor windows): one try per
    // 100 m square, bare rock first, then scree, then ground under soil or wood
    let cracks: Vec<Option<(usize, f64, f64)>> = par_map(&squares, |&c| {
        if gr.lith[c] != LIMESTONE || f64::from(gr.hand[c]) < r.min_hand {
            return None;
        }
        let (i, j) = (c % gn, c / gn);
        let (gx, gy) = gpos(c);
        let q = ((unit(sd, "crack cell", gx, gy) * (per * per) as f64) as usize).min(per * per - 1);
        let k = (j * per + q / per) * n + i * per + q % per;
        let (x, y) = l.pos(k);
        if l.water[k] != DRY || cmask[k] || !inside(k) || shut(k) || (gr.rock_at)(x, y) != LIMESTONE
        {
            return None;
        }
        let ground = match l.ground[k] {
            1 => 1.0,
            2 => 0.6,
            _ => 0.25,
        };
        let w = ground * (0.3 + 0.7 * smoothc(30.0, 300.0, f64::from(gr.hand[c])));
        Some((k, w, unit(sd, "cave pick", x, y)))
    });
    let cracks: Vec<(usize, f64, f64)> = cracks.into_iter().flatten().collect();
    // the dry entrances: a third shafts, as many windows as shafts (user), the rest holes and
    // cracks
    let want = (r.per_km2 * lime_km2).round() as usize;
    let first_dry = out.entrances.len();
    let split = |want_way: u8, what: &str| -> Vec<(usize, f64, f64)> {
        dry.iter()
            .zip(&dry_what)
            .filter(|(_, w)| w.0 == want_way && w.1 == what)
            .map(|(d, _)| *d)
            .collect()
    };
    let shafts = split(TOP, "shaft");
    let windows = split(SIDE, "window");
    // the mix follows the ground (user, 18 Dec: coherent, a bit random, not balanced): each
    // kind's share grows with how rich the world is in its ground against a usual world
    // (mix_ref, per km² of limestone; damped by mix_power), times a lean of its own per world
    let rich = |v: &[(usize, f64, f64)], q: usize| {
        let a = v.iter().map(|c| c.1).sum::<f64>() / lime_km2.max(1.0);
        (a / r.mix_ref[q]).max(0.0).powf(r.mix_power)
            * (r.mix_spread * normal(sd, "cave mix", q as f64, 0.0)).exp()
    };
    let w3 = [rich(&shafts, 0), rich(&windows, 1), rich(&cracks, 2)];
    let tot = (w3[0] + w3[1] + w3[2]).max(1e-9);
    let n3 = w3.map(|w| (want as f64 * w / tot).round() as usize);
    let mut chosen: Vec<(usize, &'static str)> = Vec::new();
    for i in pick(l, &shafts, n3[0], r.min_gap / 1000.0, &mut taken) {
        chosen.push((shafts[i].0, "shaft"));
    }
    for i in pick(l, &windows, n3[1], r.min_gap / 1000.0, &mut taken) {
        chosen.push((windows[i].0, "window"));
    }
    // (what the shafts and windows could not hold goes to the holes)
    let rest = want.saturating_sub(chosen.len());
    for i in pick(l, &cracks, rest, r.min_gap / 1000.0, &mut taken) {
        chosen.push((cracks[i].0, "hole"));
    }
    for (k, what) in chosen {
        let (x, y) = l.pos(k);
        let drop = outlet(x, y, z_m(k), false).map_or(0.0, |o| o.1);
        let u = unit(sd, "cave depth", x, y);
        // one law for shafts, windows and holes: any can be small or large (user, 18 Dec)
        let way = if what == "window" { SIDE } else { TOP };
        let depth = deep(drop * 0.9 * u.powf(2.2)).max(3.0);
        let (extent, floors, ways, length) = shape("cave", x, y, depth, drop, r.extent_m);
        out.entrances.push(Entrance {
            k,
            way,
            what,
            rock: LIMESTONE,
            active: false,
            depth,
            extent,
            floors,
            ways,
            length,
            spring: None,
        });
    }
    // rare caves in other rock: a share of the limestone density, over that rock's raised area
    let rock_km2 = |want: &dyn Fn(usize) -> bool| {
        (0..gn * gn)
            .filter(|&c| ginside(c) && f64::from(gr.hand[c]) >= r.min_hand && want(c))
            .count() as f64
            * cell_km2
    };
    let soft_km2 = rock_km2(&|c| gr.lith[c] == SOFT && !desert(gpos(c).0, gpos(c).1));
    let cryst_km2 = rock_km2(&|c| gr.lith[c] == CRYSTALLINE);
    out.area = [lime_km2, soft_km2, cryst_km2, 0.0];
    for (q, (what, rock, area)) in [
        ("sandstone cave", SOFT, soft_km2 * r.rare_rock[0]),
        ("schist cave", CRYSTALLINE, cryst_km2 * r.rare_rock[1]),
        ("granite cave", CRYSTALLINE, cryst_km2 * r.rare_rock[2]),
    ]
    .into_iter()
    .enumerate()
    {
        let want = (r.per_km2 * area).round() as usize;
        for i in pick(l, &rare[q], want, r.min_gap / 1000.0, &mut taken) {
            let k = rare[q][i].0;
            let (x, y) = l.pos(k);
            let depth = (4.0 + 30.0 * unit(sd, "cave depth", x, y).powi(3)).round();
            let (extent, floors, ways, length) =
                shape("cave", x, y, depth, 0.0, r.extent_m * r.rare_extent);
            out.entrances.push(Entrance {
                k,
                way: SIDE,
                what,
                rock,
                active: false,
                depth,
                extent,
                floors,
                ways,
                length,
                spring: None,
            });
        }
    }

    // 3. networks: entrances and springs joined underground
    let ne = out.entrances.len();
    let mut uf = Uf((0..ne + out.springs.len() + 4096).collect());
    let grow = |uf: &mut Uf, need: usize| {
        while uf.0.len() < need {
            let v = uf.0.len();
            uf.0.push(v);
        }
    };
    for (e, en) in out.entrances.iter().enumerate() {
        if let Some(s) = en.spring {
            grow(&mut uf, ne + s + 1);
            uf.join(e, ne + s);
        }
    }
    // dry entrances high above a spring join its system (fossil levels over the active one)
    let mut extra_springs: Vec<(usize, usize)> = Vec::new();
    for e in first_dry..ne {
        let en = &out.entrances[e];
        if en.rock != LIMESTONE {
            continue;
        }
        let (x, y) = l.pos(en.k);
        if unit(sd, "cave join", x, y) >= r.join_share {
            continue;
        }
        if let Some((c, drop)) = outlet(x, y, z_m(en.k), false)
            && drop >= r.join_drop
            && let Some(s) = spring_at(c, &mut out.springs)
        {
            extra_springs.push((e, s));
        }
    }
    // (the closure above borrows `out.springs` mutably; the joins are made after)
    for (e, s) in extra_springs {
        grow(&mut uf, ne + s + 1);
        uf.join(e, ne + s);
        out.entrances[e].spring = Some(s);
    }
    // blind joins: near dry entrances on the same limestone
    {
        let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        let c = r.blind_km.max(0.1);
        for (e, en) in out.entrances.iter().enumerate().take(ne).skip(first_dry) {
            if en.rock != LIMESTONE {
                continue;
            }
            let (x, y) = l.pos(en.k);
            grid.entry(((x / c).floor() as i64, (y / c).floor() as i64))
                .or_default()
                .push(e);
        }
        for e in first_dry..ne {
            if out.entrances[e].rock != LIMESTONE {
                continue;
            }
            let (x, y) = l.pos(out.entrances[e].k);
            let (gi, gj) = ((x / c).floor() as i64, (y / c).floor() as i64);
            let bd = body_of(x, y);
            for b in gj - 1..=gj + 1 {
                for a in gi - 1..=gi + 1 {
                    for &f in grid.get(&(a, b)).map_or(&[][..], |v| &v[..]) {
                        if f <= e {
                            continue;
                        }
                        let (fx, fy) = l.pos(out.entrances[f].k);
                        if (fx - x).hypot(fy - y) > r.blind_km || body_of(fx, fy) != bd {
                            continue;
                        }
                        if unit(sd, "cave pair", (x + fx) * 0.5, (y + fy) * 0.5) < r.blind_share {
                            uf.join(e, f);
                        }
                    }
                }
            }
        }
    }
    // springs a caver can enter (the bottom entrance of a through network)
    for s in 0..out.springs.len() {
        let k = out.springs[s].k;
        let (x, y) = l.pos(k);
        if unit(sd, "spring enter", x, y) >= r.spring_enter || closed(k) {
            continue;
        }
        let e = out.entrances.len();
        out.entrances.push(Entrance {
            k,
            way: BOTTOM,
            what: "spring",
            rock: LIMESTONE,
            active: true,
            depth: 0.0,
            extent: 0.0,
            floors: 1,
            ways: 1,
            length: 0.0,
            spring: Some(s),
        });
        let (extent, floors, ways, length) = shape("cave", x, y, 0.0, 0.0, r.extent_m * 3.0);
        let en = &mut out.entrances[e];
        (en.extent, en.floors, en.ways, en.length) = (extent, floors, ways, length);
        out.springs[s].cave = Some(e);
    }
    // gather: entrances first, then springs, in one numbering
    let ne2 = out.entrances.len();
    let ns = out.springs.len();
    let mut uf2 = Uf((0..ne2 + ns).collect());
    for (e, en) in out.entrances.iter().enumerate().take(ne) {
        let r0 = uf.find(e);
        if r0 != e {
            let tgt = if r0 < ne { r0 } else { ne2 + (r0 - ne) };
            uf2.join(e, tgt);
        }
        if let Some(s) = en.spring {
            uf2.join(e, ne2 + s);
        }
    }
    for s in 0..ns {
        let r0 = uf.find(ne + s);
        if r0 < ne {
            uf2.join(ne2 + s, r0);
        } else if r0 != ne + s {
            uf2.join(ne2 + s, ne2 + (r0 - ne));
        }
    }
    for (e, en) in out.entrances.iter().enumerate().skip(ne) {
        if let Some(s) = en.spring {
            uf2.join(e, ne2 + s);
        }
    }
    let mut groups: std::collections::BTreeMap<usize, (Vec<usize>, Vec<usize>)> =
        Default::default();
    for e in 0..ne2 {
        groups.entry(uf2.find(e)).or_default().0.push(e);
    }
    for s in 0..ns {
        groups.entry(uf2.find(ne2 + s)).or_default().1.push(s);
    }
    for (_, (ens, sps)) in groups {
        if ens.len() < 2 {
            continue;
        }
        let through = ens.iter().any(|&e| out.entrances[e].way == BOTTOM)
            && ens.iter().any(|&e| out.entrances[e].way != BOTTOM);
        let top = ens
            .iter()
            .map(|&e| z_m(out.entrances[e].k))
            .fold(f64::MIN, f64::max);
        let low = ens
            .iter()
            .map(|&e| z_m(out.entrances[e].k) - out.entrances[e].depth)
            .chain(sps.iter().map(|&s| z_m(out.springs[s].k)))
            .fold(f64::MAX, f64::min);
        // length: the caves of its entrances and the ways between them, winding
        let (mut cx, mut cy) = (0.0, 0.0);
        for &e in &ens {
            let (x, y) = l.pos(out.entrances[e].k);
            cx += x;
            cy += y;
        }
        let (cx, cy) = (cx / ens.len() as f64, cy / ens.len() as f64);
        let tort = r.tortuosity[0]
            + (r.tortuosity[1] - r.tortuosity[0]) * unit(sd, "cave winding", cx, cy);
        // the ways between them: the waters of a network gather into one collector, so the
        // ways form a tree grown from its springs (each entrance joined to the nearest point
        // already joined), a share of it surveyed (the rest sumps, chokes and unknown ground)
        let mut length: f64 = ens.iter().map(|&e| out.entrances[e].length).sum();
        let mut tree_km = 0.0;
        {
            let pts: Vec<(f64, f64)> = ens.iter().map(|&e| l.pos(out.entrances[e].k)).collect();
            let mut joined: Vec<(f64, f64)> =
                sps.iter().map(|&s| l.pos(out.springs[s].k)).collect();
            let mut done = vec![false; pts.len()];
            if joined.is_empty() {
                joined.push(pts[0]);
                done[0] = true;
            }
            let mut best: Vec<f64> = pts
                .iter()
                .map(|p| {
                    joined
                        .iter()
                        .map(|q| (q.0 - p.0).hypot(q.1 - p.1))
                        .fold(f64::MAX, f64::min)
                })
                .collect();
            while let Some(i) = (0..pts.len())
                .filter(|&i| !done[i])
                .min_by(|&a, &b| best[a].total_cmp(&best[b]).then(a.cmp(&b)))
            {
                done[i] = true;
                tree_km += best[i];
                for q in 0..pts.len() {
                    let d = (pts[q].0 - pts[i].0).hypot(pts[q].1 - pts[i].1);
                    if d < best[q] {
                        best[q] = d;
                    }
                }
            }
        }
        let drop = sps
            .iter()
            .map(|&s| top - z_m(out.springs[s].k))
            .fold(0.0, f64::max);
        // its floors: the most of its caves', one more for every three dry (fossil) entrances
        // above the water, at most max_floors; its ways: all its caves' ways
        let fossil = ens.iter().filter(|&&e| !out.entrances[e].active).count() as u32;
        let floors = (ens
            .iter()
            .map(|&e| out.entrances[e].floors)
            .max()
            .unwrap_or(1)
            + fossil / 3)
            .min(r.max_floors as u32);
        let ways: u32 = ens.iter().map(|&e| out.entrances[e].ways).sum();
        // the ways between entrances run on every floor
        length +=
            1000.0 * tree_km * tort * r.link_share * (1.0 + r.floor_gain * f64::from(floors - 1));
        // its spread on the map: the longest span between its entrances and springs
        let pts: Vec<(f64, f64)> = ens
            .iter()
            .map(|&e| l.pos(out.entrances[e].k))
            .chain(sps.iter().map(|&s| l.pos(out.springs[s].k)))
            .collect();
        let mut extent = ens
            .iter()
            .map(|&e| out.entrances[e].extent)
            .fold(0.0, f64::max);
        for a in 0..pts.len() {
            for b in a + 1..pts.len() {
                extent = extent.max(1000.0 * (pts[a].0 - pts[b].0).hypot(pts[a].1 - pts[b].1));
            }
        }
        // a maze: many passages packed under a small spread
        if unit(sd, "network maze", cx, cy) < r.maze_share * 2.0 {
            let f = (r.maze_factor * (r.maze_spread * normal(sd, "network maze", cx, cy)).exp())
                .min(r.maze_max);
            length = (length * f)
                .min(extent.min(r.maze_spread_m) * r.maze_max)
                .max(length);
        }
        out.networks.push(Network {
            through,
            active: !sps.is_empty(),
            depth: deep(top - low),
            drop,
            extent,
            floors,
            ways,
            length,
            entrances: ens,
            springs: sps,
            tube: Vec::new(),
        });
    }

    // 4. lava tubes on gentle volcanic ground
    let gentle = |c: usize| {
        let (i, j) = (c % gn, c / gn);
        if i == 0 || j == 0 || i + 1 >= gn || j + 1 >= gn {
            return None;
        }
        let gx = f64::from(gr.e[c + 1] - gr.e[c - 1]) / (2.0 * gr.km);
        let gy = f64::from(gr.e[c + gn] - gr.e[c - gn]) / (2.0 * gr.km);
        let s = gx.hypot(gy);
        (s >= r.tube_slope[0] && s <= r.tube_slope[1]).then_some(s)
    };
    let volc: Vec<usize> = (0..gn * gn)
        .filter(|&c| {
            gr.lith[c] == VOLCANIC && ginside(c) && !gr.open_water[c] && gentle(c).is_some()
        })
        .collect();
    let volc_km2 = volc.len() as f64 * cell_km2;
    out.area[3] = volc_km2;
    let skylights_mean = 2.0 * r.tube_km * 1000.0 / (r.skylight_m[0] + r.skylight_m[1]) + 1.0;
    let tubes = (r.per_km2 * volc_km2 / skylights_mean).round() as usize;
    let starts: Vec<(usize, f64, f64)> = volc
        .iter()
        .map(|&c| {
            let k = (c / gn * per + per / 2) * n + (c % gn) * per + per / 2;
            let (x, y) = l.pos(k);
            (k, 1.0, unit(sd, "tube pick", x, y))
        })
        .collect();
    let mut tube_taken: HashMap<(i64, i64), Vec<(f64, f64)>> = HashMap::new();
    for i in pick(l, &starts, tubes, 1.5, &mut tube_taken) {
        let (x0, y0) = l.pos(starts[i].0);
        let want_km = lognormal("tube length", x0, y0, r.tube_km, r.tube_spread).min(20.0);
        // down the steepest way while the ground stays volcanic, dry and gentle enough
        let mut path = vec![gcell(x0, y0)];
        let mut km = 0.0;
        while km < want_km {
            let c = *path.last().unwrap_or(&0);
            let (i, j) = ((c % gn) as i64, (c / gn) as i64);
            let mut next: Option<(usize, f64)> = None;
            for (di, dj) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (-1, -1),
                (1, -1),
                (-1, 1),
            ] {
                let (a, b) = (i + di, j + dj);
                if a < 0 || b < 0 || a >= gn as i64 || b >= gn as i64 {
                    continue;
                }
                let q = b as usize * gn + a as usize;
                let dist = gr.km * ((di * di + dj * dj) as f64).sqrt();
                let s = f64::from(gr.e[c] - gr.e[q]) / dist;
                if s > 0.0 && next.is_none_or(|nx| s > nx.1) {
                    next = Some((q, s));
                }
            }
            let Some((q, s)) = next else { break };
            if gr.lith[q] != VOLCANIC
                || gr.open_water[q]
                || !ginside(q)
                || s > r.tube_slope[1] * 2.0
            {
                break;
            }
            let (a, b) = (gpos(c), gpos(q));
            km += (a.0 - b.0).hypot(a.1 - b.1);
            path.push(q);
        }
        if km < 0.2 {
            continue;
        }
        // skylights along it, where the roof fell in
        let mut ens = Vec::new();
        let mut along = 0.0;
        let mut next_at = 0.0;
        for w in 0..path.len() {
            if w > 0 {
                let (a, b) = (gpos(path[w - 1]), gpos(path[w]));
                along += (a.0 - b.0).hypot(a.1 - b.1) * 1000.0;
            }
            if along + 1e-9 < next_at {
                continue;
            }
            let (x, y) = gpos(path[w]);
            let k = k_at(x, y);
            if l.water[k] != DRY || !inside(k) || shut(k) {
                continue;
            }
            let e = out.entrances.len();
            out.entrances.push(Entrance {
                k,
                way: TOP,
                what: "skylight",
                rock: VOLCANIC,
                active: false,
                depth: 4.0 + 16.0 * unit(sd, "tube depth", x, y),
                extent: 0.0,
                floors: 1,
                ways: 1,
                length: 0.0,
                spring: None,
            });
            ens.push(e);
            let u = unit(sd, "skylight gap", x, y);
            next_at = along + r.skylight_m[0] + (r.skylight_m[1] - r.skylight_m[0]) * u;
        }
        if ens.is_empty() {
            continue;
        }
        let length = km * 1000.0;
        for &e in &ens {
            out.entrances[e].length = length / ens.len() as f64;
            out.entrances[e].extent = out.entrances[e].length;
        }
        let depth = ens
            .iter()
            .map(|&e| out.entrances[e].depth)
            .fold(0.0, f64::max)
            + f64::from(gr.e[path[0]] - gr.e[*path.last().unwrap_or(&0)]) * 1000.0;
        out.networks.push(Network {
            entrances: ens,
            springs: Vec::new(),
            through: false,
            active: false,
            depth,
            drop: 0.0,
            extent: 1000.0
                * (gpos(path[0]).0 - gpos(*path.last().unwrap_or(&0)).0)
                    .hypot(gpos(path[0]).1 - gpos(*path.last().unwrap_or(&0)).1),
            floors: 1,
            ways: 1,
            length,
            tube: path.iter().map(|&c| gpos(c)).collect(),
        });
    }

    // 5. sandstone shelters in rocky desert (WS2), as dense as limestone caves
    let desert_km2 = rock_km2(&|c| gr.lith[c] == SOFT && desert(gpos(c).0, gpos(c).1));
    let want = (r.per_km2 * desert_km2).round() as usize;
    let mut sh_taken: HashMap<(i64, i64), Vec<(f64, f64)>> = HashMap::new();
    for i in pick(l, &shelter_c, want, r.min_gap / 1000.0, &mut sh_taken) {
        let k = shelter_c[i].0;
        let (x, y) = l.pos(k);
        let u = |t: &str| unit(sd, t, x, y);
        out.shelters.push(Shelter {
            k,
            depth: 2.0 + 18.0 * u("shelter depth").powi(2),
            width: 5.0 + 55.0 * u("shelter width").powf(1.5),
            height: 2.0 + 13.0 * u("shelter height"),
        });
    }
    let _ = SEA;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A limestone slope falling 100 m per km towards a river along its lower edge, with one
    /// sinking stream near the top.
    #[test]
    fn a_sinking_stream_reaches_a_lower_spring() {
        let slope = |y: f64| 0.5 - 0.1 * y;
        let mut l = Land::test(100, |_, y| slope(y));
        l.dolines = vec![[1.01, 0.31, 0.03, 1.0]];
        let n = 20;
        let e: Vec<f32> = (0..n * n)
            .map(|c| slope(((c / n) as f64 + 0.5) * 0.1) as f32)
            .collect();
        let lith = vec![LIMESTONE; n * n];
        let rock = |_: f64, _: f64| LIMESTONE;
        let schist = |_: f64, _: f64| false;
        let gr = Ground {
            n,
            km: 0.1,
            lith: &lith,
            e: &e,
            open_water: (0..n * n).map(|c| c / n == n - 1).collect(),
            hand: vec![100.0; n * n],
            rock_at: &rock,
            schist: &schist,
        };
        let r = super::super::rules::load().unwrap().cave;
        let cmask = vec![false; 100 * 100];
        let cv = find(&l, &gr, &r, &cmask, &|_| true, &|_| false, 7.0);
        let sink = cv
            .entrances
            .iter()
            .find(|e| e.what == "swallow hole")
            .expect("the sinking stream is a cave");
        let s = sink.spring.expect("it has a spring");
        let (zs, zk) = (l.e[cv.springs[s].k], l.e[sink.k]);
        assert!(zs < zk - 0.02, "spring {zs} km, sink {zk} km");
        assert!(sink.depth > 0.0 && sink.length > 0.0);
    }
}
