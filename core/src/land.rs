//! The ground of a square with all that a day on it needs, read once: the cells, the rivers, the
//! tables. It answers what the game asks of it (`game.rs`): the way to a point at a moment, the
//! wear a trip leaves, the light of a day, what shows from a place.

use crate::atlas::Far;
use crate::cairn::{self, Cairn};
use crate::drift::{Astray, Scene, Slide, Stones};
use crate::ford::{Flow, Reach, ford, glacier_flow, reaches};
use crate::look::{Library, Place, places};
use crate::mapdraw::Cover;
use crate::paths::{Paths, Why};
use crate::see;
use crate::sky::{self, Climate, Ranges, Sky, Weather};
use crate::streams::Streams;
use crate::testmap::{self, PER_KM, State, cell_of, wooded};
use crate::voice::Voices;
use crate::walk::{Ask, Now, Rules, Way, gullies, way};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub struct Land {
    /// Where `testmap::year` wrote its files.
    pub year_dir: PathBuf,
    pub cv: Cover,
    pub sky: Sky,
    pub walk: Rules,
    /// The state of the start.
    pub start: State,
    pub tall: Vec<f64>,
    pub(crate) climate: Climate,
    drift: crate::drift::Rules,
    /// Height (m) and dimming (a metre) of what stands on each cell.
    screens: (Vec<f64>, Vec<f64>),
    /// What can be known from afar: the summits, and the sea's cells.
    marks: Vec<[f64; 2]>,
    /// How much farther each cell seems (`see::Seen`).
    pub stretch: Vec<u8>,
    /// Mean yearly temperature of each cell, °C.
    pub(crate) warm: Vec<f64>,
    pub(crate) cliffs: Vec<u8>,
    /// Where in each cell (`crag::crags`): what stops the walk.
    crags: Vec<u32>,
    gully: Vec<bool>,
    /// The cells of the world's border (`BORDER_KM`), empty when the square has none.
    edge: Vec<bool>,
    /// The natural bridges laid over the ground (`walk::bridges`).
    deck: Vec<usize>,
    /// The square is a part of a world whose next grounds can be made: it follows the explorer.
    pub roams: bool,
    pub(crate) reaches: Vec<Option<Reach>>,
    /// The streams as the map draws them.
    streams: Arc<Streams>,
    /// The flow of the rivers each day, against the mean of the year.
    flow: Vec<f32>,
    /// What Look, Observe and Analyse may say, and the places there are to see.
    pub library: Library,
    /// The passing thoughts and the statuses.
    pub voices: Voices,
    pub(crate) places: Vec<Place>,
    /// The animal trails, by what finds each again: points every `TRAIL_STEP` metres.
    pub(crate) trails: Vec<(String, Vec<[f64; 2]>)>,
    /// The limits of what the player writes on the map.
    pub(crate) notes: HashMap<String, f64>,
    /// The hash of its files.
    files: u64,
}

/// A question about the way, and when it is asked.
#[derive(Clone)]
pub struct Question<'q> {
    pub ask: Ask,
    pub day: f64,
    pub hour: f64,
    pub weather: &'q str,
    pub lamp: bool,
    pub paths: &'q Paths,
    /// The explorer's cairns, and the stretches of animal trails they can walk like paths (km from
    /// the world's corner).
    pub cairns: &'q [Cairn],
    pub trails: Vec<Vec<[f64; 2]>>,
}

/// The light of an hour where the explorer stands.
/// How the explorer looks: how much farther than the tables the details show, and how much farther
/// than usual one sees in bad weather.
#[derive(Clone, Copy)]
struct Eye {
    details: f64,
    weather: f64,
}

pub struct Light {
    pub sun: sky::Body,
    pub moon: f64,
    pub light: f64,
    pub ranges: Ranges,
    pub name: String,
    pub shade: bool,
}

fn read(dir: &Path, f: &str) -> Result<Vec<u8>, String> {
    std::fs::read(dir.join(f)).map_err(|e| format!("{f}: {e}"))
}

impl Land {
    pub fn load(root: &Path, dir: &Path, year_dir: &Path) -> Result<Land, String> {
        let (mut cv, sky, start) = (
            Cover::read(dir, None)?,
            Sky::load(root)?,
            testmap::state(dir)?,
        );
        let warm_sea = testmap::world_warmth(&start.code)?;
        let tall = see::tree_heights(root, &cv, &sky, warm_sea)?;
        let index = testmap::places(dir)?;
        let library = Library::load(root)?;
        let mut marks: Vec<[f64; 2]> = (index.iter())
            .filter(|p| p["kind"] == "summit")
            .filter_map(|p| Some([p["x"].as_f64()? - cv.x0, p["y"].as_f64()? - cv.y0]))
            .map(|p| p.map(|v| v * PER_KM as f64))
            .filter(|p| p.iter().all(|v| (0.0..cv.n as f64).contains(v)))
            .collect();
        marks.extend(crate::drift::sea(&cv));
        let walk = Rules::load(root)?;
        let flow = read(year_dir, "flow.f32")?;
        let mut crags: Vec<u32> = (read(year_dir, "crags.u32")?.as_chunks::<4>().0.iter())
            .map(|b| u32::from_le_bytes(*b))
            .collect();
        let crossed: Vec<_> = (index.iter())
            .filter(|p| p["kind"] == "natural bridge" && p["m"]["crossable"] == 1.0)
            .filter_map(|p| {
                let line = p["line"][0].as_array()?;
                let end = |q: &serde_json::Value| Some([q[0].as_f64()?, q[1].as_f64()?]);
                let top = p["z"].as_f64()? + p["m"]["height_m"].as_f64()?;
                Some(([end(line.first()?)?, end(line.last()?)?], top))
            })
            .collect();
        let deck = crate::walk::bridges(&mut cv, &mut crags, &crossed);
        let cliffs = crate::crag::shares(&crags);
        Ok(Land {
            climate: sky.climate(&start.code)?,
            drift: crate::drift::Rules::load(root)?,
            screens: see::screens(root, &cv, &tall)?,
            stretch: see::stretch(cv.n, (cv.x0.round() as usize, cv.y0.round() as usize)),
            edge: border(&start),
            roams: dir.join(testmap::WIDE).exists(),
            warm: testmap::warmth(&cv)?,
            cliffs,
            crags,
            deck,
            reaches: reaches(&cv, &walk),
            streams: Arc::new(Streams::drawn(&cv)),
            gully: gullies(&cv, &walk),
            flow: (flow.as_chunks::<4>().0.iter())
                .map(|b| f32::from_le_bytes(*b))
                .collect(),
            places: places(&index, &library),
            trails: trails(&index),
            notes: numbers(root, "map/note_rules.json")?,
            voices: Voices::load(root, &sky, &library)?,
            library,
            files: testmap::hash_files(dir)?,
            year_dir: year_dir.into(),
            walk,
            marks,
            tall,
            cv,
            sky,
            start,
        })
    }

    /// The hash of the world in a state.
    pub fn hash(&self, st: &State) -> Result<String, String> {
        testmap::hash_state(self.files, st)
    }

    /// Whether a state is one of this ground.
    pub fn check(&self, st: &State) -> Result<(), String> {
        testmap::check_state(&self.start, &self.sky, st)
    }

    /// The cell of a point, km from the world's corner.
    pub fn cell(&self, x: f64, y: f64) -> Result<usize, String> {
        cell_of(&self.cv, x, y).ok_or_else(|| "the explorer is outside the test map".into())
    }

    /// Whether two points of the square lie on one cell or on cells that touch, by a side or a
    /// corner.
    pub fn touch(&self, a: [f64; 2], b: [f64; 2]) -> bool {
        let n = self.cv.n;
        match (self.cell(a[0], a[1]), self.cell(b[0], b[1])) {
            (Ok(a), Ok(b)) => (a % n).abs_diff(b % n) <= 1 && (a / n).abs_diff(b / n) <= 1,
            _ => false,
        }
    }

    /// A point (km from the world's corner) in cells from the corner of the square.
    fn in_cells(&self, p: [f64; 2]) -> [f64; 2] {
        [
            (p[0] - self.cv.x0) * PER_KM as f64,
            (p[1] - self.cv.y0) * PER_KM as f64,
        ]
    }

    /// Whether there are loose stones for a cairn within reach of a point on a day, and whether
    /// only the snow keeps them from being gathered.
    pub fn stones(&self, x: f64, y: f64, day: f64) -> Result<(bool, bool), String> {
        let (cv, r) = (&self.cv, &self.walk);
        let (near, most) = (r.get("cairn_ground"), r.get("cairn_snow"));
        let k = self.cell(x, y)?;
        let reach = (near / crate::walk::CELL).ceil() as usize;
        let at = self.in_cells([x, y]);
        let within = |q: usize| {
            let c = [(q % cv.n) as f64 + 0.5, (q / cv.n) as f64 + 0.5];
            (c[0] - at[0]).hypot(c[1] - at[1]) * crate::walk::CELL <= near
        };
        let mut stony = crate::look::around(cv, k, reach)
            .filter(|&q| within(q) && cv.w[q] == 0 && r.cairns.stony(cv.g[q]))
            .peekable();
        let any = stony.peek().is_some();
        let snow = self.snow_day(day)?;
        let free = stony.any(|q| snow(q) <= most);
        Ok((free, any && !free))
    }

    /// A field of 40 m cells of a day, read for each 20 m cell.
    fn field(&self, f: &str, day: f64, of: &dyn Fn(u8) -> f64) -> Result<Vec<f32>, String> {
        let n = self.cv.n;
        let b = of_day(&self.year_dir, f, day, n / 2)?;
        Ok((0..n * n)
            .map(|k| of(b[(k / n / 2) * (n / 2) + (k % n) / 2]) as f32)
            .collect())
    }

    /// The flow of the rivers on a day in this weather, against the mean of the year.
    pub(crate) fn flow(&self, day: f64, w: &Weather) -> Result<f64, String> {
        let v = self.flow.get(day_index(day)).ok_or("flow.f32: too short")?;
        Ok(f64::from(*v) * w.flow)
    }

    /// What the walk meets at the moment of a question: the snow, the ice, the rivers, the light.
    fn moment(&self, q: &Question) -> Result<Now, String> {
        let (sky, r, c) = (&self.sky, &self.walk, &self.climate);
        let w = sky.weather(q.weather)?;
        let snow = self.field("snow.u8", q.day, &sky::snow_cm)?;
        let ice = self.field("ice.u8", q.day, &f64::from)?;
        let season = self.flow(q.day, w)?;
        let fords = (self.reaches.iter().zip(&self.warm))
            .map(|(v, warm)| {
                let v = v.as_ref()?;
                let glacier = glacier_flow(r, q.hour, sky.air(c, *warm, q.day));
                Some(ford(r, v, Flow { season, glacier }))
            })
            .collect();
        let at = cell_of(&self.cv, q.ask.at[0], q.ask.at[1]);
        let here = at.map_or(0.0, |k| f64::from(snow[k]));
        let pace = (0..=STEPS)
            .map(|i| {
                let hour = i as f64 * 24.0 / STEPS as f64;
                let (sun, moon) = (sky.sun(c.lat, q.day, hour), sky.moon(c.lat, q.day, hour));
                // (as for sight: the shade of the woods counts at night only)
                [false, true].map(|wood| {
                    let l = sky.light(sun, moon, w, false, wood && sun.height < -6.0, here);
                    r.night(l, sky.rule("star_light"), q.lamp)
                })
            })
            .collect();
        let mut paths = q.paths.trod(&r.paths, &self.cv, q.day);
        let trails: Vec<Vec<[f64; 2]>> = (q.trails.iter())
            .map(|l| l.iter().map(|&p| self.in_cells(p)).collect())
            .collect();
        let most = |k: usize| r.paths.most(self.cv.g[k]);
        paths.lay(self.cv.n, &trails, &most);
        Ok(Now {
            crags: self.crags.clone(),
            snow,
            ice,
            fords,
            pace,
            hour: q.hour,
            ice_walk: sky.rule("ice_walk"),
            river_ice: sky.rule("river_ice"),
            paths,
            gully: self.gully.clone(),
            edge: self.edge.clone(),
            deck: self.deck.clone(),
            streams: self.streams.clone(),
        })
    }

    /// The way through the points asked for (`walk::way`), over the ground known (none: all).
    pub fn way(&self, q: &Question, known: Option<&[u8]>) -> Result<Way, String> {
        way(&self.cv, &self.moment(q)?, &self.walk, known, &q.ask)
    }

    /// The way of a walk under way, where the explorer may slide off their line (`drift`).
    pub fn astray(
        &self,
        q: &Question,
        a: &Astray,
        known: Option<&[u8]>,
    ) -> Result<(Way, Slide), String> {
        let now = self.moment(q)?;
        let wears = self.walk.get("cairn_wears");
        let cairns: Vec<Stones> = (q.cairns.iter())
            .filter(|c| c.state(q.day, wears) != cairn::State::Fallen)
            .filter(|c| self.cell(c.x, c.y).is_ok())
            .filter_map(|c| {
                Some(Stones {
                    at: self.in_cells([c.x, c.y]),
                    kind: self.walk.cairns.kind(&c.kind)?,
                })
            })
            .collect();
        let scene = Scene {
            cv: &self.cv,
            sky: &self.sky,
            climate: self.climate,
            weather: self.sky.weather(q.weather)?,
            day: q.day,
            snow: &now.snow,
            paths: &now.paths,
            screens: &self.screens,
            marks: &self.marks,
            cairns: &cairns,
        };
        let find = |ask: &Ask| way(&self.cv, &now, &self.walk, known, ask);
        crate::drift::astray(&scene, &self.walk, &self.drift, a, &q.ask, q.hour, find)
    }

    /// The wear that a trip (km from the world's corner) leaves on the paths, or why it leaves
    /// none.
    pub fn wear(
        &self,
        paths: &mut Paths,
        line: &[[f64; 2]],
        day: f64,
    ) -> Result<Option<Why>, String> {
        let cv = &self.cv;
        let share = self.walk.get("cliff_share") * 255.0;
        let snow = self.field("snow.u8", day, &sky::snow_cm)?;
        let shut =
            |k: usize| f64::from(self.cliffs[k]) >= share || matches!(cv.w[k], 3 | 4 | 6 | 7);
        let line: Vec<[f64; 2]> = line.iter().map(|&p| self.in_cells(p)).collect();
        if (line.iter().flatten()).any(|v| !(0.0..=cv.n as f64).contains(v)) {
            return Err("a trip left the map".into());
        }
        let r = &self.walk.paths;
        Ok(paths.walked(r, cv, &shut, &snow, &line, day).err())
    }

    /// The paths as lines to draw on a day.
    pub fn lines(&self, paths: &Paths, day: f64) -> Vec<crate::paths::Line> {
        paths.lines(&self.walk.paths, &self.cv, day)
    }

    /// The eye at a skill of Observation: the details show farther (OB2).
    fn eye(&self, observation: f64) -> Eye {
        Eye {
            details: 1.0 + (self.library.rule("sight_skill") - 1.0) * observation / 100.0,
            weather: 1.0,
        }
    }

    /// The light at a cell on a day, at an hour. `snow`: how deep it lies there, cm; `eye`: how
    /// the explorer looks.
    fn light(&self, w: &Weather, k: usize, day: f64, hour: f64, snow: f64, eye: Eye) -> Light {
        let (sky, lat) = (&self.sky, self.climate.lat);
        let (sun, moon) = (sky.sun(lat, day, hour), sky.moon(lat, day, hour));
        let wood = wooded(self.cv.v[k]);
        let shade = w.shadows && testmap::shaded(&self.cv, k, sun);
        // (trees dim the ground, but only a night under them shortens the sight on the map)
        let dark = sky.light(sun, moon, w, shade, wood && sun.height <= -6.0, snow);
        Light {
            sun,
            moon: moon.0.height,
            light: sky.light(sun, moon, w, shade, wood, snow),
            ranges: farther(sky.ranges_through(dark, w, eye.weather), eye.details),
            name: sky.sight(dark).name.clone(),
            shade,
        }
    }

    /// The snow and the ice at a cell on a day, cm.
    pub(crate) fn white(&self, k: usize, day: f64) -> Result<(f64, u8), String> {
        let n = self.cv.n;
        let q = (k / n / 2) * (n / 2) + (k % n) / 2;
        let at = |f: &str| Ok::<u8, String>(of_day(&self.year_dir, f, day, n / 2)?[q]);
        Ok((sky::snow_cm(at("snow.u8")?), at("ice.u8")?))
    }

    /// The snow of a day at a cell, cm, for one who asks of many.
    pub(crate) fn snow_day(&self, day: f64) -> Result<impl Fn(usize) -> f64, String> {
        let n = self.cv.n;
        let all = of_day(&self.year_dir, "snow.u8", day, n / 2)?;
        Ok(move |k: usize| sky::snow_cm(all[(k / n / 2) * (n / 2) + (k % n) / 2]))
    }

    /// The light where the explorer stands, now.
    pub fn light_now(&self, st: &State, observation: f64) -> Result<Light, String> {
        let k = self.cell(st.x, st.y)?;
        let w = self.sky.weather(&st.weather)?;
        let (snow, eye) = (self.white(k, st.day)?.0, self.eye(observation));
        Ok(self.light(w, k, st.day, st.hour, snow, eye))
    }

    /// How far an Observe sees now: as at a glance, but the weather hides less.
    pub fn observed_from(&self, st: &State, observation: f64) -> Result<Ranges, String> {
        let k = self.cell(st.x, st.y)?;
        let w = self.sky.weather(&st.weather)?;
        let eye = Eye {
            weather: self.library.rule("observe_weather"),
            ..self.eye(observation)
        };
        let snow = self.white(k, st.day)?.0;
        Ok(self.light(w, k, st.day, st.hour, snow, eye).ranges)
    }

    /// `look` for an Observe: thin plants hide little, thick ones nearly as much as ever.
    pub fn look_through(&self, st: &State, far: f64) -> Vec<u8> {
        self.sight(st, far, &self.thinner())
    }

    /// The dimming of the plants for an Observe.
    pub fn thinner(&self) -> Vec<f64> {
        let r = |id: &str| self.library.rule(id);
        let (thin, left) = (r("observe_thin"), r("observe_left"));
        (self.screens.1.iter())
            .map(|&d| (d - thin).max(d * left))
            .collect()
    }

    /// Whether something so high above the ground at a point (km from the world's corner) shows
    /// from the explorer's place. `thinner`: for an Observe.
    pub fn shows(&self, st: &State, p: [f64; 2], high: f64, thinner: Option<&[f64]>) -> bool {
        let cv = &self.cv;
        let (eye, most) = (self.sky.rule("eye_height"), self.sky.rule("dim_most"));
        // (what is thin for an Observe is no closed forest; measured on the plants as they are)
        let thin = self.library.rule("observe_thin");
        let left = self.library.rule("observe_left");
        let closed = if thinner.is_some() { thin * left } else { thin };
        let dim = thinner.unwrap_or(&self.screens.1);
        let at = [(st.x - cv.x0, st.y - cv.y0), (p[0] - cv.x0, p[1] - cv.y0)];
        see::shows(
            (cv.n, &cv.e, &self.screens.0, dim),
            at,
            (eye, high),
            most,
            closed,
        )
    }

    /// How clearly each cell shows from a place, whatever the light (`see::Seen::clear`), as far
    /// as `far` metres.
    pub fn look(&self, st: &State, far: f64) -> Vec<u8> {
        self.sight(st, far, &self.screens.1)
    }

    fn sight(&self, st: &State, far: f64, dim: &[f64]) -> Vec<u8> {
        let (cv, tall) = (&self.cv, &self.screens.0);
        let at = (st.x - st.x0, st.y - st.y0);
        let (eye, most) = (self.sky.rule("eye_height"), self.sky.rule("dim_most"));
        see::look((cv.n, &cv.e, tall, dim), at, far, eye, most)
    }

    /// What shows of the world beyond the square from a place, and how far it is
    /// (`see::beyond`).
    pub fn beyond(&self, st: &State, wide: &Far, far: f64) -> Vec<(usize, f64)> {
        let (cv, (tall, dim)) = (&self.cv, &self.screens);
        let at = (st.x - st.x0, st.y - st.y0);
        let (eye, most) = (self.sky.rule("eye_height"), self.sky.rule("dim_most"));
        let ground = (cv.n, &cv.e[..], &tall[..], &dim[..]);
        see::beyond(ground, (st.x0, st.y0), at, wide, far, eye, most)
    }

    /// The sky and the explorer's light through one day, in the weather given: what the live panel
    /// shows and the map is lit by. `snow_cm` and `ice_cm`: at the explorer's cell on that day.
    pub fn day(&self, st: &State, observation: f64) -> Result<Value, String> {
        let (sky, c) = (&self.sky, &self.climate);
        let w = sky.weather(&st.weather)?;
        let k = self.cell(st.x, st.y)?;
        let (snow, ice) = self.white(k, st.day)?;
        let eye = self.eye(observation);
        let rows: Vec<Value> = (0..=STEPS)
            .map(|i| {
                let l = self.light(w, k, st.day, i as f64 * 24.0 / STEPS as f64, snow, eye);
                serde_json::json!([
                    r2(l.sun.height),
                    r2(l.sun.bearing),
                    r2(l.moon),
                    (l.light * 1000.0).round() / 1000.0,
                    l.ranges[0].round(),
                    l.ranges[1].round(),
                    l.ranges[2].round(),
                    l.name,
                    l.shade
                ])
            })
            .collect();
        let wind = Sky::wind_from(&st.code, st.day)?;
        let lee = testmap::sheltered(&self.cv, &self.tall, k, wind, sky.rule("shelter_line"));
        Ok(serde_json::json!({
            "latitude": r2(c.lat),
            "day_length": r2(sky.day_length(c.lat, st.day)),
            "moon_phase": r2(sky.moon_phase(st.day)),
            "moon_lit": r2(sky.moon(c.lat, st.day, 0.0).1),
            "air_c": r2(sky.air(c, self.warm[k], st.day)),
            "snow_cm": snow.round(),
            "ice_cm": ice,
            "flow": r2(self.flow(st.day, w)?),
            "shadows": w.shadows,
            "light_left": w.light,
            "veil": w.veil,
            "veil_known": w.veil_known,
            "wind_from": wind,
            "sheltered": lee,
            "ice_walk": sky.rule("ice_walk"),
            "river_ice": sky.rule("river_ice"),
            "rows": rows,
        }))
    }
}

/// The animal trails have a point every so many metres.
pub(crate) const TRAIL_STEP: f64 = 20.0;

/// The animal trails of a square, a point every `TRAIL_STEP` metres.
fn trails(index: &[Value]) -> Vec<(String, Vec<[f64; 2]>)> {
    let at = |v: &Value| Some([v[0].as_f64()?, v[1].as_f64()?]);
    let of = |p: &Value| -> Vec<(String, Vec<[f64; 2]>)> {
        let c = |k: &str| p[k].as_f64().unwrap_or(0.0);
        (p["line"].as_array().into_iter().flatten().enumerate())
            .map(|(i, l)| {
                let key = format!("{:.3} {:.3} {i}", c("x"), c("y"));
                let l: Vec<_> = l.as_array().into_iter().flatten().filter_map(at).collect();
                (key, evenly(&l, TRAIL_STEP / 1000.0))
            })
            .filter(|t| t.1.len() > 1)
            .collect()
    };
    (index.iter().filter(|p| p["kind"] == "animal trail"))
        .flat_map(of)
        .collect()
}

/// A line with a point every so far, and at its end.
fn evenly(l: &[[f64; 2]], step: f64) -> Vec<[f64; 2]> {
    let mut out: Vec<[f64; 2]> = l.first().copied().into_iter().collect();
    let mut left = step;
    for w in l.windows(2) {
        let long = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        while left <= long {
            let t = left / long;
            out.push([0, 1].map(|c| w[0][c] + (w[1][c] - w[0][c]) * t));
            left += step;
        }
        left -= long;
    }
    if left < step - 1e-9
        && let Some(&end) = l.last()
    {
        out.push(end);
    }
    out
}

/// The numbers of a table of rules, by their names.
fn numbers(root: &Path, name: &str) -> Result<HashMap<String, f64>, String> {
    let bad = |v: &Value| format!("{name}: {v}");
    (crate::walk::table(root, name)?.iter())
        .map(|v| {
            let (id, x) = (v["id"].as_str(), v["value"].as_f64());
            Ok((id.ok_or_else(|| bad(v))?.into(), x.ok_or_else(|| bad(v))?))
        })
        .collect()
}

/// The details seen so many times farther, never past the shapes.
pub(crate) fn farther(mut r: Ranges, times: f64) -> Ranges {
    for q in 1..r.len() {
        r[q] = (r[q] * times).min(r[0]);
    }
    r
}

/// The tiles along every side of a world cannot be entered (user, 18 Dec), km.
const BORDER_KM: f64 = 1.0;

/// Which cells of a square are of the world's border.
fn border(s: &State) -> Vec<bool> {
    let n = (s.km * PER_KM as f64) as usize;
    let far = s.world_km - BORDER_KM;
    let inside = s.x0 >= BORDER_KM && s.y0 >= BORDER_KM && s.x0 + s.km <= far && s.y0 + s.km <= far;
    if inside {
        return Vec::new();
    }
    let out = |o: f64, i: usize| {
        let v = o + (i as f64 + 0.5) / PER_KM as f64;
        v < BORDER_KM || v > far
    };
    (0..n * n)
        .map(|k| out(s.x0, k % n) || out(s.y0, k / n))
        .collect()
}

/// Steps of the day table: one every 10 minutes, midnight to midnight.
pub(crate) const STEPS: usize = 144;

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// The number of a day of the year (1 to 365) in the yearly files.
fn day_index(day: f64) -> usize {
    (day.round() as usize).clamp(1, sky::DAYS) - 1
}

/// A day of one of the files of `testmap::year`, 40 m cells row by row.
fn of_day(year_dir: &Path, f: &str, day: f64, n: usize) -> Result<Vec<u8>, String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut b = vec![0; n * n];
    let mut go = || {
        let mut h = std::fs::File::open(year_dir.join(f))?;
        h.seek(SeekFrom::Start((day_index(day) * n * n) as u64))?;
        h.read_exact(&mut b)
    };
    go().map_err(|e: std::io::Error| format!("{f}: {e}"))?;
    Ok(b)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Arc;

    /// Runs a test on the test map, its year worked out in a folder of its own.
    pub(crate) fn on_the_test_map(name: &str, test: impl FnOnce(Arc<Land>)) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let dir = root.join("data/sandbox/testmap");
        let out = std::env::temp_dir().join(format!("testmap_{name}_{}", std::process::id()));
        testmap::year(&root, &dir, &out).unwrap();
        // (the folder goes even when the test fails)
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            test(Arc::new(Land::load(&root, &dir, &out).unwrap()));
        }));
        std::fs::remove_dir_all(&out).unwrap();
        if let Err(fell) = done {
            std::panic::resume_unwind(fell);
        }
    }

    /// Where a square of a test lies: its cells, and its year.
    pub(crate) type Folders = [std::path::PathBuf; 2];

    /// Runs a test on two squares of one world: the test map, and the one 4 km further south as
    /// far as the test map reaches (past it, the same ground again, mirrored).
    pub(crate) fn on_two_squares(name: &str, test: impl FnOnce([Folders; 2])) {
        const SOUTH: usize = 4;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let from = root.join("data/sandbox/testmap");
        let out = std::env::temp_dir().join(format!("squares_{name}_{}", std::process::id()));
        let two = ["a", "b"].map(|s| [out.join(s), out.join(format!("{s}_year"))]);
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for (dir, south) in [(&two[0][0], 0), (&two[1][0], SOUTH)] {
                std::fs::create_dir_all(dir.join(testmap::WIDE)).unwrap();
                for f in std::fs::read_dir(&from).unwrap().flatten() {
                    let name = f.file_name().into_string().unwrap();
                    let mut b = std::fs::read(f.path()).unwrap();
                    let json = |b: &[u8]| serde_json::from_slice::<Value>(b).unwrap();
                    let n = 500;
                    if b.len() == n * n || b.len() == 4 * n * n {
                        let row = b.len() / n;
                        let of =
                            |j: usize| (j + south * PER_KM).min(2 * n - 1 - j - south * PER_KM);
                        b = (0..n)
                            .flat_map(|j| &b[of(j) * row..(of(j) + 1) * row])
                            .copied()
                            .collect();
                    } else if name == "meta.json" || name == "state.json" {
                        let mut v = json(&b);
                        v["y0"] = json!(76 + south);
                        b = v.to_string().into_bytes();
                    } else if name == "rivers.json" {
                        let mut v = json(&b);
                        for r in v.as_array_mut().unwrap() {
                            for p in r.as_array_mut().unwrap() {
                                p[1] = json!(p[1].as_f64().unwrap() - south as f64);
                            }
                        }
                        b = v.to_string().into_bytes();
                    }
                    std::fs::write(dir.join(name), b).unwrap();
                }
            }
            std::thread::scope(|s| {
                for [dir, year] in &two {
                    s.spawn(|| testmap::year(&root, dir, year).unwrap());
                }
            });
            test(two);
        }));
        std::fs::remove_dir_all(&out).unwrap();
        if let Err(fell) = done {
            std::panic::resume_unwind(fell);
        }
    }

    /// The last kilometre of a world stops the walk; a square inside has no such cell.
    #[test]
    fn the_border_of_the_world() {
        let s = |x0: f64, y0: f64| State {
            x0,
            y0,
            ..testmap::state(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sandbox/testmap"))
                .unwrap()
        };
        assert!(border(&s(72.0, 76.0)).is_empty());
        let e = border(&s(0.0, 90.0));
        let shut = |i: usize, j: usize| e[j * 500 + i];
        assert!(shut(49, 200) && !shut(50, 200) && !shut(499, 449) && shut(499, 450));
    }
}
