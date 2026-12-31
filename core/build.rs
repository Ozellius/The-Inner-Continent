//! Build script: a stamp of the world generator's code and world data (`TERRAIN_STAMP`), so a
//! world kept on disk by `worldgen::cache` is used only by the code that made it (or by a later
//! one proven to make the same worlds: `same_output.txt`); and one of the
//! map drawing (`DRAW_STAMP`), so a kept paper map is drawn again when the drawing changes;
//! and one of its altitude numbers (`NUMBERS_STAMP`).

use std::path::{Path, PathBuf};

/// The game data the generator reads (`worldgen::tests::the_stamp_covers_the_data_read` checks
/// that none is missing).
const TERRAIN_DATA: [&str; 6] = [
    "atlas_biomes.json",
    "forest_stands.json",
    "ground_types.json",
    "shrub_stands.json",
    "tree_calendar.json",
    "vegetation_types.json",
];

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    if dir.is_file() {
        return out.push(dir.to_path_buf());
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn main() {
    // (asked for at each run: fixed in the compiled script, it could name a copy of the
    // repository since deleted, and the stamp was that of no file at all, 28 Dec)
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = root.as_path();
    // (the texts of the encyclopedia lie in the same folder: rewriting one makes no other world)
    let mut terrain = vec![root.join("src/worldgen")];
    for f in TERRAIN_DATA {
        let p = root.join("../data/game/world").join(f);
        assert!(p.is_file(), "no {}", p.display());
        terrain.push(p);
    }
    println!("cargo:rustc-env=TERRAIN_DATA={}", TERRAIN_DATA.join(" "));
    let sources = format!("{:016x}", stamp(&terrain));
    println!("cargo:rustc-env=TERRAIN_SOURCES={sources}");
    println!(
        "cargo:rustc-env=TERRAIN_STAMP={}",
        same_output(root, &sources)
    );
    let drawing = [root.join("src/mapdraw")];
    println!("cargo:rustc-env=DRAW_STAMP={:016x}", stamp(&drawing));
    let numbers = [root.join("src/numbers")];
    println!("cargo:rustc-env=NUMBERS_STAMP={:016x}", stamp(&numbers));
}

/// The stamp of the generator with these sources: that of an earlier one proven to make the same
/// worlds (`same_output.txt`), or their own.
fn same_output(root: &Path, sources: &str) -> String {
    let list = root.join("same_output.txt");
    println!("cargo:rerun-if-changed={}", list.display());
    let text = std::fs::read_to_string(list).unwrap_or_default();
    let mut pairs = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(' '));
    let same = pairs.find(|(from, _)| *from == sources);
    same.map_or(sources, |(_, to)| to.trim()).to_owned()
}

fn stamp(dirs: &[PathBuf]) -> u64 {
    let mut all = Vec::new();
    for d in dirs {
        println!("cargo:rerun-if-changed={}", d.display());
        files(d, &mut all);
    }
    assert!(!all.is_empty(), "no source files in {dirs:?}");
    all.sort();
    // FNV-1a over each file's name and bytes
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in &all {
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned());
        let bytes = std::fs::read(p).unwrap_or_default();
        for b in name.unwrap_or_default().bytes().chain(bytes) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}
