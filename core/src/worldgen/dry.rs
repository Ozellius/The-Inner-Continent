//! Dry lands (M1 step 2c-4b), ported from the Biome Atlas prototype.
//!
//! Dunes (Atlas dune block, biomes.html ~3495, field builder `duneField2` ~340; landmark
//! reference "Dunes"): in dry country on loose rock, `duneK = smooth(260, 110, rain) × (soft +
//! 0.4 limestone + 0.2 crystalline)` above 0.15. The sand supply follows duneK and the rain; the
//! dune type follows the supply and how many winds blow: linear (seif) ridges along the wind,
//! transverse crests across it, megadunes (draa) with small dunes on them, star dunes, domes,
//! and lone barchans on a gravel plain. Dunes lie on gentle ground only (barchans on any rock
//! and steeper ground), and are added after the valleys, so contours run over them.
//!
//! The Atlas builds one sheet with one wind and one dune type, drawn by seed. Here the world is
//! continuous, so the sand supply, the wind and the type are smooth fields (Proposed): supply
//! and duneK from the rain and the rock shares around (about 3 km), the number of winds from a
//! slow noise, and the wind from the west (the world's rain wind) turning slowly by region:
//! the pattern is drawn in a smoothly bent frame, so its crests turn with the wind
//! continuously (11 Dec; before, fixed 7.5° steps blended in bands). Where two types meet, both are built and blended. Crest spacing is fixed per world, as the
//! Atlas fixes it per sheet, so the crests stay regular.
//!
//! Water first (user, 5 Dec: streams go around dunes, never carve through them): rivers are
//! traced on the 100 m pass and keep their course, so the sand thins out along every stream
//! line over a corridor that widens with the dunes' height, and dunes end on their own before
//! it; no barchan stands in a stream's way. Drainage lines with no stream are left: dunes dam
//! them, as they do between real dunes.
//!
//! Fields are decided once on the 100 m grid; tiles only read them, so they stay seamless.

use super::geology::{Feature, allow};
use super::global::{Global, cubic};
use super::grid::water_near;
use super::js::{cos, hypot, pow, sin, smoothc};
use super::landforms::{GAP_IN, stream_distance};
use super::noise::{fbm, h2, rid};
use super::rivers::Network;
use super::v2;
use std::sync::OnceLock;

/// Dune types, in the Atlas's order.
pub const LINEAR: usize = 0;
pub const TRANSVERSE: usize = 1;
pub const DRAA: usize = 2;
pub const STAR: usize = 3;
pub const DOME: usize = 4;
pub const BARCHAN: usize = 5;
pub const NAMES: [&str; 6] = ["linear", "transverse", "draa", "star", "dome", "barchan"];

/// Half-width of the box the rain and rock are averaged over, 100 m cells (Atlas: one sheet).
const BOX: usize = 15;
/// Slope of a dune's slip face, from which it is drawn as one (Proposed; the Atlas takes 0.75
/// of the 90th percentile of its dune slopes, between 0.1 and 0.28).
/// Per type, from the Atlas's bounds and its dunes' slopes: low dunes at its floor (0.1), tall
/// star dunes near its ceiling (0.28).
pub const SLIP: [f64; 6] = [0.1, 0.11, 0.18, 0.24, 1.0, 0.16];

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Dry {
    /// 100 m fields: duneK and sand supply, 0 to 1.
    dk: Vec<f32>,
    sand: Vec<f32>,
    /// Mesas: strength (0 to 1, on soft rock and limestone only) and bed spacing, km.
    mesa: Vec<f32>,
    spc: Vec<f32>,
    /// Crest spacing per type, km, and the height per type, m (Atlas `dLam`, `dH`).
    lam: [f64; 6],
    hgt: [f64; 6],
    sd: f64,
    /// How deep the canyons have cut at each 100 m cell, km (canyon rework, see `canyon_cut`).
    cdep: Vec<f32>,
    /// How far a 100 m cell lies inside wide country of soft beds alone, 0 to 1.
    steps: Vec<f32>,
    /// Dune climate and ground (user, 20 Dec; values Proposed): `clim` 0 to 1, warmth × broad
    /// low ground, scales the sand fields and the dune heights; `mob` 0 to 1, how mobile the
    /// sand is (wind strength × dryness): active bare dunes high, fixed grassy dunes low.
    #[serde(default)]
    clim: Vec<f32>,
    #[serde(default)]
    mob: Vec<f32>,
    /// What was already looked up, kept in memory only.
    #[serde(skip)]
    memo: Memo,
}

/// The lone tables and the barchans standing in each part of the world, worked out the first
/// time a cell near them asks and kept: every desert cell looks around itself some forty times.
/// Only read once the ground and the rivers are final (after `landforms::place`).
#[derive(Default)]
struct Memo {
    remnants: OnceLock<Grid<Vec<Remnant>>>,
    barchans: OnceLock<Grid<Vec<Option<[f64; 3]>>>>,
}

/// A square grid of values, each worked out on first use.
struct Grid<T> {
    n: i64,
    v: Vec<OnceLock<T>>,
}

impl<T> Grid<T> {
    fn new(n: i64) -> Grid<T> {
        Grid {
            n,
            v: (0..n * n).map(|_| OnceLock::new()).collect(),
        }
    }

    /// The slot of (i, j), or none outside the grid.
    fn slot(&self, i: i64, j: i64) -> Option<&OnceLock<T>> {
        let inside = i >= 0 && j >= 0 && i < self.n && j < self.n;
        inside.then(|| &self.v[(j * self.n + i) as usize])
    }
}

/// Barchan grid cells on each side of one kept block.
const BARCHAN_BLOCK: i64 = 16;

/// A lone table or butte that stands: its grid cell and number, centre, radius (km), table or
/// butte, and its top and the ground under its centre (km).
struct Remnant {
    i: f64,
    j: f64,
    b: f64,
    cx: f64,
    cy: f64,
    r: f64,
    table: bool,
    top: f64,
    mid: f64,
}

/// What the dry lands give one point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DAt {
    /// Height added, km.
    pub add: f64,
    /// Dune height, m, and the dune shape alone (before the water gaps and the gentle-ground
    /// fade), from which slip faces are read.
    pub dune: f64,
    pub raw: f64,
    /// The dune type that weighs most here, and the wind direction (rad, the way it blows).
    pub kind: usize,
    pub wind: f64,
    /// Bare moving sand here (true) or a dune held by plants (false): active dunes are bare
    /// all over, half-active ones on their crests only, fixed ones nowhere.
    pub bare: bool,
}

impl Dry {
    pub fn none() -> Dry {
        Dry {
            dk: Vec::new(),
            sand: Vec::new(),
            mesa: Vec::new(),
            spc: Vec::new(),
            lam: [1.0; 6],
            hgt: [0.0; 6],
            sd: 0.0,
            cdep: Vec::new(),
            steps: Vec::new(),
            clim: Vec::new(),
            mob: Vec::new(),
            memo: Memo::default(),
        }
    }

    /// Dune climate (`clim`) and sand mobility (`mob`) at a point, 0 to 1 each.
    pub fn climate(&self, g: &Global, x: f64, y: f64) -> (f64, f64) {
        if self.clim.is_empty() {
            return (1.0, 1.0);
        }
        let gk = g.m / 1000.0;
        let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
        (
            cubic(&self.clim, g.n, fx, fy).clamp(0.0, 1.0),
            cubic(&self.mob, g.n, fx, fy).clamp(0.0, 1.0),
        )
    }

    /// duneK and sand supply at a point.
    pub fn fields(&self, g: &Global, x: f64, y: f64) -> (f64, f64) {
        if self.dk.is_empty() {
            return (0.0, 0.0);
        }
        let gk = g.m / 1000.0;
        let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
        (
            cubic(&self.dk, g.n, fx, fy).clamp(0.0, 1.0),
            cubic(&self.sand, g.n, fx, fy).clamp(0.0, 1.0),
        )
    }

    /// How many winds blow, 0 to 1 (Atlas `winds`, one draw per sheet; here a slow noise).
    fn winds(&self, x: f64, y: f64) -> f64 {
        smoothc(0.32, 0.68, fbm(x / 22.0, y / 22.0, self.sd + 1402.0, 3))
    }

    /// The wind, the way it blows (rad): from the west, turning by up to about 20° by region.
    /// It is the direction across the transverse crests of `frame`, so the dunes, their slip
    /// faces and the barchans agree everywhere.
    pub fn wind(&self, x: f64, y: f64) -> f64 {
        let h = 0.2;
        let px = (self.phi(x + h, y) - self.phi(x - h, y)) / (2.0 * h);
        let py = (self.phi(x, y + h) - self.phi(x, y - h)) / (2.0 * h);
        py.atan2(1.0 + px)
    }

    /// The offsets that bend the dune pattern, km: slow along the wind and faster across it
    /// (about 100 and 30 km), so the crests turn smoothly by up to about 20° while their
    /// spacing stays within about 10%.
    fn phi(&self, x: f64, y: f64) -> f64 {
        4.5 * 2.0 * (fbm(x / 100.0, y / 30.0, self.sd + 1660.0, 3) - 0.5)
    }

    fn psi(&self, x: f64, y: f64) -> f64 {
        4.5 * 2.0 * (fbm(x / 30.0, y / 100.0, self.sd + 1661.0, 3) - 0.5)
    }

    /// The dune pattern's frame at a point, km: `u` grows down the wind (its level lines are
    /// the transverse crests), `v` across it (its level lines are the linear ridges). Both are
    /// smooth bends of x and y, so the pattern turns continuously with the wind: no steps, no
    /// two patterns laid over each other (W28).
    fn frame(&self, x: f64, y: f64) -> (f64, f64) {
        (x + self.phi(x, y), y + self.psi(x, y))
    }
}

/// Canyon country strength at (x, y) (Atlas canyK, ~3428): dry (under 520 mm, full under
/// 320), flat-lying limestone or soft beds (crystalline a third), on a raised plateau (800 to
/// 1400 m with a third of the relief). The rock is read around the point so the strength
/// does not jump at a rock border. Shared by the canyon cut (detail pass) and the river levels
/// (`Network::incise`), so both agree on where canyon country is.
/// How wet a canyon is at (x, y), 0 (a dry canyon: bare stepped walls, a cap rock rim) to 1 (a
/// wet one: a deep V, forested slopes, few cliff bands), from the rain, mm.
pub fn canyon_wet(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    smoothc(
        450.0,
        750.0,
        cubic(&g.p_eff, g.n, x / gk - 0.5, y / gk - 0.5),
    )
}

pub fn canyon_k(d: &Dry, g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    let n = g.n;
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    // rain read smoothly and the rock from the geology model (shares over about 300 m), so
    // the strength never steps at the 100 m cells
    let p = cubic(&g.p_eff, n, fx, fy);
    let dry = smoothc(520.0, 320.0, p);
    if dry <= 0.0 {
        return 0.0;
    }
    let base = cubic(&g.e, n, fx, fy);
    let rel = cubic(&g.relief, n, fx, fy);
    // hilly, broken plateau ground only, never flat country or a dune field (user, 6 Dec: no
    // canyons on flat ground by the sea among dunes)
    let hilly = smoothc(0.12, 0.3, rel);
    let raised = smoothc(0.8, 1.4, base + 0.3 * rel);
    if hilly <= 0.0 || raised <= 0.0 {
        return 0.0;
    }
    // (a sand supply alone does not stop canyons on a rugged plateau, where no dune lies: the
    // dunes keep to gentle ground; 13 Dec, Desert G2 had canyon country with no canyon)
    let sand = smoothc(0.2, 0.1, d.fields(g, x, y).0).max(smoothc(0.18, 0.3, rel));
    // no canyons in frost country or on glaciated ground (canyon rework, user 6 Dec): frost
    // shatters walls back into talus slopes and the ice scoured the plateaus; canyon walls
    // stand where the climate is mild and the ground was never under ice
    let geo = g.geo.at(x, y);
    let rock = allow(Feature::Canyon, &geo);
    let mild = smoothc(-1.0, 5.0, cubic(&g.t, n, fx, fy)) * (1.0 - smoothc(0.2, 0.6, geo.till));
    // never where the landscape unit contradicts it (TRANSMISSION 345)
    let k = dry * rock * hilly * sand * mild * raised;
    g.units.times_soft(k, super::units::CANYON_IN, x, y)
}

/// Badland strength at (x, y) (Atlas badK, ~3198: soft rock × dry × some relief; the full
/// build runs above 0.12). Soft-rock share read over 5 points 300 m apart, as for canyons;
/// none in dune fields, and it gives way to canyon country where that is strong, so a raised
/// plateau is cut by canyons and the softer lower ground breaks into badlands.
pub fn badland_k(d: &Dry, g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    let n = g.n;
    // rain read smoothly; soft beds, and no volcanic apron or till over them, from the geology
    // model (user, 6 Dec: badlands under a volcano were not geologically coherent)
    let p = cubic(&g.p_eff, n, x / gk - 0.5, y / gk - 0.5);
    let dry = smoothc(700.0, 350.0, p);
    if dry <= 0.0 {
        return 0.0;
    }
    let rel = 1000.0 * cubic(&g.relief, n, x / gk - 0.5, y / gk - 0.5);
    let broken = smoothc(40.0, 200.0, rel);
    // none in frost country (TRANSMISSION 346, as canyons): frost and soil creep smear the
    // gullies; the warmth at the ground's real height
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    let t = cubic(&g.t, n, fx, fy) - 6.5 * (cubic(&g.e, n, fx, fy) - cubic(&g.t_at, n, fx, fy));
    let mild = smoothc(-2.0, 3.0, t);
    if broken <= 0.0 || mild <= 0.0 {
        return 0.0;
    }
    let soft = allow(Feature::Badlands, &g.geo.at(x, y));
    if soft <= 0.0 {
        return 0.0;
    }
    // (the dune field's edge can run straight for kilometres: the badlands meet it in lobes,
    // E11 review)
    let lobe = 0.25 * (fbm(x / 1.5, y / 1.5, d.sd + 1491.0, 2) - 0.5)
        + 0.1 * (fbm(x / 0.3, y / 0.3, d.sd + 1492.0, 2) - 0.5);
    let sand = smoothc(0.2, 0.1, d.fields(g, x, y).0 + lobe);
    if sand <= 0.0 {
        return 0.0;
    }
    let cany = 1.0 - smoothc(0.15, 0.3, canyon_k(d, g, x, y));
    let cany = cany * mild;
    // never where the landscape unit contradicts it (TRANSMISSION 345)
    let k = soft * dry * broken * sand * cany;
    g.units.times_soft(k, super::units::BADLAND_IN, x, y)
        // the piedmont under a hard front stays smooth: the badlands start further down (A10)
        * (1.0 - 0.95 * g.fronts.read(&g.fronts.foot, g, x, y)).max(0.0)
}

/// How deep canyons cut at (x, y), km (Atlas: relief/2 + 80 m, 80 to 260 m, × strength).
pub fn canyon_depth(d: &Dry, g: &Global, x: f64, y: f64) -> f64 {
    let k = canyon_k(d, g, x, y);
    if k <= 0.15 {
        return 0.0;
    }
    let gk = g.m / 1000.0;
    let rel = 1000.0 * cubic(&g.relief, g.n, x / gk - 0.5, y / gk - 0.5);
    (rel * 0.5 + 80.0).clamp(80.0, 260.0) * k / 1000.0
}

/// Mesas at a point: (strength, bed spacing km).
pub fn mesa_fields(d: &Dry, g: &Global, x: f64, y: f64) -> (f64, f64) {
    if d.mesa.is_empty() {
        return (0.0, 0.05);
    }
    let gk = g.m / 1000.0;
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    (
        cubic(&d.mesa, g.n, fx, fy).clamp(0.0, 1.0),
        cubic(&d.spc, g.n, fx, fy).clamp(0.025, 0.09),
    )
}

/// What a mesa does to a height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mesa {
    /// The new height, km.
    pub e: f64,
    /// How strongly the beds step here (0 to 1), and the point lies on a cap's cliff.
    pub k: f64,
    pub cliff: bool,
    /// The height of the cap's top edge (the cliff's top), km, on a cliff.
    pub top: f64,
    /// On the top of a lone table or butte (review E3: rocky, user).
    pub table: bool,
}

/// Mesas and buttes (Atlas `strata` with beds every relief / 4): flat-lying hard caps over
/// soft slopes. The Atlas adds steps that roughly double its relief; here the height goes
/// through a stair instead, which keeps the relief and the water (a stair only reorders
/// heights, so it makes no new hollow): in each bed a flat cap, a cliff at its edge and a
/// talus slope below it. Bed levels wobble a little and some beds are weaker (Atlas `vr`).
/// `slope`: of the 100 m surface; on flat ground there is no cap edge to show.
pub fn mesa(d: &Dry, g: &Global, x: f64, y: f64, e: f64, slope: f64) -> Mesa {
    let (mk, spc) = mesa_fields(d, g, x, y);
    let none = Mesa {
        e,
        k: 0.0,
        cliff: false,
        top: 0.0,
        table: false,
    };
    if mk <= 0.01 {
        return remnant(d, g, x, y, none);
    }
    // caps stand on the high ground between valleys (review E3, Proposed): the 100 m ground
    // against its mean about 600 m around; on an even slope or in a valley the beds wear to a
    // plain talus, so there are tables and buttes, not long steps along the slopes
    let gk = g.m / 1000.0;
    let at = |u: f64, v: f64| cubic(&g.e, g.n, u / gk - 0.5, v / gk - 0.5);
    let ring = (0..8)
        .map(|q| {
            let a = q as f64 * std::f64::consts::FRAC_PI_4;
            at(x + 0.6 * cos(a), y + 0.6 * sin(a))
        })
        .sum::<f64>()
        / 8.0;
    // (wide soft badland country keeps them all: every hard bed shows as a step down its
    // slopes; user, 17 Dec, liked better than a smooth plain between rare tables. Never near
    // other rocks, canyons or a hard front, which have their own forms)
    let mut steps = cubic(&d.steps, g.n, x / gk - 0.5, y / gk - 0.5).clamp(0.0, 1.0);
    if steps > 0.0 {
        steps *= g.units.share(super::units::BADLAND, x, y);
    }
    let high = smoothc(0.0, 0.015, at(x, y) - ring).max(steps);
    // sand buries the beds on gentle ground (user, 22 Dec: straight lines carved in the sand):
    // their hidden steps there shed the dunes, and each left a bare groove along the contours
    let (dk, sand) = d.fields(g, x, y);
    let buried = smoothc(0.12, 0.2, dk) * smoothc(0.05, 0.2, sand) * smoothc(0.16, 0.1, slope);
    let high = high * (1.0 - buried);
    // bed levels wobble by up to about a tenth of the spacing (Atlas: 2.5 w at 350 m)
    let off = 0.1 * spc * 2.0 * (fbm(x / 0.35, y / 0.35, d.sd + 1480.0, 2) - 0.5);
    let t = (e + off) / spc;
    let f = t - t.floor();
    // each bed has its own strength, so caps break at different places on each level (Atlas:
    // 1.6 fbm - 0.25 at 550 m, one seed per level); a bed's strength holds through the bed,
    // so the stair still only reorders heights
    // (and about half the beds are too weak to stand as a cliff, review E3: fewer, bolder caps)
    let k = mk
        * (1.6 * fbm(x / 0.55, y / 0.55, d.sd + 1485.0 + 13.0 * t.floor(), 2) - 0.25)
            .clamp(0.0, 1.0)
        * smoothc(0.4, 0.6, h2(t.floor(), 7.0, d.sd + 2964.0)).max(steps)
        * high;
    if k <= 0.01 {
        return remnant(d, g, x, y, none);
    }
    let stair = 0.35 * smoothc(0.15, 0.8, f) + 0.65 * smoothc(0.8, 0.93, f);
    let m = (1.0 - k) * f + k * stair;
    remnant(
        d,
        g,
        x,
        y,
        Mesa {
            e: (t.floor() + m) * spc - off,
            k,
            cliff: k > 0.35 && (0.78..=0.95).contains(&f) && slope > 0.03 && 0.65 * k * spc > 0.012,
            top: (t.floor() + (1.0 - k) * 0.93 + k * (0.35 * smoothc(0.15, 0.8, 0.93) + 0.65))
                * spc
                - off,
            table: false,
        },
    )
}

/// Lone tables and buttes (review E3, Proposed; user's references: Monument Valley, Mont
/// Aiguille, Saharan escarpments): what is left of a cap once the slopes around have worn
/// back. On a jittered 2.5 km grid in mesa country, on ground above its surroundings: a flat
/// top one to two bed spacings over the highest ground under it, a rim cliff all round, a
/// talus skirt. Buttes 80 to 250 m in radius, tables 400 m to 1.3 km, drawn out along their
/// own axis, the tables cut by deep bays into lobes and fingers, with a few buttes standing
/// off them. Only raises the ground, and stands clear of drainage from beyond it.
/// The lone tables' and buttes' grid (2.5 km cells; up to four per cell).
const REM_CELL: f64 = 2.5;

/// Where remnant `b` of grid cell (i, j) would stand: centre, radius, table or butte (before
/// the checks of `rem_ok`).
fn rem_geom(d: &Dry, i: f64, j: f64, b: usize) -> Option<(f64, f64, f64, bool)> {
    let s = d.sd + 2965.0;
    let bf = b as f64;
    // mesas and buttes stay rare (E14 review, user, 14 Dec): only some 2.5 km cells hold a
    // group, more of them in regions of about 15 km where the country is more cut up, so a few
    // places keep crowded mesa country and most have none or one
    let region = fbm(i * REM_CELL / 15.0, j * REM_CELL / 15.0, s + 21.0, 2);
    if h2(i, j, s + 20.0) > 0.1 + 0.6 * smoothc(0.35, 0.7, region) {
        return None;
    }
    if b == 0 {
        let table = h2(i, j, s + 2.0) < 0.55;
        let r = if table {
            0.4 + 0.9 * h2(i, j, s + 3.0)
        } else {
            0.08 + 0.17 * h2(i, j, s + 3.0)
        };
        Some((
            (i + 0.25 + 0.5 * h2(i, j, s)) * REM_CELL,
            (j + 0.25 + 0.5 * h2(i, j, s + 1.0)) * REM_CELL,
            r,
            table,
        ))
    } else {
        // (fewer buttes round each table: up to three, a quarter of the chances each)
        if h2(i * 5.0 + bf, j, s + 13.0) > 0.25 {
            return None;
        }
        let a = h2(i * 5.0 + bf, j, s + 14.0) * std::f64::consts::TAU;
        let rr = 0.9 + 0.7 * h2(i * 5.0 + bf, j, s + 15.0);
        Some((
            (i + 0.25 + 0.5 * h2(i, j, s)) * REM_CELL + rr * cos(a),
            (j + 0.25 + 0.5 * h2(i, j, s + 1.0)) * REM_CELL + rr * sin(a),
            0.05 + 0.15 * h2(i * 5.0 + bf, j, s + 16.0),
            false,
        ))
    }
}

/// Whether a remnant stands at its place, and if so its top and the ground under its centre,
/// km.
#[allow(clippy::too_many_arguments)]
fn rem_ok(
    d: &Dry,
    g: &Global,
    i: f64,
    j: f64,
    bf: f64,
    cx: f64,
    cy: f64,
    r: f64,
) -> Option<(f64, f64)> {
    let gk = g.m / 1000.0;
    let at = |u: f64, v: f64| cubic(&g.e, g.n, u / gk - 0.5, v / gk - 0.5);
    let s = d.sd + 2965.0;
    let (mk, spc) = mesa_fields(d, g, cx, cy);
    if mk < 0.3 || h2(i, j, s + 4.0) > 0.35 + 0.5 * mk {
        return None;
    }
    // on high ground only, so the drainage keeps running round it
    let ring: Vec<f64> = (0..8)
        .map(|q| {
            let a = q as f64 * std::f64::consts::FRAC_PI_4;
            at(cx + r * 1.3 * cos(a), cy + r * 1.3 * sin(a))
        })
        .collect();
    let mid = at(cx, cy);
    if mid - ring.iter().sum::<f64>() / 8.0 < -0.004 {
        return None;
    }
    // not on a steep hillside: its talus would cut a scar across the slope (user)
    let lo = ring.iter().fold(f64::MAX, |a, &b| a.min(b));
    let hi = ring.iter().fold(f64::MIN, |a, &b| a.max(b));
    if hi - lo > 0.2 * 2.6 * r {
        return None;
    }
    // and clear of drainage lines coming from beyond it (more water than its own top
    // gathers), so no stream is dammed
    let (n, rc) = (g.n as f64, (r / gk).ceil() as i64);
    let (gi, gj) = ((cx / gk) as i64, (cy / gk) as i64);
    let wet = (-rc..=rc).any(|q| {
        (-rc..=rc).any(|p| {
            let (ii, jj) = (gi + p, gj + q);
            ii >= 0
                && jj >= 0
                && (ii as f64) < n
                && (jj as f64) < n
                && ((p * p + q * q) as f64).sqrt() * gk <= r
                && g.area[jj as usize * g.n + ii as usize] as f64
                    > 0.3 + std::f64::consts::PI * r * r
        })
    });
    if wet {
        return None;
    }
    let top =
        ring.iter().fold(mid, |a, &b| a.max(b)) + spc * (0.7 + 1.0 * h2(i * 5.0 + bf, j, s + 5.0));
    Some((top, mid))
}

/// Every lone table and butte of a world: centre (km), radius (km), table or butte, height
/// over its foot (m). For review lists (`worldgen landforms`).
pub fn remnants(d: &Dry, g: &Global) -> Vec<(f64, f64, f64, bool, f64)> {
    let mut out = Vec::new();
    if d.dk.is_empty() {
        return out;
    }
    let size = g.n as f64 * g.m / 1000.0;
    let nc = (size / REM_CELL).ceil() as i64;
    for j in -1..=nc {
        for i in -1..=nc {
            let (i, j) = (i as f64, j as f64);
            for b in 0..4 {
                let Some((cx, cy, r, table)) = rem_geom(d, i, j, b) else {
                    continue;
                };
                if cx < 0.0 || cy < 0.0 || cx >= size || cy >= size {
                    continue;
                }
                if let Some((top, mid)) = rem_ok(d, g, i, j, b as f64, cx, cy, r) {
                    out.push((cx, cy, r, table, (top - mid) * 1000.0));
                }
            }
        }
    }
    out
}

/// The lone tables and buttes that stand in the 3 x 3 grid cells around cell (ci, cj).
fn remnants_near(d: &Dry, g: &Global, ci: f64, cj: f64) -> Vec<Remnant> {
    let mut out = Vec::new();
    for dj in -1..=1 {
        for di in -1..=1 {
            let (i, j) = (ci + f64::from(di), cj + f64::from(dj));
            // a table, and up to three buttes standing off it (or alone)
            for q in 0..4 {
                let b = q as f64;
                if let Some((cx, cy, r, table)) = rem_geom(d, i, j, q)
                    && let Some((top, mid)) = rem_ok(d, g, i, j, b, cx, cy, r)
                {
                    out.push(Remnant {
                        i,
                        j,
                        b,
                        cx,
                        cy,
                        r,
                        table,
                        top,
                        mid,
                    });
                }
            }
        }
    }
    out
}

fn remnant(d: &Dry, g: &Global, x: f64, y: f64, mut ms: Mesa) -> Mesa {
    let gk = g.m / 1000.0;
    let at = |u: f64, v: f64| cubic(&g.e, g.n, u / gk - 0.5, v / gk - 0.5);
    let s = d.sd + 2965.0;
    let (ci, cj) = ((x / REM_CELL).floor(), (y / REM_CELL).floor());
    let grid = d
        .memo
        .remnants
        .get_or_init(|| Grid::new((g.n as f64 * g.m / 1000.0 / REM_CELL).ceil() as i64));
    let outside;
    let near = match grid.slot(ci as i64, cj as i64) {
        Some(s) => s.get_or_init(|| remnants_near(d, g, ci, cj)),
        None => {
            outside = remnants_near(d, g, ci, cj);
            &outside
        }
    };
    for m in near {
        let &Remnant {
            i,
            j,
            b: bf,
            cx,
            cy,
            r,
            table,
            top,
            mid,
        } = m;
        if hypot(x - cx, y - cy) > r * 2.2 + 0.45 {
            continue;
        }
        // a ragged outline: drawn out along its own axis, with lobes, a rough edge
        // and, on tables, deep bays cut in from the rim
        let (dx, dy) = (x - cx, y - cy);
        let id = i * 7.0 + j + bf * 31.0;
        let ang = h2(i * 5.0 + bf, j, s + 8.0) * std::f64::consts::PI;
        let el = 1.0 + 1.2 * h2(i * 5.0 + bf, j, s + 9.0);
        let (pu, pw) = (
            dx * cos(ang) + dy * sin(ang),
            -dx * sin(ang) + dy * cos(ang),
        );
        let rad = hypot(pu / el.sqrt(), pw * el.sqrt()) / r;
        let mut rr = rad
            + 0.6 * (fbm(x / (r * 0.7), y / (r * 0.7), s + 6.0 + id, 2) - 0.5)
            + 0.25 * (fbm(x / (r * 0.25), y / (r * 0.25), s + 10.0 + id, 2) - 0.5)
            + 0.12 * (fbm(x / 0.04, y / 0.04, s + 7.0, 2) - 0.5);
        if table {
            // bays: rounded bites (amphitheatres) where a noise of about half the
            // radius is high, reaching in to about a third of the radius
            let bay = fbm(x / (r * 0.45), y / (r * 0.45), s + 17.0 + id, 3);
            rr += 1.4 * smoothc(0.56, 0.7, bay) * smoothc(0.3, 0.75, rad);
        }
        let hh = top - mid;
        // breaches (user, 14 Dec; Proposed): about half the low tables and buttes
        // (under 100 m) had part of their rim collapse into a rubble ramp from the foot
        // to the top, so they can be climbed without a cliff
        let bid = i * 5.0 + bf;
        let breach = if hh < 0.1 && h2(bid, j, s + 20.0) < 0.5 {
            let ba = h2(bid, j, s + 21.0) * std::f64::consts::TAU;
            let wb = r * (0.15 + 0.2 * h2(bid, j, s + 22.0)) + 0.03;
            let along = dx * cos(ba) + dy * sin(ba);
            let perp = (-dx * sin(ba) + dy * cos(ba)).abs()
                + 0.5 * wb * (fbm(x / 0.08, y / 0.08, s + 23.0, 2) - 0.5);
            (1.0 - smoothc(0.6 * wb, wb, perp)) * smoothc(0.0, 0.4 * r, along)
        } else {
            0.0
        };
        // the collapse eats a scallop into the rim
        rr += 0.3 * breach * smoothc(0.5, 0.9, rad);
        let u = (rr - 1.0) * r;
        // the cap is not a floor: a slight tilt and swells of up to about 10 m (user)
        let cap = top
            + 0.03 * (h2(i * 5.0 + bf, j, s + 11.0) - 0.5) * pu / r.max(0.3)
            + 0.024 * (fbm(x / 0.35, y / 0.35, s + 12.0, 3) - 0.5)
            + 0.012 * (fbm(x / 0.1, y / 0.1, s + 19.0, 2) - 0.5);
        // the border (user, 14 Dec; Proposed): the talus eases out towards its foot,
        // and about half the remnants step down: a first cliff, a bench 40 to 120 m
        // wide, a lower cliff, then the talus
        // (and steepens again after 250 m, so on a hillside the apron meets the ground soon,
        // never a wide disk round the remnant)
        let tal = |v: f64| {
            0.65 * v.clamp(0.0, 0.1) + 0.35 * (v - 0.1).clamp(0.0, 0.15) + 0.9 * (v - 0.25).max(0.0)
        };
        let benched = h2(bid, j, s + 25.0) < 0.5 && hh > 0.04;
        let bw = 0.04 + 0.08 * h2(bid, j, s + 26.0);
        let prof = if u <= 0.0 {
            cap
        } else {
            let wall = if benched {
                cap - 0.4 * hh * (u / 0.012).min(1.0)
                    - 0.08 * (u - 0.012).clamp(0.0, bw)
                    - 0.25 * hh * ((u - 0.012 - bw) / 0.012).clamp(0.0, 1.0)
                    - tal(u - 0.024 - bw)
            } else {
                cap - 0.6 * hh * (u / 0.012).min(1.0) - tal(u - 0.012)
            };
            // the ramp: from about 17 up to 45 degrees down to the foot (user, 14 Dec)
            let len = hh / (0.3 + 0.7 * h2(bid, j, s + 24.0)) + 0.02;
            let ramp = cap - hh * (u / len).min(1.0) - 0.65 * (u - len).max(0.0);
            wall + (ramp - wall).max(0.0) * breach
        };
        if prof > ms.e + 0.0005 {
            ms.e = prof;
            ms.k = ms.k.max(if u <= 0.0 { 1.0 } else { 0.5 });
            ms.table |= u <= 0.0;
            let on_wall = (u > -0.004 && u < 0.014) || (benched && u > 0.01 + bw && u < 0.026 + bw);
            if on_wall && prof - at(x, y) > 0.012 && breach < 0.4 {
                ms.cliff = true;
                ms.top = top;
            }
        }
    }
    ms
}

/// Builds the dry-land fields of a world.
pub fn build(g: &Global, sd: f64) -> Dry {
    let n = g.n;
    let nn = n * n;
    // rain and rock shares averaged over the box (separable box blur)
    let blur = |v: &[f32]| -> Vec<f32> {
        let mut a = vec![0f32; nn];
        for j in 0..n {
            for i in 0..n {
                let (i0, i1) = (i.saturating_sub(BOX), (i + BOX).min(n - 1));
                let s: f32 = v[j * n + i0..=j * n + i1].iter().sum();
                a[j * n + i] = s / (i1 - i0 + 1) as f32;
            }
        }
        let mut b = vec![0f32; nn];
        for j in 0..n {
            for i in 0..n {
                let (j0, j1) = (j.saturating_sub(BOX), (j + BOX).min(n - 1));
                let mut s = 0.0;
                for q in j0..=j1 {
                    s += a[q * n + i];
                }
                b[j * n + i] = s / (j1 - j0 + 1) as f32;
            }
        }
        b
    };
    let ind = |want: u8| -> Vec<f32> {
        (0..nn)
            .map(|k| f32::from(u8::from(g.lith[k] == want && g.sea[k] == 0)))
            .collect()
    };
    let landf: Vec<f32> = (0..nn)
        .map(|k| f32::from(u8::from(g.sea[k] == 0)))
        .collect();
    let rain: Vec<f32> = (0..nn)
        .map(|k| if g.sea[k] == 0 { g.p[k] } else { 0.0 })
        .collect();
    // the rain as the ground feels it (`Global::p_eff`) for the dune fields and the mesas; the
    // sand's own limit already falls with the warmth and reads the rain itself
    let felt: Vec<f32> = (0..nn)
        .map(|k| if g.sea[k] == 0 { g.p_eff[k] } else { 0.0 })
        .collect();
    let (land, rain, felt) = (blur(&landf), blur(&rain), blur(&felt));
    // the ground's mean temperature (the sheet's, 6.5 °C per km above its ground)
    let temp: Vec<f32> = (0..nn)
        .map(|k| {
            if g.sea[k] == 0 {
                g.t[k] - 6.5 * (g.e[k].max(0.0) - g.t_at[k])
            } else {
                0.0
            }
        })
        .collect();
    let temp = blur(&temp);
    // the height range within about 3 km, and the ground's height against its surroundings
    // within about 5 km (a sheltered basin lies below them)
    let rel3 = blur(&range_box(&g.e, n, 15));
    let mean5 = box_mean(&g.e, n, 50);
    let (cr, li, so) = (
        blur(&ind(v2::CRYSTALLINE)),
        blur(&ind(v2::LIMESTONE)),
        blur(&ind(v2::SOFT)),
    );
    let mut d = Dry::none();
    d.sd = sd;
    d.dk = vec![0f32; nn];
    d.sand = vec![0f32; nn];
    d.mesa = vec![0f32; nn];
    d.spc = vec![0.05f32; nn];
    d.clim = vec![0f32; nn];
    d.mob = vec![0f32; nn];
    d.steps = {
        let share: Vec<f32> = (0..nn).map(|k| so[k] / land[k].max(0.01)).collect();
        blur(&share)
            .iter()
            .map(|&v| smoothc(0.95, 0.995, f64::from(v)) as f32)
            .collect()
    };
    // the rock right here (soft beds or limestone), over about 250 m, so a mesa fades out at a
    // rock contact instead of stepping
    let bedded: Vec<f32> = {
        let ind: Vec<f32> = (0..nn)
            .map(|k| f32::from(u8::from(matches!(g.lith[k], v2::SOFT | v2::LIMESTONE))))
            .collect();
        let mut out = vec![0f32; nn];
        for j in 0..n {
            for i in 0..n {
                let (mut s, mut c) = (0.0, 0.0);
                for b in j.saturating_sub(2)..=(j + 2).min(n - 1) {
                    for a in i.saturating_sub(2)..=(i + 2).min(n - 1) {
                        s += ind[b * n + a];
                        c += 1.0;
                    }
                }
                out[j * n + i] = s / c;
            }
        }
        out
    };
    for k in 0..nn {
        let l = f64::from(land[k]);
        if l < 0.05 {
            continue;
        }
        let p = f64::from(felt[k]) / l;
        let sh = (f64::from(so[k]) + 0.4 * f64::from(li[k]) + 0.2 * f64::from(cr[k])) / l;
        // dune climate (user, 20 Dec; values Proposed): sand seas want warm, broad low ground.
        // Warmth: full from about 15 °C, half at 8 °C, none at 0 °C, but for a rare cold field
        // (an oddity: a slow noise picks about one place in twenty-five); broad ground: full
        // under 150 m of height range within 3 km, none over 450 m. Within today's dry belt.
        let (cx, cy) = (
            ((k % n) as f64 + 0.5) * g.m / 1000.0,
            ((k / n) as f64 + 0.5) * g.m / 1000.0,
        );
        let tc = f64::from(temp[k]) / l;
        let odd = smoothc(0.7, 0.78, fbm(cx / 30.0, cy / 30.0, sd + 3570.0, 3));
        let warm = smoothc(0.0, 15.0, tc).max(0.5 * odd);
        let rel_m = f64::from(rel3[k]) * 1000.0;
        let clim = warm * smoothc(450.0, 150.0, rel_m);
        let dk = smoothc(260.0, 110.0, p) * sh * clim;
        d.dk[k] = dk as f32;
        d.sand[k] = (dk * (0.6 + 0.8 * smoothc(200.0, 60.0, p))).clamp(0.0, 1.0) as f32;
        d.clim[k] = clim as f32;
        // sand mobility = wind × dryness (Proposed). The wind: a slow regional strength,
        // stronger over open flat ground, weaker in a basin sheltered below its surroundings.
        // Dryness against the warmth (a desert limit of about 10 mm per °C + 70 mm): plants
        // hold the sand where the year is wet for its warmth; frost holds it too.
        let base = 0.25 + 0.9 * fbm(cx / 25.0, cy / 25.0, sd + 3571.0, 3);
        let open = smoothc(300.0, 60.0, rel_m);
        let below = f64::from(mean5[k]) - f64::from(g.e[k]).max(0.0);
        let shelter = smoothc(0.03, 0.25, below);
        let wind = (base + 0.2 * open - 0.35 * shelter - 0.1).clamp(0.0, 1.0);
        let desert_p = (10.0 * tc + 70.0).max(50.0);
        let dry = smoothc(1.4, 0.5, f64::from(rain[k]) / l / desert_p);
        d.mob[k] = (wind * dry * (0.5 + 0.5 * warm)).clamp(0.0, 1.0) as f32;
        // mesas (Atlas ~3195): mesaK = (soft + limestone) × smooth(600, 300, rain) ×
        // smooth(80, 250, relief m), on above 0.08; beds every relief / 4, 25 to 90 m
        let rel = f64::from(g.relief[k]) * 1000.0;
        let mk = (f64::from(so[k]) + f64::from(li[k])) / l
            * smoothc(600.0, 300.0, p)
            * smoothc(80.0, 250.0, rel);
        // no mesa where the beds are tilted or crumbled (cold country, by a massif); from the
        // geology model, none under a volcanic apron or glacial till
        let gx = ((k % n) as f64 + 0.5) * g.m / 1000.0;
        let gy = ((k / n) as f64 + 0.5) * g.m / 1000.0;
        let geo = g.geo.at(gx, gy);
        let cover = (1.0 - smoothc(0.2, 0.6, geo.ash)) * (1.0 - smoothc(0.3, 0.7, geo.till));
        d.mesa[k] =
            (smoothc(0.08, 0.25, mk) * f64::from(bedded[k]) * cover * f64::from(g.flat[k])) as f32;
        d.spc[k] = ((rel / 4.0).clamp(25.0, 90.0) / 1000.0) as f32;
    }
    // per world, as the Atlas draws them per sheet (5 m per px: L px × 0.005 km)
    let r = |i: f64| h2(i, 81.0, sd + 1400.0);
    let u = r(4.0);
    d.lam = [
        (140.0 + 80.0 * u) * 0.005,
        (40.0 + 30.0 * u) * 0.005,
        (220.0 + 120.0 * u) * 0.005,
        (100.0 + 50.0 * u) * 0.005,
        (70.0 + 40.0 * u) * 0.005,
        (80.0 + 40.0 * u) * 0.005,
    ];
    d.hgt = [45.0, 14.0, 90.0, 110.0, 12.0, 24.0];
    d.cdep = canyon_cut(&d, g);
    d
}

/// The height range (max − min) within `r` cells on each side, per cell (separable).
fn range_box(e: &[f32], n: usize, r: usize) -> Vec<f32> {
    let pass = |v: &[f32], rows: bool, f: fn(f32, f32) -> f32| -> Vec<f32> {
        let mut out = vec![0f32; n * n];
        for a in 0..n {
            for b in 0..n {
                let (lo, hi) = (b.saturating_sub(r), (b + r).min(n - 1));
                let mut m = if rows { v[a * n + lo] } else { v[lo * n + a] };
                for t in lo..=hi {
                    m = f(m, if rows { v[a * n + t] } else { v[t * n + a] });
                }
                if rows {
                    out[a * n + b] = m;
                } else {
                    out[b * n + a] = m;
                }
            }
        }
        out
    };
    let e0: Vec<f32> = e.iter().map(|v| v.max(0.0)).collect();
    let hi = pass(&pass(&e0, true, f32::max), false, f32::max);
    let lo = pass(&pass(&e0, true, f32::min), false, f32::min);
    hi.iter().zip(&lo).map(|(a, b)| a - b).collect()
}

/// The mean height within `r` cells on each side (separable running sums).
fn box_mean(e: &[f32], n: usize, r: usize) -> Vec<f32> {
    let e0: Vec<f64> = e.iter().map(|v| f64::from(v.max(0.0))).collect();
    let a = v2::blur_axis(&e0, n, r, true);
    v2::blur_axis(&a, n, r, false)
        .iter()
        .map(|&v| v as f32)
        .collect()
}

/// How deep canyons have cut at each 100 m cell, km (canyon rework, user 6 Dec: canyons too
/// aggressive). A canyon is cut by its river after the land rose, the cut climbing upstream as
/// a step (a knickpoint), fast in big rivers and slowly in small ones. Followed on the whole
/// world's drainage, so every detail sheet reads the same values: the full depth (relief/2 +
/// 80 m, 80 to 260 m, × strength) where a river leaves canyon country or meets the sea or a
/// lake, the step fading upstream over a length that grows with the catchment (6 km × √area,
/// 0.3 to 40 km: about 4 km at 0.4 km², 19 km at 10 km²), so main rivers are cut in far
/// upstream.
fn canyon_cut(d: &Dry, g: &Global) -> Vec<f32> {
    let n = g.n;
    let nn = n * n;
    let gk = g.m / 1000.0;
    let ck: Vec<f64> = (0..nn)
        .map(|k| {
            if g.sea[k] != 0 {
                return 0.0;
            }
            let x = ((k % n) as f64 + 0.5) * gk;
            let y = ((k / n) as f64 + 0.5) * gk;
            canyon_k(d, g, x, y)
        })
        .collect();
    if ck.iter().all(|&v| v <= 0.15) {
        return vec![0.0; nn];
    }
    // donors of each cell, then an order from the outlets upstream
    let mut cnt = vec![0usize; nn + 1];
    for &r in &g.down {
        if r >= 0 {
            cnt[r as usize + 1] += 1;
        }
    }
    for k in 0..nn {
        cnt[k + 1] += cnt[k];
    }
    let mut fill = cnt.clone();
    let mut don = vec![0usize; nn];
    for (k, &r) in g.down.iter().enumerate() {
        if r >= 0 {
            don[fill[r as usize]] = k;
            fill[r as usize] += 1;
        }
    }
    let mut ord: Vec<usize> = (0..nn).filter(|&k| g.down[k] < 0).collect();
    let mut i = 0;
    while i < ord.len() {
        let c = ord[i];
        ord.extend_from_slice(&don[cnt[c]..cnt[c + 1]]);
        i += 1;
    }
    // how far the cut has climbed (1 at the outlet, fading upstream), apart from the local
    // depth it can reach, so a faint stretch at the edge of canyon country does not limit the
    // canyons above it
    let mut reach = vec![0.0f64; nn];
    let mut dep = vec![0.0f32; nn];
    for &k in &ord {
        if ck[k] <= 0.15 || g.lake[k] != 0 {
            continue;
        }
        let r = g.down[k];
        reach[k] = if r < 0 || ck[r as usize] <= 0.15 || g.lake[r as usize] != 0 {
            1.0
        } else {
            let r = r as usize;
            let step = if r % n != k % n && r / n != k / n {
                1.414
            } else {
                1.0
            } * gk;
            let l = (6.0 * f64::from(g.area[k]).sqrt()).clamp(0.3, 40.0);
            reach[r] * (-step / l).exp()
        };
        let rel = f64::from(g.relief[k]) * 1000.0;
        let pot = (rel * 0.5 + 80.0).clamp(80.0, 260.0) * ck[k] / 1000.0;
        dep[k] = (pot * reach[k]) as f32;
    }
    dep
}

/// The canyon depth reached near (x, y), km: the deepest 100 m cell within about 150 m, so a
/// side canyon takes the depth of the main canyon it joins.
pub fn canyon_cut_near(d: &Dry, g: &Global, x: f64, y: f64) -> f64 {
    if d.cdep.is_empty() {
        return 0.0;
    }
    let n = g.n as i64;
    let gk = g.m / 1000.0;
    // the deepest of the 3 × 3 cells around a cell, read bilinearly between cells (read per
    // cell, the depth stepped at the 100 m cells and wide canyon floors showed square steps,
    // 13 Dec)
    let near = |i: i64, j: i64| -> f64 {
        let mut m = 0.0f64;
        for dj in -1..=1 {
            for di in -1..=1 {
                let (a, b) = (i + di, j + dj);
                if a >= 0 && b >= 0 && a < n && b < n {
                    m = m.max(f64::from(d.cdep[(b * n + a) as usize]));
                }
            }
        }
        m
    };
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    let (i, j) = (fx.floor() as i64, fy.floor() as i64);
    let (u, v) = (fx - i as f64, fy - j as f64);
    (near(i, j) * (1.0 - u) + near(i + 1, j) * u) * (1.0 - v)
        + (near(i, j + 1) * (1.0 - u) + near(i + 1, j + 1) * u) * v
}

fn asym(f: f64, cut: f64) -> f64 {
    if f < cut {
        pow(f / cut, 1.4)
    } else {
        pow(1.0 - (f - cut) / (1.0 - cut), 1.2)
    }
}

fn tri(f: f64) -> f64 {
    pow(1.0 - (2.0 * f - 1.0).abs(), 1.7)
}

fn frac(v: f64) -> f64 {
    v - v.floor()
}

/// The weight of each dune type for a sand supply and a number of winds (the Atlas's choice,
/// with soft edges so that two types blend where they meet).
pub fn weights(sand: f64, winds: f64) -> [f64; 6] {
    let lo = smoothc(0.31, 0.39, sand);
    let (a, b, c) = (
        smoothc(0.26, 0.34, winds),
        smoothc(0.58, 0.66, winds),
        smoothc(0.78, 0.86, winds),
    );
    let wb = smoothc(0.56, 0.64, winds);
    let big = smoothc(0.66, 0.74, sand);
    let st = smoothc(0.51, 0.59, sand);
    let mut w = [0.0; 6];
    w[BARCHAN] = (1.0 - lo) * (1.0 - wb);
    w[DOME] = (1.0 - lo) * wb + lo * c * (1.0 - st);
    w[TRANSVERSE] = lo * ((1.0 - a) + (b - c) * (1.0 - big));
    w[LINEAR] = lo * (a - b);
    w[DRAA] = lo * (b - c) * big;
    w[STAR] = lo * c * st;
    w
}

/// The shape (0 to 1) of an oriented dune type at a point, in the wind's frame.
fn oriented(d: &Dry, t: usize, x: f64, y: f64, sp: f64) -> f64 {
    let l = d.lam[t];
    let sd = d.sd + 1410.0 + 40.0 * t as f64;
    let (u, v) = d.frame(x, y);
    let wq = fbm(x / (l * 3.0), y / (l * 3.0), sd + 3.0, 3) - 0.5;
    if t == LINEAR {
        // (the crest also wanders at a few hundred metres, so no stretch of a ridge or of its
        // steep side runs dead straight: A9)
        let ph = v / l
            + 1.6 * (fbm(u / (l * 4.5), v / (l * 2.5), sd, 3) - 0.5)
            + 0.35 * wq
            + 1.2 * (fbm(u / (l * 0.5), v / (l * 1.5), sd + 8.0, 3) - 0.5);
        let f = frac(ph);
        let env = smoothc(
            0.25,
            0.55,
            fbm(u / (l * 6.0), ph.floor() * 3.7, sd + 1.0, 2) + 0.35 * sp,
        );
        let z = tri(f) * env * (0.75 + 0.5 * fbm(u / (l * 2.0), v / l, sd + 2.0, 2));
        let p2 = u / (l * 0.22) + 0.6 * (fbm(u / l, v / (l * 0.4), sd + 4.0, 2) - 0.5) * 4.0;
        z.max(0.12 * asym(frac(p2), 0.75) * (1.0 - z))
    } else {
        // transverse crests; on draa the small dunes riding on the big ridges (a fixed spacing:
        // the Atlas varies it with a noise, which turns to grit far from the origin)
        let ll = if t == DRAA { l * 0.2 } else { l };
        let extra = if t == DRAA {
            2.0 * fbm(x / l, y / l, sd + 17.0, 2)
        } else {
            0.0
        };
        let pc = u / ll
            + 0.55 * sin(v / (ll * 1.3) + 3.0 * wq + extra).abs()
            + 0.8 * (fbm(v / (ll * 3.0), u / (ll * 6.0), sd + 5.0, 3) - 0.5);
        let z = asym(frac(pc), 0.72)
            * smoothc(
                0.2,
                0.5,
                fbm(v / (ll * 2.0), u / (ll * 2.0), sd + 6.0, 2) + 0.3 * sp,
            );
        if t != DRAA {
            return z;
        }
        let pd = (v + 0.4 * u) / l + 0.8 * (fbm(u / (l * 4.0), v / (l * 3.0), sd + 7.0, 3) - 0.5);
        let big = tri(frac(pd));
        let sup = smoothc(0.35, 0.65, fbm(x / (l * 0.5), y / (l * 0.5), sd + 15.0, 3));
        0.8 * big + 0.2 * z * (0.3 + 0.7 * big) * sup
    }
}

/// Star and dome shapes (no wind direction).
fn round(d: &Dry, t: usize, x: f64, y: f64, sp: f64) -> f64 {
    let l = d.lam[t];
    let sd = d.sd + 1410.0 + 40.0 * t as f64;
    if t == STAR {
        let xs = x + l * 0.9 * (fbm(x / (l * 1.5), y / (l * 1.5), sd + 12.0, 3) - 0.5);
        let ys = y + l * 0.9 * (fbm(x / (l * 1.5) + 9.0, y / (l * 1.5), sd + 13.0, 3) - 0.5);
        let r1 = rid(xs / l, ys / l, sd + 8.0, 3);
        let r2 = rid(xs / (l * 0.4), ys / (l * 0.4), sd + 9.0, 2);
        let pk = fbm(x / (l * 0.8), y / (l * 0.8), sd + 14.0, 2);
        pow(((r1 - 0.42) / 0.58).clamp(0.0, 1.0), 1.2)
            * (0.55 + 0.45 * smoothc(0.35, 0.7, pk))
            * 0.9
            + 0.1 * r2.powi(3)
    } else {
        let db = fbm(x / (l * 0.6), y / (l * 0.6), sd + 10.0, 3);
        let dn = fbm(x / (l * 0.25), y / (l * 0.25), sd + 11.0, 2);
        pow(smoothc(0.5, 0.72, db + 0.2 * (dn - 0.5) + 0.1 * sp), 1.3)
    }
}

/// The steepest 100 m ground a barchan stands on.
const BARCHAN_SLOPE: f64 = 0.05;

/// Barchans: lone crescents, horns downwind. One candidate per cell of a grid as wide as the
/// crest spacing; it stands where the barchan weight, the ground and the supply allow, and no
/// stronger candidate stands within 2.2 radii (Atlas: no two closer than 2.2 radii).
fn barchans(
    d: &Dry,
    g: &Global,
    net: &Network,
    x: f64,
    y: f64,
    slope: &dyn Fn(f64, f64) -> f64,
) -> f64 {
    let l = d.lam[BARCHAN];
    let sd = d.sd + 1460.0;
    let cand = |i: f64, j: f64| -> Option<(f64, f64, f64, f64)> {
        let bx = (i + h2(i, j, sd)) * l;
        let by = (j + h2(i, j, sd + 1.0)) * l;
        let (dk, sand) = d.fields(g, bx, by);
        if dk < 0.12 {
            return None;
        }
        let w = weights(sand, d.winds(bx, by))[BARCHAN];
        // Atlas: 10 + 50 × supply barchans on a 14.5 km² sheet
        let dens = (10.0 + 50.0 * sand) / 14.5 * l * l;
        let pr = h2(i, j, sd + 2.0);
        if pr > dens * w * smoothc(0.12, 0.2, dk) {
            return None;
        }
        let sup = (1.5 * fbm(bx / 1.5, by / 1.2, d.sd + 1404.0, 3) - 0.2).clamp(0.0, 1.0);
        // on flat ground only: a crescent walks over plains, and one lying across a slope is
        // a nonsense (user, 17 Dec; limit Proposed)
        if sup < 0.05 || slope(bx, by) > BARCHAN_SLOPE {
            return None;
        }
        // and on sand or at its edge, never alone in grass or scrub (user, 17 Dec)
        let gk = g.m / 1000.0;
        let li = |v: &[f32]| super::cover::lin(v, g.n, bx / gk - 0.5, by / gk - 0.5);
        let rain = li(&g.p);
        let tb = li(&g.t) - 6.5 * (li(&g.e).max(0.0) - li(&g.t_at));
        if rain > super::cover::sand_rain_t(bx, by, d.sd, tb) {
            return None;
        }
        // none in a stream's way: the crescent stays clear of the stream line
        let r = l * (0.25 + 0.35 * h2(i, j, sd + 3.0));
        let clear = 1.3 * r + 0.03;
        if water_near(g, bx, by, clear) || stream_distance(net, bx, by, clear) < clear {
            return None;
        }
        Some((bx, by, r, pr))
    };
    // the crescent standing in cell (i, j), if any: its centre and radius
    let stands = |i: f64, j: f64| -> Option<[f64; 3]> {
        let (bx, by, r, pr) = cand(i, j)?;
        // a stronger neighbour too close takes the place
        for qj in -2..=2 {
            for qi in -2..=2 {
                if (qi, qj) != (0, 0)
                    && let Some((ox, oy, orr, op)) = cand(i + f64::from(qi), j + f64::from(qj))
                    && op < pr
                    && hypot(ox - bx, oy - by) < orr.max(r) * 2.2
                {
                    return None;
                }
            }
        }
        Some([bx, by, r])
    };
    let blocks = d.memo.barchans.get_or_init(|| {
        Grid::new((g.n as f64 * g.m / 1000.0 / l / BARCHAN_BLOCK as f64).ceil() as i64)
    });
    let kept = |i: i64, j: i64| -> Option<[f64; 3]> {
        let (bi, bj) = (i.div_euclid(BARCHAN_BLOCK), j.div_euclid(BARCHAN_BLOCK));
        let Some(s) = blocks.slot(bi, bj) else {
            return stands(i as f64, j as f64);
        };
        let v = s.get_or_init(|| {
            (0..BARCHAN_BLOCK * BARCHAN_BLOCK)
                .map(|k| {
                    let (a, b) = (k % BARCHAN_BLOCK, k / BARCHAN_BLOCK);
                    stands(
                        (bi * BARCHAN_BLOCK + a) as f64,
                        (bj * BARCHAN_BLOCK + b) as f64,
                    )
                })
                .collect()
        });
        v[((j - bj * BARCHAN_BLOCK) * BARCHAN_BLOCK + i - bi * BARCHAN_BLOCK) as usize]
    };
    let (ci, cj) = ((x / l).floor() as i64, (y / l).floor() as i64);
    let mut z: f64 = 0.0;
    for dj in -2..=2 {
        for di in -2..=2 {
            let Some([bx, by, r]) = kept(ci + di, cj + dj) else {
                continue;
            };
            if (x - bx).abs() > r * 2.0 || (y - by).abs() > r * 2.0 {
                continue;
            }
            let wa = d.wind(bx, by);
            let (wx, wy) = (cos(wa), sin(wa));
            let du = (x - bx) * wx + (y - by) * wy;
            let dv = -(x - bx) * wy + (y - by) * wx;
            let outer = 1.0 - hypot((du - 0.3 * r) / (r * 1.25), dv / r);
            let inner = hypot((du - 1.05 * r) / (r * 0.95), dv / (r * 0.82)) - 1.0;
            if outer <= 0.0 || inner <= 0.0 {
                continue;
            }
            let zz = (outer * 1.6).min(inner * 2.2).min(1.0)
                * smoothc(
                    -1.2 * r,
                    0.0,
                    -dv.abs() * 0.6 - (du - 0.2 * r).max(0.0) * 0.8 + 0.3 * r,
                );
            z = z.max(zz * (r / (l * 0.6)));
        }
    }
    z
}

/// The dry lands at a point (`rock`: the cell's rock code).
pub fn at(d: &Dry, g: &Global, net: &Network, x: f64, y: f64, rock: u8) -> DAt {
    let (dk, sand) = d.fields(g, x, y);
    let on = smoothc(0.12, 0.2, dk);
    if on <= 0.0 {
        return DAt::default();
    }
    let gk = g.m / 1000.0;
    let n = g.n;
    let slope = |x: f64, y: f64| {
        let e = |x: f64, y: f64| cubic(&g.e, n, x / gk - 0.5, y / gk - 0.5);
        hypot(
            (e(x + 0.05, y) - e(x - 0.05, y)) / 0.1,
            (e(x, y + 0.05) - e(x, y - 0.05)) / 0.1,
        )
    };
    let sl = slope(x, y);
    let wn = d.winds(x, y);
    let mut w = weights(sand, wn);
    // dune climate and mobility (user, 20 Dec): lone barchans walk only where the sand moves
    // freely; fixed dunes stand lower, worn round under their plants
    let (clim, mob) = d.climate(g, x, y);
    // (and in warm country: a cool desert's thin sand lies as sheets and streaks, not as
    // crescents walking a plain)
    w[BARCHAN] *= smoothc(0.35, 0.55, mob) * smoothc(0.5, 0.85, clim);
    let fixed = smoothc(0.45, 0.2, mob);
    let hk = (0.3 + 0.7 * clim) * (1.0 - 0.35 * fixed);
    let wind = d.wind(x, y);
    // sand supply (Atlas `supply`): patchy at 1.2 to 1.5 km
    let pat = 1.5 * fbm(x / 1.5, y / 1.2, d.sd + 1404.0, 3) - 0.2;
    // water first (user, 5 Dec): streams go around the dunes, never through them. The stream
    // lines are fixed on the 100 m pass, so the sand thins out along them: the supply drops
    // over a corridor as wide as the dunes are tall (about 4 times their height plus 80 m), so
    // dunes shrink and end on their own before the stream, with no slot cut through them
    let hmax: f64 = (0..6).map(|t| w[t] * d.hgt[t] * 1.3).sum();
    let out = GAP_IN + 0.08 + 4.0 * hmax / 1000.0;
    // towards a lake or a dried one they thin out the same way, over about 150 m from the shore
    // as the tiles draw it (a cut at the 100 m lake cells left boxy ledges of sand)
    let (lx, ly) = super::tile::lake_point(g, x, y, d.sd);
    let shore = smoothc(0.45, 0.02, cubic(&g.lake_soft, n, lx, ly));
    let sea_by = [(0.03, 0.0), (-0.03, 0.0), (0.0, 0.03), (0.0, -0.03)]
        .iter()
        .any(|&(dx, dy)| {
            let c = |v: f64| ((v / gk).max(0.0) as usize).min(n - 1);
            g.sea[c(y + dy) * n + c(x + dx)] != 0
        });
    let corridor = if sea_by || shore <= 0.0 {
        0.0
    } else {
        shore * smoothc(GAP_IN + 0.02, out, stream_distance(net, x, y, out))
    };
    if corridor <= 0.0 {
        return DAt {
            wind,
            ..DAt::default()
        };
    }
    let sp = (sand * 1.6 * pat).clamp(0.0, 1.0) * corridor;
    // the relief in the wind's way (F6, user 14 Dec; Proposed): read on the 100 m ground along
    // the wind. Sand piles up before a wall (echo dunes, a bare gap at its very foot), climbs a
    // windward slope as a smooth ramp, spills down a lee slope below a crest (falling dunes),
    // fills the hollows, and leaves a bare shadow on the low ground just behind a high obstacle
    let rel = relief_sand(d, g, x, y, wind, sl);
    let sp = (sp * (1.0 + rel.echo) * (1.0 - rel.shadow)).clamp(0.0, 1.0);
    // gentle ground only; on crystalline rock only with plenty of sand
    let gentle = smoothc(0.14, 0.1, sl)
        * if rock == v2::CRYSTALLINE {
            smoothc(0.45, 0.55, sand)
        } else {
            1.0
        };
    // the dune shapes, and the same without the gentle-ground fade (for slip faces)
    let (mut h, mut shape) = (0.0, 0.0);
    let mut kind = BARCHAN;
    let mut best = -1.0;
    for t in 0..6 {
        if w[t] > best {
            (best, kind) = (w[t], t);
        }
        if w[t] < 0.02 {
            continue;
        }
        let amp =
            hk * d.hgt[t] * (0.7 + 0.6 * fbm(x / 18.0, y / 18.0, d.sd + 1405.0 + t as f64, 2));
        if t == BARCHAN {
            let z = w[t] * amp * barchans(d, g, net, x, y, &slope);
            h += z;
            shape += z;
            continue;
        }
        if sp <= 0.02 || gentle <= 0.0 {
            continue;
        }
        let z = if t == STAR || t == DOME {
            round(d, t, x, y, sp)
        } else {
            oriented(d, t, x, y, sp)
        };
        let z = w[t] * amp * z * (0.35 + 0.65 * sp);
        h += z * gentle;
        shape += z;
    }
    // the sheets: smooth sand with no dune shape on it (m), as thick as the supply allows
    let supply = (sand * 1.6 * pat).clamp(0.0, 1.0) * (1.0 - rel.shadow);
    let sheet = supply * (rel.ramp * 14.0 + rel.fall * 8.0 + rel.fill + rel.ridge) * corridor;
    let h = h * on + sheet * on;
    let shape = shape * on;
    if h < 0.05 {
        return DAt {
            kind,
            wind,
            ..DAt::default()
        };
    }
    // the last of the sand tapers to nothing at the stream's bank, gently: the dunes have
    // already ended; drainage lines with no stream are left, dunes dam them (that is how pans
    // form between dunes)
    let keep = smoothc(0.0, 0.5, corridor);
    // bare sand or plants (Proposed): active dunes (mobility over about 0.55) are bare all
    // over; half-active ones bare on their upper parts, plants in the hollows between; fixed
    // ones (under about 0.25) held by plants all over. The line wavers at about 250 m.
    let crest = (shape / (0.8 * hmax * hk).max(1.0)).clamp(0.0, 1.0);
    let wav = 0.1 * (fbm(x / 0.25, y / 0.25, d.sd + 3572.0, 3) - 0.5);
    let bare = mob + 0.35 * (crest - 0.5) + wav > 0.4;
    DAt {
        add: h / 1000.0 * keep,
        dune: h * keep,
        raw: shape,
        kind,
        wind,
        bare,
    }
}

/// How the relief around a point steers the sand (F6): each part 0 to 1, `fill` in metres.
struct RelSand {
    echo: f64,
    ridge: f64,
    shadow: f64,
    ramp: f64,
    fall: f64,
    fill: f64,
}

fn relief_sand(d: &Dry, g: &Global, x: f64, y: f64, wind: f64, sl: f64) -> RelSand {
    let gk = g.m / 1000.0;
    // the 100 m ground with the lone tables and buttes standing on it (the obstacles a dune
    // field meets most)
    let e = |x: f64, y: f64| {
        let b = cubic(&g.e, g.n, x / gk - 0.5, y / gk - 0.5);
        let none = Mesa {
            e: b,
            k: 0.0,
            cliff: false,
            top: 0.0,
            table: false,
        };
        remnant(d, g, x, y, none).e
    };
    let base = cubic(&g.e, g.n, x / gk - 0.5, y / gk - 0.5);
    let (cw, sw) = (cos(wind), sin(wind));
    let e0 = e(x, y);
    // on a table's talus or top no dune stands (a sand ramp may still lean on the talus)
    let rock = smoothc(0.003, 0.012, e0 - base);
    let sl = sl.max(smoothc(0.0, 1.0, rock) * 0.5);
    // ahead (down the wind) and behind (up the wind)
    let ahead = |d: f64| e(x + cw * d, y + sw * d) - e0;
    let behind = |d: f64| e(x - cw * d, y - sw * d) - e0;
    // echo: a wall rising ahead within 400 m, tens of metres high, the ground here gentle;
    // right at its foot (the first 60 m) the wind's back eddy keeps a bare gap
    let wall = ahead(0.15).max(ahead(0.3)).max(ahead(0.45));
    let close = ahead(0.06) / 0.06;
    let gap = smoothc(0.25, 0.45, close);
    let echo = smoothc(0.03, 0.09, wall) * smoothc(0.12, 0.06, sl) * (1.0 - gap);
    // the echo dune itself: a ridge standing off the wall by about its height and a bit, as
    // tall as a third of the wall (up to 30 m), with a bare corridor between
    let mut ridge = 0.0;
    let mut corridor = 0.0;
    let mut prev = 0.0;
    for q in 1..=12 {
        let dq = 0.05 * q as f64;
        let aq = ahead(dq);
        if aq > 0.025 {
            // (where the rise crosses 25 m between the two samples, so the ridge is smooth)
            let dq = dq - 0.05 * ((aq - 0.025) / (aq - prev).max(1e-6)).clamp(0.0, 1.0);
            let wh = ahead(dq + 0.1).max(ahead(dq + 0.2)).max(ahead(dq));
            let off = 0.06 + 1.2 * wh;
            let z = (dq - off) / 0.05;
            ridge = (0.35 * wh * 1000.0).min(30.0) * (-z * z).exp() * smoothc(0.12, 0.06, sl);
            corridor = smoothc(off * 0.6, off * 0.3, dq);
            break;
        }
        prev = aq;
    }
    // the facing of the slope here against the wind: up the wind's way (windward) or down
    let up = (ahead(0.05) - behind(0.05)) / 0.1;
    let face = if sl > 1e-4 { up / sl } else { 0.0 };
    // ramps: windward slopes too steep for dunes (about 6 to 17 degrees), sand climbing them
    let ramp = smoothc(0.08, 0.13, sl) * smoothc(0.3, 0.2, sl) * smoothc(0.5, 0.85, face);
    // falling dunes: a lee slope just below a crest; the sand comes over the top
    let crest = smoothc(0.0, -0.02, behind(0.25).min(behind(0.5)) - behind(0.08));
    let fall =
        smoothc(0.1, 0.15, sl) * smoothc(0.35, 0.25, sl) * smoothc(-0.5, -0.85, face) * crest;
    // shadow: flat ground below and behind a high obstacle (up to about ten times its height)
    let tall = behind(0.2).max(behind(0.4)).max(behind(0.7));
    let shadow = 0.85 * smoothc(0.04, 0.12, tall) * smoothc(0.06, 0.03, sl) * (1.0 - echo);
    // hollows: lower than the ground around 500 m away, filled up to half their depth
    let mut ring = 0.0;
    for q in 0..8 {
        let a = q as f64 * std::f64::consts::FRAC_PI_4;
        ring += e(x + 0.5 * cos(a), y + 0.5 * sin(a));
    }
    let hollow = (ring / 8.0 - e0).max(0.0) * 1000.0;
    let fill = (0.5 * hollow).min(15.0) * smoothc(0.15, 0.08, sl);
    RelSand {
        echo,
        shadow: shadow.max(rock).max(corridor),
        ridge,
        ramp,
        fall,
        fill,
    }
}

/// A slip face at the point: the steep lee side of a crest (any steep side on linear and star
/// dunes; none on domes). `a`: the dry lands at the point (`at`).
pub fn slip(d: &Dry, g: &Global, net: &Network, x: f64, y: f64, rock: u8, a: &DAt) -> bool {
    if a.dune < 1.5 || a.kind == DOME {
        return false;
    }
    let e = 0.01;
    // read on the dune itself, before the water gaps: a gap's side is not a slip face
    let r = |x: f64, y: f64| at(d, g, net, x, y, rock).raw / 1000.0;
    let hx = (r(x + e, y) - r(x - e, y)) / (2.0 * e);
    let hy = (r(x, y + e) - r(x, y - e)) / (2.0 * e);
    let gm = hypot(hx, hy);
    if gm < SLIP[a.kind] {
        return false;
    }
    if a.kind == LINEAR || a.kind == STAR {
        return true;
    }
    let lee = -(hx * cos(a.wind) + hy * sin(a.wind)) / gm;
    lee > 0.3
}
