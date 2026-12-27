//! Tiles (M1 step 2b): 1 km windows of 50 × 50 cells of 20 m, cut from the one continuous
//! terrain (design: "tiles are windows cut from it, so there are no seams").
//!
//! Every cell is a pure function of its position in the world, of the global pass and of the
//! river network: no tile reads its neighbours or decides anything for itself. A tile is only
//! the cells it covers, so two tiles always agree along their shared edge (CI checks it).
//!
//! A cell's height is:
//! 1. the 100 m surface of the global pass (smooth cubic reading);
//! 2. plus the 20 m detail the global pass cannot hold: gullies running down the slope and
//!    ribs along the strike, stronger on steep, young, hard ground, fading near rivers;
//! 3. with the rivers cut in: each channel at its water level less its depth, with banks;
//! 4. lakes keep their flat water level; the sea stays below 0.

use super::cold;
use super::cover;
use super::global::{Global, cubic};
use super::js::{farther, hypot, smoothc};
use super::landforms::{self, Landforms};
use super::near::{Segment, Water};
use super::noise::{fbm, rid, rid_free};
use super::rivers::{Network, bank};
use super::v2;
use super::valleys;

/// Cells per tile side.
pub const CELLS: usize = 50;
/// Cell size, km.
pub const CELL_KM: f64 = 0.02;

/// What water a cell holds.
pub const DRY: u8 = 0;
/// A stream narrower than a cell runs through it (brook, river under 20 m).
pub const STREAM: u8 = 1;
/// The cell is inside a river channel at least 20 m wide.
pub const RIVER: u8 = 2;
pub const LAKE: u8 = 3;
pub const SEA: u8 = 4;
/// The bed of an intermittent stream (seasonal brook or dry wash): dry most of the year.
pub const SEASONAL: u8 = 5;
/// An oxbow lake on a floodplain (2c-3): flat at its own level, which no global lake holds.
pub const OXBOW: u8 = 6;
/// A tarn or thaw lake (2c-4a): still water at its own level.
pub const POND: u8 = 7;

/// A block of cells: a tile, or any window of whole cells.
pub struct Cells {
    /// First cell, in world cells of 20 m.
    pub cx0: usize,
    pub cy0: usize,
    pub nx: usize,
    pub ny: usize,
    /// Height, km (water surface on lakes, below 0 at sea).
    pub e: Vec<f32>,
    pub water: Vec<u8>,
    /// Rock: 0 crystalline, 1 limestone, 2 soft, 3 volcanic.
    pub rock: Vec<u8>,
    /// Ground and vegetation codes (rows of ground_types.csv and vegetation_types.csv) and the
    /// vegetation density, 0 to 255 for 0 to 1 (`cover`).
    pub ground: Vec<u8>,
    pub veg: Vec<u8>,
    pub vden: Vec<u8>,
    /// Scattered trees outside forest (chance of a tree per 25 m square), 0 to 255 for 0 to 1,
    /// and the tree form (`cover::F_*`).
    pub trees: Vec<u8>,
    pub form: Vec<u8>,
    /// Forest stand (2c-5): row of forest_stands.csv, 0 where no tree grows.
    pub stand: Vec<u8>,
    /// Shrub stand (2c-5): row of shrub_stands.csv, 0 outside tundra, heath and scrub.
    pub shrub: Vec<u8>,
    /// Moraine rubble, 0 to 255: how thick it lies (2c-5).
    pub rub: Vec<u8>,
    /// Dunes (2c-4b): height in m (to 255), and 1 on a slip face plus twice (dune type + 1).
    pub dune: Vec<u8>,
    pub slip: Vec<u8>,
    /// A cap's cliff (mesas, 2c-4b): 1, drawn as a cliff whatever the 20 m slope.
    pub cliff: Vec<u8>,
    /// On a cap's cliff: the height of its top edge, km (0 elsewhere).
    pub cap: Vec<f32>,
    /// Hot coasts (2c-4e part 2): 1 mangrove, 2 mudflat, 3 reef (see `CellOut::coast`).
    pub coast: Vec<u8>,
    /// Wetlands (2c-4h): kind × 4 + part (see `wetlands`), 0 none.
    pub wet: Vec<u8>,
}

/// Tile (ti, tj): the km square from (ti, tj) km.
pub fn tile(g: &Global, net: &Network, lf: &Landforms, ti: usize, tj: usize, sd: f64) -> Cells {
    window(g, net, lf, ti * CELLS, tj * CELLS, CELLS, CELLS, sd)
}

/// Any window of whole cells, from world cell (cx0, cy0).
#[allow(clippy::too_many_arguments)]
pub fn window(
    g: &Global,
    net: &Network,
    lf: &Landforms,
    cx0: usize,
    cy0: usize,
    nx: usize,
    ny: usize,
    sd: f64,
) -> Cells {
    window_with(g, net, net, lf, cx0, cy0, nx, ny, sd, |cx, cy| {
        cell_full(g, net, lf, cx, cy, sd)
    })
}

/// A window whose cells come from `cell(cx, cy)` (a detail sheet, or `cell_full`); the cover
/// reads the water near each cell from `wnet` (the 100 m network, or the water finally drawn).
#[allow(clippy::too_many_arguments)]
pub fn window_with(
    g: &Global,
    net: &Network,
    wnet: &Network,
    lf: &Landforms,
    cx0: usize,
    cy0: usize,
    nx: usize,
    ny: usize,
    sd: f64,
    cell: impl Fn(usize, usize) -> CellOut,
) -> Cells {
    let mut c = Cells {
        cx0,
        cy0,
        nx,
        ny,
        e: vec![0.0; nx * ny],
        water: vec![DRY; nx * ny],
        rock: vec![0; nx * ny],
        ground: vec![0; nx * ny],
        veg: vec![0; nx * ny],
        vden: vec![0; nx * ny],
        trees: vec![0; nx * ny],
        form: vec![0; nx * ny],
        stand: vec![0; nx * ny],
        shrub: vec![0; nx * ny],
        rub: vec![0; nx * ny],
        dune: vec![0; nx * ny],
        slip: vec![0; nx * ny],
        cliff: vec![0; nx * ny],
        coast: vec![0; nx * ny],
        wet: vec![0; nx * ny],
        cap: vec![0.0; nx * ny],
    };
    let outs: Vec<CellOut> = (0..nx * ny)
        .map(|k| cell(cx0 + k % nx, cy0 + k / nx))
        .collect();
    // the 20 m slope of each cell, its neighbours read across the window's edge (the next
    // tile's cells), so tiles agree: near-vertical walls are bare rock (gorge walls, user 6 Dec)
    let world = net.nt * CELLS;
    let e_at = |a: i64, b: i64| -> f64 {
        if a >= 0 && b >= 0 && (a as usize) < nx && (b as usize) < ny {
            f64::from(outs[b as usize * nx + a as usize].e)
        } else {
            let cx = (cx0 as i64 + a).clamp(0, world as i64 - 1) as usize;
            let cy = (cy0 as i64 + b).clamp(0, world as i64 - 1) as usize;
            f64::from(cell(cx, cy).e)
        }
    };
    // the heights with a margin of 4 cells and their 20 m slopes, for the talus below walls
    const M: i64 = 4;
    let (px, py) = (nx as i64 + 2 * M, ny as i64 + 2 * M);
    let ep: Vec<f64> = (0..px * py).map(|q| e_at(q % px - M, q / px - M)).collect();
    let slp = |a: i64, b: i64| -> f64 {
        let (i, j) = (a + M, b + M);
        if i < 1 || j < 1 || i >= px - 1 || j >= py - 1 {
            return 0.0;
        }
        let e = |i: i64, j: i64| ep[(j * px + i) as usize];
        hypot(
            (e(i + 1, j) - e(i - 1, j)) / (2.0 * CELL_KM),
            (e(i, j + 1) - e(i, j - 1)) / (2.0 * CELL_KM),
        )
    };
    // talus (geology model, Proposed 6 Dec): a cell on a slope gentler than a wall, with a wall
    // above it within 40 to 60 m (the reach wavers), is covered by the blocks fallen from it
    let talus_at = |a: i64, b: i64, sl: f64| -> bool {
        if !(0.25..1.25).contains(&sl) {
            return false;
        }
        let x = (cx0 as f64 + a as f64 + 0.5) * CELL_KM;
        let y = (cy0 as f64 + b as f64 + 0.5) * CELL_KM;
        let reach = 2.0 + 1.2 * fbm(x / 0.2, y / 0.2, sd + 1580.0, 2);
        let e0 = ep[((b + M) * px + a + M) as usize];
        for dj in -3i64..=3 {
            for di in -3i64..=3 {
                let r = ((di * di + dj * dj) as f64).sqrt();
                if r == 0.0 || r > reach {
                    continue;
                }
                let (i, j) = (a + di, b + dj);
                if ep[((j + M) * px + i + M) as usize] - e0 > 0.005 && slp(i, j) > 1.25 {
                    return true;
                }
            }
        }
        false
    };
    let mut near = std::collections::HashMap::new();
    for b in 0..ny {
        for a in 0..nx {
            let o = outs[b * nx + a].clone();
            let (e, w, r) = (o.e, o.water, o.rock);
            let (ai, bi) = (a as i64, b as i64);
            let sl20 = hypot(
                (e_at(ai + 1, bi) - e_at(ai - 1, bi)) / (2.0 * CELL_KM),
                (e_at(ai, bi + 1) - e_at(ai, bi - 1)) / (2.0 * CELL_KM),
            );
            let k = b * nx + a;
            c.e[k] = e;
            c.water[k] = w;
            c.rock[k] = r;
            if o.scree {
                c.rub[k] = 255;
            }
            if o.moraine {
                c.rub[k] = (o.rub * 255.0) as u8;
            }
            // a rubble-covered tongue: 254, for the drawing (ice peeks through the rubble)
            if o.debris && o.rub >= 0.99 {
                c.rub[k] = 254;
            }
            let (cx, cy) = (cx0 + a, cy0 + b);
            let block = (cx / Water::SIDE, cy / Water::SIDE);
            let water = near
                .entry(block)
                .or_insert_with(|| Water::of(wnet, block.0, block.1));
            let mut s = site(g, net, (wnet, water), lf, cx, cy, e, w, r, sd);
            s.bed = o.bed;
            s.fan = o.fan;
            s.ice = o.ice;
            s.moraine = o.moraine;
            s.drained = o.drained;
            s.pan = o.pan;
            s.kdry = o.kdry;
            s.trampled = o.trampled;
            s.isle = o.isle;
            s.arm_d = f64::from(o.arm_d);
            s.swamp = o.swamp;
            s.ravine = o.ravine;
            s.lahar = o.lahar;
            s.scree = o.scree;
            s.delta = o.delta;
            s.beach = o.beach;
            s.coast = o.coast;
            s.wet = o.wet;
            s.bad = o.bad != 0 && o.bad != super::badlands::FLOOR;
            s.bad_floor = o.bad == super::badlands::FLOOR;
            s.polygons = o.polygons;
            s.tmark = o.tmark;
            s.relic = o.relic;
            s.table = o.table;
            s.cirque = o.cirque;
            // convexity of the 20 m ground: the cell against the ring about 60 m around
            s.conv = {
                let ring = [
                    (3, 0),
                    (-3, 0),
                    (0, 3),
                    (0, -3),
                    (2, 2),
                    (2, -2),
                    (-2, 2),
                    (-2, -2),
                ];
                let e0 = ep[((bi + M) * px + ai + M) as usize];
                let m = ring
                    .iter()
                    .map(|&(di, dj)| ep[((bi + dj + M) * px + ai + di + M) as usize])
                    .sum::<f64>()
                    / 8.0;
                (e0 - m) * 1000.0
            };
            s.debris = o.debris;
            s.outwash = o.outwash;
            s.dune = f64::from(o.dune);
            s.dune_bare = o.dune_bare;
            c.dune[k] = o.dune.round().clamp(0.0, 255.0) as u8;
            c.slip[k] = o.slip;
            c.cliff[k] = u8::from(o.cliff);
            c.coast[k] = o.coast;
            c.wet[k] = o.wet;
            c.cap[k] = o.cap;
            if o.cliff {
                s.lf_rock = 1.0;
            }
            // the wall of a hard-style summit horseshoe is rock (user, 19 Dec): the 100 m
            // pass softens it below the rock slope
            if w == DRY && o.ice == 0 && sl20 > 0.3 {
                let x = (cx0 as f64 + a as f64 + 0.5) * CELL_KM;
                let y = (cy0 as f64 + b as f64 + 0.5) * CELL_KM;
                let hw = super::volcano::horse_hard(&g.volc.vents, x, y).0;
                if hw > 0.0 {
                    s.lf_rock = s.lf_rock.max(0.6 + 0.4 * hw);
                }
            }
            // rock from about 56° (a scree fringe just below), only where the wall is steep
            // enough to matter, so gentler ground keeps its cover exactly as before
            // (sooner on convex ground and in the ribs, later in hollows and couloirs: review E2)
            let thr = 1.25
                * (1.0 - 0.2 * cover::convex(s.conv))
                * (1.0 + 0.3 * (cover::rib(&s, sd) - 0.5));
            if w == DRY && o.ice == 0 && sl20 > thr {
                s.lf_rock = s.lf_rock.max(0.3 + 0.3 * smoothc(thr, thr + 0.35, sl20));
            }
            s.talus = w == DRY && o.ice == 0 && talus_at(ai, bi, sl20);
            let cv = cover::cover(g, &s, sd);
            c.ground[k] = cv.ground;
            c.veg[k] = cv.veg;
            c.vden[k] = (cv.density.clamp(0.0, 1.0) * 255.0).round() as u8;
            c.trees[k] = (cv.trees.clamp(0.0, 1.0) * 255.0).round() as u8;
            // the stand's main species gives the trees' form (the savanna keeps its thorn trees)
            // (a tree chance too small to be kept is no tree)
            c.stand[k] = if cv.trees > 0.0 && c.trees[k] == 0 {
                super::stands::NONE
            } else {
                super::stands::stand(g, &s, &cv, sd)
            };
            c.shrub[k] = super::stands::shrub(g, &s, &cv, sd);
            c.form[k] = if c.stand[k] != 0 && cv.form != cover::F_THORN {
                super::stands::table()[c.stand[k] as usize].form
            } else {
                cv.form
            };
        }
    }
    c
}

/// What the cover of a cell needs from its terrain: slope, water near (the network it is read
/// from, and what of it is near the cell's block), rock.
#[allow(clippy::too_many_arguments)]
fn site(
    g: &Global,
    net: &Network,
    (wnet, water_near): (&Network, &Water),
    lf: &Landforms,
    cx: usize,
    cy: usize,
    e: f32,
    water: u8,
    rock: u8,
    sd: f64,
) -> cover::Site {
    let n = g.n;
    let gk = g.m / 1000.0;
    let x = (cx as f64 + 0.5) * CELL_KM;
    let y = (cy as f64 + 0.5) * CELL_KM;
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    let h = 0.05;
    let ex = (cubic(&g.e, n, (x + h) / gk - 0.5, fy) - cubic(&g.e, n, (x - h) / gk - 0.5, fy))
        / (2.0 * h);
    let ey = (cubic(&g.e, n, fx, (y + h) / gk - 0.5) - cubic(&g.e, n, fx, (y - h) / gk - 0.5))
        / (2.0 * h);
    let (stream_d, stream_w) = match nearest_among(wnet, water_near.channels.iter().copied(), x, y)
    {
        Some((d, _, w, _, _)) => ((d - w / 2000.0).max(0.0), w),
        None => (1.0, 0.0),
    };
    let lfa = landforms::at(lf, g, net, x, y, sd);
    let sn = streams_near(wnet, &water_near.streams, x, y);
    let (perm_d, perm_w, any_d, seas_d, seas_w) = (sn.pd, sn.pw, sn.ad, sn.sd, sn.sw);
    let near = |r: f64, f: &dyn Fn(usize) -> bool| {
        [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)]
            .iter()
            .any(|&(dx, dy)| mask(g, f, fx + dx / gk, fy + dy / gk) > 0.5)
    };
    cover::Site {
        x,
        y,
        e: f64::from(e),
        slope: hypot(ex, ey),
        ey,
        ex,
        conv: 0.0,
        rock,
        wet_cell: water != DRY,
        water: water != DRY && water != SEASONAL,
        stream_d,
        stream_w,
        perm_d,
        perm_w,
        any_d,
        seas_d,
        seas_w,
        perm_z: sn.pz,
        perm_bend: sn.pb,
        seas_z: sn.sz,
        seas_bend: sn.sb,
        near_still: near(0.06, &|k| g.sea[k] != 0 || g.lake[k] != 0),
        near_sea: near(0.04, &|k| g.sea[k] != 0),
        lf_rock: lfa
            .rock
            .max(super::rugged::at(&lf.rugged, g, net, x, y).rock),
        boulder: lfa.boulder,
        tail: lfa.tail,
        bed: false,
        fan: false,
        ice: 0,
        moraine: false,
        drained: false,
        pan: false,
        kdry: false,
        trampled: false,
        isle: false,
        arm_d: 9.0,
        swamp: false,
        ravine: 0,
        lahar: false,
        scree: false,
        delta: false,
        beach: false,
        coast: 0,
        wet: 0,
        bad: false,
        bad_floor: false,
        polygons: false,
        tmark: 0,
        relic: 0,
        table: false,
        cirque: false,
        debris: false,
        outwash: false,
        dune: 0.0,
        dune_bare: false,
        ice_d: lf.cold.ice_dist(g, x, y),
        above_ice: lf.cold.above_ice(g, x, y, f64::from(e)),
        talus: false,
        worn: if rock == v2::CRYSTALLINE {
            lf.rugged.mid_at(g, x, y).0
        } else {
            0.0
        },
    }
}

/// Bilinear read of a grid of the global pass.
fn lin(v: &[f32], n: usize, fx: f64, fy: f64) -> f64 {
    let fx = fx.clamp(0.0, n as f64 - 1.0);
    let fy = fy.clamp(0.0, n as f64 - 1.0);
    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
    let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
    let at = |i: usize, j: usize| f64::from(v[j * n + i]);
    let a = at(x0, y0) * (1.0 - tx) + at(x1, y0) * tx;
    let b = at(x0, y1) * (1.0 - tx) + at(x1, y1) * tx;
    a * (1.0 - ty) + b * ty
}

/// Bilinear read of a 0/1 mask of the global grid.
fn mask(g: &Global, m: impl Fn(usize) -> bool, fx: f64, fy: f64) -> f64 {
    let n = g.n;
    let fx = fx.clamp(0.0, n as f64 - 1.0);
    let fy = fy.clamp(0.0, n as f64 - 1.0);
    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
    let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
    let v = |i: usize, j: usize| if m(j * n + i) { 1.0 } else { 0.0 };
    let a = v(x0, y0) * (1.0 - tx) + v(x1, y0) * tx;
    let b = v(x0, y1) * (1.0 - tx) + v(x1, y1) * tx;
    a * (1.0 - ty) + b * ty
}

/// The nearest point of the river network to (x, y): (distance km, water level km, width m,
/// flow all year).
/// Distances to stream lines within `r` km, searched over the 3 × 3 tiles around (their lists
/// hold every reach passing within about 90 m of them): (nearest stream running all year,
/// beyond its half-width, km; its width, m; nearest stream of any kind, km). 1.0 when none.
/// (distance and width of the nearest stream running all year, distance to any stream, distance
/// and width of the seasonal one whose bed comes nearest): km and m, 1 km and 0 m when none
/// within `r`.
/// What `streams_near` finds; with the water level (km) and the bend (`bend`) of the nearest
/// stream running all year (`pz`, `pb`) and of the nearest seasonal bed (`sz`, `sb`).
struct StreamsNear {
    pd: f64,
    pw: f64,
    ad: f64,
    sd: f64,
    sw: f64,
    pz: f64,
    pb: f64,
    sz: f64,
    sb: f64,
}

/// How far a point sits on the inside of a stream's bend at point `i` of `pts`: the sine of
/// the turn over about 100 m each way, positive on the inner side (point bars, flooded
/// banks), negative on the outer side (cut banks), 0 on a straight stretch.
fn bend(pts: &[super::rivers::RPoint], i: usize, x: f64, y: f64) -> f64 {
    let m = pts[i];
    let far = |step: i64| {
        let mut j = i as i64;
        loop {
            let nj = j + step;
            if nj < 0 || nj >= pts.len() as i64 {
                break;
            }
            j = nj;
            if hypot(pts[j as usize].x - m.x, pts[j as usize].y - m.y) >= 0.1 {
                break;
            }
        }
        pts[j as usize]
    };
    let (a, b) = (far(-1), far(1));
    let (ux, uy) = (m.x - a.x, m.y - a.y);
    let (vx, vy) = (b.x - m.x, b.y - m.y);
    let (lu, lv) = (hypot(ux, uy), hypot(vx, vy));
    if lu < 1e-6 || lv < 1e-6 {
        return 0.0;
    }
    let turn = (ux * vy - uy * vx) / (lu * lv);
    // the side the point lies on, along the chord
    let (cx, cy) = (b.x - a.x, b.y - a.y);
    let side = cx * (y - a.y) - cy * (x - a.x);
    if side == 0.0 {
        0.0
    } else {
        turn * side.signum()
    }
}

fn streams_near(net: &Network, near: &[Segment], x: f64, y: f64) -> StreamsNear {
    let r = Water::FAR;
    let (mut pd, mut pw, mut ad) = (1.0f64, 0.0f64, 1.0f64);
    let (mut sdd, mut sw) = (1.0f64, 0.0f64);
    let (mut pz, mut pb, mut sz, mut sb) = (f64::NAN, 0.0f64, f64::NAN, 0.0f64);
    for &[ri, i] in near {
        let pts = &net.reaches[ri as usize].pts;
        let i = i as usize;
        let (p, q) = (pts[i], pts[i + 1]);
        if (p.x.min(q.x) - x > r)
            || (x - p.x.max(q.x) > r)
            || (p.y.min(q.y) - y > r)
            || (y - p.y.max(q.y) > r)
        {
            continue;
        }
        let (dx, dy) = (q.x - p.x, q.y - p.y);
        let l2 = dx * dx + dy * dy;
        let t = if l2 > 0.0 {
            (((x - p.x) * dx + (y - p.y) * dy) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let w = p.w + (q.w - p.w) * t;
        let d = (hypot(x - (p.x + dx * t), y - (p.y + dy * t)) - w / 2000.0).max(0.0);
        if d > r {
            continue;
        }
        ad = ad.min(d);
        if p.f + (q.f - p.f) * t >= 1.0 {
            if d < pd {
                pd = d;
                pw = w;
                pz = p.z + (q.z - p.z) * t;
                pb = bend(pts, if t < 0.5 { i } else { i + 1 }, x, y);
            }
        } else if d - (w / 1000.0).max(0.02) < sdd - (sw / 1000.0).max(0.02) {
            // the seasonal stream whose bed (a channel's width, at least 20 m, beyond each
            // bank: a savanna sand river) comes nearest
            sdd = d;
            sw = w;
            sz = p.z + (q.z - p.z) * t;
            sb = bend(pts, if t < 0.5 { i } else { i + 1 }, x, y);
        }
    }
    StreamsNear {
        pd,
        pw,
        ad,
        sd: sdd,
        sw,
        pz,
        pb,
        sz,
        sb,
    }
}

/// The bank profile of a channel `w` m wide: height above the water at `b` km from the edge is
/// `b × k + kq × b²` (km). A brook cuts a V (k 0.45), a river a wide valley (0.28); a
/// big river (from about 40 m) a low, soft bank rising gently (k 0.06, kq 1 at 200 m), where
/// sand bars and beaches lie (user, 7 Dec).
fn bank_shape(w: f64) -> (f64, f64) {
    let big = smoothc(40.0, 200.0, w);
    (
        (0.28 + 0.17 * smoothc(30.0, 3.0, w)) * (1.0 - big) + 0.06 * big,
        2.0 * (1.0 - big) + 1.0 * big,
    )
}

/// The nearest trunk within `SILT_OUT` of its banks: (distance from the bank, water level, km;
/// gradient of the river, up to 0.1).
fn trunk_by(net: &Network, ti: usize, tj: usize, x: f64, y: f64) -> Option<(f64, f64, f64)> {
    let mut best: Option<(f64, f64, f64)> = None;
    // (the tiles around too: a tile's own list reaches only to the river's banks)
    for dj in -1i64..=1 {
        for di in -1i64..=1 {
            let (a, b) = (ti as i64 + di, tj as i64 + dj);
            if a < 0 || b < 0 || a >= net.nt as i64 || b >= net.nt as i64 {
                continue;
            }
            for &ri in net.near(a as usize, b as usize) {
                if !net.trunk[ri as usize] {
                    continue;
                }
                for s in net.reaches[ri as usize].pts.windows(2) {
                    let (p, q) = (s[0], s[1]);
                    if (p.x - x).abs() > 0.6 || (p.y - y).abs() > 0.6 {
                        continue;
                    }
                    let (dx, dy) = (q.x - p.x, q.y - p.y);
                    let l2 = dx * dx + dy * dy;
                    let t = if l2 > 0.0 {
                        (((x - p.x) * dx + (y - p.y) * dy) / l2).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let w = p.w + (q.w - p.w) * t;
                    let d = (hypot(x - p.x - dx * t, y - p.y - dy * t) - w / 2000.0).max(0.0);
                    if d < SILT_OUT && best.is_none_or(|n| d < n.0) {
                        let grad = ((p.z - q.z) / l2.sqrt().max(1e-6)).clamp(0.0, 0.1);
                        best = Some((d, p.z + (q.z - p.z) * t, grad));
                    }
                }
            }
        }
    }
    best
}

/// How far from its banks a river fills low ground with sediment, km.
const SILT_OUT: f64 = 0.2;

/// The ground `e` cut down to a bank at height `side`, the brink rounded over about 25 m of
/// height so the valley is a smooth V (user, 10 Dec), sharp in a gorge.
fn bank_cut(e: f64, z: f64, side: f64, gorge: f64, d: f64, w: f64) -> f64 {
    // (gone at the end of the channel's reach, so no brink stands there)
    let reach = bank(w);
    let k = smoothc(w / 2000.0 + reach, w / 2000.0 + 0.6 * reach, d);
    // (no more than the valley's own depth, so flat ground by the water stays as it is)
    let r = (0.5 * (e - z).max(0.0)).min(0.025) * (1.0 - gorge.min(1.0));
    let h = ((r - (e - side).abs()) / r.max(1e-9)).max(0.0);
    let cut = e.min(side) - 0.25 * r * h * h;
    e + k * (cut - e)
}

/// The nearest channel within its banks' reach: (distance km, water level km, width m, flow,
/// reach).
fn nearest_river(
    net: &Network,
    ti: usize,
    tj: usize,
    x: f64,
    y: f64,
) -> Option<(f64, f64, f64, f64, u32)> {
    nearest_channel(net, ti, tj, x, y, false)
}

/// The nearest channel within its banks' reach, among the trunks only if `trunks`.
pub(super) fn nearest_channel(
    net: &Network,
    ti: usize,
    tj: usize,
    x: f64,
    y: f64,
    trunks: bool,
) -> Option<(f64, f64, f64, f64, u32)> {
    let lines = net.near(ti, tj).iter().copied();
    let lines = lines.filter(|&ri| !trunks || net.trunk[ri as usize]);
    let stretches = lines.flat_map(|ri| {
        let n = net.reaches[ri as usize].pts.len() as u32;
        (1..n).map(move |i| [ri, i - 1])
    });
    nearest_among(net, stretches, x, y)
}

/// The nearest channel within its banks' reach, among these stretches.
fn nearest_among(
    net: &Network,
    stretches: impl Iterator<Item = Segment>,
    x: f64,
    y: f64,
) -> Option<(f64, f64, f64, f64, u32)> {
    let mut best: Option<(f64, f64, f64, f64, u32)> = None;
    for [ri, i] in stretches {
        let s = &net.reaches[ri as usize].pts[i as usize..i as usize + 2];
        let (p, q) = (&s[0], &s[1]);
        let (dx, dy) = (q.x - p.x, q.y - p.y);
        let l2 = dx * dx + dy * dy;
        let t = if l2 > 0.0 {
            (((x - p.x) * dx + (y - p.y) * dy) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let to = (x - (p.x + dx * t), y - (p.y + dy * t));
        if best.is_some_and(|b| farther(to, b.0)) {
            continue;
        }
        let w = p.w + (q.w - p.w) * t;
        // reach of this channel's influence
        let reach = w / 2000.0 + bank(w);
        if farther(to, reach) {
            continue;
        }
        let d = hypot(to.0, to.1);
        if d > reach {
            continue;
        }
        let z = p.z + (q.z - p.z) * t;
        // the closest channel wins; at equal distance the lower water
        let better = match best {
            None => true,
            Some((bd, bz, _, _, _)) => d < bd || (d == bd && z < bz),
        };
        if better {
            best = Some((d, z, w, p.f + (q.f - p.f) * t, ri));
        }
    }
    best
}

/// One cell, at world cell (cx, cy): (height km, water, rock).
pub fn cell(
    g: &Global,
    net: &Network,
    lf: &Landforms,
    cx: usize,
    cy: usize,
    sd: f64,
) -> (f32, u8, u8) {
    let o = cell_full(g, net, lf, cx, cy, sd);
    (o.e, o.water, o.rock)
}

/// A cell and what the cover needs to know of its valley.
#[derive(Clone, Debug)]
pub struct CellOut {
    pub e: f32,
    pub water: u8,
    pub rock: u8,
    /// On a braided gravel bed, on an alluvial fan (2c-3).
    pub bed: bool,
    pub fan: bool,
    /// Cold features (2c-4a): 0 no ice, 1 glacier ice or firn, 2 icefall; on a moraine; on a
    /// drained thaw basin floor; on ice-wedge polygon ground.
    pub ice: u8,
    pub moraine: bool,
    /// Rubble of the moraines (0 to 1); ground pushed up by the ice, km (`cold::CAt`).
    pub rub: f32,
    pub push: f32,
    pub drained: bool,
    /// On a salt pan: a closed hollow of dry country filled flat (detail pass).
    pub pan: bool,
    /// On a limestone hollow filled dry (detail pass, Atlas KDRY): no marsh.
    pub kdry: bool,
    /// Trampled bare ground around a savanna waterhole (2c-4f).
    pub trampled: bool,
    /// On an island in a big river (C11): it keeps the plants of the land around.
    pub isle: bool,
    /// Distance from the outer edge of a river island's arm, km (9 when none near).
    pub arm_d: f32,
    /// A swampy creek floor between rainforest domes (2c-4g, Atlas JSW).
    pub swamp: bool,
    /// How deep in a wet plateau's ravine (E13): 0 outside, 1 rim to 8 floor.
    pub ravine: u8,
    /// On a lahar floor (detail pass, 2c-4d).
    pub lahar: bool,
    /// On a scree cone under a cliff (detail pass).
    pub scree: bool,
    /// On a delta's new land (detail pass, 2c-4e): marsh where wet enough, never beach.
    pub delta: bool,
    /// Beach sand laid by the coast step (a sand barrier, 2c-4e).
    pub beach: bool,
    /// Hot coasts (coast step, 2c-4e part 2): 1 mangrove forest on tidal mud, 2 bare mudflat,
    /// 3 a fringing reef (a sea cell); 0 none.
    pub coast: u8,
    /// Wetlands (detail pass, 2c-4h): kind × 4 + part (see `wetlands`), 0 none.
    pub wet: u8,
    /// Bare badland clay (detail pass): its colour set, 0 none (see `badlands`).
    pub bad: u8,
    /// Tilted-bed coordinate on badland clay, or `badlands::NO_BED`.
    pub badu: f32,
    pub polygons: bool,
    /// A tundra mark (`cold::BLOWOUT`, `cold::SNOWBED` or 0, review D7).
    pub tmark: u8,
    /// A mark of the past (`relics::SCAR` and after, or 0; v8).
    pub relic: u8,
    /// On the top of a lone table or butte (review E3).
    pub table: bool,
    /// In a cirque.
    pub cirque: bool,
    /// A debris band on the ice; outwash gravel below a snout.
    pub debris: bool,
    pub outwash: bool,
    /// Dune height, m, and the slip code (see `Cells::slip`); bare moving sand or a dune held
    /// by plants.
    pub dune: f32,
    pub slip: u8,
    pub dune_bare: bool,
    /// On a cap's cliff (mesas), and the height of its top edge, km.
    pub cliff: bool,
    pub cap: f32,
    /// Mesa strength (slows hillslope erosion on caps, detail pass).
    pub mk: f32,
}

/// Where a point reads the 100 m lakes, in their cells: shifted by up to about 40 m, so a shore
/// is ragged at 20 m; a dried lake's shore also sways at a broader scale (`Global::pan_sway`).
pub(super) fn lake_point(g: &Global, x: f64, y: f64, sd: f64) -> (f64, f64) {
    let gk = g.m / 1000.0;
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    let lx = fx + 0.04 / gk * 4.0 * (fbm(x / 0.2, y / 0.2, sd + 502.0, 3) - 0.5);
    let ly = fy + 0.04 / gk * 4.0 * (fbm(x / 0.2 + 7.0, y / 0.2, sd + 503.0, 3) - 0.5);
    let sway = cubic(&g.pan_sway, g.n, fx, fy).max(0.0);
    if sway <= 0.0 {
        return (lx, ly);
    }
    let w = |dx: f64, s: f64| 4.0 * (fbm(x / 0.9 + dx, y / 0.9, sd + s, 4) - 0.5);
    (
        lx + sway / gk * w(0.0, 3430.0),
        ly + sway / gk * w(5.0, 3431.0),
    )
}

/// Which part of the cell's making (detail pass, TRANSMISSION 256).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// Everything at once, with every stream of the 100 m network cut in (before the detail
    /// pass).
    Legacy,
    /// The solid relief before erosion: 100 m surface, rugged mountains, mesa beds, 20 m
    /// texture, and the trunks cut in. A cell holding water is a fixed outlet.
    Pre,
    /// The surface on the eroded height given (km): landforms, valley styles, dunes, cold
    /// features, the trunks again, oxbows and ponds. Smaller streams come after (`detail`).
    Post(f64),
}

/// One cell, at world cell (cx, cy), with its valley flags.
pub fn cell_full(
    g: &Global,
    net: &Network,
    lf: &Landforms,
    cx: usize,
    cy: usize,
    sd: f64,
) -> CellOut {
    cell_stage(g, net, lf, cx, cy, sd, Stage::Legacy)
}

/// One cell, at world cell (cx, cy), at one stage of its making.
#[allow(clippy::too_many_arguments)]
pub fn cell_stage(
    g: &Global,
    net: &Network,
    lf: &Landforms,
    cx: usize,
    cy: usize,
    sd: f64,
    st: Stage,
) -> CellOut {
    let plain = |e: f64, water: u8, rock: u8| CellOut {
        e: e as f32,
        water,
        rock,
        bed: false,
        fan: false,
        ice: 0,
        rub: 0.0,
        push: 0.0,
        moraine: false,
        drained: false,
        pan: false,
        kdry: false,
        trampled: false,
        isle: false,
        arm_d: 9.0,
        swamp: false,
        ravine: 0,
        lahar: false,
        scree: false,
        delta: false,
        beach: false,
        coast: 0,
        wet: 0,
        bad: 0,
        badu: super::badlands::NO_BED,
        polygons: false,
        tmark: 0,
        relic: 0,
        table: false,
        cirque: false,
        debris: false,
        outwash: false,
        dune: 0.0,
        slip: 0,
        dune_bare: false,
        cliff: false,
        cap: 0.0,
        mk: 0.0,
    };
    let n = g.n;
    let gk = g.m / 1000.0;
    let x = (cx as f64 + 0.5) * CELL_KM;
    let y = (cy as f64 + 0.5) * CELL_KM;
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    let base = cubic(&g.e, n, fx, fy);

    // rock: the global rock, read at a jittered point so borders are ragged at 20 m too
    let rock = super::geology::rock_at(g, x, y, sd);

    // sea
    // shores: the 100 m sea and lake edges read at a point shifted by up to about 120 m, so
    // they are ragged at 20 m
    let sx = fx + 0.12 / gk * 4.0 * (fbm(x / 0.35, y / 0.35, sd + 500.0, 3) - 0.5);
    let sy = fy + 0.12 / gk * 4.0 * (fbm(x / 0.35 + 9.0, y / 0.35, sd + 501.0, 3) - 0.5);
    let sea_f = mask(g, |k| g.sea[k] != 0, sx, sy);
    if sea_f > 0.5 {
        return plain(base.min(-0.001), SEA, rock);
    }
    // lakes: flat at the level of their lake. The shore follows the softened 100 m lake mask
    // read smoothly (cubic) at a point shifted by up to about 40 m, so it is a rounded, slightly
    // ragged line at 20 m, never the 100 m grid. A cell belongs to the nearest lake; where two
    // lakes nearly meet, a strip of land stays between them.
    let mut lake_level = f64::MAX; // the lake nearby, for the shore
    let mut frozen_lake = false;
    {
        let (lx, ly) = lake_point(g, x, y, sd);
        let soft = cubic(&g.lake_soft, n, lx, ly);
        if soft > 0.08 {
            // the levels of the lakes around, the nearest first
            let (ci, cj) = (lx.round() as i64, ly.round() as i64);
            let (mut own, mut own_d, mut own_k) = (f32::NAN, f64::MAX, 0usize);
            let mut levels: Vec<f32> = Vec::new();
            for dj in -2i64..=2 {
                for di in -2i64..=2 {
                    let (i, j) = (ci + di, cj + dj);
                    if i < 0 || j < 0 || i >= n as i64 || j >= n as i64 {
                        continue;
                    }
                    let k = j as usize * n + i as usize;
                    if g.lake[k] == 0 {
                        continue;
                    }
                    let d = hypot(i as f64 - lx, j as f64 - ly);
                    if d < own_d {
                        (own, own_d, own_k) = (g.lake_level[k], d, k);
                    }
                    if !levels.contains(&g.lake_level[k]) {
                        levels.push(g.lake_level[k]);
                    }
                }
            }
            if own_d < f64::MAX {
                lake_level = f64::from(own);
                // two lakes side by side: each keeps to its own cells, a strip between them
                let between = levels.len() > 1 && own_d > 0.75;
                if soft > 0.5 && !between {
                    // under today's ice the glacier's own surface covers the lake (read below)
                    if !cold::frozen(&lf.cold, g, own_k, x, y, f64::from(own)) {
                        // in warm desert the lake has dried out to a salt pan, its flat floor
                        // a little under the old level (user, 14 Dec: no open lakes at 200 mm;
                        // seasonal lakes are for later)
                        if g.lake_dry[own_k] != 0 {
                            // a river that runs all year still crosses the pan; the washes end at
                            // its edge, their floods spread out and dry (user, 22 Dec)
                            let (ti, tj) = (cx / CELLS, cy / CELLS);
                            if let Some((d, _, w, f, _)) = nearest_channel(net, ti, tj, x, y, false)
                                && f >= 1.0
                                && d <= (w / 2000.0).max(0.0145)
                            {
                                return plain(f64::from(own) - 0.0008, STREAM, rock);
                            }
                            let mut c = plain(f64::from(own) - 0.0005, DRY, rock);
                            c.pan = true;
                            return c;
                        }
                        return plain(f64::from(own), LAKE, rock);
                    }
                    frozen_lake = true;
                }
            }
        }
    }

    // slope of the 100 m surface (km per km) and its downhill direction
    let h = 0.05;
    let ex = (cubic(&g.e, n, (x + h) / gk - 0.5, fy) - cubic(&g.e, n, (x - h) / gk - 0.5, fy))
        / (2.0 * h);
    let ey = (cubic(&g.e, n, fx, (y + h) / gk - 0.5) - cubic(&g.e, n, fx, (y - h) / gk - 0.5))
        / (2.0 * h);
    let slope = hypot(ex, ey);
    // how fast the slope changes (curvature of the 100 m surface, per km): high at breaks of
    // slope, crests and valley floors, low where the slope is nearly constant
    let turn = {
        let hh = 0.1;
        let at = |dx: f64, dy: f64| cubic(&g.e, n, (x + dx) / gk - 0.5, (y + dy) / gk - 0.5);
        let e0 = at(0.0, 0.0);
        let exx = (at(hh, 0.0) - 2.0 * e0 + at(-hh, 0.0)) / (hh * hh);
        let eyy = (at(0.0, hh) - 2.0 * e0 + at(0.0, -hh)) / (hh * hh);
        let exy = (at(hh, hh) - at(hh, -hh) - at(-hh, hh) + at(-hh, -hh)) / (4.0 * hh * hh);
        (exx * exx + eyy * eyy + 2.0 * exy * exy).sqrt()
    };

    // 20 m detail (user, 4 Dec): bumpy ground, no direction and no smoothing, set by biome
    // (the biome table's texture columns, validated by the user on 4 Dec). Three behaviours laid out in patches of about
    // 0.3 to 1.5 km: none (smooth), balanced (70% large bumps, 30% small everywhere) and
    // slope-weighted (90/10 where the slope is constant, 50/50 on slope transitions).
    let age = lin(&g.age, n, fx, fy);
    let youth = 0.45 + 0.55 * (1.0 - age);
    let rock_k = match rock {
        v2::CRYSTALLINE => 1.0,
        v2::LIMESTONE => 0.8,
        v2::SOFT => 0.5,
        _ => 0.85,
    };
    let (none_p, bal_p) = (lin(&g.tex_none, n, fx, fy), lin(&g.tex_bal, n, fx, fy));
    let amp_m = lin(&g.tex_amp, n, fx, fy);
    // the biome's amplitude is reached on steep, young, hard ground
    // (the texture spans about ±0.25 and is added twice its amplitude: amp_m peak to trough)
    let amp = amp_m / 1000.0 * (0.3 + 0.7 * smoothc(0.0, 0.5, slope)) * youth * rock_k;
    // the grain size drifts across the land and with the rock (soft fine, crystalline coarse):
    // two sizes blended for each scale, never a stretched noise
    let grain_k = match rock {
        v2::CRYSTALLINE => 0.3,
        v2::SOFT => -0.35,
        v2::VOLCANIC => 0.15,
        _ => 0.0,
    };
    let t = (0.5 + 2.5 * (fbm(x / 3.0, y / 3.0, sd + 517.0, 2) - 0.5) + grain_k).clamp(0.0, 1.0);
    // (v8: free of the noise's square grid)
    let rough = if g.version >= 8 { rid_free } else { rid };
    let noise = |l: f64, so: f64| rough(x / l, y / l, sd + so, 3) - 0.55;
    let large = (1.0 - t) * noise(0.25, 513.0) + t * noise(0.5, 524.0);
    let small = (1.0 - t) * noise(0.08, 522.0) + t * noise(0.15, 525.0);
    // the behaviour patches
    let u = smoothc(0.3, 0.7, fbm(x / 0.9, y / 0.9, sd + 530.0, 3));
    let m_none = 1.0 - smoothc(none_p - 0.06, none_p + 0.06, u);
    let m_slope = smoothc(none_p + bal_p - 0.06, none_p + bal_p + 0.06, u);
    let m_bal = (1.0 - m_none - m_slope).max(0.0);
    // slope transitions: how fast the slope changes (threshold chosen by the user, 4 Dec)
    let lw = 0.9 - 0.4 * smoothc(1.0, 4.0, turn);
    let tex = m_bal * (0.7 * large + 0.3 * small) + m_slope * (lw * large + (1.0 - lw) * small);
    // worn crystalline mid-mountains (2c-4i): rounded summits, the bumps flattened up high
    let (worn, _) = super::midmtn::worn(lf, g, x, y, rock);
    let tex = if tex > 0.0 { tex * (1.0 - worn) } else { tex };

    // rivers: the channel at its water level, banks down to it, detail fading near it
    // landforms that break the slope (2c-2), with their water gaps
    let (ti, tj) = (cx / CELLS, cy / CELLS);
    // high rugged mountains (2c-4a): crests sharpened, towers, horns, couloirs
    let ra = super::rugged::at(&lf.rugged, g, net, x, y);
    // couloirs stop short of the ice: the ice reads its bed, and a groove under it would move its edge
    let ra_add = ra.add - ra.gully * smoothc(0.2, 0.0, lf.cold.ice_dist(g, x, y));
    // dissected mountains (E10): V ravines and knife-edge spurs, cut before the erosion
    let ra_add = ra_add + super::dissect::at(lf, g, x, y, rock, sd);
    // a hard front in dry country (A10): its fall gathered at the contact, a piedmont below
    let ra_add = ra_add - g.fronts.read(&g.fronts.low, g, x, y);
    // dunes (2c-4b), on calm sand: the 20 m texture fades under them
    let da = super::dry::at(&lf.dry, g, net, x, y, rock);
    // volcanoes (2c-4d): the fine parts before erosion, the lava flows after it
    // (craters: filled for the erosion, dug out after it)
    let crat = super::volcano::crater(&g.volc.vents, x, y);
    // (the 100 m surface carries the ravines as sampled there: swapped for the exact ones)
    // near a traced river the ravines stay as sampled there (`kr` 0), so the river keeps the
    // trough it was traced down
    let vfine = |kr: f64| {
        let (a, gd) = super::volcano::fine_all(&g.volc.vents, x, y, sd);
        a + crat
            + kr * (cubic(&g.vrav, n, fx, fy) - gd)
            + super::volcano::horse_hard(&g.volc.vents, x, y).1
    };
    let rav_k = |riv: &Option<(f64, f64, f64, f64, u32)>| {
        riv.map_or(1.0, |(d, _, w, _, _)| {
            let hw = w / 2000.0;
            smoothc(hw + 0.04, hw + 0.18, d)
        })
    };
    let lava_th = || super::volcano::lava(&g.volc, x, y, sd).0 - crat;
    let mut marl = false;
    let mut relic = 0;
    let (mut e, ms, va, riv) = match st {
        Stage::Legacy => {
            let tex = tex * (1.0 - smoothc(1.0, 5.0, da.dune));
            let la = landforms::at(lf, g, net, x, y, sd);
            let mut e = base
                + la.add
                + super::karst::tower(g, net, x, y, rock, sd) * (1.0 - la.tepui)
                + ra_add
                + da.add
                + vfine(rav_k(&nearest_river(net, ti, tj, x, y)))
                + lava_th();
            // mesas and buttes (2c-4b): the height goes through the beds' stair; caps stay smooth
            let mut ms = super::dry::mesa(&lf.dry, g, x, y, e, slope);
            e = ms.e;
            // folded limestone (2c-4i): a cliff where the ground crosses the bed's edge
            let fo = super::midmtn::fold(g, x, y, e, rock, slope, sd);
            e = fo.e;
            if fo.cliff && !ms.cliff {
                (ms.cliff, ms.top) = (true, fo.top);
            }
            marl = fo.k > 0.4 && fo.cut < 0.3;
            let tex = tex * (1.0 - 0.8 * ms.k) * (1.0 - 0.8 * fo.k * fo.cut);
            // valley styles (2c-3): floors and walls cut, gorge sides and fans raised; the
            // texture calms on valley floors
            let va = valleys::at(&lf.valleys, g, net, x, y, e);
            let tex = tex * (1.0 - va.flat);
            let riv = nearest_river(net, ti, tj, x, y);
            let calm = riv.map_or(1.0, |(d, _, w, _, _)| {
                let hw = w / 2000.0;
                smoothc(hw, hw + bank(w), d)
            });
            e = (e + 2.0 * amp * tex * calm).max(va.lo).min(va.hi);
            (e, ms, va, riv)
        }
        Stage::Pre | Stage::Post(_) => {
            // the solid relief: rugged mountains and the texture (calm by the trunks, on valley
            // floors, under dunes and on mesa caps)
            let riv = nearest_channel(net, ti, tj, x, y, true);
            match st {
                Stage::Post(er) => {
                    // the surface features on the eroded ground (the Atlas order); mesa beds
                    // cut the eroded ground, so cap cliffs wrap around its gullies (only a
                    // reordering of heights: no hollow, the drainage stays)
                    // tower karst (2c-4c) stands on the eroded ground too
                    // (none on a tepui's top or wall, user 14 Dec)
                    let la = landforms::at(lf, g, net, x, y, sd);
                    let e = er
                        + la.add
                        + super::karst::tower(g, net, x, y, rock, sd) * (1.0 - la.tepui)
                        + super::cold::tundra(&lf.cold, g, x, y).0
                        + lava_th();
                    let mut ms = super::dry::mesa(&lf.dry, g, x, y, e, slope);
                    // folded limestone (2c-4i): a cliff where the eroded ground crosses the
                    // bed's edge (the folds themselves are in the 100 m ground)
                    let fo = super::midmtn::fold(g, x, y, ms.e, rock, slope, sd);
                    marl = fo.k > 0.4 && fo.cut < 0.3;
                    if fo.cliff && !ms.cliff {
                        (ms.cliff, ms.top) = (true, fo.top);
                    }
                    // no dunes on a table top (review E3)
                    let e = fo.e + if ms.table { 0.0 } else { da.add };
                    // old river floors and raised beaches, then past landslides on top (v8)
                    let (e, tread) = lf.relics.steps(g, x, y, e, slope);
                    let (slid, dam, look) = lf.relics.slide(x, y);
                    let e = (e + slid).max(dam);
                    relic = if look == 0 && tread {
                        super::relics::TREAD
                    } else {
                        look
                    };
                    let va = valleys::at(&lf.valleys, g, net, x, y, e);
                    (e.max(va.lo).min(va.hi), ms, va, riv)
                }
                _ => {
                    let ms = super::dry::mesa(&lf.dry, g, x, y, base + ra_add, slope);
                    let tex = tex * (1.0 - smoothc(1.0, 5.0, da.dune)) * (1.0 - 0.8 * ms.k);
                    let va = valleys::at(&lf.valleys, g, net, x, y, base + ra_add);
                    let tex = tex * (1.0 - va.flat);
                    let calm = riv.map_or(1.0, |(d, _, w, _, _)| {
                        let hw = w / 2000.0;
                        smoothc(hw, hw + bank(w), d)
                    });
                    (
                        base + ra_add
                            + vfine(rav_k(&riv))
                            + 2.0 * amp * tex * calm
                            + super::cold::tundra(&lf.cold, g, x, y).0,
                        ms,
                        va,
                        riv,
                    )
                }
            }
        }
    };
    // below a strong fold's bed the ground is soft marl (Atlas: limestone becomes soft rock)
    let rock = if marl { v2::SOFT } else { rock };
    if st == Stage::Pre {
        // the trunks cut in before erosion: they are its fixed outlets; never under today's
        // ice, which lies on its own bed (as in the single-step cell)
        let mut water = DRY;
        let riv = if lf.cold.ice_dist(g, x, y) < 0.05 {
            None
        } else {
            riv
        };
        if let Some((d, z, w, f, _)) = riv {
            let hw = w / 2000.0;
            if d <= hw.max(0.0145) {
                e = z - (0.3 + 0.05 * w) / 1000.0;
                water = if f < 1.0 {
                    SEASONAL
                } else if w >= 20.0 {
                    RIVER
                } else {
                    STREAM
                };
            } else {
                let (k, kq) = bank_shape(w);
                let b = d - hw;
                e = bank_cut(
                    e,
                    z,
                    z + b * (k + 3.7 * va.gorge) + kq * b * b,
                    va.gorge,
                    d,
                    w,
                );
            }
        }
        if lake_level < f64::MAX && water == DRY {
            e = e.max(lake_level + 0.0005);
        }
        return CellOut {
            mk: ms.k as f32,
            ..plain(e, water, rock)
        };
    }
    // cold features (2c-4a): cirques and basins cut, moraines, banks and pingos raised, glacier
    // ice on top; no stream is drawn under the ice
    let mut ca = cold::at(&lf.cold, g, x, y, e, ra.rock, || {
        landforms::stream_distance(net, x, y, 0.2)
    });
    // (from v8 a lake under ice is under flat ice from shore to shore)
    if frozen_lake && g.version >= 8 {
        ca.ice = 1;
        (ca.lo, ca.hi) = (lake_level + 0.001, lake_level + 0.001);
        ca.pond = None;
    }
    // a lake the ice does not reach after all stays open, at the glacier's margin
    if frozen_lake && ca.ice == 0 {
        return plain(lake_level, LAKE, rock);
    }
    e = e.min(ca.hi).max(ca.lo);
    let mut water = DRY;
    let riv = if ca.ice > 0 { None } else { riv };
    if let Some((d, z, w, f, ri)) = riv {
        let hw = w / 2000.0;
        // a fan's feeder crosses it in a shallow channel, at the fan's surface
        let z = match va.feeder {
            Some((fr, cone)) if fr == ri => z.max(cone - 0.0015),
            _ => z,
        };
        // any cell the line passes through holds the stream (half a cell diagonal)
        if d <= hw.max(0.0145) {
            let depth = (0.3 + 0.05 * w) / 1000.0;
            e = z - depth;
            water = if f < 1.0 {
                SEASONAL
            } else if w >= 20.0 {
                RIVER
            } else {
                STREAM
            };
        } else {
            // banks down to the water, shaped by the stream's size: a brook cuts a narrow
            // notch with steep sides, a river a wide valley with gentle ones; curved, never a
            // straight V (gorges keep their walls)
            let (k, kq) = bank_shape(w);
            let b = d - hw;
            e = bank_cut(
                e,
                z,
                z + b * (k + 3.7 * va.gorge) + kq * b * b,
                va.gorge,
                d,
                w,
            );
        }
    }
    // an island splits a big river: land in the lens, a little above the water; water in the
    // arms on either side (C11, Proposed)
    if ca.ice == 0 {
        match va.isle {
            Some((z, true)) => {
                e = z + 0.0012;
                water = DRY;
            }
            Some((z, false)) if water == DRY => {
                e = z - 0.002;
                water = RIVER;
            }
            _ => {}
        }
        // the arms have banks as the river does
        if let Some((z, b, w)) = va.isle_bank
            && water == DRY
        {
            let (k, kq) = bank_shape(w);
            e = bank_cut(e, z, z + b * k + kq * b * b, 0.0, b + w / 2000.0, w);
        }
    }
    // a river fills the low ground beside it with its sediment: it never runs perched above its
    // own valley's bottom, where side streams could not reach it (user, 11 Dec)
    if matches!(st, Stage::Post(_))
        && water == DRY
        && ca.ice == 0
        && let Some((b, z, grad)) = trunk_by(net, ti, tj, x, y)
    {
        // (leaning to the river, more where it is steep: on a level strip beside a steep river
        // the side streams would run along it and never join)
        let floor = z + 0.0004 + (0.004 + 0.6 * grad) * b;
        let near = smoothc(SILT_OUT, 0.6 * SILT_OUT, b);
        e += (floor - e).max(0.0) * near * smoothc(0.024, 0.012, floor - e);
    }
    // oxbow lakes and braid threads, where no channel runs
    if water == DRY {
        if let Some(level) = va.oxbow {
            e = level;
            water = OXBOW;
        } else if let Some((z, w, dry)) = va.thread {
            e = z - (0.3 + 0.05 * w) / 1000.0;
            water = if dry { SEASONAL } else { STREAM };
        }
    }
    // tarns, thaw lakes and the lakes behind old landslides
    let pond = ca
        .pond
        .or_else(|| lf.relics.lake(g, x, y).filter(|&level| e < level));
    if let (DRY, 0, Some(level)) = (water, ca.ice, pond) {
        e = level;
        water = POND;
    }
    // (a meltwater lake takes its stream in: no channel is drawn across it)
    if let (STREAM | SEASONAL | RIVER, 0, Some(level)) = (water, ca.ice, pond) {
        e = level;
        water = POND;
    }
    // the shore of a lake never dips below its water
    if lake_level < f64::MAX && water == DRY {
        e = e.max(lake_level + 0.0005);
    }
    CellOut {
        e: e as f32,
        water,
        rock,
        bed: va.bed && water == DRY,
        fan: va.fan && water == DRY,
        ice: if water == DRY { ca.ice } else { 0 },
        moraine: ca.moraine && water == DRY,
        rub: ca.rub as f32,
        push: if water == DRY { ca.push as f32 } else { 0.0 },
        drained: ca.drained && water == DRY,
        pan: false,
        kdry: false,
        trampled: false,
        isle: matches!(va.isle, Some((_, true))) && water == DRY,
        arm_d: va.isle_bank.map_or(9.0, |o| o.1 as f32),
        swamp: false,
        ravine: 0,
        lahar: false,
        scree: false,
        delta: false,
        beach: false,
        coast: 0,
        wet: 0,
        bad: 0,
        badu: super::badlands::NO_BED,
        polygons: ca.polygons && water == DRY,
        relic: if water != DRY || ca.ice != 0 || ms.cliff {
            0
        } else if relic != 0 {
            relic
        } else {
            lf.relics.track(x, y)
        },
        tmark: if water == DRY && ca.ice == 0 {
            super::cold::tundra(&lf.cold, g, x, y).2
        } else {
            0
        },
        table: ms.table && water == DRY,
        cirque: ca.cirque && water == DRY,
        debris: ca.debris && water == DRY && ca.ice == 1,
        outwash: ca.outwash && water == DRY && ca.ice == 0,
        dune: if water == DRY && !ms.table {
            da.dune as f32
        } else {
            0.0
        },
        // (a slip face only on bare moving sand: plants round a fixed dune off)
        slip: if water == DRY && !ms.table && da.dune >= 0.5 {
            u8::from(da.bare && super::dry::slip(&lf.dry, g, net, x, y, rock, &da))
                + 2 * (da.kind as u8 + 1)
        } else {
            0
        },
        dune_bare: da.bare,
        cliff: ms.cliff && water == DRY,
        cap: if ms.cliff && water == DRY {
            ms.top as f32
        } else {
            0.0
        },
        mk: ms.k as f32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::cold::{DRAINED as DRAINED_KIND, PROGLACIAL as PROGLACIAL_KIND};
    use crate::worldgen::global::{self, Fabric};
    use crate::worldgen::{biomes, rivers, world};

    const CODE: &str = "G2_S30_R3_T6_P1100_C1_W2_Acollision_D0.6_Y0.5";

    fn setup() -> (Global, Network, Landforms, f64) {
        let ws = world::WorldSettings::parse(CODE).unwrap();
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let sd = ws.seed * 101.0;
        let g = global::build(&w, ws.size_km, sd, Fabric::Strike);
        let mut net = rivers::trace(&g, sd);
        let lf = landforms::place(&g, &mut net, sd);
        (g, net, lf, sd)
    }

    /// The busiest 3 × 3 tiles: the block crossed by the most reaches.
    fn busy_block(net: &Network) -> (usize, usize) {
        let mut best = (0, 0, 0);
        for tj in 0..net.nt - 2 {
            for ti in 0..net.nt - 2 {
                let c: usize = (0..9).map(|q| net.near(ti + q % 3, tj + q / 3).len()).sum();
                if c > best.2 {
                    best = (ti, tj, c);
                }
            }
        }
        (best.0, best.1)
    }

    #[test]
    fn tiles_are_windows_of_one_terrain() {
        let (g, net, lf, sd) = setup();
        let (ti0, tj0) = busy_block(&net);
        let block = window(
            &g,
            &net,
            &lf,
            ti0 * CELLS,
            tj0 * CELLS,
            3 * CELLS,
            3 * CELLS,
            sd,
        );
        for q in 0..9 {
            let (ti, tj) = (ti0 + q % 3, tj0 + q / 3);
            let t = tile(&g, &net, &lf, ti, tj, sd);
            for b in 0..CELLS {
                for a in 0..CELLS {
                    let kb = ((tj - tj0) * CELLS + b) * 3 * CELLS + (ti - ti0) * CELLS + a;
                    let kt = b * CELLS + a;
                    assert!(
                        t.e[kt].to_bits() == block.e[kb].to_bits()
                            && t.water[kt] == block.water[kb]
                            && t.rock[kt] == block.rock[kb]
                            && t.ground[kt] == block.ground[kb]
                            && t.veg[kt] == block.veg[kb]
                            && t.vden[kt] == block.vden[kb]
                            && t.trees[kt] == block.trees[kb]
                            && t.form[kt] == block.form[kb]
                            && t.stand[kt] == block.stand[kb]
                            && t.rub[kt] == block.rub[kb]
                            && t.shrub[kt] == block.shrub[kb]
                            && t.dune[kt] == block.dune[kb]
                            && t.slip[kt] == block.slip[kb]
                            && t.cliff[kt] == block.cliff[kb],
                        "{CODE}: tile ({ti}, {tj}) cell ({a}, {b}) differs from the same cell in a larger window"
                    );
                }
            }
        }
        // no step at tile edges: height changes across an edge are like those inside
        let nx = 3 * CELLS;
        let (mut inside, mut ni, mut across, mut na) = (0.0, 0, 0.0, 0);
        for b in 0..nx {
            for a in 0..nx - 1 {
                let k = b * nx + a;
                if block.water[k] != DRY || block.water[k + 1] != DRY {
                    continue;
                }
                let d = f64::from((block.e[k + 1] - block.e[k]).abs());
                if (a + 1) % CELLS == 0 {
                    across += d;
                    na += 1;
                } else {
                    inside += d;
                    ni += 1;
                }
            }
        }
        let (inside, across) = (inside / ni as f64, across / na.max(1) as f64);
        assert!(
            across < 2.5 * inside + 1e-4,
            "{CODE}: height steps at tile edges ({across} km) against {inside} km inside"
        );
    }

    /// The cold's height belts agree (user, 17 Dec): every hard massif that the last cold age
    /// covered with ice is carved by it, whatever its rock; no forest stands within 100 m of the
    /// height of a glacier's top near it, or above it, and well above it no plant at all.
    #[test]
    fn glaciers_fit_the_climate() {
        const CODE: &str = "G2_S40_R3_T6_P1300_C1_W2_Acollision_D0.6_Y0.5";
        let ws = world::WorldSettings::parse(CODE).unwrap();
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let sd = ws.seed * 101.0;
        let g = global::build(&w, ws.size_km, sd, Fabric::Strike);
        let n = g.n;
        // (cells under ice, carved within 1 km) for crystalline rock and limestone
        let mut seen = [(0usize, 0usize); 2];
        for j in (10..n - 10).step_by(3) {
            for i in (10..n - 10).step_by(3) {
                let k = j * n + i;
                let t = f64::from(g.t[k]) - 6.5 * f64::from(g.e[k] - g.t_at[k]);
                let iced = super::super::climate::old_ice(
                    t - super::super::climate::COLD_AGE,
                    f64::from(g.p_snow[k]),
                ) > 0.9;
                if g.sea[k] != 0
                    || !iced
                    || g.relief[k] < 0.7
                    || g.fold_k[k] > 0.05
                    || g.lith[k] > 1
                {
                    continue;
                }
                let s = &mut seen[usize::from(g.lith[k])];
                s.0 += 1;
                let near = (j - 10..=j + 10).step_by(2).any(|b| {
                    (i - 10..=i + 10)
                        .step_by(2)
                        .any(|a| g.glac[b * n + a] > 0.3)
                });
                s.1 += usize::from(near);
            }
        }
        eprintln!("{CODE}: under the old ice, carved: {seen:?}");
        for (iced, carved) in seen {
            assert!(iced > 50, "{CODE}: no massif to test: {seen:?}");
            assert!(
                carved * 10 >= iced * 7,
                "{CODE}: massifs left uncarved: {seen:?}"
            );
        }
        let mut net = rivers::trace(&g, sd);
        let lf = landforms::place(&g, &mut net, sd);
        // the window with the most ground above a glacier near it
        let gk = g.m / 1000.0;
        let over = |x: f64, y: f64| {
            let k = ((y / gk) as usize).min(n - 1) * n + ((x / gk) as usize).min(n - 1);
            lf.cold.above_ice(&g, x, y, f64::from(g.e[k]))
        };
        let size = ws.size_km as usize;
        let (mut most, mut at) = (0, (2, 2));
        for tj in 2..size - 4 {
            for ti in 2..size - 4 {
                let c = (0..400)
                    .filter(|q| {
                        over(
                            ti as f64 + 0.1 * (q % 20) as f64,
                            tj as f64 + 0.1 * (q / 20) as f64,
                        ) > -0.1
                    })
                    .count();
                if c > most {
                    (most, at) = (c, (ti, tj));
                }
            }
        }
        assert!(most > 20, "{CODE}: no ground as high as a glacier to test");
        let c = window(
            &g,
            &net,
            &lf,
            at.0 * CELLS,
            at.1 * CELLS,
            2 * CELLS,
            2 * CELLS,
            sd,
        );
        for k in 0..c.e.len() {
            let x = ((at.0 * CELLS + k % (2 * CELLS)) as f64 + 0.5) * CELL_KM;
            let y = ((at.1 * CELLS + k / (2 * CELLS)) as f64 + 0.5) * CELL_KM;
            let up = lf.cold.above_ice(&g, x, y, f64::from(c.e[k]));
            assert!(
                up < -0.1 || c.veg[k] != cover::V_FOREST,
                "{CODE}: forest {up:.2} km above a glacier at ({x:.2}, {y:.2})"
            );
            assert!(
                up < 0.3 || c.veg[k] == cover::V_NONE,
                "{CODE}: plants {up:.2} km above a glacier at ({x:.2}, {y:.2})"
            );
        }
    }

    #[test]
    fn cover_follows_its_rules() {
        let (g, net, lf, sd) = setup();
        let (ti0, tj0) = busy_block(&net);
        let c = window(
            &g,
            &net,
            &lf,
            ti0 * CELLS,
            tj0 * CELLS,
            3 * CELLS,
            3 * CELLS,
            sd,
        );
        let vt = cover::veg_types();
        let mut kinds = std::collections::BTreeSet::new();
        for k in 0..c.e.len() {
            let (gr, v, d) = (c.ground[k], c.veg[k], f64::from(c.vden[k]) / 255.0);
            kinds.insert(v);
            // nothing grows in a bed; running and standing water is water ground (a seasonal
            // bed keeps the ground it crosses)
            if c.water[k] != DRY {
                assert!(
                    v == cover::V_NONE && (gr == cover::G_WATER) == (c.water[k] != SEASONAL),
                    "{CODE}: cell {k} is water but has ground {gr}, vegetation {v}"
                );
                continue;
            }
            assert!(
                gr != cover::G_WATER,
                "{CODE}: dry cell {k} has water ground"
            );
            // nothing grows on bare rock, beach or sand
            if matches!(gr, cover::G_ROCK | cover::G_BEACH | cover::G_SAND) {
                assert!(
                    v == cover::V_NONE && c.trees[k] == 0,
                    "{CODE}: vegetation {v} or trees on bare ground {gr}"
                );
            }
            // scattered trees stand only on open vegetation (forest has its own density)
            if c.trees[k] > 0 {
                assert!(
                    matches!(
                        v,
                        cover::V_STEPPE | cover::V_GRASS | cover::V_SCRUB | cover::V_TUNDRA
                    ),
                    "{CODE}: scattered trees on vegetation {v}"
                );
            }
            // trees and stands go together
            let wooded = c.trees[k] > 0
                || matches!(
                    v,
                    cover::V_FOREST
                        | cover::V_RAINFOREST
                        | cover::V_SWAMPFOREST
                        | cover::V_KRUMMHOLZ
                        | cover::V_MANGROVE
                );
            assert!(
                wooded || c.stand[k] == 0,
                "{CODE}: stand {} without trees",
                c.stand[k]
            );
            assert!(!wooded || c.stand[k] != 0, "{CODE}: trees without a stand");
            assert!(
                c.form[k] <= cover::F_TROPICAL,
                "{CODE}: tree form {}",
                c.form[k]
            );
            // density within the table's range for that vegetation
            if v != cover::V_NONE {
                let t = &vt[v as usize];
                assert!(
                    d >= t.density_min - 0.003 && d <= t.density_max + 0.003,
                    "{CODE}: {} density {d:.3} outside {}..{}",
                    t.id,
                    t.density_min,
                    t.density_max
                );
            } else {
                assert!(c.vden[k] == 0, "{CODE}: density without vegetation at {k}");
            }
        }
        // a temperate world grows more than one kind of cover
        assert!(kinds.len() >= 3, "{CODE}: cover kinds {kinds:?}");
    }

    #[test]
    fn rivers_are_continuous_and_run_downhill() {
        let (g, net, lf, sd) = setup();
        assert!(!net.reaches.is_empty(), "{CODE}: no rivers");
        let n_cells = (net.nt * CELLS) as f64;
        for (ri, r) in net.reaches.iter().enumerate() {
            for s in r.pts.windows(2) {
                assert!(
                    s[1].z <= s[0].z + 1e-12,
                    "{CODE}: reach {ri} rises downstream"
                );
            }
            // every point of the line (every 5 m) lies on a water cell, across tile edges too,
            // except under glacier ice, where no stream is drawn (design, 2c-4a)
            for s in r.pts.windows(2) {
                let len = hypot(s[1].x - s[0].x, s[1].y - s[0].y);
                let steps = (len / 0.005).ceil().max(1.0) as usize;
                for q in 0..=steps {
                    let t = q as f64 / steps as f64;
                    let (x, y) = (
                        s[0].x + (s[1].x - s[0].x) * t,
                        s[0].y + (s[1].y - s[0].y) * t,
                    );
                    let (cx, cy) = (x / CELL_KM, y / CELL_KM);
                    if cx < 0.0 || cy < 0.0 || cx >= n_cells || cy >= n_cells {
                        continue;
                    }
                    let o = cell_full(&g, &net, &lf, cx as usize, cy as usize, sd);
                    assert!(
                        o.water != DRY || o.ice > 0,
                        "{CODE}: reach {ri} crosses a dry cell at ({x:.3}, {y:.3}) km"
                    );
                }
            }
        }
    }

    #[test]
    fn valley_features_hold_water() {
        let (g, net, lf, sd) = setup();
        let v = &lf.valleys;
        let styled: f64 = v.lengths()[1..].iter().sum();
        assert!(styled > 0.0, "{CODE}: no valley styles");
        let at = |x: f64, y: f64| {
            let (cx, cy) = ((x / CELL_KM) as usize, (y / CELL_KM) as usize);
            cell_full(&g, &net, &lf, cx, cy, sd)
        };
        // an oxbow holds flat water at its level along its middle (unless a channel crosses it)
        for o in &v.oxbows {
            for q in 1..8 {
                let (px, py) = o.point(0.3 + 0.4 * q as f64 / 8.0);
                let c = at(px, py);
                assert!(
                    (c.water == OXBOW && f64::from(c.e) == f64::from(o.level as f32))
                        || matches!(c.water, STREAM | RIVER | SEASONAL),
                    "{CODE}: oxbow at ({:.2}, {:.2}) has a dry or uneven cell",
                    o.x,
                    o.y
                );
            }
        }
        // a braid thread is water along its whole line
        for t in &v.threads {
            for p in &t.pts {
                let c = at(p[0], p[1]);
                assert!(
                    c.water != DRY,
                    "{CODE}: braid thread dry at ({:.3}, {:.3})",
                    p[0],
                    p[1]
                );
            }
        }
        // a fan never stands above its apex, and its feeder stays water across it
        for f in &v.fans {
            for q in 1..10 {
                let d = f.r * q as f64 / 10.0;
                let c = at(f.x + f.dx * d, f.y + f.dy * d);
                if c.ice > 0 {
                    continue; // under today's glacier: the height is the ice's
                }
                assert!(
                    f64::from(c.e) <= f.z + 0.002,
                    "{CODE}: fan at ({:.2}, {:.2}) rises above its apex",
                    f.x,
                    f.y
                );
            }
        }
        println!(
            "{CODE}: valley km {:?}, {} oxbows, {} threads, {} fans",
            v.lengths(),
            v.oxbows.len(),
            v.threads.len(),
            v.fans.len()
        );
    }

    /// Cold features (2c-4a): tarns and thaw lakes hold flat water behind a bank, and every
    /// stream near a moraine, cirque or basin keeps its water (nothing raised dams it).
    #[test]
    fn cold_features_hold_water() {
        const COLD: &str = "G2_S30_R3_T-5_P600_C1_W2_Acollision_D0.6_Y0.5";
        let ws = world::WorldSettings::parse(COLD).unwrap();
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let sd = ws.seed * 101.0;
        let g = global::build(&w, ws.size_km, sd, Fabric::Strike);
        let mut net = rivers::trace(&g, sd);
        let lf = landforms::place(&g, &mut net, sd);
        let c = &lf.cold;
        let k = c.counts();
        assert!(c.tongue_km() > 0.0, "{COLD}: no glaciers");
        assert!(
            c.basins.iter().any(|b| b.kind != DRAINED_KIND),
            "{COLD}: no tarns or thaw lakes"
        );
        let at = |x: f64, y: f64| {
            let (cx, cy) = ((x / CELL_KM) as usize, (y / CELL_KM) as usize);
            cell_full(&g, &net, &lf, cx, cy, sd)
        };
        // tarns and thaw lakes: flat water held behind a bank (a meltwater lake is crossed by
        // its stream, checked with the streams below)
        for b in c
            .basins
            .iter()
            .filter(|b| b.kind != DRAINED_KIND && b.kind != PROGLACIAL_KIND)
        {
            let o = at(b.x, b.y);
            assert!(
                o.water == POND && f64::from(o.e) == f64::from(b.level as f32),
                "{COLD}: basin at ({:.2}, {:.2}) is not flat water: kind {} water {} e {} level {} ice {}",
                b.x,
                b.y,
                b.kind,
                o.water,
                o.e,
                b.level,
                o.ice
            );
            for q in 0..12 {
                let t = q as f64 / 12.0 * std::f64::consts::TAU;
                let (u, v) = (1.2 * b.a * t.cos(), 1.2 * b.b * t.sin());
                let (x, y) = (
                    b.x + u * b.ang.cos() - v * b.ang.sin(),
                    b.y + u * b.ang.sin() + v * b.ang.cos(),
                );
                let o = at(x, y);
                assert!(
                    o.water != DRY || f64::from(o.e) >= b.level,
                    "{COLD}: basin at ({:.2}, {:.2}) leaks at ({x:.3}, {y:.3})",
                    b.x,
                    b.y
                );
            }
        }
        // streams by moraines, cirques and basins keep their water, except under the ice
        let near = |x: f64, y: f64| {
            c.snouts
                .iter()
                .any(|s| (x - s.x).hypot(y - s.y) < 2.0 * s.r)
                || c.cirques
                    .iter()
                    .any(|q| (x - q.x).hypot(y - q.y) < 2.5 * q.r)
                || c.basins
                    .iter()
                    .any(|b| (x - b.x).hypot(y - b.y) < 1.6 * b.a)
        };
        let mut checked = 0;
        for r in &net.reaches {
            for p in &r.pts {
                if !near(p.x, p.y) {
                    continue;
                }
                let o = at(p.x, p.y);
                if o.ice > 0 {
                    continue;
                }
                assert!(
                    o.water != DRY,
                    "{COLD}: stream dry at ({:.3}, {:.3}) by a cold feature",
                    p.x,
                    p.y
                );
                checked += 1;
            }
        }
        println!(
            "{COLD}: cold {k:?}, {:.0} km of tongues, {checked} stream points checked",
            c.tongue_km()
        );
    }

    /// Dry lands (2c-4b): dunes stand in a dry world, every stream crossing sand or mesa
    /// country keeps its water, and a tile among dunes is the same cells as a larger window.
    #[test]
    fn dunes_hold_water_and_tiles_agree() {
        const DRY_CODE: &str = "G2_S30_R3_T25_P150_C1_W3_Acollision_D0.6_Y0.5";
        let ws = world::WorldSettings::parse(DRY_CODE).unwrap();
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let sd = ws.seed * 101.0;
        let g = global::build(&w, ws.size_km, sd, Fabric::Strike);
        let mut net = rivers::trace(&g, sd);
        let lf = landforms::place(&g, &mut net, sd);
        let at = |x: f64, y: f64| {
            let (cx, cy) = ((x / CELL_KM) as usize, (y / CELL_KM) as usize);
            cell_full(&g, &net, &lf, cx, cy, sd)
        };
        // dunes: sampled every 200 m; the tile with the most is checked against a window
        let size = g.n as f64 * g.m / 1000.0;
        let nt = size as usize;
        let mut per_tile = vec![0usize; nt * nt];
        let mut kinds = [0usize; 6];
        let mut caps = 0usize;
        let mut y = 0.1;
        while y < size {
            let mut x = 0.1;
            while x < size {
                let o = at(x, y);
                if o.cliff {
                    caps += 1;
                }
                if o.dune > 5.0 {
                    per_tile[(y as usize).min(nt - 1) * nt + (x as usize).min(nt - 1)] += 1;
                    kinds[usize::from(o.slip >> 1) - 1] += 1;
                }
                x += 0.2;
            }
            y += 0.2;
        }
        let total: usize = per_tile.iter().sum();
        assert!(total > 200, "{DRY_CODE}: only {total} dune samples");
        // streams across sand keep their water
        let mut checked = 0;
        for r in &net.reaches {
            for p in &r.pts {
                if lf.dry.fields(&g, p.x, p.y).0 < 0.12
                    && crate::worldgen::dry::mesa_fields(&lf.dry, &g, p.x, p.y).0 < 0.01
                {
                    continue;
                }
                let o = at(p.x, p.y);
                // (a seasonal wash ends at a salt pan's edge, on purpose: user, 22 Dec)
                assert!(
                    o.water != DRY || (o.pan && p.f < 1.0),
                    "{DRY_CODE}: stream dry at ({:.3}, {:.3}) among dunes",
                    p.x,
                    p.y
                );
                checked += 1;
            }
        }
        // the dune tile against a 3 × 3 window around it
        let best = (0..nt * nt).max_by_key(|&q| per_tile[q]).unwrap();
        let (ti, tj) = ((best % nt).clamp(1, nt - 2), (best / nt).clamp(1, nt - 2));
        let block = window(
            &g,
            &net,
            &lf,
            (ti - 1) * CELLS,
            (tj - 1) * CELLS,
            3 * CELLS,
            3 * CELLS,
            sd,
        );
        let t = tile(&g, &net, &lf, ti, tj, sd);
        for b in 0..CELLS {
            for a in 0..CELLS {
                let kb = (CELLS + b) * 3 * CELLS + CELLS + a;
                let kt = b * CELLS + a;
                assert!(
                    t.e[kt].to_bits() == block.e[kb].to_bits()
                        && t.dune[kt] == block.dune[kb]
                        && t.slip[kt] == block.slip[kb]
                        && t.ground[kt] == block.ground[kb],
                    "{DRY_CODE}: tile ({ti}, {tj}) cell ({a}, {b}) differs from the same cell in a larger window"
                );
            }
        }
        println!(
            "{DRY_CODE}: {total} dune samples, by type {kinds:?} ({:?}), {caps} cap cliff samples, {checked} stream points checked",
            crate::worldgen::dry::NAMES
        );
    }

    #[test]
    fn lakes_are_flat_and_tiles_repeat() {
        let (g, net, lf, sd) = setup();
        let (ti0, tj0) = busy_block(&net);
        let a = window(
            &g,
            &net,
            &lf,
            ti0 * CELLS,
            tj0 * CELLS,
            2 * CELLS,
            2 * CELLS,
            sd,
        );
        let b = window(
            &g,
            &net,
            &lf,
            ti0 * CELLS,
            tj0 * CELLS,
            2 * CELLS,
            2 * CELLS,
            sd,
        );
        assert!(
            a.e == b.e && a.water == b.water,
            "{CODE}: same code, different tiles"
        );
        // every lake cell sits exactly at the level of a global lake, and touching lake cells
        // share one level (water is flat)
        let levels: std::collections::BTreeSet<u32> = (0..g.n * g.n)
            .filter(|&k| g.lake[k] != 0)
            .map(|k| g.lake_level[k].to_bits())
            .collect();
        let m = net.nt * CELLS;
        let all = window(&g, &net, &lf, 0, 0, m, m, sd);
        let mut lake_cells = 0;
        for cy in 0..m {
            for cx in 0..m {
                let k = cy * m + cx;
                if all.water[k] != LAKE {
                    continue;
                }
                lake_cells += 1;
                assert!(
                    levels.contains(&all.e[k].to_bits()),
                    "{CODE}: lake cell ({cx}, {cy}) is not at a lake level"
                );
                for k2 in [k + 1, k + m] {
                    if k2 < m * m && (k2 != k + 1 || cx + 1 < m) && all.water[k2] == LAKE {
                        assert!(
                            all.e[k2] == all.e[k],
                            "{CODE}: lake surface not flat at cell ({cx}, {cy})"
                        );
                    }
                }
            }
        }
        assert!(lake_cells > 0, "{CODE}: no lake to check");
    }
}
