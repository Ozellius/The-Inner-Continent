//! Special places, natural rarities (slice 5; user, 20 Dec): places that break the pattern of
//! their surroundings but that the world can explain, the explanation kept in `why`. Eleven
//! kinds (inselberg, doline far from limestone, island in a lake, frost hollow keeping summer
//! snow, natural arch, waterfall into a hole, natural bridge, erratic, lake with two outlets,
//! rock pillar or sea stack, open fissure) and the two oldest trees (a treeline survivor and an
//! old-forest giant). Counts per 100 km world are drawn in their ranges, fewer where few spots
//! fit, none where nothing explains them. Some change the ground a little (PL13, extended by the
//! user): those changes are kept on the place (zone, line, measures) and drawn from the index.
//! Rules in `data/game/sites/specials.json`.

use super::land::Land;
use super::water::Lake;
use crate::worldgen::global::Global;
use crate::worldgen::landforms::{INSELBERG, Landforms, TOR};
use crate::worldgen::noise::h2;
use crate::worldgen::tile::{CELL_KM, DRY, LAKE, RIVER, SEA, STREAM};
use crate::worldgen::units;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub struct Rules {
    /// Count range per 100 km world, by kind.
    pub counts: BTreeMap<String, [usize; 2]>,
    /// Least spacing between two places of one kind, km.
    pub spacing_km: f64,
    /// Doline far from limestone: least distance to limestone, km; radius and depth, m.
    pub doline_far_km: f64,
    pub doline_r_m: [f64; 2],
    pub doline_depth_m: [f64; 2],
    /// Frost hollow: least enclosure, m; mean temperature at the floor, °C; snow patch radius, m.
    pub hollow_depth_m: f64,
    pub hollow_t: [f64; 2],
    pub hollow_snow_m: [f64; 2],
    /// Natural arch: least slope (rise over run) of the wall; span, m.
    pub arch_slope: f64,
    pub arch_span_m: [f64; 2],
    /// Waterfall into a hole: least drop above the swallow hole, m.
    pub hole_drop_m: f64,
    /// Natural bridge: least rise of the rib on both sides of the stream, m; span, m.
    pub bridge_rise_m: f64,
    pub bridge_span_m: [f64; 2],
    /// Erratic: smallest block, m.
    pub erratic_m: f64,
    /// Lake with two outlets: smallest lake, ha; highest second gap above the water, m.
    pub outlet_lake_ha: f64,
    pub outlet_gap_m: f64,
    /// Pillar or stack: height and radius, m.
    pub pillar_h_m: [f64; 2],
    pub pillar_r_m: [f64; 2],
    /// Open fissure: length, depth, width, m.
    pub fissure_len_m: [f64; 2],
    pub fissure_depth_m: [f64; 2],
    pub fissure_w_m: [f64; 2],
    /// Oldest trees: the survivor's coldest and warmest floor, °C, least slope, most rain, mm;
    /// the giant's least forest share within 300 m and least rain, mm.
    pub survivor_t: [f64; 2],
    pub survivor_slope: f64,
    pub survivor_p_mm: f64,
    pub giant_forest: f64,
    pub giant_p_mm: f64,
    /// Lattice step for the searches, cells of 20 m.
    pub step_cells: usize,
}

pub fn load() -> Result<Rules, String> {
    serde_json::from_str(include_str!("../../../data/game/sites/specials.json"))
        .map_err(|e| format!("data/game/sites/specials.json: {e}"))
}

/// One special place.
pub struct Spec {
    pub kind: &'static str,
    pub x: f64,
    pub y: f64,
    pub why: String,
    pub m: Vec<(&'static str, f64)>,
    pub line: Vec<Vec<[f32; 2]>>,
    pub marks: Vec<(&'static str, f32, f32)>,
    /// Cells it changes or covers.
    pub zone: Vec<usize>,
    /// Rarity rank for the homes of the uniques (1 the rarest).
    pub rank: u8,
}

/// Inputs from the rest of the index.
pub struct Inputs<'a> {
    pub l: &'a Land,
    pub g: &'a Global,
    pub lf: &'a Landforms,
    pub lakes: &'a [Lake],
    pub sd: f64,
    /// A number from the whole world code, so worlds sharing a seed still differ.
    pub salt: f64,
    pub rock_at: &'a dyn Fn(f64, f64) -> u8,
    pub inside: &'a dyn Fn(usize) -> bool,
    /// Whether a glacier covers a cell: a place there goes to the next best spot.
    pub under_ice: &'a dyn Fn(usize) -> bool,
    /// Swallow holes: (x, y) km.
    pub holes: Vec<(f64, f64)>,
    /// Share of forest within r km of (x, y).
    pub forest: &'a dyn Fn(f64, f64, f64) -> f64,
}

const ROCKS: [&str; 4] = ["crystalline", "limestone", "soft rock", "volcanic rock"];

pub fn find(inp: &Inputs, r: &Rules) -> Vec<Spec> {
    let l = inp.l;
    let g = inp.g;
    let n = l.side;
    let st = r.step_cells.max(1);
    let size_km = n as f64 * CELL_KM;
    let gk = g.m / 1000.0;
    let gi = |x: f64, y: f64| {
        let i = ((x / gk).max(0.0) as usize).min(g.n - 1);
        let j = ((y / gk).max(0.0) as usize).min(g.n - 1);
        j * g.n + i
    };
    let cell = |x: f64, y: f64| -> Option<usize> {
        let (i, j) = ((x / CELL_KM).floor(), (y / CELL_KM).floor());
        (i >= 0.0 && j >= 0.0 && (i as usize) < n && (j as usize) < n)
            .then(|| l.k(i as usize, j as usize))
    };
    let em = |k: usize| f64::from(l.e[k]) * 1000.0;
    let at_m = |x: f64, y: f64| cell(x, y).map(em);
    let slope = |k: usize| {
        let (cx, cy) = (k % n, k / n);
        let mut s: f64 = 0.0;
        for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
            let (a, b) = (cx as i64 + dx, cy as i64 + dy);
            if a >= 0 && b >= 0 && a < n as i64 && b < n as i64 {
                s = s.max((em(l.k(a as usize, b as usize)) - em(k)).abs() / (CELL_KM * 1000.0));
            }
        }
        s
    };
    let temp = |x: f64, y: f64, e_km: f64| {
        let c = gi(x, y);
        f64::from(g.t[c]) - 6.5 * (e_km - f64::from(g.t_at[c]))
    };
    let rain = |x: f64, y: f64| f64::from(g.p_eff[gi(x, y)]);
    // how many of a kind this world gets (scaled to its size), drawn in the kind's range
    let count = |kind: &str, ti: usize| -> usize {
        let [lo, hi] = r.counts.get(kind).copied().unwrap_or([0, 0]);
        let sc = size_km / 100.0;
        let (lo, hi) = (
            (lo as f64 * sc).round() as usize,
            (hi as f64 * sc).round() as usize,
        );
        let u = h2(ti as f64, inp.salt, inp.sd + 3577.0);
        if std::env::var("SITES_DEBUG").is_ok() {
            eprintln!(
                "special count {kind}: u {u:.3}, range {lo} to {hi}, salt {:.3}",
                inp.salt
            );
        }
        (lo + (u * (hi - lo + 1) as f64) as usize).min(hi)
    };
    let pick = |k: usize, ti: usize| h2(k as f64, ti as f64, inp.sd + 3578.0);
    let lerp = |a: [f64; 2], u: f64| a[0] + (a[1] - a[0]) * u;
    // choose up to `want` of the candidates (cell, score; higher first, ties by the hash),
    // spaced apart
    let choose = |mut cand: Vec<(usize, f64)>, want: usize, ti: usize| -> Vec<usize> {
        // (SITES_DEBUG=1: how many spots each kind had, and how many it wanted)
        if std::env::var("SITES_DEBUG").is_ok() {
            eprintln!(
                "special kind {ti}: {} candidates, {want} wanted",
                cand.len()
            );
        }
        cand.sort_by(|a, b| {
            b.1.total_cmp(&a.1)
                .then(pick(a.0, ti).total_cmp(&pick(b.0, ti)))
        });
        let mut out: Vec<usize> = Vec::new();
        for (k, _) in cand {
            if out.len() >= want {
                break;
            }
            let (x, y) = l.pos(k);
            if out.iter().all(|&o| {
                let (a, b) = l.pos(o);
                (a - x).hypot(b - y) >= r.spacing_km
            }) && !(inp.under_ice)(k)
            {
                out.push(k);
            }
        }
        out
    };
    let disc = |x: f64, y: f64, rad_m: f64| -> Vec<usize> {
        let rc = (rad_m / 1000.0 / CELL_KM).ceil() as i64;
        let Some(k0) = cell(x, y) else { return vec![] };
        let (cx, cy) = ((k0 % n) as i64, (k0 / n) as i64);
        let mut v = Vec::new();
        for dy in -rc..=rc {
            for dx in -rc..=rc {
                let (a, b) = (cx + dx, cy + dy);
                if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                    continue;
                }
                let k = l.k(a as usize, b as usize);
                let (px, py) = l.pos(k);
                if (px - x).hypot(py - y) * 1000.0 <= rad_m.max(CELL_KM * 500.0) {
                    v.push(k);
                }
            }
        }
        v
    };
    // the lattice of dry land samples
    let mut samp: Vec<usize> = Vec::new();
    for cy in (st / 2..n).step_by(st) {
        for cx in (st / 2..n).step_by(st) {
            let k = l.k(cx, cy);
            if (inp.inside)(k) && l.water[k] == DRY && !l.sea(k) && l.ground[k] != 3 {
                samp.push(k);
            }
        }
    }
    let rock_of = |k: usize| {
        let (x, y) = l.pos(k);
        (inp.rock_at)(x, y)
    };
    let dry_soft = |k: usize| {
        let (x, y) = l.pos(k);
        rock_of(k) == 2 && (rain(x, y) < 500.0 || g.units.kind_at(x, y) == units::CANYON)
    };
    let mut out: Vec<Spec> = Vec::new();

    // 1. inselbergs: the tallest bare domes alone on their plains
    {
        let mut c: Vec<(usize, f64)> = inp
            .lf
            .items
            .iter()
            .filter(|f| f.kind == INSELBERG)
            .filter_map(|f| {
                cell(f.x, f.y)
                    .filter(|&k| (inp.inside)(k))
                    .map(|k| (k, f.h))
            })
            .collect();
        c.sort_by(|a, b| b.1.total_cmp(&a.1));
        for k in choose(c.clone(), count("inselberg", 1), 1) {
            let hh = c.iter().find(|q| q.0 == k).map_or(0.0, |q| q.1) * 1000.0;
            let (x, y) = l.pos(k);
            out.push(Spec {
                kind: "inselberg",
                x,
                y,
                why: format!("inselberg rising {hh:.0} m alone from the plain: a dome of granite once buried, laid bare as the softer ground round it wore away"),
                m: vec![("height_m", hh)],
                line: vec![],
                marks: vec![],
                zone: vec![],
                rank: 11,
            });
        }
    }

    // 2. a doline far from limestone: a buried lens of gypsum dissolving in soft rock
    {
        // limestone on a 1 km grid
        let nb = (size_km.ceil() as usize).max(1);
        let lime: Vec<(f64, f64)> = (0..nb * nb)
            .filter_map(|i| {
                let (x, y) = ((i % nb) as f64 + 0.5, (i / nb) as f64 + 0.5);
                ((inp.rock_at)(x, y) == 1).then_some((x, y))
            })
            .collect();
        let far = |x: f64, y: f64| {
            lime.iter()
                .map(|&(a, b)| (a - x).hypot(b - y))
                .fold(f64::INFINITY, f64::min)
        };
        let c: Vec<(usize, f64)> = samp
            .iter()
            .step_by(4)
            .filter(|&&k| rock_of(k) == 2 && slope(k) < 0.05)
            .filter_map(|&k| {
                let (x, y) = l.pos(k);
                let d = far(x, y);
                (d >= r.doline_far_km).then_some((k, 0.0))
            })
            .collect();
        for k in choose(c, count("doline far from limestone", 2), 2) {
            let (x, y) = l.pos(k);
            let u = pick(k, 20);
            let (rad, dep) = (lerp(r.doline_r_m, u), lerp(r.doline_depth_m, pick(k, 21)));
            let d = far(x, y);
            out.push(Spec {
                kind: "doline far from limestone",
                x,
                y,
                why: format!("a sinkhole {:.0} m across and {dep:.0} m deep in soft rock, {}: a lens of gypsum buried below has dissolved and the ground has sagged into it", 2.0 * rad, if d.is_finite() { format!("{d:.0} km from the nearest limestone") } else { "in a world with no limestone".to_string() }),
                m: vec![("radius_m", rad), ("depth_m", dep)],
                line: vec![],
                marks: vec![("doline", x as f32, y as f32)],
                zone: disc(x, y, rad),
                rank: 4,
            });
        }
    }

    // 3. an island in a lake: a lone island in a small lake
    {
        let ha = CELL_KM * CELL_KM * 100.0;
        let mut c: Vec<(usize, f64)> = Vec::new();
        for la in inp.lakes {
            let a = la.cells as f64 * ha;
            if la.islands.len() == 1 && la.islands[0].rise >= 2.0 && (1.0..=300.0).contains(&a) {
                let is = &la.islands[0];
                if (inp.inside)(is.k) {
                    c.push((is.k, is.rise + 10.0 * (is.cells as f64 * ha / a)));
                }
            }
        }
        for k in choose(c, count("island in a lake", 3), 3) {
            let (x, y) = l.pos(k);
            let la = inp
                .lakes
                .iter()
                .find(|la| la.islands.iter().any(|i| i.k == k));
            let (a, rise) = la.map_or((0.0, 0.0), |la| (la.cells as f64 * ha, la.islands[0].rise));
            out.push(Spec {
                kind: "island in a lake",
                x,
                y,
                why: format!("the only island of a {a:.0} ha lake, rising {rise:.0} m from the water: a knob of harder ground the lake rose round"),
                m: vec![("lake_ha", a), ("rise_m", rise)],
                line: vec![],
                marks: vec![],
                zone: vec![],
                rank: 10,
            });
        }
    }

    // 4. a frost hollow: a closed hollow where cold air pools, snow kept all summer
    {
        let enclosure = |k: usize| -> f64 {
            let (x, y) = l.pos(k);
            let e0 = em(k);
            let mut least = f64::INFINITY;
            for a in 0..12 {
                let t = a as f64 * std::f64::consts::TAU / 12.0;
                let mut top = f64::NEG_INFINITY;
                for d in [0.04, 0.08, 0.12] {
                    if let Some(h) = at_m(x + t.cos() * d, y + t.sin() * d) {
                        top = top.max(h);
                    }
                }
                least = least.min(top - e0);
            }
            least
        };
        let c: Vec<(usize, f64)> = samp
            .iter()
            .filter_map(|&k| {
                let (x, y) = l.pos(k);
                let t = temp(x, y, f64::from(l.e[k]));
                if t < r.hollow_t[0] || t > r.hollow_t[1] {
                    return None;
                }
                let d = enclosure(k);
                (d >= r.hollow_depth_m).then_some((k, d))
            })
            .collect();
        for k in choose(c.clone(), count("frost hollow", 4), 4) {
            let (x, y) = l.pos(k);
            let d = c.iter().find(|q| q.0 == k).map_or(0.0, |q| q.1);
            let rad = lerp(r.hollow_snow_m, pick(k, 40));
            out.push(Spec {
                kind: "frost hollow",
                x,
                y,
                why: format!("a closed hollow {d:.0} m deep where the cold air of still nights pools: a patch of snow lies in its floor all summer"),
                m: vec![("depth_m", d), ("snow_r_m", rad)],
                line: vec![],
                marks: vec![],
                zone: disc(x, y, rad),
                rank: 7,
            });
        }
    }

    // 5. a natural arch: a hole through a thin fin of limestone or sandstone
    {
        let c: Vec<(usize, f64)> = samp
            .iter()
            .filter(|&&k| {
                l.ground[k] == 1 && slope(k) >= r.arch_slope && (rock_of(k) == 1 || dry_soft(k))
            })
            .map(|&k| (k, 0.0))
            .collect();
        for k in choose(c, count("natural arch", 5), 5) {
            let (x, y) = l.pos(k);
            let span = lerp(r.arch_span_m, pick(k, 50));
            out.push(Spec {
                kind: "natural arch",
                x,
                y,
                why: format!("a natural arch {span:.0} m across in a {} wall: weathering along a joint opened a hole through a thin fin of rock", ROCKS[rock_of(k).min(3) as usize]),
                m: vec![("span_m", span)],
                line: vec![],
                marks: vec![("arch", x as f32, y as f32)],
                zone: vec![],
                rank: 5,
            });
        }
    }

    // 6. a waterfall into a hole: a stream dropping straight into a swallow hole
    {
        let mut c: Vec<(usize, f64)> = Vec::new();
        // per hole: the drop of the last 300 m (the cascade), the fall's own height and its lip
        let mut drops: BTreeMap<usize, (f64, f64, (f64, f64))> = BTreeMap::new();
        for &(hx, hy) in &inp.holes {
            let Some(k) = cell(hx, hy) else { continue };
            if !(inp.inside)(k) {
                continue;
            }
            // a fall already there, or the stream's drop over the last 300 m before the hole, its
            // last 60 m gathered into the fall (PL13, extended)
            let fall = l
                .falls
                .iter()
                .filter(|f| (f.foot.0 - hx).hypot(f.foot.1 - hy) < 0.12)
                .map(|f| (f.h, f.h, f.lip))
                .max_by(|a, b| a.0.total_cmp(&b.0));
            let stream = l
                .lines
                .iter()
                .filter_map(|ln| {
                    let (i, d) = ln
                        .iter()
                        .enumerate()
                        .map(|(i, p)| (i, (p.x - hx).hypot(p.y - hy)))
                        .min_by(|a, b| a.1.total_cmp(&b.1))?;
                    (d < 0.04).then_some((ln, i))
                })
                .map(|(ln, i)| {
                    let back = |km: f64| {
                        let mut j = i;
                        let mut run = 0.0;
                        while j > 0 && run < km {
                            run += (ln[j].x - ln[j - 1].x).hypot(ln[j].y - ln[j - 1].y);
                            j -= 1;
                        }
                        j
                    };
                    let (j3, j6) = (back(0.3), back(0.06));
                    let dh = (ln[j3].z - ln[i].z) * 1000.0;
                    let fall = ((ln[j6].z - ln[i].z) * 1000.0).clamp(r.hole_drop_m.min(dh), dh);
                    (dh, fall, (ln[j6].x, ln[j6].y))
                })
                .max_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((dh, fh, lip)) = fall.or(stream)
                && dh >= r.hole_drop_m
            {
                c.push((k, dh));
                drops.insert(k, (dh, fh, lip));
            }
        }
        for k in choose(c, count("waterfall into a hole", 6), 6) {
            let (x, y) = l.pos(k);
            let (dh, fh, lip) = drops[&k];
            out.push(Spec {
                kind: "waterfall into a hole",
                x,
                y,
                why: if dh > fh + 2.0 {
                    format!("a stream comes down {dh:.0} m of steep rock and ends in a fall of {fh:.0} m straight into a swallow hole, gone underground; a cave opens at the foot of the fall")
                } else {
                    format!("a stream falls {fh:.0} m straight into a swallow hole, gone underground; a cave opens at the foot of the fall")
                },
                m: vec![("drop_m", dh), ("fall_m", fh)],
                // the fall: lip to foot
                line: vec![vec![[lip.0 as f32, lip.1 as f32], [x as f32, y as f32]]],
                marks: vec![("hole", x as f32, y as f32)],
                zone: vec![],
                rank: 2,
            });
        }
    }

    // 7. a natural bridge: a stream through a narrow rib of limestone or sandstone
    {
        let mut c: Vec<(usize, f64)> = Vec::new();
        let mut info: BTreeMap<usize, (f64, f64, f64)> = BTreeMap::new();
        for ln in &l.lines {
            for i in (3..ln.len().saturating_sub(3)).step_by(5) {
                let p = &ln[i];
                let Some(k) = cell(p.x, p.y) else { continue };
                if !(inp.inside)(k) {
                    continue;
                }
                let rk = (inp.rock_at)(p.x, p.y);
                if rk != 1
                    && !(rk == 2
                        && (rain(p.x, p.y) < 500.0 || g.units.kind_at(p.x, p.y) == units::CANYON))
                {
                    continue;
                }
                let (a, b) = (&ln[i - 3], &ln[i + 3]);
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let d = dx.hypot(dy).max(1e-9);
                let (nx, ny) = (-dy / d, dx / d);
                let z = p.z * 1000.0;
                let rise = |s: f64| -> f64 {
                    [0.02, 0.04]
                        .iter()
                        .filter_map(|&o| at_m(p.x + nx * o * s, p.y + ny * o * s))
                        .fold(f64::INFINITY, f64::min)
                        - z
                };
                let lo = rise(1.0).min(rise(-1.0));
                if lo.is_finite() && lo >= r.bridge_rise_m {
                    c.push((k, lo));
                    info.insert(k, (nx, ny, lo));
                }
            }
        }
        for k in choose(c, count("natural bridge", 7), 7) {
            let (x, y) = l.pos(k);
            let (nx, ny, lo) = info[&k];
            let span = lerp(r.bridge_span_m, pick(k, 70));
            let hs = span / 2000.0;
            out.push(Spec {
                kind: "natural bridge",
                x,
                y,
                why: format!("a stream runs under a rock span {span:.0} m long, {lo:.0} m above the water: it cut through the foot of a narrow rib along a joint and the roof held"),
                m: vec![("span_m", span), ("height_m", lo)],
                line: vec![vec![[(x - nx * hs) as f32, (y - ny * hs) as f32], [(x + nx * hs) as f32, (y + ny * hs) as f32]]],
                marks: vec![],
                zone: vec![],
                rank: 3,
            });
        }
    }

    // 8. erratics: the biggest lone blocks left by old ice, on other rock preferred
    {
        let near_tor = |x: f64, y: f64| {
            inp.lf.items.iter().any(|f| {
                (f.kind == TOR || f.kind == INSELBERG) && (f.x - x).hypot(f.y - y) < 2.0 * f.r + 0.3
            })
        };
        let c: Vec<(usize, f64)> = inp
            .lf
            .boulders
            .iter()
            .filter(|b| b[2] >= r.erratic_m && !near_tor(b[0], b[1]))
            .filter_map(|b| {
                let k = cell(b[0], b[1]).filter(|&k| (inp.inside)(k))?;
                let other = (inp.rock_at)(b[0], b[1]) != 0;
                // (flat ground first among blocks of like size: user, 20 Dec)
                let flat = ((0.15 - slope(k)) / 0.12).clamp(0.0, 1.0);
                Some((k, b[2] + 4.0 * flat + if other { 100.0 } else { 0.0 }))
            })
            .collect();
        for k in choose(c.clone(), count("erratic", 8), 8) {
            let (x, y) = l.pos(k);
            let s = inp
                .lf
                .boulders
                .iter()
                .filter(|b| cell(b[0], b[1]) == Some(k))
                .map(|b| b[2])
                .fold(0.0, f64::max);
            let rk = rock_of(k);
            out.push(Spec {
                kind: "erratic",
                x,
                y,
                why: if rk != 0 {
                    format!("a block of crystalline rock {s:.0} m high lying alone on {}: the ice of the last cold age carried it here", ROCKS[rk.min(3) as usize])
                } else {
                    format!("a block {s:.0} m high lying alone where the ice of the last cold age left it")
                },
                m: vec![("size_m", s)],
                line: vec![],
                marks: vec![],
                zone: vec![],
                rank: 8,
            });
        }
    }

    // 9. a lake with two outlets: a second gap in its rim at almost the water's level
    {
        let ha = CELL_KM * CELL_KM * 100.0;
        let mut c: Vec<(usize, f64)> = Vec::new();
        let mut paths: BTreeMap<usize, (Vec<[f32; 2]>, f64, f64)> = BTreeMap::new();
        for la in inp.lakes {
            let a = la.cells as f64 * ha;
            if a < r.outlet_lake_ha || !(inp.inside)(la.k) {
                continue;
            }
            let part: std::collections::HashSet<usize> = la.part.iter().copied().collect();
            let mut rim: Vec<usize> = Vec::new();
            for &k in &la.part {
                let (cx, cy) = (k % n, k / n);
                for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                    let (u, v) = (cx as i64 + dx, cy as i64 + dy);
                    if u < 0 || v < 0 || u >= n as i64 || v >= n as i64 {
                        continue;
                    }
                    let kk = l.k(u as usize, v as usize);
                    if !part.contains(&kk) && (l.water[kk] == DRY || l.water[kk] == STREAM) {
                        rim.push(kk);
                    }
                }
            }
            let Some(&out1) = rim.iter().min_by(|&&p, &&q| l.e[p].total_cmp(&l.e[q])) else {
                continue;
            };
            let (ox, oy) = l.pos(out1);
            let level = la.level * 1000.0;
            let Some(&out2) = rim
                .iter()
                .filter(|&&k| {
                    let (x, y) = l.pos(k);
                    (x - ox).hypot(y - oy) > 0.3 && l.water[k] == DRY
                })
                .min_by(|&&p, &&q| l.e[p].total_cmp(&l.e[q]))
            else {
                continue;
            };
            let gap = em(out2) - level;
            if gap > r.outlet_gap_m {
                continue;
            }
            // the second stream: down the steepest way to other water
            let mut path = vec![out2];
            let mut cur = out2;
            let mut ok = false;
            for _ in 0..80 {
                let (cx, cy) = (cur % n, cur / n);
                let mut best = cur;
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        let (u, v) = (cx as i64 + dx, cy as i64 + dy);
                        if u < 0 || v < 0 || u >= n as i64 || v >= n as i64 {
                            continue;
                        }
                        let kk = l.k(u as usize, v as usize);
                        if !part.contains(&kk) && l.e[kk] < l.e[best] {
                            best = kk;
                        }
                    }
                }
                if best == cur {
                    break;
                }
                cur = best;
                path.push(cur);
                let w = l.water[cur];
                if w == STREAM || w == RIVER || w == LAKE || w == SEA {
                    ok = true;
                    break;
                }
            }
            let (ex, ey) = l.pos(cur);
            if !ok || path.len() < 5 || (ex - ox).hypot(ey - oy) < 0.4 {
                continue;
            }
            c.push((out2, -gap));
            paths.insert(
                out2,
                (
                    path.iter()
                        .map(|&k| {
                            let (x, y) = l.pos(k);
                            [x as f32, y as f32]
                        })
                        .collect(),
                    gap,
                    a,
                ),
            );
        }
        for k in choose(c, count("lake with two outlets", 9), 9) {
            let (x, y) = l.pos(k);
            let (line, gap, a) = paths[&k].clone();
            out.push(Spec {
                kind: "lake with two outlets",
                x,
                y,
                why: format!("a {a:.0} ha lake that spills both ways: a second gap in its rim lies {}, and a small stream leaves by it into another valley", if gap < 0.1 { "level with the water".to_string() } else { format!("{gap:.1} m above the water") }),
                m: vec![("gap_m", gap.max(0.0)), ("lake_ha", a)],
                line: vec![line],
                marks: vec![],
                zone: vec![],
                rank: 1,
            });
        }
    }

    // 10. rock pillars and sea stacks
    {
        let mut c: Vec<(usize, f64)> = Vec::new();
        let mut sea_at: BTreeMap<usize, bool> = BTreeMap::new();
        // sea stacks: off cliffed coasts
        for &k in &samp {
            let (cx, cy) = (k % n, k / n);
            let (x, y) = l.pos(k);
            if em(k) < 20.0 {
                continue;
            }
            for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                let (u, v) = (cx as i64 + dx * 5, cy as i64 + dy * 5);
                if u < 0 || v < 0 || u >= n as i64 || v >= n as i64 {
                    continue;
                }
                let kk = l.k(u as usize, v as usize);
                if l.sea(kk) {
                    let (sx, sy) = (x + dx as f64 * 0.12, y + dy as f64 * 0.12);
                    if let Some(ks) = cell(sx, sy).filter(|&q| l.sea(q) && (inp.inside)(q)) {
                        c.push((ks, 1.0));
                        sea_at.insert(ks, true);
                    }
                    break;
                }
            }
        }
        // pillars: on the flat foot of a cliff in dry soft-rock and badland country
        for &k in samp.iter().step_by(2) {
            let (x, y) = l.pos(k);
            if slope(k) > 0.1 || !(dry_soft(k) || g.units.kind_at(x, y) == units::BADLAND) {
                continue;
            }
            let e0 = em(k);
            let cliff = (0..8).any(|a| {
                let t = a as f64 * std::f64::consts::TAU / 8.0;
                at_m(x + t.cos() * 0.15, y + t.sin() * 0.15).is_some_and(|h| h - e0 > 30.0)
            });
            if cliff {
                c.push((k, 1.0));
                sea_at.insert(k, false);
            }
        }
        for k in choose(c, count("rock pillar or sea stack", 10), 10) {
            let (x, y) = l.pos(k);
            let hh = lerp(r.pillar_h_m, pick(k, 100));
            let rad = lerp(r.pillar_r_m, pick(k, 101));
            let sea = sea_at.get(&k).copied().unwrap_or(false);
            out.push(Spec {
                kind: "rock pillar or sea stack",
                x,
                y,
                why: if sea {
                    format!("a sea stack {hh:.0} m high: what is left of a headland the waves cut through")
                } else {
                    format!("a rock pillar {hh:.0} m high standing alone at the foot of the cliff: a harder cap kept the soft rock under it as the cliff wore back")
                },
                m: vec![("height_m", hh), ("radius_m", rad), ("sea", f64::from(u8::from(sea)))],
                line: vec![],
                marks: vec![("pillar", x as f32, y as f32)],
                zone: disc(x, y, rad),
                rank: 9,
            });
        }
    }

    // 11. open fissures: in limestone plateaus, and where volcanic ground is pulled apart
    {
        let vents: Vec<(f64, f64)> = g.volc.vents.iter().map(|v| (v.x, v.y)).collect();
        let c: Vec<(usize, f64)> = samp
            .iter()
            .step_by(2)
            .filter(|&&k| {
                let (x, y) = l.pos(k);
                let rk = rock_of(k);
                slope(k) < 0.15
                    && ((rk == 1 && g.units.kind_at(x, y) == units::KARST)
                        || (rk == 3 && vents.iter().any(|&(a, b)| (a - x).hypot(b - y) < 10.0)))
            })
            .map(|&k| (k, 0.0))
            .collect();
        // (a crack across water would take the stream: those are passed over)
        let want = count("open fissure", 11);
        let mut got = 0;
        for k in choose(c, want * 4, 11) {
            if got >= want {
                break;
            }
            let (x, y) = l.pos(k);
            let ci = gi(x, y);
            let clar = f64::from(g.fab_c[ci]).hypot(f64::from(g.fab_s[ci]));
            let ang = if clar > 0.1 {
                0.5 * f64::from(g.fab_s[ci]).atan2(f64::from(g.fab_c[ci]))
            } else {
                pick(k, 110) * std::f64::consts::PI
            };
            let len = lerp(r.fissure_len_m, pick(k, 111));
            let dep = lerp(r.fissure_depth_m, pick(k, 112));
            let wid = lerp(r.fissure_w_m, pick(k, 113));
            let steps = (len / 20.0).ceil() as usize;
            let line: Vec<[f32; 2]> = (0..=steps)
                .map(|s| {
                    let t = (s as f64 / steps as f64 - 0.5) * len / 1000.0;
                    let j = (h2(s as f64, k as f64, inp.sd + 3579.0) - 0.5) * 0.008;
                    [
                        (x + ang.cos() * t - ang.sin() * j) as f32,
                        (y + ang.sin() * t + ang.cos() * j) as f32,
                    ]
                })
                .collect();
            let zone: Vec<usize> = line
                .iter()
                .filter_map(|p| cell(f64::from(p[0]), f64::from(p[1])))
                .collect();
            if zone.iter().any(|&q| l.water[q] != DRY) {
                continue;
            }
            got += 1;
            let rk = rock_of(k);
            out.push(Spec {
                kind: "open fissure",
                x,
                y,
                why: if rk == 3 {
                    format!("an open crack {len:.0} m long, {dep:.0} m deep and up to {wid:.1} m wide, where the volcanic ground is slowly pulled apart")
                } else {
                    format!("an open crack {len:.0} m long, {dep:.0} m deep and up to {wid:.1} m wide, widened by water along a joint of the limestone")
                },
                m: vec![("length_m", len), ("depth_m", dep), ("width_m", wid)],
                line: vec![line],
                marks: vec![],
                zone,
                rank: 6,
            });
        }
    }

    // the oldest trees: a slow survivor near the tree line, and a giant of the deepest forest
    {
        // (the map's forest is slow to rebuild: from the best spot down, the first one with trees)
        let mut sc: Vec<(usize, f64)> = samp
            .iter()
            .filter_map(|&k| {
                let (x, y) = l.pos(k);
                let t = temp(x, y, f64::from(l.e[k]));
                let (s, p) = (slope(k), rain(x, y));
                if t < r.survivor_t[0]
                    || t > r.survivor_t[1]
                    || s < r.survivor_slope
                    || p > r.survivor_p_mm
                {
                    return None;
                }
                Some((k, -t + s - p / 1000.0))
            })
            .collect();
        sc.sort_by(|a, b| {
            b.1.total_cmp(&a.1)
                .then(pick(a.0, 120).total_cmp(&pick(b.0, 120)))
        });
        let surv = sc.into_iter().find(|&(k, _)| {
            let (x, y) = l.pos(k);
            (inp.forest)(x, y, 0.03) > 0.0
        });
        if let Some((k, _)) = surv {
            let (x, y) = l.pos(k);
            out.push(Spec {
                kind: "oldest tree",
                x,
                y,
                why: format!("one of the two oldest trees: a twisted survivor on a cold, dry, steep slope at {:.0} m, near the tree line, growing a hair a year", em(k)),
                m: vec![("role", 1.0)],
                line: vec![],
                marks: vec![("tree survivor", x as f32, y as f32)],
                zone: vec![],
                rank: 12,
            });
        }
        let mut gc: Vec<(usize, f64)> = samp
            .iter()
            .step_by(16)
            .filter_map(|&k| {
                let (x, y) = l.pos(k);
                let p = rain(x, y);
                (p >= r.giant_p_mm && slope(k) < 0.2).then_some((k, p))
            })
            .collect();
        gc.sort_by(|a, b| b.1.total_cmp(&a.1));
        let giant = gc
            .iter()
            .take(400)
            .filter_map(|&(k, p)| {
                let (x, y) = l.pos(k);
                let f = (inp.forest)(x, y, 0.3);
                (f >= r.giant_forest).then_some((k, f * 1000.0 + p / 100.0))
            })
            .max_by(|a, b| {
                a.1.total_cmp(&b.1)
                    .then(pick(b.0, 121).total_cmp(&pick(a.0, 121)))
            });
        if let Some((k, _)) = giant {
            let (x, y) = l.pos(k);
            out.push(Spec {
                kind: "oldest tree",
                x,
                y,
                why: "one of the two oldest trees: a giant at the heart of the deepest old forest, far from any edge".to_string(),
                m: vec![("role", 2.0)],
                line: vec![],
                marks: vec![("tree giant", x as f32, y as f32)],
                zone: vec![],
                rank: 12,
            });
        }
    }
    out
}
