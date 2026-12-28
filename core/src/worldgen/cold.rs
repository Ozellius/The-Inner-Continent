//! Cold features (M1 step 2c-4a): glaciers in their troughs with their moraines, cirques with
//! and the permafrost lowland's thaw lakes, drained basins, pingos and ice-wedge polygons.
//!
//! Design (detail sheet table, high mountains v25 to v27, permafrost v47 to v49; Landmark
//! Reference "Glaciers and horns", "Ice cap", "Permafrost"): old glaciers carved the valleys into
//! U-shaped troughs; today's ice runs down the same valley tree, so tributaries join trunk
//! glaciers, and each glacier fills its trough with a smooth surface, slightly convex across,
//! tapering at the snout; icefalls where it pours over a step; firn on gentle ground above the
//! snow line, building a dome where it is broad; medial moraines below junctions, lateral
//! moraines just outside the melting tongue, sized by the rubble it carries and wider on the
//! outside of bends, a terminal arc beyond the snout, sometimes holding a meltwater lake, and
//! gravel outwash below. No stream is drawn on ice: the water appears at the snout.
//!
//! Ported from the Atlas (`eLxy`, `iceFlux`, `stampU`, today's glaciers, snouts and moraines,
//! biomes.html ~3240 to 3752), adapted to the continent: the ice fluxes run once per world on
//! the 100 m pass, their valleys are traced as smooth lines like the rivers, and each 20 m cell
//! reads the troughs and the ice from the line points around it, so tiles stay seamless.
//!
//! Water first: rivers never move. Troughs, cirque bowls and basins only cut the ground, never
//! below the valley floor; moraines, basin banks and pingos raise it, and every river channel is
//! cut after them (in `tile`), so no stream is blocked. A thaw lake is kept clear of
//! every stream and holds its water behind a bank at least half a metre above it; a meltwater
//! lake is crossed by its stream and stands at the level the stream leaves it.

use super::climate;
use super::global::{Global, cubic};
use super::js::{atan2, cos, hypot, sin, smoothc};
use super::landforms::stream_distance;
use super::near::{Near, Reaching};
use super::noise::{fbm, h2, rid};
use super::rivers::{self, Network, RPoint};
use super::world::priority_flood;

/// Basin kinds.
pub const THAW: u8 = 1;
pub const DRAINED: u8 = 2;
/// The ice margin's profile, km: thickness √(MARGIN_K × distance from the edge) (2 τ / ρ g with
/// τ = 100 kPa).
const MARGIN_K: f64 = 0.0227;

/// Medial moraine bands on big glaciers.
const MEDIALS: bool = false;

/// A meltwater lake behind a terminal moraine, crossed by the glacier's stream.
pub const PROGLACIAL: u8 = 3;

/// A point of an ice line, every 20 m: a valley that the ice of the last cold age or today's
/// ice runs down.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct IPoint {
    pub x: f64,
    pub y: f64,
    /// Valley floor (the filled 100 m surface, never rising downstream), km.
    pub z: f64,
    /// Ice flux of the last cold age and of today, km² of snowfield.
    pub fp: f64,
    pub ft: f64,
    /// Trough half-width (km) and strength (0 to 1).
    pub wt: f64,
    pub kt: f64,
    /// Today's tongue: half-width and thickness, km (thickness 0 where no tongue).
    pub wd: f64,
    pub th: f64,
    /// The snow line's lead at the floor, °C (below 0: the melting tongue).
    pub def: f64,
    /// Rubble the tongue carries (0 to 1) and the line's turn (signed, -1 to 1).
    pub load: f64,
    pub turn: f64,
    /// The glacier's turn over 400 m each way (signed, part of a right angle, -1.3 to 1.3): a big
    /// turn pushes up a big moraine outside.
    pub bend: f64,
    /// Outwash gravel half-width below a snout, km (0: none).
    pub ow: f64,
    /// The ice breaks into seracs here.
    pub serac: bool,
    /// The same, softened along the line over some 200 m, 0 to 1 (read from v8).
    pub serac_k: f32,
    /// Today's ice surface on the line, km (eased to the trunk's at a junction, never rising
    /// downstream), and the distance down the tongue to its snout, km.
    pub s: f64,
    pub de: f64,
    /// How open the ground beside the tongue is (0 walled in, 1 open on both sides): a snout
    /// spreads into a lobe only where it can.
    pub op: f64,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct ILine {
    pub pts: Vec<IPoint>,
}

/// A glacier's end: the terminal moraine arc around it.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Snout {
    pub x: f64,
    pub y: f64,
    /// Downstream direction (unit), arc radius km, moraine height km.
    pub dx: f64,
    pub dy: f64,
    pub r: f64,
    pub h: f64,
}

/// An arc the glacier left when it was longer: a low ridge across the valley, grown over, with a
/// gap where each stream runs out (user, 11 Dec).
#[derive(serde::Serialize, serde::Deserialize)]
pub struct OldArc {
    /// Centre of the arc, downstream direction (unit), radius km.
    pub x: f64,
    pub y: f64,
    pub dx: f64,
    pub dy: f64,
    pub r: f64,
    /// Ridge height and half-width, km; a number of its own for its noises.
    pub h: f64,
    pub w: f64,
    pub id: f64,
}

/// A cirque: an amphitheatre at the head of a mountain valley (see `cirques`).
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Cirque {
    pub x: f64,
    pub y: f64,
    /// Unit vector towards its open side.
    pub ox: f64,
    pub oy: f64,
    pub r: f64,
    /// Height of the floor at its middle and where it opens on the valley, km; a number of its
    /// own for its noises.
    pub fl: f64,
    pub lip: f64,
    pub id: f64,
    /// How steeply the floor falls to the mouth.
    pub fall: f64,
}

/// A thaw lake, drained basin or meltwater lake: an ellipse with a flat level.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Basin {
    pub kind: u8,
    pub x: f64,
    pub y: f64,
    /// Semi-axes km, angle of the long axis.
    pub a: f64,
    pub b: f64,
    pub ang: f64,
    /// Water level (or floor of a drained basin), km.
    pub level: f64,
    /// Pingo height km (0: none), drained basins only.
    pub pingo: f64,
    /// The shore's look, thaw lakes and drained basins only (review B3, Proposed): 0 plain,
    /// ORIENTED, LOBED or RAGGED.
    pub look: u8,
}

/// How high the ground stands over a cirque's floor on its closed sides, at least, km.
const CIRQUE_WALL: f64 = 0.28;
/// How high it stands on average round its head, at least, km: a real landmark.
const CIRQUE_HEAD: f64 = 0.42;
/// The least distance between two cirques, km.
const CIRQUE_APART: f64 = 6.0;

/// Thaw-lake looks: long ovals on one axis; round lakes with scalloped shores, often merged
/// in clusters; ragged rock-basin lakes with islands, on crystalline ground.
const ORIENTED: u8 = 1;
const LOBED: u8 = 2;
const RAGGED: u8 = 3;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Cold {
    pub lines: Vec<ILine>,
    pub snouts: Vec<Snout>,
    /// Old moraine arcs down the valley from today's glaciers.
    pub olds: Vec<OldArc>,
    /// Medial moraines: debris bands on the ice below glacier junctions.
    pub medials: Vec<Vec<[f64; 2]>>,
    pub cirques: Vec<Cirque>,
    pub basins: Vec<Basin>,
    /// 100 m fields: hollowness (km, the smoothed ground above the ground) and facing (north
    /// positive, -1 to 1, 0 on flat ground).
    hol: Vec<f32>,
    asp: Vec<f32>,
    /// 100 m field: the dome the firn builds on broad gentle ground (km).
    dome: Vec<f32>,
    /// 100 m grids for the valley styles: today's tongues (1 where one lies), the last cold
    /// age's trough floors (strength).
    ice_g: Vec<f32>,
    trough_g: Vec<f32>,
    /// 100 m field: distance to today's ice, km, for the cover (firn counted 150 m nearer).
    ice_d: Vec<f32>,
    /// 100 m field: the highest point of the nearest glacier, km (far above when none is near).
    ice_top: Vec<f32>,
    /// 100 m field, from v8: 1 on the lakes that stay under ice all year.
    iced: Vec<u8>,
    sd: f64,
    nt: usize,
    lindex: Vec<Vec<u32>>,
    mindex: Vec<Vec<u32>>,
    sindex: Vec<Vec<u32>>,
    oindex: Vec<Vec<u32>>,
    cindex: Vec<Vec<u32>>,
    bindex: Vec<Vec<u32>>,
    /// The stretches of glacier near each place, kept in memory only.
    #[serde(skip)]
    near: Near,
}

/// What the cold features give one cell.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CAt {
    /// The ground is raised to `lo` and cut to `hi`, km.
    pub lo: f64,
    pub hi: f64,
    /// 0 none, 1 glacier ice or firn, 2 icefall.
    pub ice: u8,
    /// Ice surface, km (on tongues; firn lies on the ground).
    pub surf: f64,
    /// On a moraine ridge (raised by more than 1.5 m); on a debris band on the ice.
    pub moraine: bool,
    /// How thick the rubble lies, 0 to 1: none beside the upper glacier, thin where the ice
    /// follows the slope, thick where it pushes the land (user, 11 Dec).
    pub rub: f64,
    /// How much the ice has pushed the ground up here, km.
    pub push: f64,
    pub debris: bool,
    /// On the outwash gravel below a snout.
    pub outwash: bool,
    /// In a thaw lake or meltwater lake: its level.
    pub pond: Option<f64>,
    /// On a drained basin floor; on ice-wedge polygon ground.
    pub drained: bool,
    pub polygons: bool,
    /// Where a cirque cuts the ground.
    pub cirque: bool,
}

// ---- tunable values (Proposed, Claude, 5 Dec; the Atlas values converted to km²) ----
/// One Atlas cell (20 m), km²: the Atlas counts ice flux in cells.
const C20: f64 = 0.0004;
/// Ice flux a valley needs to carry today's tongue (Atlas 50 cells), km².
const TMIN: f64 = 0.02;
/// Least flux a line starts from, km² (some 8 cells of snow): above it the firn alone, so the
/// ice is not a web of one-cell branches.
const LINE_MIN: f64 = 0.08;
/// Ice flux of the last cold age that carves a trough (Atlas 350 cells), km².
const PMIN: f64 = 0.14;
/// The last cold age's snow line, colder than today (Atlas `gCoolPast`), °C.
const PAST_COOL: f64 = 5.0;
/// Melt along 100 m of flow line per °C above the snow line: a + b × flux^0.4 (Atlas
/// 0.24 × (2 + I^0.4) per 20 m cell, five cells per 100 m), km².
const MELT_A: f64 = 0.00096;
const MELT_B: f64 = 0.011;
/// Widths from the ice flux (km²), km: half-width = k × flux^0.3, close to the Atlas for small
/// glaciers (its formula is made for one sheet) and to real ones for big ones (a glacier fed by
/// 80 km² is about 1.5 km wide); troughs are wider than today's ice, at most 1.2 km.
const WD_K: f64 = 0.2;
const WT_K: f64 = 0.32;
const WT_MAX: f64 = 1.2;
/// The snout: over its last stretch (km) the tongue thins and narrows to nothing.
const SNOUT_L: f64 = 0.6;
/// `run_max`: coefficient and cap, km.
const RUN_K: f64 = 1.2;
const RUN_MAX: f64 = 8.0;
/// How much wider the snout's lobe is than the tongue, at its very end.
const SNOUT_LOBE: f64 = 0.6;
/// How far down the valley the old moraine arcs reach, km.
const OLD_FAR: f64 = 7.0;
/// The convex front: the ice thins to nothing over its last stretch, km.
const FRONT_L: f64 = 0.2;
/// How far beside a tongue its moraines reach, km.
const NEAR_ICE: f64 = 0.42;
/// How much faster today's ice melts outside the last cold age's glaciers (world sheet `ice`),
/// °C: today's glaciers stay inside the old ones.
const OUTSIDE_OLD: f64 = 3.0;

/// How far a stretch of glacier from point `a` on is looked at, km from its line.
fn stretch_out(a: &IPoint) -> f64 {
    a.wt.max(reach(a) + NEAR_ICE).max(a.ow) + 0.02
}

/// A 100 m field at a point, cubic (equal to the cell's value at its centre, smooth between:
/// no straight edges along the grid where a threshold is read at 20 m).
fn field(g: &Global, v: &[f32], x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    cubic(v, g.n, x / gk - 0.5, y / gk - 0.5)
}

fn height(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    cubic(&g.e, g.n, x / gk - 0.5, y / gk - 0.5)
}

fn grad(g: &Global, x: f64, y: f64, h: f64) -> (f64, f64) {
    (
        (height(g, x + h, y) - height(g, x - h, y)) / (2.0 * h),
        (height(g, x, y + h) - height(g, x, y - h)) / (2.0 * h),
    )
}

fn cell_of(g: &Global, x: f64, y: f64) -> usize {
    let gk = g.m / 1000.0;
    let i = ((x / gk).max(0.0) as usize).min(g.n - 1);
    let j = ((y / gk).max(0.0) as usize).min(g.n - 1);
    j * g.n + i
}

fn water_near(g: &Global, x: f64, y: f64, r: f64) -> bool {
    let mut hit = false;
    for a in 0..8 {
        let t = a as f64 * std::f64::consts::FRAC_PI_4;
        for rr in [0.0, r * 0.5, r] {
            let k = cell_of(g, x + rr * cos(t), y + rr * sin(t));
            hit |= g.sea[k] != 0 || g.lake[k] != 0;
        }
    }
    hit
}

/// Sea within `r` km of a point (read on the 100 m grid, as `water_near`).
fn sea_near(g: &Global, x: f64, y: f64, r: f64) -> bool {
    (0..8).any(|a| {
        let t = a as f64 * std::f64::consts::FRAC_PI_4;
        [r * 0.5, r]
            .iter()
            .any(|rr| g.sea[cell_of(g, x + rr * cos(t), y + rr * sin(t))] != 0)
    })
}

/// How far a tongue point lies inside its glacier's rubble cover, 0 (clean) to 1 (D3 review,
/// 13 Dec, Proposed): a glacier carrying much rubble melts out of it near its end, longer the
/// more rubble it carries; the cover starts in scattered patches and closes towards the snout.
/// From v8 it thickens from the snow line down (it began on a straight cut across the ice where a
/// tongue shorter than its cover crossed that line, 27 Dec), and one length serves the whole glacier.
fn covered(p: &IPoint, sd: f64, v8: bool) -> f64 {
    if p.load <= 0.35 || p.def >= 0.0 {
        return 0.0;
    }
    if v8 {
        let long = 0.7 + 0.6 * fbm(p.x / 1.5, p.y / 1.5, sd + 3885.0, 2);
        let reach = (0.3 + 2.4 * (p.load - 0.35)) * long;
        let down =
            smoothc(-0.3, -4.0, p.def).max(smoothc(0.7, 0.15, p.de) * smoothc(0.0, -1.0, p.def));
        return smoothc(reach * 1.45, reach * 0.55, p.de) * down;
    }
    let reach = (0.3 + 2.4 * (p.load - 0.35)) * (0.7 + 0.6 * h2(p.x * 9.0, p.y * 9.0, sd + 2901.0));
    smoothc(reach * 1.45, reach * 0.55, p.de)
}

/// Cold lowland, 0 to 1 (prototype `pfLow`): cold country with little relief.
fn lowland(g: &Global, x: f64, y: f64) -> f64 {
    smoothc(-1.5, -5.0, field(g, &g.t, x, y)) * smoothc(0.6, 0.25, field(g, &g.relief, x, y))
}

/// Mean temperature at height e, °C.
fn temp(g: &Global, x: f64, y: f64, e: f64) -> f64 {
    field(g, &g.t, x, y) - 6.5 * (e - field(g, &g.t_at, x, y))
}

/// Moving average of a line's course over up to `r` points each side (ends stay put).
/// On flat stretches (filled basins, where the grid's flow runs in straight steps) the window
/// widens to 30 points.
fn relax(p: &mut [RPoint], r: usize) {
    let src: Vec<[f64; 2]> = p.iter().map(|q| [q.x, q.y]).collect();
    let n = src.len();
    for i in 1..n.saturating_sub(1) {
        let (i0, i1) = (i.saturating_sub(6), (i + 6).min(n - 1));
        let fall = (p[i0].z - p[i1].z).abs() / (0.02 * (i1 - i0) as f64);
        let r = r + (22.0 * smoothc(0.03, 0.005, fall)) as usize;
        let rr = r.min(i).min(n - 1 - i);
        let (mut sx, mut sy) = (0.0, 0.0);
        for q in &src[i - rr..=i + rr] {
            sx += q[0];
            sy += q[1];
        }
        let m = (2 * rr + 1) as f64;
        p[i].x = sx / m;
        p[i].y = sy / m;
    }
}

fn mark(index: &mut [Vec<u32>], nt: usize, q: u32, b: [f64; 4]) {
    let c = |v: f64| (v.max(0.0) as usize).min(nt - 1);
    for tj in c(b[1])..=c(b[3]) {
        for ti in c(b[0])..=c(b[2]) {
            let l = &mut index[tj * nt + ti];
            if l.last() != Some(&q) {
                l.push(q);
            }
        }
    }
}

/// Today's tongue at a flux (km²): half-width and thickness, km (Atlas: 4 + 2 I^0.4 px and
/// min(4 + 3.2 I^0.35, 120) m, I in cells).
/// How far a glacier runs below its snow line, km, from the most ice it carried (km² of
/// snowfield): its melting tongue covers roughly two thirds of its snowfield (an accumulation
/// share near 0.6), at its width; 0.2 km for a small glacier, 3 km for a 5 km² one, 8 at most.
fn run_max(peak: f64) -> f64 {
    (RUN_K * peak.max(0.0).powf(0.6)).clamp(0.15, RUN_MAX)
}

fn tongue(ft: f64) -> (f64, f64) {
    let i = ft / C20;
    let wd = WD_K * ft.max(1e-6).powf(0.3);
    let th = if ft >= TMIN {
        (4.0 + 3.2 * i.powf(0.35)).min(120.0) * smoothc(25.0, 140.0, i) / 1000.0
    } else {
        0.0
    };
    (wd, th)
}

/// How much a tongue's surface drops from its axis to its edge, part of its thickness.
fn convex(def: f64) -> f64 {
    0.1 + 0.45 * smoothc(0.0, -1.0, def)
}

/// How far from its line a tongue's ice may reach, km: the whole trough where the old ice
/// carved one (the ice fills it to its surface, its edge where the walls rise above it),
/// otherwise its own half-width.
fn reach(p: &IPoint) -> f64 {
    let r = if p.kt > 0.3 {
        (0.75 * p.wt).clamp(p.wd, 1.6 * p.wd)
    } else {
        p.wd
    };
    // the snout: in a valley it narrows a little to a rounded end; it spreads into a lobe only
    // where the ground opens beside it (a piedmont, a broad valley floor)
    // (over a longer stretch the wider it is)
    let end = smoothc(SNOUT_L.max(2.0 * p.wd), 0.0, p.de);
    let thin = 0.3 + 0.25 * smoothc(0.3, 0.7, p.wd);
    let op = smoothc(0.4, 0.9, p.op);
    r * (1.0 + end * (SNOUT_LOBE * op - thin * (1.0 - op)))
}

impl Cold {
    pub fn none(nt: usize) -> Cold {
        Cold {
            lines: Vec::new(),
            snouts: Vec::new(),
            olds: Vec::new(),
            medials: Vec::new(),
            cirques: Vec::new(),
            basins: Vec::new(),
            hol: Vec::new(),
            asp: Vec::new(),
            dome: Vec::new(),
            ice_g: Vec::new(),
            trough_g: Vec::new(),
            ice_d: Vec::new(),
            ice_top: Vec::new(),
            iced: Vec::new(),
            sd: 0.0,
            nt,
            lindex: vec![Vec::new(); nt * nt],
            mindex: vec![Vec::new(); nt * nt],
            sindex: vec![Vec::new(); nt * nt],
            oindex: vec![Vec::new(); nt * nt],
            cindex: vec![Vec::new(); nt * nt],
            bindex: vec![Vec::new(); nt * nt],
            near: Near::default(),
        }
    }

    fn tile(&self, x: f64, y: f64) -> usize {
        let ti = (x.max(0.0) as usize).min(self.nt - 1);
        let tj = (y.max(0.0) as usize).min(self.nt - 1);
        tj * self.nt + ti
    }

    /// The stretches of glacier of a tile, each with the box it reaches (`Near::at`).
    fn stretches(&self, t: usize) -> Vec<Reaching> {
        let mut all = Vec::new();
        for &li in &self.lindex[t] {
            for (s, ab) in self.lines[li as usize].pts.windows(2).enumerate() {
                let (a, b) = (&ab[0], &ab[1]);
                let ext = stretch_out(a);
                let from = [a.x.min(b.x) - ext, a.y.min(b.y) - ext];
                let to = [a.x.max(b.x) + ext, a.y.max(b.y) + ext];
                all.push(([from[0], from[1], to[0], to[1]], [li, s as u32]));
            }
        }
        all
    }

    /// The snow line's lead at a point: positive where snow outlasts the summer (°C).
    fn deficit(&self, g: &Global, x: f64, y: f64, e: f64) -> f64 {
        if self.hol.is_empty() {
            return -99.0;
        }
        let p = field(g, &g.p_snow, x, y);
        // prototype eLxy: far colder on cold lowlands (no glaciers on continental plains),
        // warmer on shaded slopes, a broad regional swing; by the yearly rain and snow (user,
        // 11 Dec, after real glaciers): mild under heavy snow, very cold in dry lands
        let line = climate::snow_line(p) - 14.0 * lowland(g, x, y)
            + climate::SHADE * field(g, &self.asp, x, y)
            + 2.0 * climate::SWING * (fbm(x / 2.1, y / 2.1, self.sd + 3309.0, 2) - 0.5);
        // (together the shade, the hollows and the swing lower the snow line by 500 m at most,
        // as on real mountains; they reached 750 m and left glaciers among the woods: user,
        // 17 Dec, "a bit low")
        // hollows hold more snow
        let hol = (field(g, &self.hol, x, y) / 0.03).clamp(-0.6, 1.0);
        line + climate::HOLLOW * hol - temp(g, x, y, e)
    }

    /// Length of today's glacier tongues, km.
    pub fn tongue_km(&self) -> f64 {
        self.lines
            .iter()
            .map(|l| l.pts.iter().filter(|p| p.th > 0.0).count() as f64 * 0.02)
            .sum()
    }

    /// Length of the troughs carved by the last cold age, km.
    pub fn trough_km(&self) -> f64 {
        self.lines
            .iter()
            .map(|l| l.pts.iter().filter(|p| p.kt > 0.5).count() as f64 * 0.02)
            .sum()
    }

    /// Snouts, cirques, thaw lakes, drained basins, pingos, meltwater lakes, medial
    /// moraines.
    pub fn counts(&self) -> [usize; 7] {
        let n = |k: u8| self.basins.iter().filter(|b| b.kind == k).count();
        let pingos = self.basins.iter().filter(|b| b.pingo > 0.0).count();
        [
            self.snouts.len(),
            self.cirques.len(),
            n(THAW),
            n(DRAINED),
            pingos,
            n(PROGLACIAL),
            self.medials.len(),
        ]
    }

    /// Today's ice and the last cold age's trough at the river point nearest (x, y): (tongue
    /// there, trough strength). For the valley styles: no gorge or floodplain under a glacier.
    pub fn ice_at(&self, g: &Global, x: f64, y: f64) -> (bool, f64) {
        if self.ice_g.is_empty() {
            return (false, 0.0);
        }
        let k = cell_of(g, x, y);
        (self.ice_g[k] > 0.0, f64::from(self.trough_g[k]))
    }
}

impl Cold {
    /// How far ground at height e stands above the top of the nearest glacier, km (far below 0
    /// where there is none).
    pub fn above_ice(&self, g: &Global, x: f64, y: f64, e: f64) -> f64 {
        if self.ice_top.is_empty() {
            return -9.0;
        }
        let gk = g.m / 1000.0;
        e - super::cover::lin(&self.ice_top, g.n, x / gk - 0.5, y / gk - 0.5)
    }

    /// Distance from (x, y) to today's ice, km (9 in a world without cold features).
    pub fn ice_dist(&self, g: &Global, x: f64, y: f64) -> f64 {
        if self.ice_d.is_empty() {
            return 9.0;
        }
        let gk = g.m / 1000.0;
        cubic(&self.ice_d, g.n, x / gk - 0.5, y / gk - 0.5).max(0.0)
    }
}

/// The ice cap's dome at a point, km (on all ice, tongues and firn alike).
fn dome_at(c: &Cold, g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    cubic(&c.dome, g.n, x / gk - 0.5, y / gk - 0.5).max(0.0)
}

/// Tundra relief (review D7, user 13 Dec with seven tundra maps; values Proposed), km added
/// to the eroded ground of permafrost country, and whether its contours are drawn every 5 m.
/// On gentle frozen slopes: dense branching gullies cut a few metres deep, so the contours
/// run crenulated, with 5 m contours on the gentlest ground. On ice-scoured crystalline
/// ground: low streamlined ridges all one way, 0.6 to 1.5 km long and up to about 14 m high.
/// Never under or beside the ice, nor on slopes steeper than about 8 %. Lakes keep their own
/// levels (set after). Third: a mark on the ground, `BLOWOUT`, `SNOWBED` or 0.
pub fn tundra(c: &Cold, g: &Global, x: f64, y: f64) -> (f64, bool, u8) {
    if c.hol.is_empty() {
        return (0.0, false, 0);
    }
    let tm = temp(g, x, y, height(g, x, y));
    let pf = smoothc(-1.5, -5.0, tm) * smoothc(0.6, 0.25, field(g, &g.relief, x, y));
    if pf <= 0.0 {
        return (0.0, false, 0);
    }
    // (gentle ground only: on steep slopes the gullies would only crowd the contours)
    let (ex, ey) = grad(g, x, y, 0.1);
    let k = pf * smoothc(0.1, 0.5, c.ice_dist(g, x, y)) * smoothc(0.08, 0.04, hypot(ex, ey));
    if k <= 0.0 {
        return (0.0, false, 0);
    }
    let sd = c.sd;
    // scoured where the rock is crystalline, read over about 1.5 km (as the ragged lakes)
    let gk = g.m / 1000.0;
    let crys = (0..9)
        .filter(|&s| {
            let (u, v) = (
                x + 0.75 * ((s % 3) as f64 - 1.0),
                y + 0.75 * ((s / 3) as f64 - 1.0),
            );
            let (ci, cj) = (
                ((u / gk).max(0.0) as usize).min(g.n - 1),
                ((v / gk).max(0.0) as usize).min(g.n - 1),
            );
            g.lith[cj * g.n + ci] == super::v2::CRYSTALLINE
        })
        .count() as f64
        / 9.0;
    let sc = smoothc(0.35, 0.75, crys);
    // dense branching gullies cut into the gentle slopes (thaw erosion of frozen silt and
    // sand): narrow V-notches, 4 to 9 m deep, at three spacings (about 600, 250 and 100 m)
    // that join one another; on the flat itself there is nothing to cut (user maps 13 Dec)
    let sl = hypot(ex, ey);
    let wx = x + 0.12 * (fbm(x / 0.5, y / 0.5, sd + 2926.0, 2) - 0.5);
    let wy = y + 0.12 * (fbm(x / 0.5, y / 0.5, sd + 2927.0, 2) - 0.5);
    let line = |q: f64, s: f64, w: f64| {
        let r = if g.version >= 8 {
            // (winding, never along the noise's square grid)
            super::noise::rid_free(wx / q, wy / q, sd + s, 1)
        } else {
            1.0 - (2.0 * super::noise::vn(wx / q, wy / q, sd + s) - 1.0).abs()
        };
        smoothc(1.0 - w, 1.0, r)
    };
    let (g1, g2, g3) = (
        line(0.6, 2921.0, 0.1),
        line(0.25, 2922.0, 0.12),
        line(0.1, 2928.0, 0.14),
    );
    let gul = g1.max(0.75 * g2).max(0.45 * g3);
    let gullies = -0.008
        * gul
        * smoothc(0.004, 0.02, sl)
        * (0.6 + 0.8 * fbm(x / 2.0, y / 2.0, sd + 2929.0, 2));
    // streamlined ridges along the old ice's flow
    let ang = h2(3.0, 5.0, sd + 2923.0) * std::f64::consts::PI
        + 0.35 * (fbm(x / 12.0, y / 12.0, sd + 2924.0, 2) - 0.5);
    let (u, w) = (x * cos(ang) + y * sin(ang), -x * sin(ang) + y * cos(ang));
    let n = fbm(u / 0.9, w / 0.16, sd + 2925.0, 3);
    let ridges = 0.014 * smoothc(0.5, 0.78, n);
    // marks (user maps 13 Dec, Proposed): late snow lying on in short pieces of the narrow
    // gullies where the summers are cold, longest on north-facing ground; pale sand blowouts on the shoulders
    // by the gully heads, in some regions of soft ground only
    let north = field(g, &c.asp, x, y);
    let mark = if k > 0.3
        && sc < 0.5
        && g2.max(g3) > 0.8
        && sl > 0.008
        && tm + 2.0 * north < -4.0
        && fbm(x / 0.15, y / 0.15, sd + 2934.0, 2) > 0.56
    {
        SNOWBED
    } else if k > 0.4
        && sc < 0.5
        && (0.08..0.5).contains(&gul)
        && sl > 0.004
        && fbm(x / 8.0, y / 8.0, sd + 2933.0, 2) > 0.52
        && fbm(x / 0.35, y / 0.35, sd + 2932.0, 3) > 0.64
    {
        BLOWOUT
    } else {
        0
    };
    (
        k * ((1.0 - sc) * gullies + sc * ridges),
        k > 0.5 && sc < 0.5 && hypot(ex, ey) < 0.03,
        mark,
    )
}

/// Tundra marks (`tundra`): a sand blowout; late snow in a gully.
pub const BLOWOUT: u8 = 1;
pub const SNOWBED: u8 = 2;

/// A lake under firn: the snow outlasts the summer at its level (the ice lies flat at the
/// basin's rim).
/// From v8 a lake is open or frozen as a whole (`k`: a 100 m cell of it): read point by point
/// the ice lay in blocks of 100 m on open water (27 Dec).
pub fn frozen(c: &Cold, g: &Global, k: usize, x: f64, y: f64, level: f64) -> bool {
    if c.hol.is_empty() {
        return false;
    }
    if g.version >= 8 && g.lake[k] != 0 {
        return c.iced[k] != 0;
    }
    // a tongue reaching a lake ends in it (a calving front, the meltwater lake open beyond);
    // only where the snow outlasts the summer at its level does the ice cover it
    c.deficit(g, x, y, level) > 0.0
}

/// The lakes under ice all year (1 on their 100 m cells): those where the snow outlasts the
/// summer over the lake as a whole, at its level.
fn iced_lakes(c: &Cold, g: &Global) -> Vec<u8> {
    let (n, gk) = (g.n, g.m / 1000.0);
    let mut iced = vec![0u8; n * n];
    let mut seen = vec![false; n * n];
    for start in 0..n * n {
        if g.lake[start] == 0 || seen[start] {
            continue;
        }
        let mut cells = vec![start];
        seen[start] = true;
        let (mut at, mut sum) = (0, 0.0);
        while at < cells.len() {
            let k = cells[at];
            at += 1;
            let (i, j) = (k % n, k / n);
            let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
            sum += c.deficit(g, x, y, f64::from(g.lake_level[k]));
            let around = [
                (i > 0).then(|| k - 1),
                (i + 1 < n).then(|| k + 1),
                (j > 0).then(|| k - n),
                (j + 1 < n).then(|| k + n),
            ];
            for k2 in around.into_iter().flatten() {
                if g.lake[k2] != 0 && !seen[k2] {
                    seen[k2] = true;
                    cells.push(k2);
                }
            }
        }
        if sum / cells.len() as f64 > 0.0 {
            for k in cells {
                iced[k] = 1;
            }
        }
    }
    iced
}

/// Builds the cold features of a world.
pub fn build(g: &Global, net: &Network, sd: f64) -> Cold {
    let n = g.n;
    let nn = n * n;
    let gk = g.m / 1000.0;
    let size = n as f64 * gk;
    let nt = size.ceil() as usize;
    let mut c = Cold::none(nt);
    c.sd = sd;
    let xy = |k: usize| (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
    // ---- 100 m fields: hollowness and facing ----
    let box_blur = |v: &[f64], r: usize| -> Vec<f64> {
        let mut a = vec![0f64; nn];
        for j in 0..n {
            for i in 0..n {
                let (mut s, mut w) = (0.0, 0.0);
                for b in j.saturating_sub(r)..=(j + r).min(n - 1) {
                    for q in i.saturating_sub(r)..=(i + r).min(n - 1) {
                        s += v[b * n + q];
                        w += 1.0;
                    }
                }
                a[j * n + i] = s / w;
            }
        }
        a
    };
    let e64: Vec<f64> = g.e.iter().map(|&v| f64::from(v)).collect();
    let bl = box_blur(&box_blur(&e64, 2), 2);
    c.hol = (0..nn).map(|k| (bl[k] - e64[k]) as f32).collect();
    let mut steep = vec![0f64; nn];
    c.asp = (0..nn)
        .map(|k| {
            let (x, y) = xy(k);
            let (ex, ey) = grad(g, x, y, 0.1);
            let s = hypot(ex, ey);
            steep[k] = s;
            if s < 1e-9 {
                0.0
            } else {
                (ey / s * smoothc(0.06, 0.3, s)) as f32
            }
        })
        .collect();
    let def: Vec<f64> = (0..nn)
        .map(|k| {
            let (x, y) = xy(k);
            c.deficit(g, x, y, e64[k])
        })
        .collect();
    c.iced = iced_lakes(&c, g);

    // ---- the ice fluxes down the drainage, from the highest cell (Atlas `iceFlux`) ----
    // today's, and the last cold age's with a colder snow line; also the highest source each
    // glacier comes from and the largest flux upstream
    let mut order: Vec<usize> = (0..nn).filter(|&k| g.sea[k] == 0).collect();
    order.sort_by(|&a, &b| g.e[b].total_cmp(&g.e[a]).then(a.cmp(&b)));
    let cell_a = gk * gk;
    let route = |cool: f64, outside: f64, pass: &[f64]| {
        let mut f = vec![0f64; nn];
        let mut top = vec![f64::MIN; nn];
        let mut peak = vec![0f64; nn];
        // distance run below the snow line along the biggest feeder, km, and that feeder's flux
        let mut run = vec![0f64; nn];
        let mut best = vec![0f64; nn];
        let mut stop = vec![0f64; nn];
        for &k in &order {
            let d = def[k] + cool - outside * (1.0 - smoothc(0.15, 0.5, f64::from(g.ice[k])));
            if d > 0.0 {
                run[k] = 0.0;
                f[k] +=
                    cell_a * (d / 2.0).min(1.0) * (1.0 + 0.5 * smoothc(0.0, 0.5, 0.6 - steep[k]));
                top[k] = top[k].max(e64[k]);
            } else {
                f[k] += d * (MELT_A + MELT_B * f[k].max(0.0).powf(0.4)) * (gk / 0.1);
            }
            f[k] = f[k].max(0.0);
            peak[k] = peak[k].max(f[k]);
            // a glacier ends a little below its snow line, further the more ice it carries (one
            // that joins another just below runs on to `pass` km of its end)
            if !pass.is_empty() && pass[k] > 0.0 {
                run[k] = run[k].min(run_max(peak[k]) - pass[k]);
                f[k] = f[k].max(0.15 * peak[k]);
            }
            // (or where the last of a fair glacier melts)
            if run[k] > run_max(peak[k]) || f[k] <= 0.0 && peak[k] > 0.5 {
                stop[k] = run_max(peak[k]);
                f[k] = 0.0;
            }
            let dn = g.down[k];
            if dn >= 0 && g.lake[k] == 0 && f[k] > 0.0 {
                let dn = dn as usize;
                if f[k] > best[dn] {
                    best[dn] = f[k];
                    let (a, b) = (xy(k), xy(dn));
                    run[dn] = run[k] + hypot(b.0 - a.0, b.1 - a.1);
                }
                f[dn] += f[k];
                top[dn] = top[dn].max(top[k]);
                peak[dn] = peak[dn].max(peak[k]);
            }
        }
        (f, top, peak, stop)
    };
    // a glacier that would stop just above another lying in its valley runs on into it (user,
    // 11 Dec: no cliff of ice above the glacier below), by up to 2.5 km
    let (f0, _, _, stop) = route(0.0, OUTSIDE_OLD, &[]);
    let mut pass = vec![0f64; nn];
    for (k, &long) in stop.iter().enumerate() {
        if long <= 0.0 {
            continue;
        }
        let (mut q, mut gone, mut way) = (k, 0.0, vec![k]);
        while gone < (0.6 * long).min(2.5) && g.down[q] >= 0 && g.lake[q] == 0 {
            let d = g.down[q] as usize;
            let (a, b) = (xy(q), xy(d));
            gone += hypot(b.0 - a.0, b.1 - a.1);
            way.push(d);
            q = d;
            if f0[q] >= TMIN {
                // (and ends a little below the junction)
                for &w in &way {
                    pass[w] = 0.08 * long;
                }
                break;
            }
        }
    }
    let (ft, top, peak, _) = route(0.0, OUTSIDE_OLD, &pass);
    let (fp, _, _, _) = route(PAST_COOL, 0.0, &[]);

    // ---- the ice lines: every valley either ice ran down, traced like the rivers ----
    let fz = priority_flood(&g.e, &g.sea, n);
    let on = |k: usize| g.sea[k] == 0 && g.lake[k] == 0 && fp[k].max(ft[k]) >= LINE_MIN;
    let mut up_n = vec![0u8; nn];
    for (k, &d) in g.down.iter().enumerate() {
        if on(k) && d >= 0 {
            up_n[d as usize] = up_n[d as usize].saturating_add(1);
        }
    }
    let point = |k: usize, z: f64| {
        let (x, y) = xy(k);
        RPoint {
            x,
            y,
            z,
            w: fp[k],
            f: ft[k],
        }
    };
    let mut raw: Vec<Vec<RPoint>> = Vec::new();
    for start in 0..nn {
        if !on(start) || up_n[start] == 1 {
            continue;
        }
        let mut pts = vec![point(start, f64::from(fz[start]))];
        let mut cur = start;
        loop {
            let d = g.down[cur];
            if d < 0 || g.sea[d as usize] != 0 {
                break;
            }
            let d = d as usize;
            let z = f64::from(fz[d]).min(pts[pts.len() - 1].z);
            pts.push(point(d, z));
            if !on(d) || up_n[d] != 1 {
                break;
            }
            cur = d;
        }
        if pts.len() < 2 {
            continue;
        }
        let mut pts = rivers::resample(&rivers::smooth(&rivers::smooth(&pts)), 0.02);
        rivers::ease(&mut pts, 6);
        // ice does not turn at the 100 m grid's right angles: a wider bend than a stream's
        relax(&mut pts, 8);
        relax(&mut pts, 8);
        raw.push(pts);
    }
    for r in &raw {
        let mut pts: Vec<IPoint> = r
            .iter()
            .map(|q| {
                let k = cell_of(g, q.x, q.y);
                let (fp, ft) = (q.w, q.f);
                // as wide as its biggest flux upstream (the tongue keeps its width as it melts,
                // the valley holds it), as thick as today's flux
                let (_, th) = tongue(ft);
                let (wd, _) = tongue(ft.max(0.85 * peak[k]));
                let d = c.deficit(g, q.x, q.y, q.z);
                let drop = if top[k] > f64::MIN {
                    (top[k] - q.z).max(0.0)
                } else {
                    0.0
                };
                let load = (smoothc(60.0, 1500.0, (ft / C20).max(60.0))
                    * smoothc(40.0, 700.0, drop * 1000.0))
                .sqrt()
                    * smoothc(1.2, -0.8, d);
                IPoint {
                    x: q.x,
                    y: q.y,
                    z: q.z,
                    fp,
                    ft,
                    wt: (WT_K * fp.max(1e-6).powf(0.3)).min(WT_MAX),
                    kt: smoothc(0.6 * PMIN, PMIN, fp)
                        * smoothc(0.08, 0.35, field(g, &g.ice, q.x, q.y)),
                    wd,
                    th,
                    def: d,
                    load,
                    de: 9.0,
                    ..IPoint::default()
                }
            })
            .collect();
        let m = pts.len();
        // the ice stays inside its valley: no thicker than 70% of the valley's depth near the
        // trough's rim (on open ground the tongue is a thin sheet)
        for i in 0..m {
            if pts[i].th <= 0.0 {
                continue;
            }
            let (a, b) = (pts[i.saturating_sub(2)], pts[(i + 2).min(m - 1)]);
            let (tx, ty) = (b.x - a.x, b.y - a.y);
            let tl = hypot(tx, ty).max(1e-9);
            let (nx, ny) = (-ty / tl, tx / tl);
            let p = pts[i];
            let r = reach(&p);
            let side = |s: f64| height(g, p.x + nx * s * 0.9 * r, p.y + ny * s * 0.9 * r);
            let room = side(1.0).min(side(-1.0)) - p.z;
            // (a big glacier stays whole over the lip of a hanging valley: an icefall, not a gap
            // of bare rock)
            let least = 0.004f64.max(0.35 * p.th * smoothc(0.5, 3.0, p.ft));
            pts[i].th = p.th.min((0.7 * room).max(least));
        }
        // (and its thickness changes smoothly down the valley)
        let th: Vec<f64> = pts.iter().map(|p| p.th).collect();
        for i in 0..m {
            let r = 8.min(i).min(m - 1 - i);
            if th[i - r..=i + r].iter().all(|&v| v > 0.0) {
                pts[i].th = th[i - r..=i + r].iter().sum::<f64>() / (2 * r + 1) as f64;
            }
        }
        // the turn over 100 m each way (outside of a bend: more rubble)
        for i in 0..m {
            let (a, b) = (i.saturating_sub(5), (i + 5).min(m - 1));
            if a == i || b == i {
                continue;
            }
            let (ax, ay) = (pts[i].x - pts[a].x, pts[i].y - pts[a].y);
            let (bx, by) = (pts[b].x - pts[i].x, pts[b].y - pts[i].y);
            let (la, lb) = (hypot(ax, ay).max(1e-9), hypot(bx, by).max(1e-9));
            pts[i].turn = (ax * by - ay * bx) / (la * lb);
        }
        // icefalls: a big tongue pouring over a steep step with flatter ice below it
        let slope_at = |p: &[IPoint], i: usize| {
            let (a, b) = (i.saturating_sub(3), (i + 3).min(p.len() - 1));
            (p[a].z - p[b].z) / (0.02 * (b - a).max(1) as f64)
        };
        let ser: Vec<bool> = (0..m)
            .map(|i| {
                pts[i].ft >= 0.036
                    && slope_at(&pts, i) > 0.4
                    && (i + 1..(i + 15).min(m))
                        .any(|j| pts[j].ft >= 0.036 && slope_at(&pts, j) < 0.2)
            })
            .collect();
        for (p, s) in pts.iter_mut().zip(ser) {
            p.serac = s;
        }
        for i in 0..m {
            let (a, b) = (i.saturating_sub(5), (i + 5).min(m - 1));
            let on = pts[a..=b].iter().filter(|p| p.serac).count();
            pts[i].serac_k = on as f32 / (b - a + 1) as f32;
        }
        c.lines.push(ILine { pts });
    }
    // the line tree: which line starts where another ends
    let key = |p: &IPoint| ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64);
    let mut starts = std::collections::HashMap::new();
    let mut ends: std::collections::HashMap<(i64, i64), Vec<usize>> =
        std::collections::HashMap::new();
    for (li, l) in c.lines.iter().enumerate() {
        starts.insert(key(&l.pts[0]), li);
        ends.entry(key(&l.pts[l.pts.len() - 1]))
            .or_default()
            .push(li);
    }
    let next = |lines: &[ILine], li: usize, i: usize| -> Option<(usize, usize)> {
        let l = &lines[li].pts;
        if i + 1 < l.len() {
            return Some((li, i + 1));
        }
        starts
            .get(&key(&l[l.len() - 1]))
            .map(|&d| (d, 1.min(lines[d].pts.len() - 1)))
    };

    // ---- the tongues behave like rivers: downstream lines first (lowest end), each knows the
    // distance down to its snout and its surface; the snout thins to nothing over its last
    // stretch; a tributary's surface eases to the trunk's over its last 400 m, and no surface
    // rises downstream ----
    {
        let mut ord: Vec<usize> = (0..c.lines.len()).collect();
        ord.sort_by(|&a, &b| {
            let (la, lb) = (&c.lines[a].pts, &c.lines[b].pts);
            la[la.len() - 1]
                .z
                .total_cmp(&lb[lb.len() - 1].z)
                .then(a.cmp(&b))
        });
        for &li in &ord {
            let down = {
                let l = &c.lines[li].pts;
                starts
                    .get(&key(&l[l.len() - 1]))
                    .map(|&d| c.lines[d].pts[0])
            };
            let l = &mut c.lines[li].pts;
            let m = l.len();
            // distance to the snout
            let mut de = match down {
                Some(d) if d.th > 0.0 => d.de,
                _ => 0.0,
            };
            for i in (0..m).rev() {
                if l[i].th <= 0.0 {
                    de = 0.0;
                    continue;
                }
                if i + 1 < m && l[i + 1].th > 0.0 {
                    de += hypot(l[i + 1].x - l[i].x, l[i + 1].y - l[i].y);
                }
                l[i].de = de;
                l[i].th *= smoothc(0.0, FRONT_L.max(1.6 * l[i].wd), de)
                    .powf(0.5)
                    .max(0.15);
                l[i].s = l[i].z + l[i].th;
            }
            // ease into the trunk at a junction
            if let Some(d) = down.filter(|d| d.th > 0.0 && l[m - 1].th > 0.0) {
                let off = d.s - l[m - 1].s;
                let mut run = 0.0;
                for i in (0..m).rev() {
                    if i + 1 < m {
                        run += hypot(l[i + 1].x - l[i].x, l[i + 1].y - l[i].y);
                    }
                    if run > 0.4 || l[i].th <= 0.0 {
                        break;
                    }
                    let w = smoothc(0.4, 0.0, run);
                    l[i].s += off * w;
                }
            }
            // never rising downstream
            for i in (0..m.saturating_sub(1)).rev() {
                if l[i].th > 0.0 && l[i + 1].th > 0.0 && l[i].s < l[i + 1].s {
                    l[i].s = l[i + 1].s;
                }
            }
        }
    }

    // ---- big turns, read 400 m up and down the glacier, across junctions (up the biggest
    // feeder) ----
    {
        let up = |lines: &[ILine], li: usize, i: usize| -> Option<(usize, usize)> {
            if i > 0 {
                return Some((li, i - 1));
            }
            ends.get(&key(&lines[li].pts[0]))?
                .iter()
                .map(|&l| (l, lines[l].pts.len().saturating_sub(2)))
                .max_by(|a, b| {
                    lines[a.0].pts[a.1]
                        .ft
                        .total_cmp(&lines[b.0].pts[b.1].ft)
                        .then(b.0.cmp(&a.0))
                })
        };
        let mut bends: Vec<Vec<f64>> = Vec::new();
        for li in 0..c.lines.len() {
            let mut v = vec![0.0; c.lines[li].pts.len()];
            for (i, v) in v.iter_mut().enumerate() {
                let p = c.lines[li].pts[i];
                if p.th <= 0.0 {
                    continue;
                }
                let (mut a, mut b) = ((li, i), (li, i));
                for _ in 0..20 {
                    if let Some(q) =
                        up(&c.lines, a.0, a.1).filter(|q| c.lines[q.0].pts[q.1].th > 0.0)
                    {
                        a = q;
                    }
                    // (a side glacier's turn into the trunk at its end does not count)
                    if let Some(q) = next(&c.lines, b.0, b.1)
                        .filter(|q| q.0 == b.0 || up(&c.lines, q.0, 0).is_some_and(|u| u.0 == b.0))
                    {
                        b = q;
                    }
                }
                let (a, b) = (c.lines[a.0].pts[a.1], c.lines[b.0].pts[b.1]);
                let (ux, uy, wx, wy) = (p.x - a.x, p.y - a.y, b.x - p.x, b.y - p.y);
                if hypot(ux, uy) > 0.2 && hypot(wx, wy) > 0.2 {
                    *v = (atan2(ux * wy - uy * wx, ux * wx + uy * wy)
                        / std::f64::consts::FRAC_PI_2)
                        .clamp(-1.3, 1.3);
                }
            }
            // (changing smoothly along the glacier)
            let n = v.len();
            bends.push(
                (0..n)
                    .map(|i| {
                        let (a, b) = (i.saturating_sub(6), (i + 6).min(n - 1));
                        v[a..=b].iter().sum::<f64>() / (b - a + 1) as f64
                    })
                    .collect(),
            );
        }
        for (l, v) in c.lines.iter_mut().zip(bends) {
            for (p, b) in l.pts.iter_mut().zip(v) {
                p.bend = b;
            }
            // (so does its rubble: where a line joins another its first points know no head wall,
            // which would leave a gap across the moraine)
            let n = l.pts.len();
            let over =
                |v: &[f64], i: usize, r: usize| (i.saturating_sub(r), (i + r + 1).min(v.len()));
            let raw: Vec<f64> = l.pts.iter().map(|p| p.load).collect();
            let full: Vec<f64> = (0..n)
                .map(|i| {
                    let (a, b) = over(&raw, i, 4);
                    raw[a..b].iter().copied().fold(0.0, f64::max)
                })
                .collect();
            for (i, p) in l.pts.iter_mut().enumerate() {
                let (a, b) = over(&full, i, 4);
                p.load = full[a..b].iter().sum::<f64>() / (b - a) as f64;
            }
        }
    }

    // ---- openness beside the tongue: ground below its surface at 1.4 and 2.2 half-widths
    // out, both sides ----
    for l in c.lines.iter_mut() {
        let m = l.pts.len();
        for i in 0..m {
            let p = l.pts[i];
            if p.th <= 0.0 {
                continue;
            }
            let (a, b) = (l.pts[i.saturating_sub(3)], l.pts[(i + 3).min(m - 1)]);
            let (tx, ty) = (b.x - a.x, b.y - a.y);
            let tl = hypot(tx, ty).max(1e-9);
            let (nx, ny) = (-ty / tl, tx / tl);
            let mut open = 0.0;
            for k in [1.4, 2.2, -1.4, -2.2] {
                let h = height(g, p.x + nx * k * p.wd, p.y + ny * k * p.wd);
                open += 0.25 * smoothc(0.01, -0.01, h - p.s);
            }
            l.pts[i].op = open;
        }
    }

    // ---- snouts: a terminal moraine arc beyond the ice, sometimes a meltwater lake behind
    // it; gravel outwash below ----
    let mut cand: Vec<(f64, usize, usize)> = Vec::new();
    for (li, l) in c.lines.iter().enumerate() {
        let p = &l.pts;
        for i in 0..p.len() {
            if p[i].th <= 0.0 || p[i].def >= 0.0 {
                continue;
            }
            let ends_here = match next(&c.lines, li, i) {
                Some((lj, j)) => c.lines[lj].pts[j].th <= 0.0,
                None => true,
            };
            let pk = peak[cell_of(g, p[i].x, p[i].y)];
            if ends_here && pk >= 0.06 {
                cand.push((pk, li, i));
            }
        }
    }
    cand.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut kept: Vec<(f64, f64)> = Vec::new();
    for (si, &(pk, li, i)) in cand.iter().enumerate() {
        let s = c.lines[li].pts[i];
        if kept.iter().any(|&(x, y)| hypot(x - s.x, y - s.y) < 0.45) {
            continue;
        }
        // the path below the snout, across junctions
        let mut path = vec![(li, i)];
        let mut cur = (li, i);
        while path.len() < 50 {
            match next(&c.lines, cur.0, cur.1) {
                Some(nx) => {
                    path.push(nx);
                    cur = nx;
                }
                None => break,
            }
        }
        if path.len() < 8 {
            continue;
        }
        kept.push((s.x, s.y));
        let pt = |q: (usize, usize)| c.lines[q.0].pts[q.1];
        let e5 = pt(path[5]);
        let (dx, dy) = (e5.x - s.x, e5.y - s.y);
        let dl = hypot(dx, dy).max(1e-9);
        let (dx, dy) = (dx / dl, dy / dl);
        let wdk = (4.0 + 2.0 * (pk.min(0.2) / C20).powf(0.4)) * 0.75 * 0.005;
        // the first ground clear of the ice
        let (x0, y0) = (s.x + dx * s.wd, s.y + dy * s.wd);
        let (gx, gy) = grad(g, x0 + dx * 0.06, y0 + dy * 0.06, 0.05);
        let lake = h2(si as f64, 3.0, sd + 861.0) < 0.75 && hypot(gx, gy) < 0.3;
        let big = 1.0 + 1.5 * h2(si as f64, 4.0, sd + 863.0);
        let (cx, cy, rl) = if lake {
            (
                x0 + dx * wdk * 0.8 * big,
                y0 + dy * wdk * 0.8 * big,
                wdk * 0.85 * big,
            )
        } else {
            (x0, y0, wdk * 0.7)
        };
        let load = s.load.max(0.2);
        let h = (3.0 + 30.0 * load) * (0.8 + 0.4 * h2(si as f64, 7.0, sd + 862.0)) / 1000.0;
        let q = c.snouts.len() as u32;
        c.snouts.push(Snout {
            x: cx,
            y: cy,
            dx,
            dy,
            r: rl,
            h,
        });
        let rb = rl * 1.6;
        mark(&mut c.sindex, nt, q, [cx - rb, cy - rb, cx + rb, cy + rb]);
        if lake {
            // the lake stands at the level its stream leaves it, through the moraine
            let out = path
                .iter()
                .copied()
                .min_by(|&a, &b| {
                    let (pa, pb) = (pt(a), pt(b));
                    (hypot(pa.x - cx, pa.y - cy) - 1.2 * rl)
                        .abs()
                        .total_cmp(&(hypot(pb.x - cx, pb.y - cy) - 1.2 * rl).abs())
                })
                .unwrap();
            let q = c.basins.len() as u32;
            c.basins.push(Basin {
                kind: PROGLACIAL,
                x: cx,
                y: cy,
                a: rl,
                b: rl * (0.55 + 0.35 * h2(si as f64, 5.0, sd + 865.0)),
                ang: atan2(dy, dx),
                level: pt(out).z,
                pingo: 0.0,
                look: 0,
            });
            let rb = rl * 1.5;
            mark(&mut c.bindex, nt, q, [cx - rb, cy - rb, cx + rb, cy + rb]);
        }
        // the arcs left when the glacier was longer: one to three down the valley, at uneven
        // distances, the far ones older and lower
        let (mut far, mut k, mut cur) = (0.0, 0, path[0]);
        let r1 = |q: f64| h2(si as f64 * 7.0 + q, 11.0, sd + 1860.0);
        let mut want = 0.45 + 0.9 * r1(1.0);
        while k < 3 {
            let Some(nx) = next(&c.lines, cur.0, cur.1) else {
                break;
            };
            let (a, b) = (pt(cur), pt(nx));
            far += hypot(b.x - a.x, b.y - a.y);
            cur = nx;
            // (only down the valley the old ice filled, on land today's ice left)
            if far > OLD_FAR || b.wt <= 0.0 || b.fp < PMIN {
                break;
            }
            if far < want || b.th > 0.0 {
                continue;
            }
            let q = k as f64 * 10.0;
            want = far + 0.7 + 1.8 * r1(q + 2.0);
            k += 1;
            // (nor two glaciers' arcs at one place)
            if r1(q + 3.0) < 0.2
                || c.olds
                    .iter()
                    .any(|o| hypot(o.x + o.dx * o.r - b.x, o.y + o.dy * o.r - b.y) < 0.5)
            {
                continue;
            }
            let l = hypot(b.x - a.x, b.y - a.y).max(1e-9);
            let (ux, uy) = ((b.x - a.x) / l, (b.y - a.y) / l);
            let r = (b.wt * (0.4 + 0.6 * r1(q + 4.0))).clamp(0.16, 1.0);
            let h = (0.012 + 0.034 * r1(q + 5.0)) * (0.6 + 0.4 * load) * (1.0 - 0.2 * k as f64);
            let w = 0.04 + 0.06 * r1(q + 6.0);
            let (ox, oy) = (b.x - ux * r, b.y - uy * r);
            let id = c.olds.len() as u32;
            c.olds.push(OldArc {
                x: ox,
                y: oy,
                dx: ux,
                dy: uy,
                r,
                h,
                w,
                id: f64::from(id),
            });
            let rb = r + w + 0.15;
            mark(&mut c.oindex, nt, id, [ox - rb, oy - rb, ox + rb, oy + rb]);
        }
        // the meltwater spreads gravel over the floor below
        for (j, &(lj, pj)) in path.iter().enumerate().skip(1).take(45) {
            let w = (wdk * 0.9).min(0.025 + 0.0025 * j as f64) * smoothc(45.0, 25.0, j as f64);
            let p = &mut c.lines[lj].pts[pj];
            p.ow = p.ow.max(w);
        }
    }

    // ---- medial moraines: below a junction of two glaciers, a debris band down the trunk ----
    // off for now (user, 5 Dec: dotted bands down the middle read as noise; the Atlas renders
    // show none)
    for li in (0..c.lines.len()).filter(|_| MEDIALS) {
        let p0 = c.lines[li].pts[0];
        let Some(inc) = ends.get(&key(&p0)) else {
            continue;
        };
        if inc.len() < 2 || p0.ft < 2.0 {
            continue;
        }
        let mut inc: Vec<IPoint> = inc
            .iter()
            .map(|&u| {
                let l = &c.lines[u].pts;
                l[l.len().saturating_sub(2)]
            })
            .collect();
        inc.sort_by(|a, b| b.ft.total_cmp(&a.ft));
        let (a, b) = (inc[0], inc[1]);
        let fb = b.ft / (a.ft + b.ft);
        if b.ft < 0.5 || fb < 0.12 {
            continue;
        }
        let l0 = &c.lines[li].pts;
        let p3 = l0[3.min(l0.len() - 1)];
        let (d0x, d0y) = (p3.x - p0.x, p3.y - p0.y);
        let side = if d0x * (b.y - p0.y) - d0y * (b.x - p0.x) > 0.0 {
            1.0
        } else {
            -1.0
        };
        let mut seq = vec![(li, 0usize)];
        let mut cur = (li, 0usize);
        while seq.len() < 400 {
            match next(&c.lines, cur.0, cur.1) {
                // one band per junction: it ends where the next junction starts its own
                Some(nx) if nx.0 == li && c.lines[nx.0].pts[nx.1].ft > 0.024 => {
                    seq.push(nx);
                    cur = nx;
                }
                _ => break,
            }
        }
        let pt = |q: (usize, usize)| c.lines[q.0].pts[q.1];
        let mut runs: Vec<Vec<[f64; 2]>> = vec![Vec::new()];
        for i in 0..seq.len() {
            let p = pt(seq[i]);
            let (pa, pb) = (
                pt(seq[i.saturating_sub(6)]),
                pt(seq[(i + 6).min(seq.len() - 1)]),
            );
            let (tx, ty) = (pb.x - pa.x, pb.y - pa.y);
            let tl = hypot(tx, ty).max(1e-9);
            let off = side * p.wd * (1.0 - 2.0 * fb) * 0.85 * smoothc(0.0, 6.0, i as f64);
            let run = runs.last_mut().unwrap();
            if p.def < -0.3 && p.th > 0.0 {
                run.push([p.x - ty / tl * off, p.y + tx / tl * off]);
            } else if !run.is_empty() {
                runs.push(Vec::new());
            }
        }
        for run in runs.into_iter().filter(|r| r.len() > 5) {
            let q = c.medials.len() as u32;
            let (mut b0, mut b1) = ([f64::MAX; 2], [f64::MIN; 2]);
            for p in &run {
                b0 = [b0[0].min(p[0]), b0[1].min(p[1])];
                b1 = [b1[0].max(p[0]), b1[1].max(p[1])];
            }
            mark(
                &mut c.mindex,
                nt,
                q,
                [b0[0] - 0.02, b0[1] - 0.02, b1[0] + 0.02, b1[1] + 0.02],
            );
            c.medials.push(run);
        }
    }

    // the 100 m grids for the valley styles
    c.ice_g = vec![0.0; nn];
    c.trough_g = vec![0.0; nn];
    for l in &c.lines {
        for p in &l.pts {
            for (r, tongue_g) in [
                (if p.th > 0.0 { p.wd.max(0.06) } else { 0.0 }, true),
                (0.3 * p.wt, false),
            ] {
                if r <= 0.0 {
                    continue;
                }
                let (i0, j0) = (
                    ((p.x - r) / gk).max(0.0) as usize,
                    ((p.y - r) / gk).max(0.0) as usize,
                );
                let (i1, j1) = (
                    (((p.x + r) / gk) as usize).min(n - 1),
                    (((p.y + r) / gk) as usize).min(n - 1),
                );
                for j in j0..=j1 {
                    for i in i0..=i1 {
                        let k = j * n + i;
                        let (cx, cy) = xy(k);
                        if hypot(cx - p.x, cy - p.y) > r + 0.5 * gk {
                            continue;
                        }
                        if tongue_g {
                            c.ice_g[k] = 1.0;
                        } else {
                            c.trough_g[k] = c.trough_g[k].max(p.kt as f32);
                        }
                    }
                }
            }
        }
    }
    // the lines by tile
    for (li, l) in c.lines.iter().enumerate() {
        for p in &l.pts {
            let e = p.wt.max(reach(p) + NEAR_ICE).max(p.ow) + 0.02;
            mark(
                &mut c.lindex,
                nt,
                li as u32,
                [p.x - e, p.y - e, p.x + e, p.y + e],
            );
        }
    }

    // ---- firn: where the snow outlasts the summer on ground gentle enough to hold it (read at
    // 20 m in `at`); on broad gentle ground it builds a dome (Atlas firn, ice cap) ----
    {
        let fm: Vec<u8> = (0..nn)
            .map(|k| {
                let lim = 0.6
                    + 0.55 * smoothc(0.0, 8.0, def[k])
                    + 0.4 * f64::from(c.asp[k]).max(0.0) * smoothc(0.5, 3.0, def[k]);
                u8::from(g.sea[k] == 0 && g.lake[k] == 0 && def[k] > 0.0 && steep[k] < lim)
            })
            .collect();
        // the dome: thicker the farther inside the firn, on gentle ground
        let mut dd = vec![f64::MAX; nn];
        let mut q: std::collections::VecDeque<usize> = (0..nn).filter(|&k| fm[k] == 0).collect();
        for &k in &q {
            dd[k] = 0.0;
        }
        while let Some(k) = q.pop_front() {
            let (i, j) = (k % n, k / n);
            for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                let (a, b) = (i as i64 + di, j as i64 + dj);
                if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                    continue;
                }
                let nb = b as usize * n + a as usize;
                if dd[nb] > dd[k] + 1.0 {
                    dd[nb] = dd[k] + 1.0;
                    q.push_back(nb);
                }
            }
        }
        let bb = box_blur(&box_blur(&e64, 2), 2);
        let add: Vec<f64> = (0..nn)
            .map(|k| {
                if fm[k] == 0 || dd[k] == f64::MAX {
                    return 0.0;
                }
                let (x, y) = xy(k);
                let (i, j) = (k % n, k / n);
                let sx =
                    (bb[j * n + (i + 1).min(n - 1)] - bb[j * n + i.saturating_sub(1)]) / (2.0 * gk);
                let sy =
                    (bb[(j + 1).min(n - 1) * n + i] - bb[j.saturating_sub(1) * n + i]) / (2.0 * gk);
                let flat = smoothc(0.55, 0.15, hypot(sx, sy));
                let acc = smoothc(-2.0, 0.5, def[k]);
                let _ = (x, y);
                // distance in 20 m cells, as the Atlas measures it
                // none at the firn's edge: the dome rises from inside it
                (0.07f64).min(0.009 * ((dd[k] - 1.5).max(0.0) * gk / 0.02).sqrt()) * acc * flat
            })
            .collect();
        c.dome = box_blur(&add, 2).iter().map(|&v| v as f32).collect();
    }

    cirques(&mut c, g, net, &e64, nt, sd);
    let land = |x: f64, y: f64| x > 0.6 && y > 0.6 && x < size - 0.6 && y < size - 0.6;

    // ---- distance to today's ice (tongues to their reach, firn where the snow outlasts the
    // summer on gentle ground), for the cover: no forest at a glacier's edge ----
    let mut dist = vec![f64::MAX; nn];
    for l in &c.lines {
        for p in l.pts.iter().filter(|p| p.th > 0.0) {
            let r = reach(p);
            let (i0, j0) = (
                ((p.x - r) / gk).max(0.0) as usize,
                ((p.y - r) / gk).max(0.0) as usize,
            );
            let (i1, j1) = (
                (((p.x + r) / gk) as usize).min(n - 1),
                (((p.y + r) / gk) as usize).min(n - 1),
            );
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let (cx, cy) = xy(j * n + i);
                    if hypot(cx - p.x, cy - p.y) <= r {
                        dist[j * n + i] = 0.0;
                    }
                }
            }
        }
    }
    // firn counts 150 m nearer (Atlas: too cold for trees within about 400 m of snow fields;
    // only a tongue reaching below the snow line has forest beside it, here from 250 m)
    for k in 0..nn {
        if g.sea[k] == 0 && def[k] > 0.0 && steep[k] < 0.9 {
            dist[k] = dist[k].min(-0.15);
        }
    }
    // chamfer distance, two sweeps
    let dg = gk * std::f64::consts::SQRT_2;
    for j in 0..n {
        for i in 0..n {
            let k = j * n + i;
            let mut v = dist[k];
            if i > 0 {
                v = v.min(dist[k - 1] + gk);
            }
            if j > 0 {
                v = v.min(dist[k - n] + gk);
                if i > 0 {
                    v = v.min(dist[k - n - 1] + dg);
                }
                if i + 1 < n {
                    v = v.min(dist[k - n + 1] + dg);
                }
            }
            dist[k] = v;
        }
    }
    for j in (0..n).rev() {
        for i in (0..n).rev() {
            let k = j * n + i;
            let mut v = dist[k];
            if i + 1 < n {
                v = v.min(dist[k + 1] + gk);
            }
            if j + 1 < n {
                v = v.min(dist[k + n] + gk);
                if i + 1 < n {
                    v = v.min(dist[k + n + 1] + dg);
                }
                if i > 0 {
                    v = v.min(dist[k + n - 1] + dg);
                }
            }
            dist[k] = v;
        }
    }
    c.ice_top = ice_tops(&dist, &e64, n, gk);
    c.ice_d = dist.iter().map(|&v| v.clamp(-0.15, 9.0) as f32).collect();

    // ---- thaw lakes on flat permafrost, aligned on one axis; some drained, with pingos ----
    let axis = h2(1.0, 2.0, sd + 3311.0) * std::f64::consts::PI;
    // (a second, finer pass in lake country: many small lakes crowd the lowland between the
    // others, review D7 with the user's maps of 13 Dec, Proposed; its cells hash apart from
    // the first pass's)
    // (third pass, v8: kettle lakes, where blocks of the old ice lay buried in its gravel and
    // melted; user, 22 Dec, Proposed)
    for pass in 0..if g.version >= 8 { 3 } else { 2 } {
        let l = [0.45, 0.2, 0.3][pass];
        let m = (size / l).ceil() as i64;
        for q in 0..m * m {
            let (i0, j0) = ((q % m) as f64, (q / m) as f64);
            let (i, j) = (i0 + 10000.0 * pass as f64, j0);
            let x = (i0 + h2(i, j, sd + 821.0)) * l;
            let y = (j0 + h2(i, j, sd + 822.0)) * l;
            if !land(x, y) {
                continue;
            }
            let pf = smoothc(-1.5, -5.0, temp(g, x, y, height(g, x, y)))
                * smoothc(0.6, 0.25, field(g, &g.relief, x, y));
            let (ex, ey) = grad(g, x, y, 0.1);
            let kettle = pass == 2;
            let pf = if kettle {
                // (in fields of about 3 km on the marked glacier plains, never on frozen ground,
                // which has its own thaw lakes)
                smoothc(0.2, 0.0, pf) * super::relics::ice_plain(g, x, y, sd)
            } else {
                pf
            };
            let keep = if kettle {
                0.75 * pf * smoothc(0.47, 0.62, fbm(x / 3.0, y / 3.0, sd + 3880.0, 2))
            } else if pass == 0 {
                0.6 * pf
            } else {
                // (in clumps and gaps of about 1.5 km, not evenly spread)
                0.95 * pf
                    * smoothc(0.5, 0.62, fbm(x / 9.0, y / 9.0, sd + 2931.0, 2))
                    * smoothc(0.25, 0.5, fbm(x / 1.5, y / 1.5, sd + 2935.0, 3))
            };
            if pf < 0.4 || hypot(ex, ey) > 0.02 || h2(i, j, sd + 823.0) > keep {
                continue;
            }
            let hs = h2(i, j, sd + 824.0);
            // (the look of the lake field, by region: ragged where the rock around is mostly
            // crystalline, otherwise oriented on about a third of the ground, lobed on the rest)
            let gk = g.m / 1000.0;
            let crys = (0..9)
                .filter(|&s| {
                    let (u, v) = (
                        x + 1.5 * ((s % 3) as f64 - 1.0),
                        y + 1.5 * ((s / 3) as f64 - 1.0),
                    );
                    let (ci, cj) = (
                        ((u / gk).max(0.0) as usize).min(g.n - 1),
                        ((v / gk).max(0.0) as usize).min(g.n - 1),
                    );
                    g.lith[cj * g.n + ci] == super::v2::CRYSTALLINE
                })
                .count();
            let look = if kettle {
                LOBED
            } else if crys >= 5 {
                RAGGED
            } else if fbm(x / 8.0, y / 8.0, sd + 870.0, 2) > 0.56 {
                ORIENTED
            } else {
                LOBED
            };
            let hb = h2(i, j, sd + 825.0);
            let (a, b, ang) = match look {
                ORIENTED => {
                    let a = 1.25 * (0.06 + 0.2 * hs * hs);
                    (
                        a,
                        a * (0.3 + 0.2 * hb),
                        axis + 0.12 * (h2(i, j, sd + 826.0) - 0.5),
                    )
                }
                LOBED => {
                    let a = 0.06 + 0.2 * hs * hs;
                    (
                        a,
                        a * (0.75 + 0.25 * hb),
                        std::f64::consts::PI * h2(i, j, sd + 871.0),
                    )
                }
                _ => {
                    let a = 0.06 + 0.22 * hs * hs;
                    (
                        a,
                        a * (0.5 + 0.3 * hb),
                        axis + 0.5 * (h2(i, j, sd + 826.0) - 0.5),
                    )
                }
            };
            let (a, b) = if kettle {
                // (from a pond to a rare lake of 1 km)
                let f = 0.55 + 1.5 * h2(i, j, sd + 3881.0).powi(8);
                (f * a, f * b)
            } else if pass == 0 {
                (a, b)
            } else {
                {
                    // (sizes from a pond to a mid-sized lake)
                    let f = 0.3 + 0.9 * h2(i, j, sd + 2936.0).powi(2);
                    (f * a, f * b)
                }
            };
            // none under today's ice or firn, nor at its edge
            let iced = (0..9).any(|s| {
                let (u, v) = if s == 8 {
                    (x, y)
                } else {
                    let t = s as f64 / 8.0 * std::f64::consts::TAU;
                    (x + (a + 0.12) * cos(t), y + (a + 0.12) * sin(t))
                };
                c.ice_dist(g, u, v) < 0.08 || {
                    let at = |q: f64| ((q / gk).max(0.0) as usize).min(n - 1);
                    frozen(&c, g, at(v) * n + at(u), u, v, height(g, u, v))
                }
            });
            if iced
                || stream_distance(net, x, y, 1.0) < 0.04 + 1.0 * a
                || water_near(g, x, y, a + 0.12)
                || (pass >= 1
                    && [(-0.3, -0.3), (0.3, -0.3), (-0.3, 0.3), (0.3, 0.3)]
                        .iter()
                        .any(|&(u, v)| {
                            c.bindex[c.tile(x + u, y + v)].iter().any(|&o| {
                                let o = &c.basins[o as usize];
                                hypot(o.x - x, o.y - y) < 1.25 * (o.a + a)
                            })
                        }))
                || c.basins.iter().rev().take(400).any(|o| {
                    let dd = hypot(o.x - x, o.y - y);
                    // (lobed lakes may run into a lobed neighbour: a cluster, one water)
                    dd < 1.1 * (o.a + a)
                        && !(look == LOBED
                            && o.look == LOBED
                            && dd > 0.6 * (o.a + a)
                            && h2(i, j, sd + 872.0) < 0.5)
                })
            {
                continue;
            }
            let mut rim = f64::MAX;
            for s in 0..16 {
                let t = s as f64 / 16.0 * std::f64::consts::TAU;
                let (u, v) = (1.15 * a * cos(t), 1.15 * b * sin(t));
                rim = rim.min(height(
                    g,
                    x + u * cos(ang) - v * sin(ang),
                    y + u * sin(ang) + v * cos(ang),
                ));
            }
            // (a lake run into others takes their state and the lowest level of them all)
            let n0 = c.basins.len();
            let mates: Vec<usize> = (n0.saturating_sub(400)..n0)
                .filter(|&k| {
                    let o = &c.basins[k];
                    o.look == LOBED && look == LOBED && hypot(o.x - x, o.y - y) < 1.1 * (o.a + a)
                })
                .collect();
            let drained = match mates.first() {
                Some(&k) => c.basins[k].kind == DRAINED,
                None => !kettle && h2(i, j, sd + 827.0) < 0.35,
            };
            for &k in &mates {
                rim = rim.min(c.basins[k].level + 0.0008);
            }
            for &k in &mates {
                c.basins[k].level = rim - 0.0008;
            }
            let pingo = if drained && mates.is_empty() && h2(i, j, sd + 828.0) < 0.45 {
                (10.0 + 25.0 * h2(i, j, sd + 829.0)) / 1000.0
            } else {
                0.0
            };
            let q = c.basins.len() as u32;
            c.basins.push(Basin {
                kind: if drained { DRAINED } else { THAW },
                x,
                y,
                a,
                b,
                ang,
                level: rim - 0.0008,
                pingo,
                look,
            });
            let rb = a * if look == RAGGED { 2.6 } else { 1.6 };
            mark(&mut c.bindex, nt, q, [x - rb, y - rb, x + rb, y + rb]);
        }
    }
    c
}

/// How far from a glacier its height tells where plants stop, km (it fades out over the last 2).
const ICE_TELLS: f64 = 5.0;

/// The height of the nearest glacier's top at every 100 m cell, km. Where a glacier lives, the
/// ground above its top is too cold for plants, whatever the climate grid says (user, 17 Dec).
/// `dist`: distance to the ice, km. A glacier is a connected patch of ice, at least 4 cells.
fn ice_tops(dist: &[f64], e: &[f64], n: usize, gk: f64) -> Vec<f32> {
    let nn = n * n;
    let mut top = vec![f64::MAX; nn];
    let mut d = vec![f64::MAX; nn];
    let mut seen = vec![false; nn];
    for s in 0..nn {
        if seen[s] || dist[s] > 0.0 {
            continue;
        }
        seen[s] = true;
        let (mut body, mut at, mut hi) = (vec![s], 0, e[s]);
        while at < body.len() {
            let k = body[at];
            at += 1;
            hi = hi.max(e[k]);
            let (i, j) = (k % n, k / n);
            for b in j.saturating_sub(1)..=(j + 1).min(n - 1) {
                for a in i.saturating_sub(1)..=(i + 1).min(n - 1) {
                    let q = b * n + a;
                    if !seen[q] && dist[q] <= 0.0 {
                        seen[q] = true;
                        body.push(q);
                    }
                }
            }
        }
        if body.len() >= 4 {
            for k in body {
                (d[k], top[k]) = (0.0, hi);
            }
        }
    }
    // the nearest glacier's top, two sweeps
    let dg = gk * std::f64::consts::SQRT_2;
    for back in [false, true] {
        for s in 0..nn {
            let k = if back { nn - 1 - s } else { s };
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            let f: i64 = if back { 1 } else { -1 };
            for (di, dj, c) in [(f, 0, gk), (0, f, gk), (-1, f, dg), (1, f, dg)] {
                let (u, v) = (i + di, j + dj);
                if u >= 0 && v >= 0 && u < n as i64 && v < n as i64 {
                    let q = v as usize * n + u as usize;
                    if d[q] < f64::MAX && d[q] + c < d[k] {
                        (d[k], top[k]) = (d[q] + c, top[q]);
                    }
                }
            }
        }
    }
    let v: Vec<f64> = (0..nn)
        .map(|k| {
            if d[k] >= ICE_TELLS {
                9.0
            } else {
                top[k] + 3.0 * smoothc(ICE_TELLS - 2.0, ICE_TELLS, d[k])
            }
        })
        .collect();
    super::detail::box_blur(&v, n, n, 4)
        .iter()
        .map(|&v| v as f32)
        .collect()
}

/// Finds the cirques (rebuilt after the final 2c review, user 17 Dec: a mountain landmark,
/// carved by water, under the glaciers and not over them; shapes and numbers Proposed, after
/// Gavarnie): the biggest steep valley heads of hard, cold mountains, where high ground closes
/// more than half the circle and the valley runs out on the open side. Never in the crystalline
/// massifs, whose glacial valleys have their own cirques at their heads (glacial.rs), nor on
/// folded limestone, whose plateaus drain underground.
fn cirques(c: &mut Cold, g: &Global, net: &Network, e64: &[f64], nt: usize, sd: f64) {
    let n = g.n;
    let gk = g.m / 1000.0;
    let size = n as f64 * gk;
    let e = |x: f64, y: f64| {
        let i = ((x / gk).max(0.0) as usize).min(n - 1);
        let j = ((y / gk).max(0.0) as usize).min(n - 1);
        e64[j * n + i]
    };
    let dirs: Vec<(f64, f64)> = (0..16)
        .map(|q| {
            let t = q as f64 * std::f64::consts::FRAC_PI_8;
            (cos(t), sin(t))
        })
        .collect();
    let mut cand: Vec<(f64, usize, f64, usize)> = Vec::new();
    for j in (0..n).step_by(2) {
        for i in (0..n).step_by(2) {
            let k = j * n + i;
            let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
            if g.sea[k] != 0
                || g.lake[k] != 0
                || f64::from(g.relief[k]) < 0.45
                || f64::from(g.fold_k[k]) > 0.2
                || matches!(g.lith[k], super::v2::CRYSTALLINE | super::v2::SOFT)
                || x.min(y) < 2.0
                || x.max(y) > size - 2.0
            {
                continue;
            }
            let r = 0.5 + 0.35 * h2(x, y, sd + 3440.0);
            // the ground around: how many sides stand over it, how high, and where it opens
            let ring: Vec<f64> = dirs
                .iter()
                .map(|d| e(x + 1.2 * r * d.0, y + 1.2 * r * d.1) - e64[k])
                .collect();
            let high = ring.iter().filter(|&&h| h > CIRQUE_WALL).count();
            if high < 8 {
                continue;
            }
            let o = (0..16)
                .min_by(|&a, &b| ring[a].total_cmp(&ring[b]))
                .unwrap_or(0);
            // (the open side leads down into a valley, not against another rise)
            let (ox, oy) = dirs[o];
            let out = e(x + 2.2 * r * ox, y + 2.2 * r * oy) - e64[k];
            if ring[o] > 0.0 || out > ring[o] {
                continue;
            }
            // (high ground closes its head: two high valley sides alone make no cirque)
            let head: Vec<f64> = (5..=11).map(|q| ring[(o + q) % 16]).collect();
            if head[1..6].iter().any(|&h| h < 0.7 * CIRQUE_WALL)
                || head.iter().sum::<f64>() / 7.0 < CIRQUE_HEAD
            {
                continue;
            }
            let wall = ring
                .iter()
                .map(|&h| h.min(0.6))
                .filter(|&h| h > 0.0)
                .sum::<f64>()
                / 12.0;
            // cold enough up there for the ice of the last cold age
            let cold = smoothc(5.0, 0.0, temp(g, x, y, e64[k] + wall));
            if cold <= 0.0 {
                continue;
            }
            cand.push((wall * (0.5 + 0.5 * cold), k, r, o));
        }
    }
    cand.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, k, r, o) in cand {
        let (x, y) = (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
        let (ox, oy) = dirs[o];
        // rare: no two within some kilometres
        if c.cirques
            .iter()
            .any(|q| hypot(q.x - x, q.y - y) < CIRQUE_APART)
        {
            continue;
        }
        // its floor falls gently from the foot of the headwall out to the valley
        let lip = (0..4)
            .map(|s| {
                e(
                    x + r * (1.2 + 0.2 * f64::from(s)) * ox,
                    y + r * (1.2 + 0.2 * f64::from(s)) * oy,
                )
            })
            .fold(f64::MAX, f64::min);
        // (as steep as the valley it stands in allows)
        let fall = (0.9 * (e64[k] - lip) / (1.6 * r)).clamp(0.06, 0.22);
        let ci = Cirque {
            x,
            y,
            ox,
            oy,
            r,
            lip,
            fl: lip + fall * 1.6 * r,
            fall,
            id: h2(x, y, sd + 3441.0) * 1000.0,
        };
        // it lies under the glaciers: no ice in it, and none near it lower than its walls
        let ice = c.lines.iter().flat_map(|l| &l.pts).any(|p| {
            let d = hypot(p.x - x, p.y - y);
            p.th > 0.0 && (d < 1.3 * r + reach(p) || (d < 4.0 * r && p.s < ci.fl + 0.15))
        });
        if ice || c.deficit(g, x, y, ci.fl) > 0.0 {
            continue;
        }
        // the rivers of the 100 m pass keep their level
        let dams = net.reaches.iter().flat_map(|q| &q.pts).any(|p| {
            hypot(p.x - x, p.y - y) < 2.0 * r
                && bowl(&ci, p.x, p.y, sd).is_some_and(|b| b < p.z + 0.001)
        });
        if dams || water_near(g, x, y, 1.3 * r) {
            continue;
        }
        let q = c.cirques.len() as u32;
        c.cirques.push(ci);
        let rb = r * 2.1;
        mark(&mut c.cindex, nt, q, [x - rb, y - rb, x + rb, y + rb]);
    }
    if std::env::var("CIRQUE_DBG").is_ok() {
        for q in &c.cirques {
            eprintln!(
                "cirque at {:.1} {:.1} km, r {:.2}, floor {:.0} m",
                q.x,
                q.y,
                q.r,
                q.fl * 1000.0
            );
        }
    }
}

/// A cirque's ground at a point, km (None outside): a horseshoe drawn out towards the valley, a
/// floor falling gently to it, an apron of scree, then a wall of cliffs in tiers, ledges between
/// them. The wall goes on up; the rim is where it meets the mountain, so it follows the
/// summits and cols behind and no edge of it stands free.
fn bowl(ci: &Cirque, x: f64, y: f64, sd: f64) -> Option<f64> {
    let (dx, dy) = (x - ci.x, y - ci.y);
    if hypot(dx, dy) > ci.r * 2.0 {
        return None;
    }
    // v towards the open side, u across it
    let (u, v) = (dx * ci.oy - dy * ci.ox, dx * ci.ox + dy * ci.oy);
    let rr = hypot(u, v).max(1e-6);
    // the wall bends in and out: wide bays and buttresses, then ribs and gullies
    let wave = 0.4 * (fbm(1.2 * v / rr + ci.id, 1.2 * u / rr, sd + 3442.0, 2) - 0.5)
        + 0.3 * (fbm(x / 0.4, y / 0.4, sd + 3443.0, 3) - 0.5)
        + 0.1 * (fbm(x / 0.09, y / 0.09, sd + 3444.0, 2) - 0.5);
    let d = hypot(u, if v > 0.0 { v / 1.8 } else { v }) / ci.r * (1.0 + wave);
    if d > 1.15 {
        return None;
    }
    // the floor is the head of a valley, not a level bowl (user, 17 Dec: more eroded,
    // valley-like): it falls all the way to the mouth, its sides rise from a winding axis, and
    // brooks have cut it into low ribs and gullies that run down to the axis
    let back = (1.6 * ci.r - v).max(0.0);
    let bend = 0.5 * ci.r * (fbm(v / 0.7, ci.id, sd + 3445.0, 2) - 0.5);
    let off = (u - bend).abs();
    // (slantwise down to the axis: side brooks join it as branches do)
    let (p, q) = (v - 0.7 * off, if u > bend { 3.0 } else { 0.0 });
    let rib = rid(
        p / 0.26 + 0.5 * (fbm(x / 0.25, y / 0.25, sd + 3449.0, 2) - 0.5),
        off / 1.2 + q,
        sd + 3450.0,
        2,
    );
    let fl = ci.lip + ci.fall * back + 0.34 * off.powf(1.2)
        - 0.11 * smoothc(0.02, 0.22, off) * (rib.powi(3) - 0.3)
        + 0.035 * (fbm(x / 0.2, y / 0.2, sd + 3451.0, 3) - 0.5);
    // (no gully digs below the way out: it would hold a lake)
    let fl = fl.max(ci.lip + 0.4 * ci.fall * back + 0.03 * off);
    // from the foot of the apron, km
    let s = (d - 0.5) * ci.r;
    if s <= 0.0 {
        return Some(fl);
    }
    let apron = 0.05 + 0.05 * fbm(x / 0.3, y / 0.3, sd + 3446.0, 2);
    let mut z = fl + 0.6 * s.min(apron);
    let mut w = s - apron;
    let mut tier = 0.0;
    while w > 0.0 {
        // (each tier of its own height; the ledges pinch out here and there)
        let h = |o: f64| h2(ci.id + tier, 5.0, sd + o);
        let run = 0.03 + 0.03 * h(3447.0);
        let ledge = 0.05
            * smoothc(
                0.35,
                0.6,
                fbm(x / 0.25 + 9.0 * tier, y / 0.25, sd + 3448.0, 2),
            );
        z += 2.8 * w.min(run) + 0.5 * (w - run).clamp(0.0, ledge);
        w -= run + ledge;
        tier += 1.0;
    }
    Some(z)
}

/// The cold features at a point with ground height e (km, after the valleys).
/// `bare`: bare rock of the rugged mountains there (0 to 1): arêtes, horns and knife-edge crests
/// are too steep to hold snow.
pub fn at(
    c: &Cold,
    g: &Global,
    x: f64,
    y: f64,
    e: f64,
    bare: f64,
    stream: impl Fn() -> f64,
) -> CAt {
    let mut o = CAt {
        lo: f64::MIN,
        hi: f64::MAX,
        surf: f64::MIN,
        ..CAt::default()
    };
    if c.hol.is_empty() {
        return o;
    }
    let t = c.tile(x, y);
    // cirque bowls cut the ground
    for &q in &c.cindex[t] {
        let ci = &c.cirques[q as usize];
        if let Some(z) = bowl(ci, x, y, c.sd).filter(|&z| z < e) {
            o.hi = o.hi.min(z);
            o.cirque = true;
        }
    }
    // ---- the ice lines: troughs cut, today's tongues read ----
    // (Atlas `stampU`: a flat floor over 0.3 of the half-width, walls steepening to the old
    // ground; today's surface: a weighted mean of the centreline levels around, slightly convex)
    let (mut sw, mut ww) = (0.0, 0.0);
    // the same for big tongues away from their snouts, the nearest points counting most
    let (mut so, mut wo, mut big) = (0.0, 0.0, 0.0f64);
    // the rubble cover of the tongues around, weighted like the surface: where tongues meet in
    // one lobe the cover passes from one to the other instead of stopping on the line halfway
    // between them (user, 20 Dec)
    let mut sdeb = 0.0;
    let (mut un, mut serac, mut rn) = (9.0f64, false, 0.0);
    // (inward only: past its reach the ice would spread over the lakes before its snout; a
    // fine, fractal fray, rock and ice fingers interlocking over 20 to 100 m, user 13 Dec with
    // a topo map of an Alpine glacier, Proposed)
    // (read at the first tongue within reach: most cells have none)
    let mut edge: Option<f64> = None;
    let mut fray = || {
        *edge.get_or_insert_with(|| {
            (1.1 + 0.3 * (fbm(x / 0.1, y / 0.1, c.sd + 2905.0, 3) - 0.5)
                + 0.25 * (fbm(x / 0.03, y / 0.03, c.sd + 2906.0, 2) - 0.5))
                .min(1.0)
        })
    };
    // (from v8 the edge of a melting tongue also wanders by up to a third of its reach over some
    // 400 m, and its fray is not cut off at the full reach: a tongue beside gentle ground was a
    // ribbon with straight sides, 27 Dec)
    let v8 = g.version >= 8;
    let mut wander: Option<f64> = None;
    let mut drift = || {
        *wander.get_or_insert_with(|| {
            1.0 - 0.34 * smoothc(0.3, 0.7, fbm(x / 0.42, y / 0.42, c.sd + 3887.0, 3))
                - 0.16 * smoothc(0.35, 0.65, fbm(x / 0.09, y / 0.09, c.sd + 3888.0, 3))
        })
    };
    let mut broad: Option<f64> = None;
    let mut bays = || {
        *broad.get_or_insert_with(|| smoothc(0.35, 0.7, fbm(x / 0.7, y / 0.7, c.sd + 3574.0, 3)))
    };
    // the nearest tongue point for the moraines: (point, distance, side, line)
    let mut near: Option<(IPoint, f64, f64, usize)> = None;
    // (the old ice's valleys are in the 100 m ground: glacial.rs)
    for [li, s] in c.near.at(c.nt, (x, y), |t| c.stretches(t)) {
        let p = &c.lines[li as usize].pts;
        let (a, b) = (&p[s as usize], &p[s as usize + 1]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let l2 = dx * dx + dy * dy;
        let tt = if l2 > 0.0 {
            (((x - a.x) * dx + (y - a.y) * dy) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d = hypot(x - a.x - dx * tt, y - a.y - dy * tt);
        let lerp = |u: f64, v: f64| u + (v - u) * tt;
        let z = lerp(a.z, b.z);
        let ow = lerp(a.ow, b.ow);
        if ow > 0.0 && d < ow {
            o.outwash = true;
        }
        if a.th <= 0.0 || b.th <= 0.0 {
            continue;
        }
        let th = lerp(a.th, b.th);
        let sf = lerp(a.s, b.s);
        // (a ragged edge, user 13 Dec: the reach across the flow wavers by about a third, in
        // lobes of 60 to 250 m, Proposed)
        // (on open ground the edge also swings broadly, by up to 40 % of the reach in bays
        // of 300 m to 1.5 km, so a tongue spread over a plain and the banks beside it are
        // not drawn straight along its line; user, 20 Dec: "borders a bit geometrical")
        let whole = lerp(reach(a), reach(b));
        if d >= whole + NEAR_ICE {
            continue;
        }
        let open = smoothc(0.4, 0.9, lerp(a.op, b.op));
        let swing = if open > 0.0 {
            1.0 - 0.4 * open * bays()
        } else {
            1.0
        };
        let mut rr = whole * fray() * swing;
        if v8 {
            let melting = smoothc(0.3, -1.0, lerp(a.def, b.def));
            // (the end is a tongue's tip, not a cut: narrowing over its last stretch)
            let tip = (lerp(a.de, b.de) / SNOUT_L.min(1.6 * a.wd))
                .clamp(0.0, 1.0)
                .sqrt();
            rr *= 1.0 + melting * (drift() - 1.0);
            rr *= 1.0 - 0.75 * (1.0 - tip) * (1.0 - open);
        }
        if d < rr {
            let u = d / rr;
            // the bigger glacier rules where two meet
            let w = ((1.0 - u * u).powi(2) + 0.02) * (th + 0.005);
            // across: nearly flat where the snow builds it, convex where it melts (the
            // tongue stands above its edges; Atlas "slightly convex", stronger below the
            // snow line)
            sw += w * (sf - th * convex(lerp(a.def, b.def)) * u * u);
            ww += w;
            sdeb += w * covered(a, c.sd, v8);
            let part =
                smoothc(0.4, 0.8, lerp(a.de, b.de).min(9.0)) * smoothc(0.5, 3.0, lerp(a.ft, b.ft));
            big = big.max(part);
            let w = w * part / (d * d + 0.015).powi(2);
            so += w * (sf - th * convex(lerp(a.def, b.def)) * u * u);
            wo += w;
            if u < un {
                un = u;
                rn = rr;
                serac = if g.version >= 8 {
                    // (an icefall begins, ends and thins to its sides raggedly, never on a
                    // straight cut across the ice)
                    let k = lerp(f64::from(a.serac_k), f64::from(b.serac_k));
                    k > 0.0
                        && k - 1.4 * (u - 0.35).max(0.0)
                            + 1.1 * (fbm(x / 0.14, y / 0.14, c.sd + 3807.0, 3) - 0.5)
                            + 0.7 * (fbm(x / 0.04, y / 0.04, c.sd + 3808.0, 2) - 0.5)
                            > 0.5
                } else {
                    (a.serac || b.serac) && u < 0.6
                };
            }
        }
        if d < rr + NEAR_ICE && near.is_none_or(|n| d < n.1) {
            let mut q = *a;
            (q.z, q.wd, q.th, q.s) = (z, rr, th, sf);
            q.def = lerp(a.def, b.def);
            q.load = lerp(a.load, b.load);
            q.turn = lerp(a.turn, b.turn);
            q.bend = lerp(a.bend, b.bend);
            let side = dx * (y - a.y) - dy * (x - a.x);
            near = Some((q, d, side, li as usize));
        }
    }
    let e1 = e.min(o.hi);
    let mut pushed = false;
    // (rubble of the moraines; the ground raised by a side moraine alone)
    let (mut rub, mut side_only) = (0.0f64, false);
    // thaw lakes and meltwater lakes: water inside, a bank around; drained floors and
    // pingos
    for &q in &c.bindex[t] {
        let b = &c.basins[q as usize];
        let (dx, dy) = (x - b.x, y - b.y);
        let u = (dx * cos(b.ang) + dy * sin(b.ang)) / b.a;
        let v = (-dx * sin(b.ang) + dy * cos(b.ang)) / b.b;
        // (the shore by look: scalloped lobes, a ragged scoured edge, or a smooth oval)
        let sh = h2(b.x * 97.0, b.y * 97.0, c.sd + 873.0);
        let wob = match b.look {
            LOBED if g.version >= 8 => {
                // (thaw lakes grow round and run into each other: the shore is that of two to
                // four round basins grown together, uneven; the regular wave before drew stars)
                let r0 = hypot(u, v);
                let mut near = r0 / 0.78;
                let lobes = 2 + (3.0 * sh) as usize;
                for k in 0..lobes {
                    let h = |q: f64| h2(b.x * 97.0 + q, b.y * 97.0 + k as f64, c.sd + 3809.0);
                    let (th, off) = (std::f64::consts::TAU * h(1.0), 0.45 + 0.4 * h(2.0));
                    let rl = 0.35 + 0.35 * h(3.0);
                    let dl = hypot(u - off * cos(th), v - off * sin(th)) / rl;
                    // (joined smoothly: no sharp notch between two basins)
                    let w = (0.5 + 0.5 * (near - dl) / 0.25).clamp(0.0, 1.0);
                    near = near + (dl - near) * w - 0.25 * w * (1.0 - w);
                }
                let k = near / r0.max(1e-6) - 1.0;
                k + 0.45 * (fbm(x / (0.9 * b.a), y / (0.9 * b.a), c.sd + 3810.0, 3) - 0.5)
                    + 0.15 * (fbm(x / 0.05, y / 0.05, c.sd + 874.0, 2) - 0.5)
            }
            LOBED => {
                let th = atan2(v, u);
                0.16 * cos((3.0 + (4.0 * sh).floor()) * th + 6.3 * sh)
                    + 0.3 * (fbm(x / 0.05, y / 0.05, c.sd + 874.0, 2) - 0.5)
            }
            RAGGED => {
                // (scoured along the grain: bays and arms run with the long axis)
                let (p, q) = (
                    x * cos(b.ang) + y * sin(b.ang),
                    -x * sin(b.ang) + y * cos(b.ang),
                );
                0.9 * (fbm(p / 0.3, q / 0.08, c.sd + 875.0, 3) - 0.5)
                    + 0.35 * (fbm(x / 0.035, y / 0.035, c.sd + 876.0, 2) - 0.5)
            }
            ORIENTED => 0.12 * (fbm(x / 0.04, y / 0.04, c.sd + 3312.0, 2) - 0.5),
            _ => 0.0,
        };
        // (a meltwater lake has bays and points, not a round shore)
        let bays = if b.kind == PROGLACIAL {
            1.1 * (fbm(x / (1.1 * b.a), y / (1.1 * b.a), c.sd + 843.0, 3) - 0.5)
        } else {
            0.0
        };
        let mut d = hypot(u, v) * (1.0 + bays.max(-0.25) + wob);
        // (low rock islands in a ragged lake)
        if b.look == RAGGED
            && b.kind == THAW
            && b.a > 0.1
            && d < 0.8
            && fbm(x / 0.07, y / 0.07, c.sd + 877.0, 2) > 0.7
        {
            d = 1.05;
        }
        if d < 1.0 {
            if b.kind == DRAINED {
                o.hi = o.hi.min(b.level + 0.0003);
                o.drained = true;
                if b.pingo > 0.0 {
                    let rp = (0.03 + 0.4 * b.pingo).min(b.b * 0.8);
                    let dp = hypot(dx, dy) / rp;
                    if dp < 1.0 {
                        // a mound with a small crater on top
                        let s = (1.0 - dp * dp).powf(1.3) - 0.15 * smoothc(0.25, 0.0, dp);
                        o.lo = o.lo.max(b.level + b.pingo * s);
                    }
                }
            } else {
                o.pond = Some(b.level);
                let deep = if b.kind == PROGLACIAL { 0.005 } else { 0.002 };
                o.hi = o.hi.min(b.level - deep * (1.0 - d * d));
            }
        } else if d < (1.0 + 0.04 / b.b).max(1.4) {
            // the bank: at least 40 m wide, two cells, even round a small pond
            let out = (1.0 + 0.04 / b.b).max(1.4);
            o.lo = o.lo.max(b.level + 0.0005 + 0.0015 * smoothc(1.0, out, d));
        }
    }
    // today's ice fills its trough: the ice laps up the walls to where they rise above its
    // surface (a little above it in the middle, where rock knobs stay under the ice)
    // (the surface drawn there, the weighted one: never the nearest point's alone, which at the
    // snout is the thin tip)
    // (over a lip the mean of the levels around falls below the ground: there the ice keeps its
    // own thickness, an icefall)
    // (the ice's border follows the land, not every bump of it: the 20 m bumps are mostly smoothed
    // under the ice; a crag well over them still stands out; user, 11 Dec)
    let eb = {
        let hs = height(g, x, y);
        let d = e1 - hs;
        hs + d * (0.2 + 0.8 * smoothc(0.015, 0.045, d.abs()))
    };
    let top = if ww > 0.0 {
        let mean = sw / ww;
        let own = if wo > 0.0 { so / wo } else { mean };
        mean + big * (own - mean).max(0.0) * smoothc(0.08, 0.0, mean - eb)
    } else {
        f64::MIN
    };
    // (where the ice meets a valley wall its edge frays the same way: the ice laps up to about
    // 8 m higher or lower, in fingers of 20 to 100 m)
    let rag = || {
        0.012 * (fbm(x / 0.08, y / 0.08, c.sd + 2907.0, 3) - 0.5)
            + 0.01 * (fbm(x / 0.025, y / 0.025, c.sd + 2908.0, 2) - 0.5)
    };
    if ww > 0.0 && eb <= top + 0.002 + rag() + 0.014 * smoothc(0.8, 0.45, un) {
        // where no wall stops it, the ice thins to nothing at the end of its reach
        // ice thins to its margin like a plastic sheet: at most √(2 τ x / ρ g) thick at x from
        // its edge (about 20 m at 20 m, 50 m at 100 m in), so a lobe on open ground ends in a
        // convex front, never a cliff
        let xm = ((1.0 - un) * rn).max(0.0);
        let h = (top - eb).max(0.0).min((MARGIN_K * xm).sqrt());
        o.surf = eb + h + dome_at(c, g, x, y);
        o.ice = if serac { 2 } else { 1 };
        (o.lo, o.hi) = (o.surf, o.surf);
        o.pond = None;
        // a rubble-covered tongue (D3 review, 13 Dec, Proposed): a glacier carrying much rubble
        // melts out of it near its end, which lies grey under the stones; the cover starts in
        // scattered patches and closes towards the snout, longer the more rubble it carries
        // (a tongue reaching the sea calves fast and stays clean, user 20 Dec)
        let cover = if sdeb > 0.0 && ww > 0.0 && !sea_near(g, x, y, 0.8) {
            sdeb / ww
        } else {
            0.0
        };
        if let Some((p, _, _, _)) = near
            && cover > 0.0
        {
            let patchy = fbm(x / 0.12, y / 0.12, c.sd + 2902.0, 3);
            // (the stones come down the glacier in bands along its flow, first along its sides,
            // and the bands join towards the snout)
            let (cover, patchy) = if v8 && let Some((p, d, side, _)) = near {
                let across = d * side.signum() / 0.06;
                let band = fbm(across, p.de / 0.6, c.sd + 3886.0, 3);
                let sides = 0.3 * un * un * smoothc(0.0, 0.25, cover);
                (
                    cover + sides,
                    0.5 + 1.9 * (0.35 * patchy + 0.65 * band - 0.5),
                )
            } else {
                (cover, patchy)
            };
            if cover > 1.0 - patchy {
                o.debris = true;
                // (marks the cover for the drawing: ice shows through it in places)
                o.rub = 1.0;
                // melting unevenly under the stones, its surface is hummocky (a few metres)
                let hum = fbm(x / 0.07, y / 0.07, c.sd + 2903.0, 3) - 0.5;
                o.surf += 0.008 * hum * smoothc(0.0, 0.1, p.de);
                (o.lo, o.hi) = (o.surf, o.surf);
            }
        }
        // debris bands below glacier junctions
        for &q in &c.mindex[t] {
            let m = &c.medials[q as usize];
            for s in m.windows(2) {
                let (a, b) = (s[0], s[1]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l2 = dx * dx + dy * dy;
                let tt = if l2 > 0.0 {
                    (((x - a[0]) * dx + (y - a[1]) * dy) / l2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                if hypot(x - a[0] - dx * tt, y - a[1] - dy * tt) < 0.01 {
                    o.debris = true;
                }
            }
        }
    } else {
        let lo0 = o.lo;
        // lateral moraines: a rubble ridge just outside the melting tongue, higher for a
        // glacier carrying more rubble, widest on the outside of bends, none high on the walls
        if let Some((p, d, side, li)) = near
            && p.def <= 1.2
            && p.load >= 0.05
        {
            // none at the top: from the snow line down
            let low = smoothc(0.2, -2.0, p.def);
            let s_ext = p.s - p.th * convex(p.def) * (d / p.wd).min(1.0).powi(2);
            // read on the smooth ground (the 100 m surface, cut like the cell): the 20 m bumps
            // would break the ridge into chunks
            let rise = height(g, x, y) + (e1 - e) - s_ext;
            if rise > -0.001 || d > p.wd {
                let (ex, ey) = grad(g, x, y, 0.04);
                let dm = (rise.max(0.0) / hypot(ex, ey).max(0.08)).max(d - p.wd) / 0.02;
                let bend = 1.0
                    + smoothc(0.15, 0.7, p.turn.abs())
                        * if side * p.turn < 0.0 { 1.1 } else { -0.35 };
                // (wide and low: a ridge, not a wall; none piled on a steep wall, only rubble)
                let wm = (2.0 + 2.6 * p.load) * bend.max(0.6);
                let slope = hypot(ex, ey);
                let u = (dm - 0.5 - wm) / wm;
                if u.abs() < 1.0 {
                    let hm = (4.0 + 14.0 * p.load)
                        * smoothc(1.0, 0.45, slope)
                        * bend
                        * (0.8 + 0.4 * h2(li as f64, 7.0, c.sd + 863.0))
                        / 1000.0;
                    // a rounded crest with feet that meet the ground smoothly
                    let add = 1.3 * hm * (1.0 - u * u).powi(2) * smoothc(0.13, 0.04, rise);
                    if add > 0.0 {
                        o.lo = o.lo.max(e1 + add);
                    }
                }
                // a big turn: the ice pushes the land up outside it into one big ridge, an older
                // lower one behind, broken here and there (user, 11 Dec)
                let big =
                    smoothc(0.1, 0.42, p.bend.abs()) * if side * p.bend < 0.0 { 1.0 } else { 0.0 };
                if big > 0.0 {
                    let hb = 0.095
                        * big
                        * (0.6 + 0.4 * p.load)
                        * (p.wd / 0.35).min(1.0)
                        * (0.7 + 0.6 * fbm(x / 0.35, y / 0.35, c.sd + 865.0, 2))
                        * (0.25
                            + 0.75 * smoothc(0.28, 0.36, fbm(x / 0.5, y / 0.5, c.sd + 866.0, 2)))
                        * smoothc(1.2, 0.6, slope);
                    let x0 = dm * 0.02 + 0.03 * (fbm(x / 0.2, y / 0.2, c.sd + 867.0, 2) - 0.5);
                    let crest = 0.07 + 0.08 * big;
                    let out = 0.16 + 0.24 * big;
                    let ridge = |x0: f64, c0: f64, w: f64| {
                        if x0 < c0 {
                            smoothc(0.0, c0, x0)
                        } else {
                            smoothc(c0 + w, c0, x0)
                        }
                    };
                    let add = hb
                        * ridge(x0, crest, out - crest)
                            .max(0.45 * ridge(x0 - 0.16 * big, 0.08, 0.14));
                    if add > 0.001 {
                        o.lo = o.lo.max(e1 + add);
                        // (its old outer side has grown over)
                        pushed = x0 > crest * (0.9 + fbm(x / 0.1, y / 0.1, c.sd + 868.0, 2));
                        o.push = add;
                        if !pushed {
                            rub = rub.max(big.sqrt() * smoothc(0.0, 0.012, add));
                        }
                    }
                }
                // the rubble the ice left on its walls as it thinned: on the walls only; on
                // open, flat ground beside a tongue there is no wall to leave it on, only the
                // ragged strip at the ice's edge (user, 20 Dec: wide rubble strips beside a
                // tongue on a coastal plain made no sense)
                let strip = 2.0 + 4.0 * fbm(x / 0.15, y / 0.15, c.sd + 864.0, 2);
                let wall = smoothc(0.08, 0.25, slope);
                if dm < strip && rise < 0.06 && slope < 1.3 {
                    rub = rub.max(0.4 * low);
                } else if slope < 1.3 && !pushed {
                    rub = rub.max(0.3 * low * wall * smoothc(0.3, 0.05, d - p.wd));
                }
                o.moraine = rub > 0.7 * fbm(x / 0.1, y / 0.1, c.sd + 869.0, 3);
            }
        }
        let lo1 = o.lo;
        // terminal moraines: an arc beyond the snout
        for &q in &c.sindex[t] {
            let s = &c.snouts[q as usize];
            let (dx, dy) = (x - s.x, y - s.y);
            let d = hypot(dx, dy);
            if d <= s.r || d >= s.r * 1.4 || (dx * s.dx + dy * s.dy) / d.max(1e-9) < -0.25 {
                continue;
            }
            let u = (d - 1.2 * s.r) / (0.2 * s.r);
            let add = 1.3 * s.h * (1.0 - u * u).powi(2);
            o.lo = o.lo.max(e1 + add);
            if add > 0.0015 {
                rub = rub.max(0.8);
            }
        }
        side_only = lo1 > lo0 && o.lo <= lo1;
        // firn and snow fields where the snow outlasts the summer (not on steep rock); a dome
        // where the firn is broad
        if temp(g, x, y, eb) < 4.0 {
            let dd = c.deficit(g, x, y, eb);
            let (ex, ey) = grad(g, x, y, 0.04);
            let s = hypot(ex, ey);
            let asp = field(g, &c.asp, x, y).max(0.0);
            let holds = dd > 0.0
                && s < 0.6 + 0.55 * smoothc(0.0, 8.0, dd) + 0.4 * asp * smoothc(0.5, 3.0, dd)
                // rock ribs and nunataks stand out of the firn (Atlas)
                && bare < 0.5;
            // a thaw lake keeps its open water (placed where the summer melts it)
            if holds && o.pond.is_none() {
                o.ice = 1;
                o.lo = o.lo.max(e1 + dome_at(c, g, x, y));
            }
        }
    }
    if o.ice == 0 && o.lo > e1 + 0.0015 && !side_only && !o.drained && o.pond.is_none() {
        o.moraine = true;
        rub = rub.max(0.6);
    }
    if o.moraine {
        o.rub = rub;
    }
    // the arcs of the longer glacier: grown over, so no rubble shows
    if o.ice == 0 && o.pond.is_none() {
        for &q in &c.oindex[t] {
            let m = &c.olds[q as usize];
            let (dx, dy) = (x - m.x, y - m.y);
            let d = hypot(dx, dy);
            // (its arms die out up the valley)
            let arm = smoothc(0.0, 0.45, (dx * m.dx + dy * m.dy) / d.max(1e-9));
            let s = c.sd + m.id * 3.0;
            let wob = 0.14 * (fbm(x / 0.3, y / 0.3, s + 1870.0, 3) - 0.5);
            let u = (d + wob - m.r) / m.w;
            if arm <= 0.0 || u.abs() >= 1.0 {
                continue;
            }
            let (ex, ey) = grad(g, x, y, 0.06);
            let worn = 0.5 + fbm(x / 0.2, y / 0.2, s + 1871.0, 2);
            let add = m.h
                * (1.0 - u * u).powi(2)
                * arm
                * worn.min(1.2)
                * smoothc(0.7, 0.3, hypot(ex, ey));
            if add > 0.0005 {
                let add = add * smoothc(0.012, 0.06, stream());
                o.lo = o.lo.max(e1 + add);
            }
        }
    }
    // ice-wedge polygons on flat permafrost (and drained floors)
    if o.ice == 0 && o.pond.is_none() {
        let pf = lowland(g, x, y) * smoothc(-1.0, -3.0, temp(g, x, y, e1));
        if pf > 0.4 {
            let (ex, ey) = grad(g, x, y, 0.05);
            if hypot(ex, ey) < 0.04 && (o.drained || fbm(x / 0.4, y / 0.4, c.sd + 850.0, 3) > 0.42)
            {
                o.polygons = true;
            }
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use crate::worldgen::detail::{self, Area};
    use crate::worldgen::tile::{CELLS, DRY, LAKE};
    use crate::worldgen::{biomes, global, landforms, rivers, world};

    /// A cold volcano land with a frozen lake that both faults cut up.
    const CODE: &str = "G8_S40_R4_T18_P900_C1_W2_Arift_D0.6_Y0.5";

    /// A high lake is open water or ice as a whole, never ice in blocks on open water (27 Dec:
    /// the rule was read point by point, and the hollows' ponds flooded the ice).
    #[test]
    fn a_lake_is_open_or_frozen_as_a_whole() {
        let ws = world::WorldSettings::parse(CODE).unwrap();
        let sd = ws.seed * 101.0;
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let g = global::build(&w, ws.size_km, sd, global::Fabric::Strike);
        let mut net = rivers::trace(&g, sd);
        let lf = landforms::place(&g, &mut net, sd);
        let (n, per) = (g.n, CELLS / 10);
        let mut seen = vec![false; n * n];
        let mut frozen = 0;
        for start in 0..n * n {
            if g.lake[start] == 0 || seen[start] {
                continue;
            }
            let mut lake = vec![start];
            seen[start] = true;
            let mut at = 0;
            while at < lake.len() {
                let k = lake[at];
                at += 1;
                for k2 in [k - 1, k + 1, k - n, k + n] {
                    if g.lake[k2] != 0 && !seen[k2] {
                        seen[k2] = true;
                        lake.push(k2);
                    }
                }
            }
            let snow = |&k: &usize| {
                let at = |v: usize| (v as f64 + 0.5) * g.m / 1000.0;
                lf.cold
                    .deficit(&g, at(k % n), at(k / n), f64::from(g.lake_level[k]))
                    > 0.0
            };
            // (a lake with no snow over it at all is plain open water)
            if !lake.iter().any(snow) {
                continue;
            }
            let ice = lf.cold.iced[start] != 0;
            frozen += 1;
            // the lake's tiles as they are drawn, two tiles more all round
            let km = |v: usize| v / 10;
            let (i0, i1) = (
                lake.iter().map(|k| k % n).min().unwrap(),
                lake.iter().map(|k| k % n).max().unwrap(),
            );
            let (j0, j1) = (
                lake.iter().map(|k| k / n).min().unwrap(),
                lake.iter().map(|k| k / n).max().unwrap(),
            );
            let (x0, y0) = (km(i0).saturating_sub(2), km(j0).saturating_sub(2));
            let (x1, y1) = ((km(i1) + 3).min(net.nt), (km(j1) + 3).min(net.nt));
            let blk = Area {
                cx0: x0 * CELLS,
                cy0: y0 * CELLS,
                nx: (x1 - x0) * CELLS,
                ny: (y1 - y0) * CELLS,
            };
            let sheet = detail::build(&g, &net, &lf, blk, sd);
            for &k in &lake {
                // (well inside: the shore wanders by a few cells)
                let inside = [k - 1, k + 1, k - n, k + n]
                    .iter()
                    .all(|&k2| g.lake[k2] != 0);
                if !inside {
                    continue;
                }
                let (cx, cy) = ((k % n) * per + per / 2, (k / n) * per + per / 2);
                let c = sheet.at(cx, cy).unwrap();
                assert!(
                    (c.ice > 0) == ice && c.water == if ice { DRY } else { LAKE },
                    "{CODE}: the lake at cell ({cx}, {cy}) is part ice, part water"
                );
            }
        }
        assert!(frozen > 0, "{CODE}: no frozen lake to check");
    }
}
