//! World generation (M1). Step 1, the world sheet, is a port of the Biome Atlas prototype.
//! Rules: .claude/rules/worldgen.md. Parity with the prototype: tools/parity/.
//!
//! # How a world is made
//!
//! 1. `world`, `v2`: the world sheet (about 1 km cells): plates, relief, climate, rock. Frozen.
//! 2. `global`: the 100 m pass over the whole map: erosion, lakes, rock, landscape units
//!    (`units`), rivers traced once (`rivers`), then the landforms placed (`landforms`, which
//!    holds the per-terrain parts: `dry`, `cold`, `karst`, `volcano`, `coast` ...).
//! 3. `tile`, `detail`: the 20 m cells of any window, built from the passes above; `cover`
//!    gives each cell its ground and plants. `dump` writes them for the review tools.
//!
//! # Short names used throughout (a glossary for readers and modders)
//!
//! | Name | Meaning |
//! |---|---|
//! | `w` | the world sheet (`world::World`) |
//! | `g` | the 100 m pass (`global::Global`); its grids are `n` × `n` cells, row by row (`k = j * n + i`) |
//! | `net` | the river network (`rivers::Network`): reaches as point lines |
//! | `lf` | the placed landforms (`landforms::Landforms`) |
//! | `sd` | the world's seed (settings seed × 101); a subsystem adds its own offset (`sd + 1540.0`): see `core/tests/seed_offsets.rs` |
//! | `x`, `y` | a place on the map, km from the top-left corner |
//! | `cx`, `cy` | a 20 m cell's column and row; `ti`, `tj` a 1 km tile's |
//! | `gk` | km per 100 m cell (`g.m / 1000`) |
//! | `e` | ground height, km (sea below 0) |
//! | `p`, `t` | yearly rain (mm) and mean temperature (°C) |
//! | `k` | a cell's index in a grid, or a strength from 0 to 1 (`canyon_k`, `badland_k`) |
//! | `h2(i, j, s)` | a fixed random number 0..1 for a grid point and a seed (`noise`) |
//! | `fbm(x, y, s, octaves)` | smooth noise 0..1, about 1 unit across per feature (`noise`) |
//! | `smoothc(a, b, v)` | 0 below `a`, 1 above `b`, smooth between (or the reverse if `a > b`) |
//! | `cubic(grid, n, fx, fy)` | a grid read smoothly between its cells |
//!
//! Values marked "Proposed" in comments are Claude's, waiting for the user's look; others are
//! the user's decisions or ports of the Atlas prototype. Decisions are logged in
//! `docs/TRANSMISSION.md` (numbers in parentheses) and described in `docs/design/`.

// The Atlas writes 6.28, 6.2832 and 3.14 where TAU or PI would be expected. The port keeps
// its literals: the exact constants would change every world.
#![allow(clippy::approx_constant)]

pub mod badlands;
pub mod biomes;
pub mod cache;
pub mod climate;
pub mod coast;
pub mod cold;
pub mod cover;
pub mod detail;
pub mod dissect;
pub mod dry;
pub mod dump;
pub mod falls;
mod flow;
pub mod foothills;
pub mod fronts;
pub mod geology;
pub mod glacial;
pub mod global;
mod grid;
pub mod ground;
pub mod js;
pub mod karst;
pub mod landforms;
pub mod midmtn;
mod near;
pub mod noise;
pub mod ravines;
pub mod relics;
pub mod rivers;
pub mod rugged;
pub mod savanna;
pub mod scree;
pub mod seasons;
pub mod stands;
mod sweep;
pub mod tile;
pub mod timing;
pub mod tropical;
pub mod units;
pub mod v2;
pub mod valleys;
pub mod volcano;
pub mod wetlands;
pub mod world;

/// Version of the world generator. Part of every world code (GM3): any change to what the
/// generator makes raises it, and old versions stay available so old codes rebuild old worlds.
/// Version 1 is the Atlas v71 port.
pub const GENERATOR_VERSION: u32 = 8;

/// Runs a piece of world generation so that a failure inside it, in any of its worker threads,
/// comes back as an error message instead of ending the program (code review, 15 Dec). The
/// game and the tools call the generator through it.
pub fn guarded<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(payload) => {
            let msg = payload
                .downcast_ref::<&str>()
                .map(|s| (*s).to_string())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown failure".to_string());
            Err(format!("world generation failed: {msg}"))
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_failure_inside_generation_comes_back_as_an_error() {
        let r: Result<(), String> = super::guarded(|| {
            super::detail::par_cells(4, 64, |a, b| {
                assert!(!(a == 2 && b == 40), "cell 2 40 broke");
            });
            Ok(())
        });
        let e = r.unwrap_err();
        assert!(e.contains("cell 2 40 broke"), "{e}");
        assert_eq!(super::guarded(|| Ok(7)), Ok(7));
    }

    /// The stamp of the kept worlds (`build.rs`) counts every table of the game data that the
    /// generator names in its code, and no other.
    #[test]
    fn the_stamp_covers_the_data_read() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let names = |dir: &str| -> Vec<std::path::PathBuf> {
            let all = std::fs::read_dir(root.join(dir)).unwrap();
            all.map(|e| e.unwrap().path()).collect()
        };
        let code: String = (names("src/worldgen").iter())
            .map(|p| std::fs::read_to_string(p).unwrap())
            .collect();
        let mut read: Vec<String> = (names("../data/game/world").iter())
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .filter(|f| {
                code.contains(&format!("\"{f}\"")) || code.contains(&format!("world/{f}\""))
            })
            .collect();
        read.sort();
        assert_eq!(read.join(" "), env!("TERRAIN_DATA"));
    }
}
