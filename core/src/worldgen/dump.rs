//! Writes a world sheet to a folder in the format tools/parity/ reads, so the Rust world can
//! be compared with the Atlas prototype's world cell by cell and drawn as a picture.
//!
//! Folder content: meta.json (size, setting, candidates, areas...) and one raw little-endian
//! file per grid: e, t, p, asp, acc, vh, w, grain, grain_k, strike, strike_k, age, ice (.f32), sea, lith, lake (.u8),
//! down (.i32).

use std::fs;
use std::path::Path;

use super::world::World;

fn write_f32(path: &Path, v: &[f32]) -> std::io::Result<()> {
    fs::write(
        path,
        v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>(),
    )
}

fn json_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn write(world: &World, dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    for (name, grid) in [
        ("e", &world.e),
        ("t", &world.t),
        ("p", &world.p),
        ("asp", &world.asp),
        ("acc", &world.acc),
        ("vh", &world.vh),
        ("w", &world.w),
        ("grain", &world.grain),
        ("grain_k", &world.grain_k),
        ("strike", &world.strike),
        ("strike_k", &world.strike_k),
        ("age", &world.age),
        ("ice", &world.ice),
    ] {
        write_f32(&dir.join(format!("{name}.f32")), grid)?;
    }
    fs::write(dir.join("sea.u8"), &world.sea)?;
    fs::write(dir.join("lith.u8"), &world.lith)?;
    fs::write(dir.join("lake.u8"), &world.lake)?;
    fs::write(
        dir.join("down.i32"),
        world
            .down
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<u8>>(),
    )?;
    let list = |v: Vec<String>| v.join(",");
    let meta = format!(
        "{{\"n\":{},\"kmpp\":{},\"setting\":{},\"volc\":[{}],\"trend\":{},\"accT\":{},\"cand\":[{}],\"area\":[{}],\"edifices\":{}}}\n",
        world.n,
        world.kmpp,
        json_str(world.setting.name()),
        list(world.volc.iter().map(|v| json_str(v)).collect()),
        world.trend,
        world.acc_t,
        list(world.cand.iter().map(|c| json_str(c)).collect()),
        list(world.area.iter().map(|a| a.to_string()).collect()),
        world.edifices.len(),
    );
    fs::write(dir.join("meta.json"), meta)
}

/// Writes the global pass (100 m) to a folder: meta.json (n, metres per cell) and raw
/// little-endian grids: e, area, q (.f32), sea, lith, lake (.u8), down (.i32).
pub fn write_global(g: &super::global::Global, dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    for (name, grid) in [
        ("e", &g.e),
        ("area", &g.area),
        ("q", &g.q),
        ("p", &g.p),
        ("t", &g.t),
    ] {
        write_f32(&dir.join(format!("{name}.f32")), grid)?;
    }
    fs::write(dir.join("sea.u8"), &g.sea)?;
    fs::write(dir.join("lith.u8"), &g.lith)?;
    fs::write(dir.join("lake.u8"), &g.lake)?;
    fs::write(
        dir.join("down.i32"),
        g.down
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<u8>>(),
    )?;
    fs::write(
        dir.join("meta.json"),
        format!(
            "{{\"n\":{},\"m\":{}}}
",
            g.n, g.m
        ),
    )
}
