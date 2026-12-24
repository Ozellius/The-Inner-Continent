//! Moving on foot (design, Movement): the way between two points of the map, found inside a
//! corridor around the straight line, with its time and its effort. Port of the movement
//! prototype (`walkPlan`, `reference/prototypes/biomes.html`, v56 to v62).
//!
//! The walker first looks for the way that turns least and never takes a step steeper than it
//! can walk (up or down): a slope too steep to go straight is crossed at a slant, with
//! switchbacks. Where there is none it climbs the steep ground, at its price; cliffs, lakes and
//! gorges without banks stop it. Hard ground that can be crossed (forest, fords, scrub) is not
//! avoided: going round it, leg by leg, is the player's skill. What the explorer does not know
//! counts as average ground, neither a short cut nor a wall.
//!
//! The moment counts too (`Now`): streams are waded by the rules of `ford`, lakes and rivers are
//! crossed on thick ice, snow and darkness slow the walk (user, 24 Dec, TRANSMISSION 548).

use crate::ford::{Ford, State, is_stream};
use crate::mapdraw::Cover;
use crate::worldgen::cover::G_SNOW;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::path::Path;

/// Side of a cell, m.
pub(crate) const CELL: f64 = 20.0;
/// The sixteen moves of a step: cells across and down.
const DIRS: [(i32, i32); 16] = [
    (1, 0),
    (2, 1),
    (1, 1),
    (1, 2),
    (0, 1),
    (-1, 2),
    (-1, 1),
    (-2, 1),
    (-1, 0),
    (-2, -1),
    (-1, -1),
    (-1, -2),
    (0, -1),
    (1, -2),
    (1, -1),
    (2, -1),
];

fn table(root: &Path, name: &str) -> Result<Vec<Value>, String> {
    let p = root.join("data/game").join(name);
    let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
}

/// The numbers of the tables: `move/walk_rules.csv`, and how each ground and each plant cover
/// slows the walker (`world/ground_types.csv`, `world/vegetation_types.csv`).
pub struct Rules {
    walk: HashMap<String, f64>,
    /// Share of the speed each ground leaves.
    weight: Vec<f64>,
    /// How much a full cover of each kind of plants slows.
    plants: Vec<f64>,
    /// The bed each ground gives a stream (its number in `beds`), and the factor of each bed.
    grounds: Vec<usize>,
    beds: Vec<(String, f64)>,
    /// The numbers the search reads at every step.
    often: Often,
}

struct Often {
    walk: f64,
    steep: f64,
    cliff: f64,
    up: f64,
    down: f64,
    avoid: f64,
    walked: f64,
    corridor: f64,
    slowest: f64,
    snow_free: f64,
    snow_deep: f64,
    snow_slowest: f64,
    cross: f64,
}

impl Rules {
    pub fn load(root: &Path) -> Result<Rules, String> {
        let mut walk = HashMap::new();
        for v in table(root, "move/walk_rules.json")? {
            let (id, x) = (v["id"].as_str(), v["value"].as_f64());
            walk.insert(
                id.ok_or("walk_rules: no ID")?.to_string(),
                x.ok_or("walk_rules: no value")?,
            );
        }
        let col = |t: &str, c: &str| -> Result<Vec<f64>, String> {
            table(root, t)?
                .iter()
                .map(|v| v[c].as_f64().ok_or_else(|| format!("{t}: no {c} in {v}")))
                .collect()
        };
        let n = |id: &str| {
            let v = walk.get(id).copied();
            v.ok_or_else(|| format!("walk_rules.csv has no {id}"))
        };
        let often = Often {
            walk: n("slope_walk")?,
            steep: n("slope_steep")?,
            cliff: n("cliff_share")?,
            up: n("climb_effort")?,
            down: n("descend_effort")?,
            avoid: n("avoid_weight")?,
            walked: n("walked_cost")?,
            corridor: n("corridor")?,
            slowest: n("slowest")?,
            snow_free: n("snow_free")?,
            snow_deep: n("snow_deep")?,
            snow_slowest: n("snow_slowest")?,
            cross: n("cross_cost")? / CELL,
        };
        let rows = table(root, "move/river_beds.json")?;
        let listed = |v: &Value| v["grounds"].as_str().unwrap_or("").to_string();
        let grounds = table(root, "world/ground_types.json")?
            .iter()
            .map(|g| {
                let id = g["id"].as_str().unwrap_or("");
                let has = |v: &Value| listed(v).split(';').any(|s| s.trim() == id);
                let at = rows.iter().position(has);
                at.ok_or_else(|| format!("river_beds.csv: no bed for {id}"))
            })
            .collect::<Result<_, _>>()?;
        let beds = rows
            .iter()
            .map(|v| {
                let id = v["id"].as_str().unwrap_or("").to_string();
                Ok((id, v["factor"].as_f64().ok_or("river_beds: no factor")?))
            })
            .collect::<Result<_, String>>()?;
        Ok(Rules {
            often,
            grounds,
            beds,
            walk,
            weight: col("world/ground_types.json", "mobility_weight")?,
            plants: col("world/vegetation_types.json", "movement")?,
        })
    }
    /// A number of `walk_rules.csv`.
    pub fn get(&self, id: &str) -> f64 {
        *self
            .walk
            .get(id)
            .unwrap_or_else(|| panic!("walk_rules.csv has no {id}"))
    }
    /// How much harder the bed makes a crossing: by the ground of the bank, a steep stream having
    /// at least cobbles, a very steep one boulders.
    pub fn bed(&self, ground: u8, slope: f64) -> f64 {
        let of = |id: &str| self.beds.iter().find(|b| b.0 == id).map_or(1.0, |b| b.1);
        let own = self.beds[self.grounds[usize::from(ground)]].1;
        own.max(if slope >= self.get("bed_boulders") {
            of("boulders")
        } else if slope >= self.get("bed_cobbles") {
            of("cobbles")
        } else {
            1.0
        })
    }
    /// Share of the speed the light leaves off the paths (NL7): all of it down to dusk, less and
    /// less down to the stars; a headlamp keeps it from falling as low.
    pub fn night(&self, light: f64, stars: f64, lamp: bool) -> f64 {
        let (from, low) = (self.get("night_from"), self.get("night_stars"));
        let t = ((light.max(1e-6) / stars).ln() / (from / stars).ln()).clamp(0.0, 1.0);
        let own = low + (1.0 - low) * t;
        if lamp {
            own.max(self.get("night_lamp"))
        } else {
            own
        }
    }
}

/// What the walker meets at the moment they set off, cell by cell.
pub struct Now {
    /// The share of each cell drawn as a cliff (`mapdraw::cliffs`).
    pub cliffs: Vec<u8>,
    /// Snow, and the ice a lake carries there, cm.
    pub snow: Vec<f32>,
    pub ice: Vec<f32>,
    pub fords: Vec<Option<Ford>>,
    /// Share of the speed the light leaves through the day, in even steps from midnight to
    /// midnight: in the open, in the woods.
    pub pace: Vec<[f64; 2]>,
    pub hour: f64,
    /// Ice that carries a walker, and lake ice from which the rivers are frozen too, cm.
    pub ice_walk: f64,
    pub river_ice: f64,
}

impl Now {
    fn pace(&self, hour: f64, wood: bool) -> f64 {
        let at = hour.rem_euclid(24.0) / 24.0 * (self.pace.len() - 1) as f64;
        let i = (at as usize).min(self.pace.len() - 2);
        let of = |i: usize| self.pace[i][usize::from(wood)];
        of(i) + (of(i + 1) - of(i)) * (at - i as f64)
    }
}

/// What the player asks for. Places in km from the world's corner.
#[derive(Clone, Debug, Deserialize)]
pub struct Ask {
    /// Where the explorer stands, and where the leg being walked began (its corridor).
    pub at: [f64; 2],
    pub from: [f64; 2],
    /// The points to go to, one after the other.
    pub to: Vec<[f64; 2]>,
    pub rig: bool,
    /// Straight to each point, without looking for a better way.
    pub straight: bool,
    /// The cells of the way being walked and those already walked on this leg.
    #[serde(default)]
    pub plan: Vec<usize>,
    #[serde(default)]
    pub walked: Vec<usize>,
    /// Where the walker is heading (across, down), when they are on their way.
    #[serde(default)]
    pub heading: Option<[f64; 2]>,
}

/// A point of the way, with what it took to come here from the start.
#[derive(Clone, Debug, Serialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    /// Height, m.
    pub z: f64,
    pub m: f64,
    pub hours: f64,
    /// Metres of easy walking.
    pub effort: f64,
    /// The stream waded on the step to here, and whether its ground is known.
    pub ford: Option<Ford>,
    pub known: bool,
}

/// Ground that stops the walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Stop {
    Cliff,
    Water,
    Gorge,
    /// A river too deep or too strong to wade.
    River,
    /// Ice too thin to carry a walker.
    Ice,
}

#[derive(Clone, Debug, Serialize)]
pub struct Way {
    pub points: Vec<Point>,
    /// For each leg walked to its end, the number of its last point.
    pub ends: Vec<usize>,
    /// What stops the walk at the last point, if anything does.
    pub stop: Option<Stop>,
    pub up: f64,
    pub down: f64,
    pub fords: usize,
    /// The cells of the first leg, to be given back with the next question.
    pub plan: Vec<usize>,
    /// How far the first leg is on known ground, m.
    pub sure: f64,
}

/// The way through the cells of one leg.
struct Leg {
    /// Cells, the first and last being those of its ends.
    cells: Vec<usize>,
    stop: Option<Stop>,
}

/// The ground as the walker reads it.
struct Ground<'a> {
    cv: &'a Cover,
    r: &'a Rules,
    n: usize,
    /// Share of the speed the snow leaves.
    snow: Vec<f64>,
    /// What stops a walker at each cell, once known.
    wall: Vec<Option<Stop>>,
    ford: Vec<bool>,
    /// Water that has to be waded.
    wade: Vec<bool>,
    /// A gully between rock walls: climbed straight, without switchbacks.
    gully: Vec<bool>,
    known: Option<&'a [u8]>,
    /// The ground nobody has seen: planner's cost, effort and hours of a metre.
    mean: [f64; 3],
}

impl<'a> Ground<'a> {
    fn new(
        cv: &'a Cover,
        now: &Now,
        r: &'a Rules,
        known: Option<&'a [u8]>,
        base: f64,
    ) -> Ground<'a> {
        let n = cv.n;
        let at = |i: usize, j: usize| f64::from(cv.e[j * n + i]);
        let grad = |k: usize| {
            let (i, j) = (k % n, k / n);
            let (a, b) = (i.saturating_sub(1), (i + 1).min(n - 1));
            let (c, d) = (j.saturating_sub(1), (j + 1).min(n - 1));
            let per = |hi: f64, lo: f64, cells: usize| (hi - lo) * 1000.0 / CELL / cells as f64;
            (
                per(at(b, j), at(a, j), b - a),
                per(at(i, d), at(i, c), d - c),
            )
        };
        let still = |k: usize| matches!(cv.w[k], 3 | 4 | 6 | 7);
        // (a frozen stream is walked over like ground)
        let ford: Vec<bool> = (0..n * n)
            .map(|k| is_stream(cv.w[k]) && f64::from(now.ice[k]) < now.river_ice)
            .collect();
        let wade = (0..n * n)
            .map(|k| ford[k] && now.fords[k].is_some_and(|f| f.state == State::Wade))
            .collect();
        let o = &r.often;
        let snow = now
            .snow
            .iter()
            .map(|&cm| {
                let t = (f64::from(cm) - o.snow_free) / (o.snow_deep - o.snow_free);
                1.0 - (1.0 - o.snow_slowest) * t.clamp(0.0, 1.0)
            })
            .collect();
        let steep: Vec<f64> = (0..n * n)
            .map(|k| {
                let g = grad(k);
                g.0.hypot(g.1)
            })
            .collect();
        // only the cliffs the map draws are walls, however steep the other ground (user, 24 Dec)
        let rock: Vec<bool> = now
            .cliffs
            .iter()
            .map(|&c| f64::from(c) >= r.often.cliff * 255.0)
            .collect();
        let round = |k: usize| {
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            (-1..=1i64)
                .flat_map(move |b| (-1..=1i64).map(move |a| (i + a, j + b)))
                .filter(move |&(a, b)| a >= 0 && b >= 0 && a < n as i64 && b < n as i64)
                .map(move |(a, b)| b as usize * n + a as usize)
        };
        // no bank under a cliff: between the water and the foot of a wall one clear cell is
        // needed; else the bank, and the water beside it, are a gorge
        let mut wall: Vec<Option<Stop>> = (0..n * n)
            .map(|k| {
                // (the sea's own ice is not worked out: it stays water)
                let ice = if cv.w[k] == 4 {
                    0.0
                } else {
                    f64::from(now.ice[k])
                };
                if still(k) && ice < now.ice_walk {
                    Some(if ice >= 1.0 { Stop::Ice } else { Stop::Water })
                } else if rock[k] {
                    Some(Stop::Cliff)
                } else if ford[k] && now.fords[k].is_some_and(|f| f.state == State::Blocked) {
                    Some(Stop::River)
                } else {
                    None
                }
            })
            .collect();
        let bank: Vec<bool> = (0..n * n)
            .map(|k| {
                !ford[k] && !still(k) && round(k).any(|q| ford[q]) && round(k).any(|q| rock[q])
            })
            .collect();
        for k in 0..n * n {
            if wall[k].is_none() && (bank[k] || ford[k] && round(k).any(|q| bank[q])) {
                wall[k] = Some(Stop::Gorge);
            }
        }
        let near = r.get("wall_near") / 1000.0;
        let gully = (0..n * n)
            .map(|k| {
                if steep[k] < 0.12 || steep[k] > r.often.steep {
                    return false;
                }
                let g = grad(k);
                let (tx, ty) = (-g.1 / steep[k], g.0 / steep[k]);
                [-1.0, 1.0].iter().all(|side| {
                    (1..=4).any(|q| {
                        let c = |o: usize, t: f64| (o as f64 + side * t * f64::from(q)).round();
                        let (x, y) = (c(k % n, tx), c(k / n, ty));
                        if x < 0.0 || y < 0.0 || x >= n as f64 || y >= n as f64 {
                            return false;
                        }
                        let w = y as usize * n + x as usize;
                        steep[w] > r.often.steep.max(1.5 * steep[k])
                            && f64::from(cv.e[w] - cv.e[k]) > near
                    })
                })
            })
            .collect();
        let mut g = Ground {
            cv,
            snow,
            r,
            n,
            wall,
            ford,
            wade,
            gully,
            known,
            mean: [1.25, 1.5, 1.5 / base / 1000.0],
        };
        g.mean = g.average(base);
        g
    }

    /// The mean cost, effort and time of a metre towards a place over the known ground: what the
    /// ground nobody has seen is counted as.
    fn average(&self, base: f64) -> [f64; 3] {
        let (mut t, mut count) = ([0.0; 3], 0.0);
        if self.known.is_none() {
            return self.mean;
        }
        let walk = self.r.often.walk;
        for k in (0..self.n * (self.n - 1)).step_by(3) {
            if k % self.n == self.n - 1 {
                continue;
            }
            // across and down, so that no direction of the slopes is favoured
            for q in [k + 1, k + self.n] {
                if !(self.knows(k) && self.knows(q)) || self.wall[k].is_some() {
                    continue;
                }
                let s = f64::from(self.cv.e[q] - self.cv.e[k]) * 1000.0 / CELL;
                // too steep to go straight: longer, at the steepest one walks
                let (long, s) = ((s.abs() / walk).max(1.0), s.clamp(-walk, walk));
                let (e, h) = self.metre(q, s, base);
                let climb = (self.r.often.up + self.r.often.down) / 2.0;
                t[0] += long * (1.0 + 2.0 * s * s + climb * s.abs());
                t[1] += long * e;
                t[2] += long * h;
                count += 1.0;
            }
        }
        if count < 20.0 {
            self.mean
        } else {
            t.map(|v| v / count)
        }
    }

    fn knows(&self, k: usize) -> bool {
        self.known.is_none_or(|v| v[k] > 0)
    }

    /// What is known to stop a walker at a cell.
    fn stops(&self, k: usize) -> Option<Stop> {
        if self.knows(k) { self.wall[k] } else { None }
    }

    /// Effort and hours of one metre walked onto a cell, at a slope.
    fn metre(&self, k: usize, s: f64, base: f64) -> (f64, f64) {
        let r = self.r;
        let w = self.weight(k);
        let v = 1.0 + r.plants[usize::from(self.cv.v[k])] * f64::from(self.cv.vd[k]) / 255.0;
        let climb = if s > 0.0 { r.often.up } else { r.often.down };
        let effort = self.slope_effort(s) * v / w + climb * s.abs();
        // Tobler's hiking function, fastest on a gentle way down, brought to `base` on the flat
        let kmh = base * (-3.5 * ((s + 0.05).abs() - 0.05)).exp() / v * w;
        (effort, 1.0 / 1000.0 / kmh.max(r.often.slowest))
    }

    /// Share of the speed the ground of a cell leaves, under its snow; the ice of a lake is as
    /// slow as snow and ice on land. The bank of a stream is easy ground.
    fn weight(&self, k: usize) -> f64 {
        let g = if matches!(self.cv.w[k], 3 | 6 | 7) {
            G_SNOW
        } else {
            self.cv.g[k]
        };
        let w = self.r.weight[usize::from(g)];
        (if w > 0.0 { w } else { 1.0 }) * self.snow[k]
    }

    fn slope_effort(&self, s: f64) -> f64 {
        let s = s.abs();
        let (walk, steep) = (self.r.often.walk, self.r.often.steep);
        let mut e = 1.0 + 8.0 * s * s + 30.0 * (s - walk).max(0.0);
        if s > steep {
            e += 120.0 * (s - steep) + 4.0;
        }
        e
    }

    /// The cell of a point in cells from the corner.
    fn cell(&self, p: [f64; 2]) -> usize {
        let c = |v: f64| v.floor().clamp(0.0, self.n as f64 - 1.0) as usize;
        c(p[1]) * self.n + c(p[0])
    }

    /// The cells a step passes over, without the one it leaves; a step across a corner between
    /// two cells of water passes over one of them.
    fn passed(&self, p: [f64; 2], q: [f64; 2]) -> Vec<usize> {
        let parts = ((q[0] - p[0]).hypot(q[1] - p[1]) * 8.0).ceil().max(1.0);
        let mut last = self.cell(p);
        let mut out = Vec::new();
        for i in 1..=parts as usize {
            let t = i as f64 / parts;
            let k = self.cell([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
            if k == last {
                continue;
            }
            let (a, b) = (
                last / self.n * self.n + k % self.n,
                k / self.n * self.n + last % self.n,
            );
            if a != k && b != k && self.ford[a] && self.ford[b] {
                out.push(a);
            }
            out.push(k);
            last = k;
        }
        out
    }

    fn middle(&self, k: usize) -> [f64; 2] {
        [(k % self.n) as f64 + 0.5, (k / self.n) as f64 + 0.5]
    }

    /// Height at a point, m, read between the middles of the cells.
    fn height(&self, p: [f64; 2]) -> f64 {
        let n = self.n;
        let c = |v: f64| (v - 0.5).clamp(0.0, n as f64 - 1.001);
        let (x, y) = (c(p[0]), c(p[1]));
        let (i, j, u, v) = (x as usize, y as usize, x.fract(), y.fract());
        let e = |a: usize, b: usize| f64::from(self.cv.e[(j + b) * n + i + a]);
        1000.0
            * ((e(0, 0) * (1.0 - u) + e(1, 0) * u) * (1.0 - v)
                + (e(0, 1) * (1.0 - u) + e(1, 1) * u) * v)
    }
}

/// One search: the leg's corridor and what the walker already did on it.
struct Search<'a> {
    g: &'a Ground<'a>,
    /// Ends of the leg (cells from the corner) and its length.
    a: [f64; 2],
    b: [f64; 2],
    long: f64,
    here: [f64; 2],
    goal: usize,
    walked: HashSet<usize>,
    /// The heading one starts with: turning back costs as much as anywhere.
    dir: Option<usize>,
    /// Never a step steeper than one can walk; else steep ground at its price.
    strict: bool,
}

/// A place reached in the search: its cost so far with the least still to come, cell and heading.
struct Open(f64, usize);
impl PartialEq for Open {
    fn eq(&self, o: &Open) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Open {}
impl PartialOrd for Open {
    fn partial_cmp(&self, o: &Open) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Open {
    fn cmp(&self, o: &Open) -> Ordering {
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
    }
}

/// A number from 0 to 1 that belongs to a cell.
fn rough(k: usize) -> f64 {
    let mut h = (k as u32).wrapping_mul(0x9e37_79b1) ^ 0x5bd1_e995;
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    f64::from(h ^ (h >> 13)) / f64::from(u32::MAX)
}

impl Search<'_> {
    fn inside(&self, k: usize) -> bool {
        let p = self.g.middle(k);
        let far = |q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
        if far(self.here) <= 1.6 {
            return true;
        }
        let (dx, dy) = (self.b[0] - self.a[0], self.b[1] - self.a[1]);
        let t = ((p[0] - self.a[0]) * dx + (p[1] - self.a[1]) * dy) / (self.long * self.long);
        if !(0.0..=1.0).contains(&t) {
            return far(self.a).min(far(self.b)) <= 1.6;
        }
        let half = self.g.r.often.corridor / 2.0 * self.long * (4.0 * t * (1.0 - t)).sqrt();
        far([self.a[0] + t * dx, self.a[1] + t * dy]) <= half.max(1.6)
    }

    /// The cells a move passes between its two ends.
    fn between(&self, k: usize, d: usize) -> [Option<usize>; 2] {
        let (a, b) = DIRS[d];
        let at =
            |x: i32, y: i32| (k as i64 + i64::from(y) * self.g.n as i64 + i64::from(x)) as usize;
        match (a.abs(), b.abs()) {
            (2, _) => [Some(at(a / 2, 0)), Some(at(a / 2, b))],
            (_, 2) => [Some(at(0, b / 2)), Some(at(a, b / 2))],
            (1, 1) => [Some(at(a, 0)), Some(at(0, b))],
            _ => [None, None],
        }
    }

    /// The cost of a move in cells of easy ground, or none when it is not allowed; `from`: the
    /// heading one comes with.
    fn step(&self, k: usize, from: Option<usize>, d: usize) -> Option<(usize, f64)> {
        let g = self.g;
        let n = g.n as i64;
        let (x, y) = (
            (k % g.n) as i64 + i64::from(DIRS[d].0),
            (k / g.n) as i64 + i64::from(DIRS[d].1),
        );
        if x < 0 || y < 0 || x >= n || y >= n {
            return None;
        }
        let q = (y * n + x) as usize;
        if q != self.goal && !self.inside(q) {
            return None;
        }
        // (from a cliff one is already on, one may climb off it)
        let stuck = g.stops(k).is_some();
        if g.stops(q).is_some() && !stuck {
            return None;
        }
        let far = f64::from(DIRS[d].0).hypot(f64::from(DIRS[d].1));
        let mid = self
            .between(k, d)
            .map(|m| m.is_some_and(|m| g.stops(m).is_some()));
        if !stuck && (mid[0] && mid[1] || far > 1.5 && (mid[0] || mid[1])) {
            return None;
        }
        let r = g.r;
        let mut cost = if g.knows(k) && g.knows(q) {
            let up = f64::from(g.cv.e[q] - g.cv.e[k]) * 1000.0;
            let s = up / (far * CELL);
            let gully = g.gully[k] && g.gully[q];
            let most = if gully { r.often.steep } else { r.often.walk };
            if self.strict && s.abs() > most {
                return None;
            }
            let own = if self.strict {
                1.0 + 2.0 * s * s
            } else {
                g.slope_effort(s)
            };
            let climb = if up > 0.0 { r.often.up } else { r.often.down };
            let mut c = far * own + climb * up.abs() / CELL;
            // very hard ground is avoided like steep ground; forest and scrub are not
            let w = g.weight(q);
            if w < r.often.avoid {
                c /= w;
            }
            c
        } else {
            far * g.mean[0]
        };
        // over ground they know, the walker keeps to a bank rather than wade (user, 24 Dec)
        let wet = |m: usize| g.wade[m] && g.knows(m);
        let mid = self.between(k, d).map(|m| m.is_some_and(wet));
        if !wet(k) && (wet(q) || mid[0] && mid[1] || far > 1.5 && (mid[0] || mid[1])) {
            cost += r.often.cross;
        }
        if self.walked.contains(&q) {
            cost *= r.often.walked;
        }
        // no two cells are quite alike, so a way over even ground still wanders a little
        cost *= 0.88 + 0.24 * rough(q);
        // turning least: a sharp turn costs far more than two gentle ones
        if let Some(f) = from {
            let t = f.abs_diff(d);
            let t = t.min(16 - t) as f64;
            let gully = g.gully[k] && g.gully[q];
            cost += 0.3 * t * t * if gully { 4.0 } else { 1.0 };
        }
        Some((q, cost))
    }

    fn least(&self, k: usize) -> f64 {
        let (p, q) = (self.g.middle(k), self.g.middle(self.goal));
        0.88 * (p[0] - q[0]).hypot(p[1] - q[1])
    }

    /// The cheapest way to the goal and its cost.
    fn find(&self, start: usize) -> Option<(Vec<usize>, f64)> {
        let size = self.g.n * self.g.n * 16;
        let mut cost = vec![f64::INFINITY; size];
        let mut from = vec![u32::MAX; size];
        let mut done = vec![false; size];
        let mut open = BinaryHeap::new();
        let mut reach = |cost: &mut Vec<f64>, open: &mut BinaryHeap<Open>, q, c, by: u32| {
            if c < cost[q] {
                cost[q] = c;
                from[q] = by;
                open.push(Open(c + self.least(q / 16), q));
            }
        };
        for d in 0..16 {
            if let Some((q, c)) = self.step(start, self.dir, d) {
                reach(&mut cost, &mut open, q * 16 + d, c, u32::MAX);
            }
        }
        let mut found = None;
        while let Some(Open(_, k)) = open.pop() {
            if std::mem::replace(&mut done[k], true) {
                continue;
            }
            if k / 16 == self.goal {
                found = Some(k);
                break;
            }
            for d in 0..16 {
                if let Some((q, c)) = self.step(k / 16, Some(k % 16), d) {
                    let c = cost[k] + c;
                    reach(&mut cost, &mut open, q * 16 + d, c, k as u32);
                }
            }
        }
        let end = found?;
        let mut cells = vec![end / 16];
        let mut k = end;
        while from[k] != u32::MAX {
            k = from[k] as usize;
            cells.push(k / 16);
        }
        cells.push(start);
        cells.reverse();
        Some((cells, cost[end]))
    }

    /// The rest of a plan from the cell one stands on, and its cost as things are known now; none
    /// when it can no longer be walked.
    fn keep(&self, start: usize, plan: &[usize]) -> Option<(Vec<usize>, f64)> {
        let n = self.g.n;
        let off = |a: usize, b: usize| {
            (
                (b % n) as i32 - (a % n) as i32,
                (b / n) as i32 - (a / n) as i32,
            )
        };
        if plan.last() != Some(&self.goal) {
            return None;
        }
        let near = (0..plan.len()).min_by_key(|&i| {
            let (x, y) = off(start, plan[i]);
            x * x + y * y
        })?;
        (near..(near + 4).min(plan.len())).find_map(|i| {
            let mut cells = vec![start];
            cells.extend(plan[i..].iter().filter(|&&c| c != start));
            let (mut dir, mut cost) = (self.dir, 0.0);
            for w in cells.windows(2) {
                let d = DIRS.iter().position(|&d| d == off(w[0], w[1]))?;
                cost += self.step(w[0], dir, d)?.1;
                dir = Some(d);
            }
            Some((cells, cost))
        })
    }
}

/// Straight on until something stops the walk.
fn straight(g: &Ground, a: [f64; 2], b: [f64; 2]) -> Leg {
    let steps = ((b[0] - a[0]).hypot(b[1] - a[1]) * 4.0).ceil().max(1.0) as usize;
    let mut cells = vec![g.cell(a)];
    let mut free = g.stops(cells[0]).is_none();
    for i in 1..=steps {
        let t = i as f64 / steps as f64;
        let k = g.cell([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        let last = cells[cells.len() - 1];
        if k == last {
            continue;
        }
        let stop = g.stops(k);
        if free && stop.is_some() {
            return Leg { cells, stop };
        }
        free |= stop.is_none();
        cells.push(k);
    }
    Leg { cells, stop: None }
}

/// The way of one leg from where the walker stands.
fn leg(g: &Ground, ask: &Ask, from: [f64; 2], here: [f64; 2], to: [f64; 2], first: bool) -> Leg {
    if ask.straight {
        return straight(g, here, to);
    }
    // a point on a cliff or in a lake is walked to as far as one can: to its edge
    let (mut goal, mut stop) = (g.cell(to), None);
    if let Some(s) = g.stops(goal) {
        let line = straight(g, to, here);
        let Some(&k) = line.cells.iter().find(|&&k| g.stops(k).is_none()) else {
            return straight(g, here, to);
        };
        (goal, stop) = (k, Some(s));
    }
    let start = g.cell(here);
    if start == goal {
        return Leg {
            cells: vec![start],
            stop,
        };
    }
    let end = if stop.is_some() { g.middle(goal) } else { to };
    let long = (end[0] - from[0]).hypot(end[1] - from[1]).max(1.0);
    let mut s = Search {
        g,
        a: from,
        b: end,
        long,
        here,
        goal,
        walked: ask.walked.iter().copied().filter(|_| first).collect(),
        dir: ask.heading.filter(|_| first).map(|h| {
            let turn = |d: &(i32, i32)| {
                let (x, y) = (f64::from(d.0), f64::from(d.1));
                (x * h[0] + y * h[1]) / x.hypot(y)
            };
            let best = (0..16).max_by(|&a, &b| turn(&DIRS[a]).total_cmp(&turn(&DIRS[b])));
            best.unwrap_or(0)
        }),
        strict: true,
    };
    let length = |c: &[usize]| {
        c.windows(2)
            .map(|w| {
                let (p, q) = (g.middle(w[0]), g.middle(w[1]));
                (p[0] - q[0]).hypot(p[1] - q[1])
            })
            .sum::<f64>()
    };
    for strict in [true, false] {
        s.strict = strict;
        if let Some((cells, cost)) = s.find(start) {
            // the plan being walked stays unless another is clearly better
            let kept = if first {
                s.keep(start, &ask.plan)
            } else {
                None
            };
            let cells = match kept {
                Some((old, c)) if cost > (1.0 - g.r.get("better_by")) * c => old,
                _ => cells,
            };
            if length(&cells) <= g.r.get("too_long") * long + 10.0 {
                return Leg { cells, stop };
            }
        }
    }
    straight(g, here, to)
}

/// The line walked through the cells: their middles, eased so that it does not follow the grid,
/// never onto ground that stops a walker.
fn ease(g: &Ground, cells: &[usize], a: [f64; 2], b: [f64; 2]) -> Vec<[f64; 2]> {
    let mut p: Vec<[f64; 2]> = cells.iter().map(|&k| g.middle(k)).collect();
    let last = p.len() - 1;
    if last == 0 {
        return vec![a, b];
    }
    (p[0], p[last]) = (a, b);
    for _ in 0..3 {
        let q = p.clone();
        for i in 1..last {
            let m = [0, 1].map(|c| (q[i - 1][c] + 2.0 * q[i][c] + q[i + 1][c]) / 4.0);
            if g.stops(g.cell(m)).is_none() {
                p[i] = m;
            }
        }
    }
    p
}

/// The way through the points asked for, over the ground known (`known`: above 0 where it is;
/// none: all of it), at the moment `now`.
pub fn way(
    cv: &Cover,
    now: &Now,
    r: &Rules,
    known: Option<&[u8]>,
    ask: &Ask,
) -> Result<Way, String> {
    let n = cv.n;
    let size = [
        now.cliffs.len(),
        now.snow.len(),
        now.ice.len(),
        now.fords.len(),
    ];
    if size != [n * n; 4] || now.pace.len() < 2 {
        return Err("the snow, the ice or the rivers are of another map".into());
    }
    if known.is_some_and(|k| k.len() != n * n) {
        return Err("the known ground is of another map".into());
    }
    let cells = |p: [f64; 2]| {
        [
            (p[0] - cv.x0) * 1000.0 / CELL,
            (p[1] - cv.y0) * 1000.0 / CELL,
        ]
    };
    let on = |p: [f64; 2]| p.iter().all(|v| (0.0..n as f64).contains(v));
    if !on(cells(ask.at)) || !on(cells(ask.from)) || ask.to.iter().any(|&p| !on(cells(p))) {
        return Err("a point of the way is outside the map".into());
    }
    let base = r.get(if ask.rig { "speed_rig" } else { "speed_free" });
    let g = Ground::new(cv, now, r, known, base);
    let mut here = cells(ask.at);
    let mut from = cells(ask.from);
    let start = Point {
        x: ask.at[0],
        y: ask.at[1],
        z: g.height(here),
        m: 0.0,
        hours: 0.0,
        effort: 0.0,
        ford: None,
        known: true,
    };
    let mut out = Way {
        points: vec![start],
        ends: Vec::new(),
        stop: None,
        up: 0.0,
        down: 0.0,
        fords: 0,
        plan: Vec::new(),
        sure: 0.0,
    };
    // the stream one is in, and the point where its crossing is counted (none for one stepped
    // over, or the water one already stands in)
    let mut wet: Option<(Option<usize>, f64)> = None;
    if g.ford[g.cell(here)] {
        wet = Some((None, f64::INFINITY));
    }
    for (i, &to) in ask.to.iter().enumerate() {
        let to = cells(to);
        let l = leg(&g, ask, from, here, to, i == 0);
        let end = match (l.stop, l.cells.last()) {
            (Some(_), Some(&k)) if l.cells.len() > 1 => g.middle(k),
            (Some(_), _) => here,
            _ => to,
        };
        let line = if ask.straight {
            let parts = ((end[0] - here[0]).hypot(end[1] - here[1])).ceil().max(1.0);
            (0..=parts as usize)
                .map(|q| [0, 1].map(|c| here[c] + (end[c] - here[c]) * q as f64 / parts))
                .collect()
        } else {
            ease(&g, &l.cells, here, end)
        };
        for w in line.windows(2) {
            let (p, q) = (w[0], w[1]);
            let m = (q[0] - p[0]).hypot(q[1] - p[1]) * CELL;
            if m < 0.01 {
                continue;
            }
            let k = g.cell(q);
            let known = g.knows(k) && g.knows(g.cell(p));
            let last = out.points[out.points.len() - 1].clone();
            // (unknown ground: no height is given away, the last one known goes on)
            let z = if known { g.height(q) } else { last.z };
            let (mut e, mut h) = (g.mean[1] * m, g.mean[2] * m);
            let mut ford = None;
            let wood = known && crate::testmap::wooded(cv.v[k]);
            if known {
                let (a, b) = g.metre(k, (z - last.z) / m, base);
                (e, h) = (a * m, b * m);
                out.up += (z - last.z).max(0.0);
                out.down += (last.z - z).max(0.0);
            }
            // the dark slows every step, known or not
            h /= now.pace(now.hour + last.hours, wood);
            if known {
                // into the water: the whole crossing is counted here; where a brook runs into a
                // river, the hardest of the two counts
                let cost = |f: &Ford| {
                    r.get("ford_cost") * (0.25 + 0.75 * f.difficulty)
                        + r.get("ford_effort") * f.width
                };
                for c in g.passed(p, q) {
                    if !g.ford[c] {
                        wet = None;
                        continue;
                    }
                    let (at, most) = wet.unwrap_or((None, 0.0));
                    wet = Some((at, most));
                    let wade = now.fords[c].filter(|f| f.state != State::Over);
                    let Some(f) = wade.filter(|f| f.minutes > most) else {
                        continue;
                    };
                    // (counted already on this step, or on one before)
                    let mut old = None;
                    if let Some(i) = at {
                        old = if i == out.points.len() {
                            ford.take()
                        } else {
                            out.points[i].ford.take()
                        };
                    }
                    if let Some(o) = &old {
                        e -= cost(o);
                        h -= o.minutes / 60.0;
                    } else {
                        out.fords += 1;
                    }
                    e += cost(&f);
                    h += f.minutes / 60.0;
                    wet = Some((Some(out.points.len()), f.minutes));
                    // (two streams on one step show as one crossing, the harder, with both times)
                    ford = Some(match ford.take() {
                        Some(o) => {
                            out.fords -= 1;
                            let hard = if o.difficulty > f.difficulty { o } else { f };
                            Ford {
                                minutes: o.minutes + f.minutes,
                                ..hard
                            }
                        }
                        None => f,
                    });
                }
            }
            out.points.push(Point {
                x: cv.x0 + q[0] * CELL / 1000.0,
                y: cv.y0 + q[1] * CELL / 1000.0,
                z,
                m: last.m + m,
                hours: last.hours + h,
                effort: last.effort + e,
                ford,
                known,
            });
        }
        if i == 0 {
            out.sure = out
                .points
                .iter()
                .find(|p| !p.known)
                .or(out.points.last())
                .map_or(0.0, |p| p.m);
            out.plan = l.cells;
        }
        if l.stop.is_some() {
            out.stop = l.stop;
            break;
        }
        out.ends.push(out.points.len() - 1);
        (here, from) = (to, to);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapdraw::cliffs;

    const N: usize = 200;

    fn rules() -> Rules {
        Rules::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).unwrap()
    }
    /// Bare firm soil, its height (m) given by cell.
    fn land(h: impl Fn(usize, usize) -> f64) -> Cover {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sandbox/testmap");
        let mut cv = Cover::read(&dir, None).unwrap().crop(0, 0, N);
        (cv.x0, cv.y0, cv.cl) = (0.0, 0.0, None);
        cv.rivers.clear();
        for v in [&mut cv.w, &mut cv.g, &mut cv.v, &mut cv.vd] {
            v.fill(0);
        }
        cv.e = (0..N * N)
            .map(|k| (h(k % N, k / N) / 1000.0) as f32)
            .collect();
        cv
    }
    fn ask(to: &[[f64; 2]]) -> Ask {
        Ask {
            at: [0.41, 2.01],
            from: [0.41, 2.01],
            to: to.to_vec(),
            rig: true,
            straight: false,
            plan: Vec::new(),
            walked: Vec::new(),
            heading: None,
        }
    }
    /// A summer day at noon, the rivers at their mean flow.
    fn plain(cv: &Cover, r: &Rules) -> Now {
        let size = cv.n * cv.n;
        let mean = crate::ford::Flow {
            season: 1.0,
            glacier: 1.0,
        };
        Now {
            cliffs: cliffs(cv),
            snow: vec![0.0; size],
            ice: vec![0.0; size],
            fords: crate::ford::reaches(cv, r)
                .iter()
                .map(|v| v.as_ref().map(|v| crate::ford::ford(r, v, mean)))
                .collect(),
            pace: vec![[1.0; 2]; 25],
            hour: 12.0,
            ice_walk: 10.0,
            river_ice: 18.0,
        }
    }
    fn way(cv: &Cover, r: &Rules, known: Option<&[u8]>, ask: &Ask) -> Result<Way, String> {
        super::way(cv, &plain(cv, r), r, known, ask)
    }
    fn end(w: &Way) -> &Point {
        w.points.last().unwrap()
    }

    #[test]
    fn a_plain_is_crossed_almost_straight_at_the_decided_speeds() {
        let (cv, r) = (land(|_, _| 500.0), rules());
        let w = way(&cv, &r, None, &ask(&[[3.41, 2.41]])).unwrap();
        let far = 3000f64.hypot(400.0);
        assert!(w.stop.is_none() && w.ends == [w.points.len() - 1]);
        assert!(end(&w).m < 1.05 * far, "{}", end(&w).m);
        assert!((end(&w).hours - end(&w).m / 6000.0).abs() < 1e-6);
        let free = Ask {
            rig: false,
            ..ask(&[[3.41, 2.41]])
        };
        let f = way(&cv, &r, None, &free).unwrap();
        assert!((end(&f).hours * 1.5 - end(&w).hours).abs() < 1e-6);
        // two legs one after the other
        let two = way(&cv, &r, None, &ask(&[[1.41, 2.01], [1.41, 3.01]])).unwrap();
        assert!(two.ends.len() == 2 && end(&two).m > 1999.0 && end(&two).m < 2100.0);
    }

    #[test]
    fn a_slope_too_steep_to_go_straight_is_climbed_in_switchbacks() {
        // 40 % up along the way
        let (cv, r) = (land(|i, _| i as f64 * 8.0), rules());
        let w = way(&cv, &r, None, &ask(&[[3.01, 2.01]])).unwrap();
        assert!(w.stop.is_none());
        let steepest = w
            .points
            .windows(2)
            .map(|p| ((p[1].z - p[0].z) / (p[1].m - p[0].m)).abs())
            .sum::<f64>()
            / (w.points.len() - 1) as f64;
        assert!(steepest < 0.28, "{steepest}");
        assert!(end(&w).m > 1.4 * 2600.0, "{}", end(&w).m);
        let s = Ask {
            straight: true,
            ..ask(&[[3.01, 2.01]])
        };
        let s = way(&cv, &r, None, &s).unwrap();
        assert!(end(&s).m < 2601.0 && end(&s).effort > end(&w).effort);
    }

    #[test]
    fn a_lake_is_walked_round_or_stops_the_walk() {
        let (mut cv, r) = (land(|_, _| 500.0), rules());
        let lake = |cv: &mut Cover, half: usize| {
            for j in 100 - half..=100 + half {
                for i in 90..100 {
                    cv.w[j * N + i] = 3;
                }
            }
        };
        lake(&mut cv, 5);
        let to = [[3.41, 2.01]];
        let w = way(&cv, &r, None, &ask(&to)).unwrap();
        assert!(w.stop.is_none() && end(&w).m < 3300.0);
        let dry = |w: &Way| {
            w.points.iter().all(|p| {
                let k = (p.y / 0.02) as usize * N + (p.x / 0.02) as usize;
                cv.w[k] == 0
            })
        };
        assert!(dry(&w));
        // unknown, it is not walked round yet; and the way says how far it is sure
        let known: Vec<u8> = (0..N * N).map(|k| u8::from(k % N < 40)).collect();
        let u = way(&cv, &r, Some(&known), &ask(&to)).unwrap();
        assert!(
            u.stop.is_none() && u.sure > 300.0 && u.sure < 500.0,
            "{}",
            u.sure
        );
        assert!(u.points.iter().any(|p| !p.known));
        // a point in the lake: to its shore
        let s = way(&cv, &r, None, &ask(&[[1.9, 2.01]])).unwrap();
        assert_eq!(s.stop, Some(Stop::Water));
        assert!(
            (end(&s).x - 1.79).abs() < 0.03 && s.ends.is_empty(),
            "{}",
            end(&s).x
        );
        // too wide for the corridor
        lake(&mut cv, 60);
        let s = way(&cv, &r, None, &ask(&[to[0], [3.41, 3.0]])).unwrap();
        assert_eq!(s.stop, Some(Stop::Water));
        assert!((end(&s).x - 1.79).abs() < 0.03, "{}", end(&s).x);
    }

    #[test]
    fn cliffs_stop_the_walk_and_a_gorge_has_no_bank() {
        let r = rules();
        // rock, where the map draws a cliff; as steep, but of soil, it is climbed at its price
        let mut wall = land(|i, _| if i < 100 { 0.0 } else { 90.0 });
        let w = way(&wall, &r, None, &ask(&[[3.41, 2.01]])).unwrap();
        assert!(w.stop.is_none() && end(&w).effort > 2.0 * end(&w).m);
        wall.g.fill(1);
        let w = way(&wall, &r, None, &ask(&[[3.41, 2.01]])).unwrap();
        assert_eq!(w.stop, Some(Stop::Cliff));
        assert!(end(&w).x < 1.99 && end(&w).x > 1.9);
        // a stream on open ground is waded; at the foot of a wall it is not
        let mut cv = land(|_, _| 0.0);
        (0..N).for_each(|j| cv.w[j * N + 60] = 1);
        let w = way(&cv, &r, None, &ask(&[[2.01, 2.01]])).unwrap();
        assert!(w.stop.is_none() && w.fords == 1);
        let mut cv = land(|i, _| if i < 62 { 0.0 } else { 90.0 });
        cv.g.fill(1);
        (0..N).for_each(|j| cv.w[j * N + 60] = 1);
        let w = way(&cv, &r, None, &ask(&[[1.23, 2.01]])).unwrap();
        assert!(w.stop.is_some());
    }

    #[test]
    fn snow_and_night_slow_the_walk() {
        let (cv, r) = (land(|_, _| 500.0), rules());
        let a = ask(&[[3.41, 2.01]]);
        let hours = |f: &dyn Fn(&mut Now)| {
            let mut now = plain(&cv, &r);
            f(&mut now);
            end(&super::way(&cv, &now, &r, None, &a).unwrap()).hours
        };
        let bare = hours(&|_| ());
        let under = |cm: f32| bare / hours(&|n| n.snow.fill(cm));
        assert!((under(10.0) - 1.0).abs() < 1e-6);
        assert!((under(35.0) - 0.7).abs() < 0.02, "{}", under(35.0));
        assert!((under(60.0) - 0.4).abs() < 0.02 && (under(200.0) - 0.4).abs() < 0.02);
        // the share of the speed by light: day, full moon, stars, black; with a lamp
        let l = |v: f64, lamp: bool| r.night(v, 0.02, lamp);
        assert!(l(1.0, false) == 1.0 && l(0.2, false) == 1.0);
        assert!(l(0.1, false) > 0.7 && l(0.1, false) < 0.9);
        assert!((l(0.02, false) - 0.4).abs() < 1e-9 && (l(0.001, false) - 0.4).abs() < 1e-9);
        assert!((l(0.02, true) - 0.6).abs() < 1e-9 && l(0.1, true) == l(0.1, false));
        // night falls on the way: an hour of daylight at noon, the dark after 13:00
        let dusk = hours(&|n| {
            n.pace[13..].fill([0.5; 2]);
            n.hour = 12.75;
        });
        assert!(dusk > 1.2 * bare && dusk < 2.0 * bare, "{dusk} {bare}");
    }

    #[test]
    fn ice_carries_once_it_is_thick_and_a_flood_stops_the_walk() {
        let (mut cv, r) = (land(|_, _| 500.0), rules());
        let to = ask(&[[3.41, 2.01]]);
        let go = |cv: &Cover, f: &dyn Fn(&mut Now)| {
            let mut now = plain(cv, &r);
            f(&mut now);
            super::way(cv, &now, &r, None, &to).unwrap()
        };
        // a lake across the whole land
        let across = |cv: &mut Cover, w: u8, i: usize| {
            for j in 0..N {
                cv.w[j * N + i] = w;
                cv.w[j * N + i + 1] = w;
            }
        };
        across(&mut cv, 3, 90);
        assert_eq!(go(&cv, &|_| ()).stop, Some(Stop::Water));
        assert_eq!(go(&cv, &|n| n.ice.fill(6.0)).stop, Some(Stop::Ice));
        assert_eq!(go(&cv, &|n| n.ice.fill(12.0)).stop, None);
        // a river one cell wide is never stepped across unseen, straight or slanting
        for slant in [0, 1] {
            let mut thin = land(|_, _| 500.0);
            for j in 0..N {
                let i = 50 + slant * (j / 2);
                thin.w[j * N + i.min(N - 1)] = 2;
            }
            assert_eq!(go(&thin, &|_| ()).fords, 1, "slant {slant}");
        }
        // a brook beside a river does not hide it
        let mut both = land(|_, _| 500.0);
        across(&mut both, 1, 88);
        across(&mut both, 2, 90);
        let w = go(&both, &|n| {
            for (k, f) in n.fords.iter_mut().enumerate() {
                if let Some(f) = f.as_mut().filter(|_| k % N < 90) {
                    (f.state, f.minutes) = (State::Over, 0.0);
                }
            }
        });
        assert_eq!(w.fords, 1);
        // a river: waded, too strong in flood, walked over once it is frozen
        across(&mut cv, 2, 90);
        let w = go(&cv, &|_| ());
        let f = w.points.iter().find_map(|p| p.ford).unwrap();
        assert!(w.stop.is_none() && w.fords == 1 && f.minutes > 5.0);
        let flood = |n: &mut Now| {
            let blocked = |f: &mut Ford| f.state = State::Blocked;
            n.fords.iter_mut().flatten().for_each(blocked);
        };
        assert_eq!(go(&cv, &flood).stop, Some(Stop::River));
        let frozen = go(&cv, &|n| {
            flood(n);
            n.ice.fill(20.0);
        });
        assert!(frozen.stop.is_none() && frozen.fords == 0);
    }

    /// Asking again on the way: the plan stays the same while nothing new is known, and changes
    /// once a lake shows across it.
    #[test]
    fn the_plan_is_kept_until_something_better_is_known() {
        let (mut cv, r) = (
            land(|i, j| 20.0 * (i as f64 / 9.0).sin() + j as f64),
            rules(),
        );
        let a = ask(&[[3.41, 2.41]]);
        let w = way(&cv, &r, None, &a).unwrap();
        let p = &w.points[20];
        let again = Ask {
            at: [p.x, p.y],
            plan: w.plan.clone(),
            walked: w.plan[..18].to_vec(),
            ..a
        };
        let q = way(&cv, &r, None, &again).unwrap();
        assert_eq!(q.plan[4..], w.plan[w.plan.len() - q.plan.len() + 4..]);
        for j in 0..N {
            for i in 100..104 {
                let k = j * N + i;
                if w.plan.contains(&k) {
                    (0..3).for_each(|b| cv.w[(j + b - 1) * N + i] = 3);
                }
            }
        }
        let n = way(&cv, &r, None, &again).unwrap();
        assert!(n.stop.is_none() && n.plan != q.plan);
    }

    /// A river that bends across the way: along the bank over known ground, waded where nobody
    /// knows of it, and where the player's point is on the other side.
    #[test]
    fn a_known_river_is_followed_on_its_bank_when_there_is_room() {
        let (mut cv, r) = (land(|_, _| 500.0), rules());
        // straight down the map, and one bend over the way
        for j in 0..N {
            let bend = (12.0 - (j as f64 - 100.0).abs()).max(0.0) as usize;
            let last = (12.0 - (j as f64 - 99.0).abs()).max(0.0) as usize;
            for i in 105 - bend.max(last)..=105 - bend.min(last) {
                cv.w[j * N + i] = 1;
            }
        }
        let go = |to: [f64; 2], known: Option<&[u8]>| {
            let a = Ask {
                at: [2.01, 0.41],
                from: [2.01, 0.41],
                ..ask(&[to])
            };
            let w = way(&cv, &r, known, &a).unwrap();
            assert!(w.stop.is_none());
            let aside = w.points.iter().map(|p| 2.01 - p.x).fold(0.0, f64::max);
            (w.fords, aside > 0.12)
        };
        let seen: Vec<u8> = (0..N * N).map(|k| u8::from(k / N < 60)).collect();
        assert_eq!(go([2.01, 3.61], None), (0, true));
        assert_eq!(go([2.41, 3.61], None).0, 1);
        // (what nobody has seen is not announced: the way goes through the bend)
        assert_eq!(go([2.01, 3.61], Some(&seen)), (0, false));
    }

    /// Hills never seen are told about as they turn out to be, not as if they were flat.
    #[test]
    fn unseen_ground_is_told_like_the_ground_seen() {
        // hills to walk among, and ridges that cannot be walked round
        for (up, over) in [(30.0, 30.0), (40.0, 15.0), (60.0, 0.0)] {
            let hills = |i: usize, j: usize| {
                up * (i as f64 / 5.0).sin() + over * (j as f64 / 5.0).cos() + 500.0
            };
            let (cv, r) = (land(hills), rules());
            let a = ask(&[[3.41, 2.41]]);
            let near: Vec<u8> = (0..N * N).map(|k| u8::from(k % N < 60)).collect();
            let real = end(&way(&cv, &r, None, &a).unwrap()).hours;
            let told = end(&way(&cv, &r, Some(&near), &a).unwrap()).hours;
            let far = real / told;
            assert!((0.7..1.5).contains(&far), "{up} {over}: {far}");
        }
    }

    /// On the sandbox's map: from the start down the valley, within a sensible time, on ground
    /// that can be walked; and no walk leaves the highest summit.
    #[test]
    fn the_test_map_can_be_walked() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let cv = Cover::read(&root.join("data/sandbox/testmap"), None).unwrap();
        let r = rules();
        let go = |at: [f64; 2], to: [f64; 2]| {
            let a = Ask {
                at,
                from: at,
                ..ask(&[to])
            };
            way(&cv, &r, None, &a).unwrap()
        };
        let w = go([77.19, 84.71], [78.9, 84.2]);
        assert!(end(&w).m > 200.0 && end(&w).hours > end(&w).m / 8000.0);
        let now = plain(&cv, &r);
        let g = Ground::new(&cv, &now, &r, None, 6.0);
        for p in &w.points {
            let k = g.cell([(p.x - cv.x0) * 50.0, (p.y - cv.y0) * 50.0]);
            assert!(g.wall[k].is_none(), "{p:?}");
        }
        let s = go([73.15, 80.25], [73.9, 80.6]);
        assert_eq!(s.stop, Some(Stop::Cliff)); // (cliffs all round it: to be climbed)
    }
}
