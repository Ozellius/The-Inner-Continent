//! Getting lost (design, Hiking, HK2): the walk slides off its line where the line is hard to
//! hold. Nobody walks quite straight by eye, even on a clear day; the other causes add to that:
//! weather, darkness, a low sun ahead, ground without marks. The goal itself in sight cuts it
//! most: near and standing out (a hill without trees) it leaves nothing. A landmark or a cairn in
//! sight, a path, a stream, a shore or a crest to follow, one's own line and the Hiking skill cut
//! it too, and a line of cairns leaves nothing (user, 31 Dec, TRANSMISSION 607). The explorer
//! believes they are
//! on their line; `off` is how far their feet are from there. The page asks again every 100 m,
//! each time from where the feet are, so the walk itself (`walk::way`) stays the same: only its
//! goal moves aside. Rules: `data/source/move/walk_rules.csv` (`drift_*`), `drift_grounds.csv`.

use crate::ford::is_stream;
use crate::mapdraw::Cover;
use crate::sky::{Climate, Sky, Weather};
use crate::walk::{Ask, Way, table};
use crate::worldgen::cover::G_SNOW;
use crate::worldgen::tile::{LAKE, OXBOW, POND, SEA};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

/// Side of a cell, m.
const CELL: f64 = crate::walk::CELL;
/// The way is looked at every so many metres.
const EVERY: f64 = 100.0;

/// What a walk under way tells of itself.
#[derive(Clone, Debug, Deserialize)]
pub struct Astray {
    /// Hiking, 0 to 100.
    pub skill: f64,
    /// Where and when the walk began (km, km, day, hour): the same walk always drifts the same.
    pub began: [f64; 4],
    /// From where the explorer believes they are to where they are, km.
    pub off: [f64; 2],
    /// Metres walked since then, and from there to the point walked to, in straight lines.
    pub walked: f64,
    pub long: f64,
    /// Where the explorer's own line has not faded yet (km from the world's corner).
    #[serde(default)]
    pub trail: Vec<[f64; 2]>,
}

/// How the walk slides from here on.
#[derive(Clone, Debug, Serialize)]
pub struct Slide {
    /// Added to `off` for each metre walked, km, over so many metres.
    pub per: [f64; 2],
    pub span: f64,
    /// The share of the distance the walk slides aside, and what for (at Hiking 0).
    pub share: f64,
    pub causes: Vec<(String, f64)>,
    /// What cuts it, and the share of the drift each leaves.
    pub cuts: Vec<(String, f64)>,
    /// Whether the explorer knows where they are: on their own line, or on a line of cairns.
    pub sure: bool,
    /// Metres from here where the explorer notices, if they do.
    pub notice: Option<f64>,
    /// Metres from here over which nothing makes the line hard to hold.
    pub calm: f64,
}

struct Row {
    name: String,
    drift: f64,
    gentle: bool,
}

pub struct Rules {
    rows: Vec<Row>,
    /// The row of each ground and of each kind of plants.
    grounds: Vec<usize>,
    plants: Vec<usize>,
}

impl Rules {
    pub fn load(root: &Path) -> Result<Rules, String> {
        let t = table(root, "move/drift_grounds.json")?;
        let rows = t
            .iter()
            .map(|v| {
                Ok(Row {
                    name: v["name"].as_str().unwrap_or("").to_string(),
                    drift: v["drift"].as_f64().ok_or("drift_grounds: no drift")?,
                    gentle: v["gentle_only"].as_bool().unwrap_or(false),
                })
            })
            .collect::<Result<_, String>>()?;
        let of = |world: &str, list: &str| -> Result<Vec<usize>, String> {
            (table(root, &format!("world/{world}.json"))?.iter())
                .map(|w| {
                    let id = w["id"].as_str().unwrap_or("");
                    let has = |v: &Value| {
                        let l = v[list].as_str().unwrap_or("");
                        l.split(';').any(|s| s.trim() == id)
                    };
                    let at = t.iter().position(has);
                    at.ok_or_else(|| format!("drift_grounds.csv: nothing for {id}"))
                })
                .collect()
        };
        Ok(Rules {
            rows,
            grounds: of("ground_types", "grounds")?,
            plants: of("vegetation_types", "plants")?,
        })
    }
}

/// A place in cells from the map's corner.
type At = [f64; 2];

/// How a walk slides at a place.
#[derive(Default)]
struct Now {
    /// The share of the distance, at the skill of the walker.
    share: f64,
    causes: Vec<(String, f64)>,
    cuts: Vec<(String, f64)>,
    /// How well the goal shows where to go, 0 to 1: the feet come back towards it by as much.
    known: f64,
    /// On a line that is known.
    sure: bool,
}

/// A cairn that has not fallen.
pub struct Stones<'a> {
    pub at: At,
    pub kind: &'a crate::cairn::Kind,
}

/// What helps and what hinders a walker on a map, on a day, in a weather.
pub struct Scene<'a> {
    pub cv: &'a Cover,
    pub sky: &'a Sky,
    pub climate: Climate,
    pub weather: &'a Weather,
    pub day: f64,
    /// Snow at each cell, cm; the paths of the day.
    pub snow: &'a [f32],
    pub paths: &'a crate::paths::Trod,
    /// Height (m) and dimming (a metre) of what stands on each cell (`see::screens`).
    pub screens: &'a (Vec<f64>, Vec<f64>),
    /// What can be known from afar: the summits, and the sea's cells.
    pub marks: &'a [At],
    pub cairns: &'a [Stones<'a>],
}

/// The sea's cells, one in 100, as landmarks.
pub fn sea(cv: &Cover) -> Vec<At> {
    (0..cv.n * cv.n)
        .filter(|k| (k % cv.n) % 10 == 5 && (k / cv.n) % 10 == 5 && cv.w[*k] == 4)
        .map(|k| [(k % cv.n) as f64 + 0.5, (k / cv.n) as f64 + 0.5])
        .collect()
}

impl Scene<'_> {
    fn cell(&self, p: At) -> usize {
        let c = |v: f64| v.floor().clamp(0.0, self.cv.n as f64 - 1.0) as usize;
        c(p[1]) * self.cv.n + c(p[0])
    }

    fn ground(&self, p: At) -> f64 {
        f64::from(self.cv.e[self.cell(p)]) * 1000.0
    }

    /// Whether the top of a place shows from another: no ground between, and not too many plants.
    fn sees(&self, from: At, to: At) -> bool {
        let long = (to[0] - from[0]).hypot(to[1] - from[1]);
        let (a, b) = (
            self.ground(from) + self.sky.rule("eye_height"),
            self.ground(to) + 0.3,
        );
        let parts = (long / 0.5).ceil().max(1.0);
        let (step, mut dimmed) = (long / parts * CELL, 0.0);
        for i in 1..parts as usize {
            let t = i as f64 / parts;
            // (the last steps belong to the landmark itself)
            if (1.0 - t) * long < 1.5 {
                break;
            }
            let k = self.cell([0, 1].map(|c| from[c] + (to[c] - from[c]) * t));
            let (g, line) = (f64::from(self.cv.e[k]) * 1000.0, a + (b - a) * t);
            if g > line {
                return false;
            }
            if line < g + self.screens.0[k] {
                dimmed += self.screens.1[k] * step;
                if dimmed > self.sky.rule("dim_most") {
                    return false;
                }
            }
        }
        true
    }

    /// The sun, and the light at a place at an hour.
    fn light(&self, k: usize, hour: f64) -> (crate::sky::Body, f64) {
        let (sky, lat) = (self.sky, self.climate.lat);
        let (sun, moon) = (sky.sun(lat, self.day, hour), sky.moon(lat, self.day, hour));
        // (as for sight: the shade of the woods counts at night only)
        let wood = crate::testmap::wooded(self.cv.v[k]) && sun.height < -6.0;
        let snow = f64::from(self.snow[k]);
        (sun, sky.light(sun, moon, self.weather, false, wood, snow))
    }

    /// Whether a landmark shows from a place, in the light and the weather of an hour.
    fn landmark(&self, p: At, hour: f64) -> bool {
        let far = self
            .sky
            .ranges(self.light(self.cell(p), hour).1, self.weather);
        let mut near: Vec<(f64, At)> = (self.marks.iter())
            .map(|m| ((m[0] - p[0]).hypot(m[1] - p[1]) * CELL, *m))
            .filter(|m| m.0 <= far[0])
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.iter().take(40).any(|m| self.sees(p, m.1))
    }

    /// Whether a cairn shows from a place at an hour: in bad weather and in the dark somewhat
    /// farther than the map detail does.
    fn shows(&self, p: At, c: &Stones, hour: f64) -> bool {
        let far = (c.at[0] - p[0]).hypot(c.at[1] - p[1]) * CELL;
        far <= c.kind.seen && {
            let clear = self
                .sky
                .ranges(self.light(self.cell(p), hour).1, self.weather)[1];
            far <= clear * c.kind.bad && {
                let km = |p: At| (p[0] * CELL / 1000.0, p[1] * CELL / 1000.0);
                let (tall, dim) = self.screens;
                let high = (self.sky.rule("eye_height"), c.kind.height);
                crate::see::shows(
                    (self.cv.n, &self.cv.e, tall, dim),
                    [km(p), km(c.at)],
                    high,
                    self.sky.rule("dim_most"),
                    f64::INFINITY,
                )
            }
        }
    }

    /// Whether a place lies on the line between two cairns that show from each other.
    fn between_cairns(&self, r: &crate::walk::Rules, p: At, hour: f64) -> bool {
        let near = r.get("cairn_line") / CELL;
        let all = self.cairns;
        (0..all.len()).any(|i| {
            (i + 1..all.len()).any(|j| {
                let (a, b) = (&all[i], &all[j]);
                let on = crate::look::to_line(p, a.at, b.at) / 1000.0 <= near;
                on && self.shows(a.at, b, hour) && self.shows(b.at, a, hour)
            })
        })
    }

    /// What runs along the way from a place and can be followed, if anything does: a stream, a
    /// shore, a crest or the floor of a valley.
    fn rail(&self, r: &crate::walk::Rules, p: At, dir: At) -> Option<&'static str> {
        if dir == [0.0; 2] {
            return None;
        }
        let ahead = r.get("rail_ahead") / CELL;
        let spots = [0.0, 0.5, 1.0].map(|t| [0, 1].map(|c| p[c] + dir[c] * ahead * t));
        let n = self.cv.n as f64;
        if spots.iter().flatten().any(|v| !(0.0..n).contains(v)) {
            return None;
        }
        let near = r.get("rail_near") / CELL;
        let beside = |q: At, is: &dyn Fn(u8) -> bool| {
            let reach = near.ceil() as i64;
            (-reach..=reach).any(|dj| {
                (-reach..=reach).any(|di| {
                    let c = [q[0].floor() + di as f64, q[1].floor() + dj as f64].map(|v| v + 0.5);
                    c.iter().all(|v| (0.0..n).contains(v))
                        && (c[0] - q[0]).hypot(c[1] - q[1]) <= near
                        && is(self.cv.w[self.cell(c)])
                })
            })
        };
        let kinds: [(&str, &dyn Fn(u8) -> bool); 3] = [
            ("along a stream", &is_stream),
            ("along a lake shore", &|w| matches!(w, LAKE | OXBOW | POND)),
            ("along the coast", &|w| w == SEA),
        ];
        if let Some(k) = kinds.iter().find(|k| spots.iter().all(|&q| beside(q, k.1))) {
            return Some(k.0);
        }
        // the ground across the way: its highest or lowest point near, against both sides
        let (side, rise) = (r.get("rail_side") / CELL, r.get("rail_rise"));
        let across = |q: At, d: f64| self.ground([q[0] - dir[1] * d, q[1] + dir[0] * d]);
        let bent = |q: At, way: f64| {
            (-2..=2).map(|i| f64::from(i) / 2.0 * near).any(|d| {
                let top = across(q, d);
                [-side, side]
                    .iter()
                    .all(|s| (top - across(q, d + s)) * way >= rise)
            })
        };
        [("along a crest", 1.0), ("along a valley floor", -1.0)]
            .iter()
            .find(|k| spots.iter().all(|&q| bent(q, k.1)))
            .map(|k| k.0)
    }

    /// Whether the goal shows from a place, and how well it is known there, 0 to 1: near, and
    /// higher than the ground around it. A plain spot shows without being known for the goal.
    fn goal(&self, r: &crate::walk::Rules, p: At, to: At, hour: f64) -> Option<f64> {
        let far = (to[0] - p[0]).hypot(to[1] - p[1]) * CELL;
        let (near, most) = (r.get("drift_goal_near"), r.get("drift_goal_far"));
        let clear = self
            .sky
            .ranges(self.light(self.cell(p), hour).1, self.weather)[1];
        // (a cairn stands for the goal it is built at)
        let marked = |c: &Stones| {
            (c.at[0] - to[0]).hypot(c.at[1] - to[1]) * CELL <= r.get("cairn_goal")
                && self.shows(p, c, hour)
        };
        if self.cairns.iter().any(marked) {
            return Some(1.0);
        }
        if far > most.min(clear) || !self.sees(p, to) {
            return None;
        }
        let ring = 200.0 / CELL;
        let around: f64 = (0..8)
            .map(|i| (f64::from(i) * std::f64::consts::FRAC_PI_4).sin_cos())
            .map(|(s, c)| self.ground([to[0] + c * ring, to[1] + s * ring]) / 8.0)
            .sum();
        let rise = (self.ground(to) - around) / r.get("drift_goal_rise");
        Some(((most - far) / (most - near)).clamp(0.0, 1.0) * rise.clamp(0.0, 1.0))
    }

    /// Whether the ground is gentle for 100 m around.
    fn gentle(&self, p: At, limit: f64) -> bool {
        let r = 100.0 / CELL;
        let h = |x: f64, y: f64| self.ground([p[0] + x, p[1] + y]);
        let across = (h(r, 0.0) - h(-r, 0.0)).hypot(h(0.0, r) - h(0.0, -r)) / 200.0;
        let bump = [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)]
            .iter()
            .map(|&(x, y)| (h(x, y) - h(0.0, 0.0)).abs() / 100.0)
            .fold(0.0, f64::max);
        across.max(bump) < limit
    }

    /// What makes a line hard to hold at a place, walking towards `dir`: the
    /// share of the distance each cause adds.
    fn causes(
        &self,
        r: &crate::walk::Rules,
        d: &Rules,
        p: At,
        dir: At,
        hour: f64,
    ) -> Vec<(String, f64)> {
        let k = self.cell(p);
        let mut out = Vec::new();
        let mut add = |name: &str, v: f64| {
            if v > 0.0005 {
                out.push((name.to_string(), v));
            }
        };
        add("by eye", r.get("drift_eye"));
        add(&self.weather.id, self.weather.drift);
        let (sun, light) = self.light(k, hour);
        let (from, stars) = (r.get("night_from"), self.sky.rule("star_light"));
        let dark = ((from / light.max(1e-6)).ln() / (from / stars).ln()).clamp(0.0, 1.0);
        add("darkness", dark * r.get("drift_dark"));
        let ahead = dir[0].atan2(-dir[1]).to_degrees();
        let side = (sun.bearing - ahead + 180.0).rem_euclid(360.0) - 180.0;
        if self.weather.shadows
            && (0.0..r.get("drift_sun_height")).contains(&sun.height)
            && side.abs() < r.get("drift_sun_side")
        {
            add("low sun ahead", r.get("drift_sun"));
        }
        let gentle = self.gentle(p, r.get("drift_gentle_slope"));
        let g = if matches!(self.cv.w[k], 3 | 6 | 7) || f64::from(self.snow[k]) > r.get("snow_free")
        {
            G_SNOW
        } else {
            self.cv.g[k]
        };
        for row in [
            &d.rows[d.grounds[usize::from(g)]],
            &d.rows[d.plants[usize::from(self.cv.v[k])]],
        ] {
            if gentle || !row.gentle {
                add(&row.name, row.drift);
            }
        }
        if gentle {
            add("gentle ground", r.get("drift_gentle"));
        }
        out
    }

    /// How the walk slides at a place; not at all on one's own line or on a line of cairns.
    fn slides(&self, r: &crate::walk::Rules, d: &Rules, w: &Walk, p: At, hour: f64) -> Now {
        let own = w.own && {
            let near = r.get("drift_own_near") / CELL;
            (w.trail.iter()).any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) <= near)
        };
        if own || self.between_cairns(r, p, hour) {
            let cairns = (!own).then(|| ("line of cairns".to_string(), 0.0));
            return Now {
                sure: true,
                cuts: cairns.into_iter().collect(),
                ..Now::default()
            };
        }
        let causes = self.causes(r, d, p, w.dir, hour);
        let sum: f64 = causes.iter().map(|c| c.1).sum();
        let (mut cuts, mut known) = (Vec::new(), 0.0);
        if let Some(k) = self.goal(r, p, w.goal, hour) {
            known = k;
            let left = r.get("drift_goal_plain") * (1.0 - k);
            cuts.push(("goal in sight".to_string(), left));
        }
        if self.landmark(p, hour) {
            cuts.push(("landmark in sight".to_string(), r.get("drift_landmark")));
        } else if self.cairns.iter().any(|c| self.shows(p, c, hour)) {
            cuts.push(("cairn in sight".to_string(), r.get("drift_landmark")));
        }
        if let Some(name) = self.rail(r, p, w.dir) {
            let left = if w.skill >= r.get("rail_skill") {
                0.0
            } else {
                r.get("rail_left")
            };
            cuts.push((name.to_string(), left));
        }
        if let l @ 1.. = self.paths.at(self.cell(p)) {
            cuts.push(("path".to_string(), r.paths.levels[l - 1].drift));
        }
        let left: f64 = cuts.iter().map(|c| c.1).product();
        let skill = 1.0 - (1.0 - r.get("drift_skill")) * (w.skill / 100.0).clamp(0.0, 1.0);
        Now {
            share: sum.min(r.get("drift_most")) * left * skill,
            causes,
            cuts,
            known,
            sure: false,
        }
    }
}

/// The walk as `slides` needs it, in cells.
struct Walk {
    dir: At,
    goal: At,
    skill: f64,
    /// One's own line, and whether it is of use.
    trail: Vec<At>,
    own: bool,
}

/// Off by so much of the way, the walker notices.
fn limit(r: &crate::walk::Rules, skill: f64) -> f64 {
    let [low, mid, high] = ["low", "mid", "high"].map(|s| r.get(&format!("drift_notice_{s}")));
    let s = (skill / 50.0).clamp(0.0, 2.0);
    if s < 1.0 {
        low + (mid - low) * s
    } else {
        mid + (high - mid) * (s - 1.0)
    }
}

/// A number from 0 to 1 that belongs to a walk and to one of its steps.
fn chance(began: [f64; 4], step: u64) -> f64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    // (to the metre and the minute: the same walk on another day is another walk)
    let whole = began.iter().zip([1000.0, 1000.0, 1.0, 60.0]);
    for v in whole.map(|(v, k)| (v * k).round() as i64 as u64) {
        h = (h ^ v).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        h ^= h >> 29;
    }
    h = (h ^ step).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 32;
    h = h.wrapping_mul(0x94d0_49bb_1331_11eb);
    ((h ^ (h >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// The way as the feet take it: `walk` finds it towards the points moved aside by the drift.
pub fn astray(
    s: &Scene,
    r: &crate::walk::Rules,
    d: &Rules,
    a: &Astray,
    ask: &Ask,
    hour: f64,
    walk: impl Fn(&Ask) -> Result<Way, String>,
) -> Result<(Way, Slide), String> {
    let cv = s.cv;
    let numbers = [a.skill, a.walked, a.long, a.off[0], a.off[1]];
    if !numbers.iter().chain(&a.began).all(|v| v.is_finite()) || ask.to.is_empty() {
        return Err("a walk astray needs numbers and a point to go to".into());
    }
    let cells = |p: [f64; 2]| {
        [
            (p[0] - cv.x0) * 1000.0 / CELL,
            (p[1] - cv.y0) * 1000.0 / CELL,
        ]
    };
    // where the explorer believes they are, and what is left from there
    let thought = [0, 1].map(|c| ask.at[c] - a.off[c]);
    let left = [0, 1].map(|c| ask.to[0][c] - thought[c]);
    let long = left[0].hypot(left[1]) * 1000.0;
    let dir = if long < 1.0 {
        [0.0, 0.0]
    } else {
        left.map(|v| v * 1000.0 / long)
    };
    let w = Walk {
        dir,
        goal: cells(ask.to[0]),
        skill: a.skill,
        trail: a.trail.iter().map(|&p| cells(p)).collect(),
        own: a.skill >= r.get("drift_own_skill"),
    };
    let now = s.slides(r, d, &w, cells(ask.at), hour);
    let (per, span) = match &now {
        // back to the line, over some way
        n if n.sure => {
            let back = r.get("drift_back");
            (a.off.map(|v| -v / back), back.min(long))
        }
        n => {
            let luck = r.get("drift_luck");
            let side = if chance(a.began, u64::MAX) < 0.5 {
                -1.0
            } else {
                1.0
            };
            let more =
                1.0 - luck + 2.0 * luck * chance(a.began, (a.walked / EVERY).max(0.0) as u64);
            let v = side * (n.share * more).min(r.get("drift_most")) / 1000.0;
            // (the goal known: the feet head for it)
            let back = n.known / long.max(1.0);
            let per = [-dir[1] * v - a.off[0] * back, dir[0] * v - a.off[1] * back];
            (per, long)
        }
    };
    let off = |m: f64| [0, 1].map(|c| a.off[c] + per[c] * m.min(span));
    let size = cv.n as f64 * CELL / 1000.0;
    let end = off(span);
    let aside = |p: &[f64; 2]| {
        [(p[0] + end[0], cv.x0), (p[1] + end[1], cv.y0)]
            .map(|(v, o)| v.clamp(o + 0.001, o + size - 0.001))
    };
    let to = ask.to.iter().map(aside).collect();
    let way = walk(&Ask { to, ..ask.clone() })?;
    let most = limit(r, a.skill) * a.long;
    let far = |m: f64| off(m)[0].hypot(off(m)[1]) * 1000.0;
    let notice = (0..=(span / 5.0) as usize)
        .map(|i| i as f64 * 5.0)
        .find(|&m| !now.sure && now.known == 0.0 && far(m) > most);
    // how far nothing hinders
    let mut calm = 0.0;
    if far(0.0) < 1.0 && now.share == 0.0 {
        for p in &way.points {
            if p.m < calm + EVERY {
                continue;
            }
            let n = s.slides(
                r,
                d,
                &w,
                cells([p.x, p.y]),
                (hour + p.hours).rem_euclid(24.0),
            );
            if n.share > 0.0 {
                break;
            }
            calm = p.m;
        }
    }
    Ok((
        way,
        Slide {
            per,
            span,
            share: now.share,
            causes: now.causes,
            cuts: now.cuts,
            sure: now.sure,
            notice,
            calm,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::walk::tests::{N, land, plain, rules};
    use crate::worldgen::cover::{V_FOREST, V_RAINFOREST};

    struct Test {
        cv: Cover,
        sky: Sky,
        weather: &'static str,
        marks: Vec<At>,
        cairns: Vec<(At, &'static str)>,
        paths: crate::paths::Trod,
        hour: f64,
    }

    fn test(h: impl Fn(usize, usize) -> f64, weather: &'static str) -> Test {
        Test {
            cv: land(h),
            sky: Sky::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).unwrap(),
            weather,
            marks: Vec::new(),
            cairns: Vec::new(),
            paths: Default::default(),
            hour: 12.0,
        }
    }

    /// An even slope of 10 %, which guides a little: no gentle ground.
    fn slope(i: usize, _: usize) -> f64 {
        500.0 + i as f64 * 2.0
    }

    fn walk(skill: f64) -> Astray {
        Astray {
            skill,
            began: [0.41, 2.01, 196.0, 12.0],
            off: [0.0, 0.0],
            walked: 0.0,
            long: 3000.0,
            trail: Vec::new(),
        }
    }

    fn go(t: &Test, a: &Astray) -> (Way, Slide) {
        go_from(t, a, [0.41 + a.off[0], 2.01 + a.off[1]])
    }

    fn go_from(t: &Test, a: &Astray, at: [f64; 2]) -> (Way, Slide) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let (r, d) = (rules(), Rules::load(&root).unwrap());
        let snow = vec![0.0; N * N];
        // (woods 18 m high, which nobody sees through)
        let wood = |v: f64| {
            let tall = |p: &u8| if *p == 0 { 0.0 } else { v };
            t.cv.v.iter().map(tall).collect::<Vec<f64>>()
        };
        let s = Scene {
            cv: &t.cv,
            sky: &t.sky,
            climate: t
                .sky
                .climate("G8_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5")
                .unwrap(),
            weather: t.sky.weather(t.weather).unwrap(),
            day: 196.0,
            snow: &snow,
            paths: &t.paths,
            screens: &(wood(18.0), wood(1.0)),
            marks: &t.marks,
            cairns: &(t.cairns.iter())
                .map(|&(at, kind)| Stones {
                    at,
                    kind: r.cairns.kind(kind).unwrap(),
                })
                .collect::<Vec<_>>(),
        };
        let ask = Ask {
            at,
            from: at,
            to: vec![[3.41, 2.01]],
            rig: true,
            straight: false,
            heading: None,
        };
        let now = plain(&t.cv, &r);
        astray(&s, &r, &d, a, &ask, t.hour, |q| {
            crate::walk::way(&t.cv, &now, &r, None, q)
        })
        .unwrap()
    }

    #[test]
    fn a_clear_day_still_drifts_a_little_even_with_a_landmark() {
        let mut t = test(slope, "clear");
        // (a wood at the goal hides it)
        for j in 0..N {
            for i in 150..N {
                t.cv.v[j * N + i] = V_FOREST;
            }
        }
        let alone = go(&t, &walk(0.0)).1;
        assert!((alone.share - 0.04).abs() < 1e-9, "{:?}", alone.causes);
        t.marks = vec![[100.0, 20.0]];
        let (w, s) = go(&t, &walk(0.0));
        assert!((s.share - 0.024).abs() < 1e-9 && !s.sure, "{:?}", s.cuts);
        let end = w.points.last().unwrap();
        let far = (end.x - 3.41).hypot(end.y - 2.01) * 1000.0;
        assert!((30.0..110.0).contains(&far), "{far}");
        // the average explorer drifts too
        assert!((go(&t, &walk(50.0)).1.share - 0.015).abs() < 1e-9);
    }

    /// A flat plain with a round hill, 40 m high, at the goal.
    fn hill(i: usize, j: usize) -> f64 {
        let far = (i as f64 + 0.5 - 170.5).hypot(j as f64 + 0.5 - 100.5);
        500.0 + (40.0 - 4.0 * far).max(0.0)
    }

    #[test]
    fn a_near_goal_on_a_bare_hill_leaves_no_drift() {
        // from 900 m away, off the line by 100 m: straight to the hill
        let near = |t: &Test, off: f64| {
            let a = Astray {
                began: [2.51, 2.01, 196.0, 12.0],
                off: [0.0, off],
                long: 900.0,
                ..walk(0.0)
            };
            go_from(t, &a, [2.51, 2.01 + off])
        };
        let mut t = test(hill, "clear");
        let (w, s) = near(&t, 0.1);
        assert!(s.share == 0.0 && s.notice.is_none() && !s.sure, "{s:?}");
        let end = w.points.last().unwrap();
        assert!((end.x - 3.41).hypot(end.y - 2.01) < 1e-6);
        // a plain spot in the open is not known for the goal: half the drift, no way back
        let flat = near(&test(|_, _| 500.0, "clear"), 0.1).1;
        let open: f64 = flat.causes.iter().map(|c| c.1).sum();
        assert!((flat.share - open / 2.0).abs() < 1e-9 && flat.share > 0.0);
        // the fog or a wood hides the hill
        t.weather = "fog";
        assert!(near(&t, 0.0).1.share > 0.1);
        t.weather = "clear";
        t.cv.v.fill(V_FOREST);
        assert!(near(&t, 0.0).1.share > 0.05);
    }

    #[test]
    fn a_far_goal_on_a_hill_cuts_the_drift_by_its_distance() {
        let t = test(hill, "clear");
        let far = go(&t, &walk(0.0)).1;
        let near = go_from(&t, &walk(0.0), [1.41, 2.01]).1;
        assert!(near.share < far.share && near.share > 0.0);
    }

    #[test]
    fn the_causes_add_up_and_the_skill_cuts_them() {
        let mut t = test(slope, "fog");
        assert!((go(&t, &walk(0.0)).1.share - 0.10).abs() < 1e-9);
        t.cv.v.fill(V_FOREST);
        let (w, s) = go(&t, &walk(0.0));
        assert!((s.share - 0.15).abs() < 1e-9, "{:?}", s.causes);
        // the feet end aside, by half to one and a half times the share of the 3 km
        let end = w.points.last().unwrap();
        let far = (end.y - 2.01).abs() / 3.0;
        assert!((0.075..0.225).contains(&far) && (end.x - 3.41).abs() < 1e-6);
        assert!((go(&t, &walk(100.0)).1.share - 0.15 / 4.0).abs() < 1e-9);
        // a foggy night in the jungle: the most there is
        t.cv.v.fill(V_RAINFOREST);
        t.hour = 0.0;
        assert!((go(&t, &walk(0.0)).1.share - 0.3).abs() < 0.02);
    }

    #[test]
    fn a_landmark_helps_only_while_it_shows() {
        let helped = |t: &Test| {
            let s = go(t, &walk(0.0)).1;
            s.cuts.iter().any(|c| c.0 == "landmark in sight")
        };
        let mut t = test(slope, "clear");
        assert!(!helped(&t));
        t.marks = vec![[180.0, 100.0]];
        assert!(helped(&t));
        // too far in the fog, or behind a ridge
        t.weather = "fog";
        assert!(!helped(&t));
        let mut t = test(
            |i, _| {
                if (140..144).contains(&i) {
                    900.0
                } else {
                    500.0
                }
            },
            "clear",
        );
        t.marks = vec![[180.0, 100.0]];
        assert!(!helped(&t));
    }

    /// How a walk east from (20.5, 100.5) slides: its share, and what cuts it.
    fn cut(t: &Test, skill: f64) -> (f64, Vec<String>, bool) {
        let s = go(t, &walk(skill)).1;
        let cuts = s.cuts.into_iter().map(|c| c.0).collect();
        (s.share, cuts, s.sure)
    }

    #[test]
    fn a_cairn_in_sight_is_a_landmark_and_one_at_the_goal_leads_there() {
        // (the goal, 3 km away, is hidden by a wood)
        let hidden = |weather| {
            let mut t = test(slope, weather);
            for j in 0..N {
                for i in 160..N {
                    t.cv.v[j * N + i] = V_FOREST;
                }
            }
            t
        };
        let mut t = hidden("clear");
        let alone = cut(&t, 0.0).0;
        // a small one shows 500 m away, a large one 1.5 km
        t.cairns = vec![([60.5, 100.5], "small")];
        assert_eq!(cut(&t, 0.0).0, alone);
        t.cairns = vec![([60.5, 100.5], "large")];
        let (share, cuts, _) = cut(&t, 0.0);
        assert!((share - 0.6 * alone).abs() < 1e-9, "{share} {cuts:?}");
        assert_eq!(cuts, ["cairn in sight"]);
        // in the fog the map shows 150 m around: a small one 225 m, a large one 300 m
        for (kind, near, far) in [("small", 11.0, 12.0), ("large", 15.0, 16.0)] {
            for (away, seen) in [(near, true), (far, false)] {
                let mut t = hidden("fog");
                t.cairns = vec![([20.5 + away, 100.5], kind)];
                let is = cut(&t, 0.0).1.contains(&"cairn in sight".to_string());
                assert_eq!(is, seen, "{kind} at {away} cells");
            }
        }
        // one at the goal, in sight: straight to it
        let mut t = test(slope, "clear");
        t.cairns = vec![([170.5, 100.5], "large")];
        let a = Astray {
            long: 1000.0,
            ..walk(0.0)
        };
        let s = go_from(&t, &a, [2.41, 2.01]).1;
        assert!(s.share == 0.0 && !s.sure, "{:?}", s.cuts);
    }

    #[test]
    fn a_line_of_cairns_is_followed_at_any_skill() {
        let mut t = test(slope, "clear");
        t.cairns = vec![([10.5, 100.5], "small"), ([34.5, 100.5], "small")];
        let (share, cuts, sure) = cut(&t, 0.0);
        assert!(
            share == 0.0 && sure && cuts == ["line of cairns"],
            "{cuts:?}"
        );
        // they no longer show from each other in the fog, nor from too far apart
        t.weather = "fog";
        assert!(!cut(&t, 0.0).2);
        t.cairns[0].0[0] = 14.5;
        t.cairns[1].0[0] = 25.0;
        assert!(cut(&t, 0.0).2);
        t.weather = "clear";
        t.cairns[1].0[0] = 45.5;
        assert!(!cut(&t, 0.0).2);
        // nor away from their line
        t.cairns = vec![([10.5, 105.5], "small"), ([34.5, 105.5], "small")];
        assert!(!cut(&t, 0.0).2);
    }

    #[test]
    fn a_stream_or_a_crest_keeps_to_the_line() {
        let open = cut(&test(slope, "fog"), 0.0).0;
        let along = |water: u8, name: &str| {
            let mut t = test(slope, "fog");
            for i in 0..N {
                t.cv.w[101 * N + i] = water;
            }
            let (share, cuts, _) = cut(&t, 0.0);
            assert!((share - open / 2.0).abs() < 1e-9, "{name}: {cuts:?}");
            assert_eq!(cuts, [name]);
            // from Hiking 80 nothing is left
            assert!(cut(&t, 79.0).0 > 0.0 && cut(&t, 80.0).0 == 0.0);
        };
        along(1, "along a stream");
        along(LAKE, "along a lake shore");
        along(SEA, "along the coast");
        // a stream to cross is none
        let mut t = test(slope, "fog");
        for j in 0..N {
            t.cv.w[j * N + 21] = 1;
        }
        assert_eq!(cut(&t, 0.0).0, open);
        // 5 m a cell to both sides
        for (way, name) in [(-5.0, "along a crest"), (5.0, "along a valley floor")] {
            let t = test(|_, j| 900.0 + way * (j as f64 - 100.0).abs(), "fog");
            assert_eq!(cut(&t, 0.0).1, [name]);
        }
    }

    #[test]
    fn a_skilled_walker_notices_and_knows_their_own_line() {
        let mut t = test(slope, "fog");
        t.cv.v.fill(V_RAINFOREST);
        // a beginner never does, the master at 5 % of the way
        assert!(go(&t, &walk(0.0)).1.notice.is_none());
        let off = |v: f64| Astray {
            off: [0.0, v],
            ..walk(100.0)
        };
        assert_eq!(go(&t, &off(0.16)).1.notice, Some(0.0));
        assert_ne!(go(&t, &off(0.01)).1.notice, Some(0.0));
        let own = |skill: f64| Astray {
            trail: vec![[0.42, 2.02]],
            ..walk(skill)
        };
        assert!(go(&t, &own(10.0)).1.sure && !go(&t, &own(5.0)).1.sure);
    }

    #[test]
    fn the_same_walk_always_drifts_the_same() {
        let t = test(slope, "fog");
        let (a, b) = (go(&t, &walk(0.0)), go(&t, &walk(0.0)));
        assert_eq!(a.1.per, b.1.per);
        let sides: Vec<bool> = (0..20)
            .map(|d| {
                let began = [0.41, 2.01, 100.0 + f64::from(d), 12.0];
                go(&t, &Astray { began, ..walk(0.0) }).1.per[1] > 0.0
            })
            .collect();
        let left = sides.iter().filter(|&&s| s).count();
        assert!((4..=16).contains(&left), "{left} of 20 to one side");
    }
}
