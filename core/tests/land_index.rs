//! The land index (M1 2d slice 1) holds its counts on the baked test worlds.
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
    for line in lines {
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
        for (k, want) in head[1..].iter().zip(&v[1..]) {
            let got = ix.counts.get(*k).copied().unwrap_or(0);
            assert_eq!(got.to_string(), *want, "{code}: {k}");
        }
        checked += 1;
    }
    assert!(checked > 0, "no baked world to check");
}
