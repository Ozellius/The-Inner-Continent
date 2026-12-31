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
//! Ice, icefalls, moraines and polygon ground come from the cold features (2c-4a).
//! Not yet (later 2c steps): boulder chaos, lava, badlands, salt
//! pans, dunes, fans, bogs with polygons, geothermal crust. Their codes exist already.

use std::sync::OnceLock;

use serde::Deserialize;

use super::global::Global;
use super::js::smoothc;
use super::noise::{fbm, fbm_free};

/// Ground codes (rows of ground_types.csv).
pub const G_SOIL: u8 = 0;
pub const G_ROCK: u8 = 1;
pub const G_SCREE: u8 = 2;
pub const G_BOULDERS: u8 = 3;
pub const G_GRAVEL: u8 = 4;
pub const G_MARSH: u8 = 5;
pub const G_SAND: u8 = 6;
/// Snow lying on after the winter (late snow in tundra gullies, review D7).
pub const G_SNOW: u8 = 7;
pub const G_ICE: u8 = 14;
pub const G_ICEFALL: u8 = 15;
pub const G_MORAINE: u8 = 16;
pub const G_POLYGONS: u8 = 21;
pub const G_WATER: u8 = 13;
pub const G_BEACH: u8 = 18;
pub const G_BOG: u8 = 20;
/// A seasonal flat: clay flooded part of the year (wetlands, 2c-4h).
pub const G_CLAYFLAT: u8 = 19;
pub const G_FAN: u8 = 22;
/// A salt pan (2c-4b): the flat white floor of a closed hollow in dry country.
pub const G_SALT: u8 = 10;
/// Bare badland clay (2c-4b): gullied soft beds below a rim.
pub const G_BAD: u8 = 9;
/// Karst pavement (2c-4c): bare limestone cut by joints (lapiaz).
pub const G_LAP: u8 = 23;
/// Under this much rain (mm) open ground is sand; the limit wavers from place to place.
pub fn sand_rain(x: f64, y: f64, sd: f64) -> f64 {
    150.0 + 120.0 * (fbm(x / 0.6, y / 0.6, sd + 718.0, 3) - 0.5)
}

/// `sand_rain` for ground of mean temperature `t` (°C) (user, 20 Dec; Proposed): a cold desert
/// is stony ground and tundra or steppe more than sand, so the limit falls with the desert
/// limit (about 10 mm per °C + 70 mm) below 8 °C, to 30 % at −4 °C and colder; never higher.
pub fn sand_rain_t(x: f64, y: f64, sd: f64, t: f64) -> f64 {
    sand_rain(x, y, sd) * ((10.0 * t + 70.0) / 150.0).clamp(0.3, 1.0)
}

/// Rough young lava (2c-4d): flows and the tops of young vents.
pub const G_LAVA: u8 = 8;
/// Volcanic sand and ash (2c-4d): lahar floors and the ash flats around an active vent.
pub const G_ASH: u8 = 11;
/// Tidal mud (mangrove coasts and mudflats, 2c-4e part 2).
pub const G_MUD: u8 = 24;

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
pub const V_MANGROVE: u8 = 11;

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

/// Tree forms, for scattered trees and forest symbols (prototype `kindFn`): broadleaf, conifer,
/// tropical. Forest stands (2c-5) will refine them.
pub const F_BROADLEAF: u8 = 0;
pub const F_CONIFER: u8 = 1;
pub const F_TROPICAL: u8 = 2;
/// Flat-topped thorn trees of the savanna (2c-4f, Atlas acacia).
pub const F_THORN: u8 = 3;

/// The cover of one cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cover {
    /// Ground code (row of ground_types.csv).
    pub ground: u8,
    /// Vegetation code (row of vegetation_types.csv).
    pub veg: u8,
    /// Vegetation density, 0 to 1, inside the type's range (0 with no vegetation).
    pub density: f64,
    /// Scattered trees outside forest: the chance that a 25 m square holds a tree, 0 to 1
    /// (lone trees beyond forest edges, trees on warm steppe and savanna, gallery trees).
    pub trees: f64,
    /// Tree form of the forest or scattered trees (`F_*`).
    pub form: u8,
}

impl Cover {
    fn bare(ground: u8) -> Cover {
        Cover {
            ground,
            veg: V_NONE,
            density: 0.0,
            trees: 0.0,
            form: F_BROADLEAF,
        }
    }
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
    /// The slope's east-west part (positive: the ground rises to the east).
    pub ex: f64,
    /// Convexity of the 20 m ground, m: the cell's height above the mean of the ground about
    /// 60 m around (positive on crests, spurs and rims, negative in gullies and slope feet).
    pub conv: f64,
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
    /// Distance to the nearest stream that runs all year, beyond its half-width, km, searched to
    /// 0.25 km (1.0 when none), and its width, m.
    pub perm_d: f64,
    pub perm_w: f64,
    /// Distance to the nearest stream of any kind (intermittent too), km, searched to 0.25 km.
    pub any_d: f64,
    /// Distance to the nearest seasonal stream beyond its half-width, km (1.0 when none within
    /// 0.25 km), and its width, m.
    pub seas_d: f64,
    pub seas_w: f64,
    /// Water level of those two streams, km (NaN when none), and where the point sits on their
    /// bend: positive inside it, negative outside (`tile::bend`).
    pub perm_z: f64,
    pub perm_bend: f64,
    pub seas_z: f64,
    pub seas_bend: f64,
    /// Lake or sea within about 60 m, and sea within about 40 m.
    pub near_still: bool,
    pub near_sea: bool,
    /// Bare rock of a landform (2c-2), 0 to 1, and a lone boulder in the cell.
    pub lf_rock: f64,
    pub boulder: bool,
    /// On a braided gravel bed, on an alluvial fan (2c-3).
    pub bed: bool,
    pub fan: bool,
    /// Cold features (2c-4a): 0 no ice, 1 glacier ice or firn, 2 icefall; a moraine ridge; a
    /// drained thaw basin floor; ice-wedge polygon ground.
    pub ice: u8,
    pub moraine: bool,
    pub drained: bool,
    /// On a salt pan floor (2c-4b).
    pub pan: bool,
    /// On a limestone hollow filled dry: its water sinks away, so no marsh (2c-4c, Atlas KDRY).
    pub kdry: bool,
    /// Trampled bare ground around a savanna waterhole (2c-4f).
    pub trampled: bool,
    /// On an island in a big river (C11): no sand bar or meadow strip, the plants of the land
    /// around.
    pub isle: bool,
    /// Distance from the outer edge of a river island's arm, km (9 when none near): its banks
    /// get sand bars as the river's do.
    pub arm_d: f64,
    /// A swampy creek floor between rainforest domes (2c-4g).
    pub swamp: bool,
    /// How deep in a wet plateau's ravine (E13): 0 outside, 1 rim to 8 floor.
    pub ravine: u8,
    /// On a lahar floor below a young or dormant volcano (2c-4d, detail pass).
    pub lahar: bool,
    /// On a scree cone under a cliff.
    pub scree: bool,
    /// On a delta's new land (2c-4e): marsh where wet enough, never beach.
    pub delta: bool,
    /// Sand of a barrier bar (2c-4e).
    pub beach: bool,
    /// Hot coasts (2c-4e part 2): 1 mangrove, 2 mudflat, 3 reef, 0 none.
    pub coast: u8,
    /// Wetlands (2c-4h): kind × 4 + part (see `wetlands`), 0 none.
    pub wet: u8,
    /// On bare badland clay (2c-4b).
    pub bad: bool,
    /// On a deep badland gully floor (user, 12 Dec).
    pub bad_floor: bool,
    /// Sand gathered behind a rock ridge, m (2c-4b rocky desert).
    pub tail: f64,
    pub polygons: bool,
    /// A tundra mark (`cold::BLOWOUT`, `cold::SNOWBED` or 0, review D7).
    pub tmark: u8,
    /// A mark of the past (`relics`, v8).
    pub relic: u8,
    /// On the top of a lone table or butte (review E3, user: rocky, not sand).
    pub table: bool,
    /// In a cirque (its walls are never limestone pavement).
    pub cirque: bool,
    /// A debris band on the glacier (medial moraine); outwash gravel below a snout.
    pub debris: bool,
    pub outwash: bool,
    /// Dune height, m (2c-4b), and whether its sand is bare (`dry::DAt::bare`).
    pub dune: f64,
    pub dune_bare: bool,
    /// How far it stands above the top of the nearest glacier, km (`Cold::above_ice`).
    pub above_ice: f64,
    /// Distance to today's ice, km (large when none near).
    pub ice_d: f64,
    /// Below a rock wall: the talus of fallen blocks at its foot (geology model).
    pub talus: bool,
    /// Worn crystalline mid-mountains (2c-4i), 0 to 1: bare rock needs a steeper face.
    pub worn: f64,
}

/// The cover of one cell.
/// The rock's waver (review E2, Proposed): a noise stretched down the fall line, about 50 m
/// across and 200 m along, so rock comes in ribs between couloirs; plain patches on flat ground.
pub fn rib(s: &Site, sd: f64) -> f64 {
    let (x, y) = (s.x, s.y);
    let l = s.ex.hypot(s.ey);
    if l < 0.05 {
        return fbm(x / 0.15, y / 0.15, sd + 700.0, 2);
    }
    let (dx, dy) = (s.ex / l, s.ey / l);
    let (along, across) = (x * dx + y * dy, -x * dy + y * dx);
    fbm(across / 0.05, along / 0.2, sd + 2951.0, 2)
}

/// Convexity in -1 (a hollow) to 1 (a crest), from `Site::conv` (review E2, Proposed).
pub fn convex(conv: f64) -> f64 {
    smoothc(0.0, 5.0, conv) - smoothc(0.0, 5.0, -conv)
}

pub fn cover(g: &Global, s: &Site, sd: f64) -> Cover {
    // (v8: patches free of the noise's square grid: no more boxy woods and pastures)
    let fbm: fn(f64, f64, f64, u32) -> f64 = if g.version >= 8 { fbm_free } else { fbm };
    if s.water {
        return Cover::bare(G_WATER);
    }
    // glacier ice carries nothing (2c-4a)
    match s.ice {
        1 if s.debris => return Cover::bare(G_MORAINE),
        1 => return Cover::bare(G_ICE),
        2 => return Cover::bare(G_ICEFALL),
        _ => {}
    }
    // hot coasts (2c-4e part 2): mangrove forest on tidal mud, bare mudflats
    if s.coast == 2 {
        return Cover::bare(G_MUD);
    }
    if s.coast == 1 {
        let ty = &veg_types()[V_MANGROVE as usize];
        let z = fbm(s.x / 0.2, s.y / 0.2, sd + 790.0, 3);
        return Cover {
            ground: G_MUD,
            veg: V_MANGROVE,
            density: ty.density_min + (ty.density_max - ty.density_min) * z.clamp(0.0, 1.0),
            trees: 0.0,
            form: F_TROPICAL,
        };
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
    // how warm the land is at sea level: it tells a cold land from a high one. The tree line
    // lies colder (-4.5 °C) in cold lands, whose short summers are warm (taiga), than on the
    // mountains of temperate lands (+1.3 °C); read from the mountain's own cold, it put the
    // forest 900 m too high, over the glaciers (user, 17 Dec)
    let t_sea = t0 + 6.5 * at(&g.t_at);
    // a glacier tells where the plants stop (user, 17 Dec): no ground near it carries any
    // higher than its top; the forest ends some 200 m lower, then the pasture thins out
    // (ragged: woods climb in some places and stay far below in others)
    let over = s.above_ice
        + 0.35 * (fbm(x / 0.8, y / 0.8, sd + 3452.0, 5) - 0.5)
        + 0.12 * (fbm(x / 0.1, y / 0.1, sd + 3453.0, 3) - 0.5);
    let t = t + (t.min(-13.0) - t) * smoothc(-0.35, 0.02, over);
    let p = at(&g.p);
    // the rain as the ground feels it (v8: more in the cold, where little evaporates)
    let pe = at(&g.p_eff);
    // facing north (the ground rises to the south): shaded, so moister (design: north faces
    // keep trees)
    let north = (s.ey * 2.0).clamp(-0.6, 0.6);
    // near flowing water: the banks of streams and rivers stay green; the damp ground widens
    // and narrows along them, its edge ragged (user, 11 Dec: no straight green strip)
    let damp = 0.3
        + 1.4
            * smoothc(
                0.2,
                0.8,
                0.65 * fbm(x / 0.3, y / 0.3, sd + 1711.0, 2)
                    + 0.35 * fbm(x / 0.06, y / 0.06, sd + 1712.0, 2),
            );
    let by_stream = s.stream_d < 0.06 * damp
        || (s.stream_w >= 6.0 && s.stream_d < (0.09 + s.stream_w / 1000.0) * damp);
    // near standing water or a big river (prototype: distBig < main width + 25 px)
    let near_w =
        s.near_still || (s.stream_w >= 6.0 && s.stream_d < (0.125 + s.stream_w / 2000.0) * damp);

    // rock: steep faces (steeper still in hot, wet country, where plants hold on), and frost
    // shattered ground in the cold. The steepness limit wavers, so rock comes in patches.
    // (on worn mid-mountains only the steepest faces: Atlas s85 at least 0.55 + 0.35 midK)
    // (where rock stands, review E2 with the user's mountain maps of 13 Dec; Proposed): on
    // convex ground (crests, spurs, rims, the lips of valley sides) rock holds on gentler
    // slopes, in hollows (gullies, slope feet) only on steeper ones; and its waver is
    // stretched down the fall line, so steep faces break into ribs and couloirs
    let s85 = 0.6
        * (1.0 + 0.5 * (rib(s, sd) - 0.5))
        * (1.0 + 0.64 * s.worn)
        * (1.0 - 0.3 * convex(s.conv));
    let warm_wet = smoothc(18.0, 22.0, t) * smoothc(1300.0, 1800.0, p);
    // cold lowlands (permafrost plains) stay covered far colder than cold mountains
    let pf_low = smoothc(-1.5, -5.0, t0) * smoothc(0.6, 0.25, at(&g.relief));
    // frost-bare ground (calibrated to the biome table, 4 Dec: tundra lives to -12 °C): from
    // -6 °C on slopes, colder on flat ground, far colder on cold lowland plains
    let flat = smoothc(0.15, 0.03, s.slope);
    let frost =
        -6.0 - 4.0 * flat - 10.0 * pf_low + 2.0 * (fbm(x / 0.3, y / 0.3, sd + 702.0, 2) - 0.5);
    // landforms show bare rock on their highest parts (design: bare rock is mapped)
    let rock_m = ((s.slope - s85 * (1.0 + 0.6 * warm_wet)) / (0.12 * s85))
        .max((frost - t) / 0.6)
        .max((s.lf_rock - 0.5) / 0.1);
    let s50 = 0.3;
    let scree_m = (rock_m + 0.8)
        .min((s.slope - s50) / 0.05)
        // (limestone sheds scree, but not under rainforest: the foot slopes of tropical towers
        // and cones are forested, Proposed 13 Dec)
        .min(if t < 3.0 || (s.rock == 1 && warm_wet < 0.5) {
            1.0
        } else {
            -1.0
        });
    // in the mountains steep faces need a little more slope to be bare rock; the faces left
    // just under it are scree (user, 10 Dec)
    let mtn = smoothc(0.5, 1.0, at(&g.relief));
    let rock_strict = ((s.slope - s85 * (1.0 + 0.6 * warm_wet) * (1.0 + 0.15 * mtn))
        / (0.12 * s85))
        .max((frost - t) / 0.6)
        .max((s.lf_rock - 0.5) / 0.1);
    let scree_m = if rock_m > 0.0 && rock_strict <= 0.0 {
        scree_m.max(rock_m.min(1.0))
    } else {
        scree_m
    };
    let rock_m = rock_strict;
    // alpine pasture (F1 review, Proposed 15 Dec): in the mountains, a belt of grass about 3 °C
    // deep (some 450 m) above the tree line, its upper edge ragged. Its turf holds on slopes up
    // to about 45° (user's cliff rule, 13 Dec: alpine grass is semi-solid ground), so scree
    // there only comes on steeper ground and in couloir patches
    let tl_a = super::climate::tree_line(t_sea);
    let alp_top =
        tl_a - super::climate::PASTURE + 1.2 * (fbm(x / 0.4, y / 0.4, sd + 3313.0, 3) - 0.5);
    // (a mountain land, not a cold one: judged by its warmth at sea level)
    let alpine = mtn > 0.0 && t < tl_a + 0.5 && t > alp_top && t_sea > 2.0 && pf_low < 0.5;
    let scree_m = if alpine && rock_m <= 0.0 {
        scree_m.min(
            ((s.slope - 0.9) / 0.1).max((fbm(x / 0.12, y / 0.12, sd + 3314.0, 3) - 0.66) / 0.04),
        )
    } else {
        scree_m
    };
    // dryness: rain against warmth, drier on slopes facing south, wetter facing north and by water
    // the regional climate sets the cover; slope aspect and patch noise only tip it near the
    // climatic limit, where microclimates matter (forest islands on north slopes in a forest
    // steppe), and fade to 40 % far from it (user, 6 Dec: cells must not decide their biome
    // apart from their context). Wide lobes (about 1.6 km) move the limit itself, so the two
    // covers interfinger along it.
    let t_flat = t0 - 6.5 * (s.e - at(&g.t_at));
    let need = if g.version >= 8 {
        super::climate::forest_rain(t_flat)
    } else {
        350.0 + 28.0 * t_flat.max(0.0)
    };
    // dry summers (v8): the forest needs a little more rain, stands more open, and the dry ground
    // beyond it is scrub and open woodland rather than bare steppe (user, 22 Dec)
    let dry_sum = if g.version >= 8 {
        super::seasons::dry_summer(at(&g.warm), t_flat)
    } else {
        0.0
    };
    let need = need + 50.0 * dry_sum;
    let zonal = (need - p) / 120.0 + 1.2 * (fbm(x / 1.6, y / 1.6, sd + 771.0, 3) - 0.5);
    let local = -1.6 * north + 1.4 * (fbm(x / 0.35, y / 0.35, sd + 714.0, 4) - 0.5);
    let dry0 = zonal + local * (1.0 - 0.6 * smoothc(0.6, 2.0, zonal.abs()));
    // in dry or cold country only streams of some size keep green banks (user, 7 Dec: the
    // strips along every brook were too many): from 3 m wide where it is dry or cold, any
    // brook in mild, moist country
    let harsh = smoothc(0.0, 1.5, dry0).max(smoothc(3.0, -2.0, t0));
    let dry = dry0 - 1.2 * f64::from(u8::from(by_stream && s.stream_w >= 3.0 * harsh));
    // marsh: flat, wet (or cold and not too dry), near water or in damp hollows, not frozen hard.
    // In hot lands with a dry season (savanna, Claude's decision on the user's request, 4 Dec)
    // the heat dries the open ground: marsh needs more rain away from water, and gathers along
    // the drainage lines, seasonal streams included.
    let hot = smoothc(14.0, 20.0, t);
    // (2c-4f, Proposed: only in the wetter savanna, from about 900 mm, where such wet hollows
    // (dambos) belong; in drier savanna the drainage lines are dry sand most of the year)
    let near_w = near_w || (hot > 0.5 && s.any_d < 0.06 && p > 900.0);
    let p_need = 550.0 + 300.0 * hot * smoothc(1600.0, 1100.0, p) + 200.0 * dry_sum;
    let marsh_m = ((0.05 - s.slope) / 0.012)
        .min(
            ((pe - p_need + 250.0 * f64::from(u8::from(near_w))) / 100.0).max(if t < 3.0 {
                (p - 300.0) / 100.0
            } else {
                -1.0
            }),
        )
        .min(
            ((fbm(x / 0.25, y / 0.25, sd + 711.0, 2) - 0.58 + 0.2 * f64::from(u8::from(near_w)))
                / 0.04)
                // a delta's new land is marsh where wet enough (Atlas marshM: DELm)
                .max(if s.delta { 1.0 } else { -1.0 }),
        )
        .min((t + 6.0) / 1.0)
        .min(if s.kdry { -1.0 } else { 1.0 })
        .min(-rock_m)
        // multi-convex rainforest country (2c-4g, Atlas: no wetland block where the creek
        // floors are swampy): marsh only on those floors
        .min(
            if super::tropical::k(g, x, y) > super::tropical::K_MIN && !s.swamp {
                -1.0
            } else {
                1.0
            },
        );
    let beach_m = if s.beach || (s.near_sea && !s.delta && s.e < 0.004 && s.slope < 0.12) {
        1.0
    } else {
        -1.0
    };
    // the desert edge wavers (the rain field is smooth, so a plain threshold draws a straight line)
    let p_sand = sand_rain_t(x, y, sd, t_flat);
    // sand: very dry ground, or a dune (Atlas desertM: dune height over 2 m)
    // or a sand tail behind a rock ridge (Atlas desertM: tail over 1 m). A dune held by plants
    // (user, 20 Dec) keeps the country's own ground and plants, even in very dry country.
    let held = s.dune > 0.5 && !s.dune_bare;
    let desert_m = (if held { -1.0 } else { (p_sand - p) / 40.0 })
        .max(if held { -1.0 } else { (s.dune - 2.0) / 2.0 })
        .max((s.tail - 1.0 - 1.6 * (fbm(x / 0.12, y / 0.12, sd + 719.0, 3) - 0.5)) / 0.8)
        .min(-rock_m);

    // karst pavement (Atlas limestone massif sheet: a bare dip-slope plateau with lapiaz):
    // limestone that holds no soil, above the tree line, on ground gentler than a face, out of
    // the drainage lines (the combe floors keep their turf), in patches; never under glacial or
    // river deposits
    let tl0 = super::climate::tree_line(t_sea);
    let covered = s.moraine || s.bed || s.outwash || s.fan || s.drained || s.polygons || s.pan;
    let lap_m = if s.rock == super::v2::LIMESTONE && !covered && !s.kdry && !s.cirque {
        // (the high folded plateaus are bare lower down too, among open forest: the Vercors)
        ((tl0 - 0.2 + 3.0 * super::midmtn::fold_k(g, x, y) - t) / 0.6)
            .min((0.45 - s.slope) / 0.08)
            .min((s.any_d - 0.03) / 0.01)
            .min((fbm(x / 0.35, y / 0.35, sd + 760.0, 3) - 0.47) / 0.05)
    } else {
        -1.0
    };

    // ground, in the prototype's order
    // bare badland clay covers the slope rock (Atlas: the badland fill is laid over the rock and
    // no cliff is drawn below the rim); a mesa cap's cliff stays rock
    // volcanoes (2c-4d, Atlas lavaM, lahM): fresh lava on the flows and young vent tops; grey
    // volcanic sand on lahar floors and the ash flats of an active vent (steep faces stay rock)
    let fresh_lava = super::volcano::lava(&g.volc, x, y, sd).1;
    let ash = s.lahar || super::volcano::ash_m(&g.volc, x, y, s.slope, sd) > 0.0;
    // the deposits of the geology model (Proposed, 6 Dec): a volcanic apron shows bare grey ash
    // in patches where the cover is thin: near young vents, and on older aprons only in dry or
    // cold country; glacial till strews boulders
    // over the gentle ground it covers
    let geo = g.geo.at(x, y);
    let apron = !covered
        && s.slope < 0.35
        && geo.ash + 0.4 * (fbm(x / 0.3, y / 0.3, sd + 775.0, 3) - 0.5)
            > 1.0 - 0.22 * smoothc(0.0, 1.5, dry0).max(smoothc(0.0, -4.0, t));
    let till_b = !covered
        && s.slope < 0.2
        && geo.till > 0.35
        && fbm(x / 0.12, y / 0.12, sd + 776.0, 2) > 0.62 - 0.12 * smoothc(0.35, 0.8, geo.till);
    // savanna (2c-4f): a seasonal stream from 1 m wide is a sand river, its sand bed reaching
    // a channel's width, at least 20 m, beyond each bank (Atlas sandBed: about 45 m wide);
    // trampled bare ground by a waterhole
    // (its edge wanders in patches of about 1.2 km and 300 m: a threshold on the smooth climate
    // fields drew straight lines, TRANSMISSION 345)
    let sav_edge = 0.35 * (fbm(x / 1.2, y / 1.2, sd + 2114.0, 3) - 0.5)
        + 0.15 * (fbm(x / 0.3, y / 0.3, sd + 2115.0, 2) - 0.5);
    let sav_season = super::savanna::season(g, at(&g.warm));
    let sav = super::savanna::mask(t0, p) * sav_season + sav_edge;
    // dry or wet savanna (user, 15 Dec), the limit wandering in patches as the savanna's own
    let dry_sav = super::savanna::dry_kind(p)
        + 0.5 * (fbm(x / 1.4, y / 1.4, sd + 3424.0, 3) - 0.5)
        + 0.2 * (fbm(x / 0.3, y / 0.3, sd + 3425.0, 2) - 0.5)
        > 0.5;
    let sand_bed = sav > 0.5
        && dry_sav
        && s.seas_w >= super::savanna::SAND_RIVER_W
        && s.seas_d < (s.seas_w / 1000.0).max(0.02)
        && (s.wet_cell || s.slope < 0.2);
    if s.trampled {
        return Cover::bare(G_SOIL);
    }
    // sand banks and bars along big rivers (from 40 m wide; user, 7 Dec): on low, gentle banks,
    // wider by bigger rivers (up to about 35 m), on some reaches, not in cold country
    let bar_w = 0.012 + 0.025 * smoothc(40.0, 300.0, s.perm_w);
    let river_sand = s.perm_w >= 40.0
        && !s.isle
        && !s.wet_cell
        && s.slope < 0.12
        && t0 > 8.0
        && s.perm_d.min(s.arm_d) < bar_w * (0.6 + 0.8 * fbm(x / 0.08, y / 0.08, sd + 1691.0, 2))
        && fbm(x / 0.3, y / 0.3, sd + 1690.0, 2) > 0.4;
    let wet_part = super::wetlands::part(s.wet);
    // (cliff-steep walls on fresh lava, such as a summit horseshoe's, are drawn as rock)
    let ground = if fresh_lava && s.lf_rock <= 0.5 {
        G_LAVA
    } else if s.beach || river_sand {
        G_BEACH
    } else if s.bad && s.lf_rock < 0.5 {
        G_BAD
    } else if lap_m > 0.0 {
        G_LAP
    } else if s.moraine {
        // (rubble lies over the rock: no cliff is drawn on a moraine, user, 11 Dec)
        G_MORAINE
    } else if (s.scree
        || s.relic == super::relics::SCAR
        || (s.relic == super::relics::DEPOSIT && fbm(x / 0.05, y / 0.05, sd + 3877.0, 2) > 0.5))
        && !s.wet_cell
    {
        G_SCREE
    } else if rock_m > 0.0 {
        G_ROCK
    } else if s.talus && !covered && !s.wet_cell {
        G_SCREE
    } else if ash && !covered {
        G_ASH
    } else if s.pan {
        G_SALT
    } else if sand_bed {
        G_SAND
    } else if s.bed || s.outwash {
        G_GRAVEL
    } else if wet_part == super::wetlands::FLAT {
        G_CLAYFLAT
    } else if wet_part == super::wetlands::MARSH {
        if super::wetlands::kind(s.wet) == super::wetlands::BOG {
            G_BOG
        } else {
            G_MARSH
        }
    } else if s.drained || s.swamp {
        G_MARSH
    } else if s.tmark == super::cold::SNOWBED {
        G_SNOW
    } else if s.tmark == super::cold::BLOWOUT {
        G_SAND
    } else if marsh_m > 0.0 {
        if t0 < 4.0 { G_BOG } else { G_MARSH }
    } else if beach_m > 0.0 {
        G_BEACH
    } else if s.table && (desert_m > 0.0 || pe < 750.0) {
        // a dry table top is bare rock with stony patches; its hollows hold the country's own
        // ground (user, 17 Dec): blown sand only where the country around is sand, else soil
        // patches that carry its plants, more of them with more rain (user, 14 Dec)
        // (user, 17 Dec: the wetter the climate, the less bare rock)
        let w = desert_m.min(1.0);
        let soil = 0.38 + 0.34 * smoothc(120.0, 520.0, pe);
        let f = fbm(x / 0.18, y / 0.18, sd + 2972.0, 3);
        if desert_m > 0.0 && f < 0.3 + 0.14 * w {
            G_SAND
        } else if desert_m <= 0.0 && f < soil {
            G_SOIL
        } else if fbm(x / 0.12, y / 0.12, sd + 2971.0, 2) > 0.6 {
            G_BOULDERS
        } else {
            G_ROCK
        }
    } else if desert_m > 0.0 {
        G_SAND
    } else if scree_m > 0.0 {
        G_SCREE
    } else if s.fan {
        G_FAN
    } else if s.polygons {
        G_POLYGONS
    } else if apron {
        G_ASH
    } else if s.boulder || till_b {
        G_BOULDERS
    } else {
        G_SOIL
    };
    // a dry table top is bare: the wind strips it (review E3, user: rocky)
    if s.table && matches!(ground, G_ROCK | G_BOULDERS | G_SAND) && pe < 350.0 {
        return Cover::bare(ground);
    }
    // a scree cone is bare stones, but for patches where it has come to rest
    if s.scree && ground == G_SCREE && fbm(x / 0.07, y / 0.07, sd + 1718.0, 3) < 0.6 {
        return Cover::bare(G_SCREE);
    }
    // ledges and cracks of the rock, and quiet scree, hold grass, bushes and trees where the
    // climate lets them grow (user, 11 Dec): more on gentler, wetter, shaded rock, in patches
    // strung along the levels; none above the tree line but tufts of grass and cushions
    if matches!(ground, G_ROCK | G_SCREE)
        && !s.wet_cell
        && s.slope > 0.3
        && t > frost + 1.0
        && s.ice_d > 0.12
    {
        let tl = super::climate::tree_line(t_sea);
        let warm = smoothc(tl - 4.0, tl + 1.5, t);
        let moist = smoothc(1.6, -0.8, dry0 - 0.6 * north);
        let hold = smoothc(1.8, 0.6, s.slope);
        // (levels: bands of beds 25 m apart, wavering)
        let lev = s.e / 0.025 + 2.0 * fbm(x / 0.3, y / 0.3, sd + 1714.0, 2);
        let ledge = 1.0 - (2.0 * (lev - lev.floor()) - 1.0).abs();
        let patch = 0.5 * fbm(x / 0.14, y / 0.14, sd + 1715.0, 3)
            + 0.3 * fbm(x / 0.045, y / 0.045, sd + 1716.0, 2)
            + 0.2 * ledge;
        let room = warm * (0.35 + 0.65 * moist) * hold;
        let green = patch - (0.65 - 0.25 * room);
        if room > 0.08 && green > 0.0 {
            let wood = smoothc(tl, tl + 1.5, t) * (0.3 + 0.7 * moist);
            let v = if t < tl - 0.5 {
                V_TUNDRA
            } else if fbm(x / 0.08, y / 0.08, sd + 1717.0, 2) > 0.62 {
                V_SCRUB
            } else if dry0 > 0.3 {
                V_STEPPE
            } else {
                V_GRASS
            };
            let ty = &veg_types()[v as usize];
            return Cover {
                // (a ledge's thin soil and stones: bare rock itself stays bare)
                ground: G_SCREE,
                veg: v,
                density: (ty.density_min + 5.0 * green * (ty.density_max - ty.density_min))
                    .clamp(ty.density_min, ty.density_max),
                trees: (wood * smoothc(0.0, 0.12, green) * 0.6).clamp(0.0, 1.0),
                form: if t < 7.0 || (p < 700.0 && t > 11.0) {
                    F_CONIFER
                } else {
                    F_BROADLEAF
                },
            };
        }
    }
    if matches!(
        ground,
        G_ROCK | G_BEACH | G_SAND | G_SNOW | G_GRAVEL | G_SALT | G_BAD | G_LAP | G_LAVA | G_ASH
    ) || s.wet_cell
    {
        return Cover::bare(ground);
    }
    // wetlands (2c-4h, Atlas): seasonal flats bare but for thin grass; tree islands are swamp
    // forest; the marsh holds no forest
    if ground == G_CLAYFLAT {
        let ty = &veg_types()[V_GRASS as usize];
        return Cover {
            ground,
            veg: V_GRASS,
            density: ty.density_min,
            trees: 0.0,
            form: F_BROADLEAF,
        };
    }
    if wet_part == super::wetlands::ISLAND {
        let ty = &veg_types()[V_SWAMPFOREST as usize];
        let d = 0.6 + 0.4 * fbm(x / 0.1, y / 0.1, sd + 1705.0, 2);
        return Cover {
            ground,
            veg: V_SWAMPFOREST,
            density: d.clamp(ty.density_min, ty.density_max),
            trees: 0.0,
            form: if t > 20.0 && p > 1500.0 {
                F_TROPICAL
            } else if t < 7.0 {
                F_CONIFER
            } else {
                F_BROADLEAF
            },
        };
    }
    // tree form (prototype kindFn): tropical in hot wet lands, conifers in the cold and in warm
    // dry lands (not hot ones: savanna trees are broadleaf), broadleaf elsewhere
    let form = if t > 20.0 && p > 1500.0 {
        F_TROPICAL
    } else if t < 7.0 || (p < 700.0 && t > 11.0 && hot < 0.5) {
        F_CONIFER
    } else {
        F_BROADLEAF
    };

    // forest: above the tree line (+1.3 °C a year in temperate lands, lower in cold ones), not
    // too dry, not on bare ground, with rare clearings; never in a stream bed
    let bare = rock_m.max(if t > 16.0 && p > 1400.0 {
        -1.0
    } else {
        marsh_m
    });
    // tree line: -4.5 °C in cold lands (between tundra, to -3 °C, and taiga, from -6 °C, in the
    // biome table), +1.3 °C in temperate mountains
    let tl = super::climate::tree_line(t_sea);
    // the glacier's foreland: how far from the ice a cell counts, its frontier with the forest
    // ragged at all scales (user, 11 Dec): the forest comes to the ice in some places and stays
    // half a kilometre off in others
    let fore = if s.ice_d < 1.2 {
        s.ice_d
            + 0.75 * (fbm(x / 0.6, y / 0.6, sd + 1692.0, 3) - 0.5)
            + 0.3 * (fbm(x / 0.12, y / 0.12, sd + 1693.0, 2) - 0.5)
    } else {
        s.ice_d
    };
    // (v8: the tree line climbs and drops by some 80 m from place to place, ragged at two
    // scales; almost even before, it cut long smooth edges and lens-shaped clearings on
    // north slopes)
    let clearing = fbm(x / 0.55, y / 0.55, sd + 710.0, 3);
    let fray = if g.version >= 8 {
        2.0 * (fbm(x / 0.45, y / 0.45, sd + 3805.0, 4) - 0.5)
            + 1.1 * (fbm(x / 0.08, y / 0.08, sd + 3806.0, 3) - 0.5)
    } else {
        0.35 * (fbm(x / 0.3, y / 0.3, sd + 731.0, 2) - 0.5)
    };
    let for_m = ((t - tl + fray) / (0.6 - 0.4 * smoothc(0.0, 3.0, t_sea)))
        .min(-bare - 0.2)
        .min(-dry)
        .min((clearing - 0.16) / 0.05)
        // (an island in a big river sits on the river's centre line, away from its arms)
        .min(if s.stream_d < 0.0125 && !s.isle {
            -1.0
        } else {
            1.0
        })
        // no forest at a glacier's edge: its foreland is fresh rubble and cold air, trees only
        // from about 250 m off the ice, thin at first
        .min((fore - 0.2) / 0.3)
        .min(if wet_part == super::wetlands::MARSH {
            -1.0
        } else {
            1.0
        });
    // (in the mountains the tundra starts no lower than the alpine pasture's upper edge)
    let tundra_top = 0.5 - 4.0 * smoothc(0.0, 3.0, t_sea);
    let tundra_top = if alpine {
        tundra_top.min(alp_top)
    } else {
        tundra_top
    };
    let tundra_m = ((tundra_top - t) / 0.8).min(-for_m);
    let veg_d = |v: u8, so: f64| {
        let ty = &veg_types()[v as usize];
        let z = fbm(x / 0.2, y / 0.2, sd + 740.0 + so, 3);
        ty.density_min + (ty.density_max - ty.density_min) * ((z - 0.3) / 0.4).clamp(0.0, 1.0)
    };
    // gallery forest along the savanna's sand rivers and rivers (Atlas galleryM: a belt from
    // the bed's edge out to about 130 m from the channel, with a ragged outer edge). C3 review
    // (12 Dec): the belt follows the banks. Low banks, within a few metres of the water, flood
    // in the wet season and the belt spreads over them (up to ~300 m, as far as the ground
    // stays low); the inside of a bend (point bars) widens it; high banks and the outside of a
    // bend (cut banks) narrow it, and grass glades break it only where the bank stands high.
    let rag = fbm(x / 0.2, y / 0.2, sd + 1655.0, 2) + 0.5 * fbm(x / 0.05, y / 0.05, sd + 1657.0, 2);
    let glade = smoothc(0.32, 0.44, fbm(x / 0.22, y / 0.22, sd + 1656.0, 3)).max(0.15);
    let spread = smoothc(0.3, 0.7, fbm(x / 0.4, y / 0.4, sd + 1658.0, 3));
    let reach = |z: f64, bend: f64| {
        // height of the bank above the water, km (none known: a middling bank)
        let hab = if z.is_nan() {
            0.006
        } else {
            (s.e - z).max(0.0)
        };
        let flood = smoothc(0.0025 + 0.0015 * rag, 0.0008, hab);
        let high = smoothc(0.012, 0.005, hab).max(0.25);
        let base = (0.03 + 0.05 * rag) * high * (1.0 + 0.5 * bend.min(0.0));
        (base + 0.25 * flood * spread + 0.1 * bend.max(0.0)) * (glade + (1.0 - glade) * 0.5 * flood)
    };
    // (user, 15 Dec: more fractal, by degrees) how far inside the belt, km, its edge broken at
    // every scale down to 30 m: thick by the water, opening outward into woods and lone trees
    let frac = 0.11 * (fbm(x / 0.28, y / 0.28, sd + 3420.0, 5) - 0.5);
    let belt = if sav > 0.5 && matches!(ground, G_SOIL | G_MARSH) && s.slope < 0.2 {
        let seas = if s.seas_w >= super::savanna::SAND_RIVER_W {
            (s.seas_w / 1000.0).max(0.02) + reach(s.seas_z, s.seas_bend) - s.seas_d
        } else {
            -1.0
        };
        let perm = if s.perm_w >= super::savanna::SAND_RIVER_W {
            reach(s.perm_z, s.perm_bend) - s.perm_d
        } else {
            -1.0
        };
        seas.max(perm) + frac
    } else {
        -1.0
    };
    if belt > 0.0 {
        let ty = &veg_types()[V_FOREST as usize];
        return Cover {
            ground: G_SOIL,
            veg: V_FOREST,
            density: (0.3 + 0.5 * smoothc(0.0, 0.07, belt)).clamp(ty.density_min, ty.density_max),
            trees: 0.0,
            form: F_BROADLEAF,
        };
    }
    // a ravine in a wet plateau's edge holds damp forest (E13), closed on its floor and opening
    // towards its rims, with ragged edges
    let dell = if s.ravine > 0 && matches!(ground, G_SOIL | G_MARSH) {
        (f64::from(s.ravine) / 8.0 + 0.9 * (fbm(x / 0.12, y / 0.12, sd + 3423.0, 3) - 0.5))
            .clamp(0.0, 1.0)
    } else {
        0.0
    };
    if dell > 0.25 && for_m <= 0.0 {
        let ty = &veg_types()[V_FOREST as usize];
        return Cover {
            ground: G_SOIL,
            veg: V_FOREST,
            density: (0.25 + 0.6 * dell).clamp(ty.density_min, ty.density_max),
            trees: 0.0,
            form: F_BROADLEAF,
        };
    }
    // pines and shrubs deep in badland gullies, where rain allows (user, 12 Dec: like Bryce
    // Canyon): patches, more and denser in wetter country
    // (the badland step picks the cells, the patches and the climate). The gully water only
    // lifts what the climate around allows a little (user, 12 Dec): where the land around holds
    // no forest, thin scrub with scattered pines; a closed stand only where the climate is
    // close to forest
    if s.bad_floor {
        let kf = smoothc(-1.5, 0.3, for_m);
        let z = fbm(x / 0.1, y / 0.1, sd + 2012.0, 2);
        if kf > 0.6 && z > 0.45 {
            let ty = &veg_types()[V_FOREST as usize];
            let d = 0.2 + 0.4 * smoothc(0.6, 1.0, kf) * smoothc(250.0, 800.0, pe);
            return Cover {
                ground: G_SOIL,
                veg: V_FOREST,
                density: d.clamp(ty.density_min, ty.density_max),
                trees: 0.0,
                form: F_CONIFER,
            };
        }
        let ty = &veg_types()[V_SCRUB as usize];
        return Cover {
            ground: G_SOIL,
            veg: V_SCRUB,
            density: (0.3 + 0.35 * z).clamp(ty.density_min, ty.density_max),
            trees: (0.1 + 0.4 * kf) * smoothc(0.3, 0.6, z),
            form: F_CONIFER,
        };
    }
    // rainforest against other forest (landscape units, TRANSMISSION 345): before, a plain
    // threshold (over 20 °C and 1,500 mm) on smooth climate fields drew a long straight border.
    // Now a margin, tipped by the ground (rainforest follows the streams out into drier
    // country, and thins out first on steep slopes) and by patches of about 1 km and 250 m,
    // so the two interfinger over a band a few km wide that follows the terrain
    // (user, 15 Dec: the belt by a stream is ragged at every scale and fades out by degrees, no
    // tube of one width: its reach swells and shrinks along the stream, its edge breaks up)
    let by = s.any_d / (0.03 + 0.17 * smoothc(0.3, 0.7, fbm(x / 0.7, y / 0.7, sd + 3421.0, 3)));
    let damp_belt = (1.0 / (1.0 + by * by)).max(0.8 * dell);
    let rain_m = ((t - 20.0) / 1.5).min((p - 1500.0) / 250.0)
        + 0.8 * damp_belt
        + 1.5
            * (4.0 * damp_belt * (1.0 - damp_belt))
            * (fbm(x / 0.3, y / 0.3, sd + 3422.0, 5) - 0.5)
        - 0.5 * smoothc(0.25, 0.6, s.slope)
        + 1.3 * (fbm(x / 1.0, y / 1.0, sd + 2111.0, 3) - 0.5)
        + 0.6 * (fbm(x / 0.25, y / 0.25, sd + 2112.0, 2) - 0.5);
    // wet savanna: glades of tall grass open the woods on gentle ground away from the streams,
    // their edges thinning out by degrees; what stays between them are groves
    let glade_land =
        super::savanna::glade_land(t0, t0 + 6.5 * at(&g.t_at), p) * sav_season + sav_edge;
    let glade_m = if glade_land > 0.5 && !dry_sav && ground == G_SOIL && s.ravine == 0 {
        fbm(x / 0.8, y / 0.8, sd + 3426.0, 3) - 0.5
            + 0.45 * (fbm(x / 0.16, y / 0.16, sd + 3427.0, 4) - 0.5)
            - 0.5 * smoothc(0.08, 0.2, s.slope)
            - 0.3 * damp_belt
    } else {
        -1.0
    };
    let for_m = if glade_m > 0.0 { -0.3 } else { for_m };
    // avalanches keep their tracks free of big trees; a young landslide's trees are still bushes
    let swept = for_m > 0.0 && matches!(s.relic, super::relics::YOUNG..=super::relics::DEPOSIT);
    let for_m = if swept { -0.2 } else { for_m };
    if for_m > 0.0 || (marsh_m > 0.0 && for_m > -0.5 && t > 16.0 && p > 1400.0) {
        // density falls towards the edge: the outer belt is open woodland
        let d0 = ((pe - 250.0) / 750.0).clamp(0.3, 1.0)
            * (0.75 + 0.5 * fbm(x / 0.3, y / 0.3, sd + 712.0, 3))
            * (1.0 - 0.3 * dry_sum);
        let d = (d0 * (0.45 + 0.55 * smoothc(0.0, 2.5, for_m))).clamp(0.0, 1.0);
        // an alluvial fan's gravel holds open woodland (C5 review, 12 Dec: fans did not show
        // under forest)
        let d = if s.fan { d * 0.55 } else { d };
        let d = d * (1.0 - 0.5 * smoothc(-0.15, 0.0, glade_m));
        // the last trees under the tree line are a low thicket of dwarf pine, on mountains only.
        // v8 (user, 31 Dec): a mountain is known by its relief, as in the prototype (250 m and
        // more). Read against the warmth of the sheet's ground, which is already the
        // mountain's own, the thicket hardly ever grew. Its belt keeps the ragged line of the
        // trees and swells and shrinks along it, from 30 to 200 m; in hot lands the cloud
        // forest reaches the tree line instead
        let thicket = if g.version >= 8 {
            let wide = 0.2 + 1.2 * smoothc(0.3, 0.7, fbm(x / 1.4, y / 1.4, sd + 3890.0, 3));
            t - tl + fray < wide
                && t_sea < super::stands::HOT_LAND
                && at(&g.relief) > 0.25 + 0.15 * (fbm(x / 0.8, y / 0.8, sd + 3891.0, 3) - 0.5)
        } else {
            t - tl < 0.7 && t0 - t > 3.0
        };
        let v = if matches!(ground, G_MARSH | G_BOG) {
            V_SWAMPFOREST
        } else if rain_m > 0.0 {
            V_RAINFOREST
        } else if thicket {
            V_KRUMMHOLZ
        } else {
            V_FOREST
        };
        let ty = &veg_types()[v as usize];
        let form = if v == V_KRUMMHOLZ { F_CONIFER } else { form };
        // rainforest has its own range (its table minimum is above most forest densities, so
        // it showed as one flat tint): thinner at its edge and on steep slopes, closed deeper in
        let d = if v == V_RAINFOREST {
            0.72 + 0.26
                * (0.5 * smoothc(0.0, 2.0, rain_m) + 0.5 * fbm(x / 0.4, y / 0.4, sd + 2113.0, 3))
                * (1.0 - 0.4 * smoothc(0.3, 0.7, s.slope))
        } else {
            // (the forest closes up towards the rainforest, so the change comes by degrees)
            d + (0.8 - d).max(0.0) * 0.8 * smoothc(-0.8, 0.0, rain_m) * smoothc(16.0, 19.0, t)
                + 0.3 * dell
        };
        return Cover {
            ground,
            veg: v,
            density: d.clamp(ty.density_min, ty.density_max),
            trees: 0.0,
            form,
        };
    }
    // in dry country, green follows water that runs all year: a wet meadow along brooks, a wide
    // green band with gallery trees along rivers (an oasis band); nothing along dry streams
    let oasis = s.perm_w >= 6.0
        && s.perm_d < (0.11 + 0.05 * fbm(x / 0.25, y / 0.25, sd + 719.0, 2)) * damp
        && s.slope < 0.15
        && dry0 > -0.3;
    // the same limit for the meadow strips along brooks
    let meadow = !s.isle
        && (oasis
            || (s.perm_d < 0.045 * damp
                && s.slope < 0.07
                && dry0 > -0.8
                && s.perm_w >= 3.0 * harsh));
    let mut v = if swept && ground == G_SOIL {
        // (bushes that bend under the snow, and tall grass between them)
        let f = fbm(x / 0.06, y / 0.06, sd + 3878.0, 2);
        if f > 0.45 { V_SCRUB } else { V_GRASS }
    } else if ground == G_BOG {
        V_HEATH
    } else if ground == G_MARSH {
        V_REEDS
    } else if tundra_m > 0.0 {
        V_TUNDRA
    } else if meadow && ground == G_SOIL {
        V_GRASS
    } else if alpine && dry < 1.0 {
        // the alpine pasture: grass, with dwarf shrubs in patches just above the trees
        let shrub = smoothc(tl_a - 1.2, tl_a, t) * fbm(x / 0.15, y / 0.15, sd + 3315.0, 3);
        if shrub > 0.5 { V_SCRUB } else { V_GRASS }
    } else if dry > 0.0 {
        // scrub on the steeper dry slopes, in patches
        let scrub_m =
            ((s.slope - 0.07) / 0.03).min((fbm(x / 0.15, y / 0.15, sd + 736.0, 3) - 0.5) / 0.05);
        // under dry summers, thickets over the open ground too, most near the forest's limit
        let maquis = dry_sum * smoothc(3.5, 0.5, dry0);
        let scrub_m = if maquis > 0.0 {
            let f = 0.6 * fbm(x / 0.45, y / 0.45, sd + 3802.0, 3)
                + 0.4 * fbm(x / 0.11, y / 0.11, sd + 3803.0, 2);
            scrub_m.max((f - (0.75 - 0.3 * maquis)) / 0.05)
        } else {
            scrub_m
        };
        if scrub_m > 0.0 { V_SCRUB } else { V_STEPPE }
    } else {
        V_GRASS
    };
    // scattered trees: lone trees beyond the forest edge, fewer further out; trees on warm
    // steppe; in hot lands a savanna of wooded patches and lone trees on the open grass (user,
    // 4 Dec: savanna gets scattered trees); gallery trees in the oasis bands
    let mut trees = if for_m > -0.6 {
        0.05 * (1.0 + for_m / 0.6) * 0.8
    } else {
        0.0
    };
    if v == V_STEPPE && t > 6.0 {
        trees = trees.max(0.03 + 0.25 * (fbm(x / 0.225, y / 0.225, sd + 716.0, 2) - 0.55).max(0.0));
    }
    if matches!(v, V_STEPPE | V_GRASS | V_SCRUB) && hot > 0.0 {
        let wooded = smoothc(0.45, 0.7, fbm(x / 0.6, y / 0.6, sd + 717.0, 3));
        trees = trees.max(hot * (0.04 + 0.3 * wooded));
    }
    // open woodland of the dry summers: evergreen oaks and pines apart from each other
    if dry_sum > 0.0 && matches!(v, V_STEPPE | V_SCRUB) {
        let wooded = smoothc(0.42, 0.65, fbm(x / 0.7, y / 0.7, sd + 3804.0, 3));
        trees = trees.max(dry_sum * smoothc(3.5, 0.5, dry0) * (0.05 + 0.32 * wooded));
    }
    if oasis {
        // (thick by the water, thinning out to a few trees at its edge)
        let t = 1.0 - smoothc(0.15, 0.9, s.perm_d / (0.14 * damp));
        trees = trees.max((0.08 + 0.55 * t) * (0.5 + fbm(x / 0.1, y / 0.1, sd + 1713.0, 2)));
    }
    // (and the woods of the wet savanna thin out into its glades)
    if glade_m > 0.0 {
        trees = trees.max(0.06 + 0.4 * smoothc(0.12, 0.0, glade_m));
    }
    // (beyond the gallery belt its trees thin out over about 100 m)
    trees = trees.max(0.6 * smoothc(-0.1, 0.0, belt));
    if !matches!(v, V_STEPPE | V_GRASS | V_SCRUB | V_TUNDRA) {
        trees = 0.0;
    }
    // the foreland greens by degrees: pioneer trees and bushes, in patches, thin out to the ice
    if s.ice_d < 1.0 && t > tl && dry < 0.0 && v == V_GRASS {
        let patch = smoothc(0.45, 0.62, fbm(x / 0.18, y / 0.18, sd + 1694.0, 3));
        trees = trees.max((0.06 + 0.5 * patch) * smoothc(-0.1, 0.25, fore));
        if fbm(x / 0.09, y / 0.09, sd + 1695.0, 2) > 0.72 - 0.25 * smoothc(0.0, 0.25, fore) {
            v = V_SCRUB;
        }
    }
    trees *= smoothc(0.02, 0.12, s.ice_d);
    // the savanna's open ground: flat-topped thorn trees (the drawing also strews termite
    // mounds over it)
    let open_sav = sav > 0.3 && matches!(v, V_STEPPE | V_GRASS | V_SCRUB);
    Cover {
        ground,
        veg: v,
        density: veg_d(v, f64::from(v) * 7.0),
        trees: trees.clamp(0.0, 1.0),
        form: if open_sav && dry_sav { F_THORN } else { form },
    }
}

/// Bilinear read of a grid of the global pass.
pub(crate) fn lin(v: &[f32], n: usize, fx: f64, fy: f64) -> f64 {
    let fx = fx.clamp(0.0, n as f64 - 1.0);
    let fy = fy.clamp(0.0, n as f64 - 1.0);
    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
    let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
    let a = f64::from(v[y0 * n + x0]) * (1.0 - tx) + f64::from(v[y0 * n + x1]) * tx;
    let b = f64::from(v[y1 * n + x0]) * (1.0 - tx) + f64::from(v[y1 * n + x1]) * tx;
    a * (1.0 - ty) + b * ty
}

/// The name of a ground code (sandbox probe).
pub fn ground_name(v: u8) -> String {
    match v {
        G_SOIL => "soil",
        G_ROCK => "rock",
        G_SCREE => "scree",
        G_BOULDERS => "boulders",
        G_GRAVEL => "gravel",
        G_MARSH => "marsh",
        G_SAND => "sand",
        G_SNOW => "snow",
        G_ICE => "ice",
        G_ICEFALL => "icefall",
        G_MORAINE => "moraine",
        G_POLYGONS => "polygons",
        G_WATER => "water",
        G_BEACH => "beach",
        G_BOG => "bog",
        G_CLAYFLAT => "clayflat",
        G_FAN => "fan",
        G_SALT => "salt",
        G_BAD => "bad",
        G_LAP => "lap",
        G_LAVA => "lava",
        G_ASH => "ash",
        G_MUD => "mud",
        _ => return format!("code {v}"),
    }
    .to_string()
}

/// The name of a plant cover code (sandbox probe).
pub fn veg_name(v: u8) -> String {
    match v {
        V_NONE => "none",
        V_GRASS => "grass",
        V_STEPPE => "steppe",
        V_TUNDRA => "tundra",
        V_SCRUB => "scrub",
        V_FOREST => "forest",
        V_RAINFOREST => "rainforest",
        V_REEDS => "reeds",
        V_HEATH => "heath",
        V_KRUMMHOLZ => "krummholz",
        V_SWAMPFOREST => "swampforest",
        V_MANGROVE => "mangrove",
        _ => return format!("code {v}"),
    }
    .to_string()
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
            (G_BOULDERS, "boulders"),
            (G_GRAVEL, "gravel"),
            (G_FAN, "fan"),
            (G_MARSH, "marsh"),
            (G_SAND, "sand"),
            (G_SNOW, "snow"),
            (G_WATER, "water"),
            (G_BEACH, "beach"),
            (G_MUD, "mud"),
            (G_BOG, "bog"),
            (G_CLAYFLAT, "clayflat"),
            (G_ICE, "ice"),
            (G_ICEFALL, "icefall"),
            (G_MORAINE, "moraine"),
            (G_POLYGONS, "polygons"),
            (G_SALT, "salt"),
            (G_BAD, "badlands"),
            (G_LAP, "lapiaz"),
            (G_LAVA, "lava"),
            (G_ASH, "ash"),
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
            (V_MANGROVE, "mangrove"),
        ] {
            assert_eq!(v[code as usize].id, id, "vegetation code {code}");
        }
    }
}
