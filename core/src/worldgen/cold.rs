//! Cold features (M1 step 2c-4a): glaciers in their troughs with their moraines, cirques with
//! tarns, and the permafrost lowland's thaw lakes, drained basins, pingos and ice-wedge polygons.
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
//! cut after them (in `tile`), so no stream is blocked. A tarn or thaw lake is kept clear of
//! every stream and holds its water behind a bank at least half a metre above it; a meltwater
//! lake is crossed by its stream and stands at the level the stream leaves it.

use super::global::{Global, cubic};
use super::js::{atan2, cos, hypot, sin, smoothc};
use super::landforms::stream_distance;
use super::noise::{fbm, h2};
use super::rivers::{self, Network, RPoint};
use super::world::priority_flood;

/// Basin kinds.
pub const TARN: u8 = 0;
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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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
    /// Outwash gravel half-width below a snout, km (0: none).
    pub ow: f64,
    /// The ice breaks into seracs here.
    pub serac: bool,
    /// Today's ice surface on the line, km (eased to the trunk's at a junction, never rising
    /// downstream), and the distance down the tongue to its snout, km.
    pub s: f64,
    pub de: f64,
    /// How open the ground beside the tongue is (0 walled in, 1 open on both sides): a snout
    /// spreads into a lobe only where it can.
    pub op: f64,
}

pub struct ILine {
    pub pts: Vec<IPoint>,
}

/// A glacier's end: the terminal moraine arc around it.
pub struct Snout {
    pub x: f64,
    pub y: f64,
    /// Downstream direction (unit), arc radius km, moraine height km.
    pub dx: f64,
    pub dy: f64,
    pub r: f64,
    pub h: f64,
}

/// A cirque: a bowl under a peak, open to the north.
pub struct Cirque {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    /// Peak height and floor height, km.
    pub pk: f64,
    pub fl: f64,
    pub id: f64,
}

/// A tarn, thaw lake, drained basin or meltwater lake: an ellipse with a flat level.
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
}

pub struct Cold {
    pub lines: Vec<ILine>,
    pub snouts: Vec<Snout>,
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
    sd: f64,
    nt: usize,
    lindex: Vec<Vec<u32>>,
    mindex: Vec<Vec<u32>>,
    sindex: Vec<Vec<u32>>,
    cindex: Vec<Vec<u32>>,
    bindex: Vec<Vec<u32>>,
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
    pub debris: bool,
    /// On the outwash gravel below a snout.
    pub outwash: bool,
    /// In a tarn, thaw lake or meltwater lake: its level.
    pub pond: Option<f64>,
    /// On a drained basin floor; on ice-wedge polygon ground.
    pub drained: bool,
    pub polygons: bool,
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
/// The convex front: the ice thins to nothing over its last stretch, km.
const FRONT_L: f64 = 0.2;
/// How much faster today's ice melts outside the last cold age's glaciers (world sheet `ice`),
/// °C: today's glaciers stay inside the old ones.
const OUTSIDE_OLD: f64 = 3.0;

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

/// The last cold age's ice thickness from its flux, km (today's law, without the snout cut).
fn old_thick(fp: f64) -> f64 {
    (4.0 + 3.2 * (fp / C20).powf(0.35)).min(150.0) / 1000.0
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
    let end = smoothc(SNOUT_L, 0.0, p.de);
    let op = smoothc(0.4, 0.9, p.op);
    r * (1.0 + end * (SNOUT_LOBE * op - 0.3 * (1.0 - op)))
}

impl Cold {
    pub fn none(nt: usize) -> Cold {
        Cold {
            lines: Vec::new(),
            snouts: Vec::new(),
            medials: Vec::new(),
            cirques: Vec::new(),
            basins: Vec::new(),
            hol: Vec::new(),
            asp: Vec::new(),
            dome: Vec::new(),
            ice_g: Vec::new(),
            trough_g: Vec::new(),
            ice_d: Vec::new(),
            sd: 0.0,
            nt,
            lindex: vec![Vec::new(); nt * nt],
            mindex: vec![Vec::new(); nt * nt],
            sindex: vec![Vec::new(); nt * nt],
            cindex: vec![Vec::new(); nt * nt],
            bindex: vec![Vec::new(); nt * nt],
        }
    }

    fn tile(&self, x: f64, y: f64) -> usize {
        let ti = (x.max(0.0) as usize).min(self.nt - 1);
        let tj = (y.max(0.0) as usize).min(self.nt - 1);
        tj * self.nt + ti
    }

    /// The snow line's lead at a point: positive where snow outlasts the summer (°C).
    fn deficit(&self, g: &Global, x: f64, y: f64, e: f64) -> f64 {
        if self.hol.is_empty() {
            return -99.0;
        }
        let p = field(g, &g.p, x, y);
        // prototype eLxy: -4.5 °C, far colder on cold lowlands (no glaciers on continental
        // plains), colder in dry lands, warmer on shaded slopes, a broad regional swing
        let line = -4.5 - 14.0 * lowland(g, x, y) - 5.0 * smoothc(1500.0, 300.0, p)
            + 1.1 * field(g, &self.asp, x, y)
            + 3.6 * (fbm(x / 2.1, y / 2.1, self.sd + 801.0, 2) - 0.5);
        // hollows hold more snow
        let hol = (field(g, &self.hol, x, y) / 0.03).clamp(-0.6, 1.0);
        line + 2.0 * hol - temp(g, x, y, e)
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

    /// Snouts, cirques, tarns, thaw lakes, drained basins, pingos, meltwater lakes, medial
    /// moraines.
    pub fn counts(&self) -> [usize; 8] {
        let n = |k: u8| self.basins.iter().filter(|b| b.kind == k).count();
        let pingos = self.basins.iter().filter(|b| b.pingo > 0.0).count();
        [
            self.snouts.len(),
            self.cirques.len(),
            n(TARN),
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

/// A lake under firn: the snow outlasts the summer at its level (the ice lies flat at the
/// basin's rim).
pub fn frozen(c: &Cold, g: &Global, x: f64, y: f64, level: f64) -> bool {
    if c.hol.is_empty() {
        return false;
    }
    // a tongue reaching a lake ends in it (a calving front, the meltwater lake open beyond);
    // only where the snow outlasts the summer at its level does the ice cover it
    c.deficit(g, x, y, level) > 0.0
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

    // ---- the ice fluxes down the drainage, from the highest cell (Atlas `iceFlux`) ----
    // today's, and the last cold age's with a colder snow line; also the highest source each
    // glacier comes from and the largest flux upstream
    let mut order: Vec<usize> = (0..nn).filter(|&k| g.sea[k] == 0).collect();
    order.sort_by(|&a, &b| g.e[b].total_cmp(&g.e[a]).then(a.cmp(&b)));
    let cell_a = gk * gk;
    let route = |cool: f64, outside: f64| {
        let mut f = vec![0f64; nn];
        let mut top = vec![f64::MIN; nn];
        let mut peak = vec![0f64; nn];
        // distance run below the snow line along the biggest feeder, km, and that feeder's flux
        let mut run = vec![0f64; nn];
        let mut best = vec![0f64; nn];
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
            // a glacier ends a little below its snow line, further the more ice it carries
            if run[k] > run_max(peak[k]) {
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
        (f, top, peak)
    };
    let (ft, top, peak) = route(0.0, OUTSIDE_OLD);
    let (fp, _, _) = route(PAST_COOL, 0.0);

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
            pts[i].th = p.th.min((0.7 * room).max(0.004));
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
                l[i].th *= smoothc(0.0, FRONT_L, de).powf(0.5).max(0.15);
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
        let lake = h2(si as f64, 3.0, sd + 861.0) < 0.45 && hypot(gx, gy) < 0.3;
        let (cx, cy, rl) = if lake {
            (x0 + dx * wdk * 0.8, y0 + dy * wdk * 0.8, wdk * 0.85)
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
                b: rl * 0.85,
                ang: atan2(dy, dx),
                level: pt(out).z,
                pingo: 0.0,
            });
            let rb = rl * 1.5;
            mark(&mut c.bindex, nt, q, [cx - rb, cy - rb, cx + rb, cy + rb]);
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
            let e = p.wt.max(reach(p) + 0.2).max(p.ow) + 0.02;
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

    // ---- cirques under cold peaks, open to the north, with tarns ----
    let land = |x: f64, y: f64| x > 0.6 && y > 0.6 && x < size - 0.6 && y < size - 0.6;
    let rad = (0.8 / gk).round() as i64;
    let mut cand: Vec<(f64, usize)> = Vec::new();
    for j in 0..n as i64 {
        for i in 0..n as i64 {
            let k = (j as usize) * n + i as usize;
            if g.sea[k] != 0 || g.lake[k] != 0 {
                continue;
            }
            let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
            let tpk = temp(g, x, y, e64[k]);
            let k_c = smoothc(3.0, -1.0, tpk) * smoothc(0.3, 0.7, field(g, &g.relief, x, y));
            if k_c < 0.1 || !land(x, y) {
                continue;
            }
            let mut top = true;
            'p: for b in (j - rad).max(0)..=(j + rad).min(n as i64 - 1) {
                for a in (i - rad).max(0)..=(i + rad).min(n as i64 - 1) {
                    if g.e[b as usize * n + a as usize] > g.e[k] {
                        top = false;
                        break 'p;
                    }
                }
            }
            if top {
                cand.push((k_c, k));
            }
        }
    }
    for (k_c, k) in cand {
        let (px, py) = (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
        let id = c.cirques.len() as f64;
        let hh = h2(px * 7.1, py * 3.3, sd + 810.0);
        if hh > 0.3 + 0.7 * k_c {
            continue;
        }
        let r = 0.3 + 0.25 * h2(px, py, sd + 811.0);
        let cx = px + (h2(px, py, sd + 812.0) - 0.5) * 0.15;
        let cy = py - r * 0.75;
        let relief = field(g, &g.relief, px, py);
        let pk = e64[k];
        // the bowl opens to the north: its floor is never below the lowest ground of its
        // northern lip, so it drains out that way and is not a pit
        let mut lip = f64::MAX;
        for s in 0..9 {
            let t = -std::f64::consts::PI * (0.15 + 0.7 * s as f64 / 8.0);
            lip = lip.min(height(
                g,
                cx + 1.3 * r * cos(t),
                cy + 1.3 * r * 0.55f64.recip() * sin(t),
            ));
        }
        let fl = (pk - relief * 0.4 * k_c).max(lip + 0.004);
        if pk - fl < 0.08 || pk - lip < 0.15 {
            continue;
        }
        if stream_distance(net, cx, cy, 1.0) < r * 1.3
            || water_near(g, cx, cy, r * 1.3)
            || c.cirques
                .iter()
                .any(|o| hypot(o.x - cx, o.y - cy) < o.r + r)
        {
            continue;
        }
        let q = c.cirques.len() as u32;
        c.cirques.push(Cirque {
            x: cx,
            y: cy,
            r,
            pk,
            fl,
            id,
        });
        let rb = r * 2.0;
        mark(&mut c.cindex, nt, q, [cx - rb, cy - rb, cx + rb, cy + rb]);
        // a tarn in the floor, below the lowest point of its rim
        let ci = c.cirques.last().unwrap();
        let (tx, ty) = (cx, cy + r * 0.1);
        let a = r * 0.28 * (1.0 + 0.4 * h2(px, py, sd + 813.0));
        let b = r * 0.2;
        let ang = h2(px, py, sd + 814.0) * std::f64::consts::PI;
        let mut rim = f64::MAX;
        for s in 0..16 {
            let t = s as f64 / 16.0 * std::f64::consts::TAU;
            let (u, v) = (1.1 * a * cos(t), 1.1 * b * sin(t));
            let (x, y) = (
                tx + u * cos(ang) - v * sin(ang),
                ty + u * sin(ang) + v * cos(ang),
            );
            let e0 = height(g, x, y);
            rim = rim.min(cut(bowl(ci, x, y, sd), e0));
        }
        // a cirque still holding ice has no tarn
        let level = rim - 0.0008;
        if at(&c, g, tx, ty, level, f64::MIN, 0.0).ice > 0
            || at(&c, g, tx, ty, height(g, tx, ty), f64::MIN, 0.0).ice > 0
        {
            continue;
        }
        let q = c.basins.len() as u32;
        c.basins.push(Basin {
            kind: TARN,
            x: tx,
            y: ty,
            a,
            b,
            ang,
            level,
            pingo: 0.0,
        });
        let rb = a * 1.5;
        mark(&mut c.bindex, nt, q, [tx - rb, ty - rb, tx + rb, ty + rb]);
    }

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
    c.ice_d = dist.iter().map(|&v| v.clamp(-0.15, 9.0) as f32).collect();

    // ---- thaw lakes on flat permafrost, aligned on one axis; some drained, with pingos ----
    let axis = h2(1.0, 2.0, sd + 820.0) * std::f64::consts::PI;
    let l = 0.45;
    let m = (size / l).ceil() as i64;
    for q in 0..m * m {
        let (i, j) = ((q % m) as f64, (q / m) as f64);
        let x = (i + h2(i, j, sd + 821.0)) * l;
        let y = (j + h2(i, j, sd + 822.0)) * l;
        if !land(x, y) {
            continue;
        }
        let pf = smoothc(-1.5, -5.0, temp(g, x, y, height(g, x, y)))
            * smoothc(0.6, 0.25, field(g, &g.relief, x, y));
        let (ex, ey) = grad(g, x, y, 0.1);
        if pf < 0.4 || hypot(ex, ey) > 0.02 || h2(i, j, sd + 823.0) > 0.6 * pf {
            continue;
        }
        let hs = h2(i, j, sd + 824.0);
        let a = 0.06 + 0.2 * hs * hs;
        let b = a * (0.45 + 0.25 * h2(i, j, sd + 825.0));
        let ang = axis + 0.3 * (h2(i, j, sd + 826.0) - 0.5);
        // none under today's ice or firn, nor at its edge
        let iced = (0..9).any(|s| {
            let (u, v) = if s == 8 {
                (x, y)
            } else {
                let t = s as f64 / 8.0 * std::f64::consts::TAU;
                (x + (a + 0.12) * cos(t), y + (a + 0.12) * sin(t))
            };
            c.ice_dist(g, u, v) < 0.08 || frozen(&c, g, u, v, height(g, u, v))
        });
        if iced
            || stream_distance(net, x, y, 1.0) < 0.04 + 1.0 * a
            || water_near(g, x, y, a + 0.12)
            || c.basins
                .iter()
                .rev()
                .take(400)
                .any(|o| hypot(o.x - x, o.y - y) < 1.1 * (o.a + a))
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
        let drained = h2(i, j, sd + 827.0) < 0.35;
        let pingo = if drained && h2(i, j, sd + 828.0) < 0.45 {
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
        });
        let rb = a * 1.5;
        mark(&mut c.bindex, nt, q, [x - rb, y - rb, x + rb, y + rb]);
    }
    c
}

/// A cirque's bowl surface at a point, km, and how fully it replaces the ground (it fades out
/// at the rim); None outside it.
fn bowl(ci: &Cirque, x: f64, y: f64, sd: f64) -> Option<(f64, f64)> {
    let (dx, dy) = (x - ci.x, y - ci.y);
    if dx.abs() > ci.r * 1.5 || dy.abs() > ci.r * 2.4 {
        return None;
    }
    // stretched to the north (open side), a wavy rim
    let d = hypot(dx, if dy < 0.0 { dy * 0.55 } else { dy }) / ci.r
        * (1.0
            + 0.45 * (fbm(atan2(dy, dx) * 1.6 + ci.id, 3.0, sd + 830.0, 3) - 0.5)
            + 0.2 * (fbm(x / 0.09, y / 0.09, sd + 831.0, 2) - 0.5));
    if d > 1.25 {
        return None;
    }
    let tg = ci.fl
        + (ci.pk - ci.fl) * d.powf(2.4)
        + 0.008 * (fbm(x / 0.1, y / 0.1, sd + 832.0, 2) - 0.5);
    Some((tg, smoothc(1.25, 0.95, d)))
}

/// The ground e cut by a bowl.
fn cut(b: Option<(f64, f64)>, e: f64) -> f64 {
    match b {
        Some((tg, k)) if tg < e => e + (tg - e) * k,
        _ => e,
    }
}

/// The cold features at a point with ground height e (km, after the valleys). `keep` is the
/// lowest level a trough may cut to there (a lake's level nearby), km.
/// `bare`: bare rock of the rugged mountains there (0 to 1): arêtes, horns and knife-edge crests
/// are too steep to hold snow.
pub fn at(c: &Cold, g: &Global, x: f64, y: f64, e: f64, keep: f64, bare: f64) -> CAt {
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
        o.hi = o.hi.min(cut(bowl(ci, x, y, c.sd), e));
    }
    // ---- the ice lines: troughs cut, today's tongues read ----
    // (Atlas `stampU`: a flat floor over 0.3 of the half-width, walls steepening to the old
    // ground; today's surface: a weighted mean of the centreline levels around, slightly convex)
    let (mut sw, mut ww) = (0.0, 0.0);
    let (mut un, mut serac, mut rn) = (9.0f64, false, 0.0);
    // the nearest tongue point for the moraines: (point, distance, side, line)
    let mut near: Option<(IPoint, f64, f64, usize)> = None;
    // the trough: its floor level from the line points nearest the point, weighted
    // e^(-(d - dmin) / 5 m) over all lines (never the lowest segment in reach: on a steep
    // valley the floor a little downstream lies far lower, and would cut the whole valley
    // side), its shape from the nearest one
    let (mut fw, mut fs) = (0.0, 0.0);
    let mut tn: Option<(f64, f64, f64, f64)> = None; // (d, wt, kt, fp)
    for &li in &c.lindex[t] {
        let p = &c.lines[li as usize].pts;
        for s in 0..p.len() - 1 {
            let (a, b) = (p[s], p[s + 1]);
            let ext = a.wt.max(reach(&a) + 0.2).max(a.ow) + 0.02;
            if x < a.x.min(b.x) - ext
                || x > a.x.max(b.x) + ext
                || y < a.y.min(b.y) - ext
                || y > a.y.max(b.y) + ext
            {
                continue;
            }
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
            let (wt, kt) = (lerp(a.wt, b.wt), lerp(a.kt, b.kt));
            if kt > 0.0 && d < wt {
                let d0 = tn.map_or(d, |q| q.0.min(d));
                if let Some(q) = tn
                    && d < q.0
                {
                    // a nearer point: the weights so far shrink
                    let k = ((d - q.0) / 0.005).exp();
                    fw *= k;
                    fs *= k;
                }
                let w = (-(d - d0) / 0.005).exp() * l2.sqrt();
                fw += w;
                fs += w * z;
                if tn.is_none_or(|q| d < q.0) {
                    tn = Some((d, wt, kt, lerp(a.fp, b.fp)));
                }
            }
            let ow = lerp(a.ow, b.ow);
            if ow > 0.0 && d < ow {
                o.outwash = true;
            }
            if a.th <= 0.0 || b.th <= 0.0 {
                continue;
            }
            let th = lerp(a.th, b.th);
            let sf = lerp(a.s, b.s);
            let rr = lerp(reach(&a), reach(&b));
            if d < rr {
                let u = d / rr;
                // the bigger glacier rules where two meet
                let w = ((1.0 - u * u).powi(2) + 0.02) * (th + 0.005);
                // across: nearly flat where the snow builds it, convex where it melts (the
                // tongue stands above its edges; Atlas "slightly convex", stronger below the
                // snow line)
                sw += w * (sf - th * convex(lerp(a.def, b.def)) * u * u);
                ww += w;
                if u < un {
                    un = u;
                    rn = rr;
                    serac = (a.serac || b.serac) && u < 0.6;
                }
            }
            if d < rr + 0.2 && near.is_none_or(|n| d < n.1) {
                let mut q = a;
                (q.z, q.wd, q.th, q.s) = (z, rr, th, sf);
                q.def = lerp(a.def, b.def);
                q.load = lerp(a.load, b.load);
                q.turn = lerp(a.turn, b.turn);
                let side = dx * (y - a.y) - dy * (x - a.x);
                near = Some((q, d, side, li as usize));
            }
        }
    }
    if let Some((d, wt, kt, fp)) = tn
        && fw > 0.0
    {
        let fl = (fs / fw + 0.001).max(keep + 0.0005);
        if e > fl {
            let u = ((d / wt - 0.3) / 0.7).max(0.0);
            // no deeper than the old ice could carve (about 0.6 of its thickness): a small old
            // glacier leaves a shallow trough, not a trench
            let deep = (e - fl).min(0.6 * old_thick(fp));
            let tg = e - deep * (1.0 - u.powf(2.2).min(1.0));
            o.hi = o.hi.min(e + kt * (tg - e));
        }
    }
    let e1 = e.min(o.hi);
    // tarns, thaw lakes and meltwater lakes: water inside, a bank around; drained floors and
    // pingos
    for &q in &c.bindex[t] {
        let b = &c.basins[q as usize];
        let (dx, dy) = (x - b.x, y - b.y);
        let u = (dx * cos(b.ang) + dy * sin(b.ang)) / b.a;
        let v = (-dx * sin(b.ang) + dy * cos(b.ang)) / b.b;
        let wob = if b.kind == THAW || b.kind == DRAINED {
            0.1
        } else {
            0.15
        };
        let d = hypot(u, v) * (1.0 + wob * (fbm(x / 0.04, y / 0.04, c.sd + 840.0, 2) - 0.5));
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
    if ww > 0.0 && e1 <= sw / ww + 0.002 + if un < 0.6 { 0.014 } else { 0.0 } {
        // where no wall stops it, the ice thins to nothing at the end of its reach
        // ice thins to its margin like a plastic sheet: at most √(2 τ x / ρ g) thick at x from
        // its edge (about 20 m at 20 m, 50 m at 100 m in), so a lobe on open ground ends in a
        // convex front, never a cliff
        let xm = ((1.0 - un) * rn).max(0.0);
        let h = (sw / ww - e1).max(0.0).min((MARGIN_K * xm).sqrt());
        o.surf = e1 + h + dome_at(c, g, x, y);
        o.ice = if serac { 2 } else { 1 };
        o.lo = o.lo.max(o.surf);
        o.pond = None;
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
        // lateral moraines: a sharp rubble ridge just outside the melting tongue, higher for a
        // glacier carrying more rubble, widest on the outside of bends, none high on the walls
        if let Some((p, d, side, li)) = near
            && p.def <= 1.2
            && p.load >= 0.05
        {
            let s_ext = p.s - p.th * convex(p.def) * (d / p.wd).min(1.0).powi(2);
            // read on the smooth ground (the 100 m surface, cut like the cell): the 20 m bumps
            // would break the ridge into chunks
            let rise = height(g, x, y) + (e1 - e) - s_ext;
            if rise > -0.001 {
                let (ex, ey) = grad(g, x, y, 0.04);
                let dm = (rise.max(0.0) / hypot(ex, ey).max(0.08)).max(d - p.wd) / 0.02;
                let bend = 1.0
                    + smoothc(0.15, 0.7, p.turn.abs())
                        * if side * p.turn < 0.0 { 1.1 } else { -0.35 };
                let wm = (0.8 + 2.6 * p.load) * bend.max(0.6);
                let u = (dm - 0.5 - wm) / wm;
                if u.abs() < 1.0 {
                    let hm = (3.0 + 30.0 * p.load)
                        * bend
                        * (0.8 + 0.4 * h2(li as f64, 7.0, c.sd + 863.0))
                        / 1000.0;
                    // a rounded crest with feet that meet the ground smoothly
                    let add = 1.3 * hm * (1.0 - u * u).powi(2) * smoothc(0.13, 0.04, rise);
                    if add > 0.0 {
                        o.lo = o.lo.max(e1 + add);
                    }
                }
            }
        }
        // terminal moraines: an arc beyond the snout
        for &q in &c.sindex[t] {
            let s = &c.snouts[q as usize];
            let (dx, dy) = (x - s.x, y - s.y);
            let d = hypot(dx, dy);
            if d <= s.r || d >= s.r * 1.4 || (dx * s.dx + dy * s.dy) / d.max(1e-9) < -0.25 {
                continue;
            }
            let u = (d - 1.2 * s.r) / (0.2 * s.r);
            o.lo = o.lo.max(e1 + 1.3 * s.h * (1.0 - u * u).powi(2));
        }
        // firn and snow fields where the snow outlasts the summer (not on steep rock); a dome
        // where the firn is broad
        if temp(g, x, y, e1) < 4.0 {
            let dd = c.deficit(g, x, y, e1);
            let (ex, ey) = grad(g, x, y, 0.04);
            let s = hypot(ex, ey);
            let asp = field(g, &c.asp, x, y).max(0.0);
            let holds = dd > 0.0
                && s < 0.6 + 0.55 * smoothc(0.0, 8.0, dd) + 0.4 * asp * smoothc(0.5, 3.0, dd)
                // rock ribs and nunataks stand out of the firn (Atlas)
                && bare < 0.45 + 0.1 * (fbm(x / 0.08, y / 0.08, c.sd + 870.0, 2) - 0.5);
            // a tarn or thaw lake keeps its open water (placed where the summer melts it)
            if holds && o.pond.is_none() {
                o.ice = 1;
                o.lo = o.lo.max(e1 + dome_at(c, g, x, y));
            }
        }
    }
    if o.ice == 0 && o.lo > e1 + 0.0015 && !o.drained && o.pond.is_none() {
        o.moraine = true;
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

/// Small tarns in the high hollows of crystalline mountains whose tops were cold enough for the
/// glaciers of the last cold age (2c-4i, Atlas ~3676: worn mid-mountains, and rugged ones at
/// 0.6): in hollows 2 to 14 m deep on gentle ground in the upper half of the relief, more on
/// shaded slopes, kept apart (the Atlas puts 2 to 8 on a sheet, at least 550 m apart; here at
/// least 0.9 km apart). Each is an ellipse 40 to 110 m across its short axis, its water just
/// under the lowest point of the ground around it, as the cirque tarns.
pub fn mid_tarns(c: &mut Cold, g: &Global, net: &Network, ru: &super::rugged::Rugged, sd: f64) {
    if c.hol.is_empty() {
        return;
    }
    let n = g.n;
    let gk = g.m / 1000.0;
    let nt = c.nt;
    let s = sd + 1950.0;
    let mut cand: Vec<(f64, usize)> = Vec::new();
    for k in 0..n * n {
        if g.lith[k] != super::v2::CRYSTALLINE || g.sea[k] != 0 || g.lake[k] != 0 {
            continue;
        }
        let (i, j) = (k % n, k / n);
        let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
        let (mid, _, hr, rel) = ru.mid_at(g, x, y);
        let tk0 = mid.max(0.6 * ru.strength(g, x, y));
        if tk0 < 0.2 || hr < 0.5 {
            continue;
        }
        // the temperature at the local top (Atlas: the sheet's 95th percentile)
        let e = f64::from(g.e[k]);
        let top = e - hr * rel + 0.95 * rel;
        let tk = tk0 * smoothc(7.0, 3.0, temp(g, x, y, top));
        let cv = f64::from(c.hol[k]);
        let (ex, ey) = grad(g, x, y, 0.1);
        let sl = hypot(ex, ey);
        if tk < 0.2 || !(0.002..=0.014).contains(&cv) || sl > 0.3 {
            continue;
        }
        let asp = f64::from(c.asp[k]).max(0.0);
        cand.push((
            cv * 1000.0 * (1.0 + 0.8 * asp) * (1.0 - sl) + 3.0 * h2(x, y, s),
            k,
        ));
    }
    if std::env::var("MID_DBG").is_ok() {
        eprintln!("mid tarns: {} candidates", cand.len());
    }
    cand.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut placed: Vec<(f64, f64)> = Vec::new();
    let mut rej = [0; 5];
    for (_, k) in cand {
        let (i, j) = (k % n, k / n);
        let (x0, y0) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
        // the hollow's lowest point near the cell
        let (mut tx, mut ty, mut lo) = (x0, y0, height(g, x0, y0));
        for rr in [0.03, 0.06] {
            for q in 0..16 {
                let t = q as f64 / 16.0 * std::f64::consts::TAU;
                let (x, y) = (x0 + rr * cos(t), y0 + rr * sin(t));
                let h = height(g, x, y);
                if h < lo {
                    (tx, ty, lo) = (x, y, h);
                }
            }
        }
        let size = n as f64 * gk;
        if placed.iter().any(|p| hypot(p.0 - tx, p.1 - ty) < 0.9)
            || tx.min(ty) < 0.6
            || tx.max(ty) > size - 0.6
        {
            rej[0] += 1;
            continue;
        }
        if c.ice_dist(g, tx, ty) < 0.3 {
            rej[1] += 1;
            continue;
        }
        if water_near(g, tx, ty, 0.25) || c.basins.iter().any(|b| hypot(b.x - tx, b.y - ty) < 0.5) {
            rej[2] += 1;
            continue;
        }
        let r = (8.0 + 14.0 * h2(tx, ty, s + 1.0)) * 0.005;
        let el = 1.0 + 0.7 * h2(tx, ty, s + 2.0);
        let (a, b) = (r * el, r);
        // in a high hollow, not on a valley floor: clear of the traced streams
        if stream_distance(net, tx, ty, a + 0.2) < a + 0.15 {
            rej[3] += 1;
            continue;
        }
        let ang = h2(tx, ty, s + 3.0) * std::f64::consts::PI;
        let mut rim = f64::MAX;
        for q in 0..16 {
            let t = q as f64 / 16.0 * std::f64::consts::TAU;
            let (u, v) = (1.1 * a * cos(t), 1.1 * b * sin(t));
            rim = rim.min(height(
                g,
                tx + u * cos(ang) - v * sin(ang),
                ty + u * sin(ang) + v * cos(ang),
            ));
        }
        // the Atlas digs a bowl 5 m deep under the hollow's floor and fills it: the water at
        // the floor's height, the ground around no more than 3 m lower (else it is a slope, not a
        // hollow; the bank holds the rest)
        if rim < lo - 0.003 {
            rej[4] += 1;
            continue;
        }
        let level = lo.min(rim) - 0.0005;
        placed.push((tx, ty));
        let q = c.basins.len() as u32;
        c.basins.push(Basin {
            kind: TARN,
            x: tx,
            y: ty,
            a,
            b,
            ang,
            level,
            pingo: 0.0,
        });
        let rb = a * 1.5;
        mark(&mut c.bindex, nt, q, [tx - rb, ty - rb, tx + rb, ty + rb]);
    }
    if std::env::var("MID_DBG").is_ok() {
        eprintln!(
            "mid tarns: {} placed: {placed:?} rejected {rej:?}",
            placed.len()
        );
    }
}
