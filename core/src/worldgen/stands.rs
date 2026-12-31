//! Forest stands (M1 step 2c-5; user, 29 Nov): inside a forest, patches of species. Each patch
//! is one stand of `data/source/world/forest_stands.csv`, a mix of the trees of the fauna and
//! flora tables. The climate and the site say which stands can grow at a place; slow noises, one
//! per stand, say which of them holds it, so patches have all sizes and shapes, interfinger,
//! and fade into other mixes with height and rain. The colours through the year follow each
//! tree's own calendar (`tree_calendar.csv`), read by the drawing.
//!
//! A pure function of the cell's world position, like the cover. All values Proposed.

use std::sync::OnceLock;

use serde::Deserialize;

use super::cover::{self, Cover, Site, lin};
use super::global::Global;
use super::noise::fbm;

/// Seed offset of this module's noises (2000 to 2099).
const SEED: f64 = 2000.0;
/// Seed offset of the shrub stands' noises (2100 to 2199).
const SHRUB_SEED: f64 = 2100.0;
/// No stand (no trees).
pub const NONE: u8 = 0;

#[derive(Deserialize)]
struct Row {
    id: String,
    #[serde(default)]
    species_mix: String,
    site: String,
    t_min: f64,
    t_max: f64,
    p_min: f64,
    p_max: f64,
    weight: f64,
}

#[derive(Deserialize)]
struct Tree {
    id: String,
    form: String,
    #[serde(default)]
    evergreen: bool,
}

/// Where a stand can grow (column Site).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ground {
    None,
    Upland,
    Wet,
    Fog,
    Gallery,
    Krummholz,
    Mangrove,
    Volcanic,
    Foreland,
    Tundra,
    Heath,
    Scrub,
    /// Mountains of hot lands.
    Highland,
}

/// A forest stand, as the data gives it.
pub struct Stand {
    pub id: String,
    /// The tree form of its main species (`cover::F_*`).
    pub form: u8,
    /// Its main species loses its leaves in a cold season.
    deciduous: bool,
    ground: Ground,
    t: (f64, f64),
    p: (f64, f64),
    weight: f64,
}

/// The forest stands, read once from the game data.
pub fn table() -> &'static [Stand] {
    static T: OnceLock<Vec<Stand>> = OnceLock::new();
    T.get_or_init(|| load("forest_stands.json"))
}

/// The shrub stands of tundra, heath and scrub, read once from the game data.
pub fn shrubs() -> &'static [Stand] {
    static T: OnceLock<Vec<Stand>> = OnceLock::new();
    T.get_or_init(|| load("shrub_stands.json"))
}

fn load(file: &str) -> Vec<Stand> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/game/world");
    let read = |f: &str| {
        let p = dir.join(f);
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
    };
    let rows: Vec<Row> =
        serde_json::from_str(&read(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
    let trees: Vec<Tree> = serde_json::from_str(&read("tree_calendar.json"))
        .unwrap_or_else(|e| panic!("tree_calendar.json: {e}"));
    rows.into_iter()
        .map(|r| {
            let main = r.species_mix.split(':').next().unwrap_or("").trim();
            let tree = trees.iter().find(|t| t.id == main);
            let deciduous = tree.is_some_and(|t| !t.evergreen);
            let form = match tree.map(|t| t.form.as_str()) {
                Some("conifer") => cover::F_CONIFER,
                Some("tropical") => cover::F_TROPICAL,
                _ => cover::F_BROADLEAF,
            };
            let ground = match r.site.as_str() {
                "none" => Ground::None,
                "upland" => Ground::Upland,
                "wet" => Ground::Wet,
                "fog" => Ground::Fog,
                "gallery" => Ground::Gallery,
                "krummholz" => Ground::Krummholz,
                "mangrove" => Ground::Mangrove,
                "volcanic" => Ground::Volcanic,
                "foreland" => Ground::Foreland,
                "tundra" => Ground::Tundra,
                "heath" => Ground::Heath,
                "scrub" => Ground::Scrub,
                "highland" => Ground::Highland,
                s => panic!("{file}: unknown site {s} ({})", r.id),
            };
            Stand {
                id: r.id,
                form,
                deciduous,
                ground,
                t: (r.t_min, r.t_max),
                p: (r.p_min, r.p_max),
                weight: r.weight,
            }
        })
        .collect()
}

/// Mean yearly temperature at a cell's height, °C, warmer on slopes facing south (as `cover`).
pub fn warmth(g: &Global, x: f64, y: f64, e: f64, ey: f64) -> f64 {
    let gk = g.m / 1000.0;
    let at = |v: &[f32]| lin(v, g.n, x / gk - 0.5, y / gk - 0.5);
    at(&g.t) - 6.5 * (e - at(&g.t_at)) + 3.5 * (-ey).clamp(-0.6, 0.6)
}

/// Mean yearly temperature at sea level from which a land is a hot one, whose mountains carry
/// cloud forest and highland shrubs, °C (Proposed).
pub const HOT_LAND: f64 = 20.0;

/// How far below the warmth of the sea shore the high country of a hot land begins, °C (some
/// 770 m up).
const HIGH_UP: f64 = 5.0;

/// Whether a place lies in the fog belt of a hot land's mountains: high enough, cooler than
/// 19 °C, rainy, among real relief. v8 (user, 31 Dec): the height is told by the warmth of the
/// sea shore; before, by that of the world sheet's ground, which is the mountain's own, so
/// cloud forest never grew. All its limits waver, so it comes in ragged tongues.
fn fog_belt(g: &Global, x: f64, y: f64, t: f64, p: f64, sd: f64) -> bool {
    let gk = g.m / 1000.0;
    let at = |v: &[f32]| lin(v, g.n, x / gk - 0.5, y / gk - 0.5);
    let t0 = at(&g.t);
    if g.version < 8 {
        return t0 > 16.0 && t0 - t > 5.0 && p > 1300.0;
    }
    let sea = t0 + 6.5 * at(&g.t_at);
    let wide = fbm(x / 0.9, y / 0.9, sd + 3892.0, 4) - 0.5;
    let fine = fbm(x / 0.14, y / 0.14, sd + 3893.0, 3) - 0.5;
    sea > HOT_LAND
        && t < (sea - HIGH_UP).min(19.0) + 2.4 * wide + 1.4 * fine
        && p > 1300.0 + 500.0 * wide
        && at(&g.relief) > 0.3 + 0.3 * wide
}

/// The stand of a cell whose cover is `cv` (`NONE` where no tree grows).
pub fn stand(g: &Global, s: &Site, cv: &Cover, sd: f64) -> u8 {
    let forest = matches!(
        cv.veg,
        cover::V_FOREST
            | cover::V_RAINFOREST
            | cover::V_SWAMPFOREST
            | cover::V_KRUMMHOLZ
            | cover::V_MANGROVE
    );
    if !forest && cv.trees <= 0.0 {
        return NONE;
    }
    let (x, y) = (s.x, s.y);
    let gk = g.m / 1000.0;
    let at = |v: &[f32]| lin(v, g.n, x / gk - 0.5, y / gk - 0.5);
    let t0 = at(&g.t);
    let t = warmth(g, x, y, s.e, s.ey);
    // rain: the banks of a stream count as moister, slopes facing south as drier
    let p = at(&g.p) * (1.0 + 0.3 * s.ey.clamp(-0.6, 0.6))
        + if s.stream_d < 0.04 { 150.0 } else { 0.0 };
    // the foot of a brook is wet ground in a forest: alders line it
    let bank = s.perm_d < 0.018 && s.slope < 0.15;
    let sav = super::savanna::mask(t0, at(&g.p)) * super::savanna::season(g, at(&g.warm)) > 0.5;
    let want = match cv.veg {
        cover::V_KRUMMHOLZ => Ground::Krummholz,
        cover::V_MANGROVE => Ground::Mangrove,
        cover::V_SWAMPFOREST => Ground::Wet,
        _ if s.ice_d < 0.35 && !forest => Ground::Foreland,
        cover::V_FOREST if sav && (s.seas_d < 0.35 || s.perm_d < 0.35) => Ground::Gallery,
        _ if fog_belt(g, x, y, t, p, sd) => Ground::Fog,
        _ if bank => Ground::Wet,
        _ => Ground::Upland,
    };
    // the tropics (A8, Proposed: 22 °C or more at sea level) have no cold season: a stand
    // whose main species sheds its leaves must be one of hot lands (up to over 20 °C), so a
    // mountain there never takes autumn colours
    let tropics = t0 + 6.5 * at(&g.t_at) >= 22.0;
    choose(table(), x, y, t, p, sd + SEED, |st| {
        (st.ground == want
            || st.ground == Ground::Volcanic && want == Ground::Upland && s.rock == 3)
            && !(tropics && st.deciduous && st.t.1 <= 20.0)
    })
}

/// The shrub stand of a cell whose cover is `cv` (`NONE` outside tundra, heath and scrub).
pub fn shrub(g: &Global, s: &Site, cv: &Cover, sd: f64) -> u8 {
    let want = match cv.veg {
        cover::V_TUNDRA => Ground::Tundra,
        cover::V_HEATH => Ground::Heath,
        cover::V_SCRUB => Ground::Scrub,
        _ => return NONE,
    };
    let (x, y) = (s.x, s.y);
    let gk = g.m / 1000.0;
    let at = |v: &[f32]| lin(v, g.n, x / gk - 0.5, y / gk - 0.5);
    let t0 = at(&g.t);
    let t = warmth(g, x, y, s.e, s.ey);
    let p = at(&g.p) * (1.0 + 0.3 * s.ey.clamp(-0.6, 0.6));
    let high = if g.version >= 8 {
        let sea = t0 + 6.5 * at(&g.t_at);
        sea > HOT_LAND && t < sea - HIGH_UP
    } else {
        t0 > 16.0 && t0 - t > 5.0
    };
    let want = if high { Ground::Highland } else { want };
    choose(shrubs(), x, y, t, p, sd + SHRUB_SEED, |st| {
        st.ground == want || st.ground == Ground::Volcanic && s.rock == 3
    })
}

/// The stand of `rows` that holds a place, among those that `fits` its site.
fn choose(
    rows: &[Stand],
    x: f64,
    y: f64,
    t: f64,
    p: f64,
    seed: f64,
    fits: impl Fn(&Stand) -> bool,
) -> u8 {
    // patches bent by a noise, so their borders run into each other
    let (wx, wy) = (
        x + 0.25 * (fbm(x / 0.4, y / 0.4, seed, 2) - 0.5),
        y + 0.25 * (fbm(x / 0.4, y / 0.4, seed + 1.0, 2) - 0.5),
    );
    // patches larger in some parts of the country than in others
    let wide = 0.35 + 0.75 * fbm(x / 6.0, y / 6.0, seed + 2.0, 2);
    let big = super::js::smoothc(0.55, 0.95, wide);
    let mut best = (f64::MIN, NONE);
    for (i, st) in rows.iter().enumerate() {
        if !fits(st) {
            continue;
        }
        // how well the climate suits it, 0.5 at its limits
        let fit = ((t - st.t.0).min(st.t.1 - t) / 1.6).min((p - st.p.0).min(st.p.1 - p) / 130.0);
        let w = (fit + 0.5).clamp(0.0, 1.0);
        let score = if w > 0.0 {
            let o = seed + 10.0 + i as f64 * 3.0;
            let n = (1.0 - big) * fbm(wx / 0.4, wy / 0.4, o, 3)
                + big * fbm(wx / 1.1, wy / 1.1, o + 1.0, 4);
            st.weight * w * (0.5 + 2.2 * (n - 0.5)).max(0.05)
        } else {
            // nothing suits: the nearest
            fit
        };
        if score > best.0 {
            best = (score, i as u8);
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stand_table_reads() {
        let t = table();
        assert_eq!(t[NONE as usize].id, "none");
        for g in [
            Ground::Upland,
            Ground::Wet,
            Ground::Fog,
            Ground::Gallery,
            Ground::Krummholz,
            Ground::Mangrove,
            Ground::Volcanic,
            Ground::Foreland,
        ] {
            assert!(t.iter().any(|s| s.ground == g), "no stand for {g:?}");
        }
        for s in &t[1..] {
            assert!(s.t.0 < s.t.1 && s.p.0 < s.p.1 && s.weight > 0.0, "{}", s.id);
        }
    }

    #[test]
    fn the_shrub_table_reads() {
        let t = shrubs();
        assert_eq!(t[NONE as usize].id, "none");
        for g in [
            Ground::Tundra,
            Ground::Heath,
            Ground::Scrub,
            Ground::Highland,
            Ground::Volcanic,
        ] {
            assert!(t.iter().any(|s| s.ground == g), "no shrub stand for {g:?}");
        }
        for s in &t[1..] {
            assert!(s.t.0 < s.t.1 && s.p.0 < s.p.1 && s.weight > 0.0, "{}", s.id);
        }
    }
}
