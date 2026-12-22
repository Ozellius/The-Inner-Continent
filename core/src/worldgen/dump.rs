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
/// little-endian grids: e, area, q, flow (.f32), sea, lith, lake, unit (.u8), down (.i32).
pub fn write_global(g: &super::global::Global, dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    for (name, grid) in [
        ("e", &g.e),
        ("area", &g.area),
        ("q", &g.q),
        ("flow", &g.flow),
        ("p", &g.p),
        ("t", &g.t),
        ("t_at", &g.t_at),
        ("tex_none", &g.tex_none),
        ("tex_bal", &g.tex_bal),
        ("tex_amp", &g.tex_amp),
    ] {
        write_f32(&dir.join(format!("{name}.f32")), grid)?;
    }
    fs::write(dir.join("sea.u8"), &g.sea)?;
    fs::write(dir.join("lith.u8"), &g.lith)?;
    fs::write(dir.join("lake.u8"), &g.lake)?;
    fs::write(dir.join("unit.u8"), &g.units.kind)?;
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

/// A sample of the 20 m map for the diversity maps (user, 13 Dec): the 1 km tile in the middle
/// of every stride × stride km square, without the detail pass, the tiles side by side in a grid
/// of ns × ns: e (.f32), water, rock, ground, veg, form, stand, dune, wet, coast, slip (.u8) and
/// meta.json (ns, stride, the first tile).
pub fn write_features(
    g: &super::global::Global,
    net: &super::rivers::Network,
    lf: &super::landforms::Landforms,
    stride: usize,
    sd: f64,
    dir: &Path,
) -> std::io::Result<()> {
    use super::tile::{CELLS, tile};
    fs::create_dir_all(dir)?;
    let ns = net.nt / stride;
    let off = stride / 2;
    let m = ns * CELLS;
    let mut e = vec![0f32; m * m];
    let mut lay: Vec<Vec<u8>> = vec![vec![0u8; m * m]; 10];
    for sj in 0..ns {
        for si in 0..ns {
            let t = tile(g, net, lf, si * stride + off, sj * stride + off, sd);
            for b in 0..CELLS {
                for a in 0..CELLS {
                    let k = (sj * CELLS + b) * m + si * CELLS + a;
                    let c = b * CELLS + a;
                    e[k] = t.e[c];
                    for (l, src) in [
                        &t.water, &t.rock, &t.ground, &t.veg, &t.form, &t.stand, &t.dune, &t.wet,
                        &t.coast, &t.slip,
                    ]
                    .iter()
                    .enumerate()
                    {
                        lay[l][k] = src[c];
                    }
                    // the tree form counts only where trees grow
                    if t.trees[c] == 0 && t.stand[c] == 0 {
                        lay[4][k] = 255;
                    }
                }
            }
        }
    }
    write_f32(&dir.join("e.f32"), &e)?;
    for (l, name) in [
        "water", "rock", "ground", "veg", "form", "stand", "dune", "wet", "coast", "slip",
    ]
    .iter()
    .enumerate()
    {
        fs::write(dir.join(format!("{name}.u8")), &lay[l])?;
    }
    fs::write(
        dir.join("meta.json"),
        format!("{{\"ns\":{ns},\"stride\":{stride},\"off\":{off},\"cells\":{CELLS}}}\n"),
    )
}
