//! The sandbox's fixed test map (GM6a, GM6d): a square of one world, kept in the repository
//! (`data/sandbox/testmap`, cut by `tools/sandbox/testmap.py`), its start state, and the hash of
//! both, so two launches can be shown to hold the same world.

use crate::mapdraw::{self, Cover, Opts, Season};
use crate::sky::{self, Body, Sky};
use crate::worldgen::cover;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

/// Where and when the sandbox stands. The fields' order is part of the hash: only append.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    /// The world the square was cut from, its corner and side, and the world's side, km.
    pub code: String,
    pub x0: f64,
    pub y0: f64,
    pub km: f64,
    pub world_km: f64,
    /// The explorer, km from the world's corner.
    pub x: f64,
    pub y: f64,
    /// Day of the year (1 to 365) and hour (0 to 24).
    pub day: f64,
    pub hour: f64,
    pub weather: String,
}

/// Side of a sheet of the drawn map, km, and the cells drawn around it so sheets join.
pub const SHEET_KM: usize = 2;
const MARGIN: usize = 30;
/// Cells a km.
pub(crate) const PER_KM: usize = 50;
/// Metres a pixel of the whole map in one picture.
const WHOLE_MPP: f64 = 4.0;
/// Metres of a pixel of the masses, looked at from close too.
const MASSES_MPP: f64 = 2.5;
/// Metres a pixel of the ground the plants are placed on.
const PLANTS_MPP: f64 = 2.5;
/// Metres of a pixel of the forests' outline.
const WOODS_MPP: f64 = 5.0;

const FNV: u64 = 0xcbf2_9ce4_8422_2325;

fn fnv(mut h: u64, b: &[u8]) -> u64 {
    for &v in b {
        h ^= u64::from(v);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

pub fn state(dir: &Path) -> Result<State, String> {
    let p = dir.join("state.json");
    let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
}

pub fn places(dir: &Path) -> Result<Vec<Value>, String> {
    places_in(&dir.join("index.json"))
}

/// The places of an index.
pub fn places_in(p: &Path) -> Result<Vec<Value>, String> {
    let s = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let v: Value = serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))?;
    v["places"]
        .as_array()
        .cloned()
        .ok_or_else(|| format!("{}: no places", p.display()))
}

/// The hash of the world state: every file of the map by name and bytes, then the state.
pub fn hash(dir: &Path, st: &State) -> Result<String, String> {
    hash_state(hash_files(dir)?, st)
}

/// The first part of `hash`: the files, which no state changes.
pub fn hash_files(dir: &Path) -> Result<u64, String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files: Vec<_> = rd.flatten().map(|e| e.file_name()).collect();
    files.sort();
    let mut h = FNV;
    for f in files {
        let name = f.to_string_lossy();
        if name == "state.json" || name == "hash.txt" || name == WIDE {
            continue;
        }
        h = fnv(h, name.as_bytes());
        h = fnv(
            h,
            &std::fs::read(dir.join(&f)).map_err(|e| format!("{name}: {e}"))?,
        );
    }
    Ok(h)
}

/// `hash`, from that of the files.
pub fn hash_state(files: u64, st: &State) -> Result<String, String> {
    let s = serde_json::to_string(st).map_err(|e| e.to_string())?;
    Ok(format!("{:016x}", fnv(files, s.as_bytes())))
}

/// Side of the square of a world opened live, km: the test map's own.
pub const SQUARE_KM: usize = 10;
/// In the folder of such a square, its cells with this much more around (km), for the drawing:
/// what lies past the edge of a sheet changes the last metres of it.
pub const WIDE: &str = "wide";
pub const WIDE_KM: usize = 1;
/// The explorer so far from the middle of their square (km, east or south) needs the next one.
const NEXT_FROM: f64 = 1.2;
/// The game waits for it when they are so near the edge of theirs, km.
const WAIT_FROM: f64 = 0.8;

/// Corner of the square of `SQUARE_KM` around a point, on the lines of the sheets, inside a world
/// this wide, km.
pub fn square_at(world_km: f64, x: f64, y: f64) -> Result<(usize, usize), String> {
    let side = SQUARE_KM as f64;
    if world_km < side {
        return Err(format!("this world is less than {SQUARE_KM} km wide"));
    }
    let c = |v: f64| even(v - side / 2.0, world_km) as usize;
    Ok((c(x), c(y)))
}

/// The corner of the square that suits the explorer, km: theirs, until they are `NEXT_FROM` from
/// its middle; then the one whose middle is nearest. The corners lie every `SHEET_KM`, as the
/// sheets do, so the squares share them.
pub fn next_square(s: &State) -> Option<[f64; 2]> {
    let half = s.km / 2.0;
    let next = |v: f64, v0: f64| {
        let off = v - v0 - half;
        if off.abs() <= NEXT_FROM {
            v0
        } else {
            even(v - half, s.world_km)
        }
    };
    (s.world_km >= s.km).then(|| [next(s.x, s.x0), next(s.y, s.y0)])
}

/// The corner nearest to `v`, km, on the lines of the sheets, its square inside the world.
fn even(v: f64, world_km: f64) -> f64 {
    let step = SHEET_KM as f64;
    let most = ((world_km - SQUARE_KM as f64) / step).floor() * step;
    ((v / step).round() * step).clamp(0.0, most)
}

/// Whether the explorer is at the edge of their square, where the world goes on.
pub fn near_edge(s: &State) -> bool {
    let near = |v: f64, v0: f64| {
        (v - v0 < WAIT_FROM && v0 > 0.0)
            || (v0 + s.km - v < WAIT_FROM && v0 + s.km < s.world_km - 1.0)
    };
    near(s.x, s.x0) || near(s.y, s.y0)
}

/// Writes the places of a square (its corner and side, km) out of the world's `index`, numbered
/// again from 0; `world_id`: their number in the world.
pub fn places_of(
    dir: &Path,
    index: &Path,
    code: &str,
    corner: (usize, usize),
    km: usize,
) -> Result<(), String> {
    let (x0, y0, km) = (corner.0 as f64, corner.1 as f64, km as f64);
    let s = std::fs::read_to_string(index).map_err(|e| format!("{}: {e}", index.display()))?;
    let ix: Value = serde_json::from_str(&s).map_err(|e| format!("{}: {e}", index.display()))?;
    let all = ix["places"].as_array().ok_or("the index has no places")?;
    let on = |p: &&Value| {
        let c = |f: &str| p[f].as_f64().unwrap_or(-1.0);
        c("x") >= x0 && c("x") < x0 + km && c("y") >= y0 && c("y") < y0 + km
    };
    let inside: Vec<&Value> = all.iter().filter(on).collect();
    let number: std::collections::HashMap<u64, usize> = (inside.iter().enumerate())
        .filter_map(|(i, p)| Some((p["id"].as_u64()?, i)))
        .collect();
    let mut counts = std::collections::BTreeMap::<&str, usize>::new();
    let mut places = Vec::with_capacity(inside.len());
    for (i, p) in inside.iter().enumerate() {
        *counts.entry(p["kind"].as_str().unwrap_or("")).or_default() += 1;
        let mut q = (*p).clone();
        q["world_id"] = p["id"].clone();
        q["id"] = i.into();
        if let Some(l) = p["links"].as_array() {
            q["links"] = (l.iter())
                .filter_map(|k| number.get(&k.as_u64()?))
                .copied()
                .collect();
        }
        places.push(q);
    }
    let own = serde_json::json!({
        "code": code, "stamp": ix["stamp"], "counts": counts, "records": [], "places": places,
    });
    std::fs::write(dir.join("index.json"), own.to_string()).map_err(|e| format!("index.json: {e}"))
}

/// Makes a square of a world whose cells are already in `dir` one the sandbox opens like the
/// test map: its places out of the world's `index` (numbered again from 0, `world_id` their
/// number in the world), and its state, the explorer on the nearest ground to stand on from
/// (`x`, `y`) in the square whose corner is (`x0`, `y0`), at the date, hour and weather of the test map's start (`start`: its folder).
pub fn square(
    dir: &Path,
    code: &str,
    world_km: f64,
    index: &Path,
    start: &Path,
    (x, y): (f64, f64),
    (x0, y0): (usize, usize),
) -> Result<State, String> {
    let write =
        |f: &str, s: String| std::fs::write(dir.join(f), s).map_err(|e| format!("{f}: {e}"));
    places_of(dir, index, code, (x0, y0), SQUARE_KM)?;
    let (x0, y0, km) = (x0 as f64, y0 as f64, SQUARE_KM as f64);

    let cv = Cover::read(dir, None)?;
    if (cv.x0, cv.y0) != (x0, y0) {
        return Err("the cells are of another square".into());
    }
    let cliffs = mapdraw::cliffs(&cv);
    let at = |k: usize| {
        let c = |o: f64, i: usize| o + (i as f64 + 0.5) / PER_KM as f64;
        (c(x0, k % cv.n), c(y0, k / cv.n))
    };
    let far = |k: &usize| {
        let (a, b) = at(*k);
        (a - x).hypot(b - y)
    };
    let k = (0..cv.n * cv.n)
        .filter(|&k| cv.w[k] == 0 && cliffs[k] == 0)
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .ok_or("no ground to stand on in this square")?;
    let r3 = |v: f64| (v * 1000.0).round() / 1000.0;
    let st = State {
        code: code.into(),
        x0,
        y0,
        km,
        world_km,
        x: r3(at(k).0),
        y: r3(at(k).1),
        ..state(start)?
    };
    write(
        "state.json",
        serde_json::to_string(&st).map_err(|e| e.to_string())?,
    )?;
    Ok(st)
}

/// The code of the cell of a point (km from the world's corner), if it is on the map.
pub(crate) fn cell_of(cv: &Cover, x: f64, y: f64) -> Option<usize> {
    let c = |v: f64, o: f64| ((v - o) * PER_KM as f64).floor();
    let (i, j) = (c(x, cv.x0), c(y, cv.y0));
    let n = cv.n as f64;
    (i >= 0.0 && j >= 0.0 && i < n && j < n).then(|| j as usize * cv.n + i as usize)
}

/// Rise over run at a cell.
pub(crate) fn slope(cv: &Cover, k: usize) -> f64 {
    let (n, i, j) = (cv.n, k % cv.n, k / cv.n);
    let d = |a: usize, b: usize, s: usize| {
        if s == 0 {
            0.0
        } else {
            f64::from(cv.e[a] - cv.e[b]) * PER_KM as f64 / s as f64
        }
    };
    let (i0, i1) = (i.saturating_sub(1), (i + 1).min(n - 1));
    let (j0, j1) = (j.saturating_sub(1), (j + 1).min(n - 1));
    d(j * n + i1, j * n + i0, i1 - i0).hypot(d(j1 * n + i, j0 * n + i, j1 - j0))
}

/// What the map holds at a point, as names and values (the sandbox's debug layer).
pub fn cell(dir: &Path, x: f64, y: f64) -> Result<Value, String> {
    let cv = Cover::read(dir, None)?;
    let k = cell_of(&cv, x, y).ok_or("outside the test map")?;
    let at = |v: &Option<Vec<u8>>| v.as_ref().map(|v| v[k]);
    Ok(serde_json::json!({
        "cell": [k % cv.n, k / cv.n],
        "height_m": (f64::from(cv.e[k]) * 10000.0).round() / 10.0,
        "slope_deg": (slope(&cv, k).atan().to_degrees() * 10.0).round() / 10.0,
        "ground": cover::ground_name(cv.g[k]),
        "ground_code": cv.g[k],
        "plants": cover::veg_name(cv.v[k]),
        "plants_code": cv.v[k],
        "plant_density": cv.vd[k],
        "trees": cv.t[k],
        "shrubs": at(&cv.shrub),
        "stand": at(&cv.stand),
        "water": cv.w[k],
        "rock": cv.r[k],
        "cliff": at(&cv.cl),
        "wet": at(&cv.wet),
    }))
}

/// The state written in `text` instead of the start (a test state saved in the sandbox): of the
/// same square, the explorer on it, its date and weather real.
pub fn other_state(dir: &Path, sky: &Sky, text: &str) -> Result<State, String> {
    let st: State = serde_json::from_str(text).map_err(|e| format!("state: {e}"))?;
    check_state(&state(dir)?, sky, &st)?;
    Ok(st)
}

/// Whether a state is of the square that starts as `a`, the explorer on it, its date and weather
/// real.
pub fn check_state(a: &State, sky: &Sky, st: &State) -> Result<(), String> {
    let same = (&st.code, st.x0, st.y0, st.km, st.world_km);
    if same != (&a.code, a.x0, a.y0, a.km, a.world_km) {
        return Err("this state is of another map".into());
    }
    let on = |v: f64, o: f64| v >= o && v < o + a.km;
    if !on(st.x, a.x0) || !on(st.y, a.y0) {
        return Err("the explorer is outside the test map".into());
    }
    if !(1.0..=365.0).contains(&st.day) || !(0.0..24.0).contains(&st.hour) {
        return Err("no such day or hour".into());
    }
    sky.weather(&st.weather)?;
    Ok(())
}

/// Mean yearly temperature of each cell, °C (`temp.u8`).
pub(crate) fn warmth(cv: &Cover) -> Result<Vec<f64>, String> {
    let t = cv.temp.as_ref().ok_or("the test map has no temp.u8")?;
    Ok(t.iter().map(|&v| f64::from(v) / 4.0 - 30.0).collect())
}

/// Writes the snow and the lake ice of every day of the year (`sky::Year`) into `out`, and the
/// plants' colours of every day (`mapdraw::tint`): the ground's, `tint.i16`, and the leaves',
/// `leaves.u8`; the plants to draw, `plants.bin` (`mapdraw::plants`);
/// where it draws its cliffs, which stop the walk (`crags.u32`, `crag::crags`), and the share of
/// each cell they take (`cliffs.u8`); the flow of
/// the rivers each day (`flow.f32`); the altitude numbers of the contours (`numbers.json`); and
/// where the names of its places can lie (`names.json`, `names::lay`).
pub fn year(root: &Path, dir: &Path, out: &Path) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let (sky, st) = (Sky::load(root)?, state(dir)?);
    let cv = Cover::read(dir, None)?;
    let forest: Vec<bool> = cv.v.iter().map(|&v| wooded(v)).collect();
    let ice = [cover::G_ICE, cover::G_ICEFALL];
    let glacier: Vec<bool> = cv.g.iter().map(|g| ice.contains(g)).collect();
    let write = |name: &str, b: &[u8]| {
        std::fs::write(out.join(name), b).map_err(|e| format!("{name}: {e}"))
    };
    // four works that need nothing from each other
    let snow = || -> Result<(), String> {
        let y = sky.year(
            &sky.climate(&st.code)?,
            &sky::Ground {
                n: cv.n,
                e: &cv.e,
                mean: &warmth(&cv)?,
                forest: &forest,
                glacier: &glacier,
            },
        );
        write("snow.u8", &y.snow)?;
        write("ice.u8", &y.ice)?;
        let flow: Vec<u8> = y.flow.iter().flat_map(|v| v.to_le_bytes()).collect();
        write("flow.f32", &flow)
    };
    let plants = || -> Result<(), String> {
        let side = cv.n as f64 / PER_KM as f64;
        let ssn = Season::load(root, 1.0)?;
        let plants = mapdraw::plants(&mut cv.crop(0, 0, cv.n), side, PLANTS_MPP, &ssn);
        write("plants.bin", &plants)
    };
    let colours = || -> Result<(), String> {
        let mut ssn = Season::load(root, 1.0)?;
        let t =
            mapdraw::tint::tints(&cv, &mut ssn, sky::DAYS).ok_or("no plants in the test map")?;
        let table: Vec<u8> = t.table.iter().flat_map(|v| v.to_le_bytes()).collect();
        write("tint.i16", &table)?;
        write("leaves.u8", &mapdraw::tint::leaves(&mut ssn, sky::DAYS).0)
    };
    let heights = || -> Result<(), String> {
        let crags = crate::crag::crags(&cv);
        let cliffs = crate::crag::shares(&crags);
        write("cliffs.u8", &cliffs)?;
        let bits: Vec<u8> = crags.iter().flat_map(|v| v.to_le_bytes()).collect();
        write("crags.u32", &bits)?;
        let named = crate::names::lay(&cv, &places(dir)?, &crate::names::rows(root)?, |_, _| true)?;
        write("names.json", Value::from(named).to_string().as_bytes())?;
        write("numbers.json", &numbers(&cv, &cliffs, &forest))
    };
    std::thread::scope(|s| {
        let others = [s.spawn(snow), s.spawn(colours), s.spawn(heights)];
        plants()?;
        others.into_iter().try_for_each(|h| match h.join() {
            Ok(done) => done,
            Err(fell) => std::panic::resume_unwind(fell),
        })
    })
}

/// Side of a part of the big paper map of a world, km.
pub const PART_KM: usize = 20;

/// Draws a part of the big paper map at 20 m a pixel into `out`: `paper.webp`; `far.webp`, its big
/// shapes only, as they show from far away; `numbers.json`, the altitudes on its contours, as rows
/// (east and south of its corner in pixels, turn, altitude, zoom it shows from, ink, colour of
/// the ground); `names.json`, where the names of its `places` can lie. The part begins `lead`
/// cells into the cells and is `m` wide: what lies around it makes the parts join.
pub fn paper(
    root: &Path,
    cv: &Cover,
    lead: [usize; 2],
    m: usize,
    places: &[Value],
    out: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let ssn = Season::load(root, 196.0)?;
    let draw = |cv: &mut Cover, contours: bool| {
        let o = Opts {
            mpp: 1000.0 / PER_KM as f64,
            ground_symbols: false,
            labels: false,
            serial: false,
            js: false,
            paper: true,
            unlit: false,
            contours,
            masses: false,
            woods: false,
            cliffs: false,
            live: false,
            plants: false,
        };
        let side = cv.n as f64 / PER_KM as f64;
        mapdraw::draw(cv, side, &o, Some(&ssn)).0
    };
    let n = cv.n;
    let first = [cv.x0, cv.y0].map(|v| v * PER_KM as f64);
    let inside = |x: f64, y: f64| {
        let c = [0, 1].map(|c| [x, y][c] * PER_KM as f64 - first[c] - lead[c] as f64);
        c.iter().all(|v| (0.0..m as f64).contains(v))
    };
    let named = crate::names::lay(cv, places, &crate::names::rows(root)?, inside)?;
    std::fs::write(out.join("names.json"), Value::from(named).to_string())
        .map_err(|e| format!("names.json: {e}"))?;
    // (a pixel a cell)
    let save = |name: &str, rgb: &[u8]| {
        let part: Vec<u8> = (0..m)
            .flat_map(|y| {
                let s = ((lead[1] + y) * n + lead[0]) * 3;
                rgb[s..s + m * 3].iter().copied()
            })
            .collect();
        mapdraw::write_webp(&out.join(name), m, m, &part)
    };
    save("far.webp", &draw(&mut cv.shapes(), false))?;
    let rgb = draw(&mut cv.crop(0, 0, n), true);
    save("paper.webp", &rgb)?;
    let pic = |x: i64, y: i64| {
        let on = |v: i64| (0..n as i64).contains(&v);
        if !on(x) || !on(y) {
            return [255; 3];
        }
        let q = (y as usize * n + x as usize) * 3;
        [rgb[q], rgb[q + 1], rgb[q + 2]]
    };
    let fine = |x: f64, y: f64| {
        let c = |v: f64| ((v * PER_KM as f64) as usize).min(n - 1);
        (cv.fine.as_ref()).is_some_and(|f| f[c(y) * n + c(x)] == 1)
    };
    let r = |v: f64, k: f64| (v * k).round() / k;
    let on = |v: f64| (0.0..m as f64).contains(&v);
    let rows: Vec<Value> = (crate::numbers::place(&cv.e, n, fine, pic).iter())
        .map(|o| (o, o.x - lead[0] as f64, o.y - lead[1] as f64))
        .filter(|&(_, x, y)| on(x) && on(y))
        .map(|(o, x, y)| {
            let [a, b, c] = o.ground;
            let ground = format!("#{a:02x}{b:02x}{c:02x}");
            let turn = r(o.turn, 10.0);
            serde_json::json!([r(x, 100.0), r(y, 100.0), turn, o.alt, o.zoom, o.ink, ground])
        })
        .collect();
    std::fs::write(out.join("numbers.json"), Value::from(rows).to_string())
        .map_err(|e| format!("numbers.json: {e}"))
}

/// The altitude numbers of the map's contours, as rows: east and south of the map's corner (km),
/// turn (degrees), altitude (m), pixels a km from which it shows; the farthest scales first.
fn numbers(cv: &Cover, cliffs: &[u8], forest: &[bool]) -> Vec<u8> {
    let bare: Vec<bool> = (cv.w.iter().zip(cliffs))
        .map(|(&w, &c)| w != 0 || c > 64)
        .collect();
    let per_km = PER_KM as f64;
    let r = |v: f64, k: f64| (v * k).round() / k;
    let rows: Vec<Value> = (crate::numbers::place_live(&cv.e, cv.n, &bare, forest).iter())
        .map(|o| {
            serde_json::json!([
                r(o.x / per_km, 1e4),
                r(o.y / per_km, 1e4),
                r(o.turn, 10.0),
                o.alt,
                o.zoom * per_km
            ])
        })
        .collect();
    Value::from(rows).to_string().into_bytes()
}

/// The world's warmth at sea level, °C: field T of its code.
pub(crate) fn world_warmth(code: &str) -> Result<f64, String> {
    code.split('_')
        .find_map(|f| f.strip_prefix('T')?.parse().ok())
        .ok_or_else(|| format!("{code}: no field T"))
}

/// Plants whose height is their trees': the forests and the crawling pines.
pub(crate) fn trees(v: u8) -> bool {
    wooded(v) || v == cover::V_KRUMMHOLZ
}

pub(crate) fn wooded(v: u8) -> bool {
    [
        cover::V_FOREST,
        cover::V_RAINFOREST,
        cover::V_SWAMPFOREST,
        cover::V_MANGROVE,
    ]
    .contains(&v)
}

/// Whether the relief hides the sun from a cell.
pub(crate) fn shaded(cv: &Cover, k: usize, sun: Body) -> bool {
    if sun.height <= 0.0 {
        return false;
    }
    let (n, h0) = (cv.n as f64, f64::from(cv.e[k]));
    let (sin, cos) = sun.bearing.to_radians().sin_cos();
    let rise = sun.height.to_radians().tan() / PER_KM as f64;
    let (i, j) = ((k % cv.n) as f64, (k / cv.n) as f64);
    let mut s = 2.0;
    loop {
        let (x, y) = (i + s * sin, j - s * cos);
        if x < 0.0 || y < 0.0 || x >= n || y >= n {
            return false;
        }
        if f64::from(cv.e[y as usize * cv.n + x as usize]) > h0 + s * rise {
            return true;
        }
        s += 1.0;
    }
}

/// Whether the ground upwind shelters a cell (design, Wind): anything that rises above a line of
/// `line` degrees, a forest counting with its trees (`tall`: their height on each cell, m); or
/// the forest one stands in.
pub(crate) fn sheltered(cv: &Cover, tall: &[f64], k: usize, wind_from: f64, line: f64) -> bool {
    if wooded(cv.v[k]) {
        return true;
    }
    let (n, h0) = (cv.n as f64, f64::from(cv.e[k]));
    let (sin, cos) = wind_from.to_radians().sin_cos();
    let rise = line.to_radians().tan() / PER_KM as f64;
    let (i, j) = ((k % cv.n) as f64 + 0.5, (k / cv.n) as f64 + 0.5);
    let mut s = 1.0;
    loop {
        let (x, y) = (i + s * sin, j - s * cos);
        if x < 0.0 || y < 0.0 || x >= n || y >= n {
            return false;
        }
        let q = y as usize * cv.n + x as usize;
        let top = f64::from(cv.e[q]) + tall[q] / 1000.0;
        if top > h0 + s * rise {
            return true;
        }
        s += 1.0;
    }
}

/// Draws the map into `out`, once for every day of the year: `whole.webp`, then all together its
/// sheets `<column>_<row>.webp` at 1 m a pixel (and `ground_…`, the same without the symbols), the
/// ground as seen from some way (`masses.webp`) and from afar (`far.webp`), and the forests
/// (`woods.webp`), each appearing only once it is complete; the sheets nearest to `first` (km from
/// the square's corner) come first. The colours of the season and the plants are the client's to add: beside
/// each picture, `season_<name>.webp` says what grows on each pixel (red: `tint::kind`; green:
/// how late it is); a sheet and its ground share theirs.
///
/// `shared`: a folder for the sheets of the whole world, numbered from its corner, where the
/// squares find those that others have drawn; they are then drawn from the cells of `WIDE`, so
/// that no square leaves its edge on them.
pub fn draw(
    root: &Path,
    dir: &Path,
    out: &Path,
    first: Option<(f64, f64)>,
    shared: Option<&Path>,
) -> Result<(), String> {
    for d in [Some(out), shared].into_iter().flatten() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let cv = Cover::read(dir, Some(&dir.join("index.json")))?;
    let ssn = Season::load(root, 1.0)?;
    let around = shared
        .map(|_| Cover::read(&dir.join(WIDE), Some(&dir.join(WIDE).join("index.json"))))
        .transpose()?;
    // the cells of the sheets, how many lie before the square's own, and the first sheet's number
    let ground = around.as_ref().unwrap_or(&cv);
    let lead = [cv.x0 - ground.x0, cv.y0 - ground.y0].map(|v| (v * PER_KM as f64).round() as usize);
    let count = |v: f64| shared.map_or(0, |_| v.round() as usize / SHEET_KM);
    let number = [count(cv.x0), count(cv.y0)];
    let sheet_name = |(i, j): (usize, usize)| format!("{}_{}", i + number[0], j + number[1]);
    let save_in =
        |out: &Path, name: &str, px: usize, rgb: &[u8], over: &[u8]| -> Result<(), String> {
            // (another square may be drawing the same sheet: the first there stays)
            let tmp = out.join(format!("{name}.{}.part", std::process::id()));
            let to = out.join(format!("{name}.webp"));
            if over.is_empty() {
                mapdraw::write_webp(&tmp, px, px, rgb)?;
            } else {
                mapdraw::write_webp_over(&tmp, px, px, rgb, over)?;
            }
            match std::fs::rename(&tmp, &to) {
                Err(_) if to.exists() => std::fs::remove_file(&tmp),
                done => done,
            }
            .map_err(|e| format!("{name}: {e}"))
        };
    let save = |name: &str, px: usize, rgb: &[u8], over: &[u8]| save_in(out, name, px, rgb, over);
    // a picture and what grows on its pixels, which is there first: where the picture is, it is too
    let save_both =
        |out: &Path, name: &str, px: usize, (rgb, over): (&[u8], &[u8]), season: &[[u8; 2]]| {
            let kinds: Vec<u8> = season.iter().flat_map(|p| [p[0], p[1], 0]).collect();
            save_in(out, &format!("season_{name}"), px, &kinds, &[])?;
            save_in(out, name, px, rgb, over)
        };
    let opts = |mpp: f64, ground_symbols: bool, serial: bool| Opts {
        mpp,
        ground_symbols,
        labels: false,
        serial,
        js: false,
        paper: false,
        unlit: true,
        contours: false,
        masses: false,
        woods: false,
        cliffs: false,
        live: true,
        plants: false,
    };
    let n = cv.n;
    let side = n as f64 / PER_KM as f64;
    let missing = |name: &str| !out.join(format!("{name}.webp")).exists();
    let drawn = |cv: &Cover, o: &Opts| {
        mapdraw::draw_over(&mut cv.crop(0, 0, n), side, o, Some(&ssn), false, None)
    };
    let whole = |name: &str, cv: &Cover, o: &Opts| -> Result<(), String> {
        if missing(name) {
            let d = drawn(cv, o);
            save_both(out, name, d.px, (&d.rgb, &d.over), &d.season)?;
        }
        Ok(())
    };
    // first of all, on all cores: the map as soon as it can be seen
    let first_seen = missing("whole").then(|| drawn(&cv, &opts(WHOLE_MPP, false, false)));
    let masses = Opts {
        masses: true,
        ..opts(MASSES_MPP, false, true)
    };
    let shapes = std::sync::OnceLock::new();
    let shapes = || shapes.get_or_init(|| cv.shapes());
    // where the forests are on each of the two (red, green), for the snow on the ground
    let woods = || {
        if !missing("woods") {
            return Ok(());
        }
        let o = Opts {
            woods: true,
            ..opts(WOODS_MPP, false, true)
        };
        let (mut rgb, px) = mapdraw::draw(&mut cv.crop(0, 0, n), side, &o, Some(&ssn));
        let (far, _) = mapdraw::draw(&mut shapes().crop(0, 0, n), side, &o, Some(&ssn));
        for (p, f) in rgb
            .as_chunks_mut::<3>()
            .0
            .iter_mut()
            .zip(far.as_chunks::<3>().0)
        {
            (p[1], p[2]) = (f[1], 0);
        }
        save("woods", px, &rgb, &[])
    };
    let tc = SHEET_KM * PER_KM;
    let nt = n / tc;
    let mut ids: Vec<(usize, usize)> = (0..nt * nt).map(|t| (t % nt, t / nt)).collect();
    let (fx, fy) = first.unwrap_or((side / 2.0, side / 2.0));
    let far = |t: usize, f: f64| ((t as f64 + 0.5) * SHEET_KM as f64 - f).powi(2);
    ids.sort_by(|a, b| (far(a.0, fx) + far(a.1, fy)).total_cmp(&(far(b.0, fx) + far(b.1, fy))));
    let sheets = shared.unwrap_or(out);
    ids.retain(|&at| !sheets.join(format!("{}.webp", sheet_name(at))).exists());
    let sheet = |(ti, tj): (usize, usize)| {
        let m = (tc + 2 * MARGIN).min(ground.n);
        let at = [ti * tc + lead[0], tj * tc + lead[1]];
        let [i0, j0] = at.map(|v| v.saturating_sub(MARGIN).min(ground.n - m));
        let mut c = ground.crop(i0, j0, m);
        let km = m as f64 / PER_KM as f64;
        // (only the sheet itself is finished: its margin takes more than half of the pixels)
        let ppc = 1000 / PER_KM;
        let (ox, oy, tp) = ((at[0] - i0) * ppc, (at[1] - j0) * ppc, tc * ppc);
        let name = sheet_name((ti, tj));
        let win = Some([ox, oy, ox + tp, oy + tp]);
        let o = opts(1.0, true, true);
        let d = mapdraw::draw_over(&mut c, km, &o, Some(&ssn), true, win);
        let cut = |rgb: &[u8], over: &[u8]| {
            let (mut buf, mut hid) = (Vec::with_capacity(tp * tp * 3), Vec::new());
            for y in 0..tp {
                let s = (oy + y) * d.px + ox;
                buf.extend_from_slice(&rgb[s * 3..(s + tp) * 3]);
                hid.extend_from_slice(&over[s..s + tp]);
            }
            (buf, hid)
        };
        let season: Vec<[u8; 2]> = (0..tp)
            .flat_map(|y| {
                let s = (oy + y) * d.px + ox;
                &d.season[s..s + tp]
            })
            .copied()
            .collect();
        // the ground without its symbols first: a sheet there is one with both
        if let Some((rgb, over)) = &d.bare {
            let (rgb, over) = cut(rgb, over);
            save_in(sheets, &format!("ground_{name}"), tp, &rgb, &over)?;
        }
        let (rgb, over) = cut(&d.rgb, &d.over);
        save_both(sheets, &name, tp, (&rgb, &over), &season)
    };
    // the rest on all cores, one picture each; the ones that take longest are not left to the end
    enum Job {
        Whole,
        Sheet((usize, usize)),
        Masses,
        Far,
        Woods,
    }
    let mut jobs = vec![Job::Whole, Job::Masses, Job::Far, Job::Woods];
    jobs.extend(ids.into_iter().map(Job::Sheet));
    crate::sites::par::par_map(&jobs, |job| match job {
        Job::Whole => match &first_seen {
            Some(d) => save_both(out, "whole", d.px, (&d.rgb, &d.over), &d.season),
            None => Ok(()),
        },
        Job::Sheet(at) => sheet(*at),
        Job::Masses => whole("masses", &cv, &masses),
        Job::Far => whole("far", shapes(), &masses),
        Job::Woods => woods(),
    })
    .into_iter()
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sandbox/testmap")
    }

    /// Two launches hold the same world, the one that was approved.
    #[test]
    fn a_square_of_a_world_opens_like_the_test_map() {
        // its own cells and places, as if cut out of its world around a cliff or a water
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sandbox/testmap");
        let out = std::env::temp_dir().join(format!("testmap_square_{}", std::process::id()));
        std::fs::create_dir_all(&out).unwrap();
        for f in std::fs::read_dir(&from).unwrap().flatten() {
            let name = f.file_name().into_string().unwrap();
            if !["index.json", "state.json", "hash.txt"].contains(&name.as_str()) {
                std::fs::copy(f.path(), out.join(name)).unwrap();
            }
        }
        let start = state(&from).unwrap();
        let cv = Cover::read(&from, None).unwrap();
        let (near, cliffs) = (|i: usize| (226..275).contains(&i), mapdraw::cliffs(&cv));
        let shut = (0..cv.n * cv.n)
            .filter(|&k| near(k / cv.n) && near(k % cv.n))
            .find(|&k| cv.w[k] != 0 || cliffs[k] != 0)
            .unwrap();
        let at = |i: usize, o: f64| o + (i as f64 + 0.5) / PER_KM as f64;
        let p = (at(shut % cv.n, cv.x0), at(shut / cv.n, cv.y0));
        assert_eq!(square_at(start.world_km, p.0, p.1), Ok((72, 76)));
        let ix = from.join("index.json");
        let st = square(&out, &start.code, start.world_km, &ix, &from, p, (72, 76)).unwrap();
        let k = cell_of(&cv, st.x, st.y).unwrap();
        assert!(
            cv.w[k] == 0 && (st.x - p.0).hypot(st.y - p.1) < 1.0,
            "{st:?}"
        );
        assert_eq!((st.day, &st.weather), (start.day, &start.weather));
        assert_eq!(state(&out).unwrap(), st);
        let (a, b) = (places(&from).unwrap(), places(&out).unwrap());
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(&b) {
            assert_eq!(
                (&a["id"], &a["seed"], &a["links"]),
                (&b["id"], &b["seed"], &b["links"])
            );
        }
        std::fs::remove_dir_all(&out).unwrap();
        // near an edge the square stays inside the world; a small world has none
        assert_eq!(square_at(100.0, 0.5, 99.8), Ok((0, 90)));
        assert!(square_at(8.0, 4.0, 4.0).is_err());
    }

    /// The square moves with the explorer once they are well off its middle, by the sheets, and
    /// stays inside the world.
    #[test]
    fn the_next_square() {
        let s = |x: f64, y: f64| State {
            x,
            y,
            ..state(&dir()).unwrap()
        };
        let next = |x: f64, y: f64| next_square(&s(x, y)).unwrap();
        assert_eq!(next(77.0, 82.1), [72.0, 76.0]);
        assert_eq!(next(77.0, 82.3), [72.0, 78.0]);
        assert_eq!(next(75.7, 82.3), [70.0, 78.0]);
        assert_eq!(next(81.9, 85.9), [76.0, 80.0]);
        // (once there it stays, a step back too)
        let there = State {
            y0: 78.0,
            ..s(77.0, 82.1)
        };
        assert_eq!(next_square(&there), Some([72.0, 78.0]));
        let corner = State {
            x0: 90.0,
            y0: 0.0,
            ..s(98.9, 1.1)
        };
        assert_eq!(next_square(&corner), Some([90.0, 0.0]));
        assert!(!near_edge(&corner) && near_edge(&s(77.0, 85.3)) && !near_edge(&s(77.0, 85.1)));
        assert_eq!(even(6.0, 15.0), 4.0);
    }

    #[test]
    fn the_test_map_is_always_the_same() {
        let (a, b) = (state(&dir()).unwrap(), state(&dir()).unwrap());
        let h = hash(&dir(), &a).unwrap();
        assert_eq!(h, hash(&dir(), &b).unwrap());
        let kept = std::fs::read_to_string(dir().join("hash.txt")).unwrap();
        assert_eq!(h, kept.trim(), "the test map changed");
        // and any change of the state shows
        let later = State {
            hour: a.hour + 0.5,
            ..a
        };
        assert_ne!(h, hash(&dir(), &later).unwrap());
    }

    /// A state saved in the sandbox opens again as it was; one that makes no sense is refused.
    #[test]
    fn a_saved_state_is_checked() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let (sky, a) = (Sky::load(&root).unwrap(), state(&dir()).unwrap());
        let txt = |s: &State| serde_json::to_string(s).unwrap();
        let night = State {
            hour: 23.5,
            day: 20.0,
            weather: "snow".into(),
            ..a.clone()
        };
        assert_eq!(other_state(&dir(), &sky, &txt(&night)).unwrap(), night);
        for bad in [
            State {
                x: 10.0,
                ..a.clone()
            },
            State {
                hour: 24.0,
                ..a.clone()
            },
            State {
                weather: "sunny".into(),
                ..a.clone()
            },
            State {
                code: "G8".into(),
                ..a
            },
        ] {
            assert!(other_state(&dir(), &sky, &txt(&bad)).is_err(), "{bad:?}");
        }
    }

    /// The day table of the start: a long summer day, night in the middle, and a relief that
    /// shades the valley when the sun is low.
    #[test]
    fn the_day_of_the_start() {
        let mut v = Value::Null;
        crate::land::tests::on_the_test_map("day", |l| v = l.day(&l.start, 0.0).unwrap());
        assert!(v["day_length"].as_f64().unwrap() > 15.0);
        assert_eq!(v["snow_cm"].as_f64(), Some(0.0));
        let rows = v["rows"].as_array().unwrap();
        let light = |i: usize| rows[i][3].as_f64().unwrap();
        assert!(light(72) > 4.0 * light(0));
        assert!(rows.iter().any(|r| r[8] == true), "never in the shade");
        assert_eq!(rows[72][8], false);
        // full day at 08:00 under the trees of the start, and a short sight at midnight
        assert_eq!(rows[48][7], "Day");
        assert!(rows[0][5].as_f64().unwrap() < 600.0);
    }

    /// The ground seen from afar keeps the true shore of its lakes and loses its ponds, its
    /// streams and its small patches.
    #[test]
    fn big_shapes_only_from_afar() {
        let cv = Cover::read(&dir(), None).unwrap();
        let far = cv.shapes();
        let n = cv.n;
        let lake = |c: &Cover, k: usize| matches!(c.w[k], 3 | 4 | 7);
        assert!((0..n * n).all(|k| !lake(&far, k) || lake(&cv, k)));
        assert!((0..n * n).any(|k| lake(&far, k)));
        assert!((0..n * n).all(|k| far.w[k] == 0 || lake(&far, k)));
        assert!(far.rivers.is_empty() && !cv.rivers.is_empty());
        // the edges of the forests, counted along the rows: the small patches are gone
        let wood = |c: &Cover, k: usize| matches!(c.v[k], 5 | 6 | 9 | 10 | 11);
        let edges = |c: &Cover| {
            (1..n * n)
                .filter(|&k| k % n != 0 && wood(c, k) != wood(c, k - 1))
                .count()
        };
        let (near, left) = (edges(&cv), edges(&far));
        assert!(2 * left < near, "{near} edges, {left} from afar");
    }

    /// The rivers reach the lakes and rivers they belong to (user, 24 Dec), and squares drawn
    /// apart still join there.
    #[test]
    fn rivers_connect_and_their_sheets_join() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sandbox/testmap");
        let cv = Cover::read(&dir, None).unwrap();
        let o = Opts {
            mpp: 1.0,
            ground_symbols: true,
            labels: false,
            serial: false,
            js: false,
            paper: false,
            unlit: true,
            contours: false,
            masses: false,
            woods: false,
            cliffs: false,
            live: false,
            plants: false,
        };
        let (i0, j0) = (300, 400);
        let on = |i: usize, j: usize| mapdraw::draw(&mut cv.crop(i, j, 50), 1.0, &o, None);
        let ((a, px), (b, _)) = (on(i0, j0), on(i0 + 20, j0));
        assert_eq!(px, 1000);
        for y in 200..800 {
            let (p, q) = ((y * px + 600) * 3, (y * px + 200) * 3);
            assert_eq!(a[p..p + 600], b[q..q + 600], "row {y}");
        }
        // from the lake north-east of the start, all in blue, into the river that leaves it
        let at = |x: f64, y: f64| {
            let c = |v: f64, o: usize| ((v - o as f64) * 20.0) as usize;
            c(y, j0) * px + c(x, i0)
        };
        let blue = |p: usize| i32::from(a[p * 3 + 2]) - i32::from(a[p * 3]) > 45;
        let (mut seen, mut next) = (vec![false; px * px], vec![at(320.0, 424.0)]);
        while let Some(p) = next.pop() {
            if blue(p) && !std::mem::replace(&mut seen[p], true) {
                next.extend([p - 1, p + 1, p - px, p + px].into_iter().filter(|&q| {
                    let (x, y) = (q % px, q / px);
                    x > 0 && y > 0 && x < px - 1 && y < px - 1
                }));
            }
        }
        let river = at(327.0, 426.0);
        assert!((0..40).any(|d| seen[river - 20 * px + d * px]));
    }

    /// Two sheets drawn apart show the same ground where they overlap, and the edge between
    /// two densities of a forest does not follow the 20 m cells.
    #[test]
    fn soft_edges_join_and_leave_the_cells() {
        let cv = Cover::read(&dir(), None).unwrap();
        let o = Opts {
            mpp: 2.0,
            ground_symbols: true,
            labels: false,
            serial: false,
            js: false,
            paper: false,
            unlit: true,
            contours: false,
            masses: true,
            woods: false,
            cliffs: false,
            live: false,
            plants: false,
        };
        let on = |i: usize, j: usize| mapdraw::draw(&mut cv.crop(i, j, 60), 1.2, &o, None);
        let ((a, px), (b, _)) = (on(230, 420), on(250, 420));
        assert_eq!(px, 600);
        // 20 cells apart: 200 px; 10 cells from the borders of each
        for y in 100..500 {
            let (p, q) = ((y * px + 300) * 3, (y * px + 100) * 3);
            assert_eq!(a[p..p + 600], b[q..q + 600], "row {y}");
        }
        // changes of colour along the rows: spread, not gathered on the sides of the cells
        let mut at = [0usize; 10];
        for y in 100..500 {
            for x in 100..500 {
                let p = (y * px + x) * 3;
                at[x % 10] += usize::from(a[p..p + 3] != a[p - 3..p]);
            }
        }
        let (all, most) = (at.iter().sum::<usize>(), at.iter().max().unwrap());
        assert!(all > 200 && 5 * most < 2 * all, "{at:?}");
    }

    /// A sheet drawn for its own pixels only is, pixel for pixel, that part of the whole picture:
    /// its cliffs, streams, symbols and seasons too.
    #[test]
    fn a_part_drawn_alone_is_the_picture() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let cv = Cover::read(&dir(), None).unwrap();
        let ssn = Season::load(&root, 264.0).unwrap();
        for (corner, live) in [((200, 330), true), ((60, 250), false)] {
            let o = Opts {
                mpp: 2.0,
                ground_symbols: true,
                labels: false,
                serial: false,
                js: false,
                paper: false,
                unlit: live,
                contours: !live,
                masses: false,
                woods: false,
                cliffs: false,
                live,
                plants: false,
            };
            let draw = |win: Option<[usize; 4]>| {
                let mut c = cv.crop(corner.0, corner.1, 120);
                mapdraw::draw_over(&mut c, 2.4, &o, Some(&ssn), true, win)
            };
            let win = [310, 420, 870, 800];
            let (whole, part) = (draw(None), draw(Some(win)));
            let (px, under) = (whole.px, |d: &mapdraw::Drawn| d.bare.clone().unwrap());
            let ((a, ao), (b, bo)) = (under(&whole), under(&part));
            assert!(whole.over.iter().any(|&o| o > 0), "no symbol to compare");
            for y in win[1]..win[3] {
                let (p, q) = (y * px + win[0], y * px + win[2]);
                assert_eq!(whole.rgb[p * 3..q * 3], part.rgb[p * 3..q * 3], "row {y}");
                assert_eq!(whole.over[p..q], part.over[p..q], "row {y}");
                assert_eq!(a[p * 3..q * 3], b[p * 3..q * 3], "row {y}");
                assert_eq!(ao[p..q], bo[p..q], "row {y}");
                if live {
                    assert_eq!(whole.season[p..q], part.season[p..q], "row {y}");
                }
            }
        }
    }

    /// The live map coloured by the plants' tables has the colours of the map drawn on that day,
    /// over squares of 100 m; its patches have hard edges.
    #[test]
    fn the_plants_table_follows_the_drawing() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let cv = Cover::read(&dir(), None).unwrap().crop(200, 330, 100);
        let t = mapdraw::tint::tints(&cv, &mut Season::load(&root, 1.0).unwrap(), 264).unwrap();
        let on = |day: f64, live: bool| {
            let o = Opts {
                mpp: 5.0,
                ground_symbols: false,
                labels: false,
                serial: false,
                js: false,
                paper: false,
                unlit: true,
                contours: false,
                masses: true,
                woods: false,
                cliffs: false,
                live,
                plants: false,
            };
            let ssn = Season::load(&root, day).unwrap();
            mapdraw::draw_over(&mut cv.crop(0, 0, 100), 2.0, &o, Some(&ssn), false, None)
        };
        let live = on(1.0, true);
        let px = live.px;
        assert_eq!(live.season.len(), px * px);
        // (where a stream hides the ground nothing grows)
        for day in [196, 264] {
            let drawn = on(day as f64, false);
            let mut off = vec![[0.0f64; 2]; 20 * 20 * 3];
            for p in 0..px * px {
                let [kind, late] = live.season[p].map(usize::from);
                let at = (((day - 1) * t.kinds + kind) * mapdraw::tint::LATES + late) * 4;
                let share = f64::from(t.table[at + 3]) / 8192.0;
                let o = (p / px * 20 / px * 20 + p % px * 20 / px) * 3;
                for q in 0..3 {
                    let (x, y) = (
                        f64::from(live.rgb[p * 3 + q]),
                        f64::from(drawn.rgb[p * 3 + q]),
                    );
                    let z = x * share + f64::from(t.table[at + q]) / 32.0;
                    off[o + q][0] += x - y;
                    off[o + q][1] += z.clamp(0.0, 255.0) - y;
                }
            }
            let each = (px * px) as f64 / 400.0 * off.len() as f64;
            let mean = |w: usize| off.iter().map(|o| o[w].abs()).sum::<f64>() / each;
            let (before, after) = (mean(0), mean(1));
            assert!(
                after < 1.6 && after < 0.6 * before,
                "day {day}: {after} of {before}"
            );
        }
        // few steps, each several days apart: no gradient
        let late: std::collections::BTreeSet<u8> = live
            .season
            .iter()
            .filter(|s| s[0] > 0)
            .map(|s| s[1])
            .collect();
        assert!(late.len() < 12, "{late:?}");
        assert!(
            late.iter()
                .zip(late.iter().skip(1))
                .all(|(a, b)| b - a >= 5)
        );
    }

    /// The plants listed for the client stand on the map, in the colours of their species: green
    /// in summer, some turned in autumn.
    #[test]
    fn the_plants_are_listed_for_the_client() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let cv = Cover::read(&dir(), None).unwrap();
        let mut ssn = Season::load(&root, 1.0).unwrap();
        let mut part = cv.crop(200, 330, 100);
        let list = mapdraw::plants(&mut part, 2.0, PLANTS_MPP, &ssn);
        let (all, rest) = list.as_chunks::<{ mapdraw::PLANT_BYTES }>();
        assert!(rest.is_empty() && all.len() > 500, "{} plants", all.len());
        let (leaves, rows) = mapdraw::tint::leaves(&mut ssn, 290);
        assert_eq!(leaves.len(), 290 * rows * mapdraw::tint::LATES * 4);
        // how many are more red than green
        let red = |day: usize| {
            all.iter()
                .filter(|p| p[6] < 7)
                .filter(|p| {
                    let row = (day - 1) * rows + usize::from(p[4]);
                    let at = (row * mapdraw::tint::LATES + usize::from(p[5])) * 4;
                    leaves[at] > leaves[at + 1]
                })
                .count()
        };
        assert!(red(290) > 5 * red(196).max(1), "{} {}", red(196), red(290));
    }

    /// The highest ground of the map stands in the wind whatever side it comes from; the ground
    /// just under a rise, and a wood, are sheltered from that side.
    #[test]
    fn relief_and_woods_shelter_from_the_wind() {
        let cv = Cover::read(&dir(), None).unwrap();
        let n = cv.n;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let sky = Sky::load(&root).unwrap();
        let tall = crate::see::tree_heights(&root, &cv, &sky, 8.0).unwrap();
        let lee = |k: usize, from: f64| sheltered(&cv, &tall, k, from, 7.0);
        let top = (0..n * n)
            .max_by(|&a, &b| cv.e[a].total_cmp(&cv.e[b]))
            .unwrap();
        for from in [0.0, 90.0, 180.0, 270.0] {
            assert!(!lee(top, from), "wind from {from}");
        }
        // open ground two cells east of ground 20 m higher: sheltered from the west wind
        let under = (0..n * n)
            .find(|&k| k % n > 2 && !wooded(cv.v[k]) && cv.e[k - 2] > cv.e[k] + 0.02)
            .unwrap();
        assert!(lee(under, 270.0));
        let wood = (0..n * n).find(|&k| wooded(cv.v[k])).unwrap();
        assert!(lee(wood, 90.0));
    }

    /// Relief and trees hide the ground: a dense wood closes the view after 50 to 130 m (only
    /// steep slopes show above the trees), a summit shows far more ground.
    #[test]
    fn a_summit_sees_farther_than_a_wood() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let cv = Cover::read(&dir(), None).unwrap();
        let n = cv.n;
        let sky = Sky::load(&root).unwrap();
        let tall = crate::see::tree_heights(&root, &cv, &sky, 8.0).unwrap();
        // the cells seen, and the share of the ground seen between two distances (m)
        let sees = |k: usize, near: f64, far: f64| {
            let at = |c: usize| (c as f64 + 0.5) / PER_KM as f64;
            let (x, y) = (at(k % n), at(k / n));
            let s = crate::see::from(&root, &cv, &tall, (x, y), 20000.0, 2.0, 2.3).unwrap();
            assert_eq!(s.clear[k], 255);
            let d = |q: usize| (at(q % n) - x).hypot(at(q / n) - y) * 1000.0;
            let ring: Vec<usize> = (0..n * n)
                .filter(|&q| (near..far).contains(&d(q)))
                .collect();
            let seen = ring.iter().filter(|&&q| s.clear[q] > 0).count();
            let all = s.clear.iter().filter(|v| **v > 0).count();
            (all, seen as f64 / ring.len() as f64)
        };
        let top = (0..n * n)
            .max_by(|&a, &b| cv.e[a].total_cmp(&cv.e[b]))
            .unwrap();
        let inner = |c: usize| (50..n - 50).contains(&c);
        let wood = (0..n * n)
            .filter(|&k| wooded(cv.v[k]) && inner(k % n) && inner(k / n))
            .max_by_key(|&k| cv.vd[k])
            .unwrap();
        let ((a, open), (b, closed)) = (sees(top, 130.0, 300.0), sees(wood, 130.0, 300.0));
        assert!(open > 0.8 && closed < 0.2, "{open} {closed}");
        assert!(
            a > 3 * b && a < n * n / 2,
            "from the top {a}, from the wood {b}"
        );
    }

    /// What the user asked the map to hold (TRANSMISSION 509).
    #[test]
    fn it_holds_every_feature_asked_for() {
        let (st, ps) = (state(&dir()).unwrap(), places(&dir()).unwrap());
        for kind in [
            "glacier",
            "cave",
            "geothermal",
            "canyon",
            "gorge",
            "rapid",
            "portage",
            "way",
            "ridge",
            "lake",
        ] {
            assert!(ps.iter().any(|p| p["kind"] == kind), "no {kind}");
        }
        for (i, p) in ps.iter().enumerate() {
            assert_eq!(p["id"].as_u64(), Some(i as u64));
            let (x, y) = (p["x"].as_f64().unwrap(), p["y"].as_f64().unwrap());
            assert!(x >= st.x0 && x < st.x0 + st.km && y >= st.y0 && y < st.y0 + st.km);
            for l in p["links"].as_array().into_iter().flatten() {
                assert!((l.as_u64().unwrap() as usize) < ps.len());
            }
        }
    }

    /// The explorer starts on dry, gentle, open ground.
    #[test]
    fn the_start_can_be_stood_on() {
        let st = state(&dir()).unwrap();
        let cv = Cover::read(&dir(), None).unwrap();
        assert_eq!(cv.n as f64, st.km * PER_KM as f64);
        let k = cell_of(&cv, st.x, st.y).unwrap();
        assert_eq!(cv.w[k], 0, "in the water");
        assert_eq!(cv.g[k], cover::G_SOIL, "{}", cover::ground_name(cv.g[k]));
        assert_eq!(cv.cl.as_ref().map(|c| c[k]), Some(0), "on a cliff");
        assert!(slope(&cv, k) < 0.18, "slope {}", slope(&cv, k));
    }
}
