//! Traces (slice 4; LP1 to LP12, PL8 to PL10): the remains of the lost early teams and the
//! player's landing spot, placed on the land the index has already found.
//!
//! In order: two or three empty regions left almost without remains (PL9); the lost teams
//! whose sites the land can hold (PL8), each traced on a walking route from its landing toward
//! its aim, its sites on the places along the way (LP2); a hint on each logbook page that
//! points to the team's next site, built from the rarest features around it and checked so it
//! fits one place only, or a hint that follows the way where the land has nothing distinctive
//! (LP7); single remains up to 25 to 40 lore places a world (LP3); the landing spot (PL10) and
//! the team of "The trail" (LP10). Rules in `data/game/sites/traces.json`.

use super::Place;
use super::land::Land;
use crate::worldgen::tile::{CELL_KM, DRY, LAKE, OXBOW, POND, SEA};
use crate::worldgen::volcano::{Kind, Vent};
use serde::Deserialize;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap};

#[derive(Deserialize)]
pub struct Team {
    pub id: String,
    pub sites: Vec<String>,
    pub aim: usize,
    #[serde(default)]
    pub close: bool,
    #[serde(default)]
    pub dive: bool,
    #[serde(default)]
    pub with: Option<String>,
    #[serde(default)]
    pub follows: Vec<[usize; 2]>,
}

#[derive(Deserialize)]
pub struct Remain {
    pub need: String,
    pub max: usize,
    #[serde(default)]
    pub cave_row: Option<String>,
}

#[derive(Deserialize)]
pub struct Rules {
    pub teams: Vec<Team>,
    pub remains: BTreeMap<String, Remain>,
    pub rare_share: BTreeMap<String, f64>,
    pub collection_biome: BTreeMap<String, u8>,
    pub warm_coast_biomes: Vec<String>,
    pub teams_per_world: [usize; 2],
    pub lore_per_100km: [usize; 2],
    pub empty_regions: [usize; 2],
    pub empty_size_km: [f64; 2],
    pub route_km: [f64; 2],
    pub after_aim_km: [f64; 2],
    pub site_search_km: f64,
    pub site_gap_km: f64,
    pub station_km: f64,
    pub team_gap_km: f64,
    pub remains_gap_km: f64,
    pub grid_m: f64,
    pub gentle_slope: f64,
    pub water_near_m: f64,
    pub high_meadow_share: f64,
    pub summit_high_share: f64,
    pub river_width_m: f64,
    pub crossing_width_m: [f64; 2],
    pub big_river_m: f64,
    pub walk_kmh: f64,
    pub climb_m_per_h: f64,
    pub steep_cost: f64,
    pub river_cost_km: f64,
    pub feature_km: [f64; 2],
    pub region_km: f64,
    pub match_dir_deg: f64,
    pub clear_ratio: f64,
    pub remains_min: usize,
    pub remains_per_site: usize,
    pub teams_min: usize,
    pub ice_clear_km: f64,
    pub moraine_km: f64,
    pub forest_share: f64,
    /// The area a hint aims at, km around the site; the least cliff named in a hint, m; and how
    /// far each landmark type can be made out, km, by its hint_phrases row (types not listed are
    /// never named).
    pub area_km: f64,
    /// LP7d: how far, km, and among how many spots a site may move for a clear hint.
    pub move_km: f64,
    pub move_tries: usize,
    pub landmark_cliff_m: f64,
    pub lookout_km: f64,
    pub sight_slack_m: f64,
    pub link_km: f64,
    pub relief_m: f64,
    /// The walk read from a route: the least length of a step, km, and the height the ground
    /// beside the walk must rise or fall, m, for a crest or a valley floor.
    pub way_step_km: f64,
    /// No site within this of a canyon (km), but the canyon's own and its caves.
    pub canyon_clear_km: f64,
    pub big_peak_prominence_m: f64,
    pub big_peak_km: f64,
    pub lone_hill_prominence_m: f64,
    pub lone_hill_km: f64,
    pub way_relief_m: f64,
    pub landmarks: BTreeMap<String, f64>,
    pub match_time: [f64; 2],
    pub large_lake_ha: f64,
    pub landing_walk_km: f64,
    pub trail_km: [f64; 2],
    pub sump_share: f64,
    pub slot_types: BTreeMap<String, BTreeMap<String, String>>,
    pub landing_edge_km: f64,
}

pub fn load() -> Result<Rules, String> {
    serde_json::from_str(include_str!("../../../data/game/sites/traces.json"))
        .map_err(|e| format!("data/game/sites/traces.json: {e}"))
}

// the written texts (data/game/text), read for names, years, hints and remains
#[derive(Deserialize)]
struct TeamRow {
    id: String,
    team: String,
    year_after_emergence: String,
    site: usize,
    site_kind: String,
}
#[derive(Deserialize)]
struct HintRow {
    page_id: String,
    hint: String,
    fallback_hint: String,
    #[serde(default)]
    fallback_with_the_way: String,
}
#[derive(Deserialize)]
struct RouteRow {
    id: String,
    phrasing_1: String,
    #[serde(default)]
    phrasing_2: String,
    #[serde(default)]
    phrasing_3: String,
}
#[derive(Deserialize)]
struct PhraseRow {
    id: String,
    phrasing_1: String,
    phrasing_2: String,
    phrasing_3: String,
    #[serde(default)]
    more: String,
}
#[derive(Deserialize)]
struct RemainRow {
    id: String,
    kind: String,
    biomes: String,
    the_thing_to_read: String,
}

type Texts = (
    Vec<TeamRow>,
    Vec<HintRow>,
    Vec<PhraseRow>,
    Vec<RemainRow>,
    Vec<RouteRow>,
);

fn texts() -> Result<Texts, String> {
    let p = |e: serde_json::Error| format!("data/game/text: {e}");
    Ok((
        serde_json::from_str(include_str!("../../../data/game/text/teams.json")).map_err(p)?,
        serde_json::from_str(include_str!("../../../data/game/text/team_hints.json")).map_err(p)?,
        serde_json::from_str(include_str!("../../../data/game/text/hint_phrases.json"))
            .map_err(p)?,
        serde_json::from_str(include_str!("../../../data/game/text/remains.json")).map_err(p)?,
        serde_json::from_str(include_str!("../../../data/game/text/route_phrases.json"))
            .map_err(p)?,
    ))
}

pub struct Input<'a> {
    pub vents: &'a [Vent],
    pub sd: f64,
    /// Whole world code, so worlds that share a seed still draw apart.
    pub world_key: f64,
    pub inside: &'a dyn Fn(usize) -> bool,
    /// Distance to today's ice, km.
    pub ice_km: &'a dyn Fn(f64, f64) -> f64,
    /// Share of the ground within 100 m of (x, y) where the map draws a forest.
    pub forest: &'a dyn Fn(f64, f64) -> f64,
    /// Whether the map draws ice at (x, y) with ground height e (km).
    pub on_ice: &'a dyn Fn(f64, f64, f64) -> bool,
}

/// A place made here, for the index.
pub struct Out {
    pub kind: &'static str,
    pub x: f64,
    pub y: f64,
    pub why: String,
    pub m: Vec<(&'static str, f64)>,
    pub line: Vec<Vec<[f32; 2]>>,
    pub hint: Option<String>,
}

fn unit(sd: f64, tag: &str, x: f64, y: f64) -> f64 {
    (super::seed(sd, tag, x, y) >> 11) as f64 / (1u64 << 53) as f64
}

#[derive(Clone, Copy, Debug)]
struct Pt {
    x: f64,
    y: f64,
    /// Grid node.
    g: usize,
}

/// The walking grid: one node every `grid_m`, its height, whether it can be walked, and the
/// big rivers to cross.
struct Grid {
    n: usize,
    step: usize,
    km: f64,
    e: Vec<f64>,
    walk: Vec<bool>,
    river: Vec<f64>,
}

impl Grid {
    fn node(&self, x: f64, y: f64) -> usize {
        let i = ((x / self.km) as usize).min(self.n - 1);
        let j = ((y / self.km) as usize).min(self.n - 1);
        j * self.n + i
    }
    fn pos(&self, g: usize) -> (f64, f64) {
        (
            ((g % self.n) as f64 + 0.5) * self.km,
            ((g / self.n) as f64 + 0.5) * self.km,
        )
    }
    /// The nearest walkable node within `r` nodes.
    fn snap(&self, x: f64, y: f64, r: usize) -> Option<usize> {
        let g = self.node(x, y);
        let (i, j) = ((g % self.n) as i64, (g / self.n) as i64);
        let mut best: Option<(f64, usize)> = None;
        for dj in -(r as i64)..=r as i64 {
            for di in -(r as i64)..=r as i64 {
                let (a, b) = (i + di, j + dj);
                if a < 0 || b < 0 || a >= self.n as i64 || b >= self.n as i64 {
                    continue;
                }
                let q = (b as usize) * self.n + a as usize;
                if !self.walk[q] {
                    continue;
                }
                let d = (di * di + dj * dj) as f64;
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, q));
                }
            }
        }
        best.map(|b| b.1)
    }
}

/// A walking route between two nodes: the nodes and the time, hours (Dijkstra, walking time
/// with climbing, steep ground slower, big rivers costly to cross).
fn route(gr: &Grid, r: &Rules, a: usize, b: usize, max_h: f64) -> Option<(Vec<usize>, f64)> {
    let n = gr.n;
    let mut best: HashMap<usize, (f64, usize)> = HashMap::new();
    let mut heap = BinaryHeap::new();
    best.insert(a, (0.0, a));
    heap.push(Reverse(((0.0f64).to_bits(), a)));
    let (bx, by) = gr.pos(b);
    while let Some(Reverse((tb, g))) = heap.pop() {
        let t = f64::from_bits(tb);
        if best.get(&g).is_some_and(|&(bt, _)| t > bt) {
            continue;
        }
        if g == b {
            let mut path = vec![b];
            let mut q = b;
            while q != a {
                q = best[&q].1;
                path.push(q);
            }
            path.reverse();
            return Some((path, t));
        }
        let (gx, gy) = gr.pos(g);
        // (a bound: the straight remaining distance at walking speed)
        if t + (gx - bx).hypot(gy - by) / r.walk_kmh > max_h {
            continue;
        }
        let (i, j) = ((g % n) as i64, (g / n) as i64);
        for (di, dj) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let (ii, jj) = (i + di, j + dj);
            if ii < 0 || jj < 0 || ii >= n as i64 || jj >= n as i64 {
                continue;
            }
            let q = (jj as usize) * n + ii as usize;
            if !gr.walk[q] {
                continue;
            }
            let d = gr.km * f64::from((di * di + dj * dj) as u8).sqrt();
            let dz = gr.e[q] - gr.e[g];
            let grade = dz.abs() / (d * 1000.0);
            if grade > 1.2 {
                continue;
            }
            let steep = 1.0 + r.steep_cost * (grade - 0.25).max(0.0).powi(2);
            let mut dt = d / r.walk_kmh * steep + dz.max(0.0) / r.climb_m_per_h;
            if gr.river[q] >= r.big_river_m && gr.river[g] < r.big_river_m {
                dt += r.river_cost_km / r.walk_kmh;
            }
            let nt = t + dt;
            if best.get(&q).is_none_or(|&(bt, _)| nt < bt) {
                best.insert(q, (nt, g));
                heap.push(Reverse((nt.to_bits(), q)));
            }
        }
    }
    None
}

/// Feature types for hints (LP7a), by their row in hint_phrases.
const F_LAKE_LARGE: usize = 2;
const F_FALL: usize = 5;
const F_GORGE: usize = 6;
const F_RIVER: usize = 7;
/// Cliffs of any rock (user, 19 Dec: the map shows no rock colour, so a hint names none).
const F_CLIFF: usize = 30;
const F_SUMMIT_HIGH: usize = 12;
const F_SUMMIT_LONE: usize = 13;
const F_COL: usize = 14;
const F_RIDGE: usize = 15;
const F_GLACIER: usize = 16;
const F_DUNES: usize = 17;
const F_HOT: usize = 19;
const F_HEADLAND: usize = 21;
const F_BAY: usize = 22;
const F_CAVE: usize = 23;
const F_CRATER: usize = 26;
const F_VENT: usize = 27;
const P_TIME: usize = 28;
const P_DIR: usize = 29;

struct Feat {
    t: usize,
    x: f64,
    y: f64,
    /// Top height, m, and how far it can be made out, km.
    z: f64,
    reach: f64,
}

/// Features by 2 km bucket.
struct Feats {
    all: Vec<Feat>,
    by: HashMap<(i64, i64), Vec<usize>>,
}
impl Feats {
    fn near(&self, x: f64, y: f64, r: f64) -> Vec<usize> {
        let (bx, by) = ((x / 2.0) as i64, (y / 2.0) as i64);
        let rb = (r / 2.0).ceil() as i64;
        let mut out = Vec::new();
        for j in by - rb..=by + rb {
            for i in bx - rb..=bx + rb {
                for &f in self.by.get(&(i, j)).map_or(&[][..], |v| &v[..]) {
                    let ft = &self.all[f];
                    if (ft.x - x).hypot(ft.y - y) <= r {
                        out.push(f);
                    }
                }
            }
        }
        out
    }
}

/// A filled slot that opens a sentence takes a capital.
fn capital(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut up = true;
    for c in s.chars() {
        if up && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            up = false;
            continue;
        }
        if c.is_alphanumeric() || c == '(' || c == '"' {
            up = false;
        }
        out.push(c);
        if matches!(c, '.' | '!' | '?') {
            up = true;
        }
    }
    out
}

/// The traces of a world.
pub fn find(l: &Land, places: &mut [Place], r: &Rules, inp: &Input) -> Result<Vec<Out>, String> {
    let (team_rows, hint_rows, phrases, remain_rows, route_rows) = texts()?;
    let sd = inp.sd;
    let wk = inp.world_key;
    let u = |tag: &str, a: f64, b: f64| unit(sd, tag, a + wk, b);
    let n = l.side;
    let side_km = n as f64 * CELL_KM;

    // caves with a sump (user, 19 Dec): many caves that carry water
    for p in places.iter_mut() {
        if matches!(p.kind, "cave" | "cave network") {
            let wet = p.m.get("active").copied().unwrap_or(0.0) > 0.5;
            let sump = wet && unit(sd, "sump", p.x, p.y) < r.sump_share;
            p.m.insert("sump", f64::from(u8::from(sump)));
        }
    }

    // the walking grid
    let step = ((r.grid_m / 1000.0 / CELL_KM).round() as usize).max(1);
    let gn = n / step;
    let gkm = step as f64 * CELL_KM;
    let centre = |g: usize| ((g / gn) * step + step / 2) * n + (g % gn) * step + step / 2;
    let mut river = vec![0f64; gn * gn];
    for line in &l.lines {
        for p in line {
            let g = ((p.y / gkm) as usize).min(gn - 1) * gn + ((p.x / gkm) as usize).min(gn - 1);
            river[g] = river[g].max(p.w);
        }
    }
    let e: Vec<f64> = (0..gn * gn)
        .map(|g| f64::from(l.e[centre(g)]) * 1000.0)
        .collect();
    let still = |w: u8| matches!(w, LAKE | SEA | POND | OXBOW);
    let walk: Vec<bool> = (0..gn * gn)
        .map(|g| {
            let k = centre(g);
            (inp.inside)(k) && !still(l.water[k])
        })
        .collect();
    let gr = Grid {
        n: gn,
        step,
        km: gkm,
        e,
        walk,
        river,
    };
    let _ = gr.step;
    // the cell slope at a node's centre (20 m)
    let slope = |g: usize| {
        let k = centre(g);
        let (x, y) = (k % n, k / n);
        if x == 0 || y == 0 || x + 1 >= n || y + 1 >= n {
            return 1.0;
        }
        let dx = f64::from(l.e[k + 1] - l.e[k - 1]) / (2.0 * CELL_KM);
        let dy = f64::from(l.e[k + n] - l.e[k - n]) / (2.0 * CELL_KM);
        dx.hypot(dy)
    };
    // distance to fresh water and to the sea, in nodes (up to 8)
    let near = |is: &dyn Fn(usize) -> bool| -> Vec<u8> {
        let mut d = vec![u8::MAX; gn * gn];
        let mut q = std::collections::VecDeque::new();
        for (g, dg) in d.iter_mut().enumerate() {
            if is(g) {
                *dg = 0;
                q.push_back(g);
            }
        }
        while let Some(g) = q.pop_front() {
            if d[g] >= 8 {
                continue;
            }
            let (i, j) = (g % gn, g / gn);
            for (a, b) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                let (ii, jj) = (i as i64 + a, j as i64 + b);
                if ii < 0 || jj < 0 || ii >= gn as i64 || jj >= gn as i64 {
                    continue;
                }
                let o = jj as usize * gn + ii as usize;
                if d[o] == u8::MAX {
                    d[o] = d[g] + 1;
                    q.push_back(o);
                }
            }
        }
        d
    };
    let fresh = near(&|g| {
        let w = l.water[centre(g)];
        gr.river[g] >= 2.0 || (w != DRY && w != SEA)
    });
    let sea_d = near(&|g| l.water[centre(g)] == SEA);
    let lake_d = near(&|g| l.water[centre(g)] == LAKE);
    let water_steps = (r.water_near_m / 1000.0 / gkm).ceil() as u8;
    // the sea's share within 3 nodes, for headlands and coves
    let sea_share = |g: usize| {
        let (i, j) = ((g % gn) as i64, (g / gn) as i64);
        let (mut s, mut t) = (0, 0);
        for b in -3..=3i64 {
            for a in -3..=3i64 {
                let (ii, jj) = (i + a, j + b);
                if ii < 0 || jj < 0 || ii >= gn as i64 || jj >= gn as i64 {
                    continue;
                }
                t += 1;
                if l.water[centre(jj as usize * gn + ii as usize)] == SEA {
                    s += 1;
                }
            }
        }
        f64::from(s) / f64::from(t.max(1))
    };
    let biome = |x: f64, y: f64| l.biome_at(x, y).to_string();
    let forest = |b: &str| matches!(b, "taiga" | "temperate" | "jungle" | "cloud" | "mangrove");

    // the empty regions (PL9)
    let mut empty: Vec<(f64, f64, f64)> = Vec::new();
    // (world size, user 19 Dec: teams scale with the side, capped by the story library; empty
    // regions and remains with the area; a big empty world is fine)
    let side_k = side_km / 100.0;
    let draw_n = |lo: f64, hi: f64, tag: &str| -> usize {
        let (lo, hi) = (lo.round().max(1.0), hi.round().max(1.0));
        (lo + (u(tag, 0.0, 0.0) * (hi - lo + 1.0)).floor().min(hi - lo)) as usize
    };
    let ne = draw_n(
        r.empty_regions[0] as f64 * side_k * side_k,
        r.empty_regions[1] as f64 * side_k * side_k,
        "empty count",
    );
    for t in 0..200 {
        if empty.len() >= ne {
            break;
        }
        let tf = t as f64;
        let rad = (r.empty_size_km[0]
            + u("empty size", tf, 1.0) * (r.empty_size_km[1] - r.empty_size_km[0]))
            / 2.0;
        let x = rad + u("empty x", tf, 2.0) * (side_km - 2.0 * rad);
        let y = rad + u("empty y", tf, 3.0) * (side_km - 2.0 * rad);
        let land_here = {
            let g = gr.node(x, y);
            l.water[centre(g)] != SEA
        };
        if land_here
            && empty
                .iter()
                .all(|&(a, b, c)| (a - x).hypot(b - y) > c + rad)
        {
            empty.push((x, y, rad));
        }
    }
    let in_empty = |x: f64, y: f64| empty.iter().any(|&(a, b, c)| (a - x).hypot(b - y) < c);

    // candidate spots for each site need
    let vents = inp.vents;
    let crater_kind = |v: &Vent| matches!(v.kind, Kind::Cone | Kind::Caldera | Kind::Maar);
    let mut cands: HashMap<&str, Vec<Pt>> = HashMap::new();
    // canyons (user, 19 Dec): no site down in one, unless the site is the canyon or a cave in
    // it; gorges keep theirs (their floor is walkable)
    let mut canyon_pts: HashMap<(i64, i64), Vec<(f64, f64)>> = HashMap::new();
    for p in places.iter().filter(|p| p.kind == "canyon") {
        let pts: Vec<(f64, f64)> = if p.line.is_empty() {
            vec![(p.x, p.y)]
        } else {
            p.line
                .iter()
                .flatten()
                .map(|q| (f64::from(q[0]), f64::from(q[1])))
                .collect()
        };
        for (x, y) in pts {
            canyon_pts
                .entry(((x / 0.5) as i64, (y / 0.5) as i64))
                .or_default()
                .push((x, y));
        }
    }
    let in_canyon = |x: f64, y: f64| {
        let (bi, bj) = ((x / 0.5) as i64, (y / 0.5) as i64);
        (-1..=1).any(|dj| {
            (-1..=1).any(|di| {
                canyon_pts.get(&(bi + di, bj + dj)).is_some_and(|v| {
                    v.iter()
                        .any(|&(qx, qy)| (qx - x).hypot(qy - y) < r.canyon_clear_km)
                })
            })
        })
    };
    let mut push = |need: &'static str, x: f64, y: f64| {
        if x.min(y) < 0.0 || x.max(y) >= side_km {
            return;
        }
        let g = gr.node(x, y);
        if !gr.walk[g] || in_empty(x, y) {
            return;
        }
        if !matches!(need, "gully" | "cave_mouth" | "cave_sump") && in_canyon(x, y) {
            return;
        }
        cands.entry(need).or_default().push(Pt { x, y, g });
    };
    // gentle ground, by kind
    let dry_e: Vec<f64> = (0..gn * gn)
        .filter(|&g| gr.walk[g])
        .map(|g| gr.e[g])
        .collect();
    let high_e = {
        let mut v = dry_e.clone();
        v.sort_by(f64::total_cmp);
        v.get(((v.len() as f64) * r.high_meadow_share) as usize)
            .copied()
            .unwrap_or(f64::MAX)
    };
    for g in 0..gn * gn {
        if !gr.walk[g] {
            continue;
        }
        let (x, y) = gr.pos(g);
        let k = centre(g);
        let sl = slope(g);
        let b = biome(x, y);
        // (no camp, meadow or landing on ice; moraines lie just beyond it)
        let id = (inp.ice_km)(x, y);
        let cold = l.ground[k] == 3
            || id < r.ice_clear_km
            || (id < 1.0 && (inp.on_ice)(x, y, f64::from(l.e[k])));

        let gentle = sl < r.gentle_slope && l.water[k] == DRY && !cold;
        if !cold && id < r.moraine_km && sl < 0.3 {
            push("moraine", x, y);
        }
        if sea_d[g] == 1 {
            let ss = sea_share(g);
            if gentle {
                push("beach", x, y);
                push("coast_hut", x, y);
            }
            if ss > 0.55 {
                push("headland", x, y);
                if sl > 0.3 {
                    push("sea_stack", x, y);
                }
            } else if ss < 0.3 && ss > 0.05 {
                push("cove", x, y);
            }
        }
        if gr.river[g] >= r.river_width_m && sl < 0.3 && !cold {
            push("river_camp", x, y);
        }
        if (r.crossing_width_m[0]..=r.crossing_width_m[1]).contains(&gr.river[g]) {
            push("stream_crossing", x, y);
        }
        if !gentle {
            continue;
        }
        if fresh[g] <= water_steps {
            push("landing", x, y);
            if x.min(y) >= r.landing_edge_km && x.max(y) <= side_km - r.landing_edge_km {
                push("player_landing", x, y);
            }
        }
        if sea_d[g] > 2 {
            if forest(&b) {
                push("forest_camp", x, y);
            } else {
                push("meadow", x, y);
            }
            if gr.e[g] >= high_e {
                push("high_meadow", x, y);
            }
            if sl < r.gentle_slope / 2.0 {
                push("station", x, y);
            }
            // a valley floor: by water, below the ground around
            if fresh[g] <= 1 {
                let (i, j) = ((g % gn) as i64, (g / gn) as i64);
                let mut s = 0.0;
                let mut c = 0.0;
                for (a, bb) in [(5i64, 0i64), (-5, 0), (0, 5), (0, -5)] {
                    let (ii, jj) = (i + a, j + bb);
                    if ii >= 0 && jj >= 0 && ii < gn as i64 && jj < gn as i64 {
                        s += gr.e[jj as usize * gn + ii as usize];
                        c += 1.0;
                    }
                }
                if c > 0.0 && s / c > gr.e[g] + 20.0 {
                    push("valley_camp", x, y);
                }
            }
        }
    }
    // the land index's own places
    let summit_z: Vec<f64> = places
        .iter()
        .filter(|p| p.kind == "summit")
        .map(|p| p.z)
        .collect();
    let high_summit = {
        let mut v = summit_z.clone();
        v.sort_by(|a, b| b.total_cmp(a));
        let i = ((v.len() as f64 * r.summit_high_share) as usize).min(v.len().saturating_sub(1));
        v.get(i).copied().unwrap_or(f64::MAX)
    };
    for p in places.iter() {
        let (x, y) = (p.x, p.y);
        match p.kind {
            "summit" => {
                push("summit", x, y);
                if p.z >= high_summit {
                    push("summit_high", x, y);
                }
                // a shelter below it: gentle ground 80 to 400 m lower, within 1.5 km
                let g0 = gr.node(x, y);
                let rr = (1.5 / gkm) as i64;
                let (i, j) = ((g0 % gn) as i64, (g0 / gn) as i64);
                let mut best: Option<(f64, usize)> = None;
                for b in -rr..=rr {
                    for a in -rr..=rr {
                        let (ii, jj) = (i + a, j + b);
                        if ii < 0 || jj < 0 || ii >= gn as i64 || jj >= gn as i64 {
                            continue;
                        }
                        let g = jj as usize * gn + ii as usize;
                        let drop = p.z - gr.e[g];
                        if gr.walk[g] && (80.0..400.0).contains(&drop) && slope(g) < 0.25 {
                            let key = unit(sd, "shelter", gr.pos(g).0, gr.pos(g).1);
                            if best.is_none_or(|(bk, _)| key < bk) {
                                best = Some((key, g));
                            }
                        }
                    }
                }
                if let Some((_, g)) = best {
                    let (sx, sy) = gr.pos(g);
                    push("summit_shelter", sx, sy);
                }
            }
            "col" => push("col", x, y),
            "ridge" => push("ridge", x, y),
            "crag" | "way" => {
                push("cliff", x, y);
                push("boulder", x, y);
            }
            "shelter" => push("boulder", x, y),
            "canyon" | "gorge" | "fall" => push("gully", x, y),
            "cave" | "cave network" | "lava tube" => {
                push("cave_mouth", x, y);
                if p.m.get("sump").copied().unwrap_or(0.0) > 0.5 {
                    push("cave_sump", x, y);
                }
            }
            "lake" if p.m.get("area_ha").copied().unwrap_or(0.0) >= 1.0 => {
                // the shore: the nearest walkable node
                if let Some(g) = gr.snap(x, y, 4) {
                    let (sx, sy) = gr.pos(g);
                    push("lake_shore", sx, sy);
                    if vents.iter().any(|v| {
                        (crater_kind(v) || matches!(v.kind, Kind::Strato))
                            && (v.x - x).hypot(v.y - y) < 0.5 * v.r
                    }) {
                        push("crater_lake", sx, sy);
                    }
                }
            }
            _ => {}
        }
    }
    for v in vents.iter().filter(|v| crater_kind(v)) {
        let rim = match v.kind {
            Kind::Caldera => 0.38,
            Kind::Maar => 0.45,
            _ => 0.3,
        } * v.r;
        let a = unit(sd, "rim", v.x, v.y) * std::f64::consts::TAU;
        push("crater_rim", v.x + rim * a.cos(), v.y + rim * a.sin());
    }
    // a seeded order within each list
    for (need, v) in cands.iter_mut() {
        v.sort_by(|a, b| unit(sd, need, a.x + wk, a.y).total_cmp(&unit(sd, need, b.x + wk, b.y)));
    }
    let empty_v: Vec<Pt> = Vec::new();
    let cand = |need: &str| cands.get(need).unwrap_or(&empty_v);
    // (a forest camp stands among the trees the map draws, checked on the map's own cover)
    let site_memo: std::cell::RefCell<HashMap<(usize, bool), bool>> = Default::default();
    let site_ok = |need: &str, p: &Pt| -> bool {
        if need != "forest_camp" {
            return true;
        }
        *site_memo
            .borrow_mut()
            .entry((p.g, true))
            .or_insert_with(|| (inp.forest)(p.x, p.y) >= r.forest_share)
    };

    // features for the hints (LP7a): landmarks only, each with how far it can be made out
    // (user, 19 Dec: what a walker could sight, not small things near the site)
    let reach_of = |t: usize| -> f64 {
        r.landmarks
            .get(&format!("HP-{:02}", t + 1))
            .copied()
            .unwrap_or(0.0)
    };
    let mut all: Vec<Feat> = Vec::new();
    let add = |all: &mut Vec<Feat>, t: usize, x: f64, y: f64, z: f64| {
        let reach = reach_of(t);
        if reach > 0.0 {
            all.push(Feat { t, x, y, z, reach });
        }
    };
    for p in places.iter() {
        let (x, y, z) = (p.x, p.y, p.z);
        let m = |k: &str| p.m.get(k).copied().unwrap_or(0.0);
        match p.kind {
            "lake" if m("area_ha") >= r.large_lake_ha => add(&mut all, F_LAKE_LARGE, x, y, z),
            "fall" if m("height") >= 10.0 => add(&mut all, F_FALL, x, y, z),
            "gorge" | "canyon" => add(&mut all, F_GORGE, x, y, z),
            "crag" | "way" if m("height") >= r.landmark_cliff_m => {
                add(&mut all, F_CLIFF, x, y, z + m("height") / 2.0)
            }
            "summit" => {
                // (user, 19 Dec: "big peak" only for a big peak: prominent and the highest
                // summit around; a lone hill has no higher summit for several km)
                let higher_within = |km: f64| {
                    places
                        .iter()
                        .any(|q| q.kind == "summit" && q.z > z && (q.x - x).hypot(q.y - y) <= km)
                };
                if m("prominence") >= r.big_peak_prominence_m && !higher_within(r.big_peak_km) {
                    add(&mut all, F_SUMMIT_HIGH, x, y, z);
                }
                if m("prominence") >= r.lone_hill_prominence_m && !higher_within(r.lone_hill_km) {
                    add(&mut all, F_SUMMIT_LONE, x, y, z);
                }
            }
            "col" => add(&mut all, F_COL, x, y, z),
            "ridge" => add(&mut all, F_RIDGE, x, y, z),
            "glacier" => add(&mut all, F_GLACIER, x, y, z + 150.0),
            "geothermal" => add(&mut all, F_HOT, x, y, z + 30.0),
            _ => {}
        }
    }
    for v in vents {
        let g = gr.node(v.x, v.y);
        let t = if crater_kind(v) { F_CRATER } else { F_VENT };
        add(&mut all, t, v.x, v.y, gr.e[g]);
    }
    {
        // big rivers, dunes and coast shapes, one per km at most
        let mut seen: HashMap<(usize, i64, i64), ()> = HashMap::new();
        for g in 0..gn * gn {
            let (x, y) = gr.pos(g);
            let mut once = |t: usize, all: &mut Vec<Feat>| {
                if seen.insert((t, x as i64, y as i64), ()).is_none() {
                    add(all, t, x, y, gr.e[g]);
                }
            };
            if gr.river[g] >= r.big_river_m {
                once(F_RIVER, &mut all);
            }
            let k = centre(g);
            if l.dune[k] > 0.0 {
                once(F_DUNES, &mut all);
            }
            if sea_d[g] == 1 && gr.walk[g] {
                let ss = sea_share(g);
                if ss > 0.55 {
                    once(F_HEADLAND, &mut all);
                } else if ss < 0.3 && ss > 0.05 {
                    once(F_BAY, &mut all);
                }
            }
        }
    }
    let mut by: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, f) in all.iter().enumerate() {
        by.entry(((f.x / 2.0) as i64, (f.y / 2.0) as i64))
            .or_default()
            .push(i);
    }
    let feats = Feats { all, by };
    // whether a walker at a (eyes 2 m up) can make out feature f: within its reach, and no
    // ground rises above the sight line (the earth's curve counted)
    let seen_from = |a: &Pt, f: &Feat| -> bool {
        let d = (f.x - a.x).hypot(f.y - a.y);
        if d > f.reach {
            return false;
        }
        let z0 = gr.e[a.g] + 2.0;
        let steps = (d / (gr.km * 0.5)).ceil().max(1.0) as usize;
        // (the grid's heights read between its nodes; the first and last 150 m are the
        // walker's and the feature's own ground)
        let at = |x: f64, y: f64| -> f64 {
            let fx = (x / gr.km - 0.5).clamp(0.0, (gr.n - 1) as f64);
            let fy = (y / gr.km - 0.5).clamp(0.0, (gr.n - 1) as f64);
            let (i, j) = ((fx as usize).min(gr.n - 2), (fy as usize).min(gr.n - 2));
            let (u, v) = (fx - i as f64, fy - j as f64);
            let e = |a: usize, b: usize| gr.e[b * gr.n + a];
            (e(i, j) * (1.0 - u) + e(i + 1, j) * u) * (1.0 - v)
                + (e(i, j + 1) * (1.0 - u) + e(i + 1, j + 1) * u) * v
        };
        (1..steps).all(|i| {
            let t = i as f64 / steps as f64;
            let dd = t * d;
            if dd < 0.15 || d - dd < 0.15 {
                return true;
            }
            let (x, y) = (a.x + t * (f.x - a.x), a.y + t * (f.y - a.y));
            let line = z0 + t * (f.z - z0) - dd * (d - dd) / (2.0 * 6371.0) * 1000.0;
            at(x, y) <= line + r.sight_slack_m
        })
    };
    // (from the site or the highest ground a short walk around it, where one looks out from)
    let seen = |a: &Pt, f: &Feat| -> bool {
        if seen_from(a, f) {
            return true;
        }
        let n = (r.lookout_km / gr.km).ceil() as i64;
        let (i0, j0) = ((a.g % gr.n) as i64, (a.g / gr.n) as i64);
        let mut best = a.g;
        for j in j0 - n..=j0 + n {
            for i in i0 - n..=i0 + n {
                if i < 0 || j < 0 || i >= gr.n as i64 || j >= gr.n as i64 {
                    continue;
                }
                let q = j as usize * gr.n + i as usize;
                let (x, y) = gr.pos(q);
                if gr.walk[q] && (x - a.x).hypot(y - a.y) <= r.lookout_km && gr.e[q] > gr.e[best] {
                    best = q;
                }
            }
        }
        let (x, y) = gr.pos(best);
        best != a.g && seen_from(&Pt { x, y, g: best }, f)
    };

    // a phrasing row by its feature type (HP-01 is type 0)
    let ph = |i: usize| -> &PhraseRow {
        let id = format!("HP-{:02}", i + 1);
        phrases.iter().find(|p| p.id == id).unwrap_or(&phrases[i])
    };
    let phrase = |row: usize, tag: f64| -> String {
        let p = ph(row);
        let opts = [&p.phrasing_1, &p.phrasing_2, &p.phrasing_3];
        opts[((tag * 3.0) as usize).min(2)].clone()
    };
    // the hours a time word stands for
    let time_band = |h: f64| -> (f64, f64) {
        let b = [0.0, 1.5, 5.0, 9.0, 13.0, 22.0, 99.0];
        let i = b.iter().rposition(|&x| h >= x).unwrap_or(0).min(5);
        (b[i], b[i + 1])
    };
    let time_words = |h: f64| -> String {
        let p = ph(P_TIME);
        let more: Vec<&str> = p.more.split(';').map(str::trim).collect();
        let w = if h < 1.5 {
            p.phrasing_1.as_str()
        } else if h < 5.0 {
            p.phrasing_2.as_str()
        } else if h < 9.0 {
            p.phrasing_3.as_str()
        } else if h < 13.0 {
            more.first().copied().unwrap_or("a long day")
        } else if h < 22.0 {
            more.get(1).copied().unwrap_or("two days")
        } else {
            more.get(2).copied().unwrap_or("three days")
        };
        w.to_string()
    };
    // the eight winds (map y grows southward): (index, centre angle; east 0, north 90)
    let dir_of = |dx: f64, dy: f64| -> (usize, f64) {
        let a = ((-dy).atan2(dx).to_degrees() + 360.0) % 360.0;
        let s = (((a + 22.5) / 45.0) as usize) % 8;
        // sectors from east, counter-clockwise: E NE N NW W SW S SE
        let idx = [2, 4, 0, 5, 3, 7, 1, 6][s];
        (idx, s as f64 * 45.0)
    };
    let dir_word = |i: usize| -> String {
        let p = ph(P_DIR);
        let more: Vec<&str> = p.more.split(';').map(str::trim).collect();
        let named = |w: &str| {
            more.iter()
                .find(|m| **m == w)
                .copied()
                .unwrap_or(w)
                .to_string()
        };
        match i {
            0 => p.phrasing_1.clone(),
            1 => p.phrasing_2.clone(),
            2 => p.phrasing_3.clone(),
            3 => more.first().copied().unwrap_or("west").to_string(),
            4 => named("north-east"),
            5 => named("north-west"),
            6 => named("south-east"),
            _ => named("south-west"),
        }
    };

    // the walk read from a team's route, for the pages without a clear landmark (LP7e; user,
    // 19 Dec, option A: the {WAY} slot inside the page's own line)
    let rp = |id: &str, tag: f64| -> String {
        let Some(row) = route_rows.iter().find(|w| w.id == id) else {
            return String::new();
        };
        let opts: Vec<&String> = [&row.phrasing_1, &row.phrasing_2, &row.phrasing_3]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect();
        opts[((tag * opts.len() as f64) as usize).min(opts.len() - 1)].clone()
    };
    let way_of = |path: &[usize], a: Pt, b: Pt, hours: f64, need: &str| -> String {
        const OTHER: u8 = 0;
        const RIVER: u8 = 1;
        const SHORE: u8 = 2;
        const LAKESIDE: u8 = 3;
        const RIDGE: u8 = 4;
        const VALLEY: u8 = 5;
        const ICE: u8 = 6;
        const FOREST: u8 = 7;
        const FLAT: u8 = 8;
        let n = path.len();
        if n < 2 {
            return String::new();
        }
        // what each node of the walk is, seen across the walking line
        let lab: Vec<u8> = (0..n)
            .map(|i| {
                let g = path[i];
                let (x, y) = gr.pos(g);
                // (glacier ice itself, not a snow bed beside it)
                if (inp.ice_km)(x, y) < 0.05 {
                    return ICE;
                }
                if sea_d[g] <= 1 {
                    return SHORE;
                }
                if lake_d[g] <= 1 {
                    return LAKESIDE;
                }
                if gr.river[g] >= r.river_width_m {
                    return RIVER;
                }
                let (p, q) = (path[i.saturating_sub(1)], path[(i + 1).min(n - 1)]);
                let (px, py) = gr.pos(p);
                let (qx, qy) = gr.pos(q);
                let (dx, dy) = (qx - px, qy - py);
                let len = dx.hypot(dy).max(1e-9);
                let side = |s: f64| {
                    let (sx, sy) = (x - dy / len * s, y + dx / len * s);
                    gr.e[gr.node(sx.clamp(0.0, side_km - 0.01), sy.clamp(0.0, side_km - 0.01))]
                };
                let (l1, l2) = (side(0.4) - gr.e[g], side(-0.4) - gr.e[g]);
                if l1 < -r.way_relief_m && l2 < -r.way_relief_m {
                    return RIDGE;
                }
                if l1 > r.way_relief_m && l2 > r.way_relief_m {
                    return VALLEY;
                }
                if forest(&biome(x, y)) {
                    return FOREST;
                }
                if slope(g) < r.gentle_slope {
                    return FLAT;
                }
                OTHER
            })
            .collect();
        // runs of one kind; a step is (position, phrasing row, priority, length km)
        let mut steps: Vec<(usize, &str, u8, f64)> = Vec::new();
        let mut i = 0;
        while i < n {
            let mut j = i;
            while j + 1 < n && lab[j + 1] == lab[i] {
                j += 1;
            }
            let km = (j - i + 1) as f64 * gr.km;
            let (e0, e1) = (gr.e[path[i]], gr.e[path[j]]);
            let (mx, my) = gr.pos(path[(i + j) / 2]);
            match lab[i] {
                RIVER if km >= r.way_step_km => {
                    steps.push((i, if e1 < e0 { "RP-01" } else { "RP-02" }, 1, km))
                }
                RIVER if i > 0 && j + 1 < n => steps.push((i, "RP-03", 3, km)),
                SHORE if km >= r.way_step_km => steps.push((i, "RP-06", 1, km)),
                LAKESIDE if km >= r.way_step_km => steps.push((i, "RP-07", 1, km)),
                RIDGE if km >= r.way_step_km => steps.push((i, "RP-05", 1, km)),
                ICE if km >= r.way_step_km => steps.push((i, "RP-12", 2, km)),
                FOREST if km >= r.way_step_km && (inp.forest)(mx, my) >= r.forest_share => {
                    steps.push((i, "RP-11", 1, km))
                }
                VALLEY if km >= 1.5 * r.way_step_km => {
                    steps.push((i, if e1 > e0 { "RP-13" } else { "RP-14" }, 1, km))
                }
                FLAT if km >= 2.0 * r.way_step_km => steps.push((i, "RP-10", 0, km)),
                _ => {}
            }
            i = j + 1;
        }
        // a col crossed: the walk's high point by a col, with ground falling to both ends
        if let Some(t) = (1..n - 1).max_by(|&p, &q| gr.e[path[p]].total_cmp(&gr.e[path[q]])) {
            let (tx, ty) = gr.pos(path[t]);
            let zt = gr.e[path[t]];
            if zt - gr.e[path[0]] >= 50.0
                && zt - gr.e[path[n - 1]] >= 50.0
                && feats
                    .near(tx, ty, 0.4)
                    .iter()
                    .any(|&f| feats.all[f].t == F_COL)
            {
                steps.push((t, "RP-04", 3, 0.0));
            }
        }
        // where the site lies, and the steps that only repeat it
        let end = match need {
            "river_camp" | "stream_crossing" => "RE-02",
            "summit" | "summit_high" | "crater_rim" => "RE-03",
            "col" => "RE-04",
            "beach" | "coast_hut" | "cove" | "headland" | "sea_stack" => "RE-05",
            "lake_shore" | "crater_lake" => "RE-06",
            "meadow" | "high_meadow" | "landing" | "station" | "valley_camp" => "RE-07",
            "cliff" | "boulder" | "gully" => "RE-08",
            "cave_mouth" => "RE-09",
            "forest_camp" => "RE-10",
            _ => "",
        };
        let repeats = |id: &str| {
            matches!(
                (end, id),
                ("RE-02", "RP-01" | "RP-02")
                    | ("RE-04", "RP-04")
                    | ("RE-05", "RP-06")
                    | ("RE-06", "RP-07")
                    | ("RE-10", "RP-11")
            )
        };
        steps.retain(|s| !repeats(s.1));
        if steps.is_empty() {
            let climb = gr.e[path[n - 1]] - gr.e[path[0]];
            if climb > 150.0 {
                steps.push((0, "RP-08", 0, 0.0));
            } else if climb < -150.0 {
                steps.push((0, "RP-09", 0, 0.0));
            }
        }
        // the three that matter most (crossings first, then the longest), in walking order
        steps.sort_by(|p, q| q.2.cmp(&p.2).then(q.3.total_cmp(&p.3)));
        // (each kind of step once)
        let mut seen: Vec<&str> = Vec::new();
        steps.retain(|s| {
            let new = !seen.contains(&s.1);
            seen.push(s.1);
            new
        });
        steps.truncate(3);
        steps.sort_by_key(|s| s.0);
        if steps.is_empty() && end.is_empty() {
            return String::new();
        }
        let tag = |k: f64| unit(sd, "way word", b.x + k, b.y);
        let (di, _) = dir_of(b.x - a.x, b.y - a.y);
        let shape = match steps.len() {
            0 | 1 => "RW-01",
            2 => "RW-02",
            _ => "RW-03",
        };
        let mut w = rp(shape, tag(9.0));
        for (k, st) in steps.iter().enumerate() {
            w = w.replace(&format!("{{S{}}}", k + 1), &rp(st.1, tag(k as f64)));
        }
        if steps.is_empty() {
            w = w.replace("{S1} ", "");
        }
        let e = if end.is_empty() {
            String::new()
        } else {
            rp(end, tag(5.0))
        };
        w = if e.is_empty() {
            w.replace(" {END}", "")
        } else {
            w.replace("{END}", &e)
        };
        w.replace("{TIME}", &time_words(hours))
            .replace("{DIR}", &dir_word(di))
    };

    // the hint on a page at site `a` pointing to site `b` (LP7), or the way's (LP7e)
    let make_hint = |page: &str,
                     a: Pt,
                     b: Pt,
                     hours: f64,
                     plain: bool,
                     walk: Option<(&[usize], &str)>|
     -> (String, u8, Vec<(f64, f64)>) {
        let Some(h) = hint_rows.iter().find(|h| h.page_id == page) else {
            return (String::new(), 0, Vec::new());
        };
        let slots = usize::from(h.hint.contains("{F1}")) + usize::from(h.hint.contains("{F2}"));
        let fall = |h: &HintRow| {
            let (di, _) = dir_of(b.x - a.x, b.y - a.y);
            // (the page's line with the walk in it, where the route says enough)
            if !h.fallback_with_the_way.is_empty()
                && let Some((path, need)) = walk
            {
                let w = way_of(path, a, b, hours, need);
                if !w.is_empty() {
                    return (
                        capital(&h.fallback_with_the_way.replace("{WAY}", &w)),
                        3u8,
                        Vec::new(),
                    );
                }
            }
            (
                capital(
                    &h.fallback_hint
                        .replace("{DIR}", &dir_word(di))
                        .replace("{TIME}", &time_words(hours)),
                ),
                2u8,
                Vec::new(),
            )
        };
        if plain {
            return fall(h);
        }
        // the landmarks of the area the hint aims at, by type: how rare the type is in the
        // region, and whether the walker at the previous site can make one of them out
        let mut types: BTreeMap<usize, (usize, usize, bool)> = BTreeMap::new();
        for f in feats.near(b.x, b.y, r.area_km) {
            let ft = &feats.all[f];
            let v = types.entry(ft.t).or_insert((0, f, false));
            v.2 = v.2 || seen(&a, ft);
        }
        for (t, v) in types.iter_mut() {
            v.0 = feats
                .near(b.x, b.y, r.region_km)
                .iter()
                .filter(|&&f| feats.all[f].t == *t)
                .count();
        }
        // the kinds a slot accepts, where its sentence needs one
        let accepts = |slot: &str, t: usize| -> bool {
            let Some(kind) = r.slot_types.get(page).and_then(|m| m.get(slot)) else {
                return true;
            };
            let summit = [F_SUMMIT_HIGH, F_SUMMIT_LONE];
            let side = [
                F_SUMMIT_HIGH,
                F_SUMMIT_LONE,
                F_RIDGE,
                F_GLACIER,
                F_CRATER,
                F_VENT,
            ];
            match kind.as_str() {
                "river" => [F_RIVER, F_GORGE, F_FALL].contains(&t),
                "height" => side.contains(&t) || t == F_COL || t == F_CLIFF,
                "side" => side.contains(&t) || t == F_CLIFF,
                "summit" => summit.contains(&t),
                "col" => t == F_COL,
                "ridge" => [F_RIDGE, F_COL].contains(&t) || summit.contains(&t),
                "landform" => [F_GLACIER, F_RIDGE, F_COL, F_CLIFF].contains(&t),
                "lake" => t == F_LAKE_LARGE,
                "crater" => [F_CRATER, F_LAKE_LARGE].contains(&t),
                "low" => [F_LAKE_LARGE, F_RIVER, F_GORGE, F_FALL, F_DUNES, F_BAY].contains(&t),
                "not_col" => t != F_COL,
                "not_river" => ![F_RIVER, F_GORGE, F_FALL].contains(&t),
                "not_cave" => t != F_CAVE,
                _ => true,
            }
        };
        // (seen first, then the rarest)
        let mut order: Vec<(bool, usize, usize)> =
            types.iter().map(|(&t, &(c, _, sn))| (!sn, c, t)).collect();
        order.sort();
        order.truncate(8);
        let seen_t = |t: usize| types.get(&t).is_some_and(|v| v.2);
        let d = (b.x - a.x).hypot(b.y - a.y);
        let (di, dc) = dir_of(b.x - a.x, b.y - a.y);
        // a place described by type t1 (and t2 near it), in that direction and walking time
        let (b0, b1) = time_band(hours);
        let pace = d / hours.max(0.1);
        let (lo, hi) = (b0 * pace, b1 * pace);
        // (a landmark in sight is told apart among those in sight that way; one out of sight,
        // among those the stated walking time can reach)
        let matches = |t1: usize, t2: Option<usize>| -> bool {
            let in_sight = seen_t(t1);
            let reach = if in_sight {
                feats
                    .all
                    .iter()
                    .filter(|f| f.t == t1)
                    .map(|f| f.reach)
                    .fold(0.0, f64::max)
            } else {
                hi + r.area_km
            };
            let hits: Vec<(f64, f64)> = feats
                .near(a.x, a.y, reach)
                .into_iter()
                .filter(|&f| {
                    let ft = &feats.all[f];
                    if ft.t != t1 {
                        return false;
                    }
                    let dd = (ft.x - a.x).hypot(ft.y - a.y);
                    if in_sight {
                        if !seen(&a, ft) {
                            return false;
                        }
                    } else if dd < lo - r.area_km || dd > hi + r.area_km {
                        return false;
                    }
                    let ang = (-(ft.y - a.y)).atan2(ft.x - a.x).to_degrees();
                    let diff = ((ang - dc + 540.0) % 360.0 - 180.0).abs();
                    if diff > r.match_dir_deg {
                        return false;
                    }
                    t2.is_none_or(|t2| {
                        feats
                            .near(ft.x, ft.y, r.area_km)
                            .iter()
                            .any(|&g| feats.all[g].t == t2)
                    })
                })
                .map(|f| (feats.all[f].x, feats.all[f].y))
                .collect();
            // a reader walks the stated way for the stated time: the right feature must be
            // the nearest match to where the words point, clearly nearer than any other
            let (px, py) = (
                a.x + 0.5 * (lo + hi) * dc.to_radians().cos(),
                a.y - 0.5 * (lo + hi) * dc.to_radians().sin(),
            );
            // (one river, coast or dune field is one feature: the instances chained less than
            // a link apart belong to the one by the site)
            let mut mine: Vec<bool> = hits
                .iter()
                .map(|&(x, y)| (x - b.x).hypot(y - b.y) <= r.area_km)
                .collect();
            loop {
                let mut grew = false;
                for i in 0..hits.len() {
                    if !mine[i]
                        && (0..hits.len()).any(|j| {
                            mine[j]
                                && (hits[i].0 - hits[j].0).hypot(hits[i].1 - hits[j].1) <= r.link_km
                        })
                    {
                        mine[i] = true;
                        grew = true;
                    }
                }
                if !grew {
                    break;
                }
            }
            let mut right = f64::MAX;
            let mut other = f64::MAX;
            for (i, &(x, y)) in hits.iter().enumerate() {
                let dp = (x - px).hypot(y - py);
                if mine[i] {
                    right = right.min(dp);
                } else {
                    other = other.min(dp);
                }
            }
            right < f64::MAX && other > r.clear_ratio * right.max(0.3)
        };
        // (a slot after "above" or "over" names a landmark the site stands higher than;
        // after "below" or "under", one it stands lower than: in height, as walkers mean it)
        let rel_ok = |slot: &str, t: usize| -> bool {
            let Some(at) = h.hint.find(slot) else {
                return true;
            };
            let word = h.hint[..at]
                .split_whitespace()
                .last()
                .unwrap_or("")
                .to_lowercase();
            let sign = match word.as_str() {
                "above" | "over" => 1.0,
                "below" | "under" | "beneath" => -1.0,
                _ => return true,
            };
            feats
                .near(b.x, b.y, r.area_km)
                .into_iter()
                .filter(|&f| feats.all[f].t == t)
                .min_by(|&p, &q| {
                    let (fp, fq) = (&feats.all[p], &feats.all[q]);
                    (fp.x - b.x)
                        .hypot(fp.y - b.y)
                        .total_cmp(&(fq.x - b.x).hypot(fq.y - b.y))
                })
                .is_some_and(|f| sign * (gr.e[b.g] - feats.all[f].z) >= r.relief_m)
        };
        let mut pick: Option<Vec<usize>> = None;
        if slots == 1 {
            for &(_, _, t) in &order {
                if accepts("F1", t) && rel_ok("{F1}", t) && seen_t(t) && matches(t, None) {
                    pick = Some(vec![t]);
                    break;
                }
            }
        } else if slots >= 2 {
            'o: for i in 0..order.len() {
                for j in 0..order.len() {
                    let (ti, tj) = (order[i].2, order[j].2);
                    if i != j
                        && accepts("F1", ti)
                        && accepts("F2", tj)
                        && rel_ok("{F1}", ti)
                        && rel_ok("{F2}", tj)
                        && (seen_t(ti) || seen_t(tj))
                        && matches(ti, Some(tj))
                    {
                        pick = Some(vec![ti, tj]);
                        break 'o;
                    }
                }
            }
        } else {
            pick = Some(Vec::new());
        }
        let Some(ts) = pick else {
            return fall(h);
        };
        // (where the named landmarks stand: the one of each type nearest the site)
        let at: Vec<(f64, f64)> = ts
            .iter()
            .filter_map(|&t| {
                feats
                    .near(b.x, b.y, r.area_km)
                    .into_iter()
                    .filter(|&f| feats.all[f].t == t)
                    .map(|f| (feats.all[f].x, feats.all[f].y))
                    .min_by(|p, q| {
                        (p.0 - b.x)
                            .hypot(p.1 - b.y)
                            .total_cmp(&(q.0 - b.x).hypot(q.1 - b.y))
                    })
            })
            .collect();
        let mut s = h.hint.clone();
        for (i, t) in ts.iter().enumerate() {
            let w = phrase(*t, unit(sd, "hint word", b.x + i as f64, b.y));
            s = s.replace(if i == 0 { "{F1}" } else { "{F2}" }, &w);
        }
        (
            capital(
                &s.replace("{DIR}", &dir_word(di))
                    .replace("{TIME}", &time_words(hours)),
            ),
            1u8,
            at,
        )
    };

    // the lost teams (PL8, LP2)
    let mut out: Vec<Out> = Vec::new();
    let mut taken: Vec<(f64, f64)> = Vec::new();
    let free = |p: &Pt, taken: &[(f64, f64)], gap: f64| {
        taken.iter().all(|&(x, y)| (x - p.x).hypot(y - p.y) >= gap)
    };
    let want = draw_n(
        (r.teams_per_world[0] as f64 * side_k).max(r.teams_min as f64),
        r.teams_per_world[1] as f64 * side_k,
        "team count",
    )
    .min(r.teams.len());
    let mut order: Vec<&Team> = r.teams.iter().collect();
    order.sort_by(|a, b| {
        let ka = unit(sd + wk, &format!("team {}", a.id), 0.0, 0.0);
        let kb = unit(sd + wk, &format!("team {}", b.id), 0.0, 0.0);
        // (a team that follows another comes after it)
        (a.with.is_some(), ka)
            .partial_cmp(&(b.with.is_some(), kb))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut placed: HashMap<String, Vec<Pt>> = HashMap::new();
    let mut first_sites: Vec<(usize, Pt)> = Vec::new();
    let team_no = |id: &str| id[3..].parse::<usize>().unwrap_or(0);
    let max_h = 60.0;
    for tm in order {
        if placed.len() >= want {
            break;
        }
        if let Some(w) = &tm.with
            && !placed.contains_key(w)
        {
            continue;
        }
        let ns = tm.sites.len();
        let mut sites: Option<Vec<Pt>> = None;
        // (user: teams as spread out as they can be; where they cannot, still placed closer)
        for gap in [r.team_gap_km, r.site_gap_km] {
            if sites.is_some() {
                break;
            }
            if tm.dive {
                // (user: the dive team only where more than two caves have a sump)
                if cand("cave_sump").len() > 2 {
                    sites = cand("cave_sump")
                        .iter()
                        .find(|p| free(p, &taken, gap))
                        .map(|&p| vec![p; ns]);
                }
            } else if tm.close {
                for &p in cand(&tm.sites[0]).iter().take(40) {
                    if !free(&p, &taken, gap) {
                        continue;
                    }
                    let mut v = vec![p];
                    for i in 1..ns {
                        let a = unit(sd, "station", p.x + i as f64, p.y) * std::f64::consts::TAU;
                        let rr =
                            r.station_km * (0.3 + 0.7 * unit(sd, "station r", p.x, p.y + i as f64));
                        // (turned round the first site until it is on the map: a story has all
                        // its sites)
                        let spot = (0..8).find_map(|t| {
                            let a = a + f64::from(t) * std::f64::consts::TAU / 8.0;
                            let (x, y) = (p.x + rr * a.cos(), p.y + rr * a.sin());
                            let c = |v: f64| ((v.max(0.0) / CELL_KM) as usize).min(n - 1);
                            let on = (inp.inside)(l.k(c(x), c(y)));
                            on.then(|| gr.snap(x, y, 1))
                                .flatten()
                                .map(|g| Pt { x, y, g })
                        });
                        v.extend(spot);
                    }
                    if v.len() == ns {
                        sites = Some(v);
                        break;
                    }
                }
            } else {
                let follow = |i: usize| -> Option<Pt> {
                    let w = tm.with.as_ref()?;
                    let f = tm.follows.iter().find(|f| f[0] == i)?;
                    placed.get(w).and_then(|v| v.get(f[1])).copied()
                };
                let aim_c: Vec<Pt> = if let Some(p) = follow(tm.aim) {
                    vec![p]
                } else {
                    // (teams spread over the map: the aims farthest from the teams already placed)
                    let near = |p: &Pt| {
                        taken
                            .iter()
                            .map(|&(x, y)| (x - p.x).hypot(y - p.y))
                            .fold(f64::MAX, f64::min)
                    };
                    let mut c: Vec<Pt> = cand(&tm.sites[tm.aim])
                        .iter()
                        .filter(|p| free(p, &taken, gap) && site_ok(&tm.sites[tm.aim], p))
                        .take(60)
                        .copied()
                        .collect();
                    c.sort_by(|a, b| near(b).total_cmp(&near(a)));
                    c.truncate(12);
                    c
                };
                'aim: for aim in aim_c {
                    let mut v: Vec<Option<Pt>> = vec![None; ns];
                    v[tm.aim] = Some(aim);
                    if tm.aim > 0 {
                        // the landing, at a sensible walk from the aim
                        let starts: Vec<Pt> = if let Some(p) = follow(0) {
                            vec![p]
                        } else {
                            cand(&tm.sites[0])
                                .iter()
                                .filter(|p| {
                                    let d = (p.x - aim.x).hypot(p.y - aim.y);
                                    (r.route_km[0]..=r.route_km[1]).contains(&d)
                                        && free(p, &taken, gap)
                                        && site_ok(&tm.sites[0], p)
                                })
                                .take(6)
                                .copied()
                                .collect()
                        };
                        let mut ok = false;
                        'start: for s in starts {
                            let Some((path, _)) = route(&gr, r, s.g, aim.g, max_h) else {
                                continue;
                            };
                            v[0] = Some(s);
                            let mut used = vec![(s.x, s.y), (aim.x, aim.y)];
                            for i in 1..tm.aim {
                                if let Some(p) = follow(i) {
                                    v[i] = Some(p);
                                    continue;
                                }
                                let tgt = path[(path.len() - 1) * i / tm.aim];
                                let (tx, ty) = gr.pos(tgt);
                                let best = cand(&tm.sites[i])
                                    .iter()
                                    .filter(|p| {
                                        (p.x - tx).hypot(p.y - ty) <= r.site_search_km
                                            && free(p, &used, r.site_gap_km)
                                            && free(p, &taken, gap)
                                            && site_ok(&tm.sites[i], p)
                                    })
                                    .min_by(|a, b| {
                                        (a.x - tx)
                                            .hypot(a.y - ty)
                                            .total_cmp(&(b.x - tx).hypot(b.y - ty))
                                    });
                                match best {
                                    Some(&p) => {
                                        v[i] = Some(p);
                                        used.push((p.x, p.y));
                                    }
                                    None => continue 'start,
                                }
                            }
                            ok = true;
                            break;
                        }
                        if !ok {
                            continue 'aim;
                        }
                    }
                    // sites after the aim, a short walk on from the one before
                    for i in tm.aim + 1..ns {
                        if let Some(p) = follow(i) {
                            v[i] = Some(p);
                            continue;
                        }
                        let prev = v[i - 1].unwrap_or(aim);
                        let used: Vec<(f64, f64)> =
                            v.iter().flatten().map(|p| (p.x, p.y)).collect();
                        let next = cand(&tm.sites[i]).iter().find(|p| {
                            let d = (p.x - prev.x).hypot(p.y - prev.y);
                            (r.after_aim_km[0]..=r.after_aim_km[1]).contains(&d)
                                && free(p, &used, r.site_gap_km)
                                && free(p, &taken, gap)
                                && site_ok(&tm.sites[i], p)
                                && route(&gr, r, prev.g, p.g, max_h).is_some()
                        });
                        match next {
                            Some(&p) => v[i] = Some(p),
                            None => continue 'aim,
                        }
                    }
                    sites = Some(v.into_iter().flatten().collect());
                    break;
                }
            }
        }
        let Some(sites) = sites else {
            continue;
        };
        if sites.len() != ns {
            continue;
        }
        let rows: Vec<&TeamRow> = team_rows
            .iter()
            .filter(|t| t.id.starts_with(&format!("{}-", tm.id)))
            .collect();
        let name = rows.first().map_or(tm.id.clone(), |t| t.team.clone());
        let year: f64 = rows
            .first()
            .and_then(|t| {
                t.year_after_emergence
                    .trim_start_matches("Year ")
                    .parse()
                    .ok()
            })
            .unwrap_or(0.0);
        let tno = team_no(&tm.id) as f64;
        // the walk between sites, and the hint on each page; where no clear hint points to a
        // site, another spot of the same kind nearby is tried first (LP7d)
        let mut sites = sites;
        let plain = tm.dive || tm.close;
        let walk = |a: &Pt, b: &Pt| -> (Vec<usize>, f64) {
            if a.g == b.g {
                (vec![a.g], 0.25)
            } else {
                route(&gr, r, a.g, b.g, max_h).unwrap_or((vec![a.g, b.g], 99.0))
            }
        };
        let fixed = |i: usize| tm.with.is_some() && tm.follows.iter().any(|f| f[0] == i);
        let mut legs: Vec<(Vec<usize>, f64)> = Vec::new();
        for i in 0..ns - 1 {
            let page = format!("{}-{}", tm.id, i + 1);
            let mut leg = walk(&sites[i], &sites[i + 1]);
            if !plain
                && !fixed(i + 1)
                && make_hint(&page, sites[i], sites[i + 1], leg.1, false, None).1 != 1
            {
                let b = sites[i + 1];
                let others: Vec<(f64, f64)> = sites
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != i + 1)
                    .map(|(_, p)| (p.x, p.y))
                    .collect();
                let mut alt: Vec<Pt> = cand(&tm.sites[i + 1])
                    .iter()
                    .filter(|p| {
                        p.g != b.g
                            && (p.x - b.x).hypot(p.y - b.y) <= r.move_km
                            && free(p, &others, r.site_gap_km)
                            && free(p, &taken, r.site_gap_km)
                    })
                    .copied()
                    .collect();
                alt.sort_by(|p, q| {
                    (p.x - b.x)
                        .hypot(p.y - b.y)
                        .total_cmp(&(q.x - b.x).hypot(q.y - b.y))
                });
                for c in alt.into_iter().take(r.move_tries) {
                    if !site_ok(&tm.sites[i + 1], &c) {
                        continue;
                    }
                    let l2 = walk(&sites[i], &c);
                    if l2.1 > max_h
                        || (i + 2 < ns && route(&gr, r, c.g, sites[i + 2].g, max_h).is_none())
                    {
                        continue;
                    }
                    if make_hint(&page, sites[i], c, l2.1, false, None).1 == 1 {
                        sites[i + 1] = c;
                        leg = l2;
                        break;
                    }
                }
            }
            legs.push(leg);
        }
        for (i, p) in sites.iter().enumerate() {
            let row = rows.iter().find(|t| t.site == i + 1);
            let what = row.map_or(String::new(), |t| t.site_kind.clone());
            let underground = tm.dive && i > 0;
            let mut m = vec![
                ("team", tno),
                ("site", (i + 1) as f64),
                ("year", year),
                ("underground", f64::from(u8::from(underground))),
            ];
            let mut hint = None;
            if i + 1 < sites.len() {
                let page = format!("{}-{}", tm.id, i + 1);
                let (h, ok, named) = make_hint(
                    &page,
                    *p,
                    sites[i + 1],
                    legs[i].1,
                    plain,
                    Some((&legs[i].0, tm.sites[i + 1].as_str())),
                );
                if ok > 0 {
                    m.push(("hint", f64::from(ok)));
                    m.push(("next_h", (legs[i].1 * 10.0).round() / 10.0));
                    for (k, (x, y)) in named.into_iter().enumerate() {
                        let (kx, ky) = [("f1x", "f1y"), ("f2x", "f2y")][k.min(1)];
                        m.push((kx, (x * 1000.0).round() / 1000.0));
                        m.push((ky, (y * 1000.0).round() / 1000.0));
                    }
                    hint = Some(h);
                }
            }
            let line = if i > 0 {
                vec![
                    legs[i - 1]
                        .0
                        .iter()
                        .map(|&g| {
                            let (x, y) = gr.pos(g);
                            [x as f32, y as f32]
                        })
                        .collect(),
                ]
            } else {
                Vec::new()
            };
            out.push(Out {
                kind: "lore",
                x: p.x,
                y: p.y,
                why: format!(
                    "{name}, site {} of {}: {what}{}",
                    i + 1,
                    sites.len(),
                    if underground { " (underground)" } else { "" }
                ),
                m,
                line,
                hint,
            });
            taken.push((p.x, p.y));
        }
        first_sites.push((team_no(&tm.id), sites[0]));
        placed.insert(tm.id.clone(), sites);
    }

    // single remains (LP3), up to the world's share of 25 to 40 lore places
    let area = (side_km / 100.0).powi(2);
    let target = ((r.lore_per_100km[0] as f64
        + u("lore count", 0.0, 0.0) * (r.lore_per_100km[1] - r.lore_per_100km[0]) as f64)
        * area)
        .round() as usize;
    let chain = out.len();
    let mut left = target
        .saturating_sub(chain)
        .min(r.remains_per_site * chain.max(1))
        .max(r.remains_min);
    let collect_at = |p: &Pt, need: &str| -> Vec<u8> {
        let b = biome(p.x, p.y);
        let mut v = vec![r.collection_biome.get(&b).copied().unwrap_or(2)];
        if need == "beach" {
            v.push(if r.warm_coast_biomes.contains(&b) {
                15
            } else {
                14
            });
        }
        if need == "cave_mouth" {
            v.push(17);
        }
        if vents
            .iter()
            .any(|w| (w.x - p.x).hypot(w.y - p.y) < 1.5 * w.r)
        {
            v.push(16);
        }
        v
    };
    let fits = |spec: &str, have: &[u8]| -> bool {
        let s = spec.trim();
        if s == "Any" {
            return true;
        }
        if let Some(no) = s.strip_prefix("Any but ") {
            let no: u8 = no.trim().parse().unwrap_or(0);
            return !have.contains(&no);
        }
        s.split(';')
            .filter_map(|t| t.trim().parse::<u8>().ok())
            .any(|b| have.contains(&b))
    };
    let mut used_kind: BTreeMap<String, usize> = BTreeMap::new();
    let mut tries = 0;
    let max_tries = 400 + 20 * left;
    while left > 0 && tries < max_tries {
        tries += 1;
        let tf = tries as f64;
        let row = &remain_rows[((u("remains row", tf, 0.0) * remain_rows.len() as f64) as usize)
            .min(remain_rows.len() - 1)];
        let Some(rule) = r.remains.get(&row.kind) else {
            continue;
        };
        if used_kind.get(&row.kind).copied().unwrap_or(0) >= rule.max {
            continue;
        }
        if let Some(&share) = r.rare_share.get(&row.kind)
            && unit(sd + wk, &format!("rare {}", row.kind), 0.0, 0.0) >= share
        {
            continue;
        }
        let need = if rule.cave_row.as_deref() == Some(row.id.as_str()) {
            "cave_mouth"
        } else {
            rule.need.as_str()
        };
        let list = cand(need);
        if list.is_empty() {
            continue;
        }
        let start = ((u("remains at", tf, 1.0) * list.len() as f64) as usize).min(list.len() - 1);
        let spot = (0..list.len().min(300))
            .map(|i| list[(start + i * 7919) % list.len()])
            .find(|p| {
                free(p, &taken, r.remains_gap_km)
                    && fits(&row.biomes, &collect_at(p, need))
                    && site_ok(need, p)
            });
        let Some(p) = spot else {
            continue;
        };
        *used_kind.entry(row.kind.clone()).or_default() += 1;
        taken.push((p.x, p.y));
        let rid: f64 = row.id[3..].parse().unwrap_or(0.0);
        out.push(Out {
            kind: "remains",
            x: p.x,
            y: p.y,
            why: format!("{}: {}", row.kind, row.the_thing_to_read.to_lowercase()),
            m: vec![("row", rid)],
            line: Vec::new(),
            hint: None,
        });
        left -= 1;
    }

    // the landing spot (PL10): open gentle ground by fresh water, two kinds of place within a
    // day's walk; and the team of "The trail" (LP10)
    let natural = [
        "summit",
        "col",
        "ridge",
        "fall",
        "rapid",
        "lake",
        "cave",
        "canyon",
        "gorge",
        "glacier",
        "geothermal",
        "spring",
        "crag",
        "way",
        "shelter",
        "island",
    ];
    let mut by_km: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, p) in places.iter().enumerate() {
        if natural.contains(&p.kind) {
            by_km
                .entry(((p.x / 5.0) as i64, (p.y / 5.0) as i64))
                .or_default()
                .push(i);
        }
    }
    let kinds_near = |x: f64, y: f64| -> usize {
        let rr = (r.landing_walk_km / 5.0).ceil() as i64;
        let (bx, by) = ((x / 5.0) as i64, (y / 5.0) as i64);
        let mut ks: Vec<&str> = Vec::new();
        for j in by - rr..=by + rr {
            for i in bx - rr..=bx + rr {
                for &q in by_km.get(&(i, j)).map_or(&[][..], |v| &v[..]) {
                    let p = &places[q];
                    if (p.x - x).hypot(p.y - y) <= r.landing_walk_km && !ks.contains(&p.kind) {
                        ks.push(p.kind);
                    }
                }
            }
        }
        ks.len()
    };
    // (a landing with a team's first site at trail distance first, so "The trail" can start)
    let trail_ok = |p: &Pt| {
        first_sites
            .iter()
            .any(|&(_, s)| (r.trail_km[0]..=r.trail_km[1]).contains(&(s.x - p.x).hypot(s.y - p.y)))
    };
    let landing_c: Vec<Pt> = cand("player_landing")
        .iter()
        .take(2000)
        .filter(|p| free(p, &taken, r.site_gap_km))
        .copied()
        .collect();
    let landing = landing_c
        .iter()
        .find(|p| trail_ok(p) && kinds_near(p.x, p.y) >= 2)
        .or_else(|| landing_c.iter().find(|p| kinds_near(p.x, p.y) >= 2))
        .copied();
    if let Some(p) = landing {
        let trail: Vec<(usize, f64)> = first_sites
            .iter()
            .map(|&(t, s)| (t, (s.x - p.x).hypot(s.y - p.y)))
            .filter(|&(_, d)| (r.trail_km[0]..=r.trail_km[1]).contains(&d))
            .collect();
        let tt = if trail.is_empty() {
            0
        } else {
            trail[((u("trail", 0.0, 0.0) * trail.len() as f64) as usize).min(trail.len() - 1)].0
        };
        out.push(Out {
            kind: "landing",
            x: p.x,
            y: p.y,
            why: format!(
                "the landing spot: open gentle ground by fresh water, {} kinds of place within {:.0} km{}",
                kinds_near(p.x, p.y),
                r.landing_walk_km,
                if tt > 0 {
                    format!("; the trail starts with team LT-{tt:02}'s logbook")
                } else {
                    "; no team's first site 10 to 20 km away for the trail".to_string()
                }
            ),
            m: vec![
                ("kinds_near", kinds_near(p.x, p.y) as f64),
                ("trail_team", tt as f64),
            ],
            line: Vec::new(),
            hint: None,
        });
    }
    for &(x, y, rad) in &empty {
        out.push(Out {
            kind: "empty region",
            x,
            y,
            why: format!(
                "an empty region {:.0} km across: no lost team or remains",
                2.0 * rad
            ),
            m: vec![("radius_km", (rad * 100.0).round() / 100.0)],
            line: Vec::new(),
            hint: None,
        });
    }
    Ok(out)
}
