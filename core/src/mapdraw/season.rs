//! Colours of the forest stands, shrubs and meadows through the year: a port of
//! tools/parity/season.mjs (M1 step 2c-5; user, 19 and 29 Nov). Each tree follows its species'
//! calendar (data/game/world/tree_calendar.json, shrub_calendar.json), later in spring and
//! earlier in autumn where it is colder and on north slopes (season_rules.json).
//!
//! The JavaScript caches the colour under a stand by its rounded delay but computes it from the
//! first exact delay that asks, so its output depends on the order the pixels are drawn in.
//! `Season::exact` keeps that (for the parity check, one thread); otherwise the colour is
//! computed from the rounded delay itself, the same whatever the order, so each drawing thread
//! keeps its own cache.

use super::js::{self, hex, mix};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

pub const CONIFER: u8 = 1;
pub const BROADLEAF: u8 = 0;
pub const TROPICAL: u8 = 2;

#[derive(Clone, Debug)]
pub struct Plant {
    pub form: u8,
    pub ever: bool,
    pub bud: f64,
    pub turn: f64,
    pub peak: f64,
    pub fall: f64,
    pub spring: [f64; 3],
    pub summer: [f64; 3],
    pub autumn: [f64; 3],
    pub bare: [f64; 3],
    /// from, to (days), colour
    pub show: Option<(f64, f64, [f64; 3])>,
}

#[derive(Clone, Debug, Default)]
pub struct Rules {
    pub reference_warmth: f64,
    pub days_per_degree: f64,
    pub days_early_max: f64,
    pub days_late_max: f64,
    pub days_north: f64,
    pub days_place: f64,
    pub days_plant: f64,
    pub grass_warmth_max: f64,
    pub share_grass: f64,
    pub share_forest: f64,
    pub share_tussock: f64,
    pub share_shrub: f64,
    pub share_show: f64,
}

struct Key {
    day: f64,
    mv: f64,
    colour: [f64; 3],
}

pub struct Season {
    pub day: f64,
    pub rule: Rules,
    stands: Vec<Vec<(usize, f64)>>,
    shrubs: Vec<Vec<(usize, f64)>>,
    trees: Vec<Plant>,
    bushes: Vec<Plant>,
    grass_keys: Vec<Key>,
    grass_summer: [f64; 3],
    /// the JavaScript's order-dependent cache (see the module note)
    pub exact: bool,
    /// the caches of the exact mode (one thread)
    exact_c: Mutex<HashMap<(u8, i64), [f64; 4]>>,
    /// tells this calendar's entries apart in the threads' caches
    id: u64,
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// A quick hasher for the small integer keys of the colour caches.
#[derive(Default)]
struct Quick(u64);
impl std::hash::Hasher for Quick {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(u64::from(b));
        }
    }
    fn write_u8(&mut self, v: u8) {
        self.write_u64(u64::from(v));
    }
    fn write_i64(&mut self, v: i64) {
        self.write_u64(v as u64);
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}
type QuickMap<K, V> = HashMap<K, V, std::hash::BuildHasherDefault<Quick>>;

thread_local! {
    /// Each thread's cache of colours by rounded delay (order-independent mode).
    static CACHE: RefCell<QuickMap<(u64, u8, i64), [f64; 4]>> = RefCell::new(QuickMap::default());
}

fn read(root: &Path, f: &str) -> Result<Vec<Value>, String> {
    let p = root.join("data/game/world").join(f);
    let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str::<Vec<Value>>(&s).map_err(|e| format!("{}: {e}", p.display()))
}

fn num(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN)
}

fn col(v: &Value, k: &str) -> Option<[f64; 3]> {
    v.get(k).and_then(Value::as_str).map(hex)
}

fn plant(t: &Value) -> Plant {
    let form = match t.get("form").and_then(Value::as_str) {
        Some("conifer") => CONIFER,
        Some("tropical") => TROPICAL,
        _ => BROADLEAF,
    };
    let nan3 = [f64::NAN; 3];
    Plant {
        form,
        ever: t.get("evergreen").and_then(Value::as_bool).unwrap_or(false),
        bud: num(t, "bud"),
        turn: num(t, "turn"),
        peak: num(t, "peak"),
        fall: num(t, "fall"),
        spring: col(t, "spring_colour").unwrap_or(nan3),
        summer: col(t, "summer_colour").unwrap_or(nan3),
        autumn: col(t, "autumn_colour").unwrap_or(nan3),
        bare: col(t, "bare_colour").unwrap_or(nan3),
        show: col(t, "show_colour").map(|c| (num(t, "show_from"), num(t, "show_to"), c)),
    }
}

type Mixes = (Vec<Plant>, Vec<Vec<(usize, f64)>>);

fn mixes(root: &Path, calendar: &str, file: &str) -> Result<Mixes, String> {
    let cal = read(root, calendar)?;
    let plants: Vec<Plant> = cal.iter().map(plant).collect();
    let ids: HashMap<String, usize> = cal
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            t.get("id")
                .and_then(Value::as_str)
                .map(|s| (s.to_string(), i))
        })
        .collect();
    let stands = read(root, file)?
        .iter()
        .map(|s| {
            let m: Vec<(usize, f64)> = s
                .get("species_mix")
                .and_then(Value::as_str)
                .unwrap_or("")
                .split(';')
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .filter_map(|p| {
                    let mut it = p.split(':');
                    let id = it.next()?.trim();
                    let w: f64 = it.next()?.trim().parse().ok()?;
                    Some((*ids.get(id)?, w))
                })
                .collect();
            let sum: f64 = m.iter().map(|x| x.1).sum();
            m.into_iter().map(|(t, w)| (t, w / sum)).collect()
        })
        .collect();
    Ok((plants, stands))
}

/// The needles of the conifers are drawn a bluer green than their calendar says (user, 30 Dec).
/// Kept here with the other colours of the map: the calendar's file is one of the terrain's.
fn conifer(t: &mut Plant) {
    const BLUER: ([f64; 3], f64) = ([23.0, 102.0, 136.0], 0.25);
    if t.form == CONIFER {
        t.summer = mix(t.summer, BLUER.0, BLUER.1);
        if t.ever {
            t.bare = mix(t.bare, BLUER.0, BLUER.1);
        }
    }
}

impl Season {
    pub fn load(root: &Path, day: f64) -> Result<Season, String> {
        let mut r = Rules::default();
        for v in read(root, "season_rules.json")? {
            let x = num(&v, "value");
            match v.get("id").and_then(Value::as_str).unwrap_or("") {
                "reference_warmth" => r.reference_warmth = x,
                "days_per_degree" => r.days_per_degree = x,
                "days_early_max" => r.days_early_max = x,
                "days_late_max" => r.days_late_max = x,
                "days_north" => r.days_north = x,
                "days_place" => r.days_place = x,
                "days_plant" => r.days_plant = x,
                "grass_warmth_max" => r.grass_warmth_max = x,
                "share_grass" => r.share_grass = x,
                "share_forest" => r.share_forest = x,
                "share_tussock" => r.share_tussock = x,
                "share_shrub" => r.share_shrub = x,
                "share_show" => r.share_show = x,
                _ => {}
            }
        }
        let (mut trees, stands) = mixes(root, "tree_calendar.json", "forest_stands.json")?;
        trees.iter_mut().for_each(conifer);
        let (bushes, shrubs) = mixes(root, "shrub_calendar.json", "shrub_stands.json")?;
        let grass_keys: Vec<Key> = read(root, "ground_calendar.json")?
            .iter()
            .filter(|v| v.get("cover").and_then(Value::as_str) == Some("grass"))
            .map(|v| Key {
                day: num(v, "day"),
                mv: num(v, "days_moved_per_day_late"),
                colour: col(v, "colour").unwrap_or([0.0; 3]),
            })
            .collect();
        if grass_keys.is_empty() {
            return Err("ground_calendar.json: no grass keys".into());
        }
        // the key closest to day 190 (the first of equals, as `reduce` keeps)
        let mut best = 0;
        for (i, k) in grass_keys.iter().enumerate() {
            if (k.day - 190.0).abs() < (grass_keys[best].day - 190.0).abs() {
                best = i;
            }
        }
        let grass_summer = grass_keys[best].colour;
        Ok(Season {
            day,
            rule: r,
            stands,
            shrubs,
            trees,
            bushes,
            grass_keys,
            grass_summer,
            exact: false,
            exact_c: Mutex::new(HashMap::new()),
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
        })
    }

    /// Moves to another day of the year (and forgets the colours of the last one).
    pub fn set_day(&mut self, day: f64) {
        self.day = day;
        CACHE.with(|c| c.borrow_mut().clear());
    }

    /// A plant's colour on the day, `shift` days late in spring and early in autumn.
    pub fn leaf(&self, s: &Plant, shift: f64) -> [f64; 3] {
        let day = self.day;
        if s.ever {
            return mix(
                s.summer,
                s.bare,
                (js::cos((day - 15.0) / 365.0 * 2.0 * std::f64::consts::PI) * 0.5 + 0.5) * 0.8,
            );
        }
        let (bud, turn, peak, fall) = (
            s.bud + shift,
            s.turn - shift,
            s.peak - shift,
            s.fall - shift,
        );
        if day < bud - 6.0 {
            return s.bare;
        }
        if day < bud + 8.0 {
            return mix(s.bare, s.spring, (day - bud + 6.0) / 14.0);
        }
        if day < turn && day < bud + 40.0 {
            return mix(s.spring, s.summer, (day - bud - 8.0) / 32.0);
        }
        if day < turn {
            return s.summer;
        }
        if day < peak {
            return mix(s.summer, s.autumn, (day - turn) / (peak - turn));
        }
        if day < fall {
            return mix(s.autumn, s.bare, js::pow((day - peak) / (fall - peak), 1.6));
        }
        s.bare
    }

    /// How much of its flowers or berries a plant shows on the day, 0 to 1.
    pub fn shows(&self, s: &Plant, shift: f64) -> f64 {
        let Some((from, to, _)) = s.show else {
            return 0.0;
        };
        let day = self.day;
        let a = from + if from < 183.0 { shift } else { -shift };
        let b = to + if to < 183.0 { shift } else { -shift };
        ((day - a) / 8.0 + 1.0).clamp(0.0, 1.0) * ((b - day) / 8.0 + 1.0).clamp(0.0, 1.0)
    }

    fn grass_raw(&self, shift: f64) -> [f64; 3] {
        let day = self.day;
        let (mut d0, mut c0) = (-1e9, self.grass_keys[0].colour);
        let mut c: Option<[f64; 3]> = None;
        for k in &self.grass_keys {
            let d = (k.day + k.mv * shift).max(d0 + 1.0);
            if c.is_none() && day < d {
                c = Some(if d0 < 0.0 {
                    k.colour
                } else {
                    mix(c0, k.colour, (day - d0) / (d - d0))
                });
            }
            d0 = d;
            c0 = k.colour;
        }
        let c = c.unwrap_or(c0);
        [
            c[0] - self.grass_summer[0],
            c[1] - self.grass_summer[1],
            c[2] - self.grass_summer[2],
        ]
    }

    /// Days of delay from the mean temperature and the facing.
    pub fn delay(&self, t: f64, north: f64) -> f64 {
        let r = &self.rule;
        ((r.reference_warmth - t) * r.days_per_degree).clamp(-r.days_early_max, r.days_late_max)
            + r.days_north * north
    }

    /// The species of one tree (or shrub) of a stand, from a draw u in [0, 1).
    pub fn pick(&self, stand: u8, u: f64, bush: bool) -> Option<&Plant> {
        let plants = if bush { &self.bushes } else { &self.trees };
        self.pick_at(stand, u, bush).map(|t| &plants[t])
    }

    /// How many stands of trees and of shrubs there are; the species of each.
    pub fn stands(&self) -> (usize, usize) {
        (self.stands.len(), self.shrubs.len())
    }
    pub fn species(&self) -> (&[Plant], &[Plant]) {
        (&self.trees, &self.bushes)
    }

    /// The number of that species.
    pub fn pick_at(&self, stand: u8, u: f64, bush: bool) -> Option<usize> {
        let list = if bush { &self.shrubs } else { &self.stands };
        let m = list.get(stand as usize)?;
        let mut u = u;
        for &(t, w) in m {
            if u < w {
                return Some(t);
            }
            u -= w;
        }
        m.first().map(|&(t, _)| t)
    }

    /// How bare a tree is, 0 (in leaf) to 1: the share of the bare colour in `leaf`.
    fn leafless(&self, s: &Plant, shift: f64) -> f64 {
        if s.ever {
            return 0.0;
        }
        let day = self.day;
        let (peak, fall) = (s.peak - shift, s.fall - shift);
        let out = 1.0 - (day - s.bud - shift + 6.0) / 14.0;
        let gone = js::pow(((day - peak) / (fall - peak)).clamp(0.0, 1.0), 1.6);
        out.clamp(0.0, 1.0).max(gone)
    }

    /// A tree symbol's colour: the leaf's, lightened to the map's tone; a bare tree is the brown
    /// of its wood, so that it never looks like a stone (user, 27 Dec).
    pub fn symbol(&self, tree: &Plant, shift: f64) -> [f64; 3] {
        const WOOD: [f64; 3] = [150.0, 98.0, 58.0];
        let leaf = mix(self.leaf(tree, shift), [168.0, 182.0, 148.0], 0.3);
        if self.exact || tree.ever {
            return leaf;
        }
        mix(leaf, mix(tree.bare, WOOD, 0.6), self.leafless(tree, shift))
    }

    /// The shift a cached colour is computed from: the first asker's (exact) or the key's.
    fn at(&self, shift: f64) -> f64 {
        if self.exact { shift } else { js::round(shift) }
    }

    /// A cached colour: `what` is 0 (under), 1 (scrub) or 2 (grass).
    fn cached(&self, what: u8, key: i64, f: impl FnOnce() -> [f64; 4]) -> [f64; 4] {
        if self.exact {
            let mut m = self
                .exact_c
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            return *m.entry((what, key)).or_insert_with(f);
        }
        let k = (self.id, what, key);
        if let Some(v) = CACHE.with(|c| c.borrow().get(&k).copied()) {
            return v;
        }
        let v = f();
        CACHE.with(|c| c.borrow_mut().insert(k, v));
        v
    }

    /// The ground under a stand: how far its colour moves from the plain summer forest tint.
    pub fn under(&self, stand: u8, shift: f64) -> [f64; 3] {
        let key = i64::from(stand) * 1000 + js::round(shift) as i64 + 500;
        let v = self.cached(0, key, || {
            let sh = self.at(shift);
            let mut c = [0.0; 3];
            if let Some(m) = self.stands.get(stand as usize) {
                for &(t, w) in m {
                    let l = self.leaf(&self.trees[t], sh);
                    for i in 0..3 {
                        c[i] += l[i] * w;
                    }
                }
            }
            let s = self.rule.share_forest;
            [
                (c[0] - 80.0) * s,
                (c[1] - 126.0) * s,
                (c[2] - 64.0) * s,
                0.0,
            ]
        });
        [v[0], v[1], v[2]]
    }

    /// The ground under shrubs: their colour of the day, and how strongly it shows.
    pub fn scrub(&self, stand: u8, shift: f64) -> ([f64; 3], f64) {
        let key = i64::from(stand) * 1000 + js::round(shift) as i64 + 500;
        let v = self.cached(1, key, || {
            let sh = self.at(shift);
            let mut c = [0.0; 3];
            let (mut m, mut show) = (0.0, 0.0);
            if let Some(list) = self.shrubs.get(stand as usize) {
                for &(t, w) in list {
                    let p = &self.bushes[t];
                    let q = self.shows(p, sh);
                    let l = self.leaf(p, sh);
                    let l2 = if q != 0.0 {
                        mix(l, p.show.map_or([0.0; 3], |s| s.2), q * 0.5)
                    } else {
                        l
                    };
                    m += w
                        * (js::hypot_n(&[
                            l[0] - p.summer[0],
                            l[1] - p.summer[1],
                            l[2] - p.summer[2],
                        ]) / 110.0)
                            .min(1.0);
                    show += w * q;
                    let pp = mix(l2, [255.0, 240.0, 200.0], 0.25);
                    for i in 0..3 {
                        c[i] += w * pp[i];
                    }
                }
            }
            [
                c[0],
                c[1],
                c[2],
                (m * self.rule.share_shrub + show * self.rule.share_show).min(0.6),
            ]
        });
        ([v[0], v[1], v[2]], v[3])
    }

    /// A shrub symbol's colour; `u` in [0, 1) says whether this one is seen in flower or fruit.
    pub fn bush(&self, s: &Plant, shift: f64, u: f64) -> [f64; 3] {
        let c = match s.show {
            Some((_, _, sc)) if u < 0.5 * self.shows(s, shift) => sc,
            _ => self.leaf(s, shift),
        };
        mix(c, [168.0, 182.0, 148.0], 0.2)
    }

    /// The meadow's change from its summer colour.
    pub fn grass(&self, shift: f64) -> [f64; 3] {
        let key = js::round(shift) as i64;
        let v = self.cached(2, key, || {
            let g = self.grass_raw(self.at(shift));
            [g[0], g[1], g[2], 0.0]
        });
        [v[0], v[1], v[2]]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A leafless tree is wood brown, far from the greys of the stones; in summer its leaves show
    /// and nothing else (user, 27 Dec).
    #[test]
    fn a_bare_tree_is_no_stone() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut ssn = Season::load(&root, 20.0).unwrap();
        let trees: Vec<Plant> = ssn
            .species()
            .0
            .iter()
            .filter(|t| !t.ever)
            .cloned()
            .collect();
        assert!(trees.len() > 10);
        for t in &trees {
            let [r, g, b] = ssn.symbol(t, 0.0);
            assert!(r > g + 20.0 && g > b + 15.0, "{r} {g} {b}");
        }
        ssn.set_day(196.0);
        for t in &trees {
            let leaf = mix(ssn.leaf(t, 0.0), [168.0, 182.0, 148.0], 0.3);
            assert_eq!(ssn.symbol(t, 0.0), leaf);
        }
    }
}
