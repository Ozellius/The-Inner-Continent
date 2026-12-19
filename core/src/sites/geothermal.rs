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
}

pub struct Input<'a> {
    pub vents: &'a [Vent],
    /// Distance to the nearest crystalline massif's front, km, on the global grid.
    pub front: &'a [f32],
    pub gn: usize,
    pub gkm: f64,
    pub rift: bool,
    pub rock_at: &'a (dyn Fn(f64, f64) -> u8 + Sync),
    pub inside: &'a (dyn Fn(usize) -> bool + Sync),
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
                let dist = ((q % n) as f64 - x0).hypot((q / n) as f64 - y0);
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

    // candidates: (x, y, class, source, area factor)
    // (x, y, class, source, area factor, search radius km)
    type Cand = (f64, f64, u8, &'static str, f64, f64);
    let mut cand: Vec<Cand> = Vec::new();
    for v in inp.vents {
        let u = |tag: &str| unit(inp.sd, tag, v.x + v.id as f64, v.y);
        if v.age == 2 {
            if u("geo extinct") < r.extinct_share {
                let a = u("geo extinct a") * std::f64::consts::TAU;
                let d = v.r * r.reach_r * u("geo extinct d").sqrt();
                cand.push((
                    v.x + d * a.cos(),
                    v.y + d * a.sin(),
                    1,
                    "extinct vent",
                    1.0,
                    0.0,
                ));
            }
            continue;
        }
        let active = v.age == 0;
        // a caldera's floor: a geothermal basin, on its lowest dry floor (a lake often fills
        // its middle)
        if v.kind == Kind::Caldera {
            cand.push((
                v.x,
                v.y,
                if active { 3 } else { 2 },
                "caldera",
                r.basin_area,
                v.r * r.basin_search_r,
            ));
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
            cand.push((
                v.x + d * a.cos(),
                v.y + d * a.sin(),
                class,
                "vent",
                1.0,
                0.0,
            ));
        }
    }
    // deep faults: where a stream crosses a crystalline massif's front (PL6, classes 1 and 2)
    let gcell = |x: f64, y: f64| {
        let i = ((x / inp.gkm) as usize).min(inp.gn - 1);
        let j = ((y / inp.gkm) as usize).min(inp.gn - 1);
        j * inp.gn + i
    };
    let share = r.fault_share * if inp.rift { r.rift_factor } else { 1.0 };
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
                cand.push((p.x, p.y, class, "fault", 1.0, 0.0));
            }
            was = now;
        }
    }

    // place them, hottest first, apart from each other
    cand.sort_by(|a, b| {
        b.2.cmp(&a.2)
            .then(a.0.total_cmp(&b.0))
            .then(a.1.total_cmp(&b.1))
    });
    let mut taken: Vec<(f64, f64)> = Vec::new();
    let mut used = vec![false; n * n];
    let mut out = Vec::new();
    for (x, y, class, source, area_f, search) in cand {
        let ci = class as usize - 1;
        let slope = class >= 4;
        let Some(k) = floor(x, y, (r.floor_search_m / 1000.0).max(search), slope) else {
            continue;
        };
        if used[k] {
            continue;
        }
        let (px, py) = l.pos(k);
        if taken
            .iter()
            .any(|&(tx, ty)| (tx - px).hypot(ty - py) * 1000.0 < r.min_gap_m)
        {
            continue;
        }
        let u = |tag: &str| unit(inp.sd, tag, px, py);
        let ha = lerp(r.area_ha[ci], u("geo area")) * area_f;
        let cells_want = ((ha / (CELL_KM * CELL_KM * 100.0)).round() as usize).max(1);
        let cells: Vec<usize> = spread(k, cells_want, r.floor_rise_m[ci], slope)
            .into_iter()
            .filter(|&q| !used[q])
            .collect();
        for &q in &cells {
            used[q] = true;
        }
        taken.push((px, py));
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
            (u("geo geysers") * (r.geysers_max + 1) as f64) as usize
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
        let gas_hollows = if class >= 4 {
            let set: std::collections::HashSet<usize> = cells.iter().copied().collect();
            cells
                .iter()
                .filter(|&&q| {
                    let (x, y) = (q % n, q / n);
                    x > 0
                        && y > 0
                        && x + 1 < n
                        && y + 1 < n
                        && [q - 1, q + 1, q - n, q + n]
                            .iter()
                            .all(|&o| set.contains(&o) && l.e[o] > l.e[q])
                })
                .count()
                .max(1)
        } else {
            0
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
            rock_at: &|_, _| 3,
            inside: &|_| true,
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
