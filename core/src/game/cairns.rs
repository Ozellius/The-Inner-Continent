//! The explorer's cairns (`cairn.rs`) and the animal trails they find (design, Cairns and AT2;
//! user, 31 Dec, TRANSMISSION 607). A cairn is built and put right standing beside it. A stretch of
//! trail shows from near, in the line of sight, and stays on the map; a good hiker walks it like a
//! faint path.

use super::{At, Game, looking::Act};
use crate::cairn::{Cairn, State};
use crate::land::TRAIL_STEP;
use crate::look::metres;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const TRACKING: &str = "Tracking and hunting";

/// The points found of each trail, by their number along it.
pub type Trails = BTreeMap<String, BTreeMap<u32, At>>;

/// What of them the window has not been told of.
#[derive(Default)]
pub(super) struct NewTrails {
    pub all: bool,
    pub some: BTreeSet<String>,
}

/// The stretches found of a trail, long enough to be one.
fn stretches(own: &BTreeMap<u32, At>, least: f64) -> Vec<Vec<At>> {
    let mut out: Vec<Vec<At>> = Vec::new();
    let mut last = None;
    for (&i, &p) in own {
        match out.last_mut() {
            Some(l) if last == Some(i.wrapping_sub(1)) => l.push(p),
            _ => out.push(vec![p]),
        }
        last = Some(i);
    }
    out.retain(|l| (l.len() - 1) as f64 * TRAIL_STEP >= least);
    out
}

impl Game {
    fn cairn_rule(&self, id: &str) -> f64 {
        self.land.walk.get(id)
    }

    pub(super) fn cairn_state(&self, c: &Cairn) -> State {
        c.state(self.at.day, self.cairn_rule("cairn_wears"))
    }

    /// The nearest cairn within so many metres of a point, fallen ones too.
    fn cairn_by(&self, p: At, near: f64) -> Option<usize> {
        let far = |c: &Cairn| metres([c.x, c.y], p);
        (0..self.cairns.len())
            .filter(|&i| far(&self.cairns[i]) <= near)
            .min_by(|&a, &b| far(&self.cairns[a]).total_cmp(&far(&self.cairns[b])))
    }

    /// Whether a cairn that has not fallen stands so near a point; `days`: at least so old.
    pub(super) fn cairn_stands(&self, p: At, near: f64, days: f64) -> bool {
        (self.cairns.iter()).any(|c| {
            metres([c.x, c.y], p) <= near
                && c.age(self.at.day) >= days
                && self.cairn_state(c) != State::Fallen
        })
    }

    /// What can be done about a cairn where the explorer stands: the one there and how it is, or
    /// what keeps them from building one ("stones": none near; "snow" lies on them; "water").
    pub(super) fn cairn_here(&self) -> Result<Value, String> {
        let feet = self.feet();
        if let Some(i) = self.cairn_by(feet, self.cairn_rule("cairn_apart")) {
            let c = &self.cairns[i];
            return Ok(json!({"kind": c.kind, "state": self.cairn_state(c)}));
        }
        let (free, under) = self.land.stones(feet[0], feet[1], self.at.day)?;
        let no = if self.land.cv.w[self.land.cell(feet[0], feet[1])?] != 0 {
            Some("water")
        } else if under {
            Some("snow")
        } else if !free {
            Some("stones")
        } else {
            None
        };
        Ok(json!({"no": no}))
    }

    /// Hours of the game's clock an action on a cairn of a kind takes.
    fn cairn_hours(&self, kind: &str, share: f64) -> Result<f64, String> {
        let k = (self.land.walk.cairns.kind(kind)).ok_or_else(|| format!("no cairn {kind:?}"))?;
        let less = (1.0 - self.cairn_rule("cairn_skill")) * self.skill / 100.0;
        Ok(self.land.walk.action(k.minutes * share * (1.0 - less)) / 60.0)
    }

    /// Starts building a cairn where the explorer stands: the walk stops.
    pub fn build_cairn(&mut self, kind: &str) -> Result<(), String> {
        let hours = self.cairn_hours(kind, 1.0)?;
        self.settle(true)?;
        let here = self.cairn_here()?;
        if let Some(why) = here["no"].as_str() {
            return Err(format!("cannot build: {why}"));
        }
        if !here["state"].is_null() {
            return Err("cannot build: a cairn is there".into());
        }
        self.begin(Act::Build, Some(kind.into()), hours)
    }

    /// Starts putting the cairn there right again.
    pub fn repair_cairn(&mut self) -> Result<(), String> {
        self.settle(true)?;
        let near = self.cairn_by(self.feet(), self.cairn_rule("cairn_apart"));
        let c = &self.cairns[near.ok_or("no cairn here")?];
        if self.cairn_state(c) == State::Whole {
            return Err("nothing to repair".into());
        }
        let hours = self.cairn_hours(&c.kind, self.cairn_rule("cairn_repair"))?;
        self.begin(Act::Repair, Some(c.kind.clone()), hours)
    }

    /// The cairn is built, or put right.
    pub(super) fn cairn_done(&mut self, act: Act, kind: &str) {
        let feet = self.feet();
        let more = (self.cairn_rule("cairn_lasts") - 1.0) * self.skill / 100.0;
        let stands = self.cairn_rule("cairn_stands") * (1.0 + more);
        let day = self.at.day.round();
        let near = self.cairn_by(feet, self.cairn_rule("cairn_apart"));
        if act == Act::Repair
            && let Some(i) = near
        {
            (self.cairns[i].day, self.cairns[i].stands) = (day, stands);
        } else {
            self.cairns.push(Cairn {
                x: feet[0],
                y: feet[1],
                kind: kind.into(),
                day,
                stands,
            });
        }
        self.fresh.cairns = true;
        let what = if act == Act::Repair {
            "repaired"
        } else {
            "built"
        };
        self.log_now(what, Some(kind.into()));
        self.replan();
    }

    /// Other cairns in place of those there are.
    pub fn raise(&mut self, cairns: Vec<Cairn>) {
        self.cairns = cairns;
        self.fresh.cairns = true;
    }

    pub(super) fn cairns_told(&self) -> Vec<Value> {
        let of =
            |c: &Cairn| json!({"x": c.x, "y": c.y, "kind": c.kind, "state": self.cairn_state(c)});
        self.cairns.iter().map(of).collect()
    }

    // ---- animal trails ----

    /// The stretches of trail that show from here join those found; short gaps over ground
    /// already seen are closed.
    pub(super) fn find_trails(&mut self) {
        let land = self.land.clone();
        let rule = |id: &str| land.library.rule(id);
        let able = (self.skill_of(TRACKING) / rule("trail_skill")).min(1.0);
        let near = rule("trail_near") + (rule("trail_far") - rule("trail_near")) * able;
        let feet = self.feet();
        let clear = |g: &Game, p: &At| land.cell(p[0], p[1]).map_or((0, 0), |k| g.clarity(k));
        for (key, line) in &land.trails {
            let old = self.trails.get(key);
            let new: Vec<usize> = (line.iter().enumerate())
                .filter(|(i, p)| {
                    metres(feet, **p) <= near
                        && old.is_none_or(|o| !o.contains_key(&(*i as u32)))
                        && clear(self, p).0 > 0
                })
                .map(|(i, _)| i)
                .collect();
            if new.is_empty() {
                continue;
            }
            let mut own = self.trails.remove(key).unwrap_or_default();
            own.extend(new.into_iter().map(|i| (i as u32, line[i])));
            let have: Vec<u32> = own.keys().copied().collect();
            for w in have.windows(2) {
                let gap = w[0] as usize + 1..w[1] as usize;
                if f64::from(w[1] - w[0]) * TRAIL_STEP <= rule("trail_gap")
                    && gap.clone().all(|i| clear(self, &line[i]).1 > 0)
                {
                    own.extend(gap.map(|i| (i as u32, line[i])));
                }
            }
            self.trails.insert(key.clone(), own);
            self.new_trails.some.insert(key.clone());
        }
    }

    /// Whether the explorer is on an animal trail that was found.
    pub(super) fn by_trail(&self, p: At) -> bool {
        let on = self.land.walk.get("path_merge") / 2.0;
        (self.trails.values().flat_map(BTreeMap::values)).any(|&q| metres(p, q) <= on)
    }

    /// The trails found that the explorer walks like paths: with enough skill only.
    pub(super) fn trails_walked(&self) -> Vec<Vec<At>> {
        if self.skill < self.cairn_rule("trail_skill") {
            return Vec::new();
        }
        let least = self.land.library.rule("trail_least");
        let on = |p: &At| self.land.cell(p[0], p[1]).is_ok();
        (self.trails.values().flat_map(|own| stretches(own, least)))
            .filter(|l| l.iter().all(on))
            .collect()
    }

    pub(super) fn trails_told(&mut self) -> Option<Value> {
        let new = std::mem::take(&mut self.new_trails);
        if !new.all && new.some.is_empty() {
            return None;
        }
        let least = self.land.library.rule("trail_least");
        let r = |v: f64| (v * 1e5).round() / 1e5;
        let of = |own: &BTreeMap<u32, At>| -> Value {
            let all = stretches(own, least).into_iter();
            json!(
                all.map(|l| l.iter().map(|p| p.map(r)).collect())
                    .collect::<Vec<Vec<At>>>()
            )
        };
        let set: serde_json::Map<String, Value> = (self.trails.iter())
            .filter(|(k, _)| new.all || new.some.contains(*k))
            .map(|(k, own)| (k.clone(), of(own)))
            .collect();
        Some(json!({"all": new.all, "set": set}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Kept, Pause};
    use crate::land::Land;
    use crate::land::tests::on_the_test_map;
    use crate::testmap::State as At0;
    use std::sync::Arc;

    fn at(land: &Arc<Land>, p: At, day: f64) -> Game {
        let mut g = Game::new(land.clone(), true);
        put(&mut g, p, day);
        g
    }

    fn put(g: &mut Game, p: At, day: f64) {
        let s = At0 {
            x: p[0],
            y: p[1],
            day,
            hour: 12.0,
            ..g.state().clone()
        };
        g.set(s).unwrap();
        g.settle(true).unwrap();
    }

    /// Dry ground with loose stones near, or without.
    fn spot(land: &Land, stony: bool) -> At {
        let n = land.cv.n;
        let dry = |k: &usize| land.cv.w[*k] == 0 && land.cliffs[*k] == 0;
        let has = |p: At| land.stones(p[0], p[1], 196.0).unwrap().0;
        (20 * n..n * (n - 20))
            .step_by(97)
            .filter(dry)
            .map(|k| land.middle(k))
            .find(|&p| has(p) == stony)
            .unwrap()
    }

    #[test]
    fn a_cairn_is_built_of_stones_wears_and_is_put_right() {
        on_the_test_map("cairns", |land| {
            let mut g = at(&land, spot(&land, false), 196.0);
            assert_eq!(g.cairn_here().unwrap()["no"], "stones");
            assert!(g.build_cairn("small").is_err() && g.build_cairn("tower").is_err());
            let p = spot(&land, true);
            put(&mut g, p, 196.0);
            assert!(g.cairn_here().unwrap()["no"].is_null() && g.repair_cairn().is_err());
            // it takes its time, as an action done standing, half of it for a master
            let hours = land.walk.action(15.0) / 60.0;
            let from = g.state().hour;
            g.build_cairn("small").unwrap();
            g.advance(hours * 0.9).unwrap();
            assert!(g.busy() && g.cairns.is_empty());
            g.advance(hours).unwrap();
            assert!(!g.busy() && g.cairns.len() == 1);
            assert!((g.state().hour - from - hours).abs() < 1e-9);
            let last = g.log().last().unwrap();
            assert_eq!(
                (last.what.as_str(), last.of.as_deref()),
                ("built", Some("small"))
            );
            g.equip(100.0, true, true);
            assert!((g.cairn_hours("small", 1.0).unwrap() - hours / 2.0).abs() < 1e-9);
            // no second one beside it, and nothing to repair yet
            assert!(g.build_cairn("large").is_err() && g.repair_cairn().is_err());
            // it shows on the map and to a look; worn after a season, fallen after two
            let told = |g: &mut Game| g.news().unwrap().unwrap().told["cairns"][0]["state"].clone();
            assert_eq!(told(&mut g), "whole");
            assert_eq!(g.look_at(p).unwrap()["id"], "LK-0200");
            put(&mut g, p, 300.0);
            assert_eq!(told(&mut g), "worn");
            put(&mut g, p, 20.0);
            assert_eq!(told(&mut g), "fallen");
            // put right by a master it stands for two
            put(&mut g, p, 300.0);
            g.repair_cairn().unwrap();
            g.advance(1.0).unwrap();
            assert!(g.cairns.len() == 1 && g.cairns[0].stands == 182.5);
            assert_eq!(g.log().last().unwrap().what, "repaired");
            put(&mut g, p, 110.0);
            assert_eq!(told(&mut g), "whole");
            let k: Kept =
                serde_json::from_value(serde_json::to_value(g.keep().unwrap()).unwrap()).unwrap();
            g.clear().unwrap();
            assert!(g.cairns.is_empty());
            g.open(k, None).unwrap();
            assert_eq!(g.cairns.len(), 1);
        });
    }

    #[test]
    fn a_trail_shows_from_near_and_stays() {
        on_the_test_map("trails", |land| {
            // beside the middle of a trail in the open
            let open = |p: &At| {
                let k = land.cell(p[0], p[1]).unwrap();
                land.cv.w[k] == 0 && !crate::testmap::wooded(land.cv.v[k])
            };
            let (key, line) = (land.trails.iter())
                .find(|(_, l)| l.len() > 24 && l[4..21].iter().all(open))
                .unwrap();
            let mid = line[12];
            let far = [mid[0] + 1.0, mid[1] + 1.0];
            let mut g = at(&land, far, 196.0);
            let own = |g: &Game| g.trails.get(key).map_or(0, |t| t.len());
            assert_eq!(own(&g), 0);
            put(&mut g, mid, 196.0);
            let found = own(&g);
            // (150 m to both sides, where it is straight)
            assert!((8..=line.len()).contains(&found), "{found}");
            assert!(g.trails[key].values().all(|q| metres(*q, mid) <= 150.0));
            let told = g.trails_told().unwrap();
            assert!(told["set"][key][0].as_array().unwrap().len() >= 4);
            assert!(g.trails_told().is_none());
            // left behind, it stays; a tracker sees them from afar
            put(&mut g, far, 196.0);
            assert_eq!(own(&g), found);
            let all = |g: &Game| g.trails.values().map(|t| t.len()).sum::<usize>();
            let before = all(&g);
            g.learn(TRACKING, 40.0);
            put(&mut g, mid, 197.0);
            assert!(all(&g) > before);
            // only a good hiker walks them like paths
            assert!(g.trails_walked().is_empty());
            g.equip(90.0, true, true);
            assert!(!g.trails_walked().is_empty());
            let kept = g.keep().unwrap().trails;
            g.forget();
            assert!(g.trails.is_empty() && !kept.is_empty());
        });
    }

    /// Points found next to each other are a stretch; a short one is not drawn yet.
    #[test]
    fn stretches_of_points() {
        let own: BTreeMap<u32, At> = [0, 1, 2, 3, 7, 8, 12, 13, 14, 15, 16]
            .map(|i| (i, [f64::from(i), 0.0]))
            .into();
        let long: Vec<usize> = stretches(&own, 60.0).iter().map(Vec::len).collect();
        assert_eq!(long, [4, 5]);
    }

    /// The clock while the player writes goes by the pause of the world.
    #[test]
    fn writing_slows_the_clock() {
        on_the_test_map("pause", |land| {
            let mut g = Game::new(land, true);
            assert_eq!(g.slowed(), 1.0);
            g.writes(true);
            for (how, slowed) in [
                (Pause::Slowed, 0.125),
                (Pause::Real, 0.0),
                (Pause::None, 1.0),
            ] {
                g.set_pause(how);
                assert_eq!(g.slowed(), slowed);
            }
            g.set_pause(Pause::Real);
            assert_eq!(g.keep().unwrap().pause, Pause::Real);
            g.writes(false);
            assert_eq!(g.slowed(), 1.0);
        });
    }
}
