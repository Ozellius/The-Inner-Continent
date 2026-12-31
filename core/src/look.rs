//! What Look, Observe and Analyse may say of the land (design, OA1 to OA5, LO1 to LO8): what is
//! true at a point (`Facts`), and the lines of the Look library that fit it (`Library`). The
//! lines are in `data/source/text/look.csv`; `data/source/look/look_links.csv` says what must be
//! true for each to be said, so that a line the land cannot back stays silent (user, 29 Dec,
//! TRANSMISSION 587). Who looks, when and how clearly is the game's (`game/looking.rs`).

use crate::ford::{Flow, Ford, State as Crossing, ford, is_stream};
use crate::land::Land;
use crate::mapdraw::Cover;
use crate::testmap::{PER_KM, State, wooded};
use crate::walk::{CELL, table};
use crate::worldgen::tile::{LAKE, OXBOW, POND, RIVER, SEA, SEASONAL, STREAM};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

type At = [f64; 2];

/// How clearly a thing shows, from 1 to 3 (`know::level`).
pub const CLARITIES: [&str; 3] = ["Far", "Rough", "Well"];
const ROCKS: [&str; 5] = [
    "crystalline",
    "limestone",
    "soft rock",
    "volcanic",
    "schist",
];
/// By the form of the trees (`worldgen::cover::F_*`).
const TREES: [&str; 4] = ["broadleaf", "conifer", "tropical", "thorn"];
const POINTS: [&str; 8] = [
    "north",
    "north-east",
    "east",
    "south-east",
    "south",
    "south-west",
    "west",
    "north-west",
];
/// Sea cells whose coast code is a reef (`Cells::coast`).
const REEF: u8 = 3;
/// A lake is walked round for its shore over so many cells at most.
const SHORE: usize = 4000;
/// The facts that are true or not; those of a kind are written `kind:value`.
const FACTS: [&str; 37] = [
    "own trail",
    "own cairn",
    "contact",
    "boiling",
    "hot",
    "hard frost",
    "frozen",
    "torrent",
    "flood",
    "low",
    "shallow",
    "glacier water",
    "dry",
    "running water",
    "too deep",
    "strong current",
    "rising",
    "water risen",
    "easier crossing",
    "ice holds",
    "near sea",
    "cliff",
    "snow",
    "trees",
    "sparse",
    "steep",
    "warm",
    "cold",
    "dunes",
    "flowering",
    "fog",
    "day",
    "dark",
    "lamp",
    "deep cave",
    "on a summit",
    "lake in sight",
];
const KINDS: [&str; 16] = [
    "path", "site", "mark", "cave", "place", "water", "bank", "coast", "rock", "ground", "stand",
    "plants", "shrub", "tree", "crystal", "fossil",
];
/// The kinds of facts that are of a place, not of the ground.
const OF_PLACES: [&str; 4] = ["site", "mark", "cave", "place"];

pub fn metres(a: At, b: At) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]) * 1000.0
}

/// The side of the compass where `b` lies, seen from `a` (km, south counted down).
pub fn side(a: At, b: At) -> &'static str {
    let turn = (b[0] - a[0]).atan2(a[1] - b[1]).to_degrees();
    POINTS[((turn / 45.0).round() as i64).rem_euclid(8) as usize]
}

/// What is true there, and the values the lines may give.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub is: BTreeSet<String>,
    pub slots: BTreeMap<&'static str, String>,
}

impl Facts {
    fn on(&mut self, f: &str, yes: bool) {
        if yes {
            self.is.insert(f.into());
        }
    }
    pub fn add(&mut self, f: &str) {
        self.is.insert(f.into());
    }
    fn of(&mut self, kind: &str, v: &str) {
        self.is.insert(format!("{kind}:{v}"));
    }
}

struct Line {
    id: String,
    text: String,
    clarity: u8,
    /// The skill it asks for: its name, from (or else below) which level.
    skill: Option<(String, bool, f64)>,
}

struct Link {
    kind: String,
    needs: Vec<(String, bool)>,
    clarity: Vec<u8>,
    sentences: usize,
    lines: Vec<Line>,
    of_place: bool,
}

/// A line as it is said.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub id: String,
    pub text: String,
}

/// When the first sight of a place that shows from afar is a discovery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirstSight {
    Always,
    /// With a canoe or a kayak on the rig: only then its signs show.
    Afloat,
}

/// A kind of place that can be looked at.
pub struct Kind {
    pub reach: f64,
    /// It shows by itself only this near, m; farther only an Observe finds it. None: it shows
    /// from afar.
    pub seen_from: Option<f64>,
    /// And an Observe finds it up to this far, m.
    pub observed_from: Option<f64>,
    /// How high it stands above the ground, m.
    pub height: f64,
    /// Of a kind that shows from afar: whether its first sight is a discovery, and whether only
    /// with a boat on the rig.
    pub told: Option<FirstSight>,
}

/// A place of the land index.
pub struct Place {
    pub kind: String,
    pub at: At,
    line: Vec<Vec<At>>,
    marks: Vec<(String, At)>,
    m: Value,
    why: String,
    /// It is found again by this, whatever the square it is read from.
    pub key: String,
    /// It does not show before it is found.
    pub hidden: bool,
}

impl Place {
    /// Where its sign stands: its point, or the ends of its line where it has a mark at each.
    pub fn signs(&self) -> impl Iterator<Item = At> {
        let ends = self.line.iter().flat_map(|l| [l.first(), l.last()]);
        std::iter::once(self.at).chain(ends.flatten().copied())
    }

    fn far(&self, p: At) -> f64 {
        let lines = self.line.iter().flat_map(|l| l.windows(2));
        lines.fold(metres(self.at, p), |d, w| d.min(to_line(p, w[0], w[1])))
    }
}

/// How far a point is from a stretch, m.
pub fn to_line(p: At, a: At, b: At) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-12);
    let t = t.clamp(0.0, 1.0);
    metres(p, [a[0] + t * dx, a[1] + t * dy])
}

/// The lines of the library with what each needs, and the numbers of Look, Observe and Analyse.
pub struct Library {
    rules: HashMap<String, f64>,
    links: Vec<Link>,
    pub kinds: HashMap<String, Kind>,
    /// The kind of each remains, by its row.
    sites: Vec<String>,
    /// What of each crystal and fossil catches the eye, by its ID.
    hints: HashMap<String, String>,
    /// IDs and names of the grounds, the plants, the stands and the shrubs, by their codes.
    names: [Vec<(String, String)>; 4],
}

fn text<'v>(v: &'v Value, k: &str) -> &'v str {
    v[k].as_str().unwrap_or("")
}

fn clarity(s: &str) -> Option<u8> {
    let i = CLARITIES.iter().position(|c| *c == s)?;
    Some(i as u8 + 1)
}

/// Whether a fact of the ground or of a place has this name.
fn known(f: &str, kinds: &HashMap<String, Kind>, names: &[Vec<(String, String)>; 4]) -> bool {
    match f.split_once(':') {
        None => FACTS.contains(&f),
        Some(("place", k)) => kinds.contains_key(k),
        Some((kind, v)) => {
            let table = ["ground", "plants", "stand", "shrub"];
            match table.iter().position(|t| *t == kind) {
                Some(t) => names[t].iter().any(|n| n.0 == v),
                None => KINDS.contains(&kind) && !v.is_empty(),
            }
        }
    }
}

impl Library {
    pub fn knows(&self, f: &str) -> bool {
        known(f, &self.kinds, &self.names)
    }

    pub fn load(root: &Path) -> Result<Library, String> {
        let named = |t: &str| -> Result<Vec<(String, String)>, String> {
            let row = |v: &Value| (text(v, "id").into(), text(v, "name").into());
            Ok(table(root, t)?.iter().map(row).collect())
        };
        let names = [
            named("world/ground_types.json")?,
            named("world/vegetation_types.json")?,
            named("world/forest_stands.json")?,
            named("world/shrub_stands.json")?,
        ];
        let kinds: HashMap<String, Kind> = (table(root, "look/look_places.json")?.iter())
            .map(|v| {
                let of = |k: &str| v[k].as_f64().ok_or_else(|| format!("look_places: no {k}"));
                let kind = Kind {
                    reach: of("reach")?,
                    seen_from: v["seen_from"].as_f64(),
                    observed_from: v["observed_from"].as_f64(),
                    height: v["height"].as_f64().unwrap_or(0.0),
                    told: match text(v, "first_sight") {
                        "" => None,
                        "told" => Some(FirstSight::Always),
                        "told with a boat" => Some(FirstSight::Afloat),
                        o => return Err(format!("look_places: first sight {o:?}")),
                    },
                };
                if kind.seen_from.is_some() != kind.observed_from.is_some()
                    || kind.seen_from.is_some() != (kind.height > 0.0)
                {
                    return Err(format!("look_places: {v}"));
                }
                Ok((text(v, "id").into(), kind))
            })
            .collect::<Result<_, String>>()?;
        let known = |f: &str| known(f, &kinds, &names);
        let rows = table(root, "text/look.json")?;
        let mut links = table(root, "look/look_links.json")?;
        links.sort_by_key(|v| -v["rank"].as_i64().unwrap_or(0));
        let links = (links.iter())
            .map(|v| {
                let bad = |what: &str| format!("look_links {}: {what}", text(v, "id"));
                let needs = (text(v, "needs").split(';').map(str::trim))
                    .filter(|f| !f.is_empty())
                    .map(|f| {
                        let name = f.trim_start_matches('!');
                        let yes = name == f;
                        (known(name).then(|| (name.to_string(), yes)))
                            .ok_or_else(|| bad(&format!("unknown fact {f:?}")))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let of = |r: &&Value| r["target"] == v["target"] && r["kind"] == v["kind"];
                let lines: Vec<Line> = rows.iter().filter(of).map(line).collect();
                if lines.is_empty() {
                    return Err(bad("no line of look.csv has its target"));
                }
                Ok(Link {
                    kind: text(v, "kind").into(),
                    of_place: (needs.iter()).any(|(f, yes)| {
                        *yes && f
                            .split_once(':')
                            .is_some_and(|(k, _)| OF_PLACES.contains(&k))
                    }),
                    needs,
                    clarity: text(v, "clarity")
                        .split(';')
                        .filter_map(|c| clarity(c.trim()))
                        .collect(),
                    sentences: v["sentences"].as_u64().map_or(usize::MAX, |n| n as usize),
                    lines,
                })
            })
            .collect::<Result<_, String>>()?;
        let rules = (table(root, "look/look_rules.json")?.iter())
            .map(|v| {
                let x = v["value"].as_f64().ok_or("look_rules: no value")?;
                Ok((text(v, "id").into(), x))
            })
            .collect::<Result<_, String>>()?;
        let sites = (table(root, "text/remains.json")?.iter())
            .map(|v| text(v, "kind").into())
            .collect();
        let hints = (table(root, "look/look_finds.json")?.iter())
            .map(|v| (text(v, "id").into(), text(v, "shows_as").into()))
            .collect();
        Ok(Library {
            rules,
            links,
            kinds,
            sites,
            hints,
            names,
        })
    }

    pub fn rule(&self, id: &str) -> f64 {
        *(self.rules.get(id)).unwrap_or_else(|| panic!("look_rules.csv has no {id}"))
    }

    /// The lines that fit, the most telling first, one for each target. `at`: how clearly the
    /// thing shows (Analyse gives exact results: 3).
    pub fn told(
        &self,
        kind: &str,
        f: &Facts,
        at: u8,
        of_place: bool,
        skill: &dyn Fn(&str) -> f64,
    ) -> Vec<Told> {
        let fits = |l: &&Link| {
            l.kind == kind
                && (l.of_place || !of_place)
                && l.needs.iter().all(|(n, yes)| f.is.contains(n) == *yes)
        };
        (self.links.iter().filter(fits))
            .filter_map(|link| {
                let able = |l: &&Line| {
                    let own = l.skill.as_ref();
                    l.clarity <= at
                        && (link.clarity.is_empty() || link.clarity.contains(&l.clarity))
                        && own.is_none_or(|(s, from, v)| (skill(s) >= *v) == *from)
                };
                let best = link.lines.iter().filter(able).max_by_key(|l| l.clarity)?;
                let mut text = first(&best.text, link.sentences);
                for (slot, v) in &f.slots {
                    text = text.replace(&format!("{{{slot}}}"), v);
                }
                // (a value that is missing: the line cannot be true)
                (!text.contains('{')).then(|| Told {
                    id: best.id.clone(),
                    text,
                })
            })
            .collect()
    }

    /// The plain name of the ground, from the tables, where no line fits.
    fn plain(&self, cv: &Cover, k: usize, snow: bool) -> Option<Told> {
        let (g, v) = (usize::from(cv.g[k]), usize::from(cv.v[k]));
        let of = |t: usize, c: usize| self.names[t].get(c).filter(|n| n.0 != "none");
        let n = if snow && !wooded(cv.v[k]) {
            self.names[0].iter().find(|n| n.0 == "snow")
        } else {
            let stand = cv.stand.as_ref().map_or(0, |s| usize::from(s[k]));
            let stand = of(2, stand).filter(|_| wooded(cv.v[k]));
            stand.or(of(1, v)).or(of(0, g))
        }?;
        let mut c = n.1.chars();
        let text = format!("{}{}.", c.next()?.to_uppercase(), c.as_str());
        let id = n.0.clone();
        Some(Told { id, text })
    }
}

fn line(v: &Value) -> Line {
    let skill = text(v, "skill").rsplit_once(' ').and_then(|(name, n)| {
        let from = !n.starts_with('<');
        let v = n.trim_matches(['<', '+']).parse().ok()?;
        Some((name.to_string(), from, v))
    });
    Line {
        id: text(v, "id").into(),
        text: text(v, "text").into(),
        // (Any: whatever the light; Exact: Analyse)
        clarity: clarity(text(v, "clarity")).unwrap_or(1),
        skill,
    }
}

/// The first sentences of a text.
fn first(text: &str, n: usize) -> String {
    let ends = text.match_indices(['.', '!', '?']).map(|(i, _)| i + 1);
    let mut ends = ends.filter(|&i| i == text.len() || text[i..].starts_with(' '));
    match ends.nth(n.saturating_sub(1)) {
        Some(end) if n < text.len() => text[..end].into(),
        _ => text.into(),
    }
}

/// The places of a square that can be looked at.
pub fn places(all: &[Value], lib: &Library) -> Vec<Place> {
    let at = |v: &Value| Some([v[0].as_f64()?, v[1].as_f64()?]);
    let place = |p: &Value| {
        let kind = text(p, "kind");
        let own = lib.kinds.get(kind)?;
        if p["m"]["underground"].as_f64() == Some(1.0) {
            return None;
        }
        let (x, y) = (p["x"].as_f64()?, p["y"].as_f64()?);
        let line = (p["line"].as_array().into_iter().flatten())
            .map(|l| l.as_array().into_iter().flatten().filter_map(at).collect())
            .collect();
        let marks = (p["marks"].as_array().into_iter().flatten())
            .filter_map(|m| Some((m[0].as_str()?.to_string(), [m[1].as_f64()?, m[2].as_f64()?])))
            .collect();
        Some(Place {
            kind: kind.into(),
            at: [x, y],
            key: format!("{kind} {x:.3} {y:.3}"),
            // (what shows by itself needs no finding, nor a spring the map already draws)
            hidden: own.seen_from.is_some() && p["m"]["on_map"].as_f64() != Some(1.0),
            line,
            marks,
            m: p["m"].clone(),
            why: text(p, "why").into(),
        })
    };
    all.iter().filter_map(place).collect()
}

/// A stream at an hour: how it is crossed, its flow against the mean of the year, the share of a
/// glacier in it.
struct Water {
    ford: Ford,
    flow: f64,
    steep: bool,
    glacier: bool,
    seasonal: bool,
}

/// Cells of the square within `r` cells of one.
pub(crate) fn around(cv: &Cover, k: usize, r: usize) -> impl Iterator<Item = usize> {
    let n = cv.n;
    let (i, j) = (k % n, k / n);
    (j.saturating_sub(r)..=(j + r).min(n - 1))
        .flat_map(move |y| (i.saturating_sub(r)..=(i + r).min(n - 1)).map(move |x| y * n + x))
}

fn lake(w: u8) -> bool {
    matches!(w, LAKE | OXBOW | POND)
}

impl Land {
    fn stream(&self, st: &State, k: usize, hour: f64) -> Result<Option<Water>, String> {
        let Some(reach) = &self.reaches[k] else {
            return Ok(None);
        };
        let w = self.sky.weather(&st.weather)?;
        let air = self.sky.air(&self.climate, self.warm[k], st.day);
        let flow = Flow {
            season: self.flow(st.day, w)?,
            glacier: crate::ford::glacier_flow(&self.walk, hour, air),
        };
        Ok(Some(Water {
            ford: ford(&self.walk, reach, flow),
            flow: flow.season * if reach.glacier { flow.glacier } else { 1.0 },
            steep: reach.slope >= self.walk.get("torrent_slope"),
            glacier: reach.glacier,
            seasonal: reach.seasonal,
        }))
    }

    /// What is true at a point of the ground (km from the world's corner) and of the places there
    /// that `shows` lets through. `now`: also what is of the moment (snow, ice, flow), which only
    /// the eye tells.
    pub fn facts(
        &self,
        st: &State,
        p: At,
        now: bool,
        shows: &dyn Fn(&Place) -> bool,
    ) -> Result<Facts, String> {
        let (cv, lib, k) = (&self.cv, &self.library, self.cell(p[0], p[1])?);
        let mut f = Facts::default();
        let r = |id: &str| lib.rule(id);
        let (snow, ice) = if now {
            self.white(k, st.day)?
        } else {
            (0.0, 0)
        };
        let ice = f64::from(ice);
        let hard = ice >= self.sky.rule("river_ice");
        f.on("hard frost", hard);
        f.on("ice holds", ice >= self.sky.rule("ice_walk"));
        f.slots.insert("cm", ice.round().to_string());
        for q in self.places.iter().filter(|q| shows(q)) {
            if q.far(p) <= lib.kinds[&q.kind].reach {
                self.of_place(&mut f, q, p);
            }
        }
        match cv.w[k] {
            w if is_stream(w) => {
                let kind = match w {
                    STREAM => "stream",
                    RIVER => "river",
                    SEASONAL => "seasonal",
                    _ => "",
                };
                f.of("water", kind);
                for q in around(cv, k, 2).filter(|&q| cv.w[q] == 0) {
                    f.of("bank", &lib.names[0][usize::from(cv.g[q])].0);
                }
                if now && let Some(w) = self.stream(st, k, st.hour)? {
                    self.of_stream(&mut f, st, k, &w, hard)?;
                }
            }
            SEA => {
                f.of("water", "sea");
                f.on("coast:reef", cv.co.as_ref().is_some_and(|c| c[k] == REEF));
            }
            w if lake(w) => {
                f.of("water", if w == POND { "pond" } else { "lake" });
                f.on("frozen", ice >= r("frozen_lake"));
                self.of_shore(&mut f, k);
            }
            _ => self.of_ground(&mut f, st, k, snow),
        }
        Ok(f)
    }

    fn of_place(&self, f: &mut Facts, q: &Place, p: At) {
        let lib = &self.library;
        f.of("place", &q.kind);
        let m = |k: &str| q.m[k].as_f64().unwrap_or(0.0);
        match q.kind.as_str() {
            "cave" => {
                f.of("cave", q.why.split(':').next().unwrap_or(""));
                f.on("deep cave", m("depth") >= lib.rule("deep_cave"));
            }
            "remains" => {
                let row = (m("row") as usize).checked_sub(1);
                if let Some(s) = row.and_then(|i| lib.sites.get(i)) {
                    f.of("site", s);
                }
            }
            "geothermal" => {
                let near = |a: &&(String, At), b: &&(String, At)| {
                    metres(a.1, p).total_cmp(&metres(b.1, p))
                };
                if let Some(mark) = q.marks.iter().min_by(near) {
                    f.of("mark", &mark.0);
                }
                let warm = m("temp");
                f.on("hot", warm > lib.rule("bath_most"));
                f.on("boiling", warm >= lib.rule("boiling"));
                f.slots.insert("degrees", warm.round().to_string());
            }
            "crystal" | "fossil" => {
                let id = q.why.split(' ').next().unwrap_or("");
                if let Some(h) = lib.hints.get(id) {
                    f.of(&q.kind, h);
                }
            }
            _ => {}
        }
    }

    fn of_stream(
        &self,
        f: &mut Facts,
        st: &State,
        k: usize,
        w: &Water,
        hard: bool,
    ) -> Result<(), String> {
        let r = |id: &str| self.library.rule(id);
        let c = &w.ford;
        let blocked = c.state == Crossing::Blocked;
        let dry = w.seasonal && w.flow <= self.walk.get("seasonal_dry");
        // (as for the walk: every stream freezes once lake ice nearby is thick enough)
        f.on("frozen", hard && !dry);
        f.on("dry", dry);
        if hard || dry {
            return Ok(());
        }
        f.add("running water");
        f.on("torrent", w.steep && blocked);
        f.on("flood", w.flow >= r("flood_flow"));
        f.on("low", w.flow <= r("low_flow"));
        f.on("shallow", !blocked && c.difficulty <= r("easy_ford"));
        f.on("glacier water", w.glacier);
        f.on("too deep", c.depth >= self.walk.get("wade_deep"));
        f.on("strong current", c.current >= r("strong_current"));
        f.slots.insert("cm", format!("{:.0}", c.depth * 100.0));
        let hour = (st.hour - 1.0).max(0.0);
        if let Some(before) = self.stream(st, k, hour)? {
            let more = c.depth - before.ford.depth;
            if st.hour >= 1.0 && more >= r("rising") {
                f.add("rising");
            }
        }
        Ok(())
    }

    /// The shore of the lake a cell is of.
    fn of_shore(&self, f: &mut Facts, k: usize) {
        let (cv, names) = (&self.cv, &self.library.names);
        let (mut open, mut seen) = (vec![k], BTreeSet::from([k]));
        while let Some(q) = open.pop() {
            for a in around(cv, q, 1) {
                if lake(cv.w[a]) {
                    if seen.len() < SHORE && seen.insert(a) {
                        open.push(a);
                    }
                    continue;
                }
                f.on(
                    "bank:polygons",
                    names[0][usize::from(cv.g[a])].0 == "polygons",
                );
                f.on("bank:reeds", names[1][usize::from(cv.v[a])].0 == "reeds");
                f.on(
                    "glacier water",
                    self.reaches[a].as_ref().is_some_and(|r| r.glacier),
                );
            }
        }
    }

    fn of_ground(&self, f: &mut Facts, st: &State, k: usize, snow: f64) {
        let (cv, lib) = (&self.cv, &self.library);
        let r = |id: &str| lib.rule(id);
        let [ground, plants, stands, shrubs] = &lib.names;
        let mut named = |kind: &str, t: &[(String, String)], c: u8| {
            if let Some(n) = t.get(usize::from(c)) {
                f.of(kind, &n.0);
            }
        };
        let of = |v: &Option<Vec<u8>>| v.as_ref().map_or(0, |v| v[k]);
        named("ground", ground, cv.g[k]);
        named("plants", plants, cv.v[k]);
        named("stand", stands, of(&cv.stand));
        named("shrub", shrubs, of(&cv.shrub));
        if let Some(t) = TREES.get(usize::from(cv.f[k])) {
            f.of("tree", t);
        }
        f.of("rock", ROCKS[usize::from(cv.r[k]).min(4)]);
        let slope = crate::testmap::slope(cv, k);
        let share = self.walk.get("cliff_share") * 255.0;
        f.on("cliff", f64::from(self.cliffs[k]) >= share);
        f.on("near sea", around(cv, k, 3).any(|q| cv.w[q] == SEA));
        f.on("snow", snow >= r("snow_lies"));
        f.on("trees", wooded(cv.v[k]));
        f.on("sparse", f64::from(cv.vd[k]) / 255.0 <= r("sparse"));
        f.on("steep", slope >= r("steep"));
        f.on("warm", self.warm[k] >= r("warm"));
        f.on("cold", self.warm[k] <= r("cold"));
        f.on("dunes", of(&cv.du) > 0);
        let flowers = r("flowers_from")..=r("flowers_to");
        f.on("flowering", flowers.contains(&st.day));
    }

    /// Whether the nearest river (cell `k`) is higher than this morning, and whether it seems
    /// easier to cross further up or down; for an Observe from its bank.
    pub fn river_told(&self, f: &mut Facts, st: &State, k: usize) -> Result<(), String> {
        let r = |id: &str| self.library.rule(id);
        let Some(here) = self.stream(st, k, st.hour)? else {
            return Ok(());
        };
        if st.hour > r("morning")
            && let Some(then) = self.stream(st, k, r("morning"))?
        {
            f.on(
                "water risen",
                here.ford.depth - then.ford.depth >= r("risen"),
            );
        }
        let cv = &self.cv;
        let at = |q: usize| [(q % cv.n) as f64 + 0.5, (q / cv.n) as f64 + 0.5].map(|v| v * CELL);
        let [x, y] = at(k);
        let far = |p: &[f64; 4]| (p[0] * 1000.0 - x).hypot(p[1] * 1000.0 - y);
        let nearest = (cv.rivers.iter())
            .filter_map(|l| {
                let i = (0..l.len()).min_by(|&a, &b| far(&l[a]).total_cmp(&far(&l[b])))?;
                Some((l, i))
            })
            .min_by(|a, b| far(&a.0[a.1]).total_cmp(&far(&b.0[b.1])));
        let Some((l, i)) = nearest.filter(|(l, i)| far(&l[*i]) <= 3.0 * CELL) else {
            return Ok(());
        };
        // (0 easy, 1 at the limit, more: nobody crosses)
        let hard = |c: &Ford| c.difficulty + f64::from(u8::from(c.state == Crossing::Blocked));
        // the easiest crossing that is wider and slower, one way along the river
        let easiest = |way: &mut dyn Iterator<Item = &[f64; 4]>| -> Result<f64, String> {
            let (mut gone, mut last, mut best) = (0.0, l[i], f64::MAX);
            for p in way {
                gone += (p[0] - last[0]).hypot(p[1] - last[1]) * 1000.0;
                last = *p;
                if gone > r("hint_far") {
                    break;
                }
                let q = crate::testmap::cell_of(cv, cv.x0 + p[0], cv.y0 + p[1]);
                let Some(q) = q else { break };
                if let Some(w) = self.stream(st, q, st.hour)?
                    && w.ford.width > here.ford.width
                    && w.ford.current < here.ford.current
                {
                    best = best.min(hard(&w.ford));
                }
            }
            Ok(best)
        };
        let up = easiest(&mut l[..i].iter().rev())?;
        let down = easiest(&mut l[i + 1..].iter())?;
        if up.min(down) <= hard(&here.ford) - r("hint_better") {
            f.add("easier crossing");
            let way = if up <= down { "upstream" } else { "downstream" };
            f.slots.insert("stream", way.into());
        }
        Ok(())
    }

    /// The river nearest to a point, up to `river_near` away, that `sees` lets through.
    pub fn river_by(&self, p: At, sees: &dyn Fn(usize) -> bool) -> Option<usize> {
        let (cv, near) = (&self.cv, self.library.rule("river_near"));
        let k = self.cell(p[0], p[1]).ok()?;
        let far = |q: usize| {
            ((q % cv.n) as f64 - (k % cv.n) as f64).hypot((q / cv.n) as f64 - (k / cv.n) as f64)
        };
        around(cv, k, (near / CELL) as usize)
            .filter(|&q| self.reaches[q].is_some() && far(q) * CELL <= near && sees(q))
            .min_by(|&a, &b| far(a).total_cmp(&far(b)))
    }

    pub fn on_summit(&self, p: At) -> bool {
        let reach = self.library.kinds["summit"].reach;
        (self.places.iter()).any(|q| q.kind == "summit" && metres(q.at, p) <= reach)
    }

    /// Whether a lake shows well below a point.
    pub fn lake_below(&self, p: At, sees: &dyn Fn(usize) -> bool) -> bool {
        const BELOW: f32 = 0.1;
        let cv = &self.cv;
        let h = self.cell(p[0], p[1]).map_or(f32::MIN, |k| cv.e[k]);
        (0..cv.n * cv.n).any(|k| lake(cv.w[k]) && cv.e[k] < h - BELOW && sees(k))
    }

    /// The middle of a cell, km from the world's corner.
    pub fn middle(&self, k: usize) -> At {
        let n = self.cv.n;
        let c = |i: usize| (i as f64 + 0.5) / PER_KM as f64;
        [self.cv.x0 + c(k % n), self.cv.y0 + c(k / n)]
    }

    /// The plain name of the ground at a point, for want of a line.
    pub fn plain(&self, k: usize, snow: bool) -> Option<Told> {
        self.library.plain(&self.cv, k, snow)
    }

    /// Whether it is day, or too dark, or foggy, to see far.
    pub fn blind(&self, f: &mut Facts, st: &State, light: f64, lamp: bool) -> Result<(), String> {
        let w = self.sky.weather(&st.weather)?;
        f.on("fog", w.id == "fog");
        let sun = self.sky.sun(self.climate.lat, st.day, st.hour);
        f.on("day", sun.height >= 0.0);
        f.on("dark", self.sky.sight(light).id == "dark");
        f.on("lamp", lamp);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> Library {
        Library::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).unwrap()
    }

    fn facts(all: &[&str]) -> Facts {
        let is = all.iter().map(|f| f.to_string()).collect();
        Facts {
            is,
            ..Facts::default()
        }
    }

    #[test]
    fn the_line_follows_the_clarity_and_the_skill() {
        let lib = library();
        let say = |f: &[&str], at: u8, skill: f64| {
            let t = lib.told("Look", &facts(f), at, false, &|_| skill);
            t.first().map(|t| t.id.clone()).unwrap_or_default()
        };
        assert_eq!(say(&["ground:scree"], 1, 0.0), "LK-0001");
        assert_eq!(say(&["ground:scree"], 2, 0.0), "LK-0104");
        assert_eq!(say(&["ground:scree"], 3, 0.0), "LK-0002");
        assert_eq!(say(&["ground:boulders"], 3, 0.0), "LK-0107");
        assert_eq!(say(&["ground:boulders"], 3, 20.0), "LK-0106");
        // a river that no line can describe better keeps its own, never the ground's
        assert_eq!(say(&["water:river"], 3, 0.0), "LK-0006");
    }

    #[test]
    fn what_catches_the_eye_picks_the_line() {
        let lib = library();
        let say = |f: &[&str]| {
            let mut f = facts(f);
            f.slots.insert("DIR", "north".into());
            let t = lib.told("Observe", &f, 3, true, &|_| 0.0);
            t.first().map(|t| t.id.clone()).unwrap_or_default()
        };
        assert_eq!(say(&["place:crystal", "day"]), "LK-0325");
        assert_eq!(say(&["place:crystal", "crystal:vein", "day"]), "LK-0326");
        assert_eq!(say(&["place:crystal"]), "", "only by day");
        assert_eq!(say(&["place:fossil", "fossil:bone", "day"]), "LK-0327");
        assert_eq!(say(&["place:fossil", "fossil:shell", "day"]), "LK-0328");
        assert_eq!(say(&["place:fossil", "fossil:leaf", "day"]), "LK-0329");
        // every fossil has its line, from afar and by contact
        let at_hand = |f: &[&str]| {
            let all = lib.told("Look", &facts(f), 3, true, &|_| 0.0);
            all.first().map(|t| t.id.clone()).unwrap_or_default()
        };
        for (id, hint) in &lib.hints {
            let (place, kind) = match &id[..2] {
                "CR" => ("place:crystal", format!("crystal:{hint}")),
                _ => ("place:fossil", format!("fossil:{hint}")),
            };
            assert_ne!(say(&[place, &kind, "day"]), "", "{id}");
            assert_ne!(at_hand(&[place, &kind, "contact"]), "", "{id}");
            assert_eq!(at_hand(&[place, &kind]), "", "{id} is not at hand");
        }
        assert_eq!(
            (lib.hints["FS-005"].as_str(), lib.hints["CR-003"].as_str()),
            ("bone", "vein")
        );
    }

    #[test]
    fn a_line_without_its_value_stays_silent() {
        let lib = library();
        let mut f = facts(&["running water"]);
        let say = |f: &Facts| lib.told("Analyse", f, 3, false, &|_| 0.0);
        assert!(say(&f).is_empty());
        f.slots.insert("cm", "35".into());
        assert_eq!(say(&f)[0].text, "Depth about 35 cm at the centre.");
        f.add("strong current");
        let all = "Depth about 35 cm at the centre. The current is strong.";
        assert_eq!(say(&f)[0].text, all);
    }

    #[test]
    fn sides_and_sentences() {
        let o = [10.0, 10.0];
        assert_eq!(side(o, [10.0, 9.0]), "north");
        assert_eq!(side(o, [11.0, 11.0]), "south-east");
        assert_eq!(side(o, [9.0, 10.1]), "west");
        assert_eq!(first("One. Two. Three.", 1), "One.");
        assert_eq!(first("One. Two.", 5), "One. Two.");
        assert!((to_line([1.0, 0.1], [0.0, 0.0], [2.0, 0.0]) - 100.0).abs() < 1e-9);
    }
}
