//! The finished terrain of a world (the 100 m pass, the rivers and the landforms), built once
//! and kept on disk, so the tools and later steps (sites, M1 step 2d) do not build it again.
//!
//! A kept world is used only by the code that made it: its file name holds the world code and
//! a stamp of the generator's code and world data (`build.rs`), so any change to them builds
//! the world again. The folder is `WORLD_CACHE` (default `target/worlds`); `WORLD_CACHE=off`
//! builds every time and keeps nothing. Code outside `worldgen/` (the sites to come) can change
//! without building the terrain again.

use std::path::PathBuf;

use super::global::{self, Global};
use super::landforms::{self, Landforms};
use super::rivers::{self, Network};
use super::{biomes, world};

/// The stamp of the generator's code and world data.
pub const STAMP: &str = env!("TERRAIN_STAMP");

/// A world's finished terrain.
pub struct Terrain {
    pub settings: world::WorldSettings,
    /// The world's seed for the subsystems (`settings.seed × 101`).
    pub sd: f64,
    pub g: Global,
    pub net: Network,
    pub lf: Landforms,
}

/// Builds the terrain of a world code, without the cache.
pub fn build(code: &str) -> Result<Terrain, String> {
    let settings = world::WorldSettings::parse(code)?;
    let table = biomes::load_default()?;
    let w = world::generate(&settings, &table);
    let sd = settings.seed * 101.0;
    let g = global::build(&w, settings.size_km, sd, global::Fabric::Strike);
    let mut net = rivers::trace(&g, sd);
    let lf = landforms::place(&g, &mut net, sd);
    Ok(Terrain {
        settings,
        sd,
        g,
        net,
        lf,
    })
}

fn folder() -> Option<PathBuf> {
    match std::env::var("WORLD_CACHE") {
        Ok(v) if v == "off" => None,
        Ok(v) if !v.is_empty() => Some(PathBuf::from(v)),
        _ => Some(PathBuf::from("target/worlds")),
    }
}

/// The terrain of a world code: read from the cache when the same code made it, else built
/// and kept. A cache that cannot be read or written is only skipped.
pub fn terrain(code: &str) -> Result<Terrain, String> {
    let Some(dir) = folder() else {
        return build(code);
    };
    let file = dir.join(format!("{code}.{STAMP}.bin"));
    if let Ok(bytes) = std::fs::read(&file)
        && let Ok((g, net, lf)) = postcard::from_bytes::<(Global, Network, Landforms)>(&bytes)
    {
        let settings = world::WorldSettings::parse(code)?;
        let sd = settings.seed * 101.0;
        return Ok(Terrain {
            settings,
            sd,
            g,
            net,
            lf,
        });
    }
    let t = build(code)?;
    if let Ok(bytes) = postcard::to_stdvec(&(&t.g, &t.net, &t.lf)) {
        // what another version of the engine kept is of no further use, whatever its code (it is
        // never read again: 9 GB of it had gathered by 22 Dec)
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.ends_with(".bin") && !n.ends_with(&format!(".{STAMP}.bin")) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        let _ = std::fs::create_dir_all(&dir);
        // written under another name first, so a half-written file is never read
        let part = dir.join(format!("{code}.{STAMP}.part"));
        if std::fs::write(&part, bytes).is_ok() {
            let _ = std::fs::rename(&part, &file);
        }
    }
    Ok(t)
}
