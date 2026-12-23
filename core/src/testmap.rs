//! The sandbox's fixed test map (GM6a, GM6d): a square of one world, kept in the repository
//! (`data/sandbox/testmap`, cut by `tools/sandbox/testmap.py`), its start state, and the hash of
//! both, so two launches can be shown to hold the same world.

use crate::mapdraw::{self, Cover, Opts, Season};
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
const PER_KM: usize = 50;
/// Metres a pixel of the whole map in one picture.
const WHOLE_MPP: f64 = 4.0;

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
    let p = dir.join("index.json");
    let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let v: Value = serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))?;
    v["places"]
        .as_array()
        .cloned()
        .ok_or_else(|| format!("{}: no places", p.display()))
}

/// The hash of the world state: every file of the map by name and bytes, then the state.
pub fn hash(dir: &Path, st: &State) -> Result<String, String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files: Vec<_> = rd.flatten().map(|e| e.file_name()).collect();
    files.sort();
    let mut h = FNV;
    for f in files {
        let name = f.to_string_lossy();
        if name == "state.json" || name == "hash.txt" {
            continue;
        }
        h = fnv(h, name.as_bytes());
        h = fnv(
            h,
            &std::fs::read(dir.join(&f)).map_err(|e| format!("{name}: {e}"))?,
        );
    }
    let s = serde_json::to_string(st).map_err(|e| e.to_string())?;
    Ok(format!("{:016x}", fnv(h, s.as_bytes())))
}

/// The code of the cell of a point (km from the world's corner), if it is on the map.
fn cell_of(cv: &Cover, x: f64, y: f64) -> Option<usize> {
    let c = |v: f64, o: f64| ((v - o) * PER_KM as f64).floor();
    let (i, j) = (c(x, cv.x0), c(y, cv.y0));
    let n = cv.n as f64;
    (i >= 0.0 && j >= 0.0 && i < n && j < n).then(|| j as usize * cv.n + i as usize)
}

/// Rise over run at a cell.
fn slope(cv: &Cover, k: usize) -> f64 {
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
        "plants": cover::veg_name(cv.v[k]),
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

/// Draws the map on a day of the year into `out`: `whole.webp`, then its sheets
/// `<column>_<row>.webp` at 1 m a pixel, each appearing only once it is complete.
pub fn draw(root: &Path, dir: &Path, out: &Path, day: f64) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let cv = Cover::read(dir, Some(&dir.join("index.json")))?;
    let ssn = Season::load(root, day)?;
    let save = |name: &str, px: usize, rgb: &[u8]| -> Result<(), String> {
        let tmp = out.join(format!("{name}.part"));
        mapdraw::write_webp(&tmp, px, px, rgb)?;
        std::fs::rename(&tmp, out.join(format!("{name}.webp"))).map_err(|e| format!("{name}: {e}"))
    };
    let opts = |mpp: f64, ground_symbols: bool, serial: bool| Opts {
        mpp,
        ground_symbols,
        labels: false,
        serial,
        js: false,
        paper: false,
    };
    let n = cv.n;
    let side = n as f64 / PER_KM as f64;
    if !out.join("whole.webp").exists() {
        let mut c = cv.crop(0, 0, n);
        let (rgb, px) = mapdraw::draw(&mut c, side, &opts(WHOLE_MPP, false, false), Some(&ssn));
        save("whole", px, &rgb)?;
    }
    let tc = SHEET_KM * PER_KM;
    let nt = n / tc;
    // from the middle of the map outwards
    let mut ids: Vec<(usize, usize)> = (0..nt * nt).map(|t| (t % nt, t / nt)).collect();
    ids.sort_by_key(|&(i, j)| (2 * i + 1).abs_diff(nt).pow(2) + (2 * j + 1).abs_diff(nt).pow(2));
    ids.retain(|(i, j)| !out.join(format!("{i}_{j}.webp")).exists());
    let done = crate::sites::par::par_map(&ids, |&(ti, tj)| {
        let m = (tc + 2 * MARGIN).min(n);
        let from = |t: usize| (t * tc).saturating_sub(MARGIN).min(n - m);
        let (i0, j0) = (from(ti), from(tj));
        let mut c = cv.crop(i0, j0, m);
        let km = m as f64 / PER_KM as f64;
        let (rgb, cpx) = mapdraw::draw(&mut c, km, &opts(1.0, true, true), Some(&ssn));
        let ppc = cpx / m;
        let (ox, oy, tp) = ((ti * tc - i0) * ppc, (tj * tc - j0) * ppc, tc * ppc);
        let mut buf = Vec::with_capacity(tp * tp * 3);
        for y in 0..tp {
            let s = ((oy + y) * cpx + ox) * 3;
            buf.extend_from_slice(&rgb[s..s + tp * 3]);
        }
        save(&format!("{ti}_{tj}"), tp, &buf)
    });
    done.into_iter().collect()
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
