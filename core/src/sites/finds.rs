//! Crystal and fossil spots (slice 5; MF1 to MF7, CF1 to CF6, CF2a, PL11).
//!
//! Each entry of the fixed collection lists (`data/game/world/crystals.json`, `fossils.json`)
//! exists once per world: on a cell of its host (the collection's rock, ground or places) at
//! a spot of its exposure kind (rock, scree, a stream bank, salt ground, a cave, a vent, or
//! any open ground). A world without that host and spot does not hold it (PL11). Entries of
//! one collection keep apart (accepted proposal, 20 Dec). Entries revealed only by an event
//! (a flood, a rockfall, rain, a thaw) are not placed: the world keeps where such an event can
//! reveal them, and the live world places them when one happens there (user, 20 Dec). Unique
//! entries wait for the special places. Rules in `data/game/sites/finds.json`.

use super::land::Land;
use crate::worldgen::global::Global;
use crate::worldgen::noise::h2;
use crate::worldgen::tile::{CELL_KM, DRY, RIVER, SEASONAL, STREAM};
use crate::worldgen::units;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub struct Rules {
    /// Collection to host test.
    pub hosts: BTreeMap<String, String>,
    /// Keyword in the 'where exposed' text to spot kind (first match wins).
    pub exposure: Vec<(String, String)>,
    /// Keyword to the event that reveals the entry.
    pub events: Vec<(String, String)>,
    /// Chance that one event in the reveal zone places the entry (live world, later).
    pub event_chance: f64,
    /// Least host share of the 1 km block round a common entry.
    pub common_share: f64,
    /// Spacing between entries of one collection, km.
    pub min_km: f64,
    pub dry_mm: f64,
    pub wet_mm: f64,
    pub young_vent_km: f64,
    pub fold_clarity: f64,
    pub step_cells: usize,
    /// Flat ground's extra weight in the draw (user, 20 Dec: favour flat country where nothing
    /// forbids it), full under the first slope (rise over run), none over the second.
    pub flat_bonus: f64,
    pub flat_slope: [f64; 2],
}

pub fn load() -> Result<Rules, String> {
    serde_json::from_str(include_str!("../../../data/game/sites/finds.json"))
        .map_err(|e| format!("data/game/sites/finds.json: {e}"))
}

#[derive(Deserialize, Clone)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub collection: String,
    pub where_exposed: String,
    pub rarity: String,
}

/// The crystal and fossil lists.
pub fn entries() -> Result<(Vec<Entry>, Vec<Entry>), String> {
    let c = serde_json::from_str(include_str!("../../../data/game/world/crystals.json"))
        .map_err(|e| format!("data/game/world/crystals.json: {e}"))?;
    let f = serde_json::from_str(include_str!("../../../data/game/world/fossils.json"))
        .map_err(|e| format!("data/game/world/fossils.json: {e}"))?;
    Ok((c, f))
}

const HOSTS: [&str; 13] = [
    "limestone",
    "granite",
    "schist",
    "basalt",
    "young volcanic",
    "dry soft",
    "salt",
    "geothermal",
    "soft",
    "bedded soft",
    "badland",
    "wet soft",
    "cave",
];
const SPOTS: [&str; 8] = [
    "ground", "rock", "scree", "bank", "salt", "cave", "vent", "sand",
];

fn bit(list: &[&str], name: &str) -> Option<u16> {
    list.iter().position(|&h| h == name).map(|i| 1u16 << i)
}

/// What became of an entry.
pub enum Outcome {
    /// Placed at (x, y), km, on this spot kind.
    Placed { x: f64, y: f64, spot: &'static str },
    /// Revealed only by an event: the zone where it can happen (lattice cells) and a
    /// representative point in it.
    Event {
        event: String,
        x: f64,
        y: f64,
        cells: Vec<usize>,
        spot: &'static str,
    },
    /// Not in this world, and why.
    Absent(String),
    /// Tied to a special place (later).
    Unique,
}

pub struct Find {
    pub entry: Entry,
    pub fossil: bool,
    pub host: String,
    pub outcome: Outcome,
}

/// Places every entry. `caves` and `vents` are the places that stand for cave and vent spots
/// (x, y, km); `inside` keeps the map-edge tiles out.
#[allow(clippy::too_many_arguments)]
pub fn find(
    l: &Land,
    g: &Global,
    r: &Rules,
    sd: f64,
    rock_at: &dyn Fn(f64, f64) -> u8,
    inside: &dyn Fn(usize) -> bool,
    under_ice: &dyn Fn(usize) -> bool,
    caves: &[(f64, f64)],
    vents: &[(f64, f64)],
) -> Result<Vec<Find>, String> {
    let (crystals, fossils) = entries()?;
    let n = l.side;
    let st = r.step_cells.max(1);
    let gk = g.m / 1000.0;
    let gi = |x: f64, y: f64| {
        let i = ((x / gk) as usize).min(g.n - 1);
        let j = ((y / gk) as usize).min(g.n - 1);
        j * g.n + i
    };
    let live: Vec<(f64, f64)> = g
        .volc
        .vents
        .iter()
        .filter(|v| v.age < 2)
        .map(|v| (v.x, v.y))
        .collect();
    let water_near = |cx: usize, cy: usize, river_only: bool| {
        for dy in -2i64..=2 {
            for dx in -2i64..=2 {
                let (a, b) = (cx as i64 + dx, cy as i64 + dy);
                if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                    continue;
                }
                let w = l.water[l.k(a as usize, b as usize)];
                if w == RIVER || (w == STREAM && !river_only) {
                    return true;
                }
            }
        }
        false
    };
    // how flat the ground is round a cell: 1 under `flat_slope[0]`, 0 over `flat_slope[1]`
    let flatness = |k: usize| {
        let (cx, cy) = (k % n, k / n);
        let mut s: f64 = 0.0;
        for (dx, dy) in [(2i64, 0i64), (-2, 0), (0, 2), (0, -2)] {
            let (a, b) = (cx as i64 + dx, cy as i64 + dy);
            if a >= 0 && b >= 0 && a < n as i64 && b < n as i64 {
                let d = f64::from(l.e[l.k(a as usize, b as usize)] - l.e[k]).abs();
                s = s.max(d / (2.0 * CELL_KM));
            }
        }
        ((r.flat_slope[1] - s) / (r.flat_slope[1] - r.flat_slope[0])).clamp(0.0, 1.0)
    };
    // the lattice: per sample, its cell, host bits and spot bits
    let mut samp: Vec<(usize, u16, u16)> = Vec::new();
    // 1 km blocks (50 cells), for the host share round common entries
    let bs = n.div_ceil(50);
    let mut block_all = vec![0u32; bs * bs];
    let mut block_host: Vec<[u32; 13]> = vec![[0; 13]; bs * bs];
    for cy in (st / 2..n).step_by(st) {
        for cx in (st / 2..n).step_by(st) {
            let k = l.k(cx, cy);
            // (a dry lake's floor is a salt pan: seasonal water is kept for it)
            if !inside(k) || l.sea(k) || (l.water[k] != DRY && l.water[k] != SEASONAL) {
                continue;
            }
            let gr = l.ground[k];
            // the land's ground codes: 1 bare rock, 2 scree, 3 ice
            if gr == 3 {
                continue;
            }
            let (x, y) = l.pos(k);
            let rock = rock_at(x, y);
            let c = gi(x, y);
            let unit = g.units.kind_at(x, y);
            let p = f64::from(g.p_eff[c]);
            let clar = f64::from(g.fab_c[c]).hypot(f64::from(g.fab_s[c]));
            let folded = clar > r.fold_clarity && unit == units::MOUNTAIN;
            let young = live
                .iter()
                .any(|&(vx, vy)| (vx - x).hypot(vy - y) < r.young_vent_km);
            let dry = p < r.dry_mm;
            let mut h = 0u16;
            let mut set = |name: &str, on: bool| {
                if on {
                    h |= bit(&HOSTS, name).unwrap_or(0);
                }
            };
            set("limestone", rock == 1);
            set("granite", rock == 0 && !folded);
            set("schist", rock == 0 && folded);
            set("basalt", rock == 3 && !young);
            set("young volcanic", rock == 3 && young);
            set("dry soft", rock == 2 && (dry || unit == units::CANYON));
            let pan = g.lake_dry[c] > 0 || g.lake[c] == 2;
            set("salt", pan);
            set("soft", rock == 2);
            set(
                "bedded soft",
                rock == 2 && (f64::from(g.flat[c]) > 0.5 || unit == units::CANYON),
            );
            // badlands, and river gravels: gravel ground, or soft rock by a river
            set(
                "badland",
                unit == units::BADLAND || (rock == 2 && water_near(cx, cy, true)),
            );
            set("wet soft", rock == 2 && p > r.wet_mm);
            let mut s = bit(&SPOTS, "ground").unwrap_or(0);
            // bare rock, and flat limestone pavements and sandstone slabs in dry country (user,
            // 20 Dec: outcrops on flat ground too)
            let pavement =
                flatness(k) > 0.5 && ((rock == 1 && unit == units::KARST) || (rock == 2 && dry));
            if gr == 1 || pavement {
                s |= bit(&SPOTS, "rock").unwrap_or(0);
            }
            if gr == 2 {
                s |= bit(&SPOTS, "scree").unwrap_or(0);
            }
            if l.dune[k] > 0.5 {
                s |= bit(&SPOTS, "sand").unwrap_or(0);
            }
            if pan {
                s |= bit(&SPOTS, "salt").unwrap_or(0);
            }
            if water_near(cx, cy, false) {
                s |= bit(&SPOTS, "bank").unwrap_or(0);
            }
            let b = (cy / 50) * bs + cx / 50;
            block_all[b] += 1;
            for (i, v) in block_host[b].iter_mut().enumerate() {
                if h & (1 << i) != 0 {
                    *v += 1;
                }
            }
            // (counted with the ground around, but no spot where a glacier covers it)
            if !under_ice(k) {
                samp.push((k, h, s));
            }
        }
    }
    // caves and vents: their own samples, with the host of the rock there
    let point = |x: f64, y: f64| -> Option<usize> {
        let (i, j) = ((x / CELL_KM) as i64, (y / CELL_KM) as i64);
        (i >= 0 && j >= 0 && (i as usize) < n && (j as usize) < n)
            .then(|| l.k(i as usize, j as usize))
    };
    let mut extra: Vec<(usize, u16, u16)> = Vec::new();
    for (list, spot, host) in [(caves, "cave", "cave"), (vents, "vent", "geothermal")] {
        for &(x, y) in list {
            let Some(k) = point(x, y) else { continue };
            if !inside(k) {
                continue;
            }
            let rock = rock_at(x, y);
            let mut h = bit(&HOSTS, host).unwrap_or(0);
            h |= match rock {
                1 => bit(&HOSTS, "limestone").unwrap_or(0),
                3 => {
                    bit(&HOSTS, "basalt").unwrap_or(0) | bit(&HOSTS, "young volcanic").unwrap_or(0)
                }
                2 => bit(&HOSTS, "soft").unwrap_or(0) | bit(&HOSTS, "dry soft").unwrap_or(0),
                _ => bit(&HOSTS, "granite").unwrap_or(0) | bit(&HOSTS, "schist").unwrap_or(0),
            };
            extra.push((k, h, bit(&SPOTS, spot).unwrap_or(0)));
        }
    }
    let share = |k: usize, hb: u16| -> f64 {
        let (cx, cy) = (k % n, k / n);
        let b = (cy / 50) * bs + cx / 50;
        let i = hb.trailing_zeros() as usize;
        f64::from(block_host[b].get(i).copied().unwrap_or(0)) / f64::from(block_all[b].max(1))
    };
    let mut placed: BTreeMap<String, Vec<(f64, f64)>> = BTreeMap::new();
    let mut out = Vec::new();
    let all = crystals
        .into_iter()
        .map(|e| (e, false))
        .chain(fossils.into_iter().map(|e| (e, true)));
    for (ei, (e, fossil)) in all.enumerate() {
        let host = r.hosts.get(&e.collection).cloned().unwrap_or_default();
        if e.rarity == "Unique" || e.collection == "Unique" {
            out.push(Find {
                entry: e,
                fossil,
                host,
                outcome: Outcome::Unique,
            });
            continue;
        }
        let Some(hb) = bit(&HOSTS, &host) else {
            return Err(format!(
                "{}: collection {:?} has no host test",
                e.id, e.collection
            ));
        };
        let low = e.where_exposed.to_lowercase();
        let event = r
            .events
            .iter()
            .find(|(kw, _)| low.contains(kw.as_str()))
            .map(|(_, ev)| ev.clone());
        let spot_name = match event.as_deref() {
            Some("flood") => "bank",
            Some("rockfall") => "rock",
            Some(_) => "ground",
            None => r
                .exposure
                .iter()
                .find(|(kw, _)| low.contains(kw.as_str()))
                .map_or("ground", |(_, s)| s.as_str()),
        };
        let mut spot: &'static str = SPOTS
            .iter()
            .find(|&&s| s == spot_name)
            .copied()
            .unwrap_or("ground");
        let mut sb = bit(&SPOTS, spot).unwrap_or(1);
        if event.as_deref() == Some("rockfall") {
            sb |= bit(&SPOTS, "scree").unwrap_or(0);
        }
        // cave and vent spots, and the cave and geothermal collections, stand at those places
        let at_places = spot == "cave" || spot == "vent" || host == "cave" || host == "geothermal";
        if at_places && spot != "cave" && spot != "vent" {
            spot = if host == "cave" { "cave" } else { "vent" };
            sb = bit(&SPOTS, spot).unwrap_or(sb);
        }
        let pool: &[(usize, u16, u16)] = if at_places { &extra } else { &samp };
        let common = e.rarity == "Common";
        let cand: Vec<usize> = pool
            .iter()
            .filter(|&&(k, h, s)| {
                h & hb != 0
                    && s & sb != 0
                    && (!common || at_places || share(k, hb) >= r.common_share)
            })
            .map(|&(k, _, _)| k)
            .collect();
        if cand.is_empty() {
            let why = if pool.iter().any(|&(_, h, _)| h & hb != 0) {
                format!("no {spot} spot on its host ({host})")
            } else {
                format!("no {host} in this world")
            };
            out.push(Find {
                entry: e,
                fossil,
                host,
                outcome: Outcome::Absent(why),
            });
            continue;
        }
        // a weighted draw (the least of -ln(u) / weight): flat ground weighs more, so finds not
        // tied to rock are not left mostly in the hills (user, 20 Dec)
        let pick = |k: usize| {
            let u = h2(k as f64, ei as f64, sd + 3576.0).max(1e-12);
            let w = if at_places {
                1.0
            } else {
                1.0 + r.flat_bonus * flatness(k)
            };
            -u.ln() / w
        };
        if let Some(ev) = event {
            let k = *cand
                .iter()
                .min_by(|&&a, &&b| pick(a).total_cmp(&pick(b)))
                .unwrap_or(&cand[0]);
            let (x, y) = l.pos(k);
            out.push(Find {
                entry: e,
                fossil,
                host,
                outcome: Outcome::Event {
                    event: ev,
                    x,
                    y,
                    cells: cand,
                    spot,
                },
            });
            continue;
        }
        let near = placed.get(&e.collection).cloned().unwrap_or_default();
        let far = |k: usize| {
            let (x, y) = l.pos(k);
            near.iter().all(|&(a, b)| (a - x).hypot(b - y) >= r.min_km)
        };
        let best = |only_far: bool| {
            cand.iter()
                .copied()
                .filter(|&k| !only_far || far(k))
                .min_by(|&a, &b| pick(a).total_cmp(&pick(b)))
        };
        let k = best(true).or_else(|| best(false)).unwrap_or(cand[0]);
        let (x, y) = l.pos(k);
        placed.entry(e.collection.clone()).or_default().push((x, y));
        out.push(Find {
            entry: e,
            fossil,
            host,
            outcome: Outcome::Placed { x, y, spot },
        });
    }
    Ok(out)
}
