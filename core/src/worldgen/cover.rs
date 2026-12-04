//! Ground and vegetation of the 20 m detail map (M1 step 2c-1), ported from the Biome Atlas
//! prototype's climate cover (v60 to v62: `GRDT`, `VEGT`, `rockM`, `forM`, `dryness`, `marshM`,
//! `scrubM`, `tundra`, `steppe`, `forD0`, `vegD`).
//!
//! Each cell gets a ground type, a vegetation type and a vegetation density, from the climate at
//! the cell's real height (6.5 °C per km above the sheet's ground, warmer on slopes facing
//! south), the rain, the slope, the rock and the water nearby. Like the terrain, it is a pure
//! function of the cell's world position, so tiles stay seamless.
//!
//! The two type tables are game data (`data/source/world/ground_types.csv` and
//! `vegetation_types.csv`); a type's code is its row in the table.
//!
//! Not yet (later 2c steps): ice and glaciers, boulder chaos, gravel beds, lava, badlands, salt
//! pans, dunes, fans, bogs with polygons, geothermal crust. Their codes exist already.

use std::sync::OnceLock;

use serde::Deserialize;

use super::global::Global;
use super::js::smoothc;
use super::noise::fbm;

/// Ground codes (rows of ground_types.csv).
pub const G_SOIL: u8 = 0;
pub const G_ROCK: u8 = 1;
pub const G_SCREE: u8 = 2;
pub const G_MARSH: u8 = 5;
pub const G_SAND: u8 = 6;
pub const G_WATER: u8 = 13;
pub const G_BEACH: u8 = 18;
pub const G_BOG: u8 = 20;

/// Vegetation codes (rows of vegetation_types.csv).
pub const V_NONE: u8 = 0;
pub const V_GRASS: u8 = 1;
pub const V_STEPPE: u8 = 2;
pub const V_TUNDRA: u8 = 3;
pub const V_SCRUB: u8 = 4;
pub const V_FOREST: u8 = 5;
pub const V_RAINFOREST: u8 = 6;
pub const V_REEDS: u8 = 7;
pub const V_HEATH: u8 = 8;
pub const V_KRUMMHOLZ: u8 = 9;
pub const V_SWAMPFOREST: u8 = 10;

/// A vegetation type, as the data gives it.
#[derive(Clone, Debug, Deserialize)]
pub struct VegType {
    pub id: String,
    pub density_min: f64,
    pub density_max: f64,
}

/// A ground type, as the data gives it.
#[derive(Clone, Debug, Deserialize)]
pub struct GroundType {
    pub id: String,
    pub mobility_weight: f64,
}

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The vegetation table, read once from the game data.
pub fn veg_types() -> &'static [VegType] {
    static T: OnceLock<Vec<VegType>> = OnceLock::new();
    T.get_or_init(|| {
        let p = root().join("data/game/world/vegetation_types.json");
        let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
    })
}

/// The ground table, read once from the game data.
pub fn ground_types() -> &'static [GroundType] {
    static T: OnceLock<Vec<GroundType>> = OnceLock::new();
    T.get_or_init(|| {
        let p = root().join("data/game/world/ground_types.json");
        let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
    })
}

/// What the terrain of a cell already knows, for its cover.
pub struct Site {
    /// Position, km.
    pub x: f64,
    pub y: f64,
    /// Height, km.
    pub e: f64,
    /// Slope (km per km) and its north-south part (positive: the ground rises to the south,
    /// so the slope faces north).
    pub slope: f64,
    pub ey: f64,
    /// Rock: 0 crystalline, 1 limestone, 2 soft, 3 volcanic.
    pub rock: u8,
    /// The cell holds water (stream, river, lake, sea, seasonal bed).
    pub wet_cell: bool,
    /// The cell holds standing or running water (not a seasonal bed).
    pub water: bool,
    /// Distance to the nearest stream line beyond its half-width, km (large when none near).
    pub stream_d: f64,
    /// Width of that stream, m.
    pub stream_w: f64,
    /// Lake or sea within about 60 m, and sea within about 40 m.
    pub near_still: bool,
    pub near_sea: bool,
}

/// The cover of one cell: (ground code, vegetation code, vegetation density 0 to 1).
pub fn cover(g: &Global, s: &Site, sd: f64) -> (u8, u8, f64) {
    if s.water {
        return (G_WATER, V_NONE, 0.0);
    }
    let (x, y) = (s.x, s.y);
    let n = g.n;
    let gk = g.m / 1000.0;
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    let at = |v: &[f32]| lin(v, n, fx, fy);
    // the region's own warmth (the sheet's ground) and the cell's, at its real height, warmer on
    // slopes facing south (prototype Tat: +3.5 °C at most)
    let t0 = at(&g.t);
    let south = (-s.ey).clamp(-0.6, 0.6);
    let t = t0 - 6.5 * (s.e - at(&g.t_at)) + 3.5 * south;
    let p = at(&g.p);
    // facing north (the ground rises to the south): shaded, so moister (design: north faces
    // keep trees)
    let north = (s.ey * 2.0).clamp(-0.6, 0.6);
    // near flowing water: the banks of streams and rivers stay green
    let by_stream =
        s.stream_d < 0.06 || (s.stream_w >= 6.0 && s.stream_d < 0.09 + s.stream_w / 1000.0);
    // near standing water or a big river (prototype: distBig < main width + 25 px)
    let near_w = s.near_still || (s.stream_w >= 6.0 && s.stream_d < 0.125 + s.stream_w / 2000.0);

    // rock: steep faces (steeper still in hot, wet country, where plants hold on), and frost
    // shattered ground in the cold. The steepness limit wavers, so rock comes in patches.
    let s85 = 0.6 * (1.0 + 0.5 * (fbm(x / 0.15, y / 0.15, sd + 700.0, 2) - 0.5));
    let warm_wet = smoothc(18.0, 22.0, t) * smoothc(1300.0, 1800.0, p);
    // cold lowlands (permafrost plains) stay covered far colder than cold mountains
    let pf_low = smoothc(-1.5, -5.0, t0) * smoothc(0.6, 0.25, at(&g.relief));
    // frost-bare ground (calibrated to the biome table, 4 Dec: tundra lives to -12 °C): from
    // -6 °C on slopes, colder on flat ground, far colder on cold lowland plains
    let flat = smoothc(0.15, 0.03, s.slope);
    let frost =
        -6.0 - 4.0 * flat - 10.0 * pf_low + 2.0 * (fbm(x / 0.3, y / 0.3, sd + 702.0, 2) - 0.5);
    let rock_m = ((s.slope - s85 * (1.0 + 0.6 * warm_wet)) / (0.12 * s85)).max((frost - t) / 0.6);
    let s50 = 0.3;
    let scree_m = (rock_m + 0.8)
        .min((s.slope - s50) / 0.05)
        .min(if t < 3.0 || s.rock == 1 { 1.0 } else { -1.0 });
    // dryness: rain against warmth, drier on slopes facing south, wetter facing north and by water
    let dry = (350.0 + 28.0 * t.max(0.0) - p) / 120.0
        - 1.6 * north
        - 1.2 * f64::from(u8::from(by_stream))
        + 1.4 * (fbm(x / 0.35, y / 0.35, sd + 714.0, 4) - 0.5);
    // marsh: flat, wet (or cold and not too dry), near water or in damp hollows, not frozen hard
    let marsh_m = ((0.05 - s.slope) / 0.012)
        .min(
            ((p - 550.0 + 250.0 * f64::from(u8::from(near_w))) / 100.0).max(if t < 3.0 {
                (p - 300.0) / 100.0
            } else {
                -1.0
            }),
        )
        .min(
            (fbm(x / 0.25, y / 0.25, sd + 711.0, 2) - 0.58 + 0.2 * f64::from(u8::from(near_w)))
                / 0.04,
        )
        .min((t + 6.0) / 1.0)
        .min(-rock_m);
    let beach_m = if s.near_sea && s.e < 0.004 && s.slope < 0.12 {
        1.0
    } else {
        -1.0
    };
    let desert_m = ((150.0 - p) / 40.0).min(-rock_m);

    // ground, in the prototype's order
    let ground = if rock_m > 0.0 {
        G_ROCK
    } else if marsh_m > 0.0 {
        if t0 < 4.0 { G_BOG } else { G_MARSH }
    } else if beach_m > 0.0 {
        G_BEACH
    } else if desert_m > 0.0 {
        G_SAND
    } else if scree_m > 0.0 {
        G_SCREE
    } else {
        G_SOIL
    };
    if matches!(ground, G_ROCK | G_BEACH | G_SAND) || s.wet_cell {
        return (ground, V_NONE, 0.0);
    }

    // forest: above the tree line (+1.3 °C a year in temperate lands, lower in cold ones), not
    // too dry, not on bare ground, with rare clearings; never in a stream bed
    let bare = rock_m.max(if t > 16.0 && p > 1400.0 {
        -1.0
    } else {
        marsh_m
    });
    // tree line: -4.5 °C in cold lands (between tundra, to -3 °C, and taiga, from -6 °C, in the
    // biome table), +1.3 °C in temperate mountains
    let tl = -4.5 + 5.8 * smoothc(-3.0, 3.0, t0);
    let for_m = ((t - tl + 0.35 * (fbm(x / 0.3, y / 0.3, sd + 731.0, 2) - 0.5))
        / (0.6 - 0.4 * smoothc(0.0, 3.0, t0)))
    .min(-bare - 0.2)
    .min(-dry)
    .min((fbm(x / 0.55, y / 0.55, sd + 710.0, 3) - 0.16) / 0.05)
    .min(if s.stream_d < 0.0125 { -1.0 } else { 1.0 });
    let tundra_m = ((0.5 - 4.0 * smoothc(0.0, 3.0, t0) - t) / 0.8).min(-for_m);
    let veg_d = |v: u8, so: f64| {
        let ty = &veg_types()[v as usize];
        let z = fbm(x / 0.2, y / 0.2, sd + 740.0 + so, 3);
        ty.density_min + (ty.density_max - ty.density_min) * ((z - 0.3) / 0.4).clamp(0.0, 1.0)
    };
    if for_m > 0.0 || (marsh_m > 0.0 && for_m > -0.5 && t > 16.0 && p > 1400.0) {
        // density falls towards the edge: the outer belt is open woodland
        let d0 = ((p - 250.0) / 750.0).clamp(0.3, 1.0)
            * (0.75 + 0.5 * fbm(x / 0.3, y / 0.3, sd + 712.0, 3));
        let d = (d0 * (0.45 + 0.55 * smoothc(0.0, 2.5, for_m))).clamp(0.0, 1.0);
        let v = if matches!(ground, G_MARSH | G_BOG) {
            V_SWAMPFOREST
        } else if t > 20.0 && p > 1500.0 {
            V_RAINFOREST
        } else if t - tl < 0.7 && t0 - t > 3.0 {
            V_KRUMMHOLZ
        } else {
            V_FOREST
        };
        let ty = &veg_types()[v as usize];
        return (ground, v, d.clamp(ty.density_min, ty.density_max));
    }
    let v = if ground == G_BOG {
        V_HEATH
    } else if ground == G_MARSH {
        V_REEDS
    } else if tundra_m > 0.0 {
        V_TUNDRA
    } else if dry > 0.0 {
        // scrub on the steeper dry slopes, in patches
        let scrub_m =
            ((s.slope - 0.07) / 0.03).min((fbm(x / 0.15, y / 0.15, sd + 736.0, 3) - 0.5) / 0.05);
        if scrub_m > 0.0 { V_SCRUB } else { V_STEPPE }
    } else {
        V_GRASS
    };
    (ground, v, veg_d(v, f64::from(v) * 7.0))
}

/// Bilinear read of a grid of the global pass.
fn lin(v: &[f32], n: usize, fx: f64, fy: f64) -> f64 {
    let fx = fx.clamp(0.0, n as f64 - 1.0);
    let fy = fy.clamp(0.0, n as f64 - 1.0);
    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
    let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
    let a = f64::from(v[y0 * n + x0]) * (1.0 - tx) + f64::from(v[y0 * n + x1]) * tx;
    let b = f64::from(v[y1 * n + x0]) * (1.0 - tx) + f64::from(v[y1 * n + x1]) * tx;
    a * (1.0 - ty) + b * ty
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_match_the_data_tables() {
        let g = ground_types();
        for (code, id) in [
            (G_SOIL, "soil"),
            (G_ROCK, "rock"),
            (G_SCREE, "scree"),
            (G_MARSH, "marsh"),
            (G_SAND, "sand"),
            (G_WATER, "water"),
            (G_BEACH, "beach"),
            (G_BOG, "bog"),
        ] {
            assert_eq!(g[code as usize].id, id, "ground code {code}");
        }
        let v = veg_types();
        for (code, id) in [
            (V_NONE, "none"),
            (V_GRASS, "grass"),
            (V_STEPPE, "steppe"),
            (V_TUNDRA, "tundra"),
            (V_SCRUB, "scrub"),
            (V_FOREST, "forest"),
            (V_RAINFOREST, "rainforest"),
            (V_REEDS, "reeds"),
            (V_HEATH, "heath"),
            (V_KRUMMHOLZ, "krummholz"),
            (V_SWAMPFOREST, "swampforest"),
        ] {
            assert_eq!(v[code as usize].id, id, "vegetation code {code}");
        }
    }
}
