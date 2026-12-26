//! The scenarios of the sandbox (part 4 of TRANSMISSION 511, 565): ready-made situations on the
//! fixed test map, each a start and a list of steps, and their replay. A step sets the date, the
//! hour, the weather, the place or the Hiking skill, walks to a point, or checks a measure against what is expected. A replay
//! stops at the first wrong result. The sandbox shows it, `worldgen testmap scenarios` runs them
//! all without a window (CI). Data: `data/source/sandbox/`.
//!
//! The walk is the sandbox's own (`client/src/walk.ts`), without its pictures: the way is asked
//! again every `look_again` metres, from where the feet are, and may slide off its line.

use crate::drift::Astray;
use crate::testmap::{self, Land, Question, State};
use crate::walk::{Ask, Point, Stop, table};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

/// A line walked is written with a point every so many metres.
const LINE: f64 = 20.0;
/// A walk never asks for its way more often than this.
const MOST_TURNS: usize = 2000;

#[derive(Clone, Debug, PartialEq)]
enum Do {
    Day(f64),
    Hour(f64),
    Weather(String),
    Walk([f64; 2]),
    /// Puts the explorer elsewhere; their line up to there no longer counts.
    Place([f64; 2]),
    Hiking(f64),
    Check {
        measure: String,
        least: Option<f64>,
        most: Option<f64>,
    },
}

#[derive(Clone, Debug)]
struct Step {
    id: String,
    text: String,
    act: Do,
}

/// A scenario as the data has it.
#[derive(Clone, Debug)]
pub struct Scenario {
    pub id: String,
    pub name: String,
    x: f64,
    y: f64,
    day: f64,
    hour: f64,
    weather: String,
    skill: f64,
    rig: bool,
    lamp: bool,
    steps: Vec<Step>,
}

/// What a step gave.
#[derive(Clone, Debug, Serialize)]
pub struct Done {
    pub id: String,
    pub text: String,
    pub ok: bool,
    /// The state after it.
    pub state: State,
    /// What was found, and what was expected (a check), or what went wrong.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wanted: Option<String>,
    /// The line walked, km.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub line: Vec<[f64; 2]>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Replay {
    pub id: String,
    pub name: String,
    pub ok: bool,
    /// The steps up to the first wrong one, and how many there are in all.
    pub done: Vec<Done>,
    pub steps: usize,
}

fn text(v: &Value, k: &str) -> Result<String, String> {
    (v[k].as_str().map(str::to_string)).ok_or_else(|| format!("{}: no {k}", v["id"]))
}

fn number(v: &Value, k: &str) -> Result<f64, String> {
    v[k].as_f64().ok_or_else(|| format!("{}: no {k}", v["id"]))
}

fn step(v: &Value) -> Result<Step, String> {
    let act = match text(v, "do")?.as_str() {
        "day" => Do::Day(number(v, "value")?),
        "hour" => Do::Hour(number(v, "value")?),
        "weather" => Do::Weather(text(v, "weather")?),
        "walk" => Do::Walk([number(v, "x")?, number(v, "y")?]),
        "place" => Do::Place([number(v, "x")?, number(v, "y")?]),
        "hiking" => Do::Hiking(number(v, "value")?),
        "check" => {
            let (least, most) = (v["least"].as_f64(), v["most"].as_f64());
            if least.is_none() && most.is_none() {
                return Err(format!("{}: a check needs a least or a most", v["id"]));
            }
            let measure = text(v, "measure")?;
            Do::Check {
                measure,
                least,
                most,
            }
        }
        o => return Err(format!("{}: unknown step {o}", v["id"])),
    };
    Ok(Step {
        id: text(v, "id")?,
        text: text(v, "text")?,
        act,
    })
}

/// The scenarios of the data, in their order.
pub fn load(root: &Path) -> Result<Vec<Scenario>, String> {
    let rows = table(root, "sandbox/scenario_steps.json")?;
    (table(root, "sandbox/scenarios.json")?.iter())
        .map(|v| {
            let id = text(v, "id")?;
            let steps = (rows.iter().filter(|r| r["scenario"] == id.as_str()))
                .map(step)
                .collect::<Result<_, _>>()?;
            Ok(Scenario {
                name: text(v, "name")?,
                x: number(v, "x")?,
                y: number(v, "y")?,
                day: number(v, "day")?,
                hour: number(v, "hour")?,
                weather: text(v, "weather")?,
                skill: number(v, "hiking")?,
                rig: v["rig"] == true,
                lamp: v["lamp"] == true,
                steps,
                id,
            })
        })
        .collect()
}

/// The name and unit of each measure.
fn measures(root: &Path) -> Result<HashMap<String, (String, String)>, String> {
    (table(root, "sandbox/scenario_measures.json")?.iter())
        .map(|v| {
            let unit = v["unit"].as_str().unwrap_or("").to_string();
            Ok((text(v, "id")?, (text(v, "name")?, unit)))
        })
        .collect()
}

/// A walk that has ended.
#[derive(Clone, Debug, Default)]
struct Walked {
    m: f64,
    hours: f64,
    effort: f64,
    fords: usize,
    /// How far the feet are from where the explorer believes they are, m.
    off: f64,
    noticed: bool,
    stop: Option<Stop>,
    line: Vec<[f64; 2]>,
}

/// The way at a distance from its start.
fn spot(p: &[Point], m: f64) -> Point {
    let i = p.iter().position(|q| q.m >= m).unwrap_or(p.len() - 1);
    let (a, b) = (&p[i.saturating_sub(1)], &p[i]);
    let t = ((m - a.m) / (b.m - a.m).max(1e-9)).clamp(0.0, 1.0);
    let mid = |f: fn(&Point) -> f64| f(a) + (f(b) - f(a)) * t;
    Point {
        x: mid(|q| q.x),
        y: mid(|q| q.y),
        z: mid(|q| q.z),
        m: mid(|q| q.m),
        hours: mid(|q| q.hours),
        effort: mid(|q| q.effort),
        ford: None,
        known: b.known,
        why: Vec::new(),
    }
}

/// A scenario being replayed.
struct Play<'a> {
    land: &'a Land<'a>,
    s: &'a Scenario,
    at: State,
    /// The Hiking skill, 0 to 100.
    skill: f64,
    walked: Walked,
    /// The lines walked before, with their time (hours of the year).
    trail: Vec<([f64; 2], f64)>,
}

impl Play<'_> {
    fn time(&self) -> f64 {
        self.at.day * 24.0 + self.at.hour
    }

    /// Lets the hours pass.
    fn pass(&mut self, hours: f64) {
        let h = self.at.hour + hours;
        let days = (h / 24.0).floor();
        self.at.hour = h - days * 24.0;
        self.at.day = (self.at.day - 1.0 + days).rem_euclid(crate::sky::DAYS as f64) + 1.0;
    }

    /// Walks to a point, all the ground known.
    fn walk(&mut self, to: [f64; 2]) -> Result<Walked, String> {
        let r = &self.land.walk;
        let start = [self.at.x, self.at.y];
        let began = [start[0], start[1], self.at.day, self.at.hour];
        let old = self.time() - r.get("trail_hours");
        let trail: Vec<[f64; 2]> = (self.trail.iter())
            .filter(|p| p.1 >= old && self.skill >= r.get("drift_own_skill"))
            .map(|p| p.0)
            .collect();
        let mut w = Walked {
            line: vec![start],
            ..Walked::default()
        };
        let mut off = [0.0, 0.0];
        // the straight lines walked since the explorer last knew where they were
        let mut leg = start;
        let mut heading = None;
        for _ in 0..MOST_TURNS {
            let at = [self.at.x, self.at.y];
            let q = Question {
                ask: Ask {
                    at,
                    from: start,
                    to: vec![to],
                    rig: self.s.rig,
                    straight: false,
                    heading,
                },
                day: self.at.day,
                hour: self.at.hour,
                weather: self.at.weather.clone(),
                lamp: self.s.lamp,
                astray: Some(Astray {
                    skill: self.skill,
                    began,
                    off,
                    walked: w.m,
                    long: (to[0] - leg[0]).hypot(to[1] - leg[1]) * 1000.0,
                    trail: trail.clone(),
                }),
                paths: Default::default(),
                times: 0,
            };
            let (way, slide) = self.land.astray(&q, None)?;
            let Some(end) = way.points.last().map(|p| p.m) else {
                w.stop = way.stop;
                break;
            };
            let next = r.get("look_again").max(slide.calm).min(end);
            let on = slide.notice.map_or(next, |m| m.min(next));
            w.noticed = slide.notice.is_some_and(|m| m <= next);
            let (here, before) = (
                spot(&way.points, on),
                spot(&way.points, (on - 5.0).max(0.0)),
            );
            for i in 1..=(on / LINE).ceil() as usize {
                let p = spot(&way.points, (i as f64 * LINE).min(on));
                w.line.push([p.x, p.y]);
                self.trail.push(([p.x, p.y], self.time() + p.hours));
            }
            w.fords += (way.points.iter())
                .filter(|p| p.ford.is_some() && p.m > 0.0 && p.m <= on)
                .count();
            w.m += on;
            w.hours += here.hours;
            w.effort += here.effort;
            for (o, per) in off.iter_mut().zip(slide.per) {
                *o += per * on.min(slide.span);
            }
            w.off = off[0].hypot(off[1]) * 1000.0;
            (self.at.x, self.at.y) = (here.x, here.y);
            self.pass(here.hours);
            heading = Some([here.x - before.x, here.y - before.y]);
            if slide.sure && w.off < 5.0 {
                leg = [here.x, here.y];
            }
            if w.noticed {
                break;
            }
            if on >= end - 0.01 {
                w.stop = way.stop;
                break;
            }
        }
        Ok(w)
    }

    /// The area in view at this hour, map detail, km².
    fn in_view(&self, far: f64) -> Result<f64, String> {
        let (l, st) = (self.land, &self.at);
        let at = (st.x - st.x0, st.y - st.y0);
        let (eye, most) = (l.sky.rule("eye_height"), l.sky.rule("dim_most"));
        let seen = crate::see::from(l.root, &l.cv, &l.tall, at, far, eye, most)?;
        let cell = st.km / l.cv.n as f64;
        Ok(seen.clear.iter().filter(|&&c| c > 0).count() as f64 * cell * cell)
    }

    /// A measure of the moment: from the sandbox's own day table, or of the last walk.
    fn measure(&self, id: &str) -> Result<f64, String> {
        let w = &self.walked;
        let is = |yes: bool| Ok(f64::from(u8::from(yes)));
        match id {
            "walked" => return Ok(w.m),
            "walk_time" => return Ok(w.hours),
            "effort" => return Ok(w.effort / w.m.max(1.0)),
            "fords" => return Ok(w.fords as f64),
            "off" => return Ok(w.off),
            "arrived" => return is(w.m > 0.0 && w.stop.is_none() && !w.noticed),
            "noticed" => return is(w.noticed),
            "stopped_cliff" => return is(w.stop == Some(Stop::Cliff)),
            "stopped_water" => return is(w.stop == Some(Stop::Water)),
            "stopped_gorge" => return is(w.stop == Some(Stop::Gorge)),
            "stopped_river" => return is(w.stop == Some(Stop::River)),
            "stopped_ice" => return is(w.stop == Some(Stop::Ice)),
            "hour" => return Ok(self.at.hour),
            "day" => return Ok(self.at.day),
            _ => {}
        }
        let d = testmap::day(self.land.root, self.land.dir, &self.at, self.land.year_dir)?;
        let row = &d["rows"][(self.at.hour / 24.0 * testmap::STEPS as f64).round() as usize];
        let v = match id {
            "sun_height" => &row[0],
            "light" => &row[3],
            "sight_shapes" => &row[4],
            "sight_detail" => &row[5],
            "sight_symbols" => &row[6],
            "in_view" => return self.in_view(row[5].as_f64().unwrap_or(0.0)),
            "in_shade" => return is(row[8] == true),
            "sheltered" => return is(d["sheltered"] == true),
            "day_length" => &d["day_length"],
            "snow" => &d["snow_cm"],
            "lake_ice" => &d["ice_cm"],
            "air" => &d["air_c"],
            "rivers" => &d["flow"],
            o => return Err(format!("no way to measure {o}")),
        };
        v.as_f64().ok_or_else(|| format!("{id}: not a number"))
    }
}

/// A number as short as it stays exact enough.
fn short(v: f64) -> String {
    let k = if v.abs() < 10.0 { 100.0 } else { 1.0 };
    format!("{}", (v * k).round() / k)
}

fn wanted(least: Option<f64>, most: Option<f64>, unit: &str) -> String {
    let u = if unit.is_empty() {
        String::new()
    } else {
        format!(" {unit}")
    };
    match (least, most) {
        (Some(a), Some(b)) if a == b => format!("{}{u}", short(a)),
        (Some(a), Some(b)) => format!("{} to {}{u}", short(a), short(b)),
        (Some(a), None) => format!("at least {}{u}", short(a)),
        (None, b) => format!("at most {}{u}", short(b.unwrap_or(0.0))),
    }
}

/// "yes" and "no" for the measures of that unit.
fn said(v: f64, unit: &str) -> String {
    match unit {
        "yes or no" => if v > 0.5 { "yes" } else { "no" }.to_string(),
        "" => short(v),
        u => format!("{} {u}", short(v)),
    }
}

fn replay(land: &Land, s: &Scenario, names: &HashMap<String, (String, String)>) -> Replay {
    let mut p = Play {
        land,
        s,
        at: State {
            x: s.x,
            y: s.y,
            day: s.day,
            hour: s.hour,
            weather: s.weather.clone(),
            ..land.start.clone()
        },
        skill: s.skill,
        walked: Walked::default(),
        trail: Vec::new(),
    };
    let mut done = Vec::new();
    for st in &s.steps {
        let (mut found, mut want, mut line) = (None, None, Vec::new());
        let mut go = || -> Result<bool, String> {
            match &st.act {
                Do::Day(d) => p.at.day = *d,
                // (an hour already past is tomorrow's)
                Do::Hour(h) => {
                    let on = h - p.at.hour;
                    p.pass(if on < 0.0 { on + 24.0 } else { on });
                    p.at.hour = *h;
                }
                Do::Weather(w) => p.at.weather.clone_from(w),
                Do::Place([x, y]) => {
                    (p.at.x, p.at.y) = (*x, *y);
                    p.trail.clear();
                }
                Do::Hiking(v) => p.skill = v.clamp(0.0, 100.0),
                Do::Walk(to) => {
                    p.walked = p.walk(*to)?;
                    line.clone_from(&p.walked.line);
                    found = Some(format!(
                        "{} m in {} h",
                        short(p.walked.m),
                        short(p.walked.hours)
                    ));
                }
                Do::Check {
                    measure,
                    least,
                    most,
                } => {
                    let v = p.measure(measure)?;
                    let (name, unit) = names
                        .get(measure)
                        .ok_or_else(|| format!("unknown measure {measure}"))?;
                    found = Some(format!("{name}: {}", said(v, unit)));
                    want = Some(if unit == "yes or no" {
                        said(least.unwrap_or(0.0), unit)
                    } else {
                        wanted(*least, *most, unit)
                    });
                    return Ok(least.is_none_or(|a| v >= a) && most.is_none_or(|b| v <= b));
                }
            }
            // (a place or a day that is not on the map is a wrong step too)
            let state = serde_json::to_string(&p.at).map_err(|e| e.to_string())?;
            testmap::other_state(land.dir, &land.sky, &state)?;
            Ok(true)
        };
        let ok = go().unwrap_or_else(|e| {
            found = Some(e);
            false
        });
        done.push(Done {
            id: st.id.clone(),
            text: st.text.clone(),
            ok,
            state: p.at.clone(),
            found,
            wanted: want,
            line,
        });
        if !ok {
            break;
        }
    }
    Replay {
        id: s.id.clone(),
        name: s.name.clone(),
        ok: !s.steps.is_empty() && done.iter().all(|d| d.ok),
        done,
        steps: s.steps.len(),
    }
}

/// Replays one scenario, for the sandbox. `year_dir`: where `testmap::year` wrote its files.
pub fn one(root: &Path, dir: &Path, year_dir: &Path, id: &str) -> Result<String, String> {
    let all = load(root)?;
    let s = (all.iter().find(|s| s.id == id)).ok_or_else(|| format!("no scenario {id}"))?;
    let land = Land::load(root, dir, year_dir)?;
    serde_json::to_string(&replay(&land, s, &measures(root)?)).map_err(|e| e.to_string())
}

/// Checks that the test map is the one approved, then replays every scenario and prints what each
/// step gave; an error when anything is wrong.
pub fn all(root: &Path, dir: &Path) -> Result<(), String> {
    let hash = testmap::hash(dir, &testmap::state(dir)?)?;
    let kept = std::fs::read_to_string(dir.join("hash.txt")).map_err(|e| e.to_string())?;
    println!("test map {hash}");
    if hash != kept.trim() {
        return Err(format!("the test map changed: {} expected", kept.trim()));
    }
    let year = std::env::temp_dir().join(format!("scenarios_{}", std::process::id()));
    let run = || {
        testmap::year(root, dir, &year)?;
        let (land, names) = (Land::load(root, dir, &year)?, measures(root)?);
        Ok::<_, String>(crate::sites::par::par_map(&load(root)?, |s| {
            replay(&land, s, &names)
        }))
    };
    let made = run();
    // (only the folder made here)
    if let Err(e) = std::fs::remove_dir_all(&year) {
        eprintln!("{}: {e}", year.display());
    }
    let mut wrong = Vec::new();
    for r in made? {
        println!("\n{} ({})", r.name, r.id);
        for d in &r.done {
            let mark = if d.ok { "ok    " } else { "WRONG " };
            let found = (d.found.as_ref()).map_or(String::new(), |f| format!(" · {f}"));
            let want = (d.wanted.as_ref()).map_or(String::new(), |f| format!(" (expected {f})"));
            println!("  {mark} {} {}{found}{want}", d.id, d.text);
        }
        if !r.ok {
            println!("  stopped after {} of {} steps", r.done.len(), r.steps);
            wrong.push(r.id);
        }
    }
    if wrong.is_empty() {
        println!("\nscenarios: all as expected");
        Ok(())
    } else {
        Err(format!("scenarios: wrong result in {}", wrong.join(", ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn check(measure: &str, least: Option<f64>, most: Option<f64>) -> Do {
        Do::Check {
            measure: measure.into(),
            least,
            most,
        }
    }

    #[test]
    fn every_scenario_of_the_data_can_be_read_and_checks_something() {
        let (all, names) = (load(&root()).unwrap(), measures(&root()).unwrap());
        assert!(all.len() >= 5);
        for s in &all {
            let checks: Vec<&String> = (s.steps.iter())
                .filter_map(|t| match &t.act {
                    Do::Check { measure, .. } => Some(measure),
                    _ => None,
                })
                .collect();
            assert!(!checks.is_empty(), "{} checks nothing", s.id);
            assert!(checks.iter().all(|m| names.contains_key(*m)), "{}", s.id);
        }
        let n: usize = all.iter().map(|s| s.steps.len()).sum();
        let rows = table(&root(), "sandbox/scenario_steps.json").unwrap();
        assert_eq!(n, rows.len(), "a step of no scenario");
        // a check without a limit, or an unknown step, is refused
        let row =
            |d: &str| serde_json::json!({"id": "a-01", "do": d, "text": "a", "measure": "off"});
        assert!(step(&row("check")).is_err() && step(&row("fly")).is_err());
    }

    /// The replay itself: every measure of the data can be taken, a wrong result ends it there,
    /// and the same scenario always gives the same.
    #[test]
    fn a_replay_stops_at_the_first_wrong_result() {
        let (root, names) = (root(), measures(&root()).unwrap());
        let dir = root.join("data/sandbox/testmap");
        let year = std::env::temp_dir().join(format!("scenario_test_{}", std::process::id()));
        testmap::year(&root, &dir, &year).unwrap();
        let land = Land::load(&root, &dir, &year).unwrap();
        let scenario = |acts: Vec<Do>| Scenario {
            id: "test".into(),
            name: "Test".into(),
            x: land.start.x,
            y: land.start.y,
            day: 196.0,
            hour: 23.0,
            weather: "clear".into(),
            skill: 0.0,
            rig: true,
            lamp: true,
            steps: (acts.into_iter())
                .map(|act| Step {
                    id: "test-01".into(),
                    text: "a".into(),
                    act,
                })
                .collect(),
        };
        let any = |m: &String| check(m, Some(f64::MIN), None);
        let measured = replay(&land, &scenario(names.keys().map(any).collect()), &names);
        // past midnight the date moves on; into the lake the walk stops; the last step never runs
        let s = scenario(vec![
            Do::Hour(11.0),
            check("day", Some(197.0), Some(197.0)),
            Do::Walk([76.8, 84.71]),
            check("stopped_water", Some(1.0), Some(1.0)),
            check("walked", Some(5000.0), None),
            Do::Day(20.0),
        ]);
        let (a, b) = (replay(&land, &s, &names), replay(&land, &s, &names));
        // a place outside the map is a wrong step, not a crash
        let out = replay(&land, &scenario(vec![Do::Place([10.0, 10.0])]), &names);
        std::fs::remove_dir_all(&year).unwrap();
        assert!(measured.ok, "{:?}", measured.done.last());
        assert_eq!((a.ok, a.done.len(), a.steps), (false, 5, 6));
        assert!(a.done[..4].iter().all(|d| d.ok), "{:?}", a.done);
        assert!(a.done[2].line.len() > 3 && a.done[4].wanted.is_some());
        let text = |r: &Replay| serde_json::to_string(r).unwrap();
        assert_eq!(text(&a), text(&b));
        assert!(!out.ok && out.done.len() == 1);
    }
}
