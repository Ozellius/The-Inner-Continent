//! When the explorer thinks something, and when a status is told (design, PT2, PT3, PT7, PT8):
//! a thought is set off by something that has just become true, never by a clock; after one the
//! next waits 45 to 90 real seconds; the same does not come back for 30 real days. A status that
//! changes is told by a pop-up. Both are read again in the Log.

use super::{At, Game, looking::Act};
use crate::look::metres;
use crate::voice::{LASTING, Moment, Often};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const THOUGHT: &str = "thought";
const STATUS: &str = "status";
/// The walker listens every 20 m: from one time to the next, farther than this is no walk (the
/// sandbox put them elsewhere), and nearer than that is standing still, m.
const LEAP: f64 = 60.0;
const STILL: f64 = 0.5;

/// A thought or a status, as it was told.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Heard {
    /// "thought" or "status".
    pub what: String,
    pub id: String,
    pub text: String,
    /// How much a status helps or harms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    pub day: f64,
    pub hour: f64,
    /// Its place in the Log, among the events too.
    #[serde(default)]
    pub n: u64,
}

/// What of it is kept with the game: the last ones told, the real day each line was last said,
/// and how many numbers were drawn.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct KeptVoice {
    heard: Vec<Heard>,
    said: BTreeMap<String, f64>,
    drawn: u64,
    #[serde(default)]
    count: u64,
}

/// Which facts of the ground last underfoot: one that changes counts once it has been so for a
/// while on the way. What changes while the explorer stands (snow that falls) is not the land's.
#[derive(Default)]
struct Lasting {
    at: Option<At>,
    /// True the last time, and true for long.
    was: BTreeSet<String>,
    holds: BTreeSet<String>,
    /// How far each has been otherwise than it is said to be, m.
    other: BTreeMap<String, f64>,
}

impl Lasting {
    /// The next moment, at `feet`; the facts that changed without being news.
    fn walk(&mut self, feet: At, is: BTreeSet<String>, least: f64) -> Vec<String> {
        let on = self.at.map_or(f64::MAX, |p| metres(p, feet));
        self.at = Some(feet);
        let mut silent = Vec::new();
        let all: BTreeSet<String> = (self.was.iter().chain(&is).chain(&self.holds))
            .cloned()
            .collect();
        for f in all {
            let now = is.contains(&f);
            if now == self.holds.contains(&f) {
                self.other.remove(&f);
                continue;
            }
            let stood = on < STILL && now != self.was.contains(&f);
            if on <= LEAP && !stood {
                let far = self.other.entry(f.clone()).or_default();
                // (since it was first otherwise)
                *far += if now == self.was.contains(&f) {
                    on
                } else {
                    0.0
                };
                if *far < least - STILL {
                    continue;
                }
            } else {
                silent.push(f.clone());
            }
            self.other.remove(&f);
            if now {
                self.holds.insert(f);
            } else {
                self.holds.remove(&f);
            }
        }
        self.was = is;
        silent
    }
}

pub(super) struct Voice {
    kept: KeptVoice,
    often: Often,
    /// Times faster than the game's own pace the time goes (sandbox).
    pub speed: f64,
    /// Real seconds of the game, and the real day.
    clock: f64,
    today: f64,
    /// What was true the last time; none: nothing is news yet.
    before: Option<Moment>,
    lasting: Lasting,
    found: usize,
    /// The next thought comes no sooner than this; the links that wait, and until when.
    free_at: f64,
    waiting: Vec<usize>,
    until: f64,
    /// The status last told, and when.
    status: Option<usize>,
    status_at: f64,
    /// Told since the window last heard, or all of it is to be told again.
    new: Vec<Heard>,
    all: bool,
}

impl Default for Voice {
    fn default() -> Voice {
        Voice {
            kept: KeptVoice::default(),
            often: Often::default(),
            speed: 1.0,
            clock: 0.0,
            today: 0.0,
            before: None,
            lasting: Lasting::default(),
            found: 0,
            free_at: 0.0,
            waiting: Vec::new(),
            until: 0.0,
            status: None,
            status_at: f64::MIN,
            new: Vec::new(),
            all: false,
        }
    }
}

impl Voice {
    pub fn keep(&self) -> KeptVoice {
        self.kept.clone()
    }

    pub fn news(&mut self) -> Option<Value> {
        if !std::mem::take(&mut self.all) && self.new.is_empty() {
            return None;
        }
        let new = std::mem::take(&mut self.new);
        Some(json!({"new": new, "kept": self.kept.heard}))
    }

    /// Real seconds to wait: shorter where the time goes faster (sandbox), down to `least`.
    fn wait(&self, seconds: f64, least: f64) -> f64 {
        (seconds / self.speed.max(1.0)).max(least.min(seconds))
    }

    /// The next number of the thoughts' own stream, 0 to 1 (each game its own).
    fn draw(&mut self, code: &str) -> f64 {
        self.kept.drawn += 1;
        let own = code.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        // (another day, other thoughts)
        let own = own ^ (self.today as u64);
        let mut z = own.wrapping_add(self.kept.drawn.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

impl Game {
    /// How many triggers may speak.
    pub fn listen(&mut self, often: Often) {
        self.voice.often = often;
    }

    /// Real seconds that go by.
    pub fn rest(&mut self, seconds: f64) {
        self.voice.clock += seconds;
    }

    /// The real day, for the lines not to come back too soon.
    pub fn today(&mut self, day: f64) {
        self.voice.today = day;
    }

    /// The time goes so many times faster (sandbox).
    pub fn hurry(&mut self, times: f64) {
        self.voice.speed = times.max(1e-3);
    }

    /// The thoughts and the statuses told so far, the last at the end.
    pub fn heard(&self) -> &[Heard] {
        &self.voice.kept.heard
    }

    /// Nothing told before now.
    pub fn quiet(&mut self) {
        let count = self.voice.kept.count;
        self.recall_voice(KeptVoice {
            count,
            ..KeptVoice::default()
        });
    }

    /// The place in the Log of what happens now.
    pub(super) fn count(&mut self) -> u64 {
        self.voice.kept.count += 1;
        self.voice.kept.count
    }

    pub(super) fn recall_voice(&mut self, kept: KeptVoice) {
        let v = &mut self.voice;
        *v = Voice {
            kept,
            often: v.often,
            speed: v.speed,
            today: v.today,
            all: true,
            ..Voice::default()
        };
        self.hear = true;
    }

    /// What is true now, as far as the explorer can tell.
    fn moment(&self) -> Result<Moment, String> {
        let feet = self.feet();
        let mut m = self.land.true_of(&self.at, &|k| self.clarity(k).0)?;
        m.extend(self.facts(feet, true)?.is);
        let mut on = |f: &str, yes: bool| {
            if yes {
                m.insert(f.into());
            }
        };
        on("lamp", self.lamp);
        on("walking", self.walk.is_some());
        let act = self.doing.as_ref().map(|d| d.act);
        on("observing", act == Some(Act::Observe));
        on("analysing", act == Some(Act::Analyse));
        on("building", act == Some(Act::Build));
        let near = self.land.walk.get("cairn_line");
        on("back at a cairn", self.cairn_stands(feet, near, 1.0));
        on("animal trail", self.by_trail(feet));
        for f in &self.finds[self.voice.found.min(self.finds.len())..] {
            on(&format!("found:{}", f.kind), true);
        }
        if let Some(s) = self.walk.as_ref().and_then(|w| w.slide.as_ref()) {
            let from = self.land.voices.rule("drift_from");
            for (c, v) in &s.causes {
                on(&format!("drift:{c}"), *v >= from);
            }
            on(
                "landmark",
                s.cuts.iter().any(|(c, _)| c == "landmark in sight"),
            );
        }
        Ok(m)
    }

    /// Listens to the moment: a status that changed, a thought set off.
    pub(super) fn hear(&mut self) -> Result<(), String> {
        self.hear_with(&[])
    }

    /// The same, in the water of a crossing so deep, m.
    pub(super) fn hear_crossing(&mut self, deep: f64) -> Result<(), String> {
        let waist = self.land.voices.rule("waist");
        let all = ["crossing", "crossing:deep"];
        self.hear_with(&all[..1 + usize::from(deep >= waist)])
    }

    fn hear_with(&mut self, more: &[&str]) -> Result<(), String> {
        self.hear = false;
        // (a replay on the whole map has nobody to think)
        if self.know.is_none() {
            return Ok(());
        }
        let mut now = self.moment()?;
        now.extend(more.iter().map(|f| f.to_string()));
        self.voice.found = self.finds.len();
        self.tell_status(&now);
        // (what the land has been for a while)
        let voices = &self.land.voices;
        let is = voices.lasting.intersection(&now).cloned().collect();
        let least = voices.rule("land_lasts");
        let silent = (self.voice.lasting).walk([self.at.x, self.at.y], is, least);
        now.extend(
            self.voice
                .lasting
                .holds
                .iter()
                .map(|f| format!("{LASTING}{f}")),
        );
        if let Some(mut before) = self.voice.before.take() {
            for f in silent.iter().map(|f| format!("{LASTING}{f}")) {
                if now.contains(&f) {
                    before.insert(f);
                } else {
                    before.remove(&f);
                }
            }
            self.think(&before, &now);
        }
        self.voice.before = Some(now);
        Ok(())
    }

    /// A status that changed is told, unless the last pop-up is still fresh: it is told later,
    /// if it lasts.
    fn tell_status(&mut self, now: &Moment) {
        let is = self.land.voices.status(now);
        let fast = self.land.voices.rule("fast_gap");
        let v = &mut self.voice;
        if v.before.is_none() {
            v.status = is;
        }
        let gap = v.wait(self.land.voices.rule("status_gap"), fast);
        let Some(i) = is.filter(|_| is != v.status && v.clock >= v.status_at + gap) else {
            return;
        };
        (v.status, v.status_at) = (is, v.clock);
        let s = &self.land.voices.statuses[i];
        let (id, name, level) = (s.id.clone(), s.name.clone(), s.level.clone());
        self.told_heard(STATUS, id, name, Some(level));
    }

    fn think(&mut self, before: &Moment, now: &Moment) {
        let land = self.land.clone();
        let all = &land.voices;
        let v = &self.voice;
        let mut set_off: Vec<usize> = (all.links.iter().enumerate())
            .filter(|(_, l)| v.often != Often::Off && l.from <= v.often && l.fires(before, now))
            .map(|(i, _)| i)
            .collect();
        let mut until = v.clock + all.rule("wait_most");
        if v.clock <= v.until {
            let still = v.waiting.iter().filter(|&&i| all.links[i].stays(now));
            let still: Vec<usize> = still.filter(|i| !set_off.contains(i)).copied().collect();
            if set_off.is_empty() {
                until = v.until;
            }
            set_off.extend(still);
        }
        if v.clock < v.free_at {
            (self.voice.waiting, self.voice.until) = (set_off, until);
            return;
        }
        self.voice.waiting.clear();
        // the highest priority that has something to say
        let old = self.voice.today - all.rule("again_days");
        let skill = |n: &str| self.skill_of(n);
        for p in (1..=3).rev() {
            let links = set_off.iter().map(|&i| &all.links[i]);
            let mut lines: Vec<usize> = links
                .filter(|l| l.priority == p)
                .flat_map(|l| all.lines(l, &skill))
                .filter(|&i| {
                    let last = self.voice.kept.said.get(all.line(i).0);
                    last.is_none_or(|&day| day < old)
                })
                .collect();
            lines.sort_unstable();
            lines.dedup();
            if lines.is_empty() {
                continue;
            }
            let v = &mut self.voice;
            let which = v.draw(&self.at.code) * lines.len() as f64;
            let (id, text) = all.line(lines[which as usize]);
            let (least, most) = (all.rule("gap_least"), all.rule("gap_most"));
            let gap = least + (most - least) * v.draw(&self.at.code);
            v.free_at = v.clock + v.wait(gap, all.rule("fast_gap"));
            v.kept.said.insert(id.into(), v.today);
            self.told_heard(THOUGHT, id.into(), text.into(), None);
            return;
        }
    }

    fn told_heard(&mut self, what: &str, id: String, text: String, level: Option<String>) {
        let h = Heard {
            what: what.into(),
            id,
            text,
            level,
            day: self.at.day,
            hour: self.at.hour,
            n: self.count(),
        };
        let v = &mut self.voice;
        v.new.push(h.clone());
        v.kept.heard.push(h);
        let rule = if what == THOUGHT {
            "thoughts_kept"
        } else {
            "events_kept"
        };
        let most = self.land.voices.rule(rule) as usize;
        let of = |h: &&Heard| h.what == what;
        if v.kept.heard.iter().filter(of).count() > most
            && let Some(i) = v.kept.heard.iter().position(|h| h.what == what)
        {
            v.kept.heard.remove(i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::Land;
    use crate::land::tests::on_the_test_map;
    use crate::testmap::State;
    use std::sync::Arc;

    fn game(land: &Arc<Land>, often: Often) -> Game {
        let mut g = Game::new(land.clone(), true);
        g.listen(often);
        change(&mut g, |s| (s.day, s.hour) = (196.0, 12.0));
        g
    }

    fn change(g: &mut Game, f: impl FnOnce(&mut State)) {
        let mut s = g.state().clone();
        f(&mut s);
        g.set(s).unwrap();
        g.settle(true).unwrap();
    }

    fn weather(g: &mut Game, w: &str) {
        change(g, |s| s.weather = w.into());
    }

    fn thoughts(g: &Game) -> Vec<String> {
        let of = |h: &&Heard| h.what == THOUGHT;
        g.heard().iter().filter(of).map(|h| h.id.clone()).collect()
    }

    #[test]
    fn a_thought_is_set_off_and_the_next_waits() {
        on_the_test_map("think", |land| {
            let mut g = game(&land, Often::Sometimes);
            assert!(thoughts(&g).is_empty(), "nothing is news at the start");
            weather(&mut g, "rain");
            assert_eq!(thoughts(&g).len(), 1);
            // too soon: it waits, and is dropped
            weather(&mut g, "fog");
            assert_eq!(thoughts(&g).len(), 1);
            g.rest(100.0);
            weather(&mut g, "fog");
            assert_eq!(thoughts(&g).len(), 1, "it was dropped");
            // one that waits a little is said once it may
            weather(&mut g, "clear");
            assert_eq!(thoughts(&g).len(), 2);
            g.voice.free_at = g.voice.clock + 10.0;
            weather(&mut g, "snow");
            assert_eq!(thoughts(&g).len(), 2);
            g.rest(12.0);
            change(&mut g, |s| s.hour = 12.1);
            assert_eq!(thoughts(&g).len(), 3);
            let v = g.news().unwrap().unwrap().told;
            assert_eq!(v["heard"]["new"], v["heard"]["kept"]);
            assert!(g.news().unwrap().is_none());
        });
    }

    #[test]
    fn a_line_does_not_come_back_and_off_is_silent() {
        on_the_test_map("again", |land| {
            let mut g = game(&land, Often::Sometimes);
            let rain = |g: &mut Game, times: usize| {
                for _ in 0..times {
                    for w in ["rain", "clear"] {
                        g.rest(200.0);
                        weather(g, w);
                    }
                }
            };
            rain(&mut g, 12);
            let all = thoughts(&g);
            let mut once = all.clone();
            once.sort();
            once.dedup();
            assert!(all.len() > 3 && once.len() == all.len(), "{all:?}");
            // silent now, until so many real days later
            rain(&mut g, 2);
            assert_eq!(thoughts(&g), all);
            g.today(31.0);
            rain(&mut g, 1);
            assert_eq!(thoughts(&g).len(), all.len() + 2);
            // kept with the game
            let k = g.keep().unwrap();
            let mut h = game(&land, Often::Sometimes);
            h.open(k, None).unwrap();
            assert_eq!(h.heard(), g.heard());
            // off: none at all; rare: none for the weather
            for often in [Often::Off, Often::Rare] {
                let mut g = game(&land, often);
                rain(&mut g, 3);
                assert!(thoughts(&g).is_empty());
            }
        });
    }

    #[test]
    fn a_status_is_told_when_it_changes() {
        on_the_test_map("status", |land| {
            let n = land.cv.n;
            let is = |k: usize| {
                let m = land.middle(k);
                let s = State {
                    x: m[0],
                    y: m[1],
                    ..land.start.clone()
                };
                (land.cv.w[k] == 0).then(|| land.true_of(&s, &|_| 0).unwrap().contains("sheltered"))
            };
            let some = |yes: bool| (0..n * n).step_by(997).find(|&k| is(k) == Some(yes));
            let (lee, open) = (some(true).unwrap(), some(false).unwrap());
            let mut g = game(&land, Often::Off);
            let go = |g: &mut Game, k: usize| {
                let m = land.middle(k);
                change(g, |s| (s.x, s.y) = (m[0], m[1]));
            };
            go(&mut g, lee);
            g.quiet();
            g.settle(true).unwrap();
            go(&mut g, open);
            go(&mut g, lee);
            // (the second came too soon after the first)
            let names = |g: &Game| g.heard().iter().map(|h| h.text.clone()).collect::<Vec<_>>();
            assert_eq!(names(&g), ["Exposed"]);
            g.rest(40.0);
            change(&mut g, |s| s.hour = 13.0);
            assert_eq!(names(&g), ["Exposed", "Sheltered"]);
            assert_eq!(g.heard()[0].level.as_deref(), Some("harm"));
        });
    }

    #[test]
    fn the_land_is_news_once_it_lasts() {
        let is = |all: &[&str]| all.iter().map(|f| f.to_string()).collect::<BTreeSet<_>>();
        let mut l = Lasting::default();
        let mut at = 0.0;
        // steps of so many metres on a ground; what holds, and what changed without being news
        let mut go = |l: &mut Lasting, m: f64, times: usize, on: &[&str]| {
            let mut silent = Vec::new();
            for _ in 0..times {
                at += m / 1000.0;
                silent = l.walk([at, 0.0], is(on), 100.0);
            }
            (l.holds.clone(), silent)
        };
        assert_eq!(
            go(&mut l, 0.0, 1, &["trees"]),
            (is(&["trees"]), vec!["trees".into()])
        );
        // a glade: still the forest; then the open country, 100 m after its edge
        assert_eq!(go(&mut l, 20.0, 5, &[]).0, is(&["trees"]));
        assert_eq!(go(&mut l, 20.0, 1, &["trees"]).0, is(&["trees"]));
        assert_eq!(go(&mut l, 20.0, 5, &[]).0, is(&["trees"]));
        assert_eq!(go(&mut l, 20.0, 1, &[]), (is(&[]), vec![]));
        // snow that falls on someone standing, and a place the sandbox leaps to, are no news
        let snow = vec!["snow".to_string()];
        assert_eq!(go(&mut l, 0.0, 1, &["snow"]), (is(&["snow"]), snow));
        let scree = vec!["scree".to_string(), "snow".to_string()];
        assert_eq!(go(&mut l, 900.0, 1, &["scree"]), (is(&["scree"]), scree));
        assert_eq!(go(&mut l, 20.0, 5, &["scree"]).1, Vec::<String>::new());
    }

    #[test]
    fn a_walk_tells_the_land_it_goes_through() {
        on_the_test_map("lands", |land| {
            let of_land = |id: &str| (1015..=1072).any(|n| id == format!("PT-{n}"));
            let mut told = Vec::new();
            for to in [[76.2, 82.9], [79.0, 84.0], [74.0, 80.0]] {
                let mut g = game(&land, Often::Often);
                g.hurry(60.0);
                g.add(to).unwrap();
                g.go().unwrap();
                while g.walking() {
                    g.rest(0.5);
                    let from = g.heard().len();
                    g.advance(0.05).unwrap();
                    let new = g.heard()[from..].iter().filter(|h| of_land(&h.id));
                    told.extend(new.map(|h| h.id.clone()));
                }
            }
            assert!(told.len() >= 2, "{told:?}");
        });
    }

    #[test]
    fn a_walk_thinks_the_same_however_the_time_is_cut() {
        on_the_test_map("cuts", |land| {
            let start = |bits: &[f64]| {
                let mut g = game(&land, Often::Often);
                g.add([76.2, 82.9]).unwrap();
                g.go().unwrap();
                assert!(g.walking());
                for i in 0.. {
                    if !g.walking() {
                        break;
                    }
                    g.advance(bits[i % bits.len()]).unwrap();
                }
                g.settle(true).unwrap();
                (g.heard().to_vec(), g.walked().m)
            };
            let (a, far) = start(&[1.0]);
            let (b, _) = start(&[0.004, 0.0131, 0.0327]);
            let ids = |h: &[Heard]| h.iter().map(|h| h.id.clone()).collect::<Vec<_>>();
            assert!(far > 1000.0 && !a.is_empty(), "{far} m, {a:?}");
            assert_eq!(ids(&a), ids(&b));
        });
    }

    #[test]
    fn a_walk_looks_round_and_tells_as_it_goes() {
        on_the_test_map("goes", |land| {
            // (as the window runs it, ten times faster than the game)
            let mut g = game(&land, Often::Often);
            g.hurry(10.0);
            g.quiet();
            g.settle(true).unwrap();
            g.news().unwrap();
            g.add([79.0, 84.0]).unwrap();
            g.go().unwrap();
            let (mut last, mut most, mut heard, mut wades) = (0.0, 0.0f64, 0, 0);
            while g.walking() {
                g.advance(0.05 / 3600.0 * g.pace() * 10.0).unwrap();
                let at = g.walked().m;
                let Some(n) = g.news().unwrap() else { continue };
                if n.maps.contains_key("best") {
                    most = most.max(at - last);
                    last = at;
                }
                let of = |k: &str| n.told[k].as_array().cloned().unwrap_or_default();
                wades += (of("happened").iter())
                    .filter(|e| e["what"] == "crossing" && e["minutes"].as_f64() > Some(0.0))
                    .count();
                let new = n.told["heard"]["new"].as_array().map_or(0, Vec::len);
                heard += if at > 200.0 { new } else { 0 };
            }
            let (m, fords) = (g.walked().m, g.walked().fords);
            assert!(m > 1500.0 && most < 25.0, "{most} m apart, {m} m");
            assert!(heard >= 1, "nothing thought on the way");
            assert!(fords > 0 && wades == fords, "{wades} told of {fords}");
            assert_eq!(g.log.iter().filter(|e| e.what == "crossing").count(), fords);
        });
    }
}
