//! The world sheet (M1 step 1): the whole continent at about 1 km per cell, ported from the
//! Biome Atlas prototype v71 (`genWorld` and `erode` in reference/prototypes/biomes.html).
//!
//! What it makes: relief from plate tectonics (mountain belts, massifs, volcanoes, plateaus),
//! the coast, large-scale erosion, rain with rain shadows, temperature, rivers and estuaries,
//! rock provinces, and for every land cell the weight of each landscape biome.
//!
//! Port rules (see .claude/rules/worldgen.md):
//! - Every random draw happens in the same order as in the Atlas, from the same stream:
//!   `rnd` (main), `rnd2` (plains, fold belts, tepuis) and `rnd3` (extra volcanism).
//!   Short-circuits (`a && rnd() < x`) and loop conditions that draw (`q < floor(R() * 3)`)
//!   are kept as they are, since they decide whether a draw happens.
//! - Grids the Atlas keeps in 32-bit arrays (`Float32Array`) are `Vec<f32>` here, and every
//!   value is computed in 64-bit before being stored, as JavaScript does.

use std::f64::consts::PI;

use super::biomes::Biome;
use super::js::{AtlasHeap, Stream, atan2, cos, exp, hypot, log10, pow, round, sin, smoothc, sqrt};
use super::noise::{fbm, h2, rid};
use super::v2::{self, smooth};

#[path = "provinces.rs"]
mod provinces;

/// The plate setting that shapes a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    /// An old shield: low domes and plateaus.
    Stable,
    /// A mountain belt, with a foreland basin beside it.
    Collision,
    /// An ocean plate diving under the coast: a coastal range and a line of volcanoes.
    Subduction,
    /// The ground pulling apart: a trench valley between raised shoulders.
    Rift,
}

impl Setting {
    pub fn name(self) -> &'static str {
        match self {
            Setting::Stable => "stable",
            Setting::Collision => "collision",
            Setting::Subduction => "subduction",
            Setting::Rift => "rift",
        }
    }

    pub fn from_name(s: &str) -> Option<Setting> {
        match s {
            "stable" => Some(Setting::Stable),
            "collision" => Some(Setting::Collision),
            "subduction" => Some(Setting::Subduction),
            "rift" => Some(Setting::Rift),
            _ => None,
        }
    }
}

/// The season a rain front comes most in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Season {
    Winter,
    Spring,
    Summer,
    Autumn,
}

/// A rain front (code field F, Proposed 11 Dec): where it comes from, its share of the year's
/// rain, and the seasons it comes most in (none: all year). Several seasons from 21 Dec (user:
/// winter and spring, for example); the generator does not read the seasons yet (live weather).
#[derive(Clone, Debug)]
pub struct Front {
    /// The direction it comes from, degrees clockwise from north (270 = from the west).
    pub from_deg: f64,
    /// Its share of the rain, the shares adding up to 1.
    pub share: f64,
    pub seasons: Vec<Season>,
}

/// The 16 compass points, as the code writes them, and their bearings.
const COMPASS: [(&str, f64); 16] = [
    ("N", 0.0),
    ("NNE", 22.5),
    ("NE", 45.0),
    ("ENE", 67.5),
    ("E", 90.0),
    ("ESE", 112.5),
    ("SE", 135.0),
    ("SSE", 157.5),
    ("S", 180.0),
    ("SSW", 202.5),
    ("SW", 225.0),
    ("WSW", 247.5),
    ("W", 270.0),
    ("WNW", 292.5),
    ("NW", 315.0),
    ("NNW", 337.5),
];

/// Reads the rain fronts of field F, e.g. `W70+S30w` or `W70+S30wp`: compass point, share, and
/// optional season letters (w winter, p spring, s summer, a autumn), each once, not all four
/// (that is all year: no letter).
fn parse_fronts(code: &str, v: &str) -> Result<Vec<Front>, String> {
    let mut out = Vec::new();
    for tok in v.split('+') {
        let dir: String = tok.chars().take_while(char::is_ascii_uppercase).collect();
        let rest = &tok[dir.len()..];
        let num: String = rest
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let tail = &rest[num.len()..];
        let from_deg = COMPASS
            .iter()
            .find(|(n, _)| *n == dir)
            .map(|&(_, d)| d)
            .ok_or(format!("{code}: F: unknown direction {dir:?}"))?;
        let share = num
            .parse::<f64>()
            .ok()
            .filter(|&w| w > 0.0 && w <= 100.0)
            .ok_or(format!(
                "{code}: F: {tok} needs a share (over 0, up to 100)"
            ))?;
        let mut seasons = Vec::new();
        for c in tail.chars() {
            let s = match c {
                'w' => Season::Winter,
                'p' => Season::Spring,
                's' => Season::Summer,
                'a' => Season::Autumn,
                _ => return Err(format!("{code}: F: unknown season {tail:?}")),
            };
            if seasons.contains(&s) {
                return Err(format!("{code}: F: a season twice in {tok}"));
            }
            seasons.push(s);
        }
        if seasons.len() == 4 {
            return Err(format!(
                "{code}: F: all four seasons in {tok}: write none (all year)"
            ));
        }
        out.push(Front {
            from_deg,
            share,
            seasons,
        });
    }
    let total: f64 = out.iter().map(|f| f.share).sum();
    for f in &mut out {
        f.share /= total;
    }
    Ok(out)
}

/// Sea side bits of [`WorldSettings::sea_sides`].
pub const SEA_N: u8 = 1;
pub const SEA_E: u8 = 2;
pub const SEA_S: u8 = 4;
pub const SEA_W: u8 = 8;

/// What a world is built from: the Atlas world settings (its sheet code without the tile part).
#[derive(Clone, Debug)]
pub struct WorldSettings {
    /// Side of the world, km (S).
    pub size_km: f64,
    /// Relief strength (R): about the height of the highest ranges, km.
    pub relief: f64,
    /// Base temperature, °C (T).
    pub t0: f64,
    /// Base yearly rain, mm (P).
    pub p0: f64,
    /// A sea on at least one side (C).
    pub coast: bool,
    /// The sides the sea lies on (C): bits [`SEA_N`], [`SEA_E`], [`SEA_S`], [`SEA_W`]. Up to
    /// version 3, C1 is a sea on the west; from version 4 (user, 18 Dec) C lists 0 to 3 sides by
    /// letter (`C0`, `CW`, `CNE`, `CNWS`): never four, a world is not an island.
    pub sea_sides: u8,
    /// World seed (W).
    pub seed: f64,
    /// Plate setting (A), or None for "auto": drawn from the seed. From G6, the first
    /// province's.
    pub setting: Option<Setting>,
    /// G6 tectonic provinces (A, `+` between them, each a setting or `random`): empty for
    /// `Aauto`, where the seed draws how many (from the size) and which.
    pub provinces: Vec<Option<Setting>>,
    /// Diversity (D), 0..1: from a uniform world to a mosaic.
    pub diversity: f64,
    /// Generator version (G). Absent in the Atlas notation, which means 1 (the Atlas port).
    pub version: u32,
    /// Age diversity (Y), 0..1, from version 2: 0 all ranges share the setting's age, 1 young
    /// and sharp ranges stand beside old, worn ones. Required in version 2 codes.
    pub age_diversity: f64,
    /// Rain fronts (F, optional, from version 2). Empty: the rain comes with the west wind
    /// alone, as in every code written before F.
    pub fronts: Vec<Front>,
}

/// The world sizes a code may ask for, km (smallest, largest).
pub const SIZE_KM: (f64, f64) = (10.0, 1000.0);

impl WorldSettings {
    /// Reads the Atlas notation, for example `S100_R3_T10_P900_C1_W1_Acollision_D0.85`,
    /// optionally with a generator version in front: `G2_S100_...`. No G means version 1.
    /// Version 2 adds the age diversity: `G2_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5`.
    pub fn parse(code: &str) -> Result<WorldSettings, String> {
        let mut parts = std::collections::HashMap::new();
        for part in code.trim().split('_') {
            if part.len() > 1 {
                let (k, v) = part.split_at(1);
                parts.insert(k.to_string(), v.to_string());
            }
        }
        let num = |k: &str| -> Result<f64, String> {
            parts
                .get(k)
                .ok_or(format!("{code}: {k} is missing"))?
                .parse::<f64>()
                .map_err(|_| format!("{code}: {k} is not a number"))
        };
        let set = parts.get("A").ok_or(format!("{code}: A is missing"))?;
        let version = match parts.get("G") {
            None => 1,
            Some(v) => v
                .parse::<u32>()
                .ok()
                .filter(|v| (1..=super::GENERATOR_VERSION).contains(v))
                .ok_or(format!("{code}: unknown generator version G{v}"))?,
        };
        let one = |v: &str| -> Result<Option<Setting>, String> {
            if v == "auto" {
                Ok(None)
            } else {
                Ok(Some(
                    Setting::from_name(v).ok_or(format!("{code}: unknown setting {v}"))?,
                ))
            }
        };
        // G6: one to six provinces, `+` between them, `random` (or `auto` in a list) for a
        // province whose setting the seed picks
        let provinces = if version >= 6 && set != "auto" {
            let list = set
                .split('+')
                .map(|v| one(if v == "random" { "auto" } else { v }))
                .collect::<Result<Vec<_>, _>>()?;
            if list.len() > 6 {
                return Err(format!("{code}: at most six tectonic provinces"));
            }
            list
        } else {
            Vec::new()
        };
        let setting = if version >= 6 {
            provinces.first().copied().flatten()
        } else {
            one(set)?
        };
        let age_diversity = if version >= 2 { num("Y")? } else { 0.0 };
        let fronts = match parts.get("F") {
            None => Vec::new(),
            Some(_) if version < 2 => return Err(format!("{code}: F needs version 2 or later")),
            Some(v) => parse_fronts(code, v)?,
        };
        // every value within its allowed range (code review, 15 Dec): world codes come from
        // players and, later, from other machines; a NaN, an infinity or a huge size must be
        // refused here, not break the generator
        let ranged = |k: &str, lo: f64, hi: f64| -> Result<f64, String> {
            let v = num(k)?;
            if v.is_finite() && (lo..=hi).contains(&v) {
                Ok(v)
            } else {
                Err(format!("{code}: {k} must be between {lo} and {hi}"))
            }
        };
        let age_diversity = if version >= 2 {
            ranged("Y", 0.0, 1.0)?
        } else {
            age_diversity
        };
        let sea_sides = match parts.get("C").map(String::as_str) {
            None => return Err(format!("{code}: C is missing")),
            Some("0") => 0,
            Some("1") => SEA_W,
            Some(v) if version >= 4 => {
                let mut b = 0u8;
                for c in v.chars() {
                    let bit = match c {
                        'N' => SEA_N,
                        'E' => SEA_E,
                        'S' => SEA_S,
                        'W' => SEA_W,
                        _ => return Err(format!("{code}: C takes 0 or the sea sides N, E, S, W")),
                    };
                    if b & bit != 0 {
                        return Err(format!("{code}: C names a side twice"));
                    }
                    b |= bit;
                }
                if b.count_ones() > 3 {
                    return Err(format!(
                        "{code}: at most three sea sides (a world is not an island)"
                    ));
                }
                b
            }
            Some(_) => return Err(format!("{code}: C must be 0 or 1")),
        };
        Ok(WorldSettings {
            version,
            age_diversity,
            fronts,
            size_km: ranged("S", SIZE_KM.0, SIZE_KM.1)?,
            relief: ranged("R", 0.0, 5.0)?,
            t0: ranged("T", -30.0, 40.0)?,
            p0: ranged("P", 10.0, 6000.0)?,
            coast: sea_sides != 0,
            sea_sides,
            seed: ranged("W", -1e9, 1e9)?,
            setting,
            provinces,
            diversity: ranged("D", 0.0, 1.0)?,
        })
    }
}

/// One volcanic edifice (a cone, a stratovolcano, a shield, a caldera, or a dome that
/// raises a volcanic plateau).
#[derive(Clone, Debug)]
pub struct Edifice {
    pub kind: EdificeKind,
    pub x: f64,
    pub y: f64,
    pub h: f64,
    pub r: f64,
    pub r2: f64,
    pub angle: f64,
    /// 0 active, 1 dormant, 2 extinct.
    pub age: usize,
    pub flat: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdificeKind {
    Strato,
    Cone,
    Shield,
    Caldera,
    Dome,
}

/// The world sheet: grids of N × N cells, row by row (cell k = j * N + i), plus a summary.
pub struct World {
    pub n: usize,
    /// km per cell.
    pub kmpp: f64,
    /// Height, km (sea cells are below 0).
    pub e: Vec<f32>,
    /// 1 where the cell is sea.
    pub sea: Vec<u8>,
    /// Mean temperature, °C.
    pub t: Vec<f32>,
    /// Yearly rain, mm.
    pub p: Vec<f32>,
    /// Sun exposure added to the temperature, °C (south faces warmer).
    pub asp: Vec<f32>,
    /// Water gathered by each cell (drainage area weighted by rain).
    pub acc: Vec<f32>,
    /// The cell each cell drains to, or -1.
    pub down: Vec<i32>,
    /// Rock: 0 crystalline, 1 limestone, 2 soft, 3 volcanic.
    pub lith: Vec<u8>,
    /// Lakes (v2): 1 fresh, 2 salt, 0 none. Always 0 in v1.
    pub lake: Vec<u8>,
    /// Structural grain (v2): direction mountain structures run, radians 0..π (0 = east,
    /// toward south as rows go down). For the detail maps: crests follow it. 0 in v1.
    pub grain: Vec<f32>,
    /// How clear the grain is (v2), 0..1: below about 0.3, follow drainage and slope instead.
    pub grain_k: Vec<f32>,
    /// v2: the direction rock structures run (radians, as `grain`), from the tectonics: the
    /// main axis, belts, massifs and fold belt, with a little of the slope fabric (`grain`) and a
    /// little randomness. Used by the global pass and the detail maps.
    pub strike: Vec<f32>,
    /// v2: how clear the strike is, 0 to 1.
    pub strike_k: Vec<f32>,
    /// Age of the relief (v2): 0 young and sharp, 1 old and worn. For the detail maps.
    pub age: Vec<f32>,
    /// Ice of the last cold age (v2), 0..1: where valleys are U-shaped (cirques, troughs).
    pub ice: Vec<f32>,
    /// Height of volcanoes above the ground, km.
    pub vh: Vec<f32>,
    /// Biome weights: for cell k and candidate c, `w[k * cand.len() + c]`; each land cell sums to 1.
    pub w: Vec<f32>,
    /// The biomes this world can have, in table order (ids).
    pub cand: Vec<String>,
    /// The 20 m ground texture of each candidate, in cand order: (share with no noise, share
    /// balanced, bump height m), shares 0 to 1 (the rest is slope-weighted).
    pub cand_tex: Vec<(f64, f64, f64)>,
    /// Total weight of each candidate over the land, in cand order.
    pub area: Vec<f64>,
    /// River threshold: cells with more water than this are rivers.
    pub acc_t: f64,
    /// The main setting (from G6, the first province's).
    pub setting: Setting,
    /// G6: every tectonic province's setting, the main one first (before G6, the setting
    /// alone).
    pub provinces: Vec<Setting>,
    /// G6: the province each cell lies in (index into `provinces`); empty before G6.
    pub prov: Vec<u8>,
    /// Names of the volcanic provinces.
    pub volc: Vec<&'static str>,
    pub edifices: Vec<Edifice>,
    /// Main structural trend, radians.
    pub trend: f64,
    /// Generator version of the code that built this world.
    pub version: u32,
    /// Rivers from beyond the map (v3, user 7 Dec): entry cell (one in from the edge),
    /// catchment beyond the map (km²) and discharge index (km² × m of runoff a year).
    pub inflow: Vec<(usize, f64, f64)>,
    /// The seasons of the rain (v8); none before.
    pub seasons: Option<super::seasons::Seasons>,
}

struct Belt {
    x: f64,
    y: f64,
    a: f64,
    w: f64,
    l: f64,
    h: f64,
    /// v2: how the belt bends along its length (see `Bend`).
    bend: Bend,
    /// v2: 0 young, 1 old.
    age: f64,
}

/// v2: a sideways offset along a structure's length, so belts, massifs and the rift axis
/// curve and wander instead of running straight. All zero in v1.
#[derive(Clone, Copy, Default)]
struct Bend {
    /// Wander: amplitude of a slow noise offset, km.
    amp: f64,
    /// Wavelength of the wander, km.
    wl: f64,
    /// Arc: offset grows as curv * u² / len (km); sign gives the side.
    curv: f64,
    len: f64,
    seed: f64,
}

impl Bend {
    fn at(&self, u: f64) -> f64 {
        if self.amp == 0.0 && self.curv == 0.0 {
            return 0.0;
        }
        self.amp * (fbm(u / self.wl, 0.37, self.seed, 2) - 0.5) * 2.0 + self.curv * u * u / self.len
    }
    /// Angle of the bent line at u, relative to the straight direction.
    fn turn(&self, u: f64) -> f64 {
        libm::atan((self.at(u + 1.0) - self.at(u - 1.0)) / 2.0)
    }
}

struct Massif {
    x: f64,
    y: f64,
    ang: f64,
    a: f64,
    b: f64,
    h: f64,
    ov: bool,
    /// v2: bend of an elongated massif (zero for ovoid ones and in v1).
    bend: Bend,
    /// v2: 0 young, 1 old.
    age: f64,
}

enum Singular {
    Inselberg { x: f64, y: f64, r: f64, h: f64 },
    Scarp { x: f64, y: f64, ang: f64, h: f64 },
}

/// v2: a raised plateau (see `plateau_k` in `generate`).
struct Plateau {
    /// Height added, km.
    h: f64,
    /// How far it reaches from the range, km.
    depth: f64,
    /// Half its length along the range, km.
    len: f64,
    /// Which side of the axis (+1 or -1).
    side: f64,
}

struct Fold {
    c: f64,
    w: f64,
    lam: f64,
    h: f64,
}

struct Tepui {
    x: f64,
    y: f64,
    r: f64,
    h: f64,
    s: f64,
}

const YOUTH: [f64; 3] = [1.0, 0.55, 0.12];

/// Builds the world sheet. `biomes` is the Atlas biome table (data/game/world/atlas_biomes.json).
/// The rain factor of the fronts (code field F): each front's air followed across the map
/// from its own side, fanned over ±15° (shares ¼, ½, ¼: a front's track wanders), the fronts
/// added by share. Returns the factor alone and the factor with the drying inland
/// (`inland_k` over the whole way across, as the west wind's `x / side`). Air that comes in
/// over land carries 85% of a full load (Proposed).
fn fronts_rain(
    fronts: &[Front],
    e: &[f32],
    sea: &[u8],
    n: usize,
    kmpp: f64,
    inland_k: f64,
    r5: Option<&v2::Rain5>,
) -> (Vec<f64>, Vec<f64>) {
    let (mut m, mut mi) = (vec![0.0f64; n * n], vec![0.0f64; n * n]);
    for f in fronts {
        for (turn, w) in [(-15.0, 0.25), (0.0, 0.5), (15.0, 0.25)] {
            let b = (f.from_deg + turn).to_radians();
            // it blows away from where it comes from (x east, y south)
            let (ax, ay) = (-b.sin(), b.cos());
            let (mf, u) = super::v2::moisture_dirv(e, sea, n, kmpp, ax, ay, 0.85, r5);
            for k in 0..n * n {
                m[k] += f.share * w * mf[k];
                mi[k] += f.share * w * mf[k] * (1.0 - inland_k * u[k]);
            }
        }
    }
    (m, mi)
}

pub fn generate(ws: &WorldSettings, biomes: &[Biome]) -> World {
    let s = ws.size_km;
    let n = if s <= 400.0 { s as usize } else { 400 };
    let nf = n as f64;
    let kmpp = s / nf;
    let sd = ws.seed * 101.0;
    let r = ws.relief;
    let coast = ws.coast;
    // G6 (user, 21 Dec): tectonic provinces with structures of real size; the frame's warps
    // and broad swells follow a scale near 100 km that grows slowly with the world (before G6,
    // the side)
    let g6 = ws.version >= 6;
    let sw = if g6 {
        100.0 * pow(s.max(100.0) / 100.0, 0.35)
    } else {
        s
    };
    // ---- generator v4 (user, 18 Dec): the sea on 0 to 3 sides, reaching at most a quarter of
    // the side inland. The sheet's structures are drawn in a frame turned so that the main sea
    // side lies west, where the coast-following structures were made (a subduction range along
    // the coast, a rift's gulf); each cell reads that frame (`to_frame`), and what carries a
    // direction or a position (strike, volcanoes, trend) is turned back at the end. The wind
    // and the rain are worked on the map itself, so they keep their own directions.
    let v4 = ws.version >= 4;
    // generator v5 (user, 20 Dec): two layers of air, held water capped by height, the
    // wettest band part way up the slopes, air slipping round peaks and through gaps
    // (`v2::Rain5`); the rain no longer grows with height by itself
    let r5 = (ws.version >= 5).then(|| v2::Rain5::new(ws.t0, sd));
    let alt = |e2: f64| if r5.is_some() { 1.0 } else { 1.0 + 0.5 * e2 };
    let mut rnd5 = Stream::new(sd + 3454.0);
    let real_sides: Vec<u8> = [SEA_W, SEA_N, SEA_E, SEA_S]
        .into_iter()
        .filter(|b| ws.sea_sides & b != 0)
        .collect();
    // quarter turns: 0 main sea west, 1 north, 2 east, 3 south
    let rot: u8 = if v4 && !real_sides.is_empty() {
        let main = real_sides
            [((rnd5.next() * real_sides.len() as f64) as usize).min(real_sides.len() - 1)];
        match main {
            SEA_W => 0,
            SEA_N => 1,
            SEA_E => 2,
            _ => 3,
        }
    } else {
        0
    };
    let to_frame = move |x: f64, y: f64| -> (f64, f64) {
        match rot {
            1 => (y, s - x),
            2 => (s - x, s - y),
            3 => (s - y, x),
            _ => (x, y),
        }
    };
    let from_frame = move |x: f64, y: f64| -> (f64, f64) {
        match rot {
            1 => (s - y, x),
            2 => (s - x, s - y),
            3 => (y, s - x),
            _ => (x, y),
        }
    };
    // each sea side in the frame (0 west, 1 north, 2 east, 3 south), with how far its shore
    // stands from the edge before its bays (6 to 18% of the side)
    let frame_seas: Vec<(u8, f64)> = real_sides
        .iter()
        .map(|&b| {
            let (mx, my) = match b {
                SEA_W => (0.0, 0.5 * s),
                SEA_N => (0.5 * s, 0.0),
                SEA_E => (s, 0.5 * s),
                _ => (0.5 * s, s),
            };
            let (fx, fy) = to_frame(mx, my);
            let side = if fx < 0.25 * s {
                0
            } else if fy < 0.25 * s {
                1
            } else if fx > 0.75 * s {
                2
            } else {
                3
            };
            (side, (0.06 + 0.12 * rnd5.next()) * s)
        })
        .collect();
    let k_scale = 1.0; // the Atlas's K: a game km is a real km
    let lat = s * k_scale * 0.0075;
    let inland_k = if coast {
        (s * k_scale / 1200.0).min(0.35)
    } else {
        (s * k_scale / 900.0).min(0.45)
    };
    let spread = (s * k_scale / 3000.0).min(1.0);
    let nn = n * n;
    let mut e_grid = vec![0f32; nn];
    let mut vh_grid = vec![0f32; nn];
    let mut vy_grid = vec![0f32; nn];
    let mut vc_grid = vec![0f32; nn];
    let mut asp = vec![0f32; nn];
    let mut sea = vec![0u8; nn];
    let mut t_grid = vec![0f32; nn];
    let mut p_grid = vec![0f32; nn];
    let mut dsea = vec![0f32; nn];

    // ---- relief from tectonics ----
    let mut rnd = Stream::new(sd * 7919.0 + s);
    let mut trend1 = rnd.next() * PI;
    let trend2 = {
        let a = 0.6 + 0.6 * rnd.next();
        let sign = if rnd.next() < 0.5 { 1.0 } else { -1.0 };
        trend1 + a * sign
    };
    let sz = pow(s / 100.0, 0.6);
    let dv = ws.diversity;
    let setting = match ws.setting {
        Some(set) => set,
        None => {
            const PICK: [Setting; 7] = [
                Setting::Stable,
                Setting::Collision,
                Setting::Collision,
                Setting::Collision,
                Setting::Subduction,
                Setting::Subduction,
                Setting::Rift,
            ];
            PICK[(rnd.next() * 7.0).floor() as usize]
        }
    };
    if setting == Setting::Subduction && coast {
        trend1 = PI / 2.0 + (rnd.next() - 0.5) * 0.25; // the range follows the coast
    }
    // ---- generator v2: every new draw comes from its own stream, so v1 worlds keep theirs ----
    let v2 = ws.version >= 2;
    let mut rnd4 = Stream::new(sd * 7919.0 + s + 5.0);
    if v2 && setting == Setting::Rift && coast && rnd4.next() < 0.75 {
        trend1 = (rnd4.next() - 0.5) * 1.2; // a rift that reaches the coast, so the sea runs in
    }
    // the tectonic axis wanders and arcs instead of running straight
    let ax_bend = if v2 {
        Bend {
            amp: (0.06 + 0.08 * rnd4.next()) * s,
            wl: 0.4 * s,
            curv: (rnd4.next() - 0.5) * 0.8,
            len: s,
            seed: sd + 300.0,
        }
    } else {
        Bend::default()
    };
    let tc = cos(trend1);
    let ts = sin(trend1);
    let ax_x = if setting == Setting::Subduction {
        0.28 * s
    } else {
        (0.4 + 0.3 * rnd.next()) * s
    };
    let ax_y = (0.3 + 0.4 * rnd.next()) * s;
    // v4 (user, 18 Dec): the tectonic axis is not held to the middle of the map. A coastal
    // range stands 15 to 45% of the side from the coast; any other axis runs anywhere across
    // the map, even just past an edge, so the main range can follow a border, be cut by it, or
    // show only its foothills. Drawn after the older draws, so G2 and G3 keep theirs.
    let (ax_x, ax_y) = if !v4 {
        (ax_x, ax_y)
    } else if setting == Setting::Subduction {
        (
            (0.15 + 0.3 * rnd5.next()) * s,
            (0.3 + 0.4 * rnd5.next()) * s,
        )
    } else {
        let d = (rnd5.next() - 0.5) * 1.1 * s; // across the axis
        let u = (rnd5.next() - 0.5) * 0.3 * s; // along it
        (0.5 * s + u * tc - d * ts, 0.5 * s + u * ts + d * tc)
    };
    let basin_side = if rnd.next() < 0.5 { 1.0 } else { -1.0 };
    let arc_off = 0.13 * s;
    let along_ax = |x: f64, y: f64| (x - ax_x) * tc + (y - ax_y) * ts;
    // v2: one large, smooth bend of the whole tectonic frame (oroclines): ranges, rifts, the
    // coast and the volcano lines all bend together across the map
    let big_warp = |x: f64, y: f64| -> (f64, f64) {
        if !v2 {
            return (0.0, 0.0);
        }
        let f = 0.9 * sw;
        (
            0.4 * sw * (fbm(x / f, y / f, sd + 305.0, 2) - 0.5),
            0.4 * sw * (fbm(x / f + 13.0, y / f, sd + 306.0, 2) - 0.5),
        )
    };
    // v2: sideways offset of the axis at u: the wander, plus for a rift a staircase of
    // segments that step sideways (en echelon basins joined by transfer zones)
    let ax_off = |u: f64| -> f64 {
        if !v2 {
            return 0.0;
        }
        let mut o = ax_bend.at(u);
        if setting != Setting::Stable {
            // rift: short, strongly offset segments; ranges: longer, milder ones
            let (seg, step) = if setting == Setting::Rift {
                (0.22, 0.09)
            } else {
                (0.3, 0.035)
            };
            let t = u / (seg * s) + 0.37;
            let i0 = t.floor();
            let f = smoothc(0.3, 0.7, t - i0);
            let o0 = h2(i0, 3.0, sd + 325.0) - 0.5;
            let o1 = h2(i0 + 1.0, 3.0, sd + 325.0) - 0.5;
            o += (o0 + (o1 - o0) * f) * step * s;
        }
        o
    };
    let across_ax = |x: f64, y: f64| {
        let a = -(x - ax_x) * ts + (y - ax_y) * tc;
        if v2 { a - ax_off(along_ax(x, y)) } else { a }
    };
    // v2 rift: the trench's width varies along its length
    let rift_w = |l: f64| {
        if v2 {
            0.7 + 0.6 * fbm(l / (0.25 * s), 1.7, sd + 320.0, 2)
        } else {
            1.0
        }
    };
    // v2 rift: which part of the trench floor is under water (0..1). A rift that runs toward the
    // coast lets the sea in from its shore end (a gulf); a rift parallel to the coast, or
    // landlocked, holds lakes away from the map border.
    let gulf_end = if tc.abs() > 0.3 {
        if tc > 0.0 { -1.0 } else { 1.0 }
    } else if v2 && setting == Setting::Rift && rnd4.next() < 0.5 {
        -1.0
    } else {
        1.0
    };
    let gulf_reach = if v2 && setting == Setting::Rift {
        (rnd4.next() - 0.5) * 0.6 * s
    } else {
        0.0
    };
    let flood = |x: f64, y: f64| -> f64 {
        let l = along_ax(x, y);
        if coast && tc.abs() > 0.5 {
            smoothc(gulf_reach - 0.04 * s, gulf_reach + 0.04 * s, l * gulf_end)
                * (0.75 + 0.5 * fbm(l / (0.12 * s), 5.3, sd + 323.0, 2))
        } else {
            let edge = x.min(y).min(s - x).min(s - y);
            smoothc(0.55, 0.65, fbm(l / (0.15 * s), 6.7, sd + 324.0, 2))
                * smoothc(0.04 * s, 0.1 * s, edge)
        }
    };
    // ground that sinks (0..1) with the setting
    let sink = |x: f64, y: f64| -> f64 {
        let a = across_ax(x, y);
        let l = along_ax(x, y).abs();
        let fade = smoothc(0.7 * s, 0.45 * s, l);
        match setting {
            Setting::Collision => fade * exp(-pow((a - basin_side * 0.16 * s) / (0.07 * s), 2.0)),
            Setting::Rift => {
                let w = rift_w(along_ax(x, y));
                fade * smoothc(0.045 * s * w, 0.02 * s * w, a.abs())
            }
            Setting::Subduction => smoothc(0.1 * s, 0.22 * s, a) * 0.6,
            Setting::Stable => 0.0,
        }
    };
    // raised shoulders of a rift
    let shoulder = |x: f64, y: f64| -> f64 {
        if setting != Setting::Rift {
            return 0.0;
        }
        let ac = across_ax(x, y);
        let a = ac.abs();
        let l = along_ax(x, y);
        // v2: a half-graben: one shoulder stands higher, and the high side swaps along the
        // trench; the shoulders break into segments
        let side = if v2 {
            let pol = smoothc(0.35, 0.65, fbm(l / (0.3 * s), 2.9, sd + 321.0, 2));
            let pol = if ac > 0.0 { pol } else { 1.0 - pol };
            (0.3 + 1.1 * pol) * (0.55 + 0.6 * fbm(l / (0.08 * s), 4.1, sd + 322.0, 2))
        } else {
            1.0
        };
        side * smoothc(0.7 * s, 0.45 * s, l.abs())
            * exp(-pow((a - 0.07 * s * rift_w(l)) / (0.04 * s), 2.0))
    };

    // ---- volcanism ----
    let p_v = match setting {
        Setting::Stable => 0.03,
        Setting::Collision => 0.1,
        Setting::Subduction => 0.75,
        Setting::Rift => 0.6,
    };
    let p_world = 1.0 - pow(1.0 - p_v, pow(s * s / 1e4, 0.6));
    let mut eds: Vec<Edifice> = Vec::new();
    let mut vpn: Vec<&'static str> = Vec::new();
    let n_vp = if rnd.next() < p_world {
        1 + (rnd.next() * (s / 250.0).min(4.0)).floor() as usize
    } else {
        0
    };
    let sty: Vec<(&'static str, f64)> = match setting {
        Setting::Subduction => vec![
            ("arc", 0.5),
            ("single", 0.25),
            ("plateau", if s >= 300.0 { 0.3 } else { 0.0 }),
            ("caldera", 0.1),
        ],
        Setting::Rift => vec![("field", 0.45), ("single", 0.3), ("caldera", 0.25)],
        Setting::Collision => vec![("field", 0.55), ("single", 0.3), ("caldera", 0.15)],
        Setting::Stable => vec![("traps", 0.4), ("shield", 0.3), ("field", 0.3)],
    };
    let on_ax = |u: f64, v: f64| {
        let v = v + ax_off(u);
        (ax_x + u * tc - v * ts, ax_y + u * ts + v * tc)
    };
    let ctx = VolcCtx {
        s,
        setting,
        arc_off,
        trend1,
        on_ax: &on_ax,
        origin: (0.0, 0.0),
    };
    for _ in 0..n_vp {
        add_province(&ctx, &sty, &mut rnd, &mut eds, &mut vpn);
    }
    // a second chance of a province over a subduction or a rift, on its own stream
    let mut rnd3 = Stream::new(sd * 7919.0 + s + 3.0);
    let p_extra = match setting {
        Setting::Subduction => 0.55,
        Setting::Rift => 0.45,
        Setting::Collision => 0.1,
        Setting::Stable => 0.03,
    };
    if rnd3.next() < p_extra * (pow(s * s / 1e4, 0.4) / 3.0).min(1.0) {
        add_province(&ctx, &sty, &mut rnd3, &mut eds, &mut vpn);
    }
    if v2 {
        // the ground is drawn from warped positions; move volcanoes so they stay on their line
        for g in eds.iter_mut() {
            let (dx, dy) = big_warp(g.x, g.y);
            g.x -= dx;
            g.y -= dy;
        }
    }

    // v2: age of the ranges. The setting gives the usual age (an active collision is young, an
    // old shield old); the age diversity spreads the other ranges around it.
    let base_age = match setting {
        Setting::Collision => 0.15,
        Setting::Subduction => 0.1,
        Setting::Rift => 0.35,
        Setting::Stable => 0.8,
    };
    let yd = ws.age_diversity;
    let spread_age = |a: f64, w: f64, u: f64| (a + yd * w * (2.0 * u - 1.0)).clamp(0.0, 1.0);
    // height of a range of age a, relative to one of the setting's usual age
    let age_h = |a: f64| (1.0 - 0.7 * a) / (1.0 - 0.7 * base_age);

    // ---- belts and massifs ----
    let n_b = match setting {
        Setting::Stable | Setting::Rift => 0,
        _ => 1 + (s / 350.0).floor() as usize + usize::from(rnd.next() < 0.5 * dv),
    };
    let mut belts = Vec::new();
    for bq in 0..n_b {
        let ba = if bq == 1 {
            trend2
        } else {
            trend1 + (rnd.next() - 0.5) * 0.3
        };
        let x = if bq > 0 {
            (0.35 + 0.5 * rnd.next()) * s
        } else {
            ax_x
        };
        let y = if bq > 0 {
            (0.2 + 0.6 * rnd.next()) * s
        } else {
            ax_y
        };
        // v4: a side belt can lie anywhere, partly past the map's edges
        let (x, y) = if v4 && bq > 0 {
            (
                (-0.1 + 1.2 * rnd5.next()) * s,
                (-0.1 + 1.2 * rnd5.next()) * s,
            )
        } else {
            (x, y)
        };
        let a = if bq > 0 { ba } else { trend1 };
        let w = (0.06 + 0.05 * rnd.next()) * s;
        let l = (0.7 + 0.6 * rnd.next()) * s;
        let h = if bq > 0 { 0.55 + 0.3 * rnd.next() } else { 1.0 };
        let bend = if !v2 {
            Bend::default()
        } else if bq == 0 {
            ax_bend // the main belt lies on the axis
        } else {
            Bend {
                amp: (0.03 + 0.05 * rnd4.next()) * s,
                wl: 0.35 * s,
                curv: (rnd4.next() - 0.5) * 0.8,
                len: l,
                seed: sd + 330.0 + bq as f64,
            }
        };
        let age = if v2 && bq > 0 {
            spread_age(base_age, 0.8, rnd4.next())
        } else {
            base_age
        };
        belts.push(Belt {
            x,
            y,
            a,
            w,
            l,
            h,
            bend,
            age,
        });
    }
    let n_m = match setting {
        Setting::Stable => (2.0 + round(s / 80.0)).min(20.0),
        Setting::Rift => (2.0 + round(s / 60.0)).min(30.0),
        _ => (4.0 + round(s / 25.0)).min(70.0),
    } as usize;
    let mut massifs = Vec::new();
    for q in 0..n_m {
        let mut ovoid = rnd.next() < 0.35;
        let r_tr = rnd.next();
        // v2: the bent line the massif lies along, and where on it
        let mut follow: Option<(Bend, f64)> = None;
        let mut belt_age: Option<f64> = None;
        let mut tr = if r_tr < 0.65 {
            trend1
        } else if rnd.next() < 0.75 {
            trend2
        } else {
            rnd.next() * PI
        };
        let len = (12.0 + 38.0 * rnd.next()) * sz * if q == 0 { 1.5 } else { 1.0 };
        let (mut px0, mut py0);
        if !belts.is_empty() && rnd.next() < 0.8 {
            let bt = &belts[(rnd.next() * belts.len() as f64).floor() as usize];
            belt_age = Some(bt.age);
            let u0 = (rnd.next() - 0.5) * bt.l;
            let v0 = (rnd.next() - 0.5) * 2.0 * bt.w;
            px0 = bt.x + u0 * cos(bt.a) - v0 * sin(bt.a);
            py0 = bt.y + u0 * sin(bt.a) + v0 * cos(bt.a);
            if v2 {
                let off = bt.bend.at(u0);
                px0 -= off * sin(bt.a);
                py0 += off * cos(bt.a);
            }
            if rnd.next() < 0.5 {
                tr = bt.a + (rnd.next() - 0.5) * 0.3;
                follow = Some((bt.bend, u0));
            }
        } else {
            px0 = (0.18 + 0.8 * rnd.next()) * s;
            py0 = rnd.next() * s;
            if v4 {
                // v4: a lone massif can stand anywhere, cut by the map's edge too
                px0 = (-0.1 + 1.2 * rnd5.next()) * s;
                py0 = (-0.1 + 1.2 * rnd5.next()) * s;
            }
        }
        // v4: the biggest massif stays on the map, so the world reaches its height (R) even when
        // its range runs along or past an edge: another place along its belt, else pulled in
        if v4 && q == 0 && setting != Setting::Rift {
            let on_map = |x: f64, y: f64| x.min(y) >= 0.12 * s && x.max(y) <= 0.88 * s;
            if !on_map(px0, py0) {
                let bt = belts.first();
                for _ in 0..40 {
                    let Some(bt) = bt else { break };
                    let u0 = (rnd5.next() - 0.5) * bt.l;
                    let v0 = (rnd5.next() - 0.5) * bt.w + bt.bend.at(u0);
                    let (x, y) = (
                        bt.x + u0 * cos(bt.a) - v0 * sin(bt.a),
                        bt.y + u0 * sin(bt.a) + v0 * cos(bt.a),
                    );
                    if on_map(x, y) {
                        (px0, py0) = (x, y);
                        follow = Some((bt.bend, u0));
                        break;
                    }
                }
                px0 = px0.clamp(0.12 * s, 0.88 * s);
                py0 = py0.clamp(0.12 * s, 0.88 * s);
            }
        }
        if setting == Setting::Rift {
            let sd2 = if rnd.next() < 0.5 { 1.0 } else { -1.0 };
            let u3 = (rnd.next() - 0.5) * 0.9 * s;
            let v3 = sd2 * (0.06 + 0.04 * rnd.next()) * s;
            if v2 {
                (px0, py0) = on_ax(u3, v3);
            } else {
                px0 = ax_x + u3 * tc - v3 * ts;
                py0 = ax_y + u3 * ts + v3 * tc;
            }
            tr = trend1;
            follow = Some((ax_bend, u3));
            ovoid = rnd.next() < 0.3;
        }
        let mut hh = if q == 0 { 1.0 } else { 0.35 + 0.6 * rnd.next() };
        if setting == Setting::Stable {
            ovoid = rnd.next() < 0.7;
            hh *= 0.35;
        }
        let ang = tr + (rnd.next() - 0.5) * 0.25;
        let a = if ovoid { len * 0.5 } else { len };
        let b = if ovoid {
            len * (0.32 + 0.2 * rnd.next())
        } else {
            len * (0.12 + 0.1 * rnd.next())
        };
        // v2: follow the bent line's local direction, turn more freely, and bend
        let age = if v2 {
            match belt_age {
                Some(a) => spread_age(a, 0.85, rnd4.next()),
                None => spread_age(base_age, 1.0, rnd4.next()),
            }
        } else {
            0.0
        };
        let (ang, bend) = if v2 {
            if follow.is_none() && r_tr < 0.65 {
                follow = Some((ax_bend, along_ax(px0, py0)));
            }
            let turn = follow.map_or(0.0, |(bd, u)| bd.turn(u));
            let ang = ang + turn + (rnd4.next() - 0.5) * 0.6 * dv;
            let bend = if ovoid {
                Bend::default()
            } else {
                Bend {
                    amp: a * (0.08 + 0.12 * rnd4.next()),
                    wl: 0.6 * a,
                    curv: (rnd4.next() - 0.5) * 0.6,
                    len: a,
                    seed: sd + 340.0 + q as f64,
                }
            };
            (ang, bend)
        } else {
            (ang, Bend::default())
        };
        massifs.push(Massif {
            x: px0,
            y: py0,
            ang,
            a,
            b,
            h: hh,
            ov: ovoid,
            bend,
            age,
        });
    }
    // v4 (user, 18 Dec): now and then, more than one highest top. A cordillera strings several
    // massifs of full height along the main belt; twin highs set a second massif of full
    // height far from the first. Neither on every world (own stream).
    let mut rnd6 = Stream::new(sd + 3456.0);
    if v4 && !belts.is_empty() && setting != Setting::Stable {
        let pick = rnd6.next();
        let bt = &belts[0];
        let len0 = massifs.first().map_or(0.3 * s, |m| m.a);
        if pick < 0.14 {
            // the first massif no longer stands above the string of high massifs
            if let Some(m0) = massifs.first_mut() {
                m0.h = 0.8;
            }
            // cordillera: 3 to 5 high massifs along the main belt
            let k = 3 + (rnd6.next() * 3.0).floor() as usize;
            for i in 0..k {
                let u0 = ((i as f64 + 0.5) / k as f64 - 0.5 + (rnd6.next() - 0.5) * 0.12) * bt.l;
                let off = bt.bend.at(u0);
                let v0 = (rnd6.next() - 0.5) * 0.6 * bt.w + off;
                let a = (0.35 + 0.2 * rnd6.next()) * bt.l / k as f64;
                massifs.push(Massif {
                    x: bt.x + u0 * cos(bt.a) - v0 * sin(bt.a),
                    y: bt.y + u0 * sin(bt.a) + v0 * cos(bt.a),
                    ang: bt.a + bt.bend.turn(u0) + (rnd6.next() - 0.5) * 0.3,
                    a,
                    b: a * (0.25 + 0.15 * rnd6.next()),
                    h: 0.9 + 0.1 * rnd6.next(),
                    ov: false,
                    bend: Bend::default(),
                    age: bt.age,
                });
            }
        } else if pick < 0.36 {
            // twin highs: a second high massif at least 0.45 of the side from the first
            let (fx, fy) = massifs.first().map_or((0.5 * s, 0.5 * s), |m| (m.x, m.y));
            // on a belt if one passes far enough away, else anywhere on the map
            for t in 0..60 {
                let b2 = &belts[(rnd6.next() * belts.len() as f64).floor() as usize];
                let u0 = (rnd6.next() - 0.5) * b2.l;
                let off = b2.bend.at(u0);
                let (x, y) = if t < 30 {
                    (
                        b2.x + u0 * cos(b2.a) - off * sin(b2.a),
                        b2.y + u0 * sin(b2.a) + off * cos(b2.a),
                    )
                } else {
                    ((0.1 + 0.8 * rnd6.next()) * s, (0.1 + 0.8 * rnd6.next()) * s)
                };
                let inside = (0.1 * s..0.9 * s).contains(&x) && (0.1 * s..0.9 * s).contains(&y);
                if inside && hypot(x - fx, y - fy) >= 0.4 * s {
                    massifs.push(Massif {
                        x,
                        y,
                        ang: b2.a + b2.bend.turn(u0) + (rnd6.next() - 0.5) * 0.3,
                        a: len0 * (0.8 + 0.3 * rnd6.next()),
                        b: len0 * (0.2 + 0.1 * rnd6.next()),
                        // off the belts it lacks their uplift: it stands higher on its own
                        h: (0.95 + 0.05 * rnd6.next()) * if t < 30 { 1.0 } else { 1.3 },
                        ov: false,
                        bend: Bend::default(),
                        age: b2.age,
                    });
                    break;
                }
            }
        }
    }
    let mut sing = Vec::new();
    if rnd.next() < 0.7 {
        let x = (0.2 + 0.75 * rnd.next()) * s;
        let y = rnd.next() * s;
        let r0 = 1.5 + 2.0 * rnd.next();
        let h = 0.25 + 0.15 * rnd.next();
        sing.push(Singular::Inselberg { x, y, r: r0, h });
    }
    if rnd.next() < if setting == Setting::Stable { 0.8 } else { 0.4 } {
        let x = (0.3 + 0.6 * rnd.next()) * s;
        let y = rnd.next() * s;
        let h = 0.15 + 0.15 * rnd.next();
        sing.push(Singular::Scarp {
            x,
            y,
            ang: trend2,
            h,
        });
    }

    // ---- v2: a plateau beside the main range (Altiplano, Tibet), a broad dome around a rift,
    // or a raised shield; plus broad regional swells, so land is not all at one low level ----
    let plateau = if v2 {
        let chance = match setting {
            Setting::Collision => 0.55,
            Setting::Subduction => 0.5,
            Setting::Rift => 0.6,
            Setting::Stable => 0.35,
        };
        if rnd4.next() < chance {
            Some(Plateau {
                h: r.min(3.0) * (0.25 + 0.25 * rnd4.next()),
                depth: (0.15 + 0.25 * rnd4.next()) * s,
                len: (0.5 + 0.4 * rnd4.next()) * s,
                // behind the range: away from the foreland basin, away from the ocean trench
                side: match setting {
                    Setting::Collision => -basin_side,
                    _ => {
                        if ts >= 0.0 {
                            -1.0
                        } else {
                            1.0
                        }
                    }
                },
            })
        } else {
            None
        }
    } else {
        None
    };
    let plateau_k = |x: f64, y: f64| -> f64 {
        let Some(pl) = &plateau else {
            return 0.0;
        };
        let f = 0.06 * s;
        let rag = 0.06 * s * (fbm(x / f, y / f, sd + 351.0, 3) - 0.5) * 2.0;
        match setting {
            Setting::Stable => smoothc(
                0.5,
                0.58,
                fbm(x / (0.4 * s), y / (0.4 * s), sd + 350.0, 2) + rag / s,
            ),
            Setting::Rift => {
                smoothc(pl.depth, 0.6 * pl.depth, across_ax(x, y).abs() + rag)
                    * smoothc(pl.len, 0.7 * pl.len, along_ax(x, y).abs())
            }
            _ => {
                let d = across_ax(x, y) * pl.side + rag;
                smoothc(0.03 * s, 0.08 * s, d)
                    * smoothc(pl.depth, pl.depth - 0.06 * s, d)
                    * smoothc(pl.len, 0.7 * pl.len, along_ax(x, y).abs())
            }
        }
    };

    // ---- plains, fold belts, tepuis (own stream) ----
    let mut rnd2 = Stream::new(sd * 3571.0 + s + 17.0);
    let fold = if setting == Setting::Collision && rnd2.next() < 0.65 {
        let c = 0.085 + 0.03 * rnd2.next();
        let w = 0.035 + 0.02 * rnd2.next();
        let lam = (0.03 * s).clamp(3.0, 12.0) * (0.8 + 0.4 * rnd2.next());
        let h = 0.18 + 0.1 * rnd2.next();
        Some(Fold { c, w, lam, h })
    } else {
        None
    };
    let mut fold_grid = vec![0f32; nn];
    let n_tep = match setting {
        Setting::Stable => {
            if rnd2.next() < 0.55 {
                1 + (rnd2.next() * (1.0 + s / 150.0).min(5.0)).floor() as usize
            } else {
                0
            }
        }
        Setting::Rift => usize::from(rnd2.next() < 0.2),
        _ => 0,
    };
    let mut tep: Vec<Tepui> = Vec::new();
    for tq in 0..n_tep {
        let tx0 = (0.25 + 0.7 * rnd2.next()) * s;
        let ty0 = (0.1 + 0.8 * rnd2.next()) * s;
        let r0 = (3.5 + 5.5 * rnd2.next()) * (sqrt(s / 200.0) + 0.4).min(1.6);
        let h = 0.3 + 0.3 * rnd2.next();
        tep.push(Tepui {
            x: tx0,
            y: ty0,
            r: r0,
            h,
            s: tq as f64,
        });
        if rnd2.next() < 0.5 {
            let ta = rnd2.next() * 6.28;
            let td = 2.5 * r0;
            let r1 = r0 * (0.4 + 0.3 * rnd2.next());
            let h1 = h * (0.8 + 0.2 * rnd2.next());
            tep.push(Tepui {
                x: tx0 + td * cos(ta),
                y: ty0 + td * sin(ta),
                r: r1,
                h: h1,
                s: tq as f64 + 10.0,
            });
        }
    }

    // v2: what the geology and erosion need from the ground loop
    let v2n = if v2 { nn } else { 0 };
    let mut core_g = vec![0f32; v2n];
    let mut age_g = vec![0f32; v2n];
    let mut sink_g = vec![0f32; v2n];
    let mut plat_g = vec![0f32; v2n];
    let mut rift_lake_g = vec![0f32; v2n];
    let gulf_open = coast && tc.abs() > 0.5;

    // where a point of the map reads the tectonic frame: structures are drawn in this warped
    // frame, so they wander and bend
    let warp = |x: f64, y: f64| -> (f64, f64) {
        let sc = (sw / 3.0).max(40.0);
        let wx = x + 0.06 * sw * (fbm(x / sc, y / sc, sd + 1.0, 3) - 0.5);
        let wy = y + 0.06 * sw * (fbm(x / sc + 7.0, y / sc, sd + 2.0, 3) - 0.5);
        // v2: a second, finer warp breaks straight edges
        if v2 {
            let sc2 = 0.35 * sc;
            (
                wx + 0.05 * sw * (fbm(x / sc2, y / sc2, sd + 303.0, 3) - 0.5) + big_warp(x, y).0,
                wy + 0.05 * sw * (fbm(x / sc2 + 11.0, y / sc2, sd + 304.0, 3) - 0.5)
                    + big_warp(x, y).1,
            )
        } else {
            (wx, wy)
        }
    };
    // G6: the provinces, each with its own structures and volcanoes, in place of the one
    // setting's (whose draws above still happen, so the older streams keep their order)
    let provs = g6.then(|| {
        let mut pe = Vec::new();
        let mut pn = Vec::new();
        let ctx = provinces::Ctx {
            s,
            sd,
            coast,
            shore: frame_seas.iter().find(|f| f.0 == 0).map_or(0.0, |f| f.1),
            asked: &ws.provinces,
            dv,
            yd: ws.age_diversity,
            r,
            warp: &warp,
        };
        let p = provinces::Provinces::build(&ctx, &mut pe, &mut pn);
        for g in pe.iter_mut() {
            let (dx, dy) = big_warp(g.x, g.y);
            g.x -= dx;
            g.y -= dy;
        }
        eds = pe;
        vpn = pn;
        p
    });
    let belts_l: &[Belt] = if g6 { &[] } else { &belts };
    let massifs_l: &[Massif] = if g6 { &[] } else { &massifs };
    let fold_l = if g6 { None } else { fold.as_ref() };
    // G6: the setting of the province each cell lies in (`provinces::code`)
    let mut cset = vec![0u8; if g6 { nn } else { 0 }];
    let mut prov_g = vec![0u8; if g6 { nn } else { 0 }];

    // v2 strike: the direction structures run, summed as doubled-angle vectors (so 0 and π
    // agree) with a weight per structure
    let mut strike_c = vec![0f64; v2n];
    let mut strike_s = vec![0f64; v2n];
    let mut strike_w = vec![0f64; v2n];

    // ---- the ground, cell by cell ----
    for j in 0..n {
        for i in 0..n {
            let (x, y) = to_frame((i as f64 + 0.5) * kmpp, (j as f64 + 0.5) * kmpp);
            let k = j * n + i;
            let (wx, wy) = warp(x, y);
            // v2: a direction in the warped frame, turned back to the map (inverse of the warp's
            // local stretch), then added to the strike sum
            let jac = if v2 {
                let h = 0.5;
                let (ax, ay) = warp(x + h, y);
                let (bx, by) = warp(x - h, y);
                let (cx, cy) = warp(x, y + h);
                let (dx, dy) = warp(x, y - h);
                [
                    (ax - bx) / (2.0 * h),
                    (cx - dx) / (2.0 * h),
                    (ay - by) / (2.0 * h),
                    (cy - dy) / (2.0 * h),
                ]
            } else {
                [1.0, 0.0, 0.0, 1.0]
            };
            let mut st = (0.0f64, 0.0f64, 0.0f64);
            let mut add_strike = |ang: f64, wgt: f64| {
                if wgt <= 1e-4 {
                    return;
                }
                // inverse of [[a b] [c d]] applied to the direction
                let (u, v) = (cos(ang), sin(ang));
                let (rx, ry) = (jac[3] * u - jac[1] * v, -jac[2] * u + jac[0] * v);
                let a2 = 2.0 * atan2(ry, rx);
                st.0 += wgt * cos(a2);
                st.1 += wgt * sin(a2);
                st.2 += wgt;
            };
            let (mut hi, mut lo2, mut up) = (0.0f64, 0.0f64, 0.0f64);
            let (mut hi_age, mut up_age) = (base_age, base_age);
            for bt in belts_l {
                let dx0 = wx - bt.x;
                let dy0 = wy - bt.y;
                let al0 = dx0 * cos(bt.a) + dy0 * sin(bt.a);
                let ac0 = -dx0 * sin(bt.a) + dy0 * cos(bt.a) - bt.bend.at(al0);
                // v2: height and width change along the range (segments, saddles, knots)
                let (hm, wm) = if v2 {
                    let sb = bt.bend.seed;
                    (
                        0.4 + 0.9 * smoothc(0.3, 0.7, fbm(al0 / (0.18 * s), 0.5, sb + 7.0, 2)),
                        0.7 + 0.6 * smoothc(0.3, 0.7, fbm(al0 / (0.25 * s), 1.5, sb + 8.0, 2)),
                    )
                } else {
                    (1.0, 1.0)
                };
                let ah = if v2 { age_h(bt.age) } else { 1.0 };
                let val = bt.h
                    * hm
                    * ah
                    * exp(-pow(ac0 / (bt.w * 1.8 * wm), 2.0))
                    * smoothc(bt.l * 0.75, bt.l * 0.45, al0.abs());
                if val > up {
                    up = val;
                    up_age = bt.age;
                }
                if v2 {
                    // a belt's fabric reaches past its slopes into the foreland
                    let reach = exp(-pow(ac0 / (bt.w * 3.0 * wm), 2.0))
                        * smoothc(bt.l * 0.9, bt.l * 0.5, al0.abs());
                    add_strike(bt.a + bt.bend.turn(al0), reach);
                }
            }
            for (q2, g) in massifs_l.iter().enumerate() {
                let q2 = q2 as f64;
                let ca = cos(g.ang);
                let sa = sin(g.ang);
                let dx = wx - g.x;
                let dy = wy - g.y;
                let al = dx * ca + dy * sa;
                let ac = -dx * sa + dy * ca - g.bend.at(al);
                let rr = hypot(al / g.a, ac / g.b);
                if rr > 1.6 {
                    continue;
                }
                let env = pow(
                    smoothc(
                        1.45,
                        0.25,
                        rr + 0.25 * (fbm(al / 10.0, ac / 10.0, sd + 30.0 + q2, 2) - 0.5),
                    ),
                    1.3,
                );
                if v2 {
                    // a massif follows its own trend; a round one only a little
                    let reach = smoothc(1.6, 0.3, rr) * if g.ov { 0.35 } else { 1.0 };
                    add_strike(g.ang + g.bend.turn(al), reach);
                }
                let tex = if g.ov {
                    0.5 + 0.5
                        * rid(
                            al / (5.0 * sqrt(sz)),
                            ac / (5.0 * sqrt(sz)),
                            sd + 40.0 + q2,
                            3,
                        )
                } else {
                    0.35 + 0.65
                        * rid(
                            al / (14.0 * sqrt(sz)),
                            ac / (3.5 * sqrt(sz)),
                            sd + 40.0 + q2,
                            3,
                        )
                };
                // v2: old massifs are lower and rounder
                let (tex, ah) = if v2 {
                    (tex + (0.75 - tex) * 0.9 * g.age, age_h(g.age))
                } else {
                    (tex, 1.0)
                };
                let v = g.h * ah * env * if g.ov { 0.75 + 0.25 * tex } else { tex };
                if v > hi {
                    lo2 = hi;
                    hi = v;
                    hi_age = g.age;
                } else if v > lo2 {
                    lo2 = v;
                }
            }
            // G6: the provinces' terms, blended by their weights at this point
            let mut g6t = provinces::Terms::default();
            let (mut flood_sea, mut flood_lake, mut b_age) = (0.0, 0.0, base_age);
            if let Some(pv) = &provs {
                let ws_ = pv.weights(x, y);
                let (mut hw, mut uw) = (0.0, 0.0);
                b_age = 0.0;
                let mut best = (0usize, -1.0);
                for &(pi, w) in &ws_ {
                    let p = &pv.list[pi];
                    let t = p.terms(wx, wy, x, y, r, s, &mut |a, wg| add_strike(a, wg * w));
                    g6t.hi += w * t.hi;
                    g6t.lo2 += w * t.lo2;
                    g6t.up += w * t.up;
                    hw += w * t.hi * t.hi_age;
                    uw += w * t.up * t.up_age;
                    g6t.shoulder += w * t.shoulder;
                    g6t.plat_h += w * t.plat_h * t.plat_k;
                    g6t.plat_k += w * t.plat_k;
                    g6t.sink += w * t.sink;
                    g6t.fold_band += w * t.fold_band;
                    g6t.fold_e += w * t.fold_e;
                    if p.gulf_open {
                        flood_sea += w * t.rift_flood;
                    } else {
                        flood_lake += w * t.rift_flood;
                    }
                    b_age += w * p.base_age;
                    if w > best.1 {
                        best = (pi, w);
                    }
                }
                cset[k] = provinces::code(pv.list[best.0].setting);
                prov_g[k] = best.0 as u8;
                hi = g6t.hi;
                lo2 = g6t.lo2;
                up = g6t.up;
                hi_age = if hi > 1e-9 { hw / hi } else { b_age };
                up_age = if up > 1e-9 { uw / up } else { b_age };
            }
            let m = hi + 0.45 * lo2 * (lo2 / hi.max(1e-6) * 1.5).min(1.0);
            if v2 {
                // the regional frame: the main axis and its segments, fading over half the map
                let u = along_ax(wx, wy);
                let ax_dir = trend1 + libm::atan((ax_off(u + 1.0) - ax_off(u - 1.0)) / 2.0);
                if !g6 && setting != Setting::Stable {
                    add_strike(ax_dir, 0.35 * exp(-across_ax(wx, wy).abs() / (0.5 * s)));
                }
                // an old basement fabric, weak, turning slowly across the map (G6: each
                // province its own)
                if !g6 {
                    let f = 0.5 * s;
                    let ba = 6.2832 * fbm(x / f, y / f, sd + 340.0, 2);
                    add_strike(ba, 0.12);
                }
                // the fold belt runs along the axis
                if let Some(f) = fold_l {
                    let fa = across_ax(wx, wy) * basin_side / s;
                    let band =
                        exp(-pow((fa - f.c) / f.w, 2.0)) * smoothc(0.42 * s, 0.25 * s, u.abs());
                    add_strike(ax_dir, band);
                }
                strike_c[k] = st.0;
                strike_s[k] = st.1;
                strike_w[k] = st.2;
            }
            let plain_k = smoothc(
                0.5,
                0.66,
                fbm(x / (0.35 * sw), y / (0.35 * sw), sd + 200.0, 2),
            ) * smoothc(0.3, 0.05, m + 0.5 * up);
            let mut e = r
                * (m + 0.28
                    * up
                    * (0.6 + 0.4 * rid(x / (8.0 * sqrt(sz)), y / (8.0 * sqrt(sz)), sd + 50.0, 3)))
                .min(1.15)
                + r.min(1.0)
                    * (0.4 + 0.8 * dv)
                    * (1.0 - 0.75 * plain_k)
                    * (0.14 * fbm(x / 12.0, y / 12.0, sd + 4.0, 4)
                        + 0.12 * fbm(x / 45.0, y / 45.0, sd + 5.0, 3))
                + 0.04
                + r * 0.45 * if g6 { g6t.shoulder } else { shoulder(wx, wy) };
            let (plat_kv, sink_v) = if g6 {
                (g6t.plat_k, g6t.sink)
            } else {
                (plateau_k(wx, wy), sink(wx, wy))
            };
            if v2 {
                let f = 0.5 * sw;
                let plat_e = if g6 {
                    g6t.plat_h
                } else {
                    plateau.as_ref().map_or(0.0, |pl| pl.h * plat_kv)
                };
                e += plat_e
                    + r.min(1.0) * 0.3 * smoothc(0.35, 0.65, fbm(x / f, y / f, sd + 360.0, 2));
            }
            e = e * (1.0 - 0.85 * sink_v) + 0.02 * sink_v;
            // v2: the sea fills part of a rift that opens to the coast; other rifts keep the
            // flooded stretch for lakes, dug after erosion
            let rift_flood = if g6 {
                flood_sea
            } else if v2 && setting == Setting::Rift {
                sink_v * flood(wx, wy)
            } else {
                0.0
            };
            // v4: a rift's gulf reaches at most a quarter of the side inland
            let rift_sea = (gulf_open || g6)
                && if v4 {
                    rift_flood * smoothc(0.25 * s, 0.2 * s, x) > 0.5
                } else {
                    rift_flood > 0.5
                };
            if v2 {
                let w_up = 0.28 * up;
                core_g[k] = (m + w_up).min(1.15) as f32;
                age_g[k] = if m + w_up > 0.05 {
                    ((hi * hi_age + w_up * up_age) / (hi + w_up).max(1e-9)) as f32
                } else {
                    b_age as f32
                };
                sink_g[k] = sink_v as f32;
                plat_g[k] = plat_kv as f32;
                rift_lake_g[k] = if g6 {
                    flood_lake as f32
                } else if gulf_open {
                    0.0
                } else {
                    rift_flood as f32
                };
            }
            if g6 && g6t.fold_band > 0.02 {
                e += g6t.fold_e;
                fold_grid[k] = g6t.fold_band as f32;
            }
            if let Some(f) = fold_l {
                let fa = across_ax(wx, wy) * basin_side / s;
                let fl = along_ax(wx, wy).abs();
                let band = exp(-pow((fa - f.c) / f.w, 2.0))
                    * smoothc(0.42 * s, 0.25 * s, fl)
                    * smoothc(
                        0.3,
                        0.6,
                        fbm(x / (0.2 * s), y / (0.2 * s), sd + 210.0, 2) + 0.15,
                    );
                if band > 0.02 {
                    let fu = across_ax(wx, wy)
                        + 0.4
                            * f.lam
                            * (fbm(x / (3.0 * f.lam), y / (3.0 * f.lam), sd + 211.0, 2) - 0.5)
                            * 2.0;
                    let crest = pow(0.5 + 0.5 * cos(fu / f.lam * 6.2832), 1.6);
                    let plunge = smoothc(
                        0.15,
                        0.55,
                        fbm(along_ax(wx, wy) / (2.5 * f.lam), fu / f.lam, sd + 212.0, 2),
                    );
                    e += r * f.h * band * (0.25 + 0.75 * crest * plunge);
                    fold_grid[k] = band as f32;
                }
            }
            for tp in &tep {
                let tdx = x - tp.x;
                let tdy = y - tp.y;
                if tdx.abs() > tp.r * 1.6 || tdy.abs() > tp.r * 1.6 {
                    continue;
                }
                let tu = hypot(tdx, tdy)
                    / (tp.r
                        * (0.8
                            + 0.4 * fbm(atan2(tdy, tdx) * 1.3 + tp.s * 7.0, 0.5, sd + 220.0, 3)
                            + 0.15 * (fbm(x / 1.5, y / 1.5, sd + 221.0, 2) - 0.5)));
                e = e.max(
                    e * 0.6
                        + r.max(0.8)
                            * tp.h
                            * smoothc(1.06, 0.94, tu)
                            * (0.96 + 0.04 * fbm(x / 2.0, y / 2.0, sd + 222.0, 2)),
                );
            }
            for s2 in &sing {
                match *s2 {
                    Singular::Scarp {
                        x: sx,
                        y: sy,
                        ang,
                        h,
                    } => {
                        let d2 = (x - sx) * sin(ang) - (y - sy) * cos(ang);
                        let along2 = (x - sx) * cos(ang) + (y - sy) * sin(ang);
                        e += r
                            * h
                            * 0.6
                            * smoothc(-1.5, 1.5, d2)
                            * smoothc(0.12 * sw, 0.3 * sw, d2.abs())
                            * smoothc(0.3 * sw, 0.15 * sw, along2.abs());
                    }
                    Singular::Inselberg {
                        x: sx,
                        y: sy,
                        r: sr,
                        h,
                    } => {
                        let d3 = hypot(x - sx, y - sy);
                        if d3 > sr * 3.0 {
                            continue;
                        }
                        e = e.max(r * h * exp(-pow(d3 / sr, 4.0)) + e * 0.5);
                    }
                }
            }
            let (mut vy, mut vc, mut vhh) = (0.0, 0.0, 0.0);
            for g3 in &eds {
                if (x - g3.x).abs() > g3.r * 1.3 + 2.0 || (y - g3.y).abs() > g3.r * 1.3 + 2.0 {
                    continue;
                }
                let Some((oh, ocov)) = edifice_at(g3, x, y, sd) else {
                    continue;
                };
                e += oh;
                if g3.kind != EdificeKind::Dome {
                    vhh += oh;
                }
                vy += ocov;
                vc += if oh > 0.02 { 1.0 } else { 0.0 };
            }
            vy_grid[k] = vy as f32;
            vc_grid[k] = vc as f32;
            vh_grid[k] = vhh as f32;
            // the shore: a warped land field, fractal, so it makes peninsulas, bays, capes and islands
            let mut lc: f64 = 1e9;
            if coast && v4 {
                // v4: one shore per sea side, the nearest wins. Where each shore stands from its
                // edge: its depth, its large bays and capes, and the warps, eased so it never
                // passes 22% of the side, then the smaller bays (up to 3% more): never past a
                // quarter of the side (user)
                let (bx, by) = big_warp(x, y);
                let (xw, yw) = (x + bx, y + by);
                for &(side, base) in &frame_seas {
                    let along = |px: f64, py: f64| match side {
                        0 => (px, py),
                        1 => (py, px),
                        2 => (s - px, py),
                        _ => (s - py, px),
                    };
                    let (u, _) = along(x, y);
                    let (uw, vw) = along(xw, yw);
                    let f = f64::from(side);
                    let (s1, s2, s3) = if side == 0 {
                        (sd + 90.0, sd + 92.0, sd + 100.0)
                    } else {
                        (
                            sd + 3460.0 + 10.0 * f,
                            sd + 3462.0 + 10.0 * f,
                            sd + 3464.0 + 10.0 * f,
                        )
                    };
                    let q = 0.25 * s;
                    let cu = uw + 0.1 * s * (fbm(uw / q, vw / q, s1, 3) - 0.5) * 4.0;
                    let cv = vw + 0.1 * s * (fbm(uw / q + 3.0, vw / q, s2, 3) - 0.5) * 4.0;
                    let (mut big, mut fine) = (0.0, 0.0);
                    let octaves = [(0.4 * s, 0.16 * s), (60.0, 16.0), (18.0, 6.0), (6.0, 2.2)];
                    for (oi, (wl, amp)) in octaves.iter().enumerate() {
                        let v = amp
                            * (wl / (0.4 * s) * 3.0).min(1.0)
                            * (fbm(cu / wl, cv / wl, s3 + oi as f64, 2) - 0.5)
                            * 4.0;
                        if oi < 2 {
                            big += v;
                        } else {
                            fine += v;
                        }
                    }
                    let reach = base + big + (u - cu) - 8.0 * (e - 0.3).max(0.0);
                    let reach = if reach > 0.15 * s {
                        0.15 * s + 0.07 * s * libm::tanh((reach - 0.15 * s) / (0.07 * s))
                    } else if reach < 0.08 * s {
                        0.06 * s + 0.02 * s * libm::tanh((reach - 0.08 * s) / (0.02 * s))
                    } else {
                        reach
                    };
                    let reach = reach + 0.03 * s * libm::tanh(fine / (0.03 * s));
                    lc = lc.min(u - reach);
                }
            } else if coast {
                let (x, y) = if v2 {
                    let (dx, dy) = big_warp(x, y);
                    (x + dx, y + dy)
                } else {
                    (x, y)
                };
                let cwx =
                    x + 0.1 * s * (fbm(x / (0.25 * s), y / (0.25 * s), sd + 90.0, 3) - 0.5) * 4.0;
                let cwy = y + 0.1
                    * s
                    * (fbm(x / (0.25 * s) + 3.0, y / (0.25 * s), sd + 92.0, 3) - 0.5)
                    * 4.0;
                let mut nz = 0.0;
                let octaves = [(0.4 * s, 0.16 * s), (60.0, 16.0), (18.0, 6.0), (6.0, 2.2)];
                for (oi, (wl, amp)) in octaves.iter().enumerate() {
                    nz += amp
                        * (wl / (0.4 * s) * 3.0).min(1.0)
                        * (fbm(cwx / wl, cwy / wl, sd + 100.0 + oi as f64, 2) - 0.5)
                        * 4.0;
                }
                lc = cwx - 0.16 * s - nz + 8.0 * (e - 0.3).max(0.0);
            }
            if lc < 0.0 || rift_sea {
                sea[k] = 1;
                e = -0.05;
            } else {
                e = (e * (0.35 + 0.65 * smoothc(0.0, 0.05 * s, lc))
                    + if coast {
                        0.22 * (lc / (0.6 * s)).min(1.0)
                    } else {
                        0.0
                    })
                .max(0.01);
            }
            e_grid[k] = e as f32;
            dsea[k] = if !coast {
                1e9
            } else if rift_sea {
                0.0
            } else {
                lc.max(0.0) as f32
            };
        }
    }
    if v2 {
        // foothills: land near mountains is raised toward the local mean, so ranges stand on
        // ramps and basins between massifs sit high, instead of dropping straight to the plain
        let rad = ((0.02 * s).max(3.0) / kmpp).round().max(2.0) as usize;
        let g: Vec<f64> = e_grid.iter().map(|&v| f64::from(v).max(0.0)).collect();
        let bl = smooth(&g, n, rad);
        for k in 0..nn {
            if sea[k] == 0 {
                let e0 = f64::from(e_grid[k]);
                e_grid[k] = (e0 + 0.4 * (bl[k] - e0).max(0.0)) as f32;
            }
        }
    }
    // the setting a cell lies in: G6 its province's, before G6 the world's
    let cell_setting = |k: usize| -> Setting {
        if g6 {
            provinces::from_code(cset[k])
        } else {
            setting
        }
    };
    // v2: rock before erosion, erosion by rain and rock, then the hollows erosion cannot make
    let geo_lith = if v2 {
        let st = v2::Structures {
            core: &core_g,
            age: &age_g,
            sink: &sink_g,
            plateau: &plat_g,
            fold: &fold_grid,
            volcano: &vc_grid,
        };
        v2::geology(&st, n, kmpp, s, sd, &cell_setting, dv, &mut rnd4, sw)
    } else {
        Vec::new()
    };
    let mut ice_g = vec![0f32; v2n];
    // v3: rivers from beyond the map, chosen before erosion so they carve their valleys
    let inflow = if ws.version >= 3 {
        let mut f = through_rivers(&e_grid, &sea, n, kmpp, sd);
        // the climate at the edge, estimated as the rain and temperature below will be
        // (on the ground before erosion): streams come in only where the land beyond is wet
        let wind0 = if v2 {
            v2::moisture_qv(
                &e_grid,
                &sea,
                n,
                kmpp,
                if v4 { 0.85 } else { 1.0 },
                r5.as_ref(),
            )
        } else {
            vec![1.0; nn]
        };
        let fr0 = (!ws.fronts.is_empty())
            .then(|| fronts_rain(&ws.fronts, &e_grid, &sea, n, kmpp, inland_k, r5.as_ref()).1);
        let runoff = |k: usize| {
            let (x2, y2) = (((k % n) as f64 + 0.5) * kmpp, ((k / n) as f64 + 0.5) * kmpp);
            let e2 = f64::from(e_grid[k]).max(0.0);
            let reg = pow(
                10.0,
                spread
                    * (0.2 + 0.8 * dv)
                    * 0.7
                    * (fbm(x2 / (s * 0.4), y2 / (s * 0.4), sd + 7.0, 3) - 0.5)
                    * 2.0,
            );
            let p = match &fr0 {
                Some(fr) => ws.p0 * reg * alt(e2) * fr[k],
                None => ws.p0 * reg * alt(e2) * wind0[k] * (1.0 - inland_k * x2 / s),
            };
            let t = ws.t0 + lat * (y2 / s - 0.5) - 6.5 * e2;
            super::global::runoff_m(p, t)
        };
        // now and then a big river from far beyond (C11, Proposed; user, 12 Dec: rarely, where
        // the climate allows): in wet country one through river in four comes in 150 to 600 m
        // wide, with the catchment beyond to match; drawn from its entry point, widths spread
        // evenly
        for it in f.iter_mut() {
            let wet = smoothc(0.3, 0.7, runoff(it.0));
            let at = it.0 as f64;
            if h2(at, 4.0, sd + 1683.0) < 0.25 * wet {
                let w = 150.0 + 450.0 * h2(at, 5.0, sd + 1684.0);
                let q = (w / 1.6) * (w / 1.6);
                *it = (it.0, q / 0.5, q);
            }
        }
        let more = edge_streams(&e_grid, &sea, n, kmpp, sd, &runoff, &f);
        if std::env::var("THROUGH_DBG").is_ok() {
            for &(k, _, q) in &f {
                eprintln!(
                    "through river at {:.1} {:.1} km, {:.0} m",
                    (k % n) as f64 * kmpp,
                    (k / n) as f64 * kmpp,
                    1.6 * q.sqrt()
                );
            }
            eprintln!("edge streams: {} (world grid {n}, {kmpp} km)", more.len());
            for &(k, _, q) in &more {
                eprintln!(
                    "  {:.1} {:.1} km, {:.1} m",
                    (k % n) as f64 * kmpp,
                    (k / n) as f64 * kmpp,
                    1.6 * q.sqrt()
                );
            }
        }
        f.extend(more);
        f
    } else {
        Vec::new()
    };
    if v2 {
        let wind = if ws.fronts.is_empty() {
            v2::moisture_qv(
                &e_grid,
                &sea,
                n,
                kmpp,
                if v4 { 0.85 } else { 1.0 },
                r5.as_ref(),
            )
        } else {
            fronts_rain(&ws.fronts, &e_grid, &sea, n, kmpp, inland_k, r5.as_ref()).0
        };
        let rain: Vec<f64> = (0..nn)
            .map(|k| wind[k] * alt(f64::from(e_grid[k]).max(0.0)))
            .collect();
        let soft: Vec<f64> = geo_lith.iter().map(|&l| v2::erodibility(l)).collect();
        // their water in the erosion's units (km² × the land's mean rain index)
        let land = (0..nn).filter(|&k| sea[k] == 0).count().max(1) as f64;
        let rain_m = (0..nn)
            .filter(|&k| sea[k] == 0)
            .map(|k| rain[k].max(0.05))
            .sum::<f64>()
            / land;
        let inflow_e: Vec<(usize, f64)> = inflow.iter().map(|&(k, a, _)| (k, a * rain_m)).collect();
        v2::erode(
            &mut e_grid,
            &sea,
            n,
            kmpp,
            r,
            &rain,
            &soft,
            &age_g,
            sd,
            &v2::ErodeOpts::WORLD,
            &inflow_e,
            ws.version >= 3,
        );
        ice_g = v2::glaciate(&mut e_grid, &sea, n, kmpp, s, sd, ws.t0, lat);
        v2::carve_hollows(
            &mut e_grid,
            &sea,
            n,
            kmpp,
            sd,
            &rift_lake_g,
            &sink_g,
            &cell_setting,
        );
    } else {
        erode(&mut e_grid, &sea, n, kmpp, r);
    }
    // v2: where a cell sits in the relief: above its surroundings (ridge, > 0) or below them
    // (valley, < 0). Valleys collect cold air; mountain biomes read it, so valleys between
    // massifs keep the biomes of lower ground and ridges carry the high ones.
    let tpi: Vec<f64> = if v2 {
        let g: Vec<f64> = e_grid.iter().map(|&v| f64::from(v).max(0.0)).collect();
        let bl = smooth(&g, n, ((3.0 / kmpp).round() as usize).max(2));
        g.iter().zip(&bl).map(|(a, b)| a - b).collect()
    } else {
        Vec::new()
    };

    // ---- rain and temperature: wind from the west, rain shadow behind crests ----
    let reach = 30.0 * kmpp.max(1.0);
    let trail_len = (reach / kmpp).ceil() as usize;
    // v2: rain from moisture carried by the west wind. Air rising over new heights loses
    // moisture (so a high range dries everything behind it, a low one barely); sinking air
    // behind a crest is dry; the air takes moisture back slowly over land, fast over sea.
    // The shadow's length therefore grows with the height of the range. Smoothed across rows.
    let rain_v2 = if v2 {
        v2::moisture_qv(
            &e_grid,
            &sea,
            n,
            kmpp,
            if v4 { 0.85 } else { 1.0 },
            r5.as_ref(),
        )
    } else {
        Vec::new()
    };
    // with rain fronts (F): their rain, the drying inland already in
    let rain_f = (v2 && !ws.fronts.is_empty())
        .then(|| fronts_rain(&ws.fronts, &e_grid, &sea, n, kmpp, inland_k, r5.as_ref()).1);
    for j in 0..n {
        let mut trail: std::collections::VecDeque<f64> = std::collections::VecDeque::new();
        for i in 0..n {
            let k = j * n + i;
            let x2 = (i as f64 + 0.5) * kmpp;
            let y2 = (j as f64 + 0.5) * kmpp;
            let e2 = f64::from(e_grid[k]);
            trail.push_back(e2);
            if trail.len() > trail_len {
                trail.pop_front();
            }
            let up_max = trail.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let shadow = (up_max - e2).max(0.0);
            let reg = pow(
                10.0,
                spread
                    * (0.2 + 0.8 * dv)
                    * 0.7
                    * (fbm(x2 / (s * 0.4), y2 / (s * 0.4), sd + 7.0, 3) - 0.5)
                    * 2.0,
            );
            p_grid[k] = if let Some(rf) = &rain_f {
                (ws.p0 * reg * alt(e2) * rf[k]) as f32
            } else if v2 {
                (ws.p0 * reg * alt(e2) * rain_v2[k] * (1.0 - inland_k * x2 / s)) as f32
            } else {
                (ws.p0 * reg * (1.0 + 0.5 * e2) / (1.0 + 0.9 * shadow) * (1.0 - inland_k * x2 / s))
                    as f32
            };
            let d_ey = (f64::from(e_grid[(j + 1).min(n - 1) * n + i])
                - f64::from(e_grid[j.saturating_sub(1) * n + i]))
                / (2.0 * kmpp);
            asp[k] = (-d_ey * 20.0).clamp(-2.5, 2.5) as f32;
            t_grid[k] =
                (ws.t0 + lat * (y2 / s - 0.5) - 6.5 * e2.max(0.0) + f64::from(asp[k])) as f32;
            if v2 {
                // cold air pools in valleys: up to 2 °C cooler on average
                t_grid[k] -= (4.0 * (-tpi[k]).clamp(0.0, 0.5)) as f32;
                // the sea evens out the climate: near the shore the mean moves up to 1.2 °C
                // toward 12 °C (milder in cold climates, cooler in hot ones)
                let t = f64::from(t_grid[k]);
                let near = exp(-f64::from(dsea[k]) / 60.0);
                t_grid[k] = (t + (12.0 - t).clamp(-6.0, 6.0) * 0.2 * near) as f32;
            }
        }
    }

    // v8: the seasons of the rain, on the finished climate
    let seasons = (ws.version >= 8).then(|| {
        let lift: Vec<f64> = rain_f.clone().unwrap_or_else(|| rain_v2.clone());
        super::seasons::build(
            &super::seasons::Sheet {
                n,
                kmpp,
                e: &e_grid,
                sea: &sea,
                t: &t_grid,
                p: &p_grid,
                dsea: &dsea,
                lift: &lift,
                sd,
            },
            &ws.fronts,
            |f| {
                let one = [Front {
                    share: 1.0,
                    ..f.clone()
                }];
                fronts_rain(&one, &e_grid, &sea, n, kmpp, inland_k, r5.as_ref()).1
            },
        )
    });

    // ---- rivers: fill the hollows, then let water run downhill ----
    let fz = priority_flood(&e_grid, &sea, n);
    let mut lake = if v2 {
        v2::find_lakes(&mut e_grid, &fz, &sea, &p_grid, n)
    } else {
        vec![0u8; nn]
    };
    let mut acc = vec![0f32; nn];
    for k in 0..nn {
        acc[k] = ((f64::from(p_grid[k]) / 1000.0).max(0.05) * kmpp * kmpp) as f32;
    }
    let mut ord: Vec<usize> = (0..nn).collect();
    ord.sort_by(|&a, &b| {
        fz[b]
            .partial_cmp(&fz[a])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut down = vec![-1i32; nn];
    // v3: rivers from beyond bring their water (km² × 1 m of rain a year)
    for &(k, a, _) in &inflow {
        acc[k] += a as f32;
    }
    for &k3 in &ord {
        if sea[k3] != 0 {
            continue;
        }
        // v3: water that reaches a land edge leaves the map (user, 7 Dec)
        let (i3e, j3e) = (k3 % n, k3 / n);
        if ws.version >= 3 && (i3e == 0 || j3e == 0 || i3e == n - 1 || j3e == n - 1) {
            continue;
        }
        let i3 = (k3 % n) as i64;
        let j3 = (k3 / n) as i64;
        let mut best: i64 = -1;
        let mut be = fz[k3];
        for dj in -1..=1i64 {
            for di in -1..=1i64 {
                if di == 0 && dj == 0 {
                    continue;
                }
                let (ii, jj) = (i3 + di, j3 + dj);
                if ii < 0 || jj < 0 || ii >= n as i64 || jj >= n as i64 {
                    continue;
                }
                let k4 = (jj * n as i64 + ii) as usize;
                if fz[k4] < be {
                    be = fz[k4];
                    best = k4 as i64;
                }
            }
        }
        if v2 {
            best = v2::receiver(&fz, n, k3, kmpp, sd).0;
        }
        down[k3] = best as i32;
        if best >= 0 {
            let b = best as usize;
            acc[b] = (f64::from(acc[b]) + f64::from(acc[k3])) as f32;
        }
    }
    let acc_t = 45.0 * pow(s / 100.0, 1.05) * pow((ws.p0 / 900.0).max(1.0), 0.5);
    // estuaries: the sea runs up the valley of a big river over low ground
    if coast {
        let acc_big = acc_t * 12.0;
        let est_l = 10.0 + 0.12 * s;
        let mut est = Vec::new();
        for k in 0..nn {
            let a = f64::from(acc[k]);
            let ds = f64::from(dsea[k]);
            if sea[k] == 0 && a > acc_big && f64::from(e_grid[k]) < 0.16 && ds < est_l {
                let radius = (0.9 * sqrt(a / acc_big) * kmpp.max(1.0)).min(0.035 * s)
                    * (0.25 + 0.75 * (1.0 - ds / est_l));
                est.push((k, radius));
            }
        }
        // v4: no sea, not even an estuary, past a quarter of the side from a sea side (user)
        let beyond_quarter = |k: usize| {
            let (x, y) = (((k % n) as f64 + 0.5) * kmpp, ((k / n) as f64 + 0.5) * kmpp);
            let d = real_sides
                .iter()
                .map(|&b| match b {
                    SEA_W => x,
                    SEA_N => y,
                    SEA_E => s - x,
                    _ => s - y,
                })
                .fold(f64::INFINITY, f64::min);
            d > 0.25 * s
        };
        for (k, radius) in est {
            let i9 = (k % n) as i64;
            let j9 = (k / n) as i64;
            let rp = radius / kmpp;
            let ri = rp.ceil() as i64;
            for dj9 in -ri..=ri {
                for di9 in -ri..=ri {
                    if ((di9 * di9 + dj9 * dj9) as f64) > rp * rp {
                        continue;
                    }
                    let (ia, ja) = (i9 + di9, j9 + dj9);
                    if ia < 0 || ja < 0 || ia >= n as i64 || ja >= n as i64 {
                        continue;
                    }
                    let ka = (ja * n as i64 + ia) as usize;
                    if f64::from(e_grid[ka]) < 0.15 && !(v4 && beyond_quarter(ka)) {
                        sea[ka] = 1;
                        e_grid[ka] = -0.02;
                    }
                }
            }
        }
        // distance to the sea along the ground (chamfer), now that estuaries cut inland
        for k in 0..nn {
            dsea[k] = if sea[k] != 0 { 0.0 } else { 1e9 };
        }
        for pass in 0..2 {
            for jb in 0..n {
                for ib0 in 0..n {
                    let ib = if pass == 1 { n - 1 - ib0 } else { ib0 };
                    let jc = if pass == 1 { n - 1 - jb } else { jb };
                    let kb = jc * n + ib;
                    let mut best9 = f64::from(dsea[kb]);
                    for dj in -1..=1i64 {
                        for di in -1..=1i64 {
                            let (ic, jd) = (ib as i64 + di, jc as i64 + dj);
                            if ic < 0 || jd < 0 || ic >= n as i64 || jd >= n as i64 {
                                continue;
                            }
                            let step = if di != 0 && dj != 0 {
                                1.414
                            } else if di != 0 || dj != 0 {
                                1.0
                            } else {
                                0.0
                            };
                            best9 = best9
                                .min(f64::from(dsea[(jd * n as i64 + ic) as usize]) + step * kmpp);
                        }
                    }
                    dsea[kb] = best9 as f32;
                }
            }
        }
    }

    // ---- rock provinces ----
    let n_p = round((1.0 + 4.0 * dv) * pow(s / 100.0, 0.55)).max(1.0) as usize;
    let mut prov = Vec::new();
    for _ in 0..n_p {
        let px = rnd.next() * s;
        let py = rnd.next() * s;
        let l = (rnd.next() * 3.0).floor() as u8; // crystalline, limestone, soft
        prov.push((px, py, l));
    }
    let mut lith = vec![0u8; nn];
    for k in 0..nn {
        if v2 {
            lith[k] = geo_lith[k];
            continue;
        }
        let xi = ((k % n) as f64 + 0.5) * kmpp;
        let yi = ((k / n) as f64 + 0.5) * kmpp;
        let wpx = xi + 0.15 * s * (fbm(xi / (0.3 * s), yi / (0.3 * s), sd + 70.0, 3) - 0.5);
        let wpy = yi + 0.15 * s * (fbm(xi / (0.3 * s) + 5.0, yi / (0.3 * s), sd + 71.0, 3) - 0.5);
        // v2: a finer warp, so the borders between rock provinces are ragged, not straight
        let (wpx, wpy) = if v2 {
            let f = 0.07 * s;
            (
                wpx + 0.3 * s * (fbm(xi / f, yi / f, sd + 72.0, 3) - 0.5),
                wpy + 0.3 * s * (fbm(xi / f + 9.0, yi / f, sd + 73.0, 3) - 0.5),
            )
        } else {
            (wpx, wpy)
        };
        let (mut bd, mut bi2) = (1e18, 0);
        for (pi, p2) in prov.iter().enumerate() {
            let dd = (wpx - p2.0) * (wpx - p2.0) + (wpy - p2.1) * (wpy - p2.1);
            if dd < bd {
                bd = dd;
                bi2 = pi;
            }
        }
        lith[k] = prov[bi2].2;
        if f64::from(e_grid[k]) > 1.2 && setting != Setting::Stable {
            lith[k] = 0; // high cores of the belts are crystalline
        }
        if vc_grid[k] > 0.0 {
            lith[k] = 3;
        }
    }
    if fold.is_some() {
        for k in 0..nn {
            if fold_grid[k] > 0.35 && sea[k] == 0 {
                lith[k] = 1; // the fold belt is a pile of limestone beds
            }
        }
    }

    for k in 0..nn {
        if sea[k] != 0 {
            lake[k] = 0; // an estuary reached it
        }
    }

    let (grain, grain_k) = if v2 {
        v2::grain(&core_g, n, kmpp)
    } else {
        (vec![0f32; nn], vec![0f32; nn])
    };
    // v4: the strike was summed in the turned frame (doubled angles: a quarter turn flips them)
    if rot % 2 == 1 {
        for v in strike_c.iter_mut().chain(strike_s.iter_mut()) {
            *v = -*v;
        }
    }
    let (strike, strike_k) = if v2 {
        v2::strike(
            &strike_c, &strike_s, &strike_w, &grain, &grain_k, n, kmpp, sd,
        )
    } else {
        (vec![0f32; nn], vec![0f32; nn])
    };

    // ---- biome weights ----
    let cand: Vec<&Biome> = biomes
        .iter()
        .filter(|b| {
            if b.kind == "relief" && ws.relief < b.rise.unwrap_or(0.0) {
                return false;
            }
            if b.kind == "coast" && !coast {
                return false;
            }
            if (b.id == "volcanic" || b.id == "geothermal") && eds.is_empty() {
                return false;
            }
            true
        })
        .collect();
    // the base biome: what the lowlands would be without relief
    let mut base_b: Option<usize> = None;
    let mut bdist = 1e9;
    for (c, b) in cand.iter().enumerate() {
        if b.kind != "zonal" {
            continue;
        }
        let dd = hypot((ws.t0 - b.tc()) / 10.0, (log10(ws.p0) - b.pc()) / 0.6);
        if dd < bdist {
            bdist = dd;
            base_b = Some(c);
        }
    }
    let sharp = 1.0 + 2.5 * (1.0 - dv);
    let base_bonus = 1.0 + 6.0 * pow(1.0 - dv, 2.0);
    let nc = cand.len();
    let mut w_grid = vec![0f32; nn * nc];
    let mut area = vec![0f64; nc];
    for k in 0..nn {
        if sea[k] != 0 || lake[k] != 0 {
            continue;
        }
        let i5 = k % n;
        let j5 = k / n;
        let x5 = (i5 as f64 + 0.5) * kmpp;
        let y5 = (j5 as f64 + 0.5) * kmpp;
        let t = f64::from(t_grid[k]);
        let lp = log10(f64::from(p_grid[k]).max(5.0));
        let e5 = f64::from(e_grid[k]);
        let e_rel = if v2 { e5 + 0.6 * tpi[k] } else { e5 };
        let ds = f64::from(dsea[k]);
        let mut tot = 0.0;
        // G6: the 64-bit weights, so a cell whose weights are all too small for 32 bits (the
        // coldest summits) still gets its nearest biomes instead of none
        let mut w64 = [0f64; 64];
        for (c, b) in cand.iter().enumerate() {
            let (t_lo, t_hi) = (b.t_min, b.t_max);
            let (lp_lo, lp_hi) = b.lp();
            let d_t = 0f64.max(t_lo - t).max(t - t_hi) / 2.5;
            let d_p = 0f64.max(lp_lo - lp).max(lp - lp_hi) / 0.1;
            let mut w = exp(-(d_t * d_t + d_p * d_p))
                * (1.0
                    + 0.6
                        * (1.0
                            - hypot(
                                (t - b.tc()) / ((t_hi - t_lo) / 2.0 + 0.5),
                                (lp - b.pc()) / ((lp_hi - lp_lo) / 2.0 + 0.05),
                            ))
                        .max(0.0));
            let rise = b.rise.unwrap_or(0.0);
            if b.kind == "relief" {
                w *= smoothc(rise * 0.6, rise * 0.9, e_rel)
                    * 1.6
                    * if b.id == "sierra" {
                        if lith[k] == 0 { 1.4 } else { 0.15 }
                    } else {
                        1.0
                    };
            }
            if b.kind == "zonal" && b.id == "canyon" {
                w *= if lith[k] == 0 { 0.3 } else { 1.0 };
            }
            if b.kind == "coast" {
                let cw = (b.patch_max * 0.6).max(1.0);
                w *= smoothc(cw * 1.4, cw * 0.5, ds) * 2.2;
                if b.id == "estuary" {
                    w *= if f64::from(acc[k]) > acc_t * 3.0 {
                        1.0
                    } else {
                        0.05
                    };
                }
                if b.id == "fjord" {
                    w *= smoothc(0.4, 1.0, e5 + 0.3);
                }
            }
            if b.kind == "terrain" {
                if b.id == "river" {
                    let a = f64::from(acc[k]);
                    w = if a > acc_t {
                        (0.6 + log10(a / acc_t)).min(1.6)
                    } else {
                        0.0
                    };
                } else {
                    let lk5 = lith[k];
                    let vp = f64::from(vy_grid[k]).min(1.0);
                    match b.id.as_str() {
                        // fresh lava and ash; old volcanoes are covered by the climate's own biome
                        "volcanic" => w *= 2.2 * vp,
                        "geothermal" => {
                            w *= 1.4
                                * smoothc(0.5, 0.9, f64::from(vy_grid[k]))
                                * smoothc(0.6, 0.68, fbm(x5 / 5.0, y5 / 5.0, sd + 80.0, 2))
                        }
                        "karst" => {
                            w *= if lk5 == 1 {
                                1.4 * smoothc(0.1, 0.3, e5) * (1.0 - vp)
                            } else {
                                0.0
                            }
                        }
                        "gorges" => {
                            w *= if lk5 != 0 {
                                0.9 * smoothc(0.15, 0.4, e5) * smoothc(1.6, 0.8, e5) * (1.0 - vp)
                            } else {
                                0.0
                            }
                        }
                        _ => {}
                    }
                }
            }
            w = pow(w, sharp) * if Some(c) == base_b { base_bonus } else { 1.0 };
            // the Atlas adds up the 64-bit weight, not the stored 32-bit one
            w_grid[k * nc + c] = w as f32;
            if g6 && c < w64.len() {
                w64[c] = w;
            }
            tot += w;
        }
        if tot > 0.0 {
            for c in 0..nc {
                let v = if g6 && c < w64.len() {
                    w64[c] / tot
                } else {
                    f64::from(w_grid[k * nc + c]) / tot
                };
                w_grid[k * nc + c] = v as f32;
                area[c] += v;
            }
        }
    }

    World {
        seasons,
        n,
        kmpp,
        e: e_grid,
        sea,
        t: t_grid,
        p: p_grid,
        asp,
        acc,
        down,
        lith,
        lake,
        grain,
        grain_k,
        strike,
        strike_k,
        age: if v2 { age_g } else { vec![0f32; nn] },
        ice: if v2 { ice_g } else { vec![0f32; nn] },
        vh: vh_grid,
        w: w_grid,
        cand: cand.iter().map(|b| b.id.clone()).collect(),
        cand_tex: cand
            .iter()
            .map(|b| {
                (
                    b.texture_none / 100.0,
                    b.texture_balanced / 100.0,
                    b.texture_max,
                )
            })
            .collect(),
        area,
        acc_t,
        setting: provs.as_ref().map_or(setting, |p| p.list[0].setting),
        provinces: provs.as_ref().map_or_else(
            || vec![setting],
            |p| p.list.iter().map(|q| q.setting).collect(),
        ),
        prov: prov_g,
        volc: vpn,
        // v4: positions and directions back from the turned frame to the map
        edifices: eds
            .into_iter()
            .map(|mut e| {
                (e.x, e.y) = from_frame(e.x, e.y);
                e.angle += f64::from(rot) * PI / 2.0;
                e
            })
            .collect(),
        trend: provs.as_ref().map_or(trend1, |p| p.list[0].trend1) + f64::from(rot) * PI / 2.0,
        version: ws.version,
        inflow,
    }
}

/// Streams from beyond the map (generator v3; user, 7 Dec: the hydrology kept away from the
/// borders, as if the land stopped there). Along each land edge, in slots of 2 to 5 km, 70%
/// of the slots let a stream in where the ground falls from the edge into the map (its course
/// is at least 1 km inside after 2 km), at the slot's cell with the longest course; 1 to 20 m
/// wide, most of them small; fewer and smaller where the edge is dry (almost none in deserts;
/// user, 7 Dec). None within 3 km of a through river's entry.
/// Own seeds (`sd + 1685` on). Returns (cell, catchment km² beyond, discharge index).
fn edge_streams(
    e: &[f32],
    sea: &[u8],
    n: usize,
    kmpp: f64,
    sd: f64,
    runoff: &dyn Fn(usize) -> f64,
    through: &[(usize, f64, f64)],
) -> Vec<(usize, f64, f64)> {
    if n < 8 {
        return Vec::new();
    }
    let fz = priority_flood(e, sea, n);
    let edge = |k: usize| {
        let (i, j) = (k % n, k / n);
        i == 0 || j == 0 || i == n - 1 || j == n - 1
    };
    let inside = |c: usize| {
        let (i, j) = (c % n, c / n);
        i.min(j).min(n - 1 - i).min(n - 1 - j)
    };
    // the course length of a cell's water until it leaves (km), if it goes inland
    let inland = |s0: usize| -> Option<usize> {
        let (mut c, mut len, mut ok) = (s0, 0usize, false);
        while len <= n * n {
            if sea[c] != 0 || edge(c) {
                break;
            }
            let d = v2::receiver(&fz, n, c, kmpp, sd).0;
            if d < 0 {
                break;
            }
            c = d as usize;
            len += 1;
            if (len as f64) * kmpp >= 2.0 && inside(c) as f64 * kmpp >= 1.0 {
                ok = true;
            }
        }
        ok.then_some(len)
    };
    let mut out = Vec::new();
    for side in 0..4usize {
        let cell = |t: usize| match side {
            0 => n + t,
            1 => (n - 2) * n + t,
            2 => t * n + 1,
            _ => t * n + n - 2,
        };
        let mut t = 2usize;
        let mut slot = 0.0;
        while t < n - 2 {
            let len_km = 2.0 + 3.0 * h2(side as f64, slot, sd + 1685.0);
            let t1 = (t + (len_km / kmpp).ceil() as usize).min(n - 2);
            // the slot's runoff (m a year): from about 30 mm a stream may come in, 70% of the
            // slots from 250 mm (almost none in deserts)
            let mid = cell((t + t1) / 2);
            let ro = runoff(mid);
            if h2(side as f64, slot, sd + 1686.0) < 0.7 * smoothc(0.03, 0.25, ro) {
                let best = (t..t1)
                    .map(cell)
                    .filter(|&c| sea[c] == 0)
                    .filter(|&c| {
                        through.iter().all(|&(u, _, _)| {
                            let (a, b) = ((u % n) as f64, (u / n) as f64);
                            let (x, y) = ((c % n) as f64, (c / n) as f64);
                            hypot(a - x, b - y) * kmpp >= 3.0
                        })
                    })
                    .filter_map(|c| inland(c).map(|l| (c, l)))
                    .max_by_key(|&(c, l)| (l, std::cmp::Reverse(c)));
                if let Some((c, _)) = best {
                    let u = h2(side as f64, slot, sd + 1687.0);
                    // wider where the land beyond is wetter (a 1 m stream at 0.1 m of runoff)
                    let w = (20f64.powf(u.powf(1.6)) * (ro / 0.5).sqrt().clamp(0.3, 1.5))
                        .clamp(1.0, 20.0);
                    let q = (w / 1.6) * (w / 1.6);
                    out.push((c, q / 0.5, q));
                }
            }
            t = t1;
            slot += 1.0;
        }
    }
    out
}

/// Rivers from beyond the map (generator v3; user, 7 Dec): the continent goes on past the
/// map, and on some worlds a river from beyond enters at a land edge, 20 to 50 m wide, and
/// crosses to the sea or another edge. Not forced: none on half the worlds, else one (60%) or
/// two, at least a quarter of the world apart. The entry is one cell in from the edge, on a
/// course (on the ground before erosion, which then follows the river) that leaves the edge
/// and is among the longest tenth. Own seeds (`sd + 1680` on). Returns (cell, catchment km²
/// beyond, discharge index).
fn through_rivers(e: &[f32], sea: &[u8], n: usize, kmpp: f64, sd: f64) -> Vec<(usize, f64, f64)> {
    let r = h2(1.0, 7.0, sd + 1680.0);
    let count = if r < 0.5 {
        0
    } else if r < 0.8 {
        1
    } else {
        2
    };
    if count == 0 || n < 8 {
        return Vec::new();
    }
    let fz = priority_flood(e, sea, n);
    let edge = |k: usize| {
        let (i, j) = (k % n, k / n);
        i == 0 || j == 0 || i == n - 1 || j == n - 1
    };
    let down: Vec<i64> = (0..n * n)
        .map(|k| {
            if sea[k] != 0 || edge(k) {
                -1
            } else {
                v2::receiver(&fz, n, k, kmpp, sd).0
            }
        })
        .collect();
    let inside = |c: usize| {
        let (i, j) = (c % n, c / n);
        i.min(j).min(n - 1 - i).min(n - 1 - j)
    };
    let mut cand: Vec<(usize, usize)> = Vec::new();
    for t in 2..n - 2 {
        for s0 in [n + t, (n - 2) * n + t, t * n + 1, t * n + n - 2] {
            if sea[s0] != 0 {
                continue;
            }
            let mut c = s0;
            let mut len = 1usize;
            let mut at5 = None;
            while down[c] >= 0 && len <= n * n {
                c = down[c] as usize;
                len += 1;
                if (len as f64) * kmpp >= 5.0 && at5.is_none() {
                    at5 = Some(c);
                }
            }
            // it ends in the sea, or leaves by another edge (not back out where it came in)
            let side = |k: usize| {
                let (i, j) = (k % n, k / n);
                let d = [j, n - 1 - j, i, n - 1 - i];
                (0..4).min_by_key(|&q| d[q]).unwrap_or(0)
            };
            let ends_ok = sea[c] != 0 || (edge(c) && side(c) != side(s0));
            let leaves = at5.is_some_and(|c5| inside(c5) as f64 * kmpp >= 3.0);
            if ends_ok && leaves && len as f64 >= 0.3 * n as f64 {
                cand.push((s0, len));
            }
        }
    }
    cand.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut out: Vec<(usize, f64, f64)> = Vec::new();
    for r in 0..count {
        let far: Vec<usize> = cand
            .iter()
            .map(|c| c.0)
            .filter(|&c| {
                out.iter().all(|&(u, _, _)| {
                    let (a, b) = ((u % n) as f64, (u / n) as f64);
                    let (x, y) = ((c % n) as f64, (c / n) as f64);
                    hypot(a - x, b - y) >= 0.25 * n as f64
                })
            })
            .collect();
        if far.is_empty() {
            break;
        }
        let top = (far.len() / 10).max(1);
        let s0 = far[((h2(r as f64, 2.0, sd + 1681.0) * top as f64) as usize).min(top - 1)];
        let w = 20.0 + 30.0 * h2(r as f64, 3.0, sd + 1682.0);
        let q = (w / 1.6) * (w / 1.6);
        // a catchment beyond with about 500 mm of runoff
        out.push((s0, q / 0.5, q));
    }
    out
}

/// Fills the hollows of a height grid so all water can flow out (priority flood from the
/// sea and the edges), as the Atlas does before tracing rivers.
pub(super) fn priority_flood(e: &[f32], sea: &[u8], n: usize) -> Vec<f32> {
    let nn = n * n;
    let mut fz = vec![0f32; nn];
    let mut done = vec![false; nn];
    let mut heap = AtlasHeap::default();
    for k in 0..nn {
        let (i, j) = (k % n, k / n);
        if sea[k] != 0 || i == 0 || j == 0 || i == n - 1 || j == n - 1 {
            fz[k] = e[k];
            done[k] = true;
            heap.push(k, f64::from(e[k]));
        }
    }
    while !heap.is_empty() {
        let (k7, _) = heap.pop();
        let (i7, j7) = ((k7 % n) as i64, (k7 / n) as i64);
        for dj in -1..=1i64 {
            for di in -1..=1i64 {
                let (i8, j8) = (i7 + di, j7 + dj);
                if i8 < 0 || j8 < 0 || i8 >= n as i64 || j8 >= n as i64 {
                    continue;
                }
                let k8 = (j8 * n as i64 + i8) as usize;
                if done[k8] {
                    continue;
                }
                done[k8] = true;
                fz[k8] = f64::from(e[k8]).max(f64::from(fz[k7]) + 1e-5) as f32;
                heap.push(k8, f64::from(fz[k8]));
            }
        }
    }
    fz
}

/// Large-scale erosion (`erode` in the Atlas): rivers cut down in proportion to the water they
/// carry and their slope (stream power), and slopes relax a little; repeated a few times.
/// This is what separates massifs with valleys and breaks straight ridges into spurs.
fn erode(e: &mut [f32], sea: &[u8], n: usize, kmpp: f64, r: f64) {
    let nn = n * n;
    let iters = if n > 250 { 10 } else { 16 };
    let kc = 0.16 * (r / 3.0).clamp(0.4, 1.5) / sqrt(kmpp);
    let mut fz = vec![0f32; nn];
    let mut down = vec![0i32; nn];
    let mut acc = vec![0f32; nn];
    let mut done = vec![false; nn];
    let mut order = vec![0usize; nn];
    for _ in 0..iters {
        // fill hollows; the order cells are reached runs from the outlets upstream
        done.fill(false);
        let mut heap = AtlasHeap::default();
        let mut count = 0;
        for k in 0..nn {
            let (i, j) = (k % n, k / n);
            if sea[k] != 0 || i == 0 || j == 0 || i == n - 1 || j == n - 1 {
                fz[k] = e[k];
                done[k] = true;
                down[k] = -1;
                heap.push(k, f64::from(e[k]));
            }
        }
        while !heap.is_empty() {
            let (k1, _) = heap.pop();
            order[count] = k1;
            count += 1;
            let (i1, j1) = ((k1 % n) as i64, (k1 / n) as i64);
            for dj in -1..=1i64 {
                for di in -1..=1i64 {
                    let (i2, j2) = (i1 + di, j1 + dj);
                    if i2 < 0 || j2 < 0 || i2 >= n as i64 || j2 >= n as i64 {
                        continue;
                    }
                    let k2 = (j2 * n as i64 + i2) as usize;
                    if done[k2] {
                        continue;
                    }
                    done[k2] = true;
                    fz[k2] = f64::from(e[k2]).max(f64::from(fz[k1]) + 1e-5) as f32;
                    down[k2] = k1 as i32;
                    heap.push(k2, f64::from(fz[k2]));
                }
            }
        }
        // water: each cell drains to the neighbour that reached it; add up from the top of the order
        acc.fill((kmpp * kmpp) as f32);
        for q in (0..nn).rev() {
            let kq = order[q];
            if down[kq] >= 0 {
                let d = down[kq] as usize;
                acc[d] = (f64::from(acc[d]) + f64::from(acc[kq])) as f32;
            }
        }
        // cut: from the outlets upstream, each cell follows its already-lowered downstream neighbour
        for &kc_cell in order.iter().take(nn) {
            let d = down[kc_cell];
            if d < 0 || sea[kc_cell] != 0 {
                continue;
            }
            let d = d as usize;
            let diff = kc_cell as i64 - d as i64;
            let dist = if diff % n as i64 == 0 || diff.abs() == 1 {
                1.0
            } else {
                1.414
            } * kmpp;
            let h = f64::from(fz[kc_cell]);
            let slope = (h - f64::from(fz[d])) / dist;
            let cut = (0.85 * (h - f64::from(fz[d]))).min(
                kc * pow(f64::from(acc[kc_cell]), 0.5)
                    * slope
                    * (0.6 + 0.8 * h2((kc_cell % n) as f64, (kc_cell / n) as f64, 77.0)),
            );
            e[kc_cell] = (f64::from(e[d]) + 1e-5).max(f64::from(e[kc_cell]).min(h - cut)) as f32;
        }
        // relax slopes a little
        let e2 = e.to_vec();
        for k in 0..nn {
            if sea[k] != 0 {
                continue;
            }
            let (i3, j3) = (k % n, k / n);
            if i3 == 0 || j3 == 0 || i3 == n - 1 || j3 == n - 1 {
                continue;
            }
            e[k] = (f64::from(e2[k])
                + 0.06
                    * (f64::from(e2[k - 1])
                        + f64::from(e2[k + 1])
                        + f64::from(e2[k - n])
                        + f64::from(e2[k + n])
                        - 4.0 * f64::from(e2[k]))) as f32;
        }
    }
}

struct VolcCtx<'a> {
    s: f64,
    setting: Setting,
    arc_off: f64,
    trend1: f64,
    on_ax: &'a dyn Fn(f64, f64) -> (f64, f64),
    /// Where the box of side `s` starts (G6 provinces; zero for the whole map).
    origin: (f64, f64),
}

/// 0 active, 1 dormant, 2 extinct.
fn age(rng: &mut Stream) -> usize {
    let a = rng.next();
    if a < 0.15 {
        0
    } else if a < 0.4 {
        1
    } else {
        2
    }
}

fn pick_weighted(list: &[(&'static str, f64)], rng: &mut Stream) -> &'static str {
    let total: f64 = list.iter().map(|l| l.1).sum();
    let mut r0 = rng.next() * total;
    for (name, w) in list {
        r0 -= w;
        if r0 <= 0.0 {
            return name;
        }
    }
    list[0].0
}

fn ed(kind: EdificeKind, x: f64, y: f64, h: f64, r: f64, age: usize) -> Edifice {
    Edifice {
        kind,
        x,
        y,
        h,
        r,
        r2: 0.0,
        angle: 0.0,
        age,
        flat: false,
    }
}

/// One volcanic province (`addProv` in the Atlas). `rng` is the stream it draws from.
fn add_province(
    ctx: &VolcCtx,
    sty: &[(&'static str, f64)],
    rng: &mut Stream,
    eds: &mut Vec<Edifice>,
    names: &mut Vec<&'static str>,
) {
    let s = ctx.s;
    let style = pick_weighted(sty, rng);
    let c0 = match ctx.setting {
        Setting::Subduction => {
            let u = (rng.next() - 0.5) * 0.7 * s;
            (ctx.on_ax)(u, -ctx.arc_off)
        }
        Setting::Rift => {
            let u = (rng.next() - 0.5) * 0.7 * s;
            let v = (rng.next() - 0.5) * 0.03 * s;
            (ctx.on_ax)(u, v)
        }
        _ => {
            let x = (0.25 + 0.65 * rng.next()) * s;
            let y = (0.15 + 0.7 * rng.next()) * s;
            (ctx.origin.0 + x, ctx.origin.1 + y)
        }
    };
    let fs = sqrt(s / 150.0).min(1.0);
    names.push(match style {
        "arc" => "volcanic arc",
        "single" => "lone stratovolcano",
        "plateau" => "high volcanic plateau",
        "caldera" => "caldera",
        "field" => "volcanic field with cones",
        "traps" => "basalt plateau (traps)",
        _ => "shield volcano",
    });
    match style {
        "single" => {
            let h = 1.6 + 1.6 * rng.next();
            let r = 9.0 + 7.0 * rng.next();
            let a = if rng.next() < 0.5 { 1 } else { age(rng) };
            eds.push(ed(EdificeKind::Strato, c0.0, c0.1, h, r, a));
            let mut pc = 0.0;
            while pc < (rng.next() * 3.0).floor() {
                let an = rng.next() * 6.28;
                let dd = 4.0 + 5.0 * rng.next();
                let h = 0.15 + 0.15 * rng.next();
                let r = 0.8 + 0.6 * rng.next();
                let a = age(rng);
                eds.push(ed(
                    EdificeKind::Cone,
                    c0.0 + dd * cos(an),
                    c0.1 + dd * sin(an),
                    h,
                    r,
                    a,
                ));
                pc += 1.0;
            }
        }
        "arc" => {
            let n_a = round(s * 0.9 / (30.0 + 30.0 * rng.next())).max(2.0);
            let mut aq = 0.0;
            while aq < n_a {
                let u = ((aq + 0.5) / n_a - 0.5) * 0.9 * s + (rng.next() - 0.5) * 12.0;
                let v = -ctx.arc_off + (rng.next() - 0.5) * 0.04 * s;
                let pa = (ctx.on_ax)(u, v);
                let h = 1.0 + 1.6 * rng.next();
                let r = 6.0 + 6.0 * rng.next();
                let a = age(rng);
                eds.push(ed(EdificeKind::Strato, pa.0, pa.1, h, r, a));
                aq += 1.0;
            }
        }
        "field" => {
            let a0 = (14.0 + 26.0 * rng.next()) * fs * (s / 300.0).max(1.0);
            let b0 = a0 * (0.5 + 0.4 * rng.next());
            let an0 = rng.next() * 3.14;
            let h = 0.3 + 0.4 * rng.next();
            eds.push(Edifice {
                kind: EdificeKind::Dome,
                x: c0.0,
                y: c0.1,
                h,
                r: a0,
                r2: b0,
                angle: an0,
                age: 2,
                flat: false,
            });
            let mut gq = 0.0;
            while gq < 1.0 + (rng.next() * 2.5).floor() {
                let gu = (rng.next() - 0.5) * a0;
                let gv = (rng.next() - 0.5) * b0;
                let h = 0.6 + 0.6 * rng.next();
                let r = 8.0 + 8.0 * rng.next() * fs;
                eds.push(ed(
                    EdificeKind::Strato,
                    c0.0 + gu * cos(an0) - gv * sin(an0),
                    c0.1 + gu * sin(an0) + gv * cos(an0),
                    h,
                    r,
                    2,
                ));
                gq += 1.0;
            }
            let n_c = round((12.0 + 30.0 * rng.next()) * fs);
            let chain = rng.next() < 0.6;
            let la = an0 + (rng.next() - 0.5) * 0.6;
            let mut cq = 0.0;
            while cq < n_c {
                let (cu, cv);
                if chain && cq < n_c * 0.6 {
                    cu = (cq / (n_c * 0.6) - 0.5) * a0 * 1.2;
                    cv = (rng.next() - 0.5) * 2.5;
                } else {
                    let rr0 = sqrt(rng.next());
                    let aa0 = rng.next() * 6.28;
                    cu = rr0 * cos(aa0) * a0;
                    cv = rr0 * sin(aa0) * b0;
                }
                let h = 0.08 + 0.2 * rng.next();
                let r = 0.6 + 0.8 * rng.next();
                let a = if rng.next() < 0.7 { 1 } else { 2 };
                eds.push(ed(
                    EdificeKind::Cone,
                    c0.0 + cu * cos(la) - cv * sin(la),
                    c0.1 + cu * sin(la) + cv * cos(la),
                    h,
                    r,
                    a,
                ));
                cq += 1.0;
            }
        }
        "plateau" => {
            let a1 = (0.12 + 0.12 * rng.next()) * s;
            let an1 = ctx.trend1;
            let h = 1.4 + 1.4 * rng.next();
            eds.push(Edifice {
                kind: EdificeKind::Dome,
                x: c0.0,
                y: c0.1,
                h,
                r: a1 * 1.6,
                r2: a1,
                angle: an1,
                age: 2,
                flat: true,
            });
            let mut bq2 = 0.0;
            while bq2 < 3.0 + (rng.next() * 4.0).floor() {
                let ba2 = rng.next() * 6.28;
                let br = a1 * (0.7 + 0.5 * rng.next());
                let h = 0.8 + 1.2 * rng.next();
                let r = 6.0 + 6.0 * rng.next();
                let a = age(rng);
                eds.push(ed(
                    EdificeKind::Strato,
                    c0.0 + br * 1.6 * cos(ba2) * 0.7,
                    c0.1 + br * sin(ba2) * 0.7,
                    h,
                    r,
                    a,
                ));
                bq2 += 1.0;
            }
        }
        "traps" => {
            let a2 = (0.15 + 0.15 * rng.next()) * s;
            let h = 0.4 + 0.5 * rng.next();
            let r2 = a2 * (0.6 + 0.3 * rng.next());
            let angle = rng.next() * 3.14;
            eds.push(Edifice {
                kind: EdificeKind::Dome,
                x: c0.0,
                y: c0.1,
                h,
                r: a2,
                r2,
                angle,
                age: 2,
                flat: true,
            });
        }
        "shield" => {
            let h = 1.0 + 2.0 * rng.next();
            let r = (18.0 + 25.0 * rng.next()) * fs;
            let a = if rng.next() < 0.6 { 0 } else { 1 };
            eds.push(ed(EdificeKind::Shield, c0.0, c0.1, h, r, a));
        }
        "caldera" => {
            let h = 0.5 + 0.6 * rng.next();
            let r = 5.0 + 7.0 * rng.next();
            eds.push(ed(EdificeKind::Caldera, c0.0, c0.1, h, r, 1));
            let mut cc = 0.0;
            while cc < 3.0 + (rng.next() * 6.0).floor() {
                let ca2 = rng.next() * 6.28;
                let cd2 = 8.0 + 14.0 * rng.next();
                let h = 0.1 + 0.2 * rng.next();
                let r = 0.7 + 0.7 * rng.next();
                let a = age(rng);
                eds.push(ed(
                    EdificeKind::Cone,
                    c0.0 + cd2 * cos(ca2),
                    c0.1 + cd2 * sin(ca2),
                    h,
                    r,
                    a,
                ));
                cc += 1.0;
            }
        }
        _ => {}
    }
}

/// An edifice's height at a point (km, added to the ground) and its fresh-lava cover (0..1),
/// or None when the point is outside it (`edAt` in the Atlas).
fn edifice_at(g: &Edifice, x: f64, y: f64, sd: f64) -> Option<(f64, f64)> {
    let dx = x - g.x;
    let dy = y - g.y;
    if g.kind == EdificeKind::Dome {
        let (ca3, sa3) = (cos(g.angle), sin(g.angle));
        let al = dx * ca3 + dy * sa3;
        let ac = -dx * sa3 + dy * ca3;
        let u = hypot(al / g.r, ac / g.r2) + 0.2 * (fbm(x / 12.0, y / 12.0, sd + 95.0, 3) - 0.5);
        if u > 1.2 {
            return None;
        }
        let hh2 = g.h
            * if g.flat {
                smoothc(1.1, 0.9, u)
            } else {
                smoothc(1.2, 0.2, u)
            };
        return Some((
            hh2,
            if g.flat {
                0.0
            } else {
                0.2 * smoothc(1.0, 0.5, u)
            },
        ));
    }
    let d = hypot(dx, dy);
    let rr = g.r * (0.85 + 0.3 * fbm(atan2(dy, dx) * 1.5 + g.x, d / 5.0, sd + 96.0, 2));
    let u = d / rr;
    if u > 1.05 {
        return None;
    }
    let cov = smoothc(1.05, 0.6, u);
    let hh = match g.kind {
        EdificeKind::Strato => {
            let mut hh =
                g.h * pow((1.0 - u).max(0.0), 1.7) - if u < 0.05 { g.h * 0.08 } else { 0.0 };
            if g.age == 2 {
                hh *= 0.7;
            }
            hh
        }
        EdificeKind::Cone => {
            g.h * pow((1.0 - u).max(0.0), 1.1) - if u < 0.2 { g.h * 0.3 } else { 0.0 }
        }
        EdificeKind::Shield => g.h * pow((1.0 - u * u).max(0.0), 1.6),
        _ => g.h * exp(-pow((u - 0.85) / 0.18, 2.0)) - if u < 0.8 { g.h * 0.35 } else { 0.0 },
    };
    Some((hh, cov * YOUTH[g.age]))
}

#[cfg(test)]
mod fronts_tests {
    use super::*;

    const BASE: &str = "G3_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5";

    #[test]
    fn rain_fronts_read_from_the_code() {
        assert!(WorldSettings::parse(BASE).unwrap().fronts.is_empty());
        let ws = WorldSettings::parse(&format!("{BASE}_FW70+S30w")).unwrap();
        assert_eq!(ws.fronts.len(), 2);
        assert_eq!(ws.fronts[0].from_deg, 270.0);
        assert!((ws.fronts[0].share - 0.7).abs() < 1e-9);
        assert_eq!(ws.fronts[1].from_deg, 180.0);
        assert_eq!(ws.fronts[1].seasons, vec![Season::Winter]);
        assert!(ws.fronts[0].seasons.is_empty());
        let ws = WorldSettings::parse(&format!("{BASE}_FW70+S30wp")).unwrap();
        assert_eq!(ws.fronts[1].seasons, vec![Season::Winter, Season::Spring]);
        let ws = WorldSettings::parse(&format!("{BASE}_FWSW1+NNE1")).unwrap();
        assert_eq!(ws.fronts[0].from_deg, 247.5);
        assert!((ws.fronts[1].share - 0.5).abs() < 1e-9);
        for bad in ["FX50", "FW", "FW50q", "FW0", "FW50ww", "FW50wpsa"] {
            assert!(
                WorldSettings::parse(&format!("{BASE}_{bad}")).is_err(),
                "{BASE}_{bad} should be refused"
            );
        }
        assert!(WorldSettings::parse("S100_R3_T10_P900_C1_W1_Acollision_D0.6_FW100").is_err());
    }

    #[test]
    fn world_codes_out_of_range_are_refused() {
        // (code review, 15 Dec) values a player or another machine could send
        for bad in [
            "G2_S1e9_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5",
            "G2_SNaN_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5",
            "G2_S-100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5",
            "G2_S100_R3_Tinf_P900_C1_W1_Acollision_D0.6_Y0.5",
            "G2_S100_R3_T10_P900_C1_W1e300_Acollision_D0.6_Y0.5",
            "G2_S100_R3_T10_P900_C2_W1_Acollision_D0.6_Y0.5",
            "G2_S100_R3_T10_P900_C1_W1_Acollision_D7_Y0.5",
            "G2_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y-1",
            "G2_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5_FW1e9",
        ] {
            assert!(
                WorldSettings::parse(bad).is_err(),
                "{bad} should be refused"
            );
        }
        assert!(WorldSettings::parse("G3_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5").is_ok());
    }

    #[test]
    fn air_followed_from_the_west_matches_the_rows() {
        // a ridge across the middle: the turned grid must give the rows' answer
        let (n, kmpp) = (64usize, 1.0);
        let e: Vec<f32> = (0..n * n)
            .map(|k| {
                let i = (k % n) as f32;
                (1.5 - ((i - 30.0) / 4.0).powi(2)).max(0.0)
            })
            .collect();
        let sea = vec![0u8; n * n];
        let rows = super::super::v2::moisture(&e, &sea, n, kmpp);
        let (turned, u) = super::super::v2::moisture_dir(&e, &sea, n, kmpp, 1.0, 0.0, 1.0);
        for k in 0..n * n {
            assert!(
                (rows[k] - turned[k]).abs() < 0.02,
                "cell {k}: {} {}",
                rows[k],
                turned[k]
            );
        }
        assert!(u[0] < 0.02 && u[n - 1] > 0.98);
    }
}

#[cfg(test)]
mod sea_side_tests {
    use super::*;

    #[test]
    fn sea_sides_read_from_the_code() {
        let p = |c: &str| {
            WorldSettings::parse(&format!("G4_S30_R3_T10_P900_{c}_W1_Acollision_D0.6_Y0.5"))
        };
        assert_eq!(p("C0").unwrap().sea_sides, 0);
        assert_eq!(p("C1").unwrap().sea_sides, SEA_W);
        assert_eq!(p("CW").unwrap().sea_sides, SEA_W);
        assert_eq!(p("CNE").unwrap().sea_sides, SEA_N | SEA_E);
        assert!(p("CNES").unwrap().coast);
        // never four sides (a world is not an island), no side twice, no other letter
        for bad in ["CNESW", "CNN", "CX", "C2"] {
            assert!(p(bad).is_err(), "{bad} should be refused");
        }
        // letters need version 4
        assert!(WorldSettings::parse("G3_S30_R3_T10_P900_CN_W1_Acollision_D0.6_Y0.5").is_err());
    }

    /// The sea lies only on its sides and reaches at most a quarter of the side inland (user,
    /// 18 Dec); a land side has no sea along it.
    #[test]
    fn sea_stays_within_a_quarter_of_its_sides() {
        let table = crate::worldgen::biomes::load_default().unwrap();
        for (c, set) in [("CN", "collision"), ("CES", "subduction"), ("CNWS", "rift")] {
            let code = format!("G4_S60_R3_T10_P900_{c}_W3_A{set}_D0.6_Y0.5");
            let ws = WorldSettings::parse(&code).unwrap();
            let w = generate(&ws, &table);
            let (n, s) = (w.n, ws.size_km);
            let mut along = [0usize; 4]; // sea cells on the outer ring of each side: N E S W
            for k in 0..n * n {
                if w.sea[k] == 0 {
                    continue;
                }
                let (x, y) = (
                    ((k % n) as f64 + 0.5) * w.kmpp,
                    ((k / n) as f64 + 0.5) * w.kmpp,
                );
                let d = [(SEA_N, y), (SEA_E, s - x), (SEA_S, s - y), (SEA_W, x)]
                    .iter()
                    .filter(|(b, _)| ws.sea_sides & b != 0)
                    .map(|&(_, d)| d)
                    .fold(f64::INFINITY, f64::min);
                assert!(
                    d <= 0.25 * s + w.kmpp,
                    "{code}: sea {d:.1} km from its sides"
                );
                let (i, j) = (k % n, k / n);
                for (side, on) in [j == 0, i == n - 1, j == n - 1, i == 0]
                    .into_iter()
                    .enumerate()
                {
                    along[side] += usize::from(on);
                }
            }
            for (side, b) in [SEA_N, SEA_E, SEA_S, SEA_W].into_iter().enumerate() {
                if ws.sea_sides & b != 0 {
                    assert!(along[side] * 2 > n, "{code}: side {side} is mostly land");
                }
            }
        }
    }
}
