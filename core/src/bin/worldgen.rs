//! Command-line access to the world generator, for parity checks and reviews.
//!
//!     cargo run --release --bin worldgen -- dump <world settings> <folder>
//!
//! World settings use the Atlas notation, for example S100_R3_T10_P900_C1_W1_Acollision_D0.85.

use std::path::Path;
use std::process::ExitCode;

use game_core::worldgen::{biomes, dump, world};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, code, dir] if cmd == "dump" => {
            let run = || -> Result<(), String> {
                let settings = world::WorldSettings::parse(code)?;
                let table = biomes::load_default()?;
                let w = world::generate(&settings, &table);
                dump::write(&w, Path::new(dir)).map_err(|e| e.to_string())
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
            eprintln!("usage: worldgen dump <world settings> <folder>");
            ExitCode::FAILURE
        }
    }
}
