//! Look, Observe and Analyse in the game (design, OA1 to OA5, OB2, LO4): who looks, from where,
//! how clearly and for how long. Look is free and says what the explorer already sees or knows of
//! one spot. Observe and Analyse are done standing still and take their time: Observe finds what
//! lies in the line of sight, up to a limit for each kind, Analyse measures what is near (user, 29 Dec, TRANSMISSION
//! 583, 587 and 589). A hidden place shows by itself once the explorer comes near it.

use super::{At, Game, OBSERVATION};
use crate::know::level;
use crate::land::farther;
use crate::look::{Facts, FirstSight, Place, Told, metres, side, to_line};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Statements shown in the window at most.
pub(super) const SHOWN: usize = 30;
/// Analyse gives exact results.
const EXACT: u8 = 3;
/// What was already said this near on the same day is not new, m.
const SAME: f64 = 300.0;
/// The last points of the line behind are the steps just taken, not a trail.
const RECENT: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Act {
    Look,
    Observe,
    Analyse,
    /// A hidden place that showed by itself, from near.
    Seen,
    /// Building a cairn, and putting it right.
    Build,
    Repair,
}

impl Act {
    fn kind(self) -> &'static str {
        match self {
            Act::Observe => "Observe",
            Act::Analyse => "Analyse",
            _ => "Look",
        }
    }
}

/// An action done standing under way.
#[derive(Clone, Debug, Serialize)]
pub(super) struct Doing {
    pub(super) act: Act,
    /// What it is about; none: all in sight.
    at: Option<At>,
    /// The kind of cairn.
    of: Option<String>,
    /// Hours of the game's clock it has taken, and takes.
    done: f64,
    hours: f64,
}

/// Something Look, Observe or Analyse said, with the line's ID.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Statement {
    pub act: Act,
    pub id: String,
    pub text: String,
    pub day: f64,
    pub hour: f64,
    /// What it is about, and where it lay from the explorer: metres and side; none: the whole.
    #[serde(default)]
    pub at: Option<At>,
    #[serde(default)]
    pub m: f64,
    #[serde(default)]
    pub side: String,
    /// How clearly it showed, 1 to 3.
    pub clarity: u8,
}

/// A hidden place the explorer has found: it stays on the map.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Find {
    pub key: String,
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub day: f64,
}

impl Game {
    pub(super) fn skill_of(&self, name: &str) -> f64 {
        match name {
            "Hiking" => self.skill,
            n => self.skills.get(n).copied().unwrap_or(0.0),
        }
    }

    /// Sets a skill besides Hiking (sandbox).
    pub fn learn(&mut self, name: &str, level: f64) {
        self.skills.insert(name.into(), level.clamp(0.0, 100.0));
        self.fresh.gear = true;
        if name == OBSERVATION {
            (self.light, self.fresh.day) = (true, true);
        }
    }

    /// How clearly a cell shows now, and at its best so far (all, where nobody looks).
    pub(super) fn clarity(&self, k: usize) -> (u8, u8) {
        (self.know.as_ref()).map_or((3, 3), |w| (level(w.now[k]), level(w.best[k])))
    }

    /// All that was said and is kept, the last at the end.
    pub fn statements(&self) -> &[Statement] {
        &self.seen
    }

    /// Hidden places found so far.
    pub fn found_places(&self) -> usize {
        self.finds.len()
    }

    fn found(&self, p: &Place) -> bool {
        !p.hidden || self.finds.iter().any(|f| f.key == p.key)
    }

    /// What is true at a point, as far as the explorer can tell.
    pub(super) fn facts(&self, p: At, now: bool) -> Result<Facts, String> {
        let mut f = self.land.facts(&self.at, p, now, &|q| self.found(q))?;
        let near = self.land.library.rule("own_trail");
        let line =
            |l: &&crate::paths::Line| (l.points.windows(2)).any(|w| to_line(p, w[0], w[1]) <= near);
        if let Some(best) = self.lines.iter().filter(line).map(|l| l.level).max() {
            f.add(if best > 1 { "path:worn" } else { "path:faint" });
        }
        let old = self.trail.len().saturating_sub(RECENT);
        let own = |q: &[f64; 3]| metres([q[0], q[1]], p) <= near;
        if now && self.trail[..old].iter().flatten().any(own) {
            f.add("own trail");
        }
        if self.cairn_stands(p, self.land.library.rule("own_cairn"), 0.0) {
            f.add("own cairn");
        }
        if now && self.land.touch(self.feet(), p) {
            f.add("contact");
        }
        Ok(f)
    }

    fn lines_for(&self, act: Act, f: &Facts, clarity: u8, of_place: bool) -> Vec<Told> {
        let skill = |name: &str| self.skill_of(name);
        (self.land.library).told(act.kind(), f, clarity, of_place, &skill)
    }

    fn statement(&self, act: Act, t: Told, at: Option<At>, clarity: u8) -> Statement {
        let feet = self.feet();
        Statement {
            act,
            id: t.id,
            text: t.text,
            day: self.at.day,
            hour: self.at.hour,
            at,
            m: at.map_or(0.0, |p| metres(feet, p).round()),
            side: at.map_or(String::new(), |p| side(feet, p).into()),
            clarity,
        }
    }

    fn told_now(&mut self, all: Vec<Statement>) {
        self.seen.extend(all);
        let keep = self.land.library.rule("kept") as usize;
        let more = self.seen.len().saturating_sub(keep);
        self.seen.drain(..more);
        self.fresh.seen = true;
    }

    /// What the menu of a point offers: how far it is, how clearly it shows now and is known,
    /// whether
    /// an Observe reaches it, and what keeps Analyse from it: too far, or nothing to measure there.
    pub fn aim(&self, p: At) -> Result<Value, String> {
        let k = self.land.cell(p[0], p[1])?;
        let (now, best) = self.clarity(k);
        let m = metres(self.feet(), p);
        let reach = self.land.library.rule("analyse_reach");
        let nothing = || -> Result<bool, String> {
            Ok(self
                .lines_for(Act::Analyse, &self.facts(p, true)?, EXACT, false)
                .is_empty())
        };
        let no = if m > reach {
            Some("far")
        } else if nothing()? {
            Some("nothing")
        } else {
            None
        };
        let sees = self.observes(k)?;
        // (a cairn is built where the explorer stands)
        let cairn = if m <= reach {
            self.cairn_here()?
        } else {
            Value::Null
        };
        Ok(json!({
            "m": m.round(), "now": now, "best": best, "observe": sees, "analyse": no,
            "reach": reach, "cairn": cairn,
        }))
    }

    /// Whether an Observe reaches a cell: in sight, or behind thin plants or bad weather only.
    fn observes(&self, k: usize) -> Result<bool, String> {
        if self.clarity(k).0 > 0 {
            return Ok(true);
        }
        let far = (self.land).observed_from(&self.at, self.skill_of(OBSERVATION))?[0];
        let m = metres(self.feet(), self.land.middle(k));
        Ok(m <= far && self.land.look_through(&self.at, far)[k] > 0)
    }

    /// Look: one line on a spot, at once.
    pub fn look_at(&mut self, p: At) -> Result<Value, String> {
        self.settle(true)?;
        let k = self.land.cell(p[0], p[1])?;
        let (now, best) = self.clarity(k);
        if best == 0 {
            return Ok(Value::Null);
        }
        let f = self.facts(p, now > 0)?;
        let line = self
            .lines_for(Act::Look, &f, best, false)
            .into_iter()
            .next();
        let plain = || self.land.plain(k, f.is.contains("snow"));
        let Some(t) = line.or_else(|| plain().filter(|_| best > 1)) else {
            return Ok(Value::Null);
        };
        let s = self.statement(Act::Look, t, Some(p), best);
        let v = super::told(&s)?;
        // (looked at again: said again, not written twice)
        let same = |o: &Statement| {
            o.act == Act::Look && o.id == s.id && o.at.is_some_and(|q| metres(q, p) < SAME)
        };
        if self.seen.last().is_some_and(same) {
            self.seen.pop();
        }
        self.told_now(vec![s]);
        Ok(v)
    }

    /// Starts an Observe (of all in sight, or of a point) or an Analyse: the walk stops.
    pub fn start(&mut self, act: Act, at: Option<At>) -> Result<(), String> {
        self.settle(true)?;
        let lib = &self.land.library;
        let seconds = match act {
            Act::Observe => lib.rule("observe_seconds"),
            Act::Analyse => lib.rule("analyse_seconds"),
            _ => return Err("not an action of the eyes that takes time".into()),
        };
        if act == Act::Analyse {
            let no = self.aim(at.ok_or("nothing to analyse")?)?["analyse"].clone();
            if let Some(why) = no.as_str() {
                return Err(format!("cannot analyse: {why}"));
            }
        } else if let Some(p) = at
            && !self.observes(self.land.cell(p[0], p[1])?)?
        {
            return Err("out of sight".into());
        }
        let less = (1.0 - lib.rule("time_skill")) * self.skill_of(OBSERVATION) / 100.0;
        let hours = seconds * (1.0 - less) / 3600.0 * self.pace();
        self.begin_at(act, at, None, hours)
    }

    /// Starts an action done standing where the explorer is; the walk stops.
    pub(super) fn begin(&mut self, act: Act, of: Option<String>, hours: f64) -> Result<(), String> {
        self.begin_at(act, None, of, hours)
    }

    fn begin_at(
        &mut self,
        act: Act,
        at: Option<At>,
        of: Option<String>,
        hours: f64,
    ) -> Result<(), String> {
        self.halt()?;
        self.doing = Some(Doing {
            act,
            at,
            of,
            done: 0.0,
            hours,
        });
        self.fresh.doing = true;
        self.hear()
    }

    /// Leaves an action without its result.
    pub(super) fn give_up(&mut self) {
        self.fresh.doing |= self.doing.take().is_some();
    }

    /// Goes on with it for `most` hours, or to its end; the hours it took.
    pub(super) fn work(&mut self, most: f64) -> Result<f64, String> {
        let Some(d) = &mut self.doing else {
            return Ok(most);
        };
        let took = most.min(d.hours - d.done);
        d.done += took;
        let over = took < most || d.done >= d.hours;
        (self.fresh.doing, self.fresh.state, self.light) = (true, true, true);
        self.pass(took);
        if over && let Some(d) = self.doing.take() {
            self.settle(true)?;
            match (d.act, d.at) {
                (Act::Build | Act::Repair, _) => self.cairn_done(d.act, &d.of.unwrap_or_default()),
                (Act::Analyse, Some(p)) => {
                    let all = self.analysed(p)?;
                    self.told_now(all);
                }
                (_, at) => {
                    let all = self.observed(at)?;
                    self.told_now(all);
                }
            }
            self.hear()?;
        }
        Ok(took)
    }

    fn analysed(&self, p: At) -> Result<Vec<Statement>, String> {
        let f = self.facts(p, true)?;
        let most = self.land.library.rule("statements") as usize;
        let all = self.lines_for(Act::Analyse, &f, EXACT, false).into_iter();
        Ok(all
            .take(most)
            .map(|t| self.statement(Act::Analyse, t, Some(p), EXACT))
            .collect())
    }

    /// The long look of an Observe: as far as the line of sight goes, through thin plants and bad
    /// weather; from a summit the details show farther (OB3, Panorama). The next look round is an
    /// ordinary one; what was seen stays known.
    fn scan(&mut self, top: bool) -> Result<(), String> {
        let skill = self.skill_of(OBSERVATION);
        let mut r = self.land.observed_from(&self.at, skill)?;
        if top && skill >= self.land.library.rule("panorama_skill") {
            r = farther(r, self.land.library.rule("panorama_times"));
        }
        if let Some(k) = &mut self.know {
            let clear = self
                .land
                .look_through(&self.at, self.land.sky.sights[0].ranges[0]);
            let (x, y) = (self.at.x - self.at.x0, self.at.y - self.at.y0);
            k.stand(x, y, &clear, &self.land.stretch);
            k.look(r);
            self.atlas.look(r);
            (self.stand, self.light, self.fresh.know) = (true, true, true);
        }
        Ok(())
    }

    /// The hidden places not found yet that `near` lets through and that show now, with what is
    /// said of each, the nearest first.
    fn finds(
        &self,
        act: Act,
        near: &dyn Fn(&Place) -> bool,
    ) -> Result<Vec<(Statement, Find)>, String> {
        let feet = self.feet();
        let thinner = (act == Act::Observe).then(|| self.land.thinner());
        let mut found = Vec::new();
        for q in (self.land.places.iter()).filter(|q| !self.found(q) && near(q)) {
            let Ok(k) = self.land.cell(q.at[0], q.at[1]) else {
                continue;
            };
            let mut read = self.clarity(k).0;
            // (its ground or the trees over it may show, and not the place itself)
            let high = self.land.library.kinds[&q.kind].height;
            let from = self.land.library.kinds[&q.kind].seen_from;
            // (what the explorer walks on is found whatever the light)
            if self.contact(act, q) {
                read = EXACT;
            } else if read == 0 || !(self.land).shows(&self.at, q.at, high, thinner.as_deref()) {
                continue;
            }
            // (farther than it shows by itself, it is made out at best roughly)
            if from.is_some_and(|m| m > 0.0 && metres(feet, q.at) > m) {
                read = read.min(EXACT - 1);
            }
            // (only what can be told is found)
            if let Some(told) = self.told_of(act, q, read)? {
                let find = Find {
                    key: q.key.clone(),
                    kind: q.kind.clone(),
                    x: q.at[0],
                    y: q.at[1],
                    day: self.at.day,
                };
                found.push((told, find));
            }
        }
        found.sort_by(|a, b| a.0.m.total_cmp(&b.0.m));
        // (two climbing ways from one foot are one place on the map)
        let mut keys = BTreeSet::new();
        found.retain(|(_, f)| keys.insert(f.key.clone()));
        Ok(found)
    }

    /// Whether a place found by contact only (seen from 0 m) is found so now: the explorer stands
    /// on its square of the map or on one of the eight around it (user, 31 Dec).
    fn contact(&self, act: Act, q: &Place) -> bool {
        act == Act::Seen
            && self.land.library.kinds[&q.kind].seen_from == Some(0.0)
            && self.land.touch(self.feet(), q.at)
    }

    /// What is said of a place that shows this clearly.
    fn told_of(&self, act: Act, q: &Place, read: u8) -> Result<Option<Statement>, String> {
        let mut f = (self.land).facts(&self.at, q.at, true, &|o| std::ptr::eq(o, q))?;
        f.slots.insert("DIR", side(self.feet(), q.at).into());
        if self.contact(act, q) {
            f.add("contact");
        }
        // (some show only in good light)
        let light = self.land.light_now(&self.at, self.skill_of(OBSERVATION))?;
        (self.land).blind(&mut f, &self.at, light.light, self.lamp)?;
        // (a kind without a line for things seen from afar says its own)
        let line = [
            (act, read),
            (Act::Look, read),
            (Act::Look, EXACT),
            (Act::Observe, EXACT),
        ]
        .into_iter()
        .find_map(|(a, c)| {
            let t = self.lines_for(a, &f, c, true).into_iter().next()?;
            Some((t, c))
        });
        Ok(line.map(|(t, c)| self.statement(act, t, Some(q.at), c)))
    }

    /// The places that show from afar and whose first sight is a discovery (canyons; rapids and
    /// portages with a boat), where the explorer now sees one for the first time: how many, and
    /// what is said of the nearest.
    pub(super) fn first_seen(&mut self, act: Act) -> Result<(usize, Vec<Statement>), String> {
        if self.know.is_none() {
            return Ok((0, Vec::new()));
        }
        // (a sign shows once its ground was read)
        let shows = |p: At| (self.land.cell(p[0], p[1])).is_ok_and(|k| self.clarity(k).1 >= 2);
        let land = self.land.clone();
        let new: Vec<&Place> = (land.places.iter())
            .filter(|q| match land.library.kinds[&q.kind].told {
                Some(FirstSight::Always) => true,
                Some(FirstSight::Afloat) => self.boat,
                None => false,
            })
            .filter(|q| !self.met.contains(&q.key) && q.signs().any(shows))
            .collect();
        let mut told = Vec::new();
        if !self.quietly {
            for q in &new {
                let read = self.clarity(self.land.cell(q.at[0], q.at[1])?).0.max(1);
                told.extend(self.told_of(act, q, read)?);
            }
        }
        told.sort_by(|a, b| a.m.total_cmp(&b.m));
        told.truncate(self.land.library.rule("statements") as usize);
        let n = if self.quietly { 0 } else { new.len() };
        self.met.extend(new.into_iter().map(|q| q.key.clone()));
        self.quietly = false;
        Ok((n, told))
    }

    /// The hidden places near enough to show by themselves (user, 29 Dec, TRANSMISSION 589).
    pub(super) fn notice(&mut self) -> Result<(), String> {
        self.find_trails();
        let feet = self.feet();
        let near = |q: &Place| {
            let from = self.land.library.kinds[&q.kind].seen_from;
            from.is_some_and(|m| metres(feet, q.at) < m) || self.contact(Act::Seen, q)
        };
        let (mut told, finds): (Vec<_>, Vec<_>) = self.finds(Act::Seen, &near)?.into_iter().unzip();
        let (more, seen) = self.first_seen(Act::Seen)?;
        told.extend(seen);
        if !told.is_empty() {
            self.told_now(told);
        }
        self.found_now(finds, more);
        Ok(())
    }

    /// What an Observe tells: the light that hides all, what it finds, then the state of the
    /// water and the view, which are not said twice a day.
    fn observed(&mut self, at: Option<At>) -> Result<Vec<Statement>, String> {
        let feet = self.feet();
        let top = at.is_none() && self.land.on_summit(feet);
        self.scan(top)?;
        let (more, seen) = self.first_seen(Act::Observe)?;
        let light = self.land.light_now(&self.at, self.skill_of(OBSERVATION))?;
        let none = self.lines_for(Act::Observe, &Facts::default(), EXACT, false);
        let none = none.into_iter().next().ok_or("no line for nothing new")?;
        let of = |f: &Facts, on: Option<At>| -> Vec<Statement> {
            (self.lines_for(Act::Observe, f, EXACT, false).into_iter())
                .filter(|t| t.id != none.id)
                .map(|t| self.statement(Act::Observe, t, on, EXACT))
                .collect()
        };
        let sees = |k: usize| self.clarity(k).0 >= 2;
        let mut state = Vec::new();
        // (what is already found there is read again)
        if let Some(p) = at {
            state.extend(of(&self.facts(p, true)?, Some(p)));
        }
        if let Some(k) = self.land.river_by(at.unwrap_or(feet), &sees) {
            let mut river = Facts::default();
            self.land.river_told(&mut river, &self.at, k)?;
            state.extend(of(&river, Some(self.land.middle(k))));
        }
        if top {
            let mut view = Facts::default();
            view.add("on a summit");
            if self.land.lake_below(feet, &sees) {
                view.add("lake in sight");
            }
            state.extend(of(&view, None));
        }
        state.retain(|s| !self.said_today(s));
        let mut veil = Facts::default();
        (self.land).blind(&mut veil, &self.at, light.light, self.lamp)?;
        let focus = self.land.library.rule("focus_near");
        let near = |q: &Place| {
            let from = self.land.library.kinds[&q.kind].observed_from;
            from.is_some_and(|m| metres(feet, q.at) <= m)
                && at.is_none_or(|p| metres(p, q.at) <= focus)
        };
        let (mut told, finds): (Vec<_>, Vec<_>) =
            self.finds(Act::Observe, &near)?.into_iter().unzip();
        told.extend(seen);
        told.sort_by(|a, b| a.m.total_cmp(&b.m));
        // (what the fog or the dark hides is said when nothing shows through it)
        let mut news = if told.is_empty() {
            of(&veil, None)
        } else {
            told
        };
        news.extend(state);
        news.truncate(self.land.library.rule("statements") as usize);
        if news.is_empty() {
            news.push(self.statement(Act::Observe, none, at, EXACT));
        }
        self.found_now(finds, more);
        Ok(news)
    }

    /// Places found, with so many `more` that need no finding, seen for the first time: the window
    /// says how many. Those found stay on the map.
    fn found_now(&mut self, finds: Vec<Find>, more: usize) {
        let n = finds.len() + more;
        if n == 0 {
            return;
        }
        self.fresh.happened.push(json!({"what": "found", "n": n}));
        self.fresh.finds = true;
        self.finds.extend(finds);
    }

    fn said_today(&self, s: &Statement) -> bool {
        let here = |a: &Statement| match (a.at, s.at) {
            (Some(a), Some(b)) => metres(a, b) <= SAME,
            (a, b) => a.is_none() && b.is_none(),
        };
        (self.seen.iter()).any(|o| o.act == s.act && o.id == s.id && o.day == s.day && here(o))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ford::is_stream;
    use crate::land::Land;
    use crate::land::tests::on_the_test_map;
    use crate::testmap::State;
    use crate::worldgen::tile::{LAKE, POND};
    use std::sync::Arc;

    /// A game with the explorer at a point, on a day at an hour.
    fn at(land: &Arc<Land>, p: At, day: f64, hour: f64) -> Game {
        let mut g = Game::new(land.clone(), true);
        g.set(State {
            x: p[0],
            y: p[1],
            day,
            hour,
            ..land.start.clone()
        })
        .unwrap();
        g.settle(true).unwrap();
        g
    }

    /// Does it to its end; what was said.
    fn done(g: &mut Game, act: Act, on: Option<At>) -> Vec<Statement> {
        let from = g.seen.len();
        g.start(act, on).unwrap();
        g.advance(1.0).unwrap();
        assert!(!g.busy());
        g.seen[from..].to_vec()
    }

    /// Dry ground beside a cell that holds, with the cell.
    fn beside(land: &Land, is: impl Fn(usize) -> bool) -> (At, At) {
        let n = land.cv.n;
        let dry = |k: usize| land.cv.w[k] == 0 && land.cliffs[k] == 0;
        let k = (2 * n..n * (n - 2)).find(|&k| is(k) && dry(k + 1)).unwrap();
        (land.middle(k + 1), land.middle(k))
    }

    #[test]
    fn look_says_what_is_there_and_takes_no_time() {
        on_the_test_map("look", |land| {
            let mut g = at(&land, [land.start.x, land.start.y], 196.0, 12.0);
            let clock = g.time();
            let own = g.feet();
            let v = g.look_at(own).unwrap();
            assert!(v["text"].as_str().unwrap().len() > 5 && v["clarity"] == 3);
            // looked at again: written once
            g.look_at(own).unwrap();
            assert!(g.seen.len() == 1 && g.time() == clock && !g.busy());
            // what was never seen stays silent
            g.forget();
            assert!(g.look_at([72.1, 76.1]).unwrap().is_null());
            assert!(g.look_at([0.0, 0.0]).is_err());
        });
    }

    /// Dry ground from which a cave shows at a distance (m) between two, no other hidden place
    /// being near; farther from the cave first.
    fn off_a_cave(land: &Arc<Land>, from: f64, to: f64) -> (At, At, String) {
        let hidden = |q: &&Place| q.hidden;
        for cave in land.places.iter().filter(|p| p.kind == "cave") {
            let st = |p: At| State {
                x: p[0],
                y: p[1],
                ..land.start.clone()
            };
            let c = land.cell(cave.at[0], cave.at[1]).unwrap();
            let back = land.look(&st(cave.at), to);
            let mut spots: Vec<usize> = (0..back.len())
                .filter(|&k| back[k] > 0 && land.cv.w[k] == 0 && land.cliffs[k] == 0)
                .filter(|&k| (from..to).contains(&metres(land.middle(k), cave.at)))
                .filter(|&k| {
                    let q = |q: &Place| metres(q.at, land.middle(k)) > 320.0;
                    (land.places.iter().filter(hidden)).all(|p| p.key == cave.key || q(p))
                })
                .collect();
            spots.sort_by_key(|&k| -metres(land.middle(k), cave.at) as i64);
            let sees = |k: &&usize| {
                let st = st(land.middle(**k));
                land.look(&st, to)[c] > 0 && land.shows(&st, cave.at, 3.0, None)
            };
            if let Some(&k) = spots.iter().step_by(20).take(40).find(sees) {
                return (land.middle(k), cave.at, cave.key.clone());
            }
        }
        panic!("no cave shows from {from} to {to} m");
    }

    /// Near, a hidden place shows by itself; farther an Observe finds it, once, up to its limit.
    #[test]
    fn a_cave_shows_from_near_and_to_an_observe_from_afar() {
        on_the_test_map("observe", |land| {
            let (spot, cave, key) = off_a_cave(&land, 600.0, 1000.0);
            let mut g = at(&land, spot, 196.0, 12.0);
            assert!(g.finds.is_empty() && g.seen.is_empty());
            let said = done(&mut g, Act::Observe, None);
            assert!((1..=3).contains(&said.len()));
            assert!(g.finds.iter().any(|f| f.key == key), "{said:?}");
            assert!(
                said.iter()
                    .any(|s| s.at == Some(cave) && s.act == Act::Observe)
            );
            // nothing twice
            let finds = g.finds.len();
            let again = done(&mut g, Act::Observe, None);
            assert_eq!(g.finds.len(), finds);
            assert_eq!(again.len(), 1, "{again:?}");
            assert_eq!(again[0].id, "LK-0086");
            // kept with the game
            let text = serde_json::to_string(&g.keep().unwrap()).unwrap();
            let mut c = Game::new(land.clone(), true);
            c.open(serde_json::from_str(&text).unwrap(), None).unwrap();
            assert!(c.finds == g.finds && c.seen == g.seen);

            // farther than an Observe of a cave goes, though the ground there shows
            let (spot, _, key) = off_a_cave(&land, 1050.0, 3000.0);
            let mut g = at(&land, spot, 196.0, 12.0);
            done(&mut g, Act::Observe, None);
            assert!(g.finds.iter().all(|f| f.key != key));

            // from near, without an Observe, whatever the skill; not in the pitch dark
            let g = at(&land, cave, 196.0, 12.0);
            assert!(g.finds.iter().any(|f| f.key == key));
            assert!(
                g.seen
                    .iter()
                    .any(|s| s.at == Some(cave) && s.act == Act::Seen)
            );
        });
    }

    /// The first sight of a canyon is a discovery, once, from an Observe a few hundred metres away
    /// as on the way; so are rapids and portages with a boat, but not those in sight when it is
    /// put on the rig (user, 31 Dec).
    #[test]
    fn a_first_sight_from_afar_is_a_discovery() {
        on_the_test_map("first", |land| {
            let told = |g: &mut Game| -> i64 {
                let v = g.news().unwrap().map_or(Value::Null, |n| n.told);
                let all = v["happened"].as_array().cloned().unwrap_or_default();
                let n = |h: &Value| h["n"].as_i64().filter(|_| h["what"] == "found");
                all.iter().filter_map(n).sum()
            };
            // a place where an Observe shows a canyon that does not show by itself
            let canyons: Vec<&Place> = (land.places.iter())
                .filter(|p| p.kind == "canyon")
                .collect();
            let far = |m: f64| (200.0..3500.0).contains(&m);
            let mut found = 0;
            for c in &canyons {
                let sees = land.look(
                    &State {
                        x: c.at[0],
                        y: c.at[1],
                        ..land.start.clone()
                    },
                    3500.0,
                );
                let spots = (0..sees.len()).filter(|&k| {
                    sees[k] > 0 && land.cv.w[k] == 0 && far(metres(land.middle(k), c.at))
                });
                for k in spots.step_by(97).take(12) {
                    let mut g = Game::new(land.clone(), true);
                    let [x, y] = land.middle(k);
                    let s = State {
                        x,
                        y,
                        day: 196.0,
                        hour: 12.0,
                        weather: "fog".into(),
                        ..land.start.clone()
                    };
                    g.set(s).unwrap();
                    g.settle(true).unwrap();
                    let before = g.met.contains(&c.key);
                    told(&mut g);
                    let said = done(&mut g, Act::Observe, None);
                    let n = told(&mut g);
                    if !before && g.met.contains(&c.key) {
                        found += 1;
                        assert!(n >= 1);
                        assert!(said.iter().any(|s| s.at == Some(c.at)) || said.len() == 3);
                    }
                    done(&mut g, Act::Observe, None);
                    assert_eq!(told(&mut g), 0, "once");
                }
            }
            assert!(found > 0);

            // two climbing ways from one foot are one discovery
            let mut g = at(&land, [75.1, 80.87], 196.0, 12.0);
            let ways = |k: &str| land.places.iter().filter(|p| p.key == k).count();
            assert_eq!(ways("way 74.650 80.870"), 2);
            told(&mut g);
            done(&mut g, Act::Observe, None);
            assert_eq!((told(&mut g), g.finds.len()), (1, 1));

            // the water, with a boat
            let mut g = at(&land, [land.start.x, land.start.y], 196.0, 12.0);
            let water = |g: &Game| {
                let on = |k: &&String| k.starts_with("rapid") || k.starts_with("portage");
                g.met.iter().filter(on).count()
            };
            told(&mut g);
            assert_eq!(water(&g), 0);
            g.load_boat(true).unwrap();
            let near = water(&g);
            assert!(near > 0 && told(&mut g) == 0);
            let mut more = 0;
            for p in [[78.4, 83.6], [77.0, 81.0], [74.7, 80.5], [80.2, 81.6]] {
                let s = State {
                    x: p[0],
                    y: p[1],
                    ..g.state().clone()
                };
                g.set(s).unwrap();
                g.settle(true).unwrap();
                more += told(&mut g);
            }
            assert!(water(&g) > near && more >= (water(&g) - near) as i64);
            // kept with the game; a file of before this has no first sights left to tell
            let k = g.keep().unwrap();
            let mut c = Game::new(land.clone(), true);
            c.open(k, None).unwrap();
            assert!(c.met == g.met);
            let mut k = g.keep().unwrap();
            k.met = None;
            c.open(k, None).unwrap();
            c.settle(true).unwrap();
            assert!(!c.met.is_empty() && told(&mut c) == 0);
        });
    }

    /// On the forests of the test map: a cave under closed trees does not show from high ground,
    /// where the trees above it do, not even to an Observe; from close by it does.
    #[test]
    fn a_cave_in_a_forest_is_hidden_from_high_ground() {
        on_the_test_map("under", |land| {
            let (n, thin) = (land.cv.n, land.thinner());
            let wood = |k: usize| crate::testmap::wooded(land.cv.v[k]) && land.cv.vd[k] > 150;
            let deep = |k: usize| {
                let (i, j) = (k % n, k / n);
                (12..n - 12).contains(&i)
                    && (12..n - 12).contains(&j)
                    && (0..49).all(|a| wood((j + a / 7 - 3) * n + i + a % 7 - 3))
            };
            let st = |k: usize| State {
                x: land.middle(k)[0],
                y: land.middle(k)[1],
                ..land.start.clone()
            };
            let caves = (0..n * n)
                .step_by(11)
                .filter(|&k| deep(k))
                .step_by(60)
                .take(12);
            let (mut trees, mut caves_seen, mut close, mut all) = (0, 0, 0, 0);
            for c in caves {
                let cave = land.middle(c);
                all += 1;
                close += usize::from(land.shows(&st(c + 2), cave, 3.0, None));
                let back = land.look_through(&st(c), 1000.0);
                let high = (0..n * n).step_by(7).filter(|&k| {
                    let m = metres(land.middle(k), cave);
                    let up = f64::from(land.cv.e[k] - land.cv.e[c]) * 1000.0;
                    (200.0..1000.0).contains(&m) && up > 0.2 * m && (back[k] > 0 || !wood(k))
                });
                for k in high.step_by(5).take(12) {
                    trees += usize::from(land.look_through(&st(k), 1000.0)[c] > 0);
                    caves_seen += usize::from(land.shows(&st(k), cave, 3.0, Some(&thin)));
                }
            }
            assert!(all > 5 && close == all, "{close} of {all} from close by");
            assert!(
                trees > 10 && caves_seen == 0,
                "{trees} times the trees, {caves_seen} the cave"
            );
        });
    }

    /// A crystal is found by an Observe, by day only, or by walking on it, at any hour.
    #[test]
    fn a_crystal_is_found_by_day_or_by_contact() {
        on_the_test_map("glint", |land| {
            let c = land.places.iter().find(|p| p.kind == "crystal").unwrap();
            let kind = &land.library.kinds["crystal"];
            let far = kind.observed_from.unwrap();
            let spot = |from: f64, to: f64| {
                let near = |k: &usize| (from..to).contains(&metres(land.middle(*k), c.at));
                let dry = |k: &usize| land.cv.w[*k] == 0 && land.cliffs[*k] == 0;
                let shows = |k: &usize| {
                    let [x, y] = land.middle(*k);
                    let st = State {
                        x,
                        y,
                        ..land.start.clone()
                    };
                    land.shows(&st, c.at, kind.height, None)
                };
                let k = (0..land.cv.n * land.cv.n).filter(near).filter(dry);
                land.middle(k.into_iter().find(shows).unwrap())
            };
            let found = |g: &Game| g.finds.iter().filter(|f| f.kind == "crystal").count();
            let glints = |all: &[Statement]| all.iter().any(|s| s.id == "LK-0325");
            // by contact, on its square and on those around it, even in the dark
            let step = |i: f64, j: f64| [c.at[0] + 0.02 * i, c.at[1] + 0.02 * j];
            for (i, j, finds) in [(0.0, 0.0, 1), (1.0, -1.0, 1), (2.0, 0.0, 0), (1.0, 2.0, 0)] {
                for hour in [0.0, 12.0] {
                    let mut g = at(&land, step(i, j), 196.0, hour);
                    (g.lamp, g.light) = (false, true);
                    g.settle(true).unwrap();
                    assert_eq!(found(&g), finds, "{i} {j} at {hour}");
                    let told = |s: &Statement| s.act == Act::Seen && s.id == "LK-0332";
                    assert_eq!(g.seen.iter().any(told), finds == 1);
                }
            }
            // an Observe tells it, up to its limit, and not at night
            let near = spot(120.0, far - 40.0);
            let mut g = at(&land, near, 196.0, 0.0);
            g.lamp = false;
            assert!(!glints(&done(&mut g, Act::Observe, None)) && found(&g) == 0);
            g = at(&land, near, 196.0, 12.0);
            assert_eq!(found(&g), 0);
            let said = done(&mut g, Act::Observe, None);
            assert!(glints(&said), "{said:?}");
            assert!(said.iter().any(|s| s.text.contains(side(near, c.at))));
            assert_eq!(found(&g), 1, "the crystals of one spot are one find");
            g = at(&land, spot(far + 10.0, far + 200.0), 196.0, 12.0);
            assert!(!glints(&done(&mut g, Act::Observe, None)));
        });
    }

    /// Fog and thin plants hide less from an Observe; thick forest still hides all.
    #[test]
    fn an_observe_sees_through_fog_and_thin_plants() {
        on_the_test_map("through", |land| {
            let (spot, _, key) = off_a_cave(&land, 180.0, 250.0);
            for (weather, sees) in [("clear", true), ("fog", true)] {
                let mut g = at(&land, spot, 196.0, 12.0);
                let s = State {
                    weather: weather.into(),
                    ..g.at.clone()
                };
                g.set(s).unwrap();
                g.settle(true).unwrap();
                done(&mut g, Act::Observe, None);
                assert_eq!(g.finds.iter().any(|f| f.key == key), sees, "{weather}");
            }
            let st = land.start.clone();
            let count = |v: Vec<u8>| v.iter().filter(|&&v| v > 0).count();
            let (plain, through) = (
                count(land.look(&st, 20000.0)),
                count(land.look_through(&st, 20000.0)),
            );
            assert!(through > plain && through < land.cv.n * land.cv.n / 2);
        });
    }

    /// Both take their time, stop the walk, and moving or Esc leaves them without a result.
    #[test]
    fn standing_still_to_observe() {
        on_the_test_map("still", |land| {
            let mut g = at(&land, [land.start.x, land.start.y], 196.0, 12.0);
            g.add([77.33, 84.6]).unwrap();
            g.go().unwrap();
            g.advance(0.002).unwrap();
            assert!(g.walking());
            g.start(Act::Observe, None).unwrap();
            assert!(!g.walking() && g.busy());
            let (from, spot) = (g.time(), g.feet());
            g.advance(0.001).unwrap();
            assert!(g.busy() && g.seen.is_empty());
            assert!(g.back().unwrap() && !g.busy() && g.seen.is_empty());
            g.start(Act::Observe, None).unwrap();
            g.settle(true).unwrap();
            g.go().unwrap();
            assert!(g.walking() && g.doing.is_none() && g.seen.is_empty());
            g.back().unwrap();
            // 5 real seconds at the game's pace, half of it for the best eye
            let took = |g: &mut Game| {
                let t = g.time();
                done(g, Act::Observe, None);
                (g.time() - t) * 3600.0 / g.pace()
            };
            assert!((took(&mut g) - 5.0).abs() < 1e-3);
            g.learn(OBSERVATION, 100.0);
            assert!((took(&mut g) - 2.5).abs() < 1e-3);
            assert!(g.time() > from && metres(g.feet(), spot) < 100.0);
        });
    }

    /// Analyse gives the real numbers, only near, only where there is something to measure.
    #[test]
    fn an_analyse_measures_the_ice_and_the_river() {
        on_the_test_map("analyse", |land| {
            let ice = |day: f64, k: usize| f64::from(land.white(k, day).unwrap().1);
            let (shore, lake) = beside(&land, |k| matches!(land.cv.w[k], LAKE | POND));
            let k = land.cell(lake[0], lake[1]).unwrap();
            let thick = ice(40.0, k);
            assert!(thick > 10.0, "{thick}");
            let mut g = at(&land, shore, 40.0, 12.0);
            let said = done(&mut g, Act::Analyse, Some(lake));
            assert_eq!(said[0].id, "LK-0094");
            assert_eq!(
                said[0].text,
                format!("Ice about {thick:.0} cm thick. It holds a person.")
            );
            // in summer there is no ice to measure
            let g = at(&land, shore, 196.0, 12.0);
            assert_eq!(g.aim(lake).unwrap()["analyse"], "nothing");
            assert_eq!(g.aim([lake[0] + 0.2, lake[1]]).unwrap()["analyse"], "far");

            let (bank, river) = beside(&land, |k| {
                is_stream(land.cv.w[k]) && land.reaches[k].is_some_and(|r| !r.seasonal)
            });
            let mut g = at(&land, bank, 196.0, 12.0);
            let said = done(&mut g, Act::Analyse, Some(river));
            let water = land.facts(&g.at, river, true, &|_| false).unwrap();
            let deep = water.is.contains("too deep") && water.is.contains("strong current");
            let want = if deep {
                "Depth over a metre".into()
            } else {
                format!("Depth about {} cm at the centre.", water.slots["cm"])
            };
            assert!(said[0].text.starts_with(&want), "{said:?}");
            let strong = said[0].text.contains("strong");
            assert_eq!(strong, water.is.contains("strong current"));
        });
    }

    /// The fog hides the rest, and says so each time.
    #[test]
    fn an_observe_in_the_fog() {
        on_the_test_map("fog", |land| {
            let mut g = at(&land, [land.start.x, land.start.y], 196.0, 12.0);
            let s = State {
                weather: "fog".into(),
                ..g.at.clone()
            };
            g.set(s).unwrap();
            for _ in 0..2 {
                assert_eq!(done(&mut g, Act::Observe, None)[0].id, "LK-0286");
            }
        });
    }
}
