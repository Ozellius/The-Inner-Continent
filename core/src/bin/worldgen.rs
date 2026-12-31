//! Command-line access to the world generator, for parity checks and reviews.
//!
//!     cargo run --release --bin worldgen -- dump <world settings> <folder>
//!     cargo run --release --bin worldgen -- tiles <world settings> <folder> <x0 km> <y0 km> <count>
//!         (count × count tiles of 1 km at 20 m, each built on its own)
//!     cargo run --release --bin worldgen -- global <world settings> <folder> [contour]   (the 100 m pass)
//!     cargo run --release --bin worldgen -- landforms <world settings>   (list the landforms: kind, x km, y km; then valley styles, oxbows, fans)
//!     cargo run --release --bin worldgen -- features <world settings> <folder> <stride>   (the 20 m layers of one 1 km tile in every stride × stride km, for the diversity maps)
//!
//! World settings use the Atlas notation, for example S100_R3_T10_P900_C1_W1_Acollision_D0.85.

use std::path::Path;
use std::process::ExitCode;

use game_core::worldgen::{biomes, dump, global, landforms, rivers, world};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, code, dir, rest @ ..]
            if (cmd == "dump" || cmd == "global")
                && (rest.is_empty() || (cmd == "global" && rest == ["contour"])) =>
        {
            let fabric = if rest.is_empty() {
                global::Fabric::Strike
            } else {
                global::Fabric::Contour
            };
            let run = || -> Result<(), String> {
                let settings = world::WorldSettings::parse(code)?;
                let table = biomes::load_default()?;
                let w = world::generate(&settings, &table);
                if cmd == "global" {
                    let g = global::build(&w, settings.size_km, settings.seed * 101.0, fabric);
                    dump::write_global(&g, Path::new(dir)).map_err(|e| e.to_string())
                } else {
                    dump::write(&w, Path::new(dir)).map_err(|e| e.to_string())
                }
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, x0, y0, x1, y1, steps] if cmd == "geo" => {
            // the geology model along a line, for debugging: worldgen geo <code> x0 y0 x1 y1 n
            let run = || -> Result<(), String> {
                let game_core::worldgen::cache::Terrain { g, lf, .. } =
                    game_core::worldgen::cache::terrain(code)?;
                let f = |s: &String| s.parse::<f64>().map_err(|e| e.to_string());
                let (x0, y0, x1, y1, m) = (f(x0)?, f(y0)?, f(x1)?, f(y1)?, f(steps)? as usize);
                println!(
                    "x y | crys lime soft volc | ash till alluv coast hand_m | p t e_m rel_m | badK canK"
                );
                for i in 0..=m {
                    let t = i as f64 / m.max(1) as f64;
                    let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
                    let s = g.geo.at(x, y);
                    let gk = g.m / 1000.0;
                    let k =
                        ((y / gk) as usize).min(g.n - 1) * g.n + ((x / gk) as usize).min(g.n - 1);
                    println!(
                        "{x:.2} {y:.2} | {:.2} {:.2} {:.2} {:.2} | {:.2} {:.2} {:.2} {:.2} {:.0} | {:.0} {:.1} {:.0} {:.0} | {:.2} {:.2}",
                        s.crystalline,
                        s.limestone,
                        s.soft,
                        s.volcanic,
                        s.ash,
                        s.till,
                        s.alluvium,
                        s.coastal,
                        s.hand * 1000.0,
                        g.p[k],
                        g.t[k],
                        g.e[k] * 1000.0,
                        g.relief[k] * 1000.0,
                        game_core::worldgen::dry::badland_k(&lf.dry, &g, x, y),
                        game_core::worldgen::dry::canyon_k(&lf.dry, &g, x, y),
                    );
                }
                Ok(())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code] if cmd == "fjords" => {
            // trunk rivers reaching the sea in a trough of the last cold age (fjord candidates)
            let run = || -> Result<(), String> {
                let game_core::worldgen::cache::Terrain { g, net, lf, .. } =
                    game_core::worldgen::cache::terrain(code)?;
                let gk = g.m / 1000.0;
                for (ri, r) in net.reaches.iter().enumerate() {
                    let last = r.pts[r.pts.len() - 1];
                    if !net.trunk.get(ri).copied().unwrap_or(false) || last.z != 0.0 {
                        continue;
                    }
                    let k = ((last.y / gk) as usize).min(g.n - 1) * g.n
                        + ((last.x / gk) as usize).min(g.n - 1);
                    if g.sea[k] == 0 {
                        continue;
                    }
                    let tr = lf.cold.ice_at(&g, last.x, last.y).1;
                    if tr > 0.2 {
                        println!(
                            "{:.1} {:.1} trough {tr:.2} w {:.0} t {:.1} p {:.0} rel {:.0}",
                            last.x,
                            last.y,
                            last.w,
                            g.t[k],
                            g.p[k],
                            game_core::worldgen::coast::relief_near(&g, last.x, last.y) * 1000.0
                        );
                    }
                }
                Ok(())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code] if cmd == "landforms" => {
            let run = || -> Result<(), String> {
                let game_core::worldgen::cache::Terrain {
                    settings,
                    sd,
                    g,
                    net,
                    lf,
                } = game_core::worldgen::cache::terrain(code)?;
                for it in &lf.items {
                    println!(
                        "{} {:.2} {:.2}",
                        landforms::NAMES[it.kind as usize],
                        it.x,
                        it.y
                    );
                }
                println!("boulders {}", lf.boulders.len());
                for s in &lf.relics.slides {
                    println!(
                        "slide {:.2} {:.2} len {:.2} age {} lake {}",
                        s.x,
                        s.y,
                        s.len,
                        s.age,
                        s.dam.is_some()
                    );
                }
                for t in &lf.relics.tracks {
                    println!(
                        "track {:.2} {:.2} points {}",
                        t.pts[0][0],
                        t.pts[0][1],
                        t.pts.len()
                    );
                }
                for (x, y, z, w) in lf.relics.terraced() {
                    println!("terrace {x:.2} {y:.2} z {z:.3} w {w:.0}");
                }
                for b in lf.cold.basins.iter().filter(|b| b.look != 0) {
                    println!("basin{} {:.2} {:.2} r {:.2}", b.kind, b.x, b.y, b.a);
                }
                // lone tables and buttes: centre, radius (km), height over the foot (m)
                for (x, y, r, table, h) in game_core::worldgen::dry::remnants(&lf.dry, &g) {
                    println!(
                        "{} {x:.2} {y:.2} r {r:.2} h {h:.0}",
                        if table { "mesa" } else { "butte" }
                    );
                }
                // area features on a 500 m grid, as connected patches: centre, bounding box
                // (km) and area (km²), largest first
                {
                    let size = settings.size_km;
                    let nn = (size * 2.0) as usize;
                    let gk = g.m / 1000.0;
                    type Test<'a> = Box<dyn Fn(f64, f64) -> bool + 'a>;
                    let kinds: [(&str, Test); 4] = [
                        (
                            "dunes",
                            Box::new(|x, y| {
                                let (dk, sand) = lf.dry.fields(&g, x, y);
                                dk > 0.2 && sand > 0.35
                            }),
                        ),
                        (
                            "canyon",
                            Box::new(|x, y| {
                                game_core::worldgen::dry::canyon_k(&lf.dry, &g, x, y) > 0.15
                            }),
                        ),
                        (
                            "badlands",
                            Box::new(|x, y| {
                                game_core::worldgen::dry::badland_k(&lf.dry, &g, x, y) > 0.12
                            }),
                        ),
                        (
                            "salt",
                            Box::new(|x, y| {
                                let c = ((y / gk) as usize).min(g.n - 1) * g.n
                                    + ((x / gk) as usize).min(g.n - 1);
                                g.lake[c] == 2
                                    || (g.lake[c] == 1 && g.p[c] < 280.0 && g.t[c] >= 4.0)
                            }),
                        ),
                    ];
                    for (name, on) in &kinds {
                        let mut m = vec![false; nn * nn];
                        for j in 0..nn {
                            for i in 0..nn {
                                m[j * nn + i] = on(i as f64 * 0.5 + 0.25, j as f64 * 0.5 + 0.25);
                            }
                        }
                        let mut seen = vec![false; nn * nn];
                        let mut patches = Vec::new();
                        for q0 in 0..nn * nn {
                            if !m[q0] || seen[q0] {
                                continue;
                            }
                            seen[q0] = true;
                            let mut st = vec![q0];
                            let (mut n, mut sx, mut sy) = (0usize, 0.0, 0.0);
                            let (mut i0, mut j0, mut i1, mut j1) = (nn, nn, 0, 0);
                            while let Some(q) = st.pop() {
                                let (i, j) = (q % nn, q / nn);
                                n += 1;
                                sx += i as f64;
                                sy += j as f64;
                                (i0, j0, i1, j1) = (i0.min(i), j0.min(j), i1.max(i), j1.max(j));
                                for (di, dj) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                                    let (a, b) = (i as i64 + di, j as i64 + dj);
                                    if a < 0 || b < 0 || a >= nn as i64 || b >= nn as i64 {
                                        continue;
                                    }
                                    let k = b as usize * nn + a as usize;
                                    if m[k] && !seen[k] {
                                        seen[k] = true;
                                        st.push(k);
                                    }
                                }
                            }
                            patches.push((n, sx / n as f64, sy / n as f64, i0, j0, i1, j1));
                        }
                        patches.sort_by_key(|p| std::cmp::Reverse(p.0));
                        for (n, cx, cy, i0, j0, i1, j1) in patches {
                            println!(
                                "area {name} {:.1} {:.1} box {:.1} {:.1} {:.1} {:.1} km2 {:.2}",
                                cx * 0.5 + 0.25,
                                cy * 0.5 + 0.25,
                                i0 as f64 * 0.5,
                                j0 as f64 * 0.5,
                                i1 as f64 * 0.5 + 0.5,
                                j1 as f64 * 0.5 + 0.5,
                                n as f64 * 0.25
                            );
                        }
                    }
                }
                // badland country (strength over 0.12) on a 100 m grid: km², then the 1 km
                // squares that hold the most
                {
                    let mut tot = 0.0;
                    let mut sq: std::collections::BTreeMap<(usize, usize), f64> =
                        std::collections::BTreeMap::new();
                    let nn = (settings.size_km * 10.0) as usize;
                    for j in 0..nn {
                        for i in 0..nn {
                            let (x, y) = (i as f64 * 0.1 + 0.05, j as f64 * 0.1 + 0.05);
                            if game_core::worldgen::dry::badland_k(&lf.dry, &g, x, y) > 0.12 {
                                tot += 0.01;
                                *sq.entry((i / 10, j / 10)).or_default() += 0.01;
                            }
                        }
                    }
                    let mut v: Vec<_> = sq.into_iter().collect();
                    v.sort_by(|a, b| b.1.total_cmp(&a.1));
                    let top: Vec<String> = v
                        .iter()
                        .take(8)
                        .map(|((i, j), a)| format!("{i} {j} ({a:.2})"))
                        .collect();
                    println!("badlands {tot:.1} km2; squares {}", top.join(", "));
                }
                // mid-mountains (2c-4i): folded limestone (strength over 0.35) and worn
                // crystalline (over 0.3), km², then the 1 km squares that hold the most
                for (name, which) in [("folded limestone", 0), ("worn crystalline", 1)] {
                    let nn = (settings.size_km * 10.0) as usize;
                    let gk = g.m / 1000.0;
                    let mut tot = 0.0;
                    let mut sq: std::collections::BTreeMap<(usize, usize), f64> =
                        std::collections::BTreeMap::new();
                    for j in 0..nn {
                        for i in 0..nn {
                            let (x, y) = (i as f64 * 0.1 + 0.05, j as f64 * 0.1 + 0.05);
                            let c = ((y / gk) as usize).min(g.n - 1) * g.n
                                + ((x / gk) as usize).min(g.n - 1);
                            let on = if which == 0 {
                                g.lith[c] == game_core::worldgen::v2::LIMESTONE
                                    && game_core::worldgen::midmtn::fold_k(&g, x, y) > 0.35
                            } else {
                                g.lith[c] == game_core::worldgen::v2::CRYSTALLINE
                                    && lf.rugged.mid_at(&g, x, y).0 > 0.3
                            };
                            if on && g.sea[c] == 0 {
                                tot += 0.01;
                                *sq.entry((i / 10, j / 10)).or_default() += 0.01;
                            }
                        }
                    }
                    let mut v: Vec<_> = sq.into_iter().collect();
                    v.sort_by(|a, b| b.1.total_cmp(&a.1));
                    let top: Vec<String> = v
                        .iter()
                        .filter(|(_, a)| *a > 0.9)
                        .step_by((v.len() / 12).max(1))
                        .take(12)
                        .map(|((i, j), a)| {
                            let c = ((*j as f64 + 0.5) / gk) as usize * g.n
                                + ((*i as f64 + 0.5) / gk) as usize;
                            format!("{i} {j} ({a:.2}, {:.0} m)", g.e[c] * 1000.0)
                        })
                        .collect();
                    println!("{name} {tot:.1} km2; squares {}", top.join(", "));
                }
                // karst: limestone, tower karst (towK over 0.08) and doline candidates, km²
                {
                    let nn = (settings.size_km * 10.0) as usize;
                    let (mut lime, mut tow) = (0.0, 0.0);
                    let mut tsq: std::collections::BTreeMap<(usize, usize), f64> =
                        std::collections::BTreeMap::new();
                    let gk = g.m / 1000.0;
                    for j in 0..nn {
                        for i in 0..nn {
                            let (x, y) = (i as f64 * 0.1 + 0.05, j as f64 * 0.1 + 0.05);
                            let c = ((y / gk) as usize).min(g.n - 1) * g.n
                                + ((x / gk) as usize).min(g.n - 1);
                            if g.lith[c] == game_core::worldgen::v2::LIMESTONE && g.sea[c] == 0 {
                                lime += 0.01;
                                if game_core::worldgen::karst::tower_k(&g, x, y) > 0.08 {
                                    tow += 0.01;
                                    *tsq.entry((i / 10, j / 10)).or_default() += 0.01;
                                }
                            }
                        }
                    }
                    let st = game_core::worldgen::karst::DOLINE_STEP;
                    let m = (settings.size_km / st) as usize;
                    let mut dol = 0;
                    for j in 0..m {
                        for i in 0..m {
                            if game_core::worldgen::karst::doline_at(&g, i as f64, j as f64, sd)
                                .is_some()
                            {
                                dol += 1;
                            }
                        }
                    }
                    let mut v: Vec<_> = tsq.into_iter().collect();
                    // the fullest squares, away from the map's edges
                    v.retain(|((i, j), _)| (5..95).contains(i) && (5..95).contains(j));
                    v.sort_by(|a, b| b.1.total_cmp(&a.1));
                    let top: Vec<String> = v
                        .iter()
                        .take(6)
                        .map(|((i, j), a)| format!("{i} {j} ({a:.2})"))
                        .collect();
                    println!(
                        "karst: limestone {lime:.0} km2, tower karst {tow:.1} km2 ({}), doline candidates {dol}",
                        top.join(", ")
                    );
                }
                // volcanoes (2c-4d): each vent, and the lava flows
                for v in &g.volc.vents {
                    println!(
                        "vent {:?} age {} at {:.1} {:.1}, r {:.2} km, h {:.0} m{}{}{}",
                        v.kind,
                        v.age,
                        v.x,
                        v.y,
                        v.r,
                        v.h * 1000.0,
                        if v.brk.is_some() { ", breached" } else { "" },
                        if v.hum.is_some() {
                            ", collapsed flank"
                        } else {
                            ""
                        },
                        if v.horse.is_some() {
                            ", summit horseshoe"
                        } else {
                            ""
                        }
                    );
                }
                println!("lava flows {}", g.volc.flows.len());
                // valley styles: km of river in each, then oxbows and fans (x y km)
                let v = &lf.valleys;
                for (s, l) in v.lengths().iter().enumerate() {
                    println!(
                        "valley {}: {l:.1} km",
                        game_core::worldgen::valleys::NAMES[s]
                    );
                }
                for o in &v.oxbows {
                    println!("oxbow {:.2} {:.2}", o.x, o.y);
                }
                // gorge stretches (style held, k > 0.5) of 0.5 km or more: start, middle, length
                let gi = game_core::worldgen::valleys::NAMES
                    .iter()
                    .position(|&s| s == "gorge")
                    .unwrap_or(0) as u8;
                for (ri, r) in v.at.iter().enumerate() {
                    let pts = &net.reaches[ri].pts;
                    let mut i = 0;
                    while i < r.len() {
                        if r[i].style == gi && r[i].k > 0.5 {
                            let s0 = i;
                            while i < r.len() && r[i].style == gi && r[i].k > 0.5 {
                                i += 1;
                            }
                            let len = (s0..i - 1)
                                .map(|j| {
                                    let (a, b) = (
                                        pts[j.min(pts.len() - 1)],
                                        pts[(j + 1).min(pts.len() - 1)],
                                    );
                                    (b.x - a.x).hypot(b.y - a.y)
                                })
                                .sum::<f64>();
                            if len >= 0.5 {
                                let m = pts[((s0 + i) / 2).min(pts.len() - 1)];
                                let fl = r[((s0 + i) / 2).min(r.len() - 1)].fl;
                                // mean wall height: the lower rim over the water
                                let wall = (s0..i)
                                    .map(|j| {
                                        f64::from(r[j].rl.min(r[j].rr))
                                            - pts[j.min(pts.len() - 1)].z
                                    })
                                    .sum::<f64>()
                                    * 1000.0
                                    / (i - s0) as f64;
                                println!(
                                    "gorge {:.2} {:.2} length {len:.2} km width {:.1} m floor {:.0} m walls {wall:.0} m",
                                    m.x,
                                    m.y,
                                    m.w,
                                    m.w + 2000.0 * f64::from(fl)
                                );
                            }
                        } else {
                            i += 1;
                        }
                    }
                }
                for f in &v.fans {
                    // the most the fan raises the ground along its axis, m
                    let gk = g.m / 1000.0;
                    let raise = (1..10)
                        .map(|q| {
                            let d = f.r * q as f64 / 10.0;
                            let (x, y) = (f.x + f.dx * d, f.y + f.dy * d);
                            let e = global::cubic(&g.e, g.n, x / gk - 0.5, y / gk - 0.5);
                            game_core::worldgen::valleys::at(v, &g, &net, x, y, e).lo - e
                        })
                        .fold(f64::MIN, f64::max);
                    print!("raise {:.0} m ", raise * 1000.0);
                    println!(
                        "fan {:.2} {:.2} radius {:.2} km slope {:.2} apex {:.0} m",
                        f.x,
                        f.y,
                        f.r,
                        f.slope,
                        f.z * 1000.0
                    );
                }
                println!("braid threads {}", v.threads.len());
                println!("river islands {}", v.islands.len());
                for isl in &v.islands {
                    let (a, b) = (isl.pts[0], isl.pts[isl.pts.len() - 1]);
                    println!(
                        "island {:.2} {:.2} {:.2} km",
                        a[0],
                        a[1],
                        (b[0] - a[0]).hypot(b[1] - a[1])
                    );
                }
                // cold features (2c-4a)
                let c = &lf.cold;
                let k = c.counts();
                println!(
                    "cold: glacier tongues {:.1} km, troughs {:.1} km, snouts {}, cirques {}, thaw lakes {}, drained basins {}, pingos {}, meltwater lakes {}, medial moraines {}",
                    c.tongue_km(),
                    c.trough_km(),
                    k[0],
                    k[1],
                    k[2],
                    k[3],
                    k[4],
                    k[5],
                    k[6]
                );
                let rg = &lf.rugged;
                println!("rugged: {} horns", rg.horns.len());
                for h in &rg.horns {
                    println!(
                        "horn {:.2} {:.2} r {:.2} h {:.0} m arms {} style {}",
                        h.x,
                        h.y,
                        h.r,
                        h.h * 1000.0,
                        h.arms,
                        h.style
                    );
                }
                for s in &c.snouts {
                    println!("snout {:.2} {:.2} {:.3}", s.x, s.y, s.r);
                }
                for q in &c.cirques {
                    println!("cirque {:.2} {:.2}", q.x, q.y);
                }
                for o in &c.olds {
                    // the arc's crest point on the valley line, its radius and height
                    println!(
                        "oldarc {:.2} {:.2} {:.3} {:.0}",
                        o.x + o.dx * o.r,
                        o.y + o.dy * o.r,
                        o.r,
                        o.h * 1000.0
                    );
                }
                for b in &c.basins {
                    println!(
                        "basin {} {:.2} {:.2}",
                        ["", "thaw", "drained", "meltwater"][b.kind as usize],
                        b.x,
                        b.y
                    );
                }
                // stretches of one style over 1 km: style, middle x y km, length km
                for (ri, vp) in v.at.iter().enumerate() {
                    let mut i = 0;
                    while i < vp.len() {
                        let s0 = vp[i].style;
                        let mut j = i;
                        while j < vp.len() && vp[j].style == s0 && vp[j].k > 0.5 {
                            j += 1;
                        }
                        if s0 != 0 && j - i >= 50 {
                            let m = net.reaches[ri].pts[(i + j) / 2];
                            println!(
                                "stretch {} {:.2} {:.2} {:.1}",
                                game_core::worldgen::valleys::NAMES[s0 as usize],
                                m.x,
                                m.y,
                                (j - i) as f64 * 0.02
                            );
                        }
                        i = j.max(i + 1);
                    }
                }
                Ok(())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, dir, x0, y0, count] if cmd == "tiles" => {
            let run = || -> Result<(), String> {
                let num = |v: &str| v.parse::<usize>().map_err(|_| format!("not a number: {v}"));
                // NO_LANDFORMS=1: the tiles without landforms, for before/after pictures (the
                // rivers are then not sunk either, so this world is built, not read from the
                // cache)
                let (sd, g, net, mut lf) = if std::env::var("NO_LANDFORMS").is_ok_and(|v| v == "1")
                {
                    let settings = world::WorldSettings::parse(code)?;
                    let table = biomes::load_default()?;
                    let w = world::generate(&settings, &table);
                    let sd = settings.seed * 101.0;
                    let g = global::build(&w, settings.size_km, sd, global::Fabric::Strike);
                    let net = rivers::trace(&g, sd);
                    let lf = landforms::Landforms::none(net.nt);
                    (sd, g, net, lf)
                } else {
                    let t = game_core::worldgen::cache::terrain(code)?;
                    (t.sd, t.g, t.net, t.lf)
                };
                // NO_VALLEYS=1: the tiles without valley styles (2c-3), for before/after pictures
                if std::env::var("NO_VALLEYS").is_ok_and(|v| v == "1") {
                    lf.valleys = game_core::worldgen::valleys::Valleys::none(net.nt);
                }
                // NO_COLD=1: the tiles without the cold features (2c-4a)
                if std::env::var("NO_COLD").is_ok_and(|v| v == "1") {
                    lf.cold = game_core::worldgen::cold::Cold::none(net.nt);
                }
                let t = std::time::Instant::now();
                let r = game_core::mapdraw::cells::write_tiles(
                    &g,
                    &net,
                    &lf,
                    num(x0)?,
                    num(y0)?,
                    num(count)?,
                    sd,
                    Path::new(dir),
                    code,
                );
                eprintln!("cells written in {:.1} s", t.elapsed().as_secs_f64());
                r.map_err(|e| e.to_string())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, rest @ ..] if cmd == "make" => {
            // a world for the sandbox (Map generation tab): preview, terrain, bake, land index,
            // overview, reported step by step as JSON lines on stdout (core/src/make.rs);
            // --label=<name>
            let run = || -> Result<(), String> {
                let label = rest
                    .iter()
                    .find_map(|a| a.strip_prefix("--label="))
                    .unwrap_or(code);
                game_core::make::make(
                    code,
                    label,
                    &game_core::make::Dirs {
                        sandbox: "target/sandbox".into(),
                        bakes: "target/bakes".into(),
                        index: "target/index".into(),
                    },
                )
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, out] if cmd == "preview" => {
            // the world sheet as a small picture (biomes blended, sea, lakes, rivers), well
            // under a second: the Custom tab's live preview; its facts as JSON on stdout
            let run = || -> Result<(), String> {
                let settings = world::WorldSettings::parse(code)?;
                let table = biomes::load_default()?;
                let w = world::generate(&settings, &table);
                let scale = (300 / w.n).max(1);
                let (mut rgb, px) = game_core::make::sheet_picture(&w, &table, scale);
                // PROVINCES=1: the G6 tectonic provinces' borders in dark red (for review)
                if std::env::var("PROVINCES").is_ok() && !w.prov.is_empty() {
                    let cell = |x: usize, y: usize| w.prov[(y / scale) * w.n + x / scale];
                    for y in 1..px {
                        for x in 1..px {
                            let c = cell(x, y);
                            if c != cell(x - 1, y) || c != cell(x, y - 1) {
                                rgb[(y * px + x) * 3..(y * px + x) * 3 + 3]
                                    .copy_from_slice(&[150, 20, 20]);
                            }
                        }
                    }
                }
                game_core::mapdraw::write_png(Path::new(out), px, px, &rgb)?;
                let f = game_core::make::sheet_facts(&w, &table);
                println!("{}", serde_json::to_string(&f).map_err(|e| e.to_string())?);
                Ok(())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd] if cmd == "version" => {
            println!("{}", game_core::worldgen::GENERATOR_VERSION);
            ExitCode::SUCCESS
        }
        [cmd, code] if cmd == "check" => {
            // whether a world code is valid: "ok <size km> <the code in its usual order>" (the
            // order of its parts does not change the world, but names its folders), or why not
            match world::WorldSettings::parse(code) {
                Ok(s) => {
                    const ORDER: [char; 11] =
                        ['G', 'S', 'R', 'T', 'P', 'C', 'W', 'A', 'D', 'Y', 'F'];
                    let mut parts: Vec<&str> =
                        code.trim().split('_').filter(|p| !p.is_empty()).collect();
                    parts.sort_by_key(|p| {
                        let c = p.chars().next().unwrap_or(' ');
                        ORDER.iter().position(|&o| o == c).unwrap_or(ORDER.len())
                    });
                    println!("ok {} {}", s.size_km, parts.join("_"));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    println!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, out, rest @ ..] if cmd == "paper" => {
            // the big paper map: the whole world drawn at --mpp=<m per px> (20) in one picture
            // (.webp lossless or .png), from the cells made in memory. BAKE=<bake folder>;
            // --index=<land index> (target/index), --day=<day, 196, or none>,
            // --region=<x,y,km> for a part (DETAIL=1 without a bake)
            let run = || -> Result<(), String> {
                use game_core::mapdraw;
                let opt = |k: &str| {
                    rest.iter()
                        .find_map(|a| a.strip_prefix(&format!("--{k}=")).map(str::to_string))
                };
                let t0 = std::time::Instant::now();
                let game_core::worldgen::cache::Terrain { sd, g, net, lf, .. } =
                    game_core::worldgen::cache::terrain(code)?;
                let km = net.nt;
                let mpp: f64 =
                    opt("mpp").map_or(Ok(20.0), |v| v.parse().map_err(|_| format!("--mpp={v}")))?;
                let index = opt("index").map_or_else(
                    || Path::new("target/index").join(format!("{code}.json")),
                    Into::into,
                );
                let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
                let day = opt("day").unwrap_or_else(|| "196".into());
                let ssn = if day == "none" {
                    None
                } else {
                    Some(mapdraw::Season::load(
                        &root,
                        day.parse().map_err(|_| format!("--day={day}"))?,
                    )?)
                };
                eprintln!("world loaded: {:.1} s", t0.elapsed().as_secs_f64());
                let t = std::time::Instant::now();
                // --region=x,y,km: only that square (review pictures)
                let (rx, ry, km) = match opt("region") {
                    Some(r) => {
                        let v: Vec<usize> = r.split(',').filter_map(|x| x.parse().ok()).collect();
                        match v[..] {
                            [x, y, k] if k > 0 && x + k <= km && y + k <= km => (x, y, k),
                            _ => return Err(format!("--region={r}")),
                        }
                    }
                    None => (0, 0, km),
                };
                let files = mapdraw::cells::cells(&g, &net, &lf, rx, ry, km, sd, code)
                    .map_err(|e| e.to_string())?;
                let index = index.exists().then_some(index);
                let mut cv = mapdraw::Cover::from_files(&files, index.as_deref())?;
                drop(files);
                eprintln!("cells: {:.1} s", t.elapsed().as_secs_f64());
                let t = std::time::Instant::now();
                let o = mapdraw::Opts {
                    mpp,
                    ground_symbols: false,
                    labels: false,
                    serial: false,
                    js: false,
                    // simplified symbols, as on a 1:100,000 hiking map (--style=screen: the
                    // screen map's symbols)
                    paper: opt("style").as_deref() != Some("screen"),
                    unlit: false,
                    contours: true,
                    masses: false,
                    woods: false,
                    cliffs: false,
                    live: false,
                    plants: false,
                };
                let (rgb, px) = mapdraw::draw(&mut cv, km as f64, &o, ssn.as_ref());
                eprintln!("drawn {px} x {px} px: {:.1} s", t.elapsed().as_secs_f64());
                let outp = Path::new(out);
                if outp.extension().is_some_and(|e| e == "png") {
                    mapdraw::write_png(outp, px, px, &rgb)?;
                } else if px <= mapdraw::WEBP_MAX {
                    mapdraw::write_webp(outp, px, px, &rgb)?;
                } else {
                    // over 16383 px (a world over 327 km at 20 m): sheets side by side
                    let (cnt, side) =
                        mapdraw::write_webp_sheets(&outp.with_extension(""), px, &rgb, 16000)?;
                    eprintln!("written in {cnt} x {cnt} sheets of {side} px");
                }
                eprintln!("in all {:.1} s", t0.elapsed().as_secs_f64());
                Ok(())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, out, rest @ ..] if cmd == "draw-world" => {
            // the 1 m/px map of a world (or --region=x,y,km of it) as 1 km tiles <out>/<x>_<y>.webp
            // (lossless): blocks of --block km (8) drawn with --margin cells (15, 300 m) of
            // the land around, so the tiles join; the next block's cells are made while one is
            // drawn. BAKE=<bake folder> as `tiles-batch`; --index=<land index> (target/index)
            let run = || -> Result<(), String> {
                use game_core::mapdraw;
                let opt = |k: &str| {
                    rest.iter()
                        .find_map(|a| a.strip_prefix(&format!("--{k}=")).map(str::to_string))
                };
                let num = |k: &str, d: usize| {
                    opt(k).map_or(Ok(d), |v| {
                        v.parse::<usize>().map_err(|_| format!("--{k}={v}"))
                    })
                };
                let t0 = std::time::Instant::now();
                let game_core::worldgen::cache::Terrain { sd, g, net, lf, .. } =
                    game_core::worldgen::cache::terrain(code)?;
                let km = net.nt;
                let (bk, mg) = (num("block", 8)?.max(1), num("margin", 15)?);
                let (rx, ry, rk) = match opt("region") {
                    Some(r) => {
                        let v: Vec<usize> = r
                            .split(',')
                            .map(|x| x.parse().map_err(|_| format!("--region={r}")))
                            .collect::<Result<_, _>>()?;
                        let [x, y, k] = v[..] else {
                            return Err(format!("--region={r}"));
                        };
                        (x, y, k)
                    }
                    None => (0, 0, km),
                };
                if rx + rk > km || ry + rk > km {
                    return Err(format!("the region leaves the {km} km world"));
                }
                let index = opt("index").map_or_else(
                    || Path::new("target/index").join(format!("{code}.json")),
                    Into::into,
                );
                let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
                let day = opt("day").unwrap_or_else(|| "196".into());
                let ssn = if day == "none" {
                    None
                } else {
                    Some(mapdraw::Season::load(
                        &root,
                        day.parse().map_err(|_| format!("--day={day}"))?,
                    )?)
                };
                let out = Path::new(out);
                std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
                // the blocks, and the square of tiles each needs (1 km more around, in the world)
                let mut blocks = Vec::new();
                for by in (ry..ry + rk).step_by(bk) {
                    for bx in (rx..rx + rk).step_by(bk) {
                        let (bw, bh) = (bk.min(rx + rk - bx), bk.min(ry + rk - by));
                        let cnt = (bw.max(bh) + 2).min(km);
                        let (wx, wy) = (
                            bx.saturating_sub(1).min(km - cnt),
                            by.saturating_sub(1).min(km - cnt),
                        );
                        blocks.push((bx, by, bw, bh, wx, wy, cnt));
                    }
                }
                let o = mapdraw::Opts {
                    mpp: 1.0,
                    ground_symbols: true,
                    labels: false,
                    serial: false,
                    js: false,
                    paper: false,
                    unlit: false,
                    contours: true,
                    masses: false,
                    woods: false,
                    cliffs: false,
                    live: false,
                    plants: false,
                };
                let (mut t_wait, mut t_draw, mut t_write, mut n_tiles, mut bytes) =
                    (0.0, 0.0, 0.0, 0usize, 0u64);
                eprintln!(
                    "world loaded: {:.1} s; {} blocks",
                    t0.elapsed().as_secs_f64(),
                    blocks.len()
                );
                std::thread::scope(|sc| -> Result<(), String> {
                    let (tx, rx2) =
                        std::sync::mpsc::sync_channel::<Result<mapdraw::Cover, String>>(1);
                    let (g, net, lf, index, blocks2) = (&g, &net, &lf, &index, &blocks);
                    sc.spawn(move || {
                        for &(_, _, _, _, wx, wy, cnt) in blocks2 {
                            let r = mapdraw::cells::cells(g, net, lf, wx, wy, cnt, sd, code)
                                .map_err(|e| e.to_string())
                                .and_then(|f| mapdraw::Cover::from_files(&f, Some(index)));
                            if tx.send(r).is_err() {
                                return;
                            }
                        }
                    });
                    for &(bx, by, bw, bh, wx, wy, _) in &blocks {
                        let t = std::time::Instant::now();
                        let cv = rx2.recv().map_err(|e| e.to_string())??;
                        t_wait += t.elapsed().as_secs_f64();
                        // a square crop around the block, inside the window
                        let n = cv.n;
                        let m = ((bw.max(bh)) * 50 + 2 * mg).min(n);
                        let i0 = ((bx - wx) * 50).saturating_sub(mg).min(n - m);
                        let j0 = ((by - wy) * 50).saturating_sub(mg).min(n - m);
                        let t = std::time::Instant::now();
                        let mut c = cv.crop(i0, j0, m);
                        drop(cv);
                        let (rgb, px) = mapdraw::draw(&mut c, m as f64 * 0.02, &o, ssn.as_ref());
                        t_draw += t.elapsed().as_secs_f64();
                        let t = std::time::Instant::now();
                        let ppc = px / m;
                        let tiles: Vec<(usize, usize)> =
                            (0..bh).flat_map(|j| (0..bw).map(move |i| (i, j))).collect();
                        let sizes = game_core::sites::par::par_map(
                            &tiles,
                            |&(i, j)| -> Result<u64, String> {
                                let ox = ((bx + i - wx) * 50 - i0) * ppc;
                                let oy = ((by + j - wy) * 50 - j0) * ppc;
                                let tp = 50 * ppc;
                                let mut buf = Vec::with_capacity(tp * tp * 3);
                                for y in 0..tp {
                                    let s0 = ((oy + y) * px + ox) * 3;
                                    buf.extend_from_slice(&rgb[s0..s0 + tp * 3]);
                                }
                                let f = out.join(format!("{}_{}.webp", bx + i, by + j));
                                mapdraw::write_webp(&f, tp, tp, &buf)?;
                                Ok(std::fs::metadata(&f).map_or(0, |m| m.len()))
                            },
                        );
                        for s in sizes {
                            bytes += s?;
                            n_tiles += 1;
                        }
                        t_write += t.elapsed().as_secs_f64();
                        eprintln!(
                            "block {bx},{by} ({bw}x{bh} km): {:.1} s in all; waited {t_wait:.1} s, drew {t_draw:.1} s, wrote {t_write:.1} s",
                            t0.elapsed().as_secs_f64()
                        );
                    }
                    Ok(())
                })?;
                let all = t0.elapsed().as_secs_f64();
                let km2 = (rk * rk) as f64;
                eprintln!(
                    "{n_tiles} tiles of 1 km, {:.1} MB, in {all:.0} s: {:.3} s per km2 (a {km} km world: {:.0} min, {:.2} GB)",
                    bytes as f64 / 1e6,
                    all / km2,
                    all / km2 * (km * km) as f64 / 60.0,
                    bytes as f64 / km2 * (km * km) as f64 / 1e9
                );
                Ok(())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, dir] if cmd == "numbers" => {
            // the altitude numbers of a kept paper map: <dir>/paper.json and its pictures give
            // <dir>/paper_numbers.json, made once for this map and this version of
            // core/src/numbers. BAKE=<bake folder>
            let run = || -> Result<(), String> {
                use game_core::{mapdraw, numbers, worldgen};
                let dir = Path::new(dir);
                let text = |p: &Path| {
                    std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
                };
                let json = |s: &str| {
                    serde_json::from_str::<serde_json::Value>(s).map_err(|e| e.to_string())
                };
                let paper = json(&text(&dir.join("paper.json"))?)?;
                let stamp = format!(
                    "{} {} {}",
                    numbers::STAMP,
                    paper["stamp"].as_str().unwrap_or(""),
                    paper["drawing"].as_str().unwrap_or("")
                );
                let out = dir.join("paper_numbers.json");
                if text(&out)
                    .and_then(|s| json(&s))
                    .is_ok_and(|v| v["stamp"] == stamp)
                {
                    return Ok(());
                }
                let bake = std::env::var("BAKE").map_err(|_| "BAKE=<bake folder> is missing")?;
                let bake = Path::new(&bake);
                let n = paper["px"].as_u64().ok_or("paper.json: no px")? as usize;
                let meta = json(&text(&bake.join("meta.json"))?)?;
                if meta["code"] != *code || meta["nx"] != n || meta["ny"] != n {
                    return Err("the bake is not the one of this paper map".into());
                }
                let raw = std::fs::read(bake.join("e.f32")).map_err(|e| format!("e.f32: {e}"))?;
                let e: Vec<f32> = (raw.as_chunks::<4>().0.iter())
                    .map(|c| f32::from_le_bytes(*c))
                    .collect();
                drop(raw);
                if e.len() != n * n {
                    return Err("e.f32 has another size".into());
                }
                let mut pics = Vec::new();
                for s in paper["sheets"].as_array().ok_or("paper.json: no sheets")? {
                    let f = dir.join(s["file"].as_str().unwrap_or(""));
                    let b = std::fs::read(&f).map_err(|e| format!("{}: {e}", f.display()))?;
                    let (w, h, rgb) = mapdraw::read_webp(&b)?;
                    let c = |k: &str| s[k].as_i64().unwrap_or(0);
                    pics.push((c("x"), c("y"), w as i64, h as i64, rgb));
                }
                let pic = |x: i64, y: i64| {
                    (pics.iter())
                        .find(|p| x >= p.0 && y >= p.1 && x < p.0 + p.2 && y < p.1 + p.3)
                        .map_or([255; 3], |p| {
                            let q = (((y - p.1) * p.2 + x - p.0) * 3) as usize;
                            [p.4[q], p.4[q + 1], p.4[q + 2]]
                        })
                };
                let worldgen::cache::Terrain { sd, g, lf, .. } = worldgen::cache::terrain(code)?;
                let all = numbers::place(
                    &e,
                    n,
                    |x, y| {
                        worldgen::tropical::fine_contours(&g, x, y, sd)
                            || worldgen::cold::tundra(&lf.cold, &g, x, y).1
                    },
                    pic,
                );
                let r = |v: f64, k: f64| (v * k).round() / k;
                let rows: Vec<serde_json::Value> = (all.iter())
                    .map(|o| {
                        let [a, b, c] = o.ground;
                        serde_json::json!([
                            r(o.x, 100.0),
                            r(o.y, 100.0),
                            r(o.turn, 10.0),
                            o.alt,
                            o.zoom,
                            o.ink,
                            format!("#{a:02x}{b:02x}{c:02x}")
                        ])
                    })
                    .collect();
                eprintln!("{} numbers", rows.len());
                let v = serde_json::json!({ "stamp": stamp, "numbers": rows });
                // (under another name first: a half-written file is never read)
                let part = dir.join(format!("paper_numbers.{}.part", std::process::id()));
                std::fs::write(&part, v.to_string())
                    .and_then(|()| std::fs::rename(&part, &out))
                    .map_err(|e| format!("{}: {e}", out.display()))
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        // the generator's stamps: of its sources, and of the worlds it makes (`same_output.txt`)
        [cmd] if cmd == "terrain-stamp" => {
            println!(
                "{} {}",
                env!("TERRAIN_SOURCES"),
                game_core::worldgen::cache::STAMP
            );
            ExitCode::SUCCESS
        }
        [cmd] if cmd == "draw-stamp" => {
            // the version of the map drawing (the shell draws a kept paper map again when it changes)
            println!("{}", game_core::mapdraw::STAMP);
            ExitCode::SUCCESS
        }
        [cmd, dir, out, rest @ ..] if cmd == "draw" => {
            // the 1 m/px map of a square written by `tiles` or `tiles-batch` (core/src/mapdraw):
            // --index=<land index json> --mpp=<m per px, 1> --day=<day, 196, or none> --labels
            // --tile=<km> --margin=<cells> (tiles drawn alone, the seam check) --serial (one thread)
            // --px=<side> --symbols=screen (the sandbox's view) --exact (the JavaScript's ways:
            // edge noises anchored to the square, order-dependent season cache; parity check)
            let run = || -> Result<(), String> {
                use game_core::mapdraw;
                let opt = |k: &str| {
                    rest.iter()
                        .find_map(|a| a.strip_prefix(&format!("--{k}=")).map(str::to_string))
                };
                let flag = |k: &str| rest.iter().any(|a| a == &format!("--{k}"));
                let t0 = std::time::Instant::now();
                let index = opt("index");
                let mut cv = mapdraw::Cover::read(Path::new(dir), index.as_deref().map(Path::new))?;
                let t1 = t0.elapsed().as_secs_f64();
                // --px=<n> sets the picture side instead (as tiles.mjs: the sandbox's view)
                let mpp: f64 = match opt("px") {
                    Some(v) => {
                        cv.n as f64 * 0.02 * 1000.0
                            / v.parse::<f64>().map_err(|_| format!("--px={v}"))?
                    }
                    None => opt("mpp")
                        .map_or(Ok(1.0), |v| v.parse().map_err(|_| format!("--mpp={v}")))?,
                };
                let day = opt("day").unwrap_or_else(|| "196".into());
                let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
                let mut ssn = None;
                if day != "none" && cv.stand.is_some() && cv.temp.is_some() {
                    let mut s = mapdraw::Season::load(
                        &root,
                        day.parse().map_err(|_| format!("--day={day}"))?,
                    )?;
                    s.exact = flag("exact");
                    ssn = Some(s);
                }
                let count = cv.n as f64 * 0.02;
                let o = mapdraw::Opts {
                    mpp,
                    ground_symbols: opt("symbols").as_deref() != Some("screen"),
                    labels: flag("labels"),
                    serial: flag("serial"),
                    js: flag("exact"),
                    paper: flag("paper"),
                    unlit: false,
                    contours: true,
                    masses: false,
                    woods: false,
                    cliffs: false,
                    live: false,
                    plants: false,
                };
                let (rgb, px) = match opt("tile") {
                    // tiles of `--tile` km, each drawn alone from its cells and `--margin` more
                    // cells around, on all cores, then put side by side (the seam check)
                    Some(tk) => {
                        let tk: f64 = tk.parse().map_err(|_| format!("--tile={tk}"))?;
                        let mg: usize = opt("margin")
                            .map_or(Ok(10), |v| v.parse().map_err(|_| format!("--margin={v}")))?;
                        let (n, tc) = (cv.n, js_round(tk / 0.02));
                        let tp = js_round(tk * 1000.0 / mpp);
                        let nt = n / tc;
                        let px = nt * tp;
                        let o1 = mapdraw::Opts {
                            serial: true,
                            ..o.clone()
                        };
                        let ids: Vec<usize> = (0..nt * nt).collect();
                        let pics = game_core::sites::par::par_map(&ids, |&t| {
                            let (ti, tj) = (t % nt, t / nt);
                            let i0 = (ti * tc).saturating_sub(mg);
                            let j0 = (tj * tc).saturating_sub(mg);
                            let i1 = ((ti + 1) * tc + mg).min(n);
                            let j1 = ((tj + 1) * tc + mg).min(n);
                            // a square crop: the larger side, kept inside the cover
                            let m = (i1 - i0).max(j1 - j0);
                            let (i0, j0) = (i0.min(n - m), j0.min(n - m));
                            let mut c = cv.crop(i0, j0, m);
                            let (rgb, cpx) =
                                mapdraw::draw(&mut c, m as f64 * 0.02, &o1, ssn.as_ref());
                            let ppc = cpx / m;
                            (ti, tj, (ti * tc - i0) * ppc, (tj * tc - j0) * ppc, cpx, rgb)
                        });
                        let mut out = vec![0u8; px * px * 3];
                        for (ti, tj, ox, oy, cpx, rgb) in pics {
                            for y in 0..tp {
                                let src = ((oy + y) * cpx + ox) * 3;
                                let dst = ((tj * tp + y) * px + ti * tp) * 3;
                                out[dst..dst + tp * 3].copy_from_slice(&rgb[src..src + tp * 3]);
                            }
                        }
                        (out, px)
                    }
                    None => mapdraw::draw(&mut cv, count, &o, ssn.as_ref()),
                };
                let t2 = t0.elapsed().as_secs_f64();
                let outp = Path::new(out);
                if outp.extension().is_some_and(|e| e == "webp") {
                    mapdraw::write_webp(outp, px, px, &rgb)?;
                } else {
                    mapdraw::write_png(outp, px, px, &rgb)?;
                }
                eprintln!(
                    "drawn {px} x {px} px: read {t1:.2} s, draw {:.2} s, write {:.2} s",
                    t2 - t1,
                    t0.elapsed().as_secs_f64() - t2
                );
                Ok(())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, list] if cmd == "tiles-batch" => {
            // several windows of one world, the world built once (for review sets): `list` is a
            // text file of lines "dir x0 y0 count", each written as `tiles` would
            let run = || -> Result<(), String> {
                let num = |v: &str| v.parse::<usize>().map_err(|_| format!("not a number: {v}"));
                let text = std::fs::read_to_string(list).map_err(|e| e.to_string())?;
                let game_core::worldgen::cache::Terrain { sd, g, net, lf, .. } =
                    game_core::worldgen::cache::terrain(code)?;
                for line in text.lines().filter(|l| !l.trim().is_empty()) {
                    let p: Vec<&str> = line.split_whitespace().collect();
                    let [dir, x0, y0, count] = p[..] else {
                        return Err(format!("bad line: {line}"));
                    };
                    game_core::mapdraw::cells::write_tiles(
                        &g,
                        &net,
                        &lf,
                        num(x0)?,
                        num(y0)?,
                        num(count)?,
                        sd,
                        Path::new(dir),
                        code,
                    )
                    .map_err(|e| e.to_string())?;
                }
                Ok(())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, dir, stride] if cmd == "features" => {
            // a sample of the 20 m map for the diversity maps (user, 13 Dec): the tile in the
            // middle of every stride × stride km, without the detail pass
            let run = || -> Result<(), String> {
                let stride: usize = stride
                    .parse()
                    .map_err(|_| format!("not a number: {stride}"))?;
                let game_core::worldgen::cache::Terrain { sd, g, net, lf, .. } =
                    game_core::worldgen::cache::terrain(code)?;
                dump::write_features(&g, &net, &lf, stride.max(1), sd, Path::new(dir))
                    .map_err(|e| e.to_string())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, bake, out] if cmd == "index" => {
            // the land index (M1 2d slice 1): the places of a baked world, as JSON, and their
            // counts on stderr
            let run = || -> Result<(), String> {
                let t = std::time::Instant::now();
                let terrain = game_core::worldgen::cache::terrain(code)?;
                let ix = game_core::sites::index(&terrain, code, Path::new(bake))?;
                let json = serde_json::to_string(&ix).map_err(|e| e.to_string())?;
                std::fs::write(out, json).map_err(|e| e.to_string())?;
                for (k, v) in &ix.counts {
                    eprintln!("{k}: {v}");
                }
                for r in &ix.records {
                    eprintln!(
                        "record, {}: {} {} (place {})",
                        r.what, r.value, r.unit, r.id
                    );
                }
                eprintln!("total {:.1} s", t.elapsed().as_secs_f64());
                Ok(())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, out] if cmd == "seasons" => {
            // the rain seasons of a world and their reasons, for the sandbox's layer (from G8;
            // older worlds have none, and no file is written)
            let run = || -> Result<(), String> {
                let settings = world::WorldSettings::parse(code)?;
                let table = biomes::load_default()?;
                let w = world::generate(&settings, &table);
                match game_core::worldgen::seasons::layer(&w, &settings.fronts) {
                    Some(text) => std::fs::write(out, text).map_err(|e| e.to_string()),
                    None => {
                        eprintln!("no rain seasons before G8");
                        Ok(())
                    }
                }
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, what, dir, rest @ ..] if cmd == "testmap" => {
            // the sandbox's fixed test map (core/src/testmap.rs, data/sandbox/testmap)
            use game_core::testmap;
            let run = || -> Result<(), String> {
                let num = |v: &str| v.parse::<f64>().map_err(|_| format!("not a number: {v}"));
                let d = Path::new(dir);
                let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
                match (what.as_str(), rest) {
                    // (with a state as JSON: its own hash, or why it is refused)
                    ("hash", []) => println!("{}", testmap::hash(d, &testmap::state(d)?)?),
                    ("hash", [st]) => {
                        let st = testmap::other_state(d, &game_core::sky::Sky::load(&root)?, st)?;
                        println!("{}", testmap::hash(d, &st)?);
                    }
                    ("year", [out]) => testmap::year(&root, d, Path::new(out))?,
                    // the game, running for the window (core/src/play.rs)
                    ("play", [year, bake @ ..]) => {
                        let bake = bake.first().map(Path::new);
                        game_core::play::play(&root, d, Path::new(year), bake)?;
                    }
                    // a scenario replayed for the sandbox; all of them for the checks
                    ("scenario", [id, year]) => println!(
                        "{}",
                        game_core::scenario::one(&root, d, Path::new(year), id)?
                    ),
                    ("scenarios", []) => game_core::scenario::all(&root, d)?,
                    ("cell", [x, y]) => println!("{}", testmap::cell(d, num(x)?, num(y)?)?),
                    // a square of a world opened live: its cells (from the bake named by BAKE,
                    // or by the detail pass), its places and its start
                    // (with its corner, when it is not the one around the point: `x0,y0`)
                    ("square", [code, index, x, y, corner @ ..]) => {
                        let km = world::WorldSettings::parse(code)?.size_km;
                        let at = (num(x)?, num(y)?);
                        let (x0, y0) = match corner.first().map(|c| c.split_once(',')) {
                            Some(Some((a, b))) => {
                                let most = km - testmap::SQUARE_KM as f64;
                                let c = |v: &str| {
                                    let n = v.parse::<usize>().ok();
                                    n.filter(|&n| n as f64 <= most)
                                        .ok_or_else(|| format!("no such corner: {v}"))
                                };
                                (c(a)?, c(b)?)
                            }
                            Some(None) => return Err("a corner is x0,y0".into()),
                            None => testmap::square_at(km, at.0, at.1)?,
                        };
                        let game_core::worldgen::cache::Terrain { sd, g, net, lf, .. } =
                            game_core::worldgen::cache::terrain(code)?;
                        let n = testmap::SQUARE_KM;
                        // (and with a little more around, for the drawing)
                        let m = (n + 2 * testmap::WIDE_KM).min(net.nt);
                        let o = |c: usize| c.saturating_sub(testmap::WIDE_KM).min(net.nt - m);
                        let wide = d.join(testmap::WIDE);
                        let cells = |x: usize, y: usize, m: usize, d: &Path| {
                            game_core::mapdraw::cells::write_tiles(
                                &g, &net, &lf, x, y, m, sd, d, code,
                            )
                            .map_err(|e| e.to_string())
                        };
                        std::thread::scope(|s| {
                            let around = s.spawn(|| cells(o(x0), o(y0), m, &wide));
                            cells(x0, y0, n, d)?;
                            match around.join() {
                                Ok(done) => done,
                                Err(fell) => std::panic::resume_unwind(fell),
                            }
                        })?;
                        testmap::places_of(&wide, Path::new(index), code, (o(x0), o(y0)), m)?;
                        let start = root.join("data/sandbox/testmap");
                        let st =
                            testmap::square(d, code, km, Path::new(index), &start, at, (x0, y0))?;
                        println!("{}", testmap::hash(d, &st)?);
                    }
                    ("draw", [out]) => {
                        testmap::draw(&root, d, Path::new(out), None, None)?;
                    }
                    // the paper map of a square of cells, or (`d`: where it goes) of a part of a
                    // world, numbered from its corner (BAKE=<bake folder>)
                    ("paper", [out]) => {
                        let index = d.join("index.json");
                        let cv = game_core::mapdraw::Cover::read(d, Some(&index))?;
                        let all = testmap::places(d)?;
                        testmap::paper(&root, &cv, [0, 0], cv.n, &all, Path::new(out))?;
                    }
                    ("part", [code, index, i, j]) => {
                        let part =
                            |v: &str| v.parse::<usize>().map_err(|_| format!("not a number: {v}"));
                        let game_core::worldgen::cache::Terrain { sd, g, net, lf, .. } =
                            game_core::worldgen::cache::terrain(code)?;
                        let from = [part(i)? * testmap::PART_KM, part(j)? * testmap::PART_KM];
                        let most = net.nt;
                        if from.iter().any(|&v| v >= most) {
                            return Err("no such part of this world".into());
                        }
                        // (square: the last part of a world may reach back over the one before)
                        let km = testmap::PART_KM.min(most);
                        let at = from.map(|v| v.min(most - km));
                        let m = (km + 2 * testmap::WIDE_KM).min(most);
                        let o = at.map(|v| v.saturating_sub(testmap::WIDE_KM).min(most - m));
                        let files = game_core::mapdraw::cells::cells(
                            &g, &net, &lf, o[0], o[1], m, sd, code,
                        )
                        .map_err(|e| e.to_string())?;
                        let index = Path::new(index);
                        let cv = game_core::mapdraw::Cover::from_files(&files, Some(index))?;
                        let cells = game_core::worldgen::tile::CELLS;
                        let lead = [0, 1].map(|c| (at[c] - o[c]) * cells);
                        let all = testmap::places_in(index)?;
                        testmap::paper(&root, &cv, lead, km * cells, &all, d)?;
                    }
                    // (with the folder of the sheets of the whole world)
                    ("draw", [out, x, y, shared @ ..]) => {
                        let first = Some((num(x)?, num(y)?));
                        let shared = shared.first().map(Path::new);
                        testmap::draw(&root, d, Path::new(out), first, shared)?;
                    }
                    _ => {
                        return Err(
                            "testmap hash|cell|square|draw|paper|part|year|play|scenario|scenarios: see the usage".into(),
                        );
                    }
                }
                Ok(())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, bake, x, y] if cmd == "probe" => {
            // what the 20 m map holds at a point (sandbox debug, user 20 Dec): the cell of the
            // detail pass, read from the world baked in `bake`, and the cover drawn there
            let run = || -> Result<(), String> {
                use game_core::worldgen::{cover, detail, tile};
                let num = |v: &str| v.parse::<f64>().map_err(|_| format!("not a number: {v}"));
                let (x, y) = (num(x)?, num(y)?);
                let t = game_core::worldgen::cache::terrain(code)?;
                let side = t.net.nt * tile::CELLS;
                let c = |v: f64| ((v / tile::CELL_KM) as usize).min(side - 1);
                let (cx, cy) = (c(x), c(y));
                const MARGIN: usize = 4;
                let (x0, y0) = (cx.saturating_sub(MARGIN), cy.saturating_sub(MARGIN));
                let (x1, y1) = ((cx + MARGIN + 1).min(side), (cy + MARGIN + 1).min(side));
                let area = detail::Area {
                    cx0: x0,
                    cy0: y0,
                    nx: x1 - x0,
                    ny: y1 - y0,
                };
                // the baked world; without a bake of this version (bake folder "-" or refused),
                // the detail pass of the 7 km square around the point (slower)
                let sh = match detail::Baked::read(Path::new(bake), code) {
                    Ok(bk) => bk.sheet(&t.g, &t.net, &t.lf, t.sd, area),
                    Err(e) => {
                        eprintln!("no bake ({e}): the detail pass of the square around the point");
                        const HALO: usize = 150;
                        let (a0, b0) = (cx.saturating_sub(HALO), cy.saturating_sub(HALO));
                        let (a1, b1) = ((cx + HALO + 1).min(side), (cy + HALO + 1).min(side));
                        let blk = detail::Area {
                            cx0: a0,
                            cy0: b0,
                            nx: a1 - a0,
                            ny: b1 - b0,
                        };
                        detail::build(&t.g, &t.net, &t.lf, blk, t.sd)
                    }
                };
                let wnet = t.net.with_routed(&sh.streams);
                let cell = |a: usize, b: usize| {
                    let a = a.clamp(sh.cx0, sh.cx0 + sh.nx - 1);
                    let b = b.clamp(sh.cy0, sh.cy0 + sh.ny - 1);
                    sh.at(a, b).expect("inside the sheet").clone()
                };
                let w = tile::window_with(&t.g, &t.net, &wnet, &t.lf, cx, cy, 1, 1, t.sd, cell);
                let o = sh.at(cx, cy).ok_or("outside the sheet")?;
                let (cxk, cyk) = (
                    (cx as f64 + 0.5) * tile::CELL_KM,
                    (cy as f64 + 0.5) * tile::CELL_KM,
                );
                println!(
                    "cell {cx} {cy} ({cxk:.2}, {cyk:.2} km), height {:.1} m",
                    f64::from(o.e) * 1000.0
                );
                println!("ground: {}", cover::ground_name(w.ground[0]));
                println!(
                    "plants: {} (density {}, trees {}, shrubs {}, form {}, stand {})",
                    cover::veg_name(w.veg[0]),
                    w.vden[0],
                    w.trees[0],
                    w.shrub[0],
                    w.form[0],
                    w.stand[0]
                );
                let (on_ice, thick) = t.lf.cold.ice_at(&t.g, cxk, cyk);
                println!(
                    "ice (100 m): on {on_ice}, thickness {:.0} m, distance to ice {:.2} km",
                    thick * 1000.0,
                    t.lf.cold.ice_dist(&t.g, cxk, cyk)
                );
                println!("{o:#?}");
                Ok(())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code, dir, rest @ ..] if cmd == "bake" && rest.len() <= 2 => {
            // the detail pass on the whole world, kept in a folder (read by `tiles` with
            // BAKE=<folder>); [x y]: the start point (km), whose area is eroded first
            let run = || -> Result<(), String> {
                let t = std::time::Instant::now();
                let game_core::worldgen::cache::Terrain { sd, g, net, lf, .. } =
                    game_core::worldgen::cache::terrain(code)?;
                eprintln!(
                    "world, global pass, rivers, landforms: {:.1} s",
                    t.elapsed().as_secs_f64()
                );
                let start = match rest {
                    [x, y] => Some((
                        x.parse::<f64>().map_err(|_| format!("not a number: {x}"))?,
                        y.parse::<f64>().map_err(|_| format!("not a number: {y}"))?,
                    )),
                    _ => None,
                };
                let side = net.nt * game_core::worldgen::tile::CELLS;
                let t1 = std::time::Instant::now();
                let s = game_core::worldgen::detail::build_from(
                    &g,
                    &net,
                    &lf,
                    game_core::worldgen::detail::Area {
                        cx0: 0,
                        cy0: 0,
                        nx: side,
                        ny: side,
                    },
                    sd,
                    start,
                );
                eprintln!(
                    "detail pass, {side} x {side} cells: {:.1} s, {} streams",
                    t1.elapsed().as_secs_f64(),
                    s.streams.len()
                );
                game_core::worldgen::detail::Baked::write(&s, code, Path::new(dir))
                    .map_err(|e| e.to_string())?;
                eprintln!("total {:.1} s", t.elapsed().as_secs_f64());
                Ok(())
            };
            match game_core::worldgen::guarded(run) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!(
                "usage: worldgen dump|global <world settings> <folder> [contour]
       worldgen tiles <world settings> <folder> <x0 km> <y0 km> <count>
       worldgen bake <world settings> <folder> [start x km] [start y km]
       worldgen index <world settings> <bake folder> <out.json>
       worldgen seasons <world settings> <out.json>   (the rain seasons and their reasons, from G8)
       worldgen testmap hash <dir> [<state json>] | cell <dir> <x> <y> | draw <dir> <out dir> <day> [<x> <y>] |
                        year <dir> <out dir> | play <dir> <year dir>   (the game, by lines on the input and the output) |
                        square <dir> <world settings> <index.json> <x> <y>   (a square of a world, opened live) |
                        scenario <dir> <id> <year dir> | scenarios <dir>   (the sandbox's fixed test map)
       worldgen probe <world settings> <bake folder> <x km> <y km>"
            );
            ExitCode::FAILURE
        }
    }
}

/// JavaScript's Math.round for the tile sizes.
fn js_round(v: f64) -> usize {
    game_core::mapdraw::js::round(v) as usize
}
