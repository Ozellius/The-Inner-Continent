//! The game as the core runs it: the explorer, their clock, their way and their walk, what they
//! know, the paths they wear. The window and the replays (`scenario.rs`) give it the player's
//! intents and let the time pass; `play.rs` tells the window what changed. The same intents and
//! the same hours always give the same game, however often the time is cut.

use crate::atlas::{Atlas, Far, KeptAtlas, Runs, unrolled};
use crate::cairn::Cairn;
use crate::drift::{Astray, Slide};
use crate::ford::Ford;
use crate::know::Know;
use crate::land::{Land, Question};
use crate::paths::{Line, Paths, Why};
use crate::sky::Ranges;
use crate::testmap::{self, PER_KM, State};
use crate::walk::{Ask, Stop, Way};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

mod cairns;
mod looking;
mod notes;
mod speaking;
pub use cairns::Trails;
pub use looking::{Act, Find, Statement};
pub use notes::{Ink, Kind, Mark};
pub use speaking::Heard;

type At = [f64; 2];

/// Points put between two of the way's own, so the line bends smoothly.
const FINE: usize = 4;
/// On the explorer's map the way is asked again before the ground seen ends, but never sooner
/// than this, m.
const AHEAD: f64 = 40.0;
/// The line behind the explorer has a point every so many metres.
const TRAIL: f64 = 6.0;
/// So near is there, m.
const THERE: f64 = 0.01;
/// Two crossings that end this near are one, planned again, m.
const SAME_FORD: f64 = 30.0;
/// The feet are on the line within this, m.
const ON_LINE: f64 = 5.0;
const OBSERVATION: &str = "Observation";
/// Most trips walked again at once.
const MOST_AGAIN: usize = 100;

fn far(a: At, b: At) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]) * 1000.0
}

/// A point of the way as it is walked.
#[derive(Clone, Debug)]
struct Step {
    at: At,
    z: f64,
    m: f64,
    hours: f64,
    effort: f64,
    ford: Option<Ford>,
    known: bool,
    /// The causes of its effort, by their number in the route.
    why: Vec<usize>,
}

/// The way being shown or walked, on a smooth curve through the points found.
#[derive(Clone, Debug)]
struct Route {
    steps: Vec<Step>,
    ends: Vec<usize>,
    stop: Option<Stop>,
    sure: f64,
    causes: Vec<String>,
}

impl Route {
    fn new(w: Way) -> Route {
        let p = &w.points;
        let step = |q: &crate::walk::Point| Step {
            at: [q.x, q.y],
            z: q.z,
            m: q.m,
            hours: q.hours,
            effort: q.effort,
            ford: q.ford,
            known: q.known,
            why: q.why.clone(),
        };
        let mut steps = vec![step(&p[0])];
        for i in 1..p.len() {
            let four = [i.saturating_sub(2), i - 1, i, (i + 1).min(p.len() - 1)];
            let [a, b, c, d] = four.map(|k| step(&p[k]));
            // (the points are not evenly spaced: each weighs by how far it is)
            let long = [far(a.at, b.at), far(b.at, c.at), far(c.at, d.at)];
            let turn = |a: f64, b: f64, c: f64, la: f64, lb: f64, own: f64| match la.min(lb) {
                0.0 => own,
                _ => long[1] * ((b - a) / la + (c - b) / lb - (c - a) / (la + lb)),
            };
            for q in 1..=FINE {
                let t = q as f64 / FINE as f64;
                let mid = |f: fn(&Step) -> f64| f(&b) + (f(&c) - f(&b)) * t;
                let at = [0, 1].map(|k| {
                    let [a, b, c, d] = [a.at[k], b.at[k], c.at[k], d.at[k]];
                    let on = c - b;
                    let from = turn(a, b, c, long[0], long[1], on);
                    let to = turn(b, c, d, long[1], long[2], on);
                    b + t * (from + t * (3.0 * on - 2.0 * from - to + t * (from + to - 2.0 * on)))
                });
                steps.push(Step {
                    at,
                    z: mid(|s| s.z),
                    m: mid(|s| s.m),
                    hours: mid(|s| s.hours),
                    effort: mid(|s| s.effort),
                    ford: if q == FINE { c.ford } else { None },
                    known: c.known,
                    why: c.why.clone(),
                });
            }
        }
        Route {
            steps,
            ends: w.ends.iter().map(|e| e * FINE).collect(),
            stop: w.stop,
            sure: w.sure,
            causes: w.causes,
        }
    }

    fn end(&self) -> &Step {
        &self.steps[self.steps.len() - 1]
    }

    /// The way where `of` reaches `v`: metres or hours from its start.
    fn spot(&self, v: f64, of: fn(&Step) -> f64) -> Step {
        let p = &self.steps;
        if p.len() < 2 {
            return p[0].clone();
        }
        let i = p.partition_point(|q| of(q) < v).clamp(1, p.len() - 1);
        let (a, b) = (&p[i - 1], &p[i]);
        let t = ((v - of(a)) / (of(b) - of(a)).max(1e-9)).clamp(0.0, 1.0);
        let mid = |f: &dyn Fn(&Step) -> f64| f(a) + (f(b) - f(a)) * t;
        Step {
            at: [mid(&|s| s.at[0]), mid(&|s| s.at[1])],
            z: mid(&|s| s.z),
            m: mid(&|s| s.m),
            hours: mid(&|s| s.hours),
            effort: mid(&|s| s.effort),
            ford: None,
            known: b.known,
            why: b.why.clone(),
        }
    }

    fn at_m(&self, m: f64) -> Step {
        self.spot(m, |s| s.m)
    }

    /// For the window: its points as rows, the crossings beside them.
    fn told(&self) -> Value {
        let r = |v: f64, k: f64| (v * k).round() / k;
        let row = |s: &Step| {
            json!([
                r(s.at[0], 1e6),
                r(s.at[1], 1e6),
                r(s.z, 10.0),
                r(s.m, 100.0),
                r(s.hours, 1e6),
                r(s.effort, 10.0),
                u8::from(s.known),
                s.why
            ])
        };
        let fords =
            (self.steps.iter().enumerate()).filter_map(|(i, s)| Some((i, s.ford.as_ref()?)));
        json!({
            "points": self.steps.iter().map(row).collect::<Vec<_>>(),
            "fords": fords.collect::<Vec<_>>(),
            "ends": self.ends,
            "stop": self.stop,
            "causes": self.causes,
        })
    }
}

/// A walk under way.
struct Walk {
    /// Where and when it began (km, km, day, hour), and its metres up to the start of the way.
    began: [f64; 4],
    before: f64,
    /// The straight lines behind it since the explorer last knew where they were, m, and the
    /// start of the one being walked.
    done: f64,
    leg: At,
    /// Their own line from before it.
    own: Vec<At>,
    /// Metres along the way; from which on it is asked again, and the explorer looks round.
    gone: f64,
    plan_at: f64,
    look_at: f64,
    /// How far the feet are from where the explorer believes they are where the way begins, km,
    /// and how they slide from there.
    off: At,
    slide: Option<Slide>,
}

impl Walk {
    /// Its metres so far.
    fn metres(&self) -> f64 {
        self.before + self.gone
    }

    /// How far the feet are from where the explorer believes they are, km, at `m` on the way.
    fn off_at(&self, m: f64) -> At {
        let Some(s) = &self.slide else {
            return self.off;
        };
        [0, 1].map(|c| self.off[c] + s.per[c] * m.clamp(0.0, s.span))
    }
}

/// The last walk, or the one under way: what it took.
#[derive(Clone, Debug, Default)]
pub struct Walked {
    pub m: f64,
    pub hours: f64,
    pub effort: f64,
    pub fords: usize,
    /// How far the feet are from where the explorer believes they are, m.
    pub off: f64,
    pub noticed: bool,
    pub stop: Option<Stop>,
    pub line: Vec<At>,
    /// Where the crossing told last ends.
    wades: Option<At>,
}

/// What the Route box says besides the way.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "what", rename_all = "lowercase")]
pub enum Said {
    /// The walk ended before its point; `off`: metres from the line, once worth telling.
    Stopped {
        stop: Stop,
        off: Option<f64>,
    },
    /// It ended beside its point, or the explorer noticed that they lost their line.
    Beside {
        off: f64,
    },
    Noticed {
        off: f64,
    },
    /// Move was pressed without a way.
    NoWay,
    /// A walk walked again: how many of the times left their wear, the last day, the best level
    /// it shows (0: nothing yet).
    Again {
        counted: usize,
        day: f64,
        why: Option<Why>,
        level: usize,
    },
    Failed {
        text: String,
    },
}

/// The line aimed for, once the feet are not on it any more.
struct Aimed {
    steps: Vec<Step>,
    /// On that line, m from its start, less the metres walked by then.
    from: f64,
    to: At,
}

/// The last walk, to walk it again.
#[derive(Clone)]
struct Trip {
    at: At,
    to: Vec<At>,
    hour: f64,
}

/// Something that happened, true and plain: the Log's (JN1), kept with the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub day: f64,
    pub hour: f64,
    pub x: f64,
    pub y: f64,
    pub what: String,
    /// What stopped the walk, if anything did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<Stop>,
    /// What it was done to: the kind of a cairn, the water crossed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
    /// Metres walked; of a crossing, how wide it is.
    pub m: f64,
    /// Its place in the Log, among the thoughts and the statuses.
    #[serde(default)]
    pub n: u64,
}

/// How far the player is with a place one acts on (user, 31 Dec): entered, played or collected
/// once; or all of it done.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Progress {
    Used,
    Done,
}

/// What the clock does while the game is paused or the player writes: chosen with the world
/// (user, 25 Nov).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pause {
    /// It stops.
    Real,
    /// It runs slowly.
    #[default]
    Slowed,
    /// It runs on.
    None,
}

/// What the window has not been told yet.
#[derive(Default)]
struct Fresh {
    state: bool,
    day: bool,
    route: bool,
    /// The whole trail, or only its new points.
    trail: bool,
    paths: bool,
    aimed: bool,
    said: bool,
    slide: bool,
    gear: bool,
    know: bool,
    /// Another square; what was seen of the world, when it is asked for.
    land: bool,
    atlas: bool,
    /// The Observe or Analyse under way; what was said; what was found.
    doing: bool,
    seen: bool,
    finds: bool,
    progress: bool,
    log: bool,
    cairns: bool,
    /// What the window shows once over the explorer: places found, a crossing that begins.
    happened: Vec<Value>,
}

/// A game as it is kept in a file. What an older file does not have is left as it was.
#[derive(Serialize, Deserialize)]
pub struct Kept {
    pub state: State,
    pub hash: String,
    #[serde(default)]
    pub paths: Paths,
    #[serde(default)]
    pub skill: Option<f64>,
    #[serde(default)]
    pub rig: Option<bool>,
    #[serde(default)]
    pub lamp: Option<bool>,
    #[serde(default)]
    pub boat: bool,
    #[serde(default)]
    pub trail: Vec<Option<[f64; 3]>>,
    #[serde(default)]
    pub log: Vec<Entry>,
    /// The clearest each cell of the square was seen (files of before the squares followed the
    /// explorer).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub known: Option<Runs>,
    /// What was seen of the whole world, and the paths outside the square, by cells of the world.
    #[serde(default)]
    pub world: Option<KeptAtlas>,
    #[serde(default)]
    pub elsewhere: Paths,
    #[serde(default)]
    pub left: Vec<Line>,
    /// The skills besides Hiking, by name; what was seen and found by looking.
    #[serde(default)]
    pub skills: BTreeMap<String, f64>,
    #[serde(default)]
    pub seen: Vec<Statement>,
    #[serde(default)]
    pub finds: Vec<Find>,
    /// None in a file of before 31 Dec: what is in view then is no discovery.
    #[serde(default)]
    pub met: Option<BTreeSet<String>>,
    #[serde(default)]
    pub progress: BTreeMap<String, Progress>,
    #[serde(default)]
    pub voice: speaking::KeptVoice,
    #[serde(default)]
    pub pause: Pause,
    /// What the player wrote and drew, their cairns, the animal trails they found.
    #[serde(default)]
    pub notes: Vec<Mark>,
    #[serde(default)]
    pub cairns: Vec<Cairn>,
    #[serde(default)]
    pub trails: Trails,
}

pub struct Game {
    land: Arc<Land>,
    at: State,
    /// The Hiking skill, 0 to 100, and the gear.
    skill: f64,
    rig: bool,
    lamp: bool,
    /// A canoe or a kayak on the rig: the places on the water show (user, 31 Dec).
    boat: bool,
    /// Straight to each point (sandbox).
    straight: bool,
    /// Only the ground the explorer knows counts for the way; else all of it (sandbox).
    own_map: bool,
    /// None: nobody looks (the replays, which show the whole map).
    know: Option<Know>,
    /// The distances of the last look round.
    looked: Ranges,
    /// What they know of the whole world; the square they are on is put in it when it is left.
    atlas: Atlas,
    /// The paths of the square, by its cells, and those of the rest of the world, by the world's.
    paths: Paths,
    elsewhere: Paths,
    /// The corner of the square the window was told is needed.
    wanted: Option<[f64; 2]>,
    /// Whether the window was told that the game stands still for it.
    stands: bool,
    lines: Vec<Line>,
    /// The paths outside the square, as they were when it was left: the paper map shows them so.
    left: Vec<Line>,
    /// The line behind the explorer, with its time (hours of the year); a gap where they were
    /// put elsewhere.
    trail: Vec<Option<[f64; 3]>>,
    told: usize,
    /// The points to walk to, and where the leg to the first began.
    points: Vec<At>,
    origin: Option<At>,
    way: Option<Route>,
    walk: Option<Walk>,
    walked: Walked,
    trip: Option<Trip>,
    aimed: Option<Aimed>,
    said: Option<Said>,
    log: Vec<Entry>,
    skills: BTreeMap<String, f64>,
    /// The Observe or Analyse under way.
    doing: Option<looking::Doing>,
    /// What Look, Observe and Analyse said, the last at the end, and the hidden places found.
    seen: Vec<Statement>,
    finds: Vec<Find>,
    /// The places that show from afar and were seen once (canyons; with a boat rapids and
    /// portages), by the same names as below; `quietly`: those in view now are not told.
    met: BTreeSet<String>,
    quietly: bool,
    /// The places used or done, by kind and point ("cave 79.510 85.310").
    progress: BTreeMap<String, Progress>,
    voice: speaking::Voice,
    pause: Pause,
    /// The player writes on the map.
    writing: bool,
    notes: notes::Notes,
    cairns: Vec<Cairn>,
    trails: Trails,
    new_trails: cairns::NewTrails,
    // what waits for `settle`
    hear: bool,
    replan: bool,
    stand: bool,
    light: bool,
    fresh: Fresh,
}

impl Game {
    /// A game at the start of a ground. `sees`: whether the explorer looks round (a replay on the
    /// whole map does without).
    pub fn new(land: Arc<Land>, sees: bool) -> Game {
        Game {
            at: land.start.clone(),
            skill: 0.0,
            rig: true,
            lamp: true,
            boat: false,
            straight: false,
            own_map: false,
            know: sees.then(|| Know::new(land.cv.n)),
            atlas: Atlas::new(None),
            elsewhere: Paths::default(),
            wanted: None,
            stands: false,
            land,
            looked: [0.0; 3],
            paths: Paths::default(),
            lines: Vec::new(),
            left: Vec::new(),
            trail: Vec::new(),
            told: 0,
            points: Vec::new(),
            origin: None,
            way: None,
            walk: None,
            walked: Walked::default(),
            trip: None,
            aimed: None,
            said: None,
            log: Vec::new(),
            skills: BTreeMap::new(),
            doing: None,
            seen: Vec::new(),
            finds: Vec::new(),
            met: BTreeSet::new(),
            quietly: false,
            progress: BTreeMap::new(),
            voice: Default::default(),
            pause: Pause::default(),
            writing: false,
            notes: Default::default(),
            cairns: Vec::new(),
            trails: Trails::new(),
            new_trails: Default::default(),
            hear: true,
            replan: false,
            stand: true,
            light: false,
            fresh: Fresh {
                state: true,
                gear: true,
                day: true,
                ..Fresh::default()
            },
        }
    }

    /// The heights of the world around, for what shows from afar.
    pub fn around(&mut self, far: Option<Arc<Far>>) {
        self.atlas = Atlas::new(far);
    }

    // ---- the square follows the explorer ----

    /// Cells a side of the world, and of the square, and the square's corner in cells and in km.
    fn frame(&self) -> (usize, usize, (usize, usize), (usize, usize)) {
        let km = |v: f64| v.round() as usize;
        let (x, y) = (km(self.at.x0), km(self.at.y0));
        let n = km(self.at.world_km) * PER_KM;
        (n, self.land.cv.n, (x * PER_KM, y * PER_KM), (x, y))
    }

    /// The corner of the square that is needed next, once the explorer nears the edge of theirs.
    pub fn wants(&self) -> Option<[f64; 2]> {
        if !self.land.roams {
            return None;
        }
        let s = &self.at;
        testmap::next_square(s).filter(|c| *c != [s.x0, s.y0])
    }

    /// The game stands still until the next ground is there.
    pub fn held(&self) -> bool {
        self.wants().is_some() && testmap::near_edge(&self.at)
    }

    /// Goes on on another square of the same world, the explorer on it.
    pub fn enter(&mut self, land: Arc<Land>) -> Result<(), String> {
        let s = State {
            x0: land.start.x0,
            y0: land.start.y0,
            ..self.at.clone()
        };
        land.check(&s)?;
        if self.walk.is_some() {
            self.leave_wear()?;
        }
        self.go_on(land, s);
        match &mut self.walk {
            Some(w) => (w.plan_at, w.look_at) = (w.gone, w.gone),
            None => self.replan = true,
        }
        Ok(())
    }

    /// Puts the explorer at once somewhere on another square of the same world (sandbox).
    pub fn enter_at(&mut self, land: Arc<Land>, s: State) -> Result<(), String> {
        land.check(&s)?;
        self.halt()?;
        self.give_up();
        self.points.clear();
        self.trip = None;
        self.set_way(None);
        self.set_aimed(None);
        self.trail.push(None);
        self.go_on(land, s);
        Ok(())
    }

    fn go_on(&mut self, land: Arc<Land>, s: State) {
        self.swap(land);
        self.at = s;
        let s = &self.at;
        let past = |p: &At| {
            let on = |v: f64, v0: f64| v >= v0 && v < v0 + s.km;
            !(on(p[0], s.x0) && on(p[1], s.y0))
        };
        self.left = (self.left.iter().chain(&self.lines))
            .flat_map(|l| l.parts(&past))
            .collect();
        self.recall();
        (self.fresh.state, self.fresh.day, self.fresh.gear) = (true, true, true);
        self.stand = true;
        self.trace();
    }

    /// Puts what the square holds with the rest of the world.
    fn stow(&mut self) {
        let (n, m, at, km) = self.frame();
        if let Some(k) = &self.know {
            self.atlas.put(k, km.0, km.1);
        }
        self.elsewhere
            .put(n, at, m, std::mem::take(&mut self.paths));
    }

    fn swap(&mut self, land: Arc<Land>) {
        self.stow();
        self.land = land;
        (self.fresh.land, self.wanted) = (true, None);
    }

    /// Takes out of the world what the square holds.
    fn recall(&mut self) {
        let (n, m, at, km) = self.frame();
        if let Some(k) = &mut self.know {
            *k = Know::new(m);
            // (it is of this many cells)
            let [seen, best] = self.atlas.window(km.0, km.1, m);
            let _ = k.recall(&seen, &best);
        }
        self.paths = self.elsewhere.cut(n, at, m);
    }

    /// The points to walk to that are on the square, up to the first that is not.
    fn ahead(&self) -> Vec<At> {
        let on = |p: &&At| self.land.cell(p[0], p[1]).is_ok();
        self.points.iter().take_while(on).copied().collect()
    }

    /// Whether a state is one of the square.
    pub fn check(&self, s: &State) -> Result<(), String> {
        self.land.check(s)
    }

    /// The hash of the world as it is.
    pub fn hash(&self) -> Result<String, String> {
        self.land.hash(&self.at)
    }

    /// Times faster than the clock on the wall the game's own goes on a walk.
    pub fn pace(&self) -> f64 {
        self.land.walk.get("game_speed")
    }

    /// How fast the clock goes against its own pace: slower, or not at all, while the player
    /// writes on the map, by the pause of the world.
    pub fn slowed(&self) -> f64 {
        match self.pause {
            _ if !self.writing => 1.0,
            Pause::Real => 0.0,
            Pause::Slowed => self.land.walk.get("slowed_speed") / self.pace(),
            Pause::None => 1.0,
        }
    }

    /// The player begins or ends writing on the map.
    pub fn writes(&mut self, yes: bool) {
        self.writing = yes;
        self.fresh.gear = true;
    }

    pub fn set_pause(&mut self, p: Pause) {
        self.pause = p;
        self.fresh.gear = true;
    }

    /// The window wants to draw what is known of the whole world.
    pub fn show_world(&mut self) {
        self.fresh.atlas = true;
    }

    pub fn state(&self) -> &State {
        &self.at
    }
    pub fn walking(&self) -> bool {
        self.walk.is_some()
    }
    /// The clock runs: the explorer walks, observes or analyses.
    pub fn busy(&self) -> bool {
        self.walk.is_some() || self.doing.is_some()
    }
    /// The last walk.
    pub fn walked(&self) -> &Walked {
        &self.walked
    }
    pub fn log(&self) -> &[Entry] {
        &self.log
    }
    /// The way worked out: its metres and hours, and what ends it, if anything does.
    pub fn way(&self) -> Option<(f64, f64, Option<Stop>)> {
        let w = self.way.as_ref()?;
        Some((w.end().m, w.end().hours, w.stop))
    }
    pub fn said(&self) -> Option<&Said> {
        self.said.as_ref()
    }
    pub fn known(&self) -> Option<&Know> {
        self.know.as_ref()
    }

    /// Something went wrong in the core: the walk ends, and it is said.
    pub fn fail(&mut self, s: Said) {
        self.walk = None;
        self.points.clear();
        (self.replan, self.stand, self.light) = (false, false, false);
        self.fresh.gear = true;
        self.set_way(None);
        self.say(Some(s));
    }

    fn feet(&self) -> At {
        [self.at.x, self.at.y]
    }
    fn time(&self) -> f64 {
        self.at.day * 24.0 + self.at.hour
    }
    fn say(&mut self, s: Option<Said>) {
        self.fresh.said |= self.said != s;
        self.said = s;
    }
    fn set_aimed(&mut self, a: Option<Aimed>) {
        self.fresh.aimed |= self.aimed.is_some() || a.is_some();
        self.aimed = a;
    }
    fn set_way(&mut self, w: Option<Route>) {
        self.way = w;
        self.fresh.route = true;
    }

    // ---- the player's intents ----

    /// Another moment or another place, at once (sandbox).
    pub fn set(&mut self, s: State) -> Result<(), String> {
        self.land.check(&s)?;
        let old = std::mem::replace(&mut self.at, s);
        let s = &self.at;
        let moved = (old.x, old.y) != (s.x, s.y);
        let other = old.day != s.day || old.weather != s.weather;
        (self.fresh.state, self.hear) = (true, true);
        self.fresh.day |= moved || other;
        self.light |= moved || other || old.hour != s.hour;
        self.stand |= moved;
        if old.day != s.day {
            self.trace();
        }
        if moved {
            self.halt()?;
            self.give_up();
            self.origin = None;
            self.set_aimed(None);
            self.trail.push(None);
        }
        self.replan();
        Ok(())
    }

    /// The skill and the gear.
    pub fn equip(&mut self, skill: f64, rig: bool, lamp: bool) {
        let same = (self.rig, self.lamp) == (rig, lamp) && self.walk.is_none();
        self.skill = skill.clamp(0.0, 100.0);
        (self.rig, self.lamp) = (rig, lamp);
        self.fresh.gear = true;
        // (the skill changes nothing before the walk)
        if !same {
            self.replan();
        }
    }

    /// A canoe or a kayak on the rig, or none. The rapids and portages already in sight get their
    /// signs, and are no discovery.
    pub fn load_boat(&mut self, yes: bool) -> Result<(), String> {
        self.fresh.gear = true;
        if yes && !std::mem::replace(&mut self.boat, yes) {
            self.quietly = true;
            self.first_seen(looking::Act::Seen)?;
        }
        self.boat = yes;
        Ok(())
    }

    /// How far the player is with a place, by its key; none: not begun.
    pub fn progress(&mut self, key: &str, to: Option<Progress>) {
        match to {
            Some(p) => self.progress.insert(key.into(), p),
            None => self.progress.remove(key),
        };
        self.fresh.progress = true;
    }

    /// Straight to each point or not; the explorer's own map or the whole one (sandbox).
    pub fn choose(&mut self, straight: bool, own_map: bool) {
        self.straight = straight;
        self.own_map = own_map && self.know.is_some();
        self.fresh.gear = true;
        self.replan();
    }

    /// Nothing drawn, walked or worn before now (a scenario opened).
    pub fn clear(&mut self) -> Result<(), String> {
        self.halt()?;
        self.give_up();
        self.points.clear();
        self.trail.clear();
        (self.origin, self.trip) = (None, None);
        self.fresh.trail = true;
        self.set_way(None);
        self.set_aimed(None);
        self.say(None);
        self.wear(Paths::default());
        self.raise(Vec::new());
        self.quiet();
        Ok(())
    }

    /// Other paths in place of those worn so far.
    pub fn wear(&mut self, paths: Paths) {
        self.paths = paths;
        self.elsewhere = Paths::default();
        self.left.clear();
        self.trip = None;
        self.fresh.gear = true;
        self.trace();
        self.replan();
    }

    pub fn forget(&mut self) {
        if let Some(k) = &mut self.know {
            k.forget();
            self.atlas.forget();
            self.stand = true;
        }
        self.finds.clear();
        self.met.clear();
        self.seen.clear();
        self.progress.clear();
        self.trails.clear();
        self.new_trails.all = true;
        (self.fresh.finds, self.fresh.seen, self.fresh.progress) = (true, true, true);
        self.replan();
    }

    /// One more point to walk to.
    pub fn add(&mut self, p: At) -> Result<(), String> {
        self.land.cell(p[0], p[1])?;
        self.say(None);
        if self.walk.is_none() {
            self.set_aimed(None);
        }
        self.points.push(p);
        self.fresh.route = true;
        self.replan();
        Ok(())
    }

    /// Stops the walk, or takes the last point back, or clears what was said; false when there
    /// was nothing to undo.
    pub fn back(&mut self) -> Result<bool, String> {
        if self.walk.is_some() {
            self.halt()?;
        } else if self.doing.is_some() {
            self.give_up();
        } else if self.points.pop().is_some() {
            self.set_way(None);
            if self.points.is_empty() {
                self.origin = None;
            }
            self.replan();
        } else if self.said.is_some() || self.aimed.is_some() {
            self.say(None);
            self.set_aimed(None);
        } else {
            return Ok(false);
        }
        Ok(true)
    }

    /// Starts the walk, or stops it.
    pub fn go(&mut self) -> Result<(), String> {
        if self.walk.is_some() {
            return self.halt();
        }
        self.settle(true)?;
        if self.points.is_empty() {
            self.say(Some(Said::NoWay));
        }
        if self.way.as_ref().is_none_or(|w| w.steps.len() < 2) {
            return Ok(());
        }
        self.say(None);
        self.give_up();
        let at = self.feet();
        let old = self.time() - self.land.walk.get("trail_hours");
        self.walk = Some(Walk {
            began: [at[0], at[1], self.at.day, self.at.hour],
            before: 0.0,
            done: 0.0,
            leg: at,
            own: (self.trail.iter().flatten())
                .filter(|p| p[2] >= old)
                .map(|p| [p[0], p[1]])
                .collect(),
            gone: 0.0,
            plan_at: 0.0,
            look_at: 0.0,
            off: [0.0; 2],
            slide: None,
        });
        self.set_aimed(None);
        self.trail.push(None);
        self.mark();
        self.walked = Walked {
            line: vec![at],
            ..Walked::default()
        };
        self.trip = Some(Trip {
            at,
            to: Vec::new(),
            hour: self.at.hour,
        });
        (self.fresh.gear, self.fresh.slide) = (true, true);
        Ok(())
    }

    /// The last walk again, once a day from the next day on, each time over the paths as they are
    /// by then (sandbox).
    pub fn again(&mut self, times: usize) -> Result<(), String> {
        let Some(t) = self.last_trip().cloned() else {
            return Ok(());
        };
        let (mut day, mut paths) = (self.at.day, self.paths.clone());
        let (mut why, mut counted) = (None, 0);
        for _ in 0..times.min(MOST_AGAIN) {
            day = next_day(day);
            let q = Question {
                ask: self.ask(t.at, t.at, t.to.clone(), None),
                day,
                hour: t.hour,
                weather: &self.at.weather,
                lamp: self.lamp,
                paths: &paths,
                cairns: &self.cairns,
                trails: self.trails_walked(),
            };
            let w = self.land.way(&q, self.ground())?;
            let line: Vec<At> = w.points.iter().map(|p| [p.x, p.y]).collect();
            let no = self.land.wear(&mut paths, &line, day)?;
            counted += usize::from(no.is_none());
            why = why.or(no);
        }
        self.paths = paths;
        let s = State {
            day,
            ..self.at.clone()
        };
        self.set(s)?;
        self.trace();
        let level = self.lines.iter().map(|l| l.level).max().unwrap_or(0);
        self.say(Some(Said::Again {
            counted,
            day,
            why: why.filter(|_| counted == 0),
            level,
        }));
        Ok(())
    }

    /// The game as it is now, to keep.
    pub fn keep(&mut self) -> Result<Kept, String> {
        if let Some(k) = &self.know {
            let (.., km) = self.frame();
            self.atlas.put(k, km.0, km.1);
        }
        Ok(Kept {
            hash: self.land.hash(&self.at)?,
            state: self.at.clone(),
            paths: self.paths.clone(),
            skill: Some(self.skill),
            rig: Some(self.rig),
            lamp: Some(self.lamp),
            boat: self.boat,
            trail: self.trail.clone(),
            log: self.log.clone(),
            known: None,
            world: self.know.as_ref().map(|_| self.atlas.keep()),
            elsewhere: self.elsewhere.clone(),
            left: self.left.clone(),
            skills: self.skills.clone(),
            seen: self.seen.clone(),
            finds: self.finds.clone(),
            met: Some(self.met.clone()),
            progress: self.progress.clone(),
            voice: self.voice.keep(),
            pause: self.pause,
            notes: self.notes.keep(),
            cairns: self.cairns.clone(),
            trails: self.trails.clone(),
        })
    }

    /// Goes on from a game kept; whether it was kept on the same world. `next`: its square, when
    /// it is not the one shown.
    pub fn open(&mut self, k: Kept, next: Option<Arc<Land>>) -> Result<bool, String> {
        let land = next.unwrap_or_else(|| self.land.clone());
        land.check(&k.state)?;
        let same = land.hash(&k.state)? == k.hash;
        self.halt()?;
        self.give_up();
        if let Some(w) = &k.world {
            self.atlas.recall(w)?;
            if !Arc::ptr_eq(&land, &self.land) {
                self.land = land;
                (self.fresh.land, self.wanted) = (true, None);
            }
            (self.at.x0, self.at.y0) = (k.state.x0, k.state.y0);
            self.recall();
            self.stand = true;
        } else if let (Some(mine), Some(r)) = (&mut self.know, &k.known) {
            let seen = unrolled(r, land.cv.n * land.cv.n)?;
            mine.recall(&seen, &seen)?;
            self.stand = true;
        }
        self.wear(k.paths);
        (self.elsewhere, self.left) = (k.elsewhere, k.left);
        self.set(k.state)?;
        // (a file of before 29 Dec has the state and the paths only)
        if let Some(skill) = k.skill {
            let gear = (k.rig.unwrap_or(self.rig), k.lamp.unwrap_or(self.lamp));
            self.equip(skill, gear.0, gear.1);
            (self.trail, self.log) = (k.trail, k.log);
            (self.fresh.trail, self.fresh.log) = (true, true);
            (self.skills, self.seen, self.finds) = (k.skills, k.seen, k.finds);
            (self.fresh.finds, self.fresh.seen, self.light) = (true, true, true);
            (self.boat, self.progress) = (k.boat, k.progress);
            self.quietly = k.met.is_none();
            self.met = k.met.unwrap_or_default();
            self.fresh.progress = true;
            self.recall_voice(k.voice);
        }
        self.pause = k.pause;
        self.notes = notes::Notes::recall(k.notes);
        self.raise(k.cairns);
        (self.trails, self.new_trails.all) = (k.trails, true);
        Ok(same)
    }

    // ---- what follows from them ----

    fn replan(&mut self) {
        match &mut self.walk {
            Some(w) => w.plan_at = w.gone,
            None => self.replan = true,
        }
    }

    /// The paths as they are on the day.
    fn trace(&mut self) {
        self.lines = self.land.lines(&self.paths, self.at.day);
        self.fresh.paths = true;
        // (the cairns wear by the day too)
        self.fresh.cairns |= !self.cairns.is_empty();
    }

    /// The ground that counts for the way; none: all of it.
    fn ground(&self) -> Option<&[u8]> {
        let k = self.know.as_ref().filter(|_| self.own_map)?;
        Some(&k.best)
    }

    fn ask(&self, at: At, from: At, to: Vec<At>, heading: Option<At>) -> Ask {
        Ask {
            at,
            from,
            to,
            rig: self.rig,
            straight: self.straight,
            heading,
        }
    }

    fn question(&self, ask: Ask) -> Question<'_> {
        Question {
            ask,
            day: self.at.day,
            hour: self.at.hour,
            weather: &self.at.weather,
            lamp: self.lamp,
            paths: &self.paths,
            cairns: &self.cairns,
            trails: self.trails_walked(),
        }
    }

    /// Works out what the last intents left to do: what shows from here, then the way. `all`:
    /// also the light alone, which may wait while it changes many times a second.
    pub fn settle(&mut self, all: bool) -> Result<(), String> {
        if self.stand || (all && self.light) {
            self.look()?;
        }
        if self.hear && !self.light {
            self.hear()?;
        }
        if std::mem::take(&mut self.replan) && self.walk.is_none() {
            if self.points.is_empty() {
                if self.way.is_some() {
                    self.set_way(None);
                }
                return Ok(());
            }
            let to = self.ahead();
            if to.is_empty() {
                self.set_way(None);
                return Ok(());
            }
            let at = self.feet();
            let from = *self.origin.get_or_insert(at);
            let ask = self.ask(at, from, to, None);
            let w = self.land.way(&self.question(ask), self.ground())?;
            self.set_way(Some(Route::new(w)));
        }
        Ok(())
    }

    /// Whether `settle(true)` has something to do.
    pub fn waits(&self) -> bool {
        self.stand || self.light || self.replan || self.hear
    }

    /// Looks round from where the explorer stands, in the light of the moment.
    fn look(&mut self) -> Result<(), String> {
        let stand = std::mem::take(&mut self.stand);
        self.light = false;
        if self.know.is_none() {
            return Ok(());
        }
        let ranges = self
            .land
            .light_now(&self.at, self.skill_of(OBSERVATION))?
            .ranges;
        let Some(know) = &mut self.know else {
            return Ok(());
        };
        if stand {
            let clear = self.land.look(&self.at, self.land.sky.sights[0].ranges[0]);
            let (x, y) = (self.at.x - self.at.x0, self.at.y - self.at.y0);
            know.stand(x, y, &clear, &self.land.stretch);
            let view = self.atlas.far().map(|f| {
                let far = 1.15 * self.land.sky.sights[0].ranges[0];
                self.land.beyond(&self.at, f, far)
            });
            self.atlas.stand(view.unwrap_or_default());
        } else if ranges == self.looked {
            return Ok(());
        }
        know.look(ranges);
        self.atlas.look(ranges);
        self.looked = ranges;
        self.fresh.know = true;
        self.notice()
    }

    /// The explorer's place joins the line behind them.
    fn mark(&mut self) {
        let t = self.time();
        self.trail.push(Some([self.at.x, self.at.y, t]));
        // (what has faded for good goes, now and then)
        let old = t - self.land.walk.get("trail_hours");
        let live = |p: &Option<[f64; 3]>| p.is_some_and(|p| p[2] >= old);
        let gone = self.trail.iter().position(live).unwrap_or(0);
        if gone > 200 {
            self.trail.drain(..gone);
            self.told = self.told.saturating_sub(gone);
        }
    }

    /// Lets hours of the game pass on the walk.
    pub fn advance(&mut self, mut hours: f64) -> Result<(), String> {
        while hours > 0.0 {
            if self.doing.is_some() {
                hours -= self.work(hours)?;
            } else if self.walk.is_some() && !self.held() {
                hours -= self.stride(hours)?;
            } else {
                break;
            }
        }
        Ok(())
    }

    /// Walks to the end, whatever the time it takes.
    pub fn arrive(&mut self) -> Result<(), String> {
        while self.walk.is_some() {
            if self.held() {
                return Err("the next ground is missing".into());
            }
            self.stride(f64::INFINITY)?;
        }
        Ok(())
    }

    /// Goes on for `most` hours, or up to where something happens; the hours it took.
    fn stride(&mut self, most: f64) -> Result<f64, String> {
        let (Some(w), Some(r)) = (&mut self.walk, &self.way) else {
            return Ok(most);
        };
        let here = r.at_m(w.gone);
        let end = r.end().m;
        let notice = w.slide.as_ref().and_then(|s| s.notice);
        let leg = r.ends.first().map_or(end, |&e| r.steps[e].m);
        // (the line behind has a point every few metres)
        let point = (w.metres() / TRAIL + 1e-6).floor() * TRAIL + TRAIL - w.before;
        // (and at each water waded, from its bank on)
        let waters = || {
            let all = r.steps.iter().enumerate().filter(|(_, s)| s.ford.is_some());
            all.map(|(i, s)| (r.steps[i.saturating_sub(FINE)].m, s))
        };
        let waded = (waters().find(|w| w.1.m > here.m)).map_or(end, |w| w.1.m);
        let edge = (waters().find(|w| w.0 > here.m)).map_or(end, |w| w.0);
        let next = [
            w.plan_at,
            w.look_at,
            leg,
            notice.unwrap_or(end),
            point,
            waded,
            edge,
        ];
        // exactly there, so that the walk is the same however the time is cut
        let m = next.into_iter().fold(end, f64::min).max(w.gone);
        let mut to = Step { m, ..r.at_m(m) };
        let mut took = to.hours - here.hours;
        // (all of the time used: exactly none is left)
        if took >= most {
            to = r.spot(here.hours + most, |s| s.hours);
            took = most;
        }
        let on = to.m - here.m;
        self.walked.m += on;
        self.walked.hours += took;
        self.walked.effort += to.effort - here.effort;
        let fords = (r.steps.iter()).filter(|s| s.m > here.m && s.m <= to.m);
        let waded: Vec<f64> = fords.filter_map(|s| Some(s.ford?.depth)).collect();
        self.walked.fords += waded.len();
        w.gone = to.m;
        let gone = to.m;
        let off = far(w.off_at(gone), [0.0; 2]);
        self.walked.off = off;
        [self.at.x, self.at.y] = to.at;
        let ahead = waters().find(|w| w.0 <= gone && w.1.m > gone);
        let ahead = ahead.and_then(|(_, s)| Some((s.ford?, s.at, s.m)));
        let over = ahead.map(|a| a.2);
        self.pass(took);
        if let Some((f, to, _)) = ahead {
            self.enters(&f, to);
        }
        self.fresh.state = true;
        if let Some(deep) = waded.into_iter().reduce(f64::max) {
            self.hear_crossing(deep)?;
        }
        if gone >= point {
            self.walked.line.push(to.at);
            self.mark();
        }
        // a point reached: the next leg begins there
        if gone >= leg - THERE {
            self.next_leg();
        }
        if gone >= end - THERE {
            self.end(off)?;
        } else if notice.is_some_and(|m| gone >= m) {
            self.walked.noticed = true;
            self.said_end("noticed", Some(Said::Noticed { off }));
            self.halt()?;
        } else {
            let w = self.walk.as_mut().ok_or("no walk")?;
            let (look, plan) = (gone >= w.look_at, gone >= w.plan_at);
            if look {
                w.look_at = gone + self.land.walk.get("look_again");
                self.stand = true;
                self.fresh.day = true;
                self.look()?;
                self.hear()?;
            }
            // (not in the middle of a crossing: it would no longer be one)
            match over {
                Some(m) if plan => self.walk.as_mut().ok_or("no walk")?.plan_at = m,
                _ if plan => self.plan_on()?,
                _ => {}
            }
        }
        Ok(took)
    }

    /// The explorer goes into the water of a crossing that ends at `to`: told once.
    fn enters(&mut self, f: &Ford, to: At) {
        if (self.walked.wades).is_some_and(|o| far(o, to) < SAME_FORD) {
            return;
        }
        self.walked.wades = Some(to);
        let of = if f.width >= self.land.voices.rule("river_from") {
            "river"
        } else {
            "stream"
        };
        let mut told = json!(f);
        (told["what"], told["of"]) = ("crossing".into(), of.into());
        self.fresh.happened.push(told);
        self.log_now("crossing", Some(of.into()));
        if let Some(e) = self.log.last_mut() {
            e.m = (f.width * 10.0).round() / 10.0;
        }
    }

    /// Lets the clock run.
    fn pass(&mut self, hours: f64) {
        self.rest(hours * 3600.0 / self.pace() / self.voice.speed);
        let h = self.at.hour + hours;
        if h < 24.0 {
            self.at.hour = h;
            return;
        }
        let days = (h / 24.0).floor();
        self.at.hour = h - days * 24.0;
        for _ in 0..days as usize {
            self.at.day = next_day(self.at.day);
        }
        self.fresh.day = true;
        self.trace();
    }

    /// The points reached by now are behind.
    fn next_leg(&mut self) {
        let (Some(w), Some(r)) = (&mut self.walk, &mut self.way) else {
            return;
        };
        while r
            .ends
            .first()
            .is_some_and(|&e| w.gone >= r.steps[e].m - THERE)
        {
            let e = r.steps[r.ends.remove(0)].at;
            self.origin = Some(e);
            if let Some(t) = &mut self.trip {
                t.to.push(e);
            }
            if !self.points.is_empty() {
                let goal = self.points.remove(0);
                w.done += far(goal, w.leg);
                w.leg = goal;
            }
            self.fresh.route = true;
        }
    }

    /// The way from here on, as the ground and the light are known now; the feet may slide off it.
    fn plan_on(&mut self) -> Result<(), String> {
        let (Some(w), Some(r)) = (&self.walk, &self.way) else {
            return Ok(());
        };
        let ahead = self.ahead();
        let Some(&to) = ahead.first() else {
            return self.halt();
        };
        let (here, before) = (r.at_m(w.gone), r.at_m((w.gone - 5.0).max(0.0)));
        let heading = [0, 1].map(|c| here.at[c] - before.at[c]);
        let (at, off) = (self.feet(), w.off_at(w.gone));
        let own = self.skill >= self.land.walk.get("drift_own_skill");
        let a = Astray {
            skill: self.skill,
            began: w.began,
            off,
            walked: w.metres(),
            long: w.done + far(to, w.leg),
            trail: if own { w.own.clone() } else { Vec::new() },
        };
        let ask = self.ask(
            at,
            self.origin.unwrap_or(at),
            ahead,
            (heading != [0.0; 2]).then_some(heading),
        );
        let (way, slide) = self.land.astray(&self.question(ask), &a, self.ground())?;
        let lost = slide.share > 0.0 || far(off, [0.0; 2]) > ON_LINE;
        // the line drawn stays the one aimed for, until the feet are back on it
        if !lost {
            self.set_aimed(None);
        } else if self.aimed.is_none()
            && let (Some(w), Some(r)) = (&self.walk, &self.way)
        {
            let a = Aimed {
                steps: r.steps.clone(),
                from: w.gone - w.metres(),
                to: self.points[self.points.len() - 1],
            };
            self.set_aimed(Some(a));
        }
        let again = self.land.walk.get("plan_again");
        let route = Route::new(way);
        let own_map = self.own_map;
        let w = self.walk.as_mut().ok_or("no walk")?;
        if slide.sure && !lost {
            (w.done, w.leg) = (0.0, at);
        }
        // (the whole map shown: nothing new can be learnt, the way stays while the line is easy
        // to hold)
        w.plan_at = if own_map {
            again.min(route.sure.max(AHEAD))
        } else {
            again.max(slide.calm)
        };
        w.look_at -= w.gone;
        w.before += w.gone;
        w.gone = 0.0;
        (w.off, w.slide) = (off, Some(slide));
        self.set_way(Some(route));
        self.fresh.slide = true;
        Ok(())
    }

    /// The walk has come to the end of its way.
    fn end(&mut self, off: f64) -> Result<(), String> {
        let stop = self.way.as_ref().and_then(|w| w.stop);
        let told = off >= self.land.walk.get("drift_told");
        self.walked.stop = stop;
        match stop {
            Some(stop) => {
                let off = told.then_some(off);
                self.said_end("stopped", Some(Said::Stopped { stop, off }));
            }
            None if told => self.said_end("beside", Some(Said::Beside { off })),
            None => {
                self.said_end("arrived", None);
                self.set_aimed(None);
            }
        }
        // (what is left lies past the square: its turn comes with the next one)
        if stop.is_some() || told {
            self.points.clear();
        }
        self.halt()
    }

    fn said_end(&mut self, what: &str, s: Option<Said>) {
        self.say(s);
        self.log_now(what, None);
    }

    fn log_now(&mut self, what: &str, of: Option<String>) {
        let walk = of.is_none();
        let n = self.count();
        self.log.push(Entry {
            n,
            day: self.at.day,
            hour: self.at.hour,
            x: self.at.x,
            y: self.at.y,
            what: what.into(),
            why: self.walked.stop.filter(|_| walk),
            m: if walk { self.walked.m } else { 0.0 },
            of,
        });
        self.fresh.log = true;
    }

    /// The walk ends here; what is left of the way starts again from here, and the trip leaves
    /// its mark.
    fn halt(&mut self) -> Result<(), String> {
        if self.walk.take().is_none() {
            return Ok(());
        }
        self.origin = None;
        self.set_way(None);
        (self.fresh.gear, self.fresh.slide, self.stand) = (true, true, true);
        // (where the walk ended, even when the explorer was put elsewhere since)
        let mut end = *self.walked.line.last().unwrap_or(&self.feet());
        if far(end, self.feet()) < 100.0 {
            end = self.feet();
            self.walked.line.push(end);
            self.mark();
        }
        if let Some(t) = &mut self.trip
            && t.to.last().is_none_or(|&l| far(l, end) > 5.0)
        {
            t.to.push(end);
        }
        self.leave_wear()?;
        (self.replan, self.hear) = (true, true);
        Ok(())
    }

    /// The part of the walk that is on the square leaves its wear. (Walked twice: a cell takes one
    /// crossing a day.)
    fn leave_wear(&mut self) -> Result<(), String> {
        let line = &self.walked.line;
        let off = |p: &At| self.land.cell(p[0], p[1]).is_err();
        let from = line.iter().rposition(off).map_or(0, |i| i + 1);
        if line.len() > from + 2 {
            self.land
                .wear(&mut self.paths, &line[from..], self.at.day)?;
            self.trace();
        }
        Ok(())
    }

    /// The last walk, if it can be walked again from here.
    fn last_trip(&self) -> Option<&Trip> {
        let on = |p: &At| self.land.cell(p[0], p[1]).is_ok();
        (self.trip.as_ref()).filter(|t| self.walk.is_none() && on(&t.at) && t.to.iter().all(on))
    }

    // ---- what the window shows ----

    /// What has changed since the last time, and the maps of clarity that go with it.
    pub fn news(&mut self) -> Result<Option<News<'_>>, String> {
        let f = std::mem::take(&mut self.fresh);
        let trails = self.trails_told();
        let mut v = serde_json::Map::new();
        let mut put = |k: &str, x: Value| v.insert(k.into(), x);
        if f.land {
            put("land", json!([self.at.x0, self.at.y0]));
        }
        let wants = self.wants();
        if f.state && wants != self.wanted {
            put("wants", json!(wants));
        }
        let held = self.held();
        if held != self.stands {
            put("held", json!(held));
        }
        if f.state {
            put("state", told(&self.at)?);
            put("gone", json!(self.walk.as_ref().map(|w| w.gone)));
            put("metres", json!(self.walk.as_ref().map(Walk::metres)));
        }
        if f.day {
            put("day", self.land.day(&self.at, self.skill_of(OBSERVATION))?);
        }
        if f.route {
            put("points", told(&self.points)?);
            put("way", self.way.as_ref().map_or(Value::Null, Route::told));
        }
        if f.trail || self.told > self.trail.len() {
            self.told = 0;
            put("trail_all", json!(true));
        }
        if f.trail || self.told < self.trail.len() {
            put("trail", told(&self.trail[self.told..])?);
            self.told = self.trail.len();
        }
        if f.paths {
            put("paths", told(&self.paths)?);
            put("lines", told(&self.lines)?);
        }
        if f.aimed {
            let r = |v: f64, k: f64| (v * k).round() / k;
            let row_of = |a: &Aimed| {
                let row = |s: &Step| [r(s.at[0], 1e6), r(s.at[1], 1e6), r(s.m, 100.0)];
                let rows: Vec<_> = a.steps.iter().map(row).collect();
                json!({"points": rows, "from": a.from, "to": a.to})
            };
            put("aimed", self.aimed.as_ref().map_or(Value::Null, row_of));
        }
        if f.said {
            put("said", told(&self.said)?);
        }
        if f.slide {
            let s = self.walk.as_ref().and_then(|w| w.slide.as_ref());
            let of = |s: &Slide| json!({"share": s.share, "causes": s.causes, "cuts": s.cuts, "sure": s.sure});
            put("slide", s.map_or(Value::Null, of));
        }
        if f.gear {
            put(
                "gear",
                json!({
                    "skill": self.skill, "skills": self.skills, "rig": self.rig, "lamp": self.lamp,
                    "boat": self.boat, "straight": self.straight, "own_map": self.own_map,
                    "walking": self.walk.is_some(), "again": self.last_trip().is_some(),
                    "pause": self.pause, "slowed": self.slowed(),
                }),
            );
        }
        if f.doing {
            put("doing", json!(self.doing));
        }
        if f.seen {
            let from = self.seen.len().saturating_sub(looking::SHOWN);
            put("seen", told(&self.seen[from..])?);
        }
        if f.finds {
            put("finds", told(&self.finds)?);
        }
        if f.progress {
            put("progress", told(&self.progress)?);
        }
        if let Some(h) = self.voice.news() {
            put("heard", h);
        }
        if let Some(n) = self.notes.news() {
            put("marks", n);
        }
        if f.cairns {
            put("cairns", json!(self.cairns_told()));
        }
        if let Some(t) = trails {
            put("trails", t);
        }
        if !f.happened.is_empty() {
            put("happened", json!(f.happened));
        }
        if f.log {
            let kept = self.land.voices.rule("events_kept") as usize;
            put(
                "log",
                told(&self.log[self.log.len().saturating_sub(kept)..])?,
            );
        }
        if f.state {
            self.wanted = wants;
        }
        self.stands = held;
        let mut maps = BTreeMap::new();
        if let Some(k) = self.know.as_ref().filter(|_| f.know) {
            maps = BTreeMap::from([
                ("now", Cow::from(&k.now)),
                ("best", Cow::from(&k.best)),
                ("cover", Cow::from(&k.cover)),
                ("detail", Cow::from(&k.detail)),
                ("symbols", Cow::from(&k.symbols)),
            ]);
        }
        if let Some(k) = self.know.as_ref().filter(|_| f.atlas) {
            let (.., km) = self.frame();
            self.atlas.put(k, km.0, km.1);
            let (tiles, cells) = self.atlas.drawn();
            v.insert(
                "atlas".into(),
                json!({
                "tiles": tiles, "far": self.atlas.far().map(|f| f.n), "lines": told(&self.left)?,
            }),
            );
            maps.insert("tiles", Cow::from(cells));
            maps.insert("far", Cow::from(self.atlas.glimpsed()));
        }
        Ok((!v.is_empty() || !maps.is_empty()).then_some(News {
            told: Value::Object(v),
            maps,
        }))
    }
}

pub struct News<'n> {
    pub told: Value,
    /// Clarity by cell, a byte each (`know::Know`).
    pub maps: BTreeMap<&'static str, Cow<'n, [u8]>>,
}

/// The day after, the last of the year followed by the first.
fn next_day(day: f64) -> f64 {
    day.round().rem_euclid(crate::sky::DAYS as f64) + 1.0
}

fn told<T: Serialize + ?Sized>(v: &T) -> Result<Value, String> {
    serde_json::to_value(v).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::tests::{Folders, on_the_test_map, on_two_squares};
    use std::path::Path;

    const NEAR: At = [77.33, 84.6];
    const FAR: At = [77.6, 83.9];

    /// A beginner in the fog on their way to two points.
    fn lost(land: &Arc<Land>) -> Game {
        let mut g = Game::new(land.clone(), true);
        g.set(State {
            weather: "fog".into(),
            ..land.start.clone()
        })
        .unwrap();
        g.choose(false, true);
        g.add(NEAR).unwrap();
        g.add(FAR).unwrap();
        g.go().unwrap();
        assert!(g.walking());
        g
    }

    fn close(a: &State, b: &State) -> bool {
        far([a.x, a.y], [b.x, b.y]) < 0.5 && (a.hour - b.hour).abs() < 1e-3
    }

    #[test]
    fn a_game_goes_the_same_way_however_the_time_is_cut_and_is_kept_whole() {
        on_the_test_map("game", |land| {
            // in one go, then in unequal bits
            let mut a = lost(&land);
            a.arrive().unwrap();
            let mut b = lost(&land);
            for i in 0.. {
                if !b.walking() {
                    break;
                }
                assert!(i < 100_000, "the walk never ends");
                b.advance([0.0004, 0.0031, 0.0127][i % 3]).unwrap();
                b.settle(i % 5 == 0).unwrap();
            }
            assert!(close(a.state(), b.state()), "{:?} {:?}", a.at, b.at);
            assert_eq!(a.log().len(), 1);
            assert!((a.walked().m - b.walked().m).abs() < 0.5);
            assert_eq!(a.said(), b.said());

            // kept and opened again: the same place, paths, skill and knowledge
            a.equip(35.0, false, true);
            a.settle(true).unwrap();
            let text = serde_json::to_string(&a.keep().unwrap()).unwrap();
            let mut c = Game::new(land.clone(), true);
            assert!(c.open(serde_json::from_str(&text).unwrap(), None).unwrap());
            c.settle(true).unwrap();
            assert_eq!(c.state(), a.state());
            assert_eq!((c.skill, c.rig, c.lamp), (35.0, false, true));
            assert_eq!(c.log(), a.log());
            let (k, l) = (a.known().unwrap(), c.known().unwrap());
            assert!(k.kept() == l.kept(), "not the same knowledge");
            assert_eq!(text, serde_json::to_string(&c.keep().unwrap()).unwrap());

            // a file of before the game was kept whole: the state and the paths only
            let old = json!({"state": a.state(), "hash": "0", "paths": []});
            let same = c.open(serde_json::from_value(old).unwrap(), None).unwrap();
            assert!(!same && c.skill == 35.0);
        });
    }

    /// The next square under a walk: it goes on, with the paths and what was seen; without the
    /// next ground it waits before the edge.
    #[test]
    fn the_ground_follows_the_explorer() {
        on_two_squares("follow", |two| {
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
            let [a, b] =
                two.map(|[dir, year]: Folders| Arc::new(Land::load(&root, &dir, &year).unwrap()));
            let mut g = Game::new(a.clone(), true);
            // somewhere the way south is open, over the edge of the first square's middle
            let open = (0..45).map(|i| 75.9 + 0.05 * f64::from(i)).find(|&x| {
                g.clear().unwrap();
                let s = State {
                    x,
                    y: 84.9,
                    ..a.start.clone()
                };
                g.set(s).unwrap();
                g.choose(true, false);
                g.add([x, 85.6]).unwrap();
                g.settle(true).unwrap();
                matches!(g.way(), Some((m, _, None)) if m > 690.0)
            });
            assert!(open.is_some(), "no way south");
            assert_eq!(g.wants(), Some([72.0, 80.0]));
            assert!(!g.held());
            g.go().unwrap();
            while !g.held() {
                assert!(g.walking(), "ended before the edge: {:?}", g.said());
                g.advance(0.002).unwrap();
            }
            // it waits, for as long as it takes
            let (at, m) = (g.state().clone(), g.walked().m);
            g.advance(5.0).unwrap();
            assert!(*g.state() == at && g.walking() && g.arrive().is_err());
            g.settle(true).unwrap();
            let seen = g.known().unwrap().best.clone();
            let truly = g.known().unwrap().kept().to_vec();

            g.enter(b.clone()).unwrap();
            g.settle(true).unwrap();
            assert!(!g.held() && g.wants().is_none() && g.walking());
            let news = g.news().unwrap().unwrap();
            assert_eq!(news.told["land"], json!([72.0, 80.0]));
            let s = g.state().clone();
            assert_eq!((s.x, s.y, s.day, s.hour), (at.x, at.y, at.day, at.hour));
            let now = &g.known().unwrap().best;
            let (n, south) = (500, 200);
            let lost = |k: usize| now[k] < seen[k + south * n];
            assert_eq!((0..(n - south) * n).filter(|&k| lost(k)).count(), 0);
            g.arrive().unwrap();
            assert!(g.walked().m > m + 100.0 && g.state().y > 85.3, "{:?}", g.at);
            // the whole walk left its mark, on both squares
            let worn = |g: &Game| {
                let mut all = g.elsewhere.clone();
                let (w, m, at, _) = g.frame();
                all.put(w, at, m, g.paths.clone());
                serde_json::to_string(&all).unwrap()
            };
            let (paths, log) = (worn(&g), g.log().len());
            assert!(paths.len() > 100, "{paths}");

            // kept there, and opened by a game that stands on the other square
            g.settle(true).unwrap();
            let text = serde_json::to_string(&g.keep().unwrap()).unwrap();
            let kept = || serde_json::from_str::<Kept>(&text).unwrap();
            let mut c = Game::new(a.clone(), true);
            assert!(c.open(kept(), None).is_err(), "of another square");
            assert!(c.open(kept(), Some(b.clone())).unwrap());
            c.settle(true).unwrap();
            assert!((c.state(), worn(&c), c.log().len()) == (g.state(), paths.clone(), log));
            assert_eq!(text, serde_json::to_string(&c.keep().unwrap()).unwrap());

            // and back at the start: what was known of the first square is still known
            c.enter_at(a.clone(), a.start.clone()).unwrap();
            c.settle(true).unwrap();
            assert!(*c.state() == a.start && !c.walking());
            assert_eq!(worn(&c), paths);
            let back = &c.known().unwrap().best;
            let all = 0..seen.len();
            let kept = c.known().unwrap().kept();
            assert_eq!(all.clone().filter(|&k| kept[k] < truly[k]).count(), 0);
            assert!(all.clone().all(|k| seen[k] == 0 || back[k] > 0));
            // (the small pockets nobody saw are filled in anew, a few a little dimmer)
            let dimmer = |&k: &usize| u16::from(back[k]) + 1 < u16::from(seen[k]);
            assert!(all.filter(dimmer).count() < 100);
        });
    }

    #[test]
    fn stopping_and_undoing() {
        on_the_test_map("undo", |land| {
            let mut g = Game::new(land.clone(), true);
            g.settle(true).unwrap();
            assert!(!g.back().unwrap(), "nothing to undo yet");
            g.go().unwrap();
            assert_eq!(g.said(), Some(&Said::NoWay));
            assert!(g.back().unwrap());
            g.add(NEAR).unwrap();
            g.add(FAR).unwrap();
            g.settle(true).unwrap();
            let both = g.way().unwrap().0;
            assert!(g.back().unwrap());
            g.settle(true).unwrap();
            assert!(g.way().unwrap().0 < both);
            assert!(g.add([0.0, 0.0]).is_err(), "outside the ground");

            // stopped on the way: the point stays, and the way starts from the feet
            g.go().unwrap();
            g.advance(0.01).unwrap();
            assert!(g.back().unwrap() && !g.walking());
            g.settle(true).unwrap();
            let (left, ..) = g.way().unwrap();
            assert!(left > 10.0 && g.walked().m > 10.0);
            // put elsewhere: the walk ends, the clock does not move
            g.go().unwrap();
            let s = State {
                x: 77.0,
                ..g.state().clone()
            };
            g.set(s.clone()).unwrap();
            assert!(!g.walking() && close(g.state(), &s));
        });
    }
}
