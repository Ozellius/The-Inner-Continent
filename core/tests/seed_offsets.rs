//! Separate random streams (code review, 15 Dec): every subsystem draws its noise from the world
//! seed plus its own offset (`sd + 1540.0`). Two files using the same offset read the same noise,
//! so unrelated features line up. This test lists every `sd + <number>` in the world generator
//! and fails when one offset is used in two files, unless the pair is known and harmless (below).
//! A new feature takes an unused offset.

use std::collections::{BTreeMap, BTreeSet};

/// Offsets shared on purpose or harmlessly, with the files and the reason.
const SHARED: &[(&str, &[&str], &str)] = &[
    // the frozen world sheet (v2): its two files are one subsystem
    ("70", &["v2.rs", "world.rs"], "frozen world sheet"),
    ("71", &["v2.rs", "world.rs"], "frozen world sheet"),
    ("72", &["v2.rs", "world.rs"], "frozen world sheet"),
    ("73", &["v2.rs", "world.rs"], "frozen world sheet"),
    // G6 tectonic provinces (TRANSMISSION 469): a province builds the one-setting structures of
    // G2 to G5 with their own seeds (the main province on the world's `sd`, the others shifted by
    // 1000 each); in G6 world.rs no longer draws those structures, so no world reads both
    (
        "30",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "40",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "210",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "211",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "212",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "300",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "320",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "321",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "322",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "323",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "324",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "325",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "330",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "340",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "350",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    (
        "351",
        &["provinces.rs", "world.rs"],
        "G6 provinces replace the one-setting structures",
    ),
    // small offsets on a local `sd` that is already shifted (dry.rs: 1410 and up; wetlands.rs:
    // 1700), so they do not meet the world sheet's own small offsets
    ("1", &["dry.rs", "wetlands.rs", "world.rs"], "local seeds"),
    ("2", &["dry.rs", "wetlands.rs", "world.rs"], "local seeds"),
    ("3", &["dry.rs", "wetlands.rs"], "local seeds"),
    ("4", &["dry.rs", "world.rs"], "local seeds"),
    ("5", &["dry.rs", "world.rs"], "local seeds"),
    ("6", &["dry.rs", "wetlands.rs"], "local seeds"),
    ("7", &["dry.rs", "wetlands.rs", "world.rs"], "local seeds"),
];

/// The offsets after `sd + ` in a source text (`sd` as a whole word, or a field `.sd`).
fn offsets(src: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let b = src.as_bytes();
    let mut from = 0;
    while let Some(p) = src[from..].find("sd + ") {
        let at = from + p;
        from = at + 5;
        if at > 0 && (b[at - 1].is_ascii_alphanumeric() || b[at - 1] == b'_') {
            continue;
        }
        let num: String = src[from..]
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let num = num.trim_end_matches(".0").trim_end_matches('.');
        if !num.is_empty() {
            out.insert(num.to_string());
        }
    }
    out
}

#[test]
fn no_two_subsystems_share_a_seed_offset() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/worldgen");
    let mut by_offset: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for entry in std::fs::read_dir(&dir).expect("worldgen sources") {
        let path = entry.expect("source entry").path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let text = std::fs::read_to_string(&path).expect("source text");
        // comments name offsets as examples: only code counts
        let src: String = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        for o in offsets(&src) {
            by_offset.entry(o).or_default().insert(name.clone());
        }
    }
    let mut bad = Vec::new();
    for (o, files) in &by_offset {
        if files.len() < 2 {
            continue;
        }
        let known = SHARED
            .iter()
            .find(|(k, _, _)| k == o)
            .is_some_and(|(_, ok, _)| files.iter().all(|f| ok.contains(&f.as_str())));
        if !known {
            bad.push(format!(
                "sd + {o}: {}",
                files.iter().cloned().collect::<Vec<_>>().join(", ")
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "seed offsets used by more than one file:\n{}",
        bad.join("\n")
    );
}
