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
                dump::write_tiles(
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
                    dump::write_tiles(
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
       worldgen probe <world settings> <bake folder> <x km> <y km>"
            );
            ExitCode::FAILURE
        }
    }
}
