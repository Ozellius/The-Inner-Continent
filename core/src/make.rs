//! Making a world for the sandbox's Map generation tab (M2): the world sheet preview, then the
//! bake, the land index and the overview, with what each step made reported as it goes.
//! Outside the generator's folder (the terrain stamp): it only calls the generator and reads
//! its results.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::worldgen::{biomes, global::Global, world};

/// A colour from `#RRGGBB`.
fn hex(s: &str) -> [f64; 3] {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0x808080);
    [
        f64::from((v >> 16) & 255),
        f64::from((v >> 8) & 255),
        f64::from(v & 255),
    ]
}

/// Light from the north-west on a height grid (km, `step` km between cells), as the overview.
fn shade(e: &[f32], n: usize, k: usize, step: f64) -> f64 {
    let (i, j) = (k % n, k / n);
    let at = |i: usize, j: usize| f64::from(e[j * n + i]).max(0.0);
    let gx = (at((i + 1).min(n - 1), j) - at(i.saturating_sub(1), j))
        / (step * ((i + 1).min(n - 1) - i.saturating_sub(1)).max(1) as f64);
    let gy = (at(i, (j + 1).min(n - 1)) - at(i, j.saturating_sub(1)))
        / (step * ((j + 1).min(n - 1) - j.saturating_sub(1)).max(1) as f64);
    ((0.5 * gx + 0.5 * gy + std::f64::consts::FRAC_1_SQRT_2)
        / (gx * gx + gy * gy + 1.0).sqrt()
        / std::f64::consts::FRAC_1_SQRT_2)
        .clamp(0.3, 1.35)
}

/// The world sheet as a small picture: the biomes blended by weight (the Atlas's Blend view),
/// light from the north-west, sea, lakes and rivers. Each cell is `scale` pixels.
pub fn sheet_picture(w: &world::World, table: &[biomes::Biome], scale: usize) -> (Vec<u8>, usize) {
    let n = w.n;
    let cols: Vec<[f64; 3]> = w
        .cand
        .iter()
        .map(|id| {
            table
                .iter()
                .find(|b| &b.id == id)
                .map_or([128.0; 3], |b| hex(&b.map_colour))
        })
        .collect();
    let nc = cols.len();
    let px = n * scale;
    let mut rgb = vec![0u8; px * px * 3];
    for k in 0..n * n {
        let c = if w.sea[k] != 0 {
            [90.0, 140.0, 190.0]
        } else if w.lake[k] != 0 {
            [120.0, 190.0, 230.0]
        } else if f64::from(w.acc[k]) > w.acc_t * 4.0 {
            [70.0, 130.0, 205.0]
        } else {
            let mut c = [0.0; 3];
            for (ci, col) in cols.iter().enumerate() {
                let wt = f64::from(w.w[k * nc + ci]);
                for x in 0..3 {
                    c[x] += wt * col[x];
                }
            }
            let s = shade(&w.e, n, k, w.kmpp);
            c.map(|v| v * s)
        };
        let (i, j) = (k % n, k / n);
        for b in 0..scale {
            for a in 0..scale {
                let p = ((j * scale + b) * px + i * scale + a) * 3;
                for x in 0..3 {
                    rgb[p + x] = c[x].round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
    (rgb, px)
}

/// The 100 m pass as a shaded topo (tints, light from the north-west, sea, lakes, big rivers):
/// tools/sandbox/build.py's overview, one pixel per 100 m cell.
pub fn overview(g: &Global) -> (Vec<u8>, usize) {
    const RAMP: [(f64, [f64; 3]); 9] = [
        (0.0, [150.0, 190.0, 140.0]),
        (0.25, [205.0, 214.0, 160.0]),
        (0.5, [240.0, 226.0, 178.0]),
        (0.9, [232.0, 196.0, 138.0]),
        (1.4, [208.0, 150.0, 98.0]),
        (1.9, [176.0, 110.0, 72.0]),
        (2.4, [142.0, 84.0, 64.0]),
        (3.0, [170.0, 150.0, 145.0]),
        (3.6, [235.0, 235.0, 238.0]),
    ];
    let n = g.n;
    let tint = |e: f64| {
        let e = e.clamp(RAMP[0].0, RAMP[8].0);
        let i = RAMP.iter().rposition(|r| r.0 <= e).unwrap_or(0).min(7);
        let (a, b) = (RAMP[i], RAMP[i + 1]);
        let t = (e - a.0) / (b.0 - a.0);
        [0, 1, 2].map(|c| a.1[c] + (b.1[c] - a.1[c]) * t)
    };
    let step = g.m / 1000.0;
    let mut rgb = vec![0u8; n * n * 3];
    for k in 0..n * n {
        let c = if g.sea[k] != 0 {
            [90.0, 140.0, 190.0]
        } else if g.lake[k] != 0 {
            [120.0, 190.0, 230.0]
        } else if g.area[k] >= 30.0 {
            [70.0, 130.0, 205.0]
        } else {
            let s = shade(&g.e, n, k, step);
            tint(f64::from(g.e[k])).map(|v| v * s)
        };
        for x in 0..3 {
            rgb[k * 3 + x] = c[x].round().clamp(0.0, 255.0) as u8;
        }
    }
    (rgb, n)
}

/// What the world sheet holds, in plain words.
pub fn sheet_facts(w: &world::World, table: &[biomes::Biome]) -> Vec<(String, String)> {
    let land: f64 = w.area.iter().sum::<f64>().max(1e-9);
    let mut shares: Vec<(String, f64)> = w
        .cand
        .iter()
        .zip(&w.area)
        .map(|(id, a)| {
            let name = table
                .iter()
                .find(|b| &b.id == id)
                .map_or(id.clone(), |b| b.name.clone());
            (name, a / land)
        })
        .filter(|s| s.1 >= 0.02)
        .collect();
    shares.sort_by(|a, b| b.1.total_cmp(&a.1));
    let sea = w.sea.iter().filter(|&&s| s != 0).count() as f64 / (w.n * w.n) as f64;
    let top = w.e.iter().fold(0f32, |m, &v| m.max(v));
    let mut f = vec![
        // G6: every province, the main one first
        (
            "Tectonics".into(),
            w.provinces
                .iter()
                .map(|s| s.name())
                .collect::<Vec<_>>()
                .join(", "),
        ),
        (
            "Highest ground".into(),
            format!("about {:.0} m", top * 1000.0),
        ),
        ("Sea".into(), format!("{:.0}% of the map", 100.0 * sea)),
        (
            "Volcanoes".into(),
            if w.edifices.is_empty() {
                "none".into()
            } else {
                format!("{} ({})", w.edifices.len(), w.volc.join(", "))
            },
        ),
    ];
    f.push((
        "Biomes".into(),
        shares
            .iter()
            .take(6)
            .map(|(n, s)| format!("{n} {:.0}%", 100.0 * s))
            .collect::<Vec<_>>()
            .join(", "),
    ));
    f
}

fn png(path: &Path, rgb: &[u8], px: usize) -> Result<(), String> {
    crate::mapdraw::write_png(path, px, px, rgb)
}

/// One step's report, as a JSON line on stdout (the shell reads them).
fn emit(v: Value) {
    use std::io::Write;
    let mut o = std::io::stdout().lock();
    let _ = writeln!(o, "{v}");
    let _ = o.flush();
}

fn facts(step: &str, f: &[(String, String)]) {
    emit(json!({"ev": "facts", "step": step, "facts": f}));
}

/// Where the sandbox keeps its worlds.
pub struct Dirs {
    pub sandbox: PathBuf,
    pub bakes: PathBuf,
    pub index: PathBuf,
}

/// Makes a world for the sandbox: preview, terrain, bake, land index, overview, then the
/// sandbox folder (`world.json`, `overview.png`, `index.json`, `make.json`). Reports each step
/// on stdout as JSON lines: {"ev": "step" | "facts" | "image" | "done", ...}.
pub fn make(code: &str, label: &str, d: &Dirs) -> Result<(), String> {
    let t0 = std::time::Instant::now();
    let settings = world::WorldSettings::parse(code)?;
    let table = biomes::load_default()?;
    let out = d.sandbox.join(code);
    let work = out.join("_make");
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let mut all: Vec<Value> = Vec::new();
    let mut keep = |step: &str, f: &[(String, String)]| {
        facts(step, f);
        all.push(json!({"step": step, "facts": f}));
    };

    emit(json!({"ev": "step", "step": "sheet", "label": "World sheet: relief, climate, biomes"}));
    let w = world::generate(&settings, &table);
    let scale = (300 / w.n).max(1);
    let (rgb, px) = sheet_picture(&w, &table, scale);
    let p = work.join("sheet.png");
    png(&p, &rgb, px)?;
    emit(json!({"ev": "image", "step": "sheet", "path": p}));
    keep("sheet", &sheet_facts(&w, &table));
    drop(w);

    emit(json!({"ev": "step", "step": "terrain", "label": "100 m terrain, rivers, landforms"}));
    let t = std::time::Instant::now();
    let terrain = crate::worldgen::cache::terrain(code)?;
    let (g, net) = (&terrain.g, &terrain.net);
    let (rgb, px) = overview(g);
    let ov = work.join("overview.png");
    png(&ov, &rgb, px)?;
    emit(json!({"ev": "image", "step": "terrain", "path": ov}));
    let cell_km2 = (g.m / 1000.0).powi(2);
    let lake = g.lake.iter().filter(|&&v| v != 0).count() as f64 * cell_km2;
    let top = g.e.iter().fold(0f32, |m, &v| m.max(v));
    let river_km: f64 = net
        .reaches
        .iter()
        .map(|r| {
            r.pts
                .windows(2)
                .map(|q| (q[1].x - q[0].x).hypot(q[1].y - q[0].y))
                .sum::<f64>()
        })
        .sum();
    let trunks = net.trunk.iter().filter(|&&t| t).count();
    keep(
        "terrain",
        &[
            ("Highest point".into(), format!("{:.0} m", top * 1000.0)),
            ("Lakes".into(), format!("{lake:.1} km²")),
            (
                "Rivers".into(),
                format!("{river_km:.0} km of rivers ({trunks} wide reaches)"),
            ),
            ("Time".into(), format!("{:.0} s", t.elapsed().as_secs_f64())),
        ],
    );

    emit(json!({"ev": "step", "step": "detail", "label": "20 m detail pass (the bake)"}));
    let t = std::time::Instant::now();
    let side = net.nt * crate::worldgen::tile::CELLS;
    let s = crate::worldgen::detail::build_from(
        g,
        net,
        &terrain.lf,
        crate::worldgen::detail::Area {
            cx0: 0,
            cy0: 0,
            nx: side,
            ny: side,
        },
        terrain.sd,
        None,
    );
    let bake = d.bakes.join(code);
    let part = d.bakes.join(format!("{code}.part"));
    let _ = std::fs::remove_dir_all(&part);
    crate::worldgen::detail::Baked::write(&s, code, &part).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&bake);
    std::fs::rename(&part, &bake).map_err(|e| e.to_string())?;
    keep(
        "detail",
        &[
            ("Streams".into(), s.streams.len().to_string()),
            ("Waterfalls".into(), s.falls.len().to_string()),
            ("Springs".into(), s.springs.len().to_string()),
            ("Dolines".into(), s.dolines.len().to_string()),
            ("Time".into(), format!("{:.0} s", t.elapsed().as_secs_f64())),
        ],
    );
    drop(s);

    emit(json!({"ev": "step", "step": "index", "label": "Land index: places, records"}));
    let t = std::time::Instant::now();
    let ix = crate::sites::index(&terrain, code, &bake)?;
    let ixj = serde_json::to_string(&ix).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&d.index).map_err(|e| e.to_string())?;
    std::fs::write(d.index.join(format!("{code}.json")), &ixj).map_err(|e| e.to_string())?;
    let mut f: Vec<(String, String)> = ix
        .counts
        .iter()
        .filter(|(_, v)| **v > 0)
        .map(|(k, v)| (k.clone(), v.to_string()))
        .collect();
    for r in &ix.records {
        f.push((
            format!("Record: {}", r.what),
            format!("{} {}", r.value, r.unit),
        ));
    }
    f.push(("Time".into(), format!("{:.0} s", t.elapsed().as_secs_f64())));
    keep("index", &f);

    let km = g.n as f64 * g.m / 1000.0;
    std::fs::rename(&ov, out.join("overview.png")).map_err(|e| e.to_string())?;
    std::fs::write(out.join("index.json"), &ixj).map_err(|e| e.to_string())?;
    // the rain seasons and their reasons (from G8)
    if let Some(text) =
        crate::worldgen::seasons::layer(&world::generate(&settings, &table), &settings.fronts)
    {
        std::fs::write(out.join("seasons.json"), text).map_err(|e| e.to_string())?;
    }
    let sheet = out.join("sheet.png");
    let _ = std::fs::rename(work.join("sheet.png"), &sheet);
    let secs = t0.elapsed().as_secs_f64();
    std::fs::write(
        out.join("make.json"),
        json!({"code": code, "seconds": secs, "steps": all}).to_string(),
    )
    .map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&work);
    // last, so a world folder with world.json is always complete
    std::fs::write(
        out.join("world.json"),
        json!({"code": code, "label": label, "km": km, "made": true}).to_string(),
    )
    .map_err(|e| e.to_string())?;
    emit(json!({"ev": "done", "seconds": secs}));
    Ok(())
}
