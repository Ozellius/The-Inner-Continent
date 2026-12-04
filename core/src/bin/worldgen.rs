//! Command-line access to the world generator, for parity checks and reviews.
//!
//!     cargo run --release --bin worldgen -- dump <world settings> <folder>
//!     cargo run --release --bin worldgen -- tiles <world settings> <folder> <x0 km> <y0 km> <count>
//!         (count × count tiles of 1 km at 20 m, each built on its own)
//!     cargo run --release --bin worldgen -- global <world settings> <folder> [contour]   (the 100 m pass)
//!     cargo run --release --bin worldgen -- landforms <world settings>   (list the landforms: kind, x km, y km)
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
            match run() {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("worldgen: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [cmd, code] if cmd == "landforms" => {
            let run = || -> Result<(), String> {
                let settings = world::WorldSettings::parse(code)?;
                let table = biomes::load_default()?;
                let w = world::generate(&settings, &table);
                let sd = settings.seed * 101.0;
                let g = global::build(&w, settings.size_km, sd, global::Fabric::Strike);
                let net = rivers::trace(&g, sd);
                let lf = landforms::place(&g, &net, sd);
                for it in &lf.items {
                    println!(
                        "{} {:.2} {:.2}",
                        landforms::NAMES[it.kind as usize],
                        it.x,
                        it.y
                    );
                }
                println!("boulders {}", lf.boulders.len());
                Ok(())
            };
            match run() {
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
                let settings = world::WorldSettings::parse(code)?;
                let table = biomes::load_default()?;
                let w = world::generate(&settings, &table);
                let sd = settings.seed * 101.0;
                let g = global::build(&w, settings.size_km, sd, global::Fabric::Strike);
                let net = rivers::trace(&g, sd);
                // NO_LANDFORMS=1: the tiles without landforms, for before/after pictures
                let lf = if std::env::var("NO_LANDFORMS").is_ok_and(|v| v == "1") {
                    landforms::Landforms::none(net.nt)
                } else {
                    landforms::place(&g, &net, sd)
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
                )
                .map_err(|e| e.to_string())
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
            eprintln!(
                "usage: worldgen dump|global <world settings> <folder> [contour]
       worldgen tiles <world settings> <folder> <x0 km> <y0 km> <count>"
            );
            ExitCode::FAILURE
        }
    }
}
