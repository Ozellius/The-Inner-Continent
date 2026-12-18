//! Build script: a stamp of the world generator's code and world data (`TERRAIN_STAMP`), so a
//! world kept on disk by `worldgen::cache` is used only by the code that made it.

use std::path::{Path, PathBuf};

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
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
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dirs = [
        root.join("src/worldgen"),
        root.join("../data/game/world"),
        root.join("../data/source/world"),
    ];
    let mut all = Vec::new();
    for d in &dirs {
        println!("cargo:rerun-if-changed={}", d.display());
        files(d, &mut all);
    }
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
    println!("cargo:rustc-env=TERRAIN_STAMP={h:016x}");
}
