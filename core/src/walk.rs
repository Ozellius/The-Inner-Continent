//! Moving on foot (design, Movement, Click to move): from one point to the next in a straight
//! line, shifting sideways inside a wandering zone to the ground that tires least, with its time
//! and its effort. The walker always moves forward and looks for no way through: a cliff, a lake,
//! a river too strong or a gorge without banks ends the walk, unless a step aside just ahead is
//! enough. Finding the way, point by point, is the player's (user, 24 Dec, TRANSMISSION 553).
//! What the explorer does not know counts as average ground, neither a short cut nor a wall.
//!
//! The moment counts too (`Now`): streams are waded by the rules of `ford`, lakes and rivers are
//! crossed on thick ice, snow and darkness slow the walk (user, 24 Dec, TRANSMISSION 548).

use crate::ford::{Ford, State, is_stream};
use crate::mapdraw::Cover;
use crate::worldgen::cover::G_SNOW;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

/// Side of a cell, m.
pub(crate) const CELL: f64 = 20.0;

pub(crate) fn table(root: &Path, name: &str) -> Result<Vec<Value>, String> {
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
    /// The names of the grounds and of the plant covers.
    names: [Vec<String>; 2],
    /// The bed each ground gives a stream (its number in `beds`), and the factor of each bed.
    grounds: Vec<usize>,
    beds: Vec<(String, f64)>,
    /// The numbers the search reads at every step.
    often: Often,
    pub paths: crate::paths::Rules,
    pub cairns: crate::cairn::Rules,
}

struct Often {
    walk: f64,
    steep: f64,
    cliff: f64,
    up: f64,
    down: f64,
    turn: f64,
    foresee: f64,
    corridor: f64,
    slowest: f64,
    slope_slows: f64,
    ground_slows: f64,
    snow_free: f64,
    snow_deep: f64,
    snow_slowest: f64,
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
            turn: n("turn_cost")? / CELL,
            foresee: n("foresee")?,
            corridor: n("corridor")?,
            slowest: n("slowest")?,
            slope_slows: n("slope_slows")?,
            ground_slows: n("ground_slows")?,
            snow_free: n("snow_free")?,
            snow_deep: n("snow_deep")?,
            snow_slowest: n("snow_slowest")?,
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
        let paths = crate::paths::Rules::load(root, &n)?;
        let named = |t: &str| -> Result<Vec<String>, String> {
            let name = |v: &Value| v["name"].as_str().unwrap_or("").to_string();
            Ok(table(root, t)?.iter().map(name).collect())
        };
        Ok(Rules {
            names: [
                named("world/ground_types.json")?,
                named("world/vegetation_types.json")?,
            ],
            often,
            paths,
            cairns: crate::cairn::Rules::load(root)?,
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
    /// Minutes of the world's clock that an action done standing takes, by its length in minutes:
    /// such actions pass faster than the clock (design, Action time).
    pub fn action(&self, minutes: f64) -> f64 {
        let real = minutes * self.get("action_seconds");
        real.clamp(self.get("action_least"), self.get("action_most")) / 60.0
            * self.get("game_speed")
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
    /// Where the map draws a cliff (`crag::crags`).
    pub crags: Vec<u32>,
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
    /// The paths worn into the ground, as they are that day.
    pub paths: crate::paths::Trod,
    /// The gullies of the map (`gullies`), whatever the moment.
    pub gully: Vec<bool>,
    /// The cells of the world's border; empty where there is none.
    pub edge: Vec<bool>,
    /// The cells of the natural bridges one can cross (`bridges`).
    pub deck: Vec<usize>,
    /// The streams as the map draws them, whatever the moment.
    pub streams: std::sync::Arc<crate::streams::Streams>,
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
    /// What makes the step to here tiring: the main cause, then another nearly as strong (their
    /// numbers in `Way::causes`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub why: Vec<usize>,
}

/// Ground that stops the walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stop {
    Cliff,
    Water,
    Gorge,
    /// A river too deep or too strong to wade.
    River,
    /// Ice too thin to carry a walker.
    Ice,
    /// The world's border, which nobody enters.
    Edge,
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
    /// How far the first leg is on known ground, m.
    pub sure: f64,
    /// The causes the points name: `climb`, `steep climb`, `descent`, `steep descent`, `snow`,
    /// `ford`, or the name of a ground or a plant cover.
    pub causes: Vec<String>,
}

/// Lays the natural bridges that can be crossed over the ground (RC2; user, 31 Dec): each its two
/// ends (km) and the height of its top (m). Its cells, from the open ground at one end to that at
/// the other, are dry ground as high as the bridge. Gives them.
pub fn bridges(cv: &mut Cover, crags: &mut [u32], all: &[([[f64; 2]; 2], f64)]) -> Vec<usize> {
    /// The ground one walks onto it from: within so many cells of its end, so many m higher or
    /// lower.
    const NEAR: i64 = 2;
    const LEVEL: f64 = 12.0;
    let n = cv.n as i64;
    let mut deck = Vec::new();
    for &(ends, top) in all {
        let shore = |p: [f64; 2]| -> Option<[i64; 2]> {
            let [x, y] = [p[0] - cv.x0, p[1] - cv.y0].map(|v| (v * 1000.0 / CELL).floor() as i64);
            let open = |&[i, j]: &[i64; 2]| {
                let k = (j * n + i) as usize;
                (0..n).contains(&i)
                    && (0..n).contains(&j)
                    && cv.w[k] == 0
                    && crags[k] == 0
                    && (f64::from(cv.e[k]) * 1000.0 - top).abs() <= LEVEL
            };
            (y - NEAR..=y + NEAR)
                .flat_map(|j| (x - NEAR..=x + NEAR).map(move |i| [i, j]))
                .filter(open)
                .min_by_key(|&[i, j]| (i - x).pow(2) + (j - y).pow(2))
        };
        let (Some(a), Some(b)) = (shore(ends[0]), shore(ends[1])) else {
            continue;
        };
        let steps = (b[0] - a[0]).abs().max((b[1] - a[1]).abs());
        for s in 0..=steps {
            let at = |c: usize| {
                let t = s as f64 / steps.max(1) as f64;
                (a[c] as f64 + (b[c] - a[c]) as f64 * t).round() as i64
            };
            deck.push((at(1) * n + at(0)) as usize);
        }
        for &k in &deck[deck.len() - (steps as usize + 1)..] {
            (cv.w[k], cv.e[k], crags[k]) = (0, (top / 1000.0) as f32, 0);
        }
    }
    deck
}

/// The cells of a gully between rock walls: climbed straight, without switchbacks.
pub fn gullies(cv: &Cover, r: &Rules) -> Vec<bool> {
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
    let steep: Vec<f64> = (0..n * n)
        .map(|k| {
            let g = grad(k);
            g.0.hypot(g.1)
        })
        .collect();
    let near = r.get("wall_near") / 1000.0;
    (0..n * n)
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
        .collect()
}

/// The ground as the walker reads it.
struct Ground<'a> {
    cv: &'a Cover,
    r: &'a Rules,
    n: usize,
    /// Share of the speed the snow leaves.
    snow: Vec<f64>,
    /// What stops a walker at each cell, once known. Of a cliff only what is drawn does
    /// (`crags`): here are the cells that are mostly one.
    wall: Vec<Option<Stop>>,
    crags: &'a [u32],
    ford: Vec<bool>,
    /// The cell whose ground and plants each cell is walked like: its own, but for the streams.
    like: Vec<u32>,
    gully: &'a [bool],
    known: Option<&'a [u8]>,
    paths: &'a crate::paths::Trod,
    /// The ground nobody has seen: planner's cost, effort and hours of a metre.
    mean: [f64; 3],
}

impl<'a> Ground<'a> {
    fn new(
        cv: &'a Cover,
        now: &'a Now,
        r: &'a Rules,
        known: Option<&'a [u8]>,
        base: f64,
    ) -> Ground<'a> {
        let n = cv.n;
        let still = |k: usize| matches!(cv.w[k], 3 | 4 | 6 | 7);
        // (a frozen stream is walked over like ground)
        let ford: Vec<bool> = (0..n * n)
            .map(|k| is_stream(cv.w[k]) && f64::from(now.ice[k]) < now.river_ice)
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
        // only the cliffs the map draws are walls, however steep the other ground (user, 24 Dec)
        let rock: Vec<bool> = (crate::crag::shares(&now.crags).into_iter())
            .map(|c| f64::from(c) >= r.often.cliff * 255.0)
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
                if now.edge.get(k) == Some(&true) {
                    Some(Stop::Edge)
                } else if still(k) && ice < now.ice_walk {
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
        // (a bridge passes over the water and between the walls)
        for &k in &now.deck {
            wall[k] = None;
        }
        let mut g = Ground {
            cv,
            snow,
            r,
            n,
            wall,
            crags: &now.crags,
            ford,
            like: Vec::new(),
            gully: &now.gully,
            known,
            paths: &now.paths,
            mean: [1.25, 1.5, 1.5 / base / 1000.0],
        };
        g.like = g.banks();
        g.mean = g.average(base);
        g
    }

    /// A stream is no clear lane through the forest: its cell of 20 m holds the banks too, which
    /// are walked like the land beside it wherever that is harder than the bed (user, 29 Dec,
    /// TRANSMISSION 589; until the map has real sand banks). A frozen stream is open.
    fn banks(&self) -> Vec<u32> {
        /// How far the land beside a wide river is looked for, cells.
        const BESIDE: usize = 5;
        let n = self.n;
        let hard = |k: usize| {
            let g = self.r.weight[usize::from(self.cv.g[k])];
            self.overgrown(k) / if g > 0.0 { g } else { 1.0 }
        };
        let land = |k: usize| self.cv.w[k] == 0 && self.wall[k].is_none();
        (0..n * n)
            .map(|k| {
                if !self.ford[k] {
                    return k as u32;
                }
                let (i, j) = (k % n, k / n);
                let beside = (1..=BESIDE).find_map(|r| {
                    let mut all: Vec<usize> = (j.saturating_sub(r)..=(j + r).min(n - 1))
                        .flat_map(|y| {
                            (i.saturating_sub(r)..=(i + r).min(n - 1)).map(move |x| y * n + x)
                        })
                        .filter(|&q| land(q))
                        .collect();
                    all.sort_by(|&a, &b| hard(a).total_cmp(&hard(b)));
                    all.get(all.len() / 2).copied()
                });
                beside.filter(|&q| hard(q) > hard(k)).unwrap_or(k) as u32
            })
            .collect()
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

    /// What is known to stop a walker at a cell, whatever the place in it: anything but a cliff.
    fn stops(&self, k: usize) -> Option<Stop> {
        self.wall[k].filter(|&s| s != Stop::Cliff && self.knows(k))
    }

    /// Whether a cliff is drawn at a point, on ground that is known.
    fn sheer(&self, p: [f64; 2]) -> bool {
        crate::crag::on(self.crags, self.n, p) && self.knows(self.cell(p))
    }

    /// What is known to stop a walker at a point.
    fn stops_at(&self, p: [f64; 2]) -> Option<Stop> {
        (self.stops(self.cell(p))).or_else(|| self.sheer(p).then_some(Stop::Cliff))
    }

    /// Effort and hours of one metre walked onto a cell, at a slope.
    fn metre(&self, k: usize, s: f64, base: f64) -> (f64, f64) {
        let r = self.r;
        let w = self.weight(k);
        let v = self.plants(k);
        let effort = self.effort(k, s);
        // Tobler's hiking function, fastest on a gentle way down, brought to `base` on the flat;
        // slopes, grounds and plants slow the walk less than they tire (user, 27 Dec)
        let fast = self.path(k).map_or(1.0, |l| l.speed);
        let slope = (-r.often.slope_slows * ((s + 0.05).abs() - 0.05)).exp();
        let ground = 1.0 - (1.0 - w / self.snow[k] / v) * r.often.ground_slows;
        let kmh = base * slope * ground * self.snow[k] * fast;
        (effort, 1.0 / 1000.0 / kmh.max(r.often.slowest))
    }

    /// Metres of easy walking that one metre onto a cell costs, at a slope.
    fn effort(&self, k: usize, s: f64) -> f64 {
        let o = &self.r.often;
        let climb = if s > 0.0 { o.up } else { o.down };
        let fast = self.path(k).map_or(1.0, |l| l.speed);
        self.slope_effort(s) * self.plants(k) / self.weight(k) / fast + climb * s.abs()
    }

    /// What a metre onto a cell costs beyond a metre of easy walking, cause by cause.
    fn causes(&self, k: usize, s: f64) -> [(String, f64); 4] {
        let r = self.r;
        let o = &r.often;
        let steep = if s.abs() >= r.get("slope_told") {
            "steep "
        } else {
            ""
        };
        let (way, climb) = if s > 0.0 {
            ("climb", o.up)
        } else {
            ("descent", o.down)
        };
        let slope = self.slope_effort(s);
        let plants = slope * self.plants(k);
        let ground = plants / (self.weight(k) / self.snow[k]);
        let like = self.like[k] as usize;
        let named = |t: usize, id: u8| r.names[t][usize::from(id)].clone();
        [
            (format!("{steep}{way}"), slope - 1.0 + climb * s.abs()),
            (named(1, self.cv.v[like]), plants - slope),
            (named(0, self.cv.g[like]), ground - plants),
            ("snow".into(), ground / self.snow[k] - ground),
        ]
    }

    /// The path of a cell, where there is one and it is known.
    fn path(&self, k: usize) -> Option<&'a crate::paths::Level> {
        let l = self.paths.at(k);
        (l > 0 && self.knows(k)).then(|| &self.r.paths.levels[l - 1])
    }

    /// How much the plants of a cell slow the walker: a path takes most of it away.
    fn plants(&self, k: usize) -> f64 {
        let full = self.overgrown(self.like[k] as usize) - 1.0;
        1.0 + full * self.path(k).map_or(1.0, |l| 1.0 - l.eased)
    }

    /// The same without a path, by what grows there.
    fn overgrown(&self, k: usize) -> f64 {
        1.0 + self.r.plants[usize::from(self.cv.v[k])] * f64::from(self.cv.vd[k]) / 255.0
    }

    /// What stops a walker on a short straight stretch, if anything known does.
    fn met(&self, p: [f64; 2], q: [f64; 2]) -> Option<Stop> {
        let stop = self.first(p, q)?;
        // along a path one walks on the path itself (`onto_paths`), so close by a wall it is
        // the path that counts
        let dir = [0, 1].map(|c| q[c] - p[c]);
        if let (Some(a), Some(b)) = (self.paths.onto(p, dir), self.paths.onto(q, dir)) {
            return self.first(a, b);
        }
        Some(stop)
    }

    /// The first thing that stops a walker between two points.
    fn first(&self, p: [f64; 2], q: [f64; 2]) -> Option<Stop> {
        let cell = self.passed(p, q).into_iter().find_map(|k| self.stops(k));
        cell.or_else(|| {
            // (a point every 2 m: no small square of a cliff is stepped over)
            let parts = ((q[0] - p[0]).hypot(q[1] - p[1]) * 10.0).ceil().max(1.0);
            (1..=parts as usize)
                .map(|i| i as f64 / parts)
                .any(|t| self.sheer([0, 1].map(|c| p[c] + (q[c] - p[c]) * t)))
                .then_some(Stop::Cliff)
        })
    }

    fn shut(&self, p: [f64; 2], q: [f64; 2]) -> bool {
        self.met(p, q).is_some()
    }

    /// Share of the speed the ground of a cell leaves, under its snow; the ice of a lake is as
    /// slow as snow and ice on land.
    fn weight(&self, k: usize) -> f64 {
        let g = if matches!(self.cv.w[k], 3 | 6 | 7) {
            G_SNOW
        } else {
            self.cv.g[self.like[k] as usize]
        };
        let w = self.r.weight[usize::from(g)];
        let w = if w > 0.0 { w } else { 1.0 };
        // (a path is firm and clear; the snow lies on it as beside it)
        let w = w + (1.0 - w).max(0.0) * self.path(k).map_or(0.0, |l| l.eased);
        w * self.snow[k]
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
            let both = |f: &dyn Fn(usize) -> bool| f(a) && f(b);
            if a != k && b != k && (both(&|c| self.ford[c]) || both(&|c| self.stops(c).is_some())) {
                out.push(a);
            }
            out.push(k);
            last = k;
        }
        out
    }

    /// The stream waded at a point where one is drawn: its cell, or the nearest beside it that
    /// holds the hardest; none on a bridge, over ice, or where it is stepped over.
    fn wades(&self, now: &Now, p: [f64; 2]) -> Option<(usize, Ford)> {
        let own = self.cell(p);
        if now.deck.contains(&own) {
            return None;
        }
        let at = |k: usize| Some((k, now.fords[k].filter(|_| self.ford[k])?));
        let found = at(own).or_else(|| {
            let beside = crate::look::around(self.cv, own, 1).filter_map(at);
            beside.max_by(|a, b| a.1.minutes.total_cmp(&b.1.minutes))
        });
        found.filter(|(_, f)| f.state != State::Over)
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

/// The sideways moves of a slice, each way: up to twice its length, so that a slope of twice
/// what one can walk is still crossed at a slant.
const SIDE: usize = 4;
const MOVES: usize = 2 * SIDE + 1;

/// The ground of one leg cut into slices across the straight line (design, Click to move): the
/// walker shifts sideways a little at each slice, inside the wandering zone, and always moves
/// forward, so this never becomes a search for a way through.
struct Zone<'a> {
    g: &'a Ground<'a>,
    /// Ends of the leg, cells from the corner, and the directions along and across it.
    a: [f64; 2],
    b: [f64; 2],
    along: [f64; 2],
    /// Slices, their length, the distance between two places across one, places each side.
    n: usize,
    ds: f64,
    dl: f64,
    half: usize,
    /// Half the width of the wandering zone in the middle of the leg, cells.
    widest: f64,
    /// The mean fatigue of a cell of the zone that can be walked: what the ground that stops a
    /// walker counts for, so that it neither draws the way nor pushes it off.
    even: f64,
    /// For each slice, place across it and move from there: the fatigue to the end of the leg,
    /// whatever stands in the way.
    rest: Vec<f32>,
}

impl<'a> Zone<'a> {
    fn new(g: &'a Ground<'a>, a: [f64; 2], b: [f64; 2]) -> Zone<'a> {
        let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-6);
        let n = long.round().max(1.0) as usize;
        let ds = long / n as f64;
        let dl = 2.0 * ds / SIDE as f64;
        // (a path close by is within reach of a short leg too)
        let reach = g.r.paths.merge;
        let near = long > 2.0 * reach && g.paths.near(a, b, reach);
        let widest = (g.r.often.corridor / 2.0 * long).max(if near { reach } else { 0.0 });
        let half = (widest / dl) as usize + 1;
        let mut z = Zone {
            g,
            a,
            b,
            along: [(b[0] - a[0]) / long, (b[1] - a[1]) / long],
            n,
            ds,
            dl,
            half,
            widest,
            even: 1.0,
            rest: Vec::new(),
        };
        let wide = z.wide();
        let (mut sum, mut far) = (0.0, 0.0);
        for (i, j) in (0..n).flat_map(|i| (0..wide).map(move |j| (i, j))) {
            let Some(q) = z.to(i, j, SIDE).filter(|_| z.inside(i, j)) else {
                continue;
            };
            let (p, q) = (z.at(i, j), z.at(i + 1, q));
            if !g.shut(p, q) {
                sum += z.fatigue(p, q);
                far += (q[0] - p[0]).hypot(q[1] - p[1]);
            }
        }
        if far > 0.0 {
            z.even = sum / far;
        }
        z.rest = vec![f32::INFINITY; (n + 1) * wide * MOVES];
        for i in (0..n).rev() {
            for j in 0..wide {
                if !z.inside(i, j) {
                    continue;
                }
                for m in 0..MOVES {
                    if let Some(q) = z.to(i, j, m) {
                        let c = z.fatigue(z.at(i, j), z.at(i + 1, q)) + z.after(i + 1, q, m);
                        z.rest[(i * wide + j) * MOVES + m] = c as f32;
                    }
                }
            }
        }
        z
    }

    fn wide(&self) -> usize {
        2 * self.half + 1
    }

    /// A place of a slice, cells from the corner.
    fn at(&self, i: usize, j: usize) -> [f64; 2] {
        if i == self.n {
            return self.b;
        }
        let (u, v) = (i as f64 * self.ds, self.across(j));
        [
            self.a[0] + u * self.along[0] - v * self.along[1],
            self.a[1] + u * self.along[1] + v * self.along[0],
        ]
    }

    fn across(&self, j: usize) -> f64 {
        (j as f64 - self.half as f64) * self.dl
    }

    /// The wandering zone: a share of the length, narrowing to a point at both ends.
    fn inside(&self, i: usize, j: usize) -> bool {
        let t = i as f64 / self.n as f64;
        self.across(j).abs() <= self.widest * (4.0 * t * (1.0 - t)).sqrt() + 1e-9
    }

    /// The place a move leads to on the next slice, if it stays in the zone.
    fn to(&self, i: usize, j: usize, m: usize) -> Option<usize> {
        let q = (j + m).checked_sub(SIDE)?;
        (q < self.wide() && self.inside(i + 1, q)).then_some(q)
    }

    /// The angle of a move to the straight line, radians.
    fn angle(&self, m: usize) -> f64 {
        ((m as f64 - SIDE as f64) * self.dl / self.ds).atan()
    }

    /// Turning costs, a sharp turn far more than two gentle ones.
    fn turn(&self, from: f64, m: usize, k: usize) -> f64 {
        let t = (self.angle(m) - from) / std::f64::consts::FRAC_PI_8;
        let gully = if self.g.gully[k] { 4.0 } else { 1.0 };
        self.g.r.often.turn * t * t * gully
    }

    /// The least fatigue from a place one came to by a move.
    fn after(&self, i: usize, j: usize, m: usize) -> f64 {
        if i == self.n {
            return 0.0;
        }
        let (k, from) = (self.g.cell(self.at(i, j)), self.angle(m));
        let row = &self.rest[(i * self.wide() + j) * MOVES..][..MOVES];
        (0..MOVES)
            .map(|q| f64::from(row[q]) + self.turn(from, q, k))
            .fold(f64::INFINITY, f64::min)
    }

    /// The fatigue of a stretch, in cells of easy ground. What stops a walker plays no part:
    /// finding the way round a cliff, a lake or a river is the player's (user, 24 Dec).
    fn fatigue(&self, p: [f64; 2], q: [f64; 2]) -> f64 {
        let g = self.g;
        let mid = [0, 1].map(|c| (p[c] + q[c]) / 2.0);
        let part = |p: [f64; 2], q: [f64; 2]| {
            let far = (q[0] - p[0]).hypot(q[1] - p[1]);
            let (k, o) = (g.cell(q), g.cell(p));
            if !(g.knows(k) && g.knows(o)) || far < 1e-9 {
                return far * g.mean[1];
            }
            if g.wall[k].is_some() || g.wall[o].is_some() {
                return far * self.even;
            }
            let e = g.effort(k, (g.height(q) - g.height(p)) / (far * CELL));
            // no two places are quite alike, so a way over even ground still wanders a little
            // (and a path draws the walker who goes about its way: user, November)
            let draw = g.path(k).map_or(1.0, |l| l.choice);
            far * e * draw * (0.94 + 0.12 * rough(k))
        };
        part(p, mid) + part(mid, q)
    }

    /// The way from where one stands, heading `from` (radians to the straight line): the least
    /// fatigue, with a step aside for what stops a walker only where it shows just ahead.
    fn walk(&self, here: [f64; 2], from: Option<f64>) -> Vec<[f64; 2]> {
        let (dx, dy) = (here[0] - self.a[0], here[1] - self.a[1]);
        let u = dx * self.along[0] + dy * self.along[1];
        let v = dy * self.along[0] - dx * self.along[1];
        let mut line = vec![here];
        let mut i = ((u / self.ds + 0.4).floor().max(0.0) as usize + 1).min(self.n);
        let mut from = from;
        // onto the next slice: any place near enough, or the nearest there is
        let ahead = (i as f64 * self.ds - u).max(0.4 * self.ds);
        let ok = |j: &usize| i < self.n && self.inside(i, *j);
        let near = |j: &usize| (self.across(*j) - v).abs() <= 2.0 * ahead + 1e-6;
        let first = |keep: &dyn Fn(&usize) -> bool| {
            (0..self.wide())
                .filter(ok)
                .filter(keep)
                .map(|j| {
                    let a = ((self.across(j) - v) / ahead).atan();
                    let m = (a.tan() * self.ds / self.dl).round() + SIDE as f64;
                    let m = m.clamp(0.0, MOVES as f64 - 1.0) as usize;
                    let t = from.map_or(0.0, |f| self.turn(f, m, self.g.cell(here)));
                    let q = self.at(i, j);
                    let shut = if self.g.shut(here, q) { 1e6 } else { 0.0 };
                    let c = self.fatigue(here, q) + t + self.after(i, j, m) + shut;
                    (c, j, m)
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
        };
        let Some((_, mut j, m)) = first(&near).or_else(|| first(&|_| true)) else {
            line.push(self.b);
            return line;
        };
        line.push(self.at(i, j));
        from = Some(self.angle(m));
        let foresee = (self.g.r.often.foresee / CELL / self.ds).round() as usize;
        while i < self.n {
            let turn = from.unwrap_or(0.0);
            let k = self.g.cell(self.at(i, j));
            let best = |cost: &dyn Fn(usize) -> f64| {
                (0..MOVES)
                    .map(|m| (cost(m) + self.turn(turn, m, k), m))
                    .filter(|c| c.0.is_finite())
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|c| c.1)
            };
            let free = self.clear(i, j, foresee);
            let blind = |m: usize| f64::from(self.rest[(i * self.wide() + j) * MOVES + m]);
            // (shut off just ahead: on, up to what stops the walk)
            let Some(m) = best(&|m| free[m]).or_else(|| best(&blind)) else {
                break;
            };
            let Some(q) = self.to(i, j, m) else { break };
            (i, j, from) = (i + 1, q, Some(self.angle(m)));
            line.push(self.at(i, j));
        }
        line
    }

    /// The least fatigue of each move from a place when nothing may stop the walk over the next
    /// slices.
    fn clear(&self, i: usize, j: usize, slices: usize) -> [f64; MOVES] {
        let end = (i + slices).min(self.n);
        let (lo, wide) = (j.saturating_sub(SIDE * slices), 2 * SIDE * slices + 1);
        let mut next: Vec<f64> = Vec::new();
        let mut out = [f64::INFINITY; MOVES];
        for s in (i..end).rev() {
            let reach = SIDE * (s - i);
            let mut row = vec![f64::INFINITY; wide * MOVES];
            for q in j.saturating_sub(reach)..=(j + reach).min(self.wide() - 1) {
                if !self.inside(s, q) {
                    continue;
                }
                for m in 0..MOVES {
                    let Some(t) = self.to(s, q, m) else { continue };
                    let (p, o) = (self.at(s, q), self.at(s + 1, t));
                    if self.g.shut(p, o) {
                        continue;
                    }
                    let then = if s + 1 == end {
                        self.after(s + 1, t, m)
                    } else {
                        let k = self.g.cell(o);
                        (0..MOVES)
                            .map(|x| next[(t - lo) * MOVES + x] + self.turn(self.angle(m), x, k))
                            .fold(f64::INFINITY, f64::min)
                    };
                    row[(q - lo) * MOVES + m] = self.fatigue(p, o) + then;
                }
            }
            if s == i {
                out.copy_from_slice(&row[(j - lo) * MOVES..][..MOVES]);
            }
            next = row;
        }
        if slices == 0 {
            let row = &self.rest[(i * self.wide() + j) * MOVES..][..MOVES];
            out = std::array::from_fn(|m| f64::from(row[m]));
        }
        out
    }
}

/// A number from 0 to 1 that belongs to a cell.
fn rough(k: usize) -> f64 {
    let mut h = (k as u32).wrapping_mul(0x9e37_79b1) ^ 0x5bd1_e995;
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    f64::from(h ^ (h >> 13)) / f64::from(u32::MAX)
}

/// A line in steps of a cell at most, up to what stops the walk on it.
fn until_stopped(g: &Ground, line: &[[f64; 2]]) -> (Vec<[f64; 2]>, Option<Stop>) {
    let mut out = vec![line[0]];
    // (from a cliff one is already on, one may climb off it)
    let mut free = g.stops_at(line[0]).is_none();
    for w in line.windows(2) {
        let (p, q) = (w[0], w[1]);
        let on = |t: f64| [0, 1].map(|c| p[c] + (q[c] - p[c]) * t);
        let parts = ((q[0] - p[0]).hypot(q[1] - p[1]) - 1e-9).ceil().max(1.0) as usize;
        for s in 0..parts {
            let (a, b) = (s as f64 / parts as f64, (s + 1) as f64 / parts as f64);
            let mut last = a;
            for e in 1..=8 {
                let t = a + (b - a) * f64::from(e) / 8.0;
                let stop = g.met(on(last), on(t));
                if free && stop.is_some() {
                    if last > a {
                        out.push(on(last));
                    }
                    return (out, stop);
                }
                free |= g.stops_at(on(t)).is_none();
                last = t;
            }
            out.push(on(b));
        }
    }
    (out, None)
}

/// The way of one leg from where the walker stands, and what stops it.
fn leg(
    g: &Ground,
    ask: &Ask,
    from: [f64; 2],
    here: [f64; 2],
    to: [f64; 2],
    first: bool,
) -> (Vec<[f64; 2]>, Option<Stop>) {
    let long = (to[0] - from[0]).hypot(to[1] - from[1]);
    if ask.straight || long < 1.0 {
        return until_stopped(g, &[here, to]);
    }
    let z = Zone::new(g, from, to);
    let heading = ask.heading.filter(|_| first).map(|h| {
        let (u, v) = (
            h[0] * z.along[0] + h[1] * z.along[1],
            h[1] * z.along[0] - h[0] * z.along[1],
        );
        v.atan2(u.max(1e-9))
    });
    let (line, stop) = until_stopped(g, &z.walk(here, heading));
    (onto_paths(g, ease(g, line)), stop)
}

/// The line walked, brought onto the paths it runs along, so that it follows the very line drawn
/// on the map; its ends stay.
fn onto_paths(g: &Ground, mut p: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    for i in 1..p.len().saturating_sub(1) {
        let dir = [0, 1].map(|c| p[i + 1][c] - p[i - 1][c]);
        if let Some(q) = g.paths.onto(p[i], dir)
            && g.knows(g.cell(q))
            && !g.shut(p[i - 1], q)
            && !g.shut(q, p[i + 1])
        {
            p[i] = q;
        }
    }
    p
}

/// The line walked, eased so that it does not follow the slices, never onto ground that stops a
/// walker.
fn ease(g: &Ground, mut p: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    for _ in 0..3 {
        let q = p.clone();
        for i in 1..p.len().saturating_sub(1) {
            let m = [0, 1].map(|c| (q[i - 1][c] + 2.0 * q[i][c] + q[i + 1][c]) / 4.0);
            if !g.shut(p[i - 1], m) && !g.shut(m, p[i + 1]) {
                p[i] = m;
            }
        }
    }
    p
}

/// The line walked, with the points where it meets a stream that has to be waded and the cell that
/// says how. Before each a point at the bank, so that the time of the crossing goes by in the water.
fn over_water(g: &Ground, now: &Now, line: &[[f64; 2]]) -> Vec<([f64; 2], Option<usize>)> {
    /// Nearer than this is the same point, m.
    const SAME: f64 = 0.01;
    let mut out = vec![(line[0], None)];
    for w in line.windows(2) {
        let (p, q) = (w[0], w[1]);
        let long = (q[0] - p[0]).hypot(q[1] - p[1]) * CELL;
        let on = |m: f64| [0, 1].map(|c| p[c] + (q[c] - p[c]) * m / long);
        let mut last = 0.0;
        for m in now.streams.met(p, q).into_iter().map(|t| t * long) {
            // (at the very start: waded at the end of the step before)
            let Some((k, f)) = g.wades(now, on(m)).filter(|_| m >= SAME) else {
                continue;
            };
            let bank = m - (f.width / 2.0).max(1.0);
            if bank > last + 1.0 {
                out.push((on(bank), None));
            }
            let end = long - m < SAME;
            out.push((if end { q } else { on(m) }, Some(k)));
            last = if end { long } else { m };
        }
        if last < long || long == 0.0 {
            out.push((q, None));
        }
    }
    out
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
        now.crags.len(),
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
        why: Vec::new(),
    };
    let mut out = Way {
        points: vec![start],
        ends: Vec::new(),
        stop: None,
        up: 0.0,
        down: 0.0,
        fords: 0,
        sure: 0.0,
        causes: Vec::new(),
    };
    // the stream one is in, and the point where its crossing is counted (none for one stepped
    // over, or the water one already stands in)
    let mut wet: Option<(Option<usize>, f64)> = None;
    if g.ford[g.cell(here)] && !now.streams.near(g.cell(here)) {
        wet = Some((None, f64::INFINITY));
    }
    for (i, &to) in ask.to.iter().enumerate() {
        let to = cells(to);
        let (line, stop) = leg(&g, ask, from, here, to, i == 0);
        for w in over_water(&g, now, &line).windows(2) {
            let ((p, _), (q, water)) = (w[0], w[1]);
            let m = (q[0] - p[0]).hypot(q[1] - p[1]) * CELL;
            if m < 0.005 {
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
            let trodden = g.path(k).map_or(0.0, |l| l.night);
            h /= now.pace(now.hour + last.hours, wood).max(trodden);
            h = h.min(m / 1000.0 / r.often.slowest);
            if known {
                // into the water: the whole crossing is counted here; where a brook runs into a
                // river, the hardest of the two counts
                let cost = |f: &Ford| {
                    r.get("ford_cost") * (0.25 + 0.75 * f.difficulty)
                        + r.get("ford_effort") * f.width
                };
                // (where the map draws the stream, its line is what is waded, not its cells)
                let cells = g.passed(p, q).into_iter().map(|c| (c, false));
                for (c, line) in cells.chain(water.map(|c| (c, true))) {
                    if !g.ford[c] {
                        wet = None;
                        continue;
                    }
                    if !line && now.streams.near(c) {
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
            // why it is tiring, where it is
            let mut why = Vec::new();
            if known && e >= r.get("moderate_from") * m {
                let mut all = g.causes(k, (z - last.z) / m).to_vec();
                if let Some(f) = &ford {
                    let cost = r.get("ford_cost") * (0.25 + 0.75 * f.difficulty);
                    all.push(("ford".into(), cost / m));
                }
                all.sort_by(|a, b| b.1.total_cmp(&a.1));
                let most = all[0].1;
                for (name, v) in all.into_iter().take(2) {
                    if v < 0.5 * most || v <= 0.05 {
                        continue;
                    }
                    let at = out.causes.iter().position(|c| *c == name);
                    why.push(at.unwrap_or_else(|| {
                        out.causes.push(name);
                        out.causes.len() - 1
                    }));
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
                why,
            });
        }
        if i == 0 {
            out.sure = out
                .points
                .iter()
                .find(|p| !p.known)
                .or(out.points.last())
                .map_or(0.0, |p| p.m);
        }
        if stop.is_some() {
            out.stop = stop;
            break;
        }
        out.ends.push(out.points.len() - 1);
        (here, from) = (to, to);
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::crag::crags;

    pub(crate) const N: usize = 200;

    pub(crate) fn rules() -> Rules {
        Rules::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).unwrap()
    }
    /// Bare firm soil, its height (m) given by cell.
    pub(crate) fn land(h: impl Fn(usize, usize) -> f64) -> Cover {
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
            heading: None,
        }
    }
    /// A summer day at noon, the rivers at their mean flow.
    pub(crate) fn plain(cv: &Cover, r: &Rules) -> Now {
        let size = cv.n * cv.n;
        let mean = crate::ford::Flow {
            season: 1.0,
            glacier: 1.0,
        };
        Now {
            crags: crags(cv),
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
            paths: Default::default(),
            gully: gullies(cv, r),
            edge: Vec::new(),
            deck: Vec::new(),
            streams: std::sync::Arc::new(crate::streams::Streams::drawn(cv)),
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
        assert!((end(&w).hours - end(&w).m / 9000.0).abs() < 1e-6);
        let free = Ask {
            rig: false,
            ..ask(&[[3.41, 2.41]])
        };
        let f = way(&cv, &r, None, &free).unwrap();
        assert!((end(&f).hours * 12.0 / 9.0 - end(&w).hours).abs() < 1e-6);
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
    fn a_pond_is_stepped_round_and_a_lake_stops_the_walk() {
        let (mut cv, r) = (land(|_, _| 500.0), rules());
        let lake = |cv: &mut Cover, half: usize| {
            for j in 100 - half..=100 + half {
                for i in 90..100 {
                    cv.w[j * N + i] = 3;
                }
            }
        };
        lake(&mut cv, 1);
        let to = [[3.41, 2.01]];
        let w = way(&cv, &r, None, &ask(&to)).unwrap();
        assert!(w.stop.is_none() && end(&w).m < 3300.0);
        let dry = |w: &Way, cv: &Cover| {
            w.points.iter().all(|p| {
                let k = (p.y / 0.02) as usize * N + (p.x / 0.02) as usize;
                cv.w[k] == 0
            })
        };
        assert!(dry(&w, &cv));
        // a lake is the player's to walk round, even with room for it: the walk ends at its shore
        lake(&mut cv, 5);
        let s = way(&cv, &r, None, &ask(&[to[0], [3.41, 3.0]])).unwrap();
        assert_eq!(s.stop, Some(Stop::Water));
        assert!(s.ends.is_empty() && dry(&s, &cv));
        assert!((end(&s).x - 1.79).abs() < 0.03, "{}", end(&s).x);
        let round = [[1.7, 2.25], [2.1, 2.25], to[0]];
        let p = way(&cv, &r, None, &ask(&round)).unwrap();
        assert!(p.stop.is_none() && p.ends.len() == 3 && dry(&p, &cv));
        // unknown, it does not stop the way yet; and the way says how far it is sure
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
        assert!((end(&s).x - 1.79).abs() < 0.03, "{}", end(&s).x);
    }

    /// A long cliff across the way with one gap in it, inside the wandering zone: one long move
    /// does not find the gap, short ones by way of it do (user, 24 Dec).
    #[test]
    fn a_long_move_finds_no_way_through_a_cliff() {
        let r = rules();
        // a step of 60 m, a slope one can walk in the gap
        let gap = |j: usize| (108..=112).contains(&j);
        let mut cv = land(|i, j| {
            let (i, foot) = (i as f64, if gap(j) { 88.0 } else { 100.0 });
            60.0 * ((i - foot) / if gap(j) { 14.0 } else { 1.0 }).clamp(0.0, 1.0)
        });
        for j in (0..N).filter(|&j| !gap(j)) {
            (98..103).for_each(|i| cv.g[j * N + i] = 1);
        }
        let to = [3.61, 2.01];
        let long = way(&cv, &r, None, &ask(&[to])).unwrap();
        assert_eq!(long.stop, Some(Stop::Cliff));
        let short = way(&cv, &r, None, &ask(&[[1.7, 2.21], [2.15, 2.21], to])).unwrap();
        assert!(short.stop.is_none(), "{:?}", end(&short));
    }

    /// The wandering zone is used for what tires least: a wood across the way is walked round
    /// where there is room, and the walk never leaves the zone nor turns back.
    #[test]
    fn the_least_tiring_ground_of_the_zone_is_walked() {
        let (mut cv, r) = (land(|_, _| 500.0), rules());
        for j in 60..=104 {
            for i in 60..130 {
                (cv.v[j * N + i], cv.vd[j * N + i]) = (5, 255);
            }
        }
        let w = way(&cv, &r, None, &ask(&[[3.41, 2.01]])).unwrap();
        let aside = w.points.iter().map(|p| p.y - 2.01).fold(0.0, f64::max);
        assert!(aside > 0.08 && aside < 0.3, "{aside}");
        assert!(w.points.windows(2).all(|p| p[1].x > p[0].x));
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

    /// In the mountains of the test map (user, 31 Dec): a walk never crosses a cliff that is drawn,
    /// and what stops it for a cliff is one, right before the feet.
    #[test]
    fn a_walk_stops_at_the_cliffs_drawn_and_nowhere_else() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sandbox/testmap");
        let cv = Cover::read(&dir, None).unwrap().crop(60, 210, 120);
        let r = rules();
        let now = plain(&cv, &r);
        let cells = |p: &Point| [(p.x - cv.x0) * 50.0, (p.y - cv.y0) * 50.0];
        let on = |p: [f64; 2]| crate::crag::on(&now.crags, cv.n, p);
        let (mut stopped, mut through) = (0, 0);
        for i in 0..400 {
            let u = |s: usize| rough(i * 7 + s);
            let at = [0, 1].map(|c| 12.0 + 96.0 * u(c));
            let (a, far) = (u(2) * std::f64::consts::TAU, 3.0 + 6.0 * u(3));
            if on(at) {
                continue;
            }
            let km = |p: [f64; 2]| [cv.x0 + p[0] / 50.0, cv.y0 + p[1] / 50.0];
            let q = Ask {
                at: km(at),
                from: km(at),
                to: vec![km([at[0] + far * a.cos(), at[1] + far * a.sin()])],
                rig: false,
                straight: i % 2 == 0,
                heading: None,
            };
            let w = super::way(&cv, &now, &r, None, &q).unwrap();
            let p: Vec<[f64; 2]> = w.points.iter().map(cells).collect();
            for s in p.windows(2) {
                let part =
                    |t: usize| [0, 1].map(|c| s[0][c] + (s[1][c] - s[0][c]) * t as f64 / 20.0);
                through += (1..20).filter(|&t| on(part(t))).count();
            }
            if w.stop == Some(Stop::Cliff) {
                stopped += 1;
                let e = p[p.len() - 1];
                // (one step of the search ahead: 2.5 m)
                let near = (0..32).any(|t| {
                    let (s, c) = (f64::from(t) * std::f64::consts::TAU / 32.0).sin_cos();
                    (1..=4).any(|d| {
                        on([
                            e[0] + c * 0.05 * f64::from(d),
                            e[1] + s * 0.05 * f64::from(d),
                        ])
                    })
                });
                assert!(near, "stopped at {:?}, no cliff there", km(e));
            }
        }
        assert!(stopped > 60, "{stopped}");
        assert!(through <= 3, "{through} points on a cliff");
    }

    /// A natural bridge leads over a stream shut in by its walls, and only there.
    #[test]
    fn a_natural_bridge_is_a_way_over() {
        let r = rules();
        // a ravine 60 m deep, a stream in it, straight across the way
        let mut cv = land(|i, _| if (59..=61).contains(&i) { 40.0 } else { 100.0 });
        cv.g.fill(1);
        (0..N).for_each(|j| cv.w[j * N + 60] = 1);
        let a = ask(&[[2.01, 2.01]]);
        let mut cl = crags(&cv);
        let now = |cv: &Cover, cl: &[u32], deck: Vec<usize>| Now {
            crags: cl.to_vec(),
            deck,
            ..plain(cv, &r)
        };
        let w = super::way(&cv, &now(&cv, &cl, Vec::new()), &r, None, &a).unwrap();
        assert!(w.stop.is_some());
        // (one that leads from nowhere is not laid)
        let low = [([[1.19, 2.01], [1.23, 2.01]], 60.0)];
        assert!(bridges(&mut cv, &mut cl, &low).is_empty());
        let deck = bridges(&mut cv, &mut cl, &[([[1.19, 2.01], [1.23, 2.01]], 100.0)]);
        assert!(deck.len() >= 3, "{deck:?}");
        let w = super::way(&cv, &now(&cv, &cl, deck), &r, None, &a).unwrap();
        assert!(w.stop.is_none() && w.fords == 0, "{:?}", w.stop);
        assert!(end(&w).effort < 1.5 * end(&w).m);
    }

    /// Hard country slows the walk half as much as it tires, and never below 1.5 km/h (user,
    /// 27 Dec).
    #[test]
    fn hard_ground_tires_more_than_it_slows() {
        let r = rules();
        let a = ask(&[[3.41, 2.01]]);
        let on = |f: &dyn Fn(&mut Cover), night: f64| {
            let mut cv = land(|_, _| 500.0);
            f(&mut cv);
            let mut now = plain(&cv, &r);
            now.pace.fill([night; 2]);
            let w = super::way(&cv, &now, &r, None, &a).unwrap();
            let p = end(&w);
            (p.m / 1000.0 / p.hours, p.effort / p.m)
        };
        let scree = on(&|cv| cv.g.fill(2), 1.0);
        let w = r.weight[2];
        assert!((scree.0 - 9.0 * (1.0 + w) / 2.0).abs() < 0.01, "{scree:?}");
        assert!((scree.1 - 1.0 / w).abs() < 0.01, "{scree:?}");
        let jungle = |cv: &mut Cover| {
            cv.g.fill(3);
            cv.v.fill(6);
            cv.vd.fill(255);
        };
        let (day, dark) = (on(&jungle, 1.0), on(&jungle, 0.1));
        assert!(day.0 > 4.5 && day.1 > 5.0, "{day:?}");
        assert!((dark.0 - 1.5).abs() < 0.01, "{dark:?}");
        // an action done standing: 1.5 real seconds a minute, from 3 to 60 seconds
        for (minutes, real) in [(1.0, 3.0), (5.0, 7.5), (30.0, 45.0), (90.0, 60.0)] {
            assert!((r.action(minutes) - real / 60.0 * 4.0).abs() < 1e-9);
        }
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
        assert!(w.stop.is_none() && w.fords == 1);
        // (getting ready takes 7.5 real seconds: half a minute of the clock)
        assert!(f.minutes > 0.5 && f.minutes < 5.0, "{}", f.minutes);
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

    /// Asking again on the way: it stays the same while nothing new is known, and ends at a lake
    /// once one shows across it.
    #[test]
    fn the_way_stays_until_something_new_is_known() {
        let (mut cv, r) = (
            land(|i, j| 20.0 * (i as f64 / 9.0).sin() + j as f64),
            rules(),
        );
        let a = ask(&[[3.41, 2.41]]);
        let w = way(&cv, &r, None, &a).unwrap();
        let (o, p) = (&w.points[19], &w.points[20]);
        let again = Ask {
            at: [p.x, p.y],
            heading: Some([p.x - o.x, p.y - o.y]),
            ..a
        };
        let q = way(&cv, &r, None, &again).unwrap();
        for p in &q.points {
            let near = w.points.iter().map(|o| (o.x - p.x).hypot(o.y - p.y));
            let near = near.fold(f64::INFINITY, f64::min);
            assert!(near < 0.03, "{near} {p:?}");
        }
        for j in 0..N {
            (100..104).for_each(|i| cv.w[j * N + i] = 3);
        }
        let n = way(&cv, &r, None, &again).unwrap();
        assert_eq!(n.stop, Some(Stop::Water));
    }

    /// A tiring stretch says why: the slope, the ground, the snow; an easy one says nothing.
    #[test]
    fn a_tiring_stretch_says_why() {
        let r = rules();
        let causes = |cv: &Cover, snow: f32| {
            let mut now = plain(cv, &r);
            now.snow.fill(snow);
            // (straight up, or the walker would zigzag to a gentler climb)
            let ask = Ask {
                straight: true,
                ..ask(&[[1.2, 2.01]])
            };
            let w = super::way(cv, &now, &r, None, &ask).unwrap();
            let used = w.points.iter().flat_map(|p| &p.why);
            assert!(used.clone().all(|&i| i < w.causes.len()));
            w.causes
        };
        let flat = land(|_, _| 500.0);
        assert!(causes(&flat, 0.0).is_empty());
        assert_eq!(causes(&flat, 80.0), ["snow"]);
        let up = land(|i, _| 500.0 + 5.0 * i as f64);
        assert_eq!(causes(&up, 0.0), ["steep climb"]);
        let mut stones = land(|_, _| 500.0);
        stones.g.fill(3);
        assert_eq!(causes(&stones, 0.0), [r.names[0][3].clone()]);
    }

    /// The bed of a river is no fast lane through a forest: along it the walk is as slow as in
    /// the trees beside it; on open ground, on stones and over the ice nothing changes.
    #[test]
    fn a_river_in_a_forest_is_no_road() {
        let r = rules();
        let hours = |plants: u8, wide: usize, ice: f32| {
            let mut cv = land(|_, _| 500.0);
            for k in 0..N * N {
                (cv.v[k], cv.vd[k]) = (plants, 255);
                if (100 - wide..=100 + wide).contains(&(k % N)) {
                    (cv.w[k], cv.v[k], cv.vd[k]) = (1, 0, 0);
                }
            }
            let mut now = plain(&cv, &r);
            now.ice.fill(ice);
            let known = None;
            let g = Ground::new(&cv, &now, &r, known, 9.0);
            let at = |i: usize| g.metre(100 * N + i, 0.0, 9.0).1;
            (at(100), at(60))
        };
        for wide in [0, 1, 3] {
            let (river, jungle) = hours(6, wide, 0.0);
            assert!(
                (river / jungle - 1.0).abs() < 1e-9,
                "{wide}: {river} {jungle}"
            );
            let (bed, open) = hours(0, wide, 0.0);
            assert!((bed / open - 1.0).abs() < 1e-9);
            let (frozen, jungle) = hours(6, wide, 100.0);
            assert!(frozen < jungle);
        }
    }

    /// Rivers play no part in the choice of the way: one that bends across it is waded in and
    /// out; along its bank, it is the player who puts the points (user, 24 Dec).
    #[test]
    fn a_river_is_not_followed_on_its_bank() {
        let (mut cv, r) = (land(|_, _| 500.0), rules());
        for j in 0..N {
            let bend = (12.0 - (j as f64 - 100.0).abs()).max(0.0) as usize;
            let last = (12.0 - (j as f64 - 99.0).abs()).max(0.0) as usize;
            for i in 105 - bend.max(last)..=105 - bend.min(last) {
                cv.w[j * N + i] = 1;
            }
        }
        let go = |to: &[[f64; 2]]| {
            let a = Ask {
                at: [2.01, 0.41],
                from: [2.01, 0.41],
                ..ask(to)
            };
            way(&cv, &r, None, &a).unwrap()
        };
        let (w, bank) = (go(&[[2.01, 3.61]]), go(&[[1.77, 2.01], [2.01, 3.61]]));
        assert!(w.stop.is_none() && w.fords == 2, "{}", w.fords);
        assert!(bank.stop.is_none() && bank.fords == 0, "{}", bank.fords);
    }

    /// Every crossing of a walk is on the water of a stream as the map draws it, and every stream
    /// drawn that has to be waded is one (user, 31 Dec).
    #[test]
    fn a_crossing_is_on_the_water_drawn() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let cv = Cover::read(&root.join("data/sandbox/testmap"), None).unwrap();
        let r = rules();
        let now = plain(&cv, &r);
        let (mut told, mut off, mut lost) = (0, 0, 0);
        for i in 0..160 {
            let at = [
                72.6 + 0.55 * f64::from(i % 16),
                76.6 + 0.9 * f64::from(i / 16),
            ];
            let to = [at[0] + 0.9, at[1] + 0.4 * f64::from(i % 3 - 1)];
            let a = Ask {
                at,
                from: at,
                ..ask(&[to])
            };
            let w = super::way(&cv, &now, &r, None, &a).unwrap();
            let cells = |p: &Point| [(p.x - cv.x0) * 50.0, (p.y - cv.y0) * 50.0];
            for s in w.points.windows(2) {
                let (p, q) = (cells(&s[0]), cells(&s[1]));
                let met = now.streams.met(p, q);
                if s[1].ford.is_some() {
                    told += 1;
                    let long = (q[0] - p[0]).hypot(q[1] - p[1]);
                    let on = met.last().is_some_and(|t| (1.0 - t) * long * CELL < 0.05);
                    off += usize::from(!on);
                } else {
                    // (stepped over, dry, or of a run of water that has its crossing already)
                    let water = |p: [f64; 2]| now.fords[p[1] as usize * cv.n + p[0] as usize];
                    // (the stream where it is met: a brook stepped over may run into the next one)
                    let deep = |t: f64| {
                        let at = [0, 1].map(|c| p[c] + (q[c] - p[c]) * t);
                        (water(at).or(water(q))).is_some_and(|f| f.state == State::Wade)
                    };
                    // (what is met at the very start was, at the end of the step before)
                    lost += usize::from(met.iter().any(|&t| t > 1e-6 && deep(t)));
                }
            }
            assert_eq!(
                w.fords,
                w.points.iter().filter(|p| p.ford.is_some()).count()
            );
        }
        assert!(told > 30, "{told}");
        assert_eq!(off, 0, "of {told}");
        assert!(lost * 10 <= told, "{lost} beside {told}");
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
