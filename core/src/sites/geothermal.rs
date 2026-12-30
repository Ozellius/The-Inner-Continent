//! Geothermal spots (slice 3; design GT1, GT2, PL6, PL13).
//!
//! - Around active and dormant vents: a few spots each, more on bigger and younger vents; the
//!   class (GT1) follows the vent's activity and the distance to it. A caldera's floor holds a
//!   geothermal basin. An extinct vent keeps a warm spring now and then.
//! - Away from volcanoes, warm and hot springs (classes 1 and 2 only, PL6) rise on deep faults:
//!   where a stream crosses the front of a crystalline massif; rift worlds have more.
//! - A spot sits on the lowest floor near its place and spreads over the low ground around it, so
//!   it never climbs over the land (user, 19 Dec): in a canyon only on its bed, never on a cliff,
//!   on ice or in a lake, and away from cave entrances and falls. What the ground already holds
//!   (pinnacles, dunes, the heights) stays. Only the fuming and acid fields of a vent's flanks
//!   spread on sloping ground.
//! - Its elements follow the rock (GT2): travertine terraces on limestone, sinter crust and
//!   geysers on volcanic rock, mud pots on soft rock and ash; a stream crossing a spot runs warm
//!   for a while downstream.

use super::land::Land;
use crate::worldgen::tile::{CELL_KM, LAKE, OXBOW, POND, SEA};
use crate::worldgen::volcano::{Kind, Vent};
use std::collections::BinaryHeap;

pub struct Spot {
    pub k: usize,
    /// GT1 class, 1 warm springs to 5 acid field.
    pub class: u8,
    /// Hottest water or vent, °C.
    pub temp: f64,
    /// "vent", "caldera", "extinct vent" or "fault".
    pub source: &'static str,
    /// 0 small, 1 regular, 2 big, 3 extra big (user, 19 Dec).
    pub size: u8,
    pub cells: Vec<usize>,
    pub pools: usize,
    pub geysers: usize,
    pub mud_pots: usize,
    pub fumaroles: usize,
    pub gas_hollows: usize,
    pub terraces: bool,
    pub crust: bool,
    pub rock: u8,
    /// A warm stream below it: its line, first and last point, and length, m.
    pub warm: Option<(usize, usize, usize, f64)>,
    /// Where its elements stand, for the map: (kind, cell), kinds in `MARKS`.
    pub marks: Vec<(u8, usize)>,
}

/// The element kinds of `Spot::marks`.
pub const MARKS: [&str; 5] = ["pool", "geyser", "mud pot", "fumarole", "gas hollow"];

pub struct Input<'a> {
    pub vents: &'a [Vent],
    /// Distance to the nearest crystalline massif's front, km, on the global grid.
    pub front: &'a [f32],
    pub gn: usize,
    pub gkm: f64,
    pub rift: bool,
    /// A number drawn from the world code, for the draws made once per world.
    pub world_key: f64,
    pub rock_at: &'a (dyn Fn(f64, f64) -> u8 + Sync),
    pub inside: &'a (dyn Fn(usize) -> bool + Sync),
    /// Whether a glacier covers a cell.
    pub under_ice: &'a (dyn Fn(usize) -> bool + Sync),
    /// Cells no spot may take (cave entrances, falls).
    pub blocked: &'a [bool],
    /// Canyon floors and walls, and the canyon beds among them.
    pub canyon: &'a [bool],
    pub bed: &'a [bool],
    pub cmask: &'a [bool],
    pub sd: f64,
}

fn unit(sd: f64, tag: &str, x: f64, y: f64) -> f64 {
    (super::seed(sd, tag, x, y) >> 11) as f64 / (1u64 << 53) as f64
}

fn lerp(a: [f64; 2], u: f64) -> f64 {
    a[0] + (a[1] - a[0]) * u
}

/// A spot before its placement.
struct Cand {
    x: f64,
    y: f64,
    class: u8,
    source: &'static str,
    /// 0 small, 1 regular, 2 big, 3 extra big.
    tier: u8,
    /// How far to look for its floor, km (0: the usual reach).
    search: f64,
    /// Its volcano: x, y and the reach of its spots, km.
    home: Option<(f64, f64, f64)>,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Front(std::cmp::Reverse<u32>, usize);

pub fn find(l: &Land, r: &super::rules::Geothermal, inp: &Input) -> Vec<Spot> {
    let n = l.side;
    let k_at = |x: f64, y: f64| {
        let i = ((x.max(0.0) / CELL_KM) as usize).min(n - 1);
        let j = ((y.max(0.0) / CELL_KM) as usize).min(n - 1);
        j * n + i
    };
    // ground a spot may take: dry or running water, not a cliff, ice, lake or sea; in a canyon
    // only its bed
    let ok = |k: usize| {
        (inp.inside)(k)
            && !inp.cmask[k]
            && l.ground[k] != 3
            && !inp.blocked[k]
            && !(inp.under_ice)(k)
            && !matches!(l.water[k], SEA | LAKE | POND | OXBOW)
            && (!inp.canyon[k] || inp.bed[k])
    };
    // the lowest allowed cell within `rad` km (or the nearest, for slope fields)
    let floor = |x: f64, y: f64, rad: f64, slope: bool| -> Option<usize> {
        let c = k_at(x, y);
        let (cx, cy) = (c % n, c / n);
        let rc = (rad / CELL_KM).ceil() as usize;
        let mut best: Option<(f64, usize)> = None;
        for j in cy.saturating_sub(rc)..=(cy + rc).min(n - 1) {
            for i in cx.saturating_sub(rc)..=(cx + rc).min(n - 1) {
                let d = (i as f64 - cx as f64).hypot(j as f64 - cy as f64) * CELL_KM;
                let k = j * n + i;
                if d > rad || !ok(k) {
                    continue;
                }
                let key = if slope { d } else { f64::from(l.e[k]) };
                if best.is_none_or(|b| key < b.0) {
                    best = Some((key, k));
                }
            }
        }
        best.map(|b| b.1)
    };
    // the spot's ground: a compact patch around its cell, at its own level: never more than
    // `rise` m above or below it, nor further than `compact` times the radius of a disc of its
    // area (so it never runs down a stream bed); on a slope field, nearest first
    let spread = |k0: usize, cells: usize, rise: f64, slope: bool| -> Vec<usize> {
        let z0 = f64::from(l.e[k0]);
        let rmax = ((cells as f64 / std::f64::consts::PI).sqrt() * r.compact).max(2.0);
        let mut seen = std::collections::HashSet::new();
        let mut heap = BinaryHeap::new();
        let mut out = Vec::new();
        seen.insert(k0);
        heap.push(Front(std::cmp::Reverse(0), k0));
        let (x0, y0) = ((k0 % n) as f64, (k0 / n) as f64);
        // a lobed reach, so a field on an even slope is not a disc (user: not circular)
        let (kx, ky) = l.pos(k0);
        let ph: Vec<f64> = (0..3)
            .map(|i| unit(inp.sd, &format!("geo spread {i}"), kx, ky) * std::f64::consts::TAU)
            .collect();
        let lobe = |qx: f64, qy: f64| {
            let th = (qy - y0).atan2(qx - x0);
            1.0 + 0.3 * (2.0 * th + ph[0]).sin()
                + 0.18 * (3.0 * th + ph[1]).sin()
                + 0.1 * (5.0 * th + ph[2]).sin()
        };
        while let Some(Front(_, k)) = heap.pop() {
            out.push(k);
            if out.len() >= cells {
                break;
            }
            let (x, y) = (k % n, k / n);
            for q in [
                (x > 0).then(|| k - 1),
                (x + 1 < n).then(|| k + 1),
                (y > 0).then(|| k - n),
                (y + 1 < n).then(|| k + n),
            ]
            .into_iter()
            .flatten()
            {
                let dz = (f64::from(l.e[q]) - z0).abs() * 1000.0;
                let (qx, qy) = ((q % n) as f64, (q / n) as f64);
                let dist = (qx - x0).hypot(qy - y0) / lobe(qx, qy);
                if seen.contains(&q) || !ok(q) || dz > rise || dist > rmax {
                    continue;
                }
                seen.insert(q);
                // level ground first, then nearer ground
                let key = if slope {
                    dist * 100.0
                } else {
                    dz * 100.0 + dist * 20.0
                };
                heap.push(Front(std::cmp::Reverse(key as u32), q));
            }
        }
        out
    };
    // where each stream point lies, for warm streams
    let mut on_line: std::collections::HashMap<usize, (usize, usize)> = Default::default();
    for (li, pts) in l.lines.iter().enumerate() {
        for (i, p) in pts.iter().enumerate() {
            on_line.entry(k_at(p.x, p.y)).or_insert((li, i));
        }
    }

    // a spot's size (user, 19 Dec): small or regular by class; a vent's now and then big
    let small_or_regular = |class: u8, x: f64, y: f64| -> u8 {
        u8::from(unit(inp.sd, "geo small", x, y) >= r.small_share[class as usize - 1])
    };
    let mut cand: Vec<Cand> = Vec::new();
    for v in inp.vents {
        let u = |tag: &str| unit(inp.sd, tag, v.x + v.id as f64, v.y);
        if v.age == 2 {
            if u("geo extinct") < r.extinct_share {
                let a = u("geo extinct a") * std::f64::consts::TAU;
                let d = v.r * r.reach_r * u("geo extinct d").sqrt();
                let (x, y) = (v.x + d * a.cos(), v.y + d * a.sin());
                cand.push(Cand {
                    x,
                    y,
                    class: 1,
                    source: "extinct vent",
                    tier: small_or_regular(1, x, y),
                    search: 0.0,
                    home: None,
                });
            }
            continue;
        }
        let active = v.age == 0;
        // a caldera's floor: a big geothermal basin, on its lowest dry floor (a lake often
        // fills its middle)
        if v.kind == Kind::Caldera {
            cand.push(Cand {
                x: v.x,
                y: v.y,
                class: if active { 3 } else { 2 },
                source: "caldera",
                tier: 2,
                search: v.r * r.basin_search_r,
                home: Some((v.x, v.y, v.r * r.reach_r)),
            });
        }
        let span = if active {
            r.active_spots
        } else {
            r.dormant_spots
        };
        let size = (v.r / r.ref_radius_km).sqrt().clamp(0.5, 2.0);
        let count = (lerp(span, u("geo count")) * size).round() as usize;
        for s in 0..count {
            let us = |tag: &str| unit(inp.sd, tag, v.x + s as f64 * 0.137, v.y + v.id as f64);
            let a = us("geo a") * std::f64::consts::TAU;
            let t = us("geo d");
            let d = v.r * r.reach_r * t;
            // GT1: hotter nearer the vent, cooler on a dormant one
            let rel = d / v.r.max(1e-6);
            let mut class: u8 = if rel < r.class_dist[0] {
                if us("geo acid") < r.acid_share { 5 } else { 4 }
            } else if rel < r.class_dist[1] {
                3
            } else if rel < r.class_dist[2] {
                2
            } else {
                1
            };
            if !active {
                class = class
                    .saturating_sub(r.dormant_shift)
                    .clamp(1, r.dormant_max_class);
            }
            let (x, y) = (v.x + d * a.cos(), v.y + d * a.sin());
            cand.push(Cand {
                x,
                y,
                class,
                source: "vent",
                tier: if unit(inp.sd, "geo big", x, y) < r.big_share {
                    2
                } else {
                    small_or_regular(class, x, y)
                },
                search: 0.0,
                home: Some((v.x, v.y, v.r * r.reach_r)),
            });
        }
    }
    // one extra big field on a volcanic world, now and then, never systematic (user, 19 Dec):
    // hot springs to a fuming or acid field (a valley of smokes), sought on a flat basin ringed
    // by relief
    if unit(inp.sd, "geo huge world", inp.world_key, 0.0) < r.huge_world_share {
        let pick = cand
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c.source, "vent" | "caldera"))
            .max_by(|a, b| {
                unit(inp.sd, "geo huge pick", a.1.x, a.1.y).total_cmp(&unit(
                    inp.sd,
                    "geo huge pick",
                    b.1.x,
                    b.1.y,
                ))
            })
            .map(|(i, _)| i);
        if let Some(i) = pick {
            cand[i].tier = 3;
            cand[i].class = cand[i].class.max(2);
            if let Some((_, _, reach)) = cand[i].home {
                cand[i].search = reach + r.huge_search_m / 1000.0;
            }
        }
    }
    // deep faults: where a stream crosses a crystalline massif's front (PL6, classes 1 and 2)
    let gcell = |x: f64, y: f64| {
        let i = ((x / inp.gkm) as usize).min(inp.gn - 1);
        let j = ((y / inp.gkm) as usize).min(inp.gn - 1);
        j * inp.gn + i
    };
    // a world has some deep-fault springs or none (user, 19 Dec): one factor for the world
    let wu = unit(inp.sd, "geo fault world", inp.world_key, 0.0);
    let world = if inp.rift {
        r.rift_factor * lerp(r.fault_world_factor, wu)
    } else if wu < r.fault_world_none {
        0.0
    } else {
        lerp(
            r.fault_world_factor,
            (wu - r.fault_world_none) / (1.0 - r.fault_world_none),
        )
    };
    let share = r.fault_share * world;
    for pts in &l.lines {
        let mut was = false;
        for p in pts {
            let at = inp.front.get(gcell(p.x, p.y)).copied().unwrap_or(f32::MAX);
            let now = f64::from(at) <= r.fault_front_km;
            if now
                && !was
                && p.w >= r.fault_min_width
                && unit(inp.sd, "geo fault", p.x, p.y) < share
            {
                let class = if unit(inp.sd, "geo fault class", p.x, p.y) < r.fault_hot_share {
                    2
                } else {
                    1
                };
                cand.push(Cand {
                    x: p.x,
                    y: p.y,
                    class,
                    source: "fault",
                    tier: small_or_regular(class, p.x, p.y),
                    search: 0.0,
                    home: None,
                });
            }
            was = now;
        }
    }

    // the ground's slope at a cell (rise over run)
    let slope_at = |k: usize| {
        let (x, y) = (k % n, k / n);
        let (xa, xb) = (x.saturating_sub(1), (x + 1).min(n - 1));
        let (ya, yb) = (y.saturating_sub(1), (y + 1).min(n - 1));
        let e = |i: usize, j: usize| f64::from(l.e[j * n + i]);
        let gx = (e(xb, y) - e(xa, y)) / ((xb - xa).max(1) as f64 * CELL_KM);
        let gy = (e(x, yb) - e(x, ya)) / ((yb - ya).max(1) as f64 * CELL_KM);
        gx.hypot(gy)
    };
    // an extra big field's place (user, 19 Dec: on valley floors and flats, Yellowstone-like
    // basins ringed by relief): within `rad` km, the allowed cell whose disc of `fr` km holds
    // the most flat ground near its level, plus a share for the sides where the ground rises
    // ring_rise within ring; with its flat share
    let basin = |x: f64, y: f64, rad: f64, fr: f64| -> Option<(usize, f64)> {
        let c = k_at(x, y);
        let (cx, cy) = (c % n, c / n);
        let rc = (rad / CELL_KM).ceil() as usize;
        let frc = (fr / CELL_KM) as isize;
        let ring = (r.huge_ring_m / 1000.0 / CELL_KM) as usize;
        let wide = r.wide_rise_m[1];
        let mut best: Option<(f64, usize, f64)> = None;
        for j in (cy.saturating_sub(rc)..=(cy + rc).min(n - 1)).step_by(5) {
            for i in (cx.saturating_sub(rc)..=(cx + rc).min(n - 1)).step_by(5) {
                let k = j * n + i;
                let d = (i as f64 - cx as f64).hypot(j as f64 - cy as f64) * CELL_KM;
                if d > rad || !ok(k) || slope_at(k) > r.flat_slope {
                    continue;
                }
                let z0 = f64::from(l.e[k]);
                let (mut flat, mut all) = (0usize, 0usize);
                for b in (-frc..=frc).step_by(4) {
                    for a in (-frc..=frc).step_by(4) {
                        if ((a * a + b * b) as f64).sqrt() > frc as f64 {
                            continue;
                        }
                        all += 1;
                        let (qi, qj) = (i as isize + a, j as isize + b);
                        if qi < 0 || qj < 0 || qi as usize >= n || qj as usize >= n {
                            continue;
                        }
                        let q = qj as usize * n + qi as usize;
                        if ok(q)
                            && slope_at(q) <= r.flat_slope
                            && (f64::from(l.e[q]) - z0).abs() * 1000.0 <= wide
                        {
                            flat += 1;
                        }
                    }
                }
                let share = flat as f64 / all.max(1) as f64;
                let rings = (0..16)
                    .filter(|&t| {
                        let a = f64::from(t) * std::f64::consts::TAU / 16.0;
                        (5..=ring).step_by(5).any(|s| {
                            let qi = i as f64 + a.cos() * s as f64;
                            let qj = j as f64 + a.sin() * s as f64;
                            qi >= 0.0
                                && qj >= 0.0
                                && (qi as usize) < n
                                && (qj as usize) < n
                                && (f64::from(l.e[qj as usize * n + qi as usize]) - z0) * 1000.0
                                    >= r.huge_ring_rise_m
                        })
                    })
                    .count();
                let score = share + 0.3 * rings as f64 / 16.0;
                if best.is_none_or(|b| score > b.0) {
                    best = Some((score, k, share));
                }
            }
        }
        best.map(|b| (b.1, b.2))
    };

    // place them, biggest then hottest first, apart from each other
    cand.sort_by(|a, b| {
        b.tier
            .cmp(&a.tier)
            .then(b.class.cmp(&a.class))
            .then(a.x.total_cmp(&b.x))
            .then(a.y.total_cmp(&b.y))
    });
    // (x, y, field radius km) of the spots placed
    let mut taken: Vec<(f64, f64, f64)> = Vec::new();
    let mut used = vec![false; n * n];
    let mut out = Vec::new();
    let mut at_edge = false;
    for c in cand {
        let (class, source, mut tier) = (c.class, c.source, c.tier);
        let ci = class as usize - 1;
        let slope = class >= 4 && tier <= 1;
        let rad = (r.floor_search_m / 1000.0).max(c.search);
        let mut site = None;
        if tier == 3 {
            let (hx, hy, _) = c.home.unwrap_or((c.x, c.y, 0.0));
            let fr = r.size_m[3][0] / 2000.0;
            match basin(hx, hy, rad, fr) {
                Some((k, share)) if share >= r.huge_min_flat => site = Some(k),
                // no flat ground enough around its volcano: a big field where it stood
                _ => tier = 2,
            }
        }
        let frad = if c.tier == 3 {
            r.floor_search_m / 1000.0
        } else {
            rad
        };
        let site = site.or_else(|| floor(c.x, c.y, frad, slope));
        // the first one under a glacier comes out where the ice ends, if that is not far; the
        // others are lost, so these places stay rare
        let edge = site.is_none() && !at_edge && (inp.under_ice)(k_at(c.x, c.y));
        let site = if edge {
            floor(c.x, c.y, r.ice_edge_m / 1000.0, true)
        } else {
            site
        };
        let Some(k) = site else {
            continue;
        };
        if used[k] {
            continue;
        }
        let (px, py) = l.pos(k);
        let u = |tag: &str| unit(inp.sd, tag, px, py);
        let width_m = lerp(r.size_m[tier as usize], u("geo width"));
        let field_r = if tier >= 2 { width_m / 2000.0 } else { 0.0 };
        if taken
            .iter()
            .any(|&(tx, ty, tr)| (tx - px).hypot(ty - py) < r.min_gap_m / 1000.0 + tr + field_r)
        {
            continue;
        }
        let disc = |w_m: f64| std::f64::consts::PI * (w_m / 2000.0 / CELL_KM).powi(2);
        let cells: Vec<usize> = if tier <= 1 {
            spread(
                k,
                (disc(width_m).round() as usize).max(1),
                r.floor_rise_m[ci],
                slope,
            )
        } else {
            // big and extra big fields: patches scattered over their ground, on flat ground
            // near their own level; the field is not a disc (user, 19 Dec): it stretches along
            // the flat ground it stands on (a valley floor gives a long field) and its edge is
            // lobed
            let want = (disc(width_m) * r.fill[tier as usize]).round() as usize;
            let rc = width_m / 2000.0 / CELL_KM;
            let wide = r.wide_rise_m[tier as usize - 2];
            let z0 = f64::from(l.e[k]);
            let (kx, ky) = ((k % n) as f64, (k / n) as f64);
            let fits = |q: usize| {
                ok(q)
                    && !used[q]
                    && slope_at(q) <= r.patch_slope[tier as usize - 2]
                    && (f64::from(l.e[q]) - z0).abs() * 1000.0 <= wide
            };
            // the lie of the suitable ground around it, out to twice the field's radius
            let far = 2.0 * rc;
            let fi = far.ceil() as usize;
            let mut pool: Vec<(f64, f64, usize)> = Vec::new();
            for j in ((k / n).saturating_sub(fi)..=(k / n + fi).min(n - 1)).step_by(2) {
                for i in ((k % n).saturating_sub(fi)..=(k % n + fi).min(n - 1)).step_by(2) {
                    let (dx, dy) = (i as f64 - kx, j as f64 - ky);
                    let q = j * n + i;
                    if dx.hypot(dy) <= far && fits(q) {
                        pool.push((dx, dy, q));
                    }
                }
            }
            let m = pool.len().max(1) as f64;
            let (sxx, syy, sxy) = pool.iter().fold((0.0, 0.0, 0.0), |a, p| {
                (
                    a.0 + p.0 * p.0 / m,
                    a.1 + p.1 * p.1 / m,
                    a.2 + p.0 * p.1 / m,
                )
            });
            let ang = 0.5 * (2.0 * sxy).atan2(sxx - syy);
            let tr = sxx + syy;
            let det = (sxx * syy - sxy * sxy).max(0.0);
            let disc_l = (tr * tr / 4.0 - det).max(0.0).sqrt();
            let (l1, l2) = (tr / 2.0 + disc_l, (tr / 2.0 - disc_l).max(1e-6));
            let stretch = (l1 / l2).sqrt().clamp(1.0, 2.5);
            // a lobed edge: a few waves around it, drawn from its place
            let (gx0, gy0) = l.pos(k);
            let wave: Vec<(f64, f64)> = (2..=4)
                .map(|w| {
                    let t = format!("geo lobe {w}");
                    (
                        unit(inp.sd, &t, gx0, gy0) * 0.5,
                        unit(inp.sd, &t, gy0, gx0) * std::f64::consts::TAU,
                    )
                })
                .collect();
            let reach = |dx: f64, dy: f64| {
                let (ca, sa) = (ang.cos(), ang.sin());
                let (a, b) = (dx * ca + dy * sa, -dx * sa + dy * ca);
                let th = b.atan2(a);
                let lobe = 1.0
                    + 0.3
                        * wave
                            .iter()
                            .enumerate()
                            .map(|(w, &(amp, ph))| amp * ((w as f64 + 2.0) * th + ph).cos())
                            .sum::<f64>();
                (a / (rc * stretch.sqrt())).hypot(b * stretch.sqrt() / rc) / lobe
            };
            let mut seeds: Vec<(f64, usize)> = pool
                .iter()
                .filter(|p| reach(p.0, p.1) <= 1.0)
                .map(|p| {
                    let (qx, qy) = l.pos(p.2);
                    (unit(inp.sd, "geo patch", qx, qy), p.2)
                })
                .collect();
            seeds.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut set = std::collections::HashSet::new();
            let mut centres: Vec<(f64, f64, f64)> = Vec::new();
            for q in std::iter::once(k).chain(seeds.into_iter().map(|s| s.1)) {
                if set.len() >= want {
                    break;
                }
                let (qx, qy) = ((q % n) as f64, (q / n) as f64);
                let (gx, gy) = l.pos(q);
                let pw = lerp(r.patch_m, unit(inp.sd, "geo patch w", gx, gy));
                let pr = pw / 2000.0 / CELL_KM;
                if set.contains(&q)
                    || centres
                        .iter()
                        .any(|&(cx, cy, cr)| (cx - qx).hypot(cy - qy) < (cr + pr) * 0.8)
                {
                    continue;
                }
                centres.push((qx, qy, pr));
                set.extend(spread(
                    q,
                    (disc(pw).round() as usize).max(1),
                    r.floor_rise_m[ci],
                    false,
                ));
            }
            let mut v: Vec<usize> = set.into_iter().collect();
            v.sort_unstable();
            v
        }
        .into_iter()
        .filter(|&q| !used[q])
        .collect();
        for &q in &cells {
            used[q] = true;
        }
        taken.push((px, py, field_r));
        at_edge |= edge;
        let rock = (inp.rock_at)(px, py);
        let temp = lerp(r.temp[ci], u("geo temp"));
        let area = cells.len() as f64 * CELL_KM * CELL_KM * 100.0;
        let per_ha = |rate: f64, tag: &str| ((area * rate) * (0.5 + u(tag))).round() as usize;
        let volcanic = rock == super::caves::VOLCANIC;
        let pools = if class == 4 {
            0
        } else {
            per_ha(r.pools_per_ha, "geo pools").max(1)
        };
        let geysers = if class == 3 && volcanic {
            (u("geo geysers") * (r.geysers_max * [1, 1, 2, 4][tier as usize] + 1) as f64) as usize
        } else {
            0
        };
        let mud_pots = if (3..=5).contains(&class) && rock != super::caves::LIMESTONE {
            per_ha(r.mud_per_ha, "geo mud")
        } else {
            0
        };
        let fumaroles = if class >= 3 {
            per_ha(r.fumaroles_per_ha, "geo fum").max(usize::from(class >= 4))
        } else {
            0
        };
        // gas pools in hollows: the spot's cells lower than all their neighbours
        let hollows: Vec<usize> = if class >= 4 {
            let set: std::collections::HashSet<usize> = cells.iter().copied().collect();
            cells
                .iter()
                .copied()
                .filter(|&q| {
                    let (x, y) = (q % n, q / n);
                    x > 0
                        && y > 0
                        && x + 1 < n
                        && y + 1 < n
                        && [q - 1, q + 1, q - n, q + n]
                            .iter()
                            .all(|&o| set.contains(&o) && l.e[o] > l.e[q])
                })
                .collect()
        } else {
            Vec::new()
        };
        let gas_hollows = if class >= 4 { hollows.len().max(1) } else { 0 };
        // where the elements stand: the cells in a fixed shuffled order, each element at least
        // its spacing from the others already placed (gas in the hollows, or the lowest cell)
        let marks = {
            let mut order: Vec<(f64, usize)> = cells
                .iter()
                .map(|&q| {
                    let (qx, qy) = l.pos(q);
                    (unit(inp.sd, "geo mark", qx, qy), q)
                })
                .collect();
            order.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut got: Vec<(u8, usize)> = Vec::new();
            let mut gas = hollows.clone();
            if class >= 4
                && gas.is_empty()
                && let Some(&q) = cells.iter().min_by(|&&a, &&b| l.e[a].total_cmp(&l.e[b]))
            {
                gas.push(q);
            }
            for q in gas {
                got.push((4, q));
            }
            // (spacing, m: geysers stand apart, pools and vents closer)
            for (kind, count, gap_m) in [
                (1u8, geysers, 80.0),
                (0, pools, 28.0),
                (2, mud_pots, 24.0),
                (3, fumaroles, 24.0),
            ] {
                let mut left = count;
                for &(_, q) in &order {
                    if left == 0 {
                        break;
                    }
                    let (qx, qy) = l.pos(q);
                    let far = got.iter().all(|&(_, o)| {
                        let (ox, oy) = l.pos(o);
                        (qx - ox).hypot(qy - oy) * 1000.0 >= gap_m
                    });
                    if far {
                        got.push((kind, q));
                        left -= 1;
                    }
                }
            }
            got
        };
        // a stream through it runs warm downstream until it cools to warm_until
        let warm = cells
            .iter()
            .find_map(|q| on_line.get(q))
            .and_then(|&(li, i0)| {
                let pts = &l.lines[li];
                if pts[i0].w < r.warm_min_width || temp <= r.warm_until {
                    return None;
                }
                let reach =
                    (temp - r.warm_until) / r.cool_per_km * (pts[i0].w / 5.0).sqrt().max(0.5);
                let mut d = 0.0;
                let mut j = i0;
                while j + 1 < pts.len() && d < reach {
                    d += (pts[j + 1].x - pts[j].x).hypot(pts[j + 1].y - pts[j].y);
                    j += 1;
                }
                (j > i0).then_some((li, i0, j, d * 1000.0))
            });
        out.push(Spot {
            k,
            class,
            temp,
            source,
            size: tier,
            cells,
            pools,
            geysers,
            mud_pots,
            fumaroles,
            gas_hollows,
            terraces: class <= 2 && rock == super::caves::LIMESTONE,
            crust: class >= 3 && volcanic,
            rock,
            warm,
            marks,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// In a canyon a spot only takes the bed, never the walls (user, 19 Dec).
    #[test]
    fn in_a_canyon_only_the_bed() {
        let side = 120;
        let l = Land::test(side, |x, _| 1.0 + (x - 1.2).abs() * 0.3);
        let vent = Vent {
            kind: Kind::Cone,
            x: 1.2,
            y: 1.2,
            r: 0.1,
            h: 0.2,
            age: 0,
            id: 0,
            brk: None,
            hum: None,
            an: 0.0,
            el: 0.0,
            dm: 0.0,
            na: 0.0,
            hummocks: Vec::new(),
            horse: None,
        };
        // the whole land is one canyon; its bed is the band of columns 50 to 70
        let canyon = vec![true; side * side];
        let bed: Vec<bool> = (0..side * side)
            .map(|k| (50..=70).contains(&(k % side)))
            .collect();
        let none = vec![false; side * side];
        let front = vec![f32::MAX; 4];
        let inp = Input {
            vents: std::slice::from_ref(&vent),
            front: &front,
            gn: 2,
            gkm: 1.2,
            rift: false,
            world_key: 0.0,
            rock_at: &|_, _| 3,
            inside: &|_| true,
            under_ice: &|_| false,
            blocked: &none,
            canyon: &canyon,
            bed: &bed,
            cmask: &none,
            sd: 3.0,
        };
        let r = crate::sites::rules::load().unwrap().geothermal;
        let spots = find(&l, &r, &inp);
        assert!(!spots.is_empty());
        for s in &spots {
            assert!(
                s.cells.iter().all(|&k| bed[k]),
                "a spot left the canyon bed"
            );
        }
    }
}
