//! Command-line access to the world generator, for parity checks and reviews.
//!
//!     cargo run --release --bin worldgen -- dump <world settings> <folder>
//!     cargo run --release --bin worldgen -- global <world settings> <folder> [contour]   (the 100 m pass)
//!
//! World settings use the Atlas notation, for example S100_R3_T10_P900_C1_W1_Acollision_D0.85.

use std::path::Path;
use std::process::ExitCode;

use game_core::worldgen::{biomes, dump, global, world};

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
            match run() {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage: worldgen dump|global <world settings> <folder> [contour]");
            ExitCode::FAILURE
        }
    }
}
