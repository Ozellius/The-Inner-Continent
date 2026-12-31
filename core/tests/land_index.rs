//! The land index (M1 2d slices 1 and 2) holds its counts on the baked test worlds, keeps out
//! of the map-edge tiles, every sinking stream has its spring, the traces keep their rules, and
//! the animal trails their density and passes.
//!
//! Needs the bakes (`worldgen bake <code> target/bakes/<code>`, about 9 minutes and 490 MB a
//! world), so it is ignored by default: `cargo test --release --test land_index -- --ignored`.
//! The counts are in tools/parity/land_index_counts.tsv (`land_index_counts.py --write`); a
//! change to the finders or their rules that moves them is either fixed or accepted by writing
//! the table again, after review.

use std::path::Path;

#[test]
#[ignore]
fn sites_counts_hold() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let table = std::fs::read_to_string(root.join("tools/parity/land_index_counts.tsv")).unwrap();
    let mut lines = table.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let mut checked = 0;
    // LAND_INDEX_PART=1/2 checks the worlds 1, 3, 5... and 2/2 the others, to run side by side;
    // without it, every world
    let part = std::env::var("LAND_INDEX_PART").unwrap_or("1/1".into());
    let (k, of) = part.split_once('/').expect("LAND_INDEX_PART: k/of");
    let (k, of): (usize, usize) = (k.parse().unwrap(), of.parse().unwrap());
    assert!(
        (1..=of).contains(&k),
        "LAND_INDEX_PART: k/of, k from 1 to of"
    );
    for (n, line) in lines.enumerate() {
        if n % of != k - 1 {
            continue;
        }
        let v: Vec<&str> = line.split('\t').collect();
        let code = v[0];
        let bake = root.join("target/bakes").join(code);
        if !bake.join("meta.json").exists() {
            eprintln!("{code}: not baked, skipped");
            continue;
        }
        unsafe { std::env::set_var("WORLD_CACHE", root.join("target/worlds")) };
        let t = game_core::worldgen::cache::terrain(code).unwrap();
        let ix = game_core::sites::index(&t, code, &bake).unwrap();
        // the map-edge tiles cannot be entered: no place in them
        let side = t.g.size_km();
        let inside = |x: f64, y: f64| x.min(y) >= 1.0 && x.max(y) <= side - 1.0;
        for p in &ix.places {
            let pts = p
                .line
                .iter()
                .flatten()
                .map(|q| (f64::from(q[0]), f64::from(q[1])));
            assert!(
                std::iter::once((p.x, p.y))
                    .chain(pts)
                    .all(|(x, y)| inside(x, y)),
                "{code}: {} {} in the map-edge tiles",
                p.kind,
                p.id
            );
        }
        // every stream that sinks comes out at a spring lower down (PL3)
        for p in ix.places.iter().filter(|p| {
            p.kind == "cave" && p.m.get("active") == Some(&1.0) && p.m.get("way") == Some(&1.0)
        }) {
            let out =
                p.links.iter().map(|&q| &ix.places[q as usize]).find(|q| {
                    q.kind == "spring" || (q.kind == "cave" && q.m.get("way") == Some(&3.0))
                });
            assert!(
                out.is_some_and(|q| q.z < p.z),
                "{code}: swallow hole {} has no spring below it",
                p.id
            );
        }
        // every canyon has cliffs for banks (PL5, the slice 2 gate)
        let min_wall = game_core::sites::rules::load().unwrap().canyon.min_wall;
        for p in ix.places.iter().filter(|p| p.kind == "canyon") {
            assert!(
                p.m["wall"] >= min_wall,
                "{code}: canyon {} has no cliffs for banks",
                p.id
            );
        }
        // every place one acts on is reached (user, 31 Dec): the ways added for it are real climbs,
        // up from their foot, a canyon's no higher than the rope; and no story loses a site
        let rope = game_core::sites::rules::load().unwrap().access.rope_m;
        for p in (ix.places.iter()).filter(|p| p.m.contains_key("access")) {
            let canyon = (p.links.iter()).any(|&q| ix.places[q as usize].kind == "canyon");
            assert!(
                p.kind == "way" && p.m["height"] >= 0.0 && (!canyon || p.m["height"] <= rope),
                "{code}: way {} for access, {} m",
                p.id,
                p.m["height"]
            );
        }
        for p in ix.places.iter().filter(|p| p.kind == "lore") {
            let of = |p: &game_core::sites::Place| -> Option<(f64, usize)> {
                let (_, s) = p.why.split_once(", site ")?;
                let n = s.split_once(" of ")?.1.split(':').next()?.parse().ok()?;
                Some((p.m["team"], n))
            };
            let Some((team, sites)) = of(p) else { continue };
            let got = (ix.places.iter())
                .filter(|q| q.kind == "lore" && q.m["team"] == team)
                .count();
            assert_eq!(got, sites, "{code}: the sites of team {team}");
        }
        // the traces (slice 4): one landing, at most eight teams per 100 km of side, and the
        // dive team only where more than two caves have a sump (PL8, PL10)
        let n = |k: &str| ix.places.iter().filter(|p| p.kind == k).count();
        assert_eq!(n("landing"), 1, "{code}: one landing spot");
        let mut teams: Vec<i64> = ix
            .places
            .iter()
            .filter(|p| p.kind == "lore")
            .map(|p| p.m["team"] as i64)
            .collect();
        teams.sort();
        teams.dedup();
        // (eight on a 100 km side, scaled with the side, at most the 14 written stories)
        let most = ((8.0 * side / 100.0).round() as usize).min(14);
        assert!(teams.len() <= most, "{code}: {} teams", teams.len());
        let sumps = ix
            .places
            .iter()
            .filter(|p| p.kind == "cave" && p.m.get("sump") == Some(&1.0))
            .count();
        assert!(
            sumps > 2 || !teams.contains(&13),
            "{code}: the dive team with {sumps} sumps"
        );
        // animal trails (slice 5, AT1 to AT4): about 1 km per km² at most in open country,
        // less elsewhere, so the world's mean stays well under it; and passes have trails
        // through them (user, 20 Dec)
        let trails: Vec<_> = ix
            .places
            .iter()
            .filter(|p| p.kind == "animal trail")
            .collect();
        let km: f64 = trails.iter().map(|p| p.m["km"]).sum();
        let per = km / (side * side);
        assert!(
            (0.05..=1.2).contains(&per),
            "{code}: {per:.2} km of animal trail per km²"
        );
        let pts: Vec<(f64, f64)> = trails
            .iter()
            .flat_map(|p| p.line.iter().flatten())
            .map(|q| (f64::from(q[0]), f64::from(q[1])))
            .collect();
        // (cols in the alpine and permafrost belts, on ice or bare rock, have few or none: they
        // are left out, and a third of the others is the floor)
        let cols: Vec<_> = ix
            .places
            .iter()
            .filter(|p| p.kind == "col" && !matches!(p.biome.as_str(), "alpine" | "permafrost"))
            .collect();
        let served = cols
            .iter()
            .filter(|c| pts.iter().any(|&(x, y)| (x - c.x).hypot(y - c.y) < 0.3))
            .count();
        assert!(
            cols.is_empty() || served * 3 >= cols.len(),
            "{code}: trails through {served} of {} cols",
            cols.len()
        );
        for (k, want) in head[1..].iter().zip(&v[1..]) {
            let got = ix.counts.get(*k).copied().unwrap_or(0);
            assert_eq!(got.to_string(), *want, "{code}: {k}");
        }
        checked += 1;
    }
    assert!(checked > 0, "no baked world to check");
}
