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
        ("tex_none", &g.tex_none),
        ("tex_bal", &g.tex_bal),
        ("tex_amp", &g.tex_amp),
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

/// Writes a square of tiles, each built on its own and placed side by side, so a picture of it
/// shows any seam: e (.f32), water, rock, ground, veg, vden, trees, form (.u8), meta.json, and rivers.json (the river lines
/// near the square, as [x, y, width m] points in km from its corner).
pub fn write_tiles(
    g: &super::global::Global,
    net: &super::rivers::Network,
    ti0: usize,
    tj0: usize,
    count: usize,
    sd: f64,
    dir: &Path,
) -> std::io::Result<()> {
    use super::tile::{CELLS, tile};
    fs::create_dir_all(dir)?;
    let m = count * CELLS;
    let (mut e, mut water, mut rock) = (vec![0f32; m * m], vec![0u8; m * m], vec![0u8; m * m]);
    let (mut ground, mut veg, mut vden) = (vec![0u8; m * m], vec![0u8; m * m], vec![0u8; m * m]);
    let (mut trees, mut form) = (vec![0u8; m * m], vec![0u8; m * m]);
    for tj in 0..count {
        for ti in 0..count {
            let t = tile(g, net, ti0 + ti, tj0 + tj, sd);
            for b in 0..CELLS {
                for a in 0..CELLS {
                    let k = (tj * CELLS + b) * m + ti * CELLS + a;
                    e[k] = t.e[b * CELLS + a];
                    water[k] = t.water[b * CELLS + a];
                    rock[k] = t.rock[b * CELLS + a];
                    ground[k] = t.ground[b * CELLS + a];
                    veg[k] = t.veg[b * CELLS + a];
                    vden[k] = t.vden[b * CELLS + a];
                    trees[k] = t.trees[b * CELLS + a];
                    form[k] = t.form[b * CELLS + a];
                }
            }
        }
    }
    write_f32(&dir.join("e.f32"), &e)?;
    fs::write(dir.join("water.u8"), &water)?;
    fs::write(dir.join("rock.u8"), &rock)?;
    fs::write(dir.join("ground.u8"), &ground)?;
    fs::write(dir.join("veg.u8"), &veg)?;
    fs::write(dir.join("vden.u8"), &vden)?;
    fs::write(dir.join("trees.u8"), &trees)?;
    fs::write(dir.join("form.u8"), &form)?;
    let mut seen = std::collections::BTreeSet::new();
    for tj in tj0..tj0 + count {
        for ti in ti0..ti0 + count {
            seen.extend(net.near(ti, tj).iter().copied());
        }
    }
    let lines: Vec<String> = seen
        .iter()
        .map(|&ri| {
            let pts: Vec<String> = net.reaches[ri as usize]
                .pts
                .iter()
                .map(|p| {
                    format!(
                        "[{:.4},{:.4},{:.1},{}]",
                        p.x - ti0 as f64,
                        p.y - tj0 as f64,
                        p.w,
                        u8::from(p.intermittent())
                    )
                })
                .collect();
            format!("[{}]", pts.join(","))
        })
        .collect();
    fs::write(
        dir.join("rivers.json"),
        format!("[{}]\n", lines.join(",\n")),
    )?;
    fs::write(
        dir.join("meta.json"),
        format!("{{\"n\":{m},\"cell\":20,\"x0\":{ti0},\"y0\":{tj0}}}\n"),
    )
}
