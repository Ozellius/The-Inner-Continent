//! The passing thoughts and the statuses (design, PT1 to PT9 and Game UI): what the explorer's
//! moment is made of (`Land::true_of`), and the thoughts that fit it (`Voices`). The thoughts are
//! in `data/source/text/thoughts.csv`; `data/source/voice/thought_links.csv` says what must have
//! just become true for each, so that a thought the game cannot back stays silent (user, 30 Dec,
//! TRANSMISSION 592). When one is said is the game's (`game/speaking.rs`).

use crate::land::Land;
use crate::look::{Library, metres, side};
use crate::sky::Sky;
use crate::testmap::{self, State, wooded};
use crate::walk::{CELL, table};
use crate::worldgen::tile::{LAKE, OXBOW, SEA};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

/// What is true of a moment, by name.
pub type Moment = BTreeSet<String>;

/// The facts of a moment besides those of the ground at one's feet (`look::Facts`).
const FACTS: [&str; 49] = [
    "wet weather",
    "whiteout",
    "day",
    "dawn",
    "dusk",
    "night",
    "morning",
    "afternoon",
    "sun overhead",
    "midnight sun",
    "moon up",
    "full moon",
    "crescent moon",
    "no moon",
    "heat",
    "freezing",
    "bitter cold",
    "frost",
    "thaw",
    "spring",
    "summer",
    "autumn",
    "winter",
    "long days",
    "short days",
    "leaves turning",
    "snow above",
    "mountains",
    "sheltered",
    "lamp",
    "by river",
    "river:wide",
    "by lake",
    "lake:thawing",
    "sea in sight",
    "landmark",
    "walking",
    "crossing",
    "crossing:deep",
    "observing",
    "analysing",
    "building",
    "back at a cairn",
    "animal trail",
    "drift:darkness",
    "drift:by eye",
    "drift:low sun ahead",
    "drift:gentle ground",
    "on a summit",
];

/// Before a fact of the ground: it has held underfoot, or been gone, for some metres of walking
/// (`land_lasts`), so that a strip of trees is no forest.
pub const LASTING: &str = "lasting:";

/// Something that must be true, or must not.
type Need = (String, bool);

struct Line {
    id: String,
    text: String,
    /// The skill it asks for: its name, from (or else below) which level.
    skill: Option<(String, bool, f64)>,
}

pub struct Link {
    lines: Vec<usize>,
    /// What must just have become true, and what else must be.
    when: Vec<Need>,
    needs: Vec<Need>,
    /// The highest speaks first; how often thoughts must be let through for it to speak at all.
    pub priority: u8,
    pub from: Often,
}

fn holds(needs: &[Need], m: &Moment) -> bool {
    needs.iter().all(|(n, yes)| m.contains(n) == *yes)
}

/// Whether what has lasted is so at this very step too (a thought about firs is not said in the
/// glade between them).
fn still(needs: &[Need], m: &Moment) -> bool {
    let lasting = needs
        .iter()
        .filter_map(|(n, yes)| Some((n.strip_prefix(LASTING)?, yes)));
    lasting.into_iter().all(|(f, yes)| m.contains(f) == *yes)
}

impl Link {
    /// Whether it can be said now.
    pub fn fits(&self, now: &Moment) -> bool {
        holds(&self.when, now) && holds(&self.needs, now) && still(&self.when, now)
    }
    /// Whether it can be said now and what sets it off has just happened.
    pub fn fires(&self, before: &Moment, now: &Moment) -> bool {
        self.fits(now) && !holds(&self.when, before)
    }
    /// The same, for one that waits its turn: what was found is still news.
    pub fn stays(&self, now: &Moment) -> bool {
        let when = self.when.iter();
        when.filter(|(n, _)| !n.starts_with("found:"))
            .chain(&self.needs)
            .all(|(n, yes)| now.contains(n) == *yes)
            && still(&self.when, now)
    }
}

/// How many triggers may speak (PT3); each lets through those before it too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Often {
    Off,
    Rare,
    Sometimes,
    #[default]
    Often,
}

/// A status told by a pop-up.
#[derive(Clone, Debug, Serialize)]
pub struct Status {
    pub id: String,
    pub name: String,
    pub level: String,
    #[serde(skip)]
    needs: Vec<Need>,
}

/// The thoughts with what each needs, the statuses, and the numbers of both.
pub struct Voices {
    rules: HashMap<String, f64>,
    lines: Vec<Line>,
    pub links: Vec<Link>,
    /// The facts of the ground that are news only once they last (`LASTING`).
    pub lasting: BTreeSet<String>,
    pub statuses: Vec<Status>,
}

fn text<'v>(v: &'v Value, k: &str) -> &'v str {
    v[k].as_str().unwrap_or("")
}

impl Voices {
    pub fn load(root: &Path, sky: &Sky, lib: &Library) -> Result<Voices, String> {
        let drifts = table(root, "move/drift_grounds.json")?;
        let known = |f: &str| match f.split_once(':') {
            _ if FACTS.contains(&f) => true,
            Some(("weather", w)) => sky.weather(w).is_ok(),
            Some(("river" | "lake", f)) => lib.knows(f),
            Some(("drift", d)) => {
                sky.weather(d).is_ok() || drifts.iter().any(|r| text(r, "name") == d)
            }
            Some(("found", k)) => lib.kinds.contains_key(k),
            Some(("lasting", f)) => lib.knows(f),
            Some(("wind", _)) => true,
            _ => lib.knows(f),
        };
        let needs = |v: &Value, k: &str| -> Result<Vec<Need>, String> {
            (text(v, k).split(';').map(str::trim))
                .filter(|f| !f.is_empty())
                .map(|f| {
                    let name = f.trim_start_matches('!');
                    (known(name).then(|| (name.to_string(), name == f)))
                        .ok_or_else(|| format!("{}: unknown fact {f:?}", text(v, "id")))
                })
                .collect()
        };
        let rows = table(root, "text/thoughts.json")?;
        let triggers = table(root, "text/triggers.json")?;
        let mut lines: Vec<Line> = Vec::new();
        let mut links = Vec::new();
        for v in table(root, "voice/thought_links.json")? {
            let bad = |what: &str| format!("thought_links {}: {what}", text(&v, "id"));
            let trigger = (triggers.iter().find(|t| t["id"] == v["trigger"]))
                .ok_or_else(|| bad("no such trigger"))?;
            let mut own = Vec::new();
            for id in text(&v, "lines").split(';').map(str::trim) {
                if let Some(i) = lines.iter().position(|l| l.id == id) {
                    own.push(i);
                    continue;
                }
                let row = (rows.iter().find(|r| text(r, "id") == id))
                    .ok_or_else(|| bad(&format!("no line {id}")))?;
                if row["trigger"] != v["trigger"] {
                    return Err(bad(&format!("{id} is of another trigger")));
                }
                own.push(lines.len());
                lines.push(line(row).ok_or_else(|| bad(&format!("{id} cannot be backed yet")))?);
            }
            let when = needs(&v, "when")?;
            if when.is_empty() {
                return Err(bad("nothing sets it off"));
            }
            links.push(Link {
                lines: own,
                when,
                needs: needs(&v, "needs")?,
                priority: trigger["priority"].as_u64().unwrap_or(1) as u8,
                from: match text(trigger, "speaks_from_setting") {
                    "Rare" => Often::Rare,
                    "Sometimes" => Often::Sometimes,
                    _ => Often::Often,
                },
            });
        }
        let statuses = (table(root, "voice/statuses.json")?.iter())
            .map(|v| {
                Ok(Status {
                    id: text(v, "id").into(),
                    name: text(v, "name").into(),
                    level: text(v, "level").into(),
                    needs: needs(v, "needs")?,
                })
            })
            .collect::<Result<_, String>>()?;
        let mut rules = HashMap::new();
        // (the leaves turn by the calendars the map is drawn with)
        for t in ["voice/voice_rules.json", "world/season_rules.json"] {
            for v in table(root, t)? {
                let x = v["value"]
                    .as_f64()
                    .ok_or_else(|| format!("{t}: no value"))?;
                rules.insert(text(&v, "id").to_string(), x);
            }
        }
        let lasting = (links.iter())
            .flat_map(|l| l.when.iter().chain(&l.needs))
            .filter_map(|(n, _)| Some(n.strip_prefix(LASTING)?.to_string()))
            .collect();
        Ok(Voices {
            rules,
            lines,
            links,
            lasting,
            statuses,
        })
    }

    pub fn rule(&self, id: &str) -> f64 {
        *(self.rules.get(id)).unwrap_or_else(|| panic!("voice_rules.csv has no {id}"))
    }

    /// The lines of a link this explorer can think.
    pub fn lines(&self, l: &Link, skill: &dyn Fn(&str) -> f64) -> Vec<usize> {
        let able = |&&i: &&usize| {
            let own = self.lines[i].skill.as_ref();
            own.is_none_or(|(s, from, v)| (skill(s) >= *v) == *from)
        };
        l.lines.iter().filter(able).copied().collect()
    }

    /// The ID and the text of a line.
    pub fn line(&self, i: usize) -> (&str, &str) {
        (&self.lines[i].id, &self.lines[i].text)
    }

    /// The status of the moment, by its number.
    pub fn status(&self, m: &Moment) -> Option<usize> {
        self.statuses.iter().position(|s| holds(&s.needs, m))
    }
}

/// A line for anyone, or from a skill on; none for one that asks for what the game has not yet: a
/// situation, a trait, a name to fill in, strong language.
fn line(v: &Value) -> Option<Line> {
    if text(v, "register") != "Plain" || text(v, "text").contains("{place}") {
        return None;
    }
    let skill = match text(v, "situation_or_trait") {
        // (the needs of its link say where)
        t if t.is_empty() || t.starts_with("Biome") => None,
        t => {
            let (name, n) = t.rsplit_once(' ')?;
            let level = n.trim_matches(['<', '+']).parse().ok()?;
            Some((name.to_string(), !n.starts_with('<'), level))
        }
    };
    Some(Line {
        id: text(v, "id").into(),
        text: text(v, "text").into(),
        skill,
    })
}

impl Land {
    /// What is true of the place and the hour. `clear`: how clearly a cell shows, 0 to 3.
    pub fn true_of(&self, st: &State, clear: &dyn Fn(usize) -> u8) -> Result<Moment, String> {
        let (cv, sky, v) = (&self.cv, &self.sky, &self.voices);
        let (n, k) = (cv.n, self.cell(st.x, st.y)?);
        let r = |id: &str| v.rule(id);
        let mut m = Moment::new();
        let mut on = |f: &str, yes: bool| {
            if yes {
                m.insert(f.into());
            }
        };
        let near = |far: f64| {
            let q = (far / CELL).ceil() as usize;
            let (i, j) = (k % n, k / n);
            (j.saturating_sub(q)..=(j + q).min(n - 1))
                .flat_map(move |y| (i.saturating_sub(q)..=(i + q).min(n - 1)).map(move |x| (x, y)))
                .filter(move |&(x, y)| {
                    (x.abs_diff(i) as f64).hypot(y.abs_diff(j) as f64) * CELL <= far
                })
                .map(move |(x, y)| y * n + x)
        };

        // the weather and the light
        let w = sky.weather(&st.weather)?;
        on(&format!("weather:{}", w.id), true);
        on("wet weather", w.id == "rain" || w.id == "storm");
        let lat = self.climate.lat;
        let sun = sky.sun(lat, st.day, st.hour).height;
        let (low, dark) = (r("dusk_from"), r("night_from"));
        let night = sun < dark;
        let early = st.hour < 12.0;
        on("day", sun >= 0.0);
        on("night", night);
        on("dawn", early && (dark..low).contains(&sun));
        on("dusk", !early && (dark..low).contains(&sun));
        on("morning", sun >= 0.0 && st.hour <= r("morning_to"));
        on("afternoon", sun >= 0.0 && st.hour >= r("afternoon_from"));
        on("sun overhead", sun >= r("overhead_from"));
        let (moon, lit) = sky.moon(lat, st.day, st.hour);
        let clear_night = night && w.id == "clear";
        on("moon up", moon.height > 0.0);
        on("no moon", clear_night && moon.height <= 0.0);
        let shows = clear_night && moon.height > 0.0;
        on("full moon", shows && lit >= r("full_moon"));
        on("crescent moon", shows && lit <= r("crescent"));
        let wind = Sky::wind_from(&st.code, st.day)?;
        let (sin, cos) = wind.to_radians().sin_cos();
        on(&format!("wind:{}", side([0.0; 2], [sin, -cos])), true);
        let line = sky.rule("shelter_line");
        on(
            "sheltered",
            testmap::sheltered(cv, &self.tall, k, wind, line),
        );

        // the season
        let mean = self.warm[k];
        let air = sky.air(&self.climate, mean, st.day);
        let snow = self.snow_day(st.day)?;
        let lies = self.library.rule("snow_lies");
        let here = snow(k);
        on("heat", air >= r("heat"));
        on("freezing", air <= r("freezing"));
        on("bitter cold", air <= r("bitter_cold"));
        on("frost", air <= r("frost") && here < 1.0);
        on(
            "whiteout",
            here >= lies && (w.id == "fog" || w.id == "snow"),
        );
        if mean < r("seasons_below") {
            let from = |id: &str| st.day >= r(id);
            let season = match () {
                () if from("winter_from") || !from("spring_from") => "winter",
                () if from("autumn_from") => "autumn",
                () if from("summer_from") => "summer",
                () => "spring",
            };
            on(season, true);
            let hours = sky.day_length(lat, st.day);
            on("long days", hours >= r("long_day"));
            on("short days", hours <= r("short_day"));
            on("midnight sun", hours >= 24.0);
            let before = self.snow_day(back(st.day, r("thaw_days")))?(k);
            on(
                "thaw",
                season == "spring" && here > 0.0 && before - here >= r("thaw_cm"),
            );
            let late = ((r("reference_warmth") - mean) * r("days_per_degree"))
                .clamp(-r("days_early_max"), r("days_late_max"));
            let turning = (r("leaves_from")..=r("leaves_to")).contains(&(st.day + late));
            let leaves = |q: usize| wooded(cv.v[q]) && cv.f[q] == 0;
            on(
                "leaves turning",
                turning && mean < r("leaves_below") && near(2.0 * CELL).any(leaves),
            );
        }

        // what lies around
        let high = |q: usize, m: f64| f64::from(cv.e[q] - cv.e[k]) * 1000.0 >= m;
        let around = near(r("mountains_near"));
        on(
            "mountains",
            around.step_by(3).any(|q| high(q, r("mountains_rise"))),
        );
        let above = |q: usize| high(q, r("snow_above")) && snow(q) >= lies && clear(q) > 0;
        on("snow above", here < 1.0 && (0..n * n).step_by(2).any(above));
        on(
            "sea in sight",
            (0..n * n).any(|q| cv.w[q] == SEA && clear(q) >= 2),
        );
        let bank = r("bank_near");
        let feet = [st.x, st.y];
        let river = (self.river_by(feet, &|_| true))
            .filter(|&q| metres(self.middle(q), feet) <= bank)
            .and_then(|q| Some((q, self.reaches[q].as_ref()?.width)))
            .filter(|(_, wide)| *wide >= r("river_from"));
        if let Some((q, wide)) = river {
            on("by river", true);
            on("river:wide", wide >= r("river_wide"));
            for f in &self.facts(st, self.middle(q), true, &|_| false)?.is {
                on(&format!("river:{f}"), true);
            }
        }
        if let Some(q) = near(bank).find(|&q| matches!(cv.w[q], LAKE | OXBOW)) {
            on("by lake", true);
            let ice = |day: f64| Ok::<f64, String>(f64::from(self.white(q, day)?.1));
            let (now, before) = (ice(st.day)?, ice(back(st.day, r("thaw_days")))?);
            on("lake:thawing", now > 0.0 && before - now >= r("thaw_cm"));
            for f in &self.facts(st, self.middle(q), true, &|_| false)?.is {
                on(&format!("lake:{f}"), true);
            }
        }
        on("on a summit", self.on_summit(feet));
        Ok(m)
    }
}

/// So many days before, round the year.
fn back(day: f64, days: f64) -> f64 {
    (day - 1.0 - days).rem_euclid(crate::sky::DAYS as f64) + 1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::tests::on_the_test_map;

    fn has(m: &Moment, all: &[&str]) -> bool {
        all.iter().all(|f| m.contains(*f))
    }

    #[test]
    fn a_moment_tells_the_hour_the_season_and_the_weather() {
        on_the_test_map("moment", |land| {
            let at = |day: f64, hour: f64, weather: &str| {
                let st = State {
                    day,
                    hour,
                    weather: weather.into(),
                    ..land.start.clone()
                };
                land.true_of(&st, &|_| 3).unwrap()
            };
            let noon = at(196.0, 12.0, "clear");
            assert!(has(&noon, &["weather:clear", "day", "summer", "long days"]));
            assert!(!noon.contains("night") && !noon.contains("freezing"));
            assert!(has(&at(196.0, 9.0, "rain"), &["wet weather", "morning"]));
            assert!(at(196.0, 3.5, "clear").contains("dawn"));
            assert!(at(196.0, 20.4, "clear").contains("dusk"));
            assert!(at(30.0, 1.0, "clear").contains("night"));
            // fog over lying snow
            let white = at(30.0, 12.0, "fog");
            assert!(has(&white, &["winter", "short days", "whiteout"]));
        });
    }

    #[test]
    fn a_link_fires_once_when_its_facts_become_true() {
        let need = |n: &str, yes: bool| (n.to_string(), yes);
        let l = Link {
            lines: vec![0],
            when: vec![need("weather:rain", false)],
            needs: vec![need("day", true)],
            priority: 2,
            from: Often::Sometimes,
        };
        let m = |all: &[&str]| all.iter().map(|f| f.to_string()).collect::<Moment>();
        let (wet, dry) = (m(&["weather:rain", "day"]), m(&["day"]));
        assert!(l.fires(&wet, &dry) && !l.fires(&dry, &dry) && !l.fires(&dry, &wet));
        assert!(!l.fires(&wet, &m(&[])), "not at night");
        assert!(Often::Off < Often::Rare && Often::Sometimes < Often::Often);
    }
}
