//! The 20 m cells of a square of tiles, as the map drawing reads them (the files `worldgen
//! tiles` writes), made in memory on all cores. A copy of `worldgen::dump::write_tiles` kept
//! outside the generator's folder, so work on it does not change the terrain stamp (the bakes
//! stay valid); the same bytes, file for file.

use std::collections::BTreeMap;
use std::path::Path;

use crate::sites::par::par_map;

/// The files of a square, by name.
#[derive(Default)]
pub struct Files(pub BTreeMap<String, Vec<u8>>);

impl Files {
    fn put(&mut self, name: &str, v: impl AsRef<[u8]>) -> std::io::Result<()> {
        self.0.insert(name.to_string(), v.as_ref().to_vec());
        Ok(())
    }
    fn put_f32(&mut self, name: &str, v: &[f32]) -> std::io::Result<()> {
        let b: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
        self.0.insert(name.to_string(), b);
        Ok(())
    }
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.0.get(name).map(Vec::as_slice)
    }
    /// Writes them to a folder, as `worldgen tiles` does.
    pub fn write_dir(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        for (k, v) in &self.0 {
            std::fs::write(dir.join(k), v)?;
        }
        Ok(())
    }
}

/// Writes the cells of a square to a folder (see [`cells`]).
#[allow(clippy::too_many_arguments)]
pub fn write_tiles(
    g: &crate::worldgen::global::Global,
    net: &crate::worldgen::rivers::Network,
    lf: &crate::worldgen::landforms::Landforms,
    ti0: usize,
    tj0: usize,
    count: usize,
    sd: f64,
    dir: &Path,
    code: &str,
) -> std::io::Result<()> {
    cells(g, net, lf, ti0, tj0, count, sd, code)?.write_dir(dir)
}

/// Writes a square of tiles, each built on its own and placed side by side, so a picture of it
/// shows any seam: e (.f32), water, rock, ground, veg, vden, trees, form, alp (.u8), meta.json, and rivers.json (the river lines
/// near the square, as [x, y, width m] points in km from its corner), and landforms.json (the
/// landforms reaching into the square: wall crests to draw, tor stacks, boulders, in km from
/// its corner).
#[allow(clippy::too_many_arguments)]
pub fn cells(
    g: &crate::worldgen::global::Global,
    net: &crate::worldgen::rivers::Network,
    lf: &crate::worldgen::landforms::Landforms,
    ti0: usize,
    tj0: usize,
    count: usize,
    sd: f64,
    code: &str,
) -> std::io::Result<Files> {
    use crate::worldgen::tile::{CELLS, tile, window_with};
    let mut out = Files::default();
    let mut tk = super::Tick::new();
    let m = count * CELLS;
    // DETAIL=1: the detail pass (TRANSMISSION 256) on the square and a 3 km margin (a preview)
    // BAKE=<folder>: the square read from the world baked there (`worldgen bake`)
    let baked = match std::env::var("BAKE") {
        Ok(b) => Some(crate::worldgen::detail::Baked::read(Path::new(&b), code)?),
        Err(_) => None,
    };
    let sheet = if let Some(bk) = &baked {
        let t = std::time::Instant::now();
        // a margin on each side: the cover reads up to 4 cells around each cell (slope and
        // its neighbours)
        const MARGIN: usize = 4;
        let world = net.nt * CELLS;
        let (x0, y0) = (
            (ti0 * CELLS).saturating_sub(MARGIN),
            (tj0 * CELLS).saturating_sub(MARGIN),
        );
        let (x1, y1) = (
            ((ti0 + count) * CELLS + MARGIN).min(world),
            ((tj0 + count) * CELLS + MARGIN).min(world),
        );
        let s = bk.sheet(
            g,
            net,
            lf,
            sd,
            crate::worldgen::detail::Area {
                cx0: x0,
                cy0: y0,
                nx: x1 - x0,
                ny: y1 - y0,
            },
        );
        eprintln!("baked square read in {:.1} s", t.elapsed().as_secs_f64());
        Some(s)
    } else {
        std::env::var("DETAIL").is_ok_and(|v| v == "1").then(|| {
            let halo = 150;
            let world = net.nt * CELLS;
            let (x0, y0) = (
                (ti0 * CELLS).saturating_sub(halo),
                (tj0 * CELLS).saturating_sub(halo),
            );
            let x1 = ((ti0 + count) * CELLS + halo).min(world);
            let y1 = ((tj0 + count) * CELLS + halo).min(world);
            let t = std::time::Instant::now();
            let s = crate::worldgen::detail::build(
                g,
                net,
                lf,
                crate::worldgen::detail::Area {
                    cx0: x0,
                    cy0: y0,
                    nx: x1 - x0,
                    ny: y1 - y0,
                },
                sd,
            );
            eprintln!(
                "detail sheet {}x{} cells in {:.1} s, {} streams",
                s.nx,
                s.ny,
                t.elapsed().as_secs_f64(),
                s.streams.len()
            );
            s
        })
    };
    tk.at("sheet");
    // with a detail sheet the cover follows the water finally drawn (trunks and routed streams)
    let wnet = sheet.as_ref().map(|s| net.with_routed(&s.streams));
    let ice_at = |cx: usize, cy: usize| match &sheet {
        Some(s) => s.at(cx, cy).map_or(0, |c| c.ice),
        None => crate::worldgen::tile::cell_full(g, net, lf, cx, cy, sd).ice,
    };
    let (mut e, mut water, mut rock) = (vec![0f32; m * m], vec![0u8; m * m], vec![0u8; m * m]);
    let (mut ground, mut veg, mut vden) = (vec![0u8; m * m], vec![0u8; m * m], vec![0u8; m * m]);
    let (mut trees, mut form) = (vec![0u8; m * m], vec![0u8; m * m]);
    let mut stand = vec![0u8; m * m];
    let mut rub = vec![0u8; m * m];
    let mut shrub = vec![0u8; m * m];
    let (mut dune, mut slip) = (vec![0u8; m * m], vec![0u8; m * m]);
    let mut cliff = vec![0u8; m * m];
    let mut coast = vec![0u8; m * m];
    let mut wet = vec![0u8; m * m];
    let mut cap = vec![0f32; m * m];
    // high mountains, for the drawing (Atlas `hiMtn`: alpine ground or glaciers near): the
    // rugged strength, or 1 near ice
    let rows: Vec<usize> = (0..m).collect();
    let alp: Vec<u8> = par_map(&rows, |&j| {
        (0..m)
            .map(|i| {
                let (x, y) = (
                    (ti0 * CELLS + i) as f64 * 0.02 + 0.01,
                    (tj0 * CELLS + j) as f64 * 0.02 + 0.01,
                );
                let near_ice = crate::worldgen::js::smoothc(1.5, 0.5, lf.cold.ice_dist(g, x, y));
                (lf.rugged.strength(g, x, y).max(near_ice) * 255.0).round() as u8
            })
            .collect::<Vec<u8>>()
    })
    .concat();
    tk.at("alp");
    let tl: Vec<(usize, usize)> = (0..count)
        .flat_map(|tj| (0..count).map(move |ti| (ti, tj)))
        .collect();
    let built = par_map(&tl, |&(ti, tj)| match &sheet {
        Some(sh) => window_with(
            g,
            net,
            wnet.as_ref().unwrap_or(net),
            lf,
            (ti0 + ti) * CELLS,
            (tj0 + tj) * CELLS,
            CELLS,
            CELLS,
            sd,
            // at the world's edge the margin is cut: the nearest cell of the sheet
            |cx, cy| {
                let cx = cx.clamp(sh.cx0, sh.cx0 + sh.nx - 1);
                let cy = cy.clamp(sh.cy0, sh.cy0 + sh.ny - 1);
                sh.at(cx, cy).expect("inside the sheet").clone()
            },
        ),
        None => tile(g, net, lf, ti0 + ti, tj0 + tj, sd),
    });
    for (&(ti, tj), t) in tl.iter().zip(built) {
        {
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
                    stand[k] = t.stand[b * CELLS + a];
                    rub[k] = t.rub[b * CELLS + a];
                    shrub[k] = t.shrub[b * CELLS + a];
                    dune[k] = t.dune[b * CELLS + a];
                    slip[k] = t.slip[b * CELLS + a];
                    cliff[k] = t.cliff[b * CELLS + a];
                    coast[k] = t.coast[b * CELLS + a];
                    wet[k] = t.wet[b * CELLS + a];
                    cap[k] = t.cap[b * CELLS + a];
                }
            }
        }
    }
    tk.at("tiles");
    // schist and gneiss among the crystalline rock, for the drawing (E5 review): 4
    for j in 0..m {
        for i in 0..m {
            let k = j * m + i;
            if rock[k] == crate::worldgen::v2::CRYSTALLINE {
                let (x, y) = (
                    (ti0 * CELLS + i) as f64 * 0.02 + 0.01,
                    (tj0 * CELLS + j) as f64 * 0.02 + 0.01,
                );
                if crate::worldgen::geology::schist(g, x, y, sd) {
                    rock[k] = 4;
                }
            }
        }
    }
    out.put_f32("e.f32", &e)?;
    out.put("water.u8", &water)?;
    out.put("rock.u8", &rock)?;
    out.put("ground.u8", &ground)?;
    out.put("veg.u8", &veg)?;
    out.put("vden.u8", &vden)?;
    out.put("trees.u8", &trees)?;
    out.put("form.u8", &form)?;
    out.put("stand.u8", &stand)?;
    out.put("rub.u8", &rub)?;
    out.put("shrub.u8", &shrub)?;
    // mean yearly temperature at each cell's height (flat ground), for the colours of the
    // seasons: (°C + 30) × 4
    tk.at("schist, first files");
    let temp: Vec<u8> = (0..m * m)
        .map(|k| {
            let x = ((ti0 * CELLS + k % m) as f64 + 0.5) * crate::worldgen::tile::CELL_KM;
            let y = ((tj0 * CELLS + k / m) as f64 + 0.5) * crate::worldgen::tile::CELL_KM;
            let t = crate::worldgen::stands::warmth(g, x, y, f64::from(e[k]), 0.0);
            ((t + 30.0) * 4.0).round().clamp(0.0, 255.0) as u8
        })
        .collect();
    out.put("temp.u8", &temp)?;
    // 5 m contours (index 20 m) in low rainforest country (2c-4g, Atlas: relief under 160 m),
    // read on a 100 m grid
    tk.at("temp");
    // (one value per 100 m block, read at its middle cell)
    let nb = m.div_ceil(5);
    let brows: Vec<usize> = (0..nb).collect();
    let fb: Vec<u8> = par_map(&brows, |&bj| {
        (0..nb)
            .map(|bi| {
                let (i, j) = (bi * 5 + 2, bj * 5 + 2);
                let x = (ti0 * CELLS + i) as f64 * crate::worldgen::tile::CELL_KM;
                let y = (tj0 * CELLS + j) as f64 * crate::worldgen::tile::CELL_KM;
                // (and on the tundra's low steps, review D7)
                u8::from(
                    crate::worldgen::tropical::fine_contours(g, x, y, sd)
                        || crate::worldgen::cold::tundra(&lf.cold, g, x, y).1,
                )
            })
            .collect::<Vec<u8>>()
    })
    .concat();
    let fine: Vec<u8> = (0..m * m)
        .map(|k| fb[(k / m) / 5 * nb + (k % m) / 5])
        .collect();
    tk.at("fine");
    out.put("fine.u8", &fine)?;
    out.put("alp.u8", &alp)?;
    out.put("dune.u8", &dune)?;
    out.put("slip.u8", &slip)?;
    out.put("cliff.u8", &cliff)?;
    if coast.iter().any(|&v| v != 0) {
        out.put("coast.u8", &coast)?;
    }
    if wet.iter().any(|&v| v != 0) {
        out.put("wet.u8", &wet)?;
    }
    out.put_f32("cap.f32", &cap)?;
    // the tectonic strike, radians (karst pavement joints run along it, Atlas lapiaz)
    // (and schist's foliation follows it, E5 review)
    if ground.contains(&crate::worldgen::cover::G_LAP) || rock.contains(&4) {
        let gk = g.m / 1000.0;
        let strike: Vec<f32> = par_map(&rows, |&j| {
            (0..m)
                .map(|i| {
                    let (x, y) = (
                        (ti0 * CELLS + i) as f64 * 0.02 + 0.01,
                        (tj0 * CELLS + j) as f64 * 0.02 + 0.01,
                    );
                    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
                    let c = lin(&g.fab_c, g.n, fx, fy);
                    let s = lin(&g.fab_s, g.n, fx, fy);
                    (0.5 * s.atan2(c)) as f32
                })
                .collect::<Vec<f32>>()
        })
        .concat();
        out.put_f32("strike.f32", &strike)?;
    }
    // badlands (detail pass only): colour set, tilted-bed coordinate, rills (km from the corner)
    if let Some(sh) = &sheet {
        let bb: Vec<(Vec<u8>, Vec<f32>)> = par_map(&rows, |&j| {
            (0..m)
                .map(|i| match sh.at(ti0 * CELLS + i, tj0 * CELLS + j) {
                    Some(c) => (c.bad, c.badu),
                    None => (0, crate::worldgen::badlands::NO_BED),
                })
                .unzip()
        });
        let bad: Vec<u8> = bb.iter().flat_map(|r| r.0.iter().copied()).collect();
        let badu: Vec<f32> = bb.iter().flat_map(|r| r.1.iter().copied()).collect();
        out.put("bad.u8", &bad)?;
        out.put_f32("badu.f32", &badu)?;
        let (bx0, by0, bx1, by1) = (
            ti0 as f64 - 0.05,
            tj0 as f64 - 0.05,
            (ti0 + count) as f64 + 0.05,
            (tj0 + count) as f64 + 0.05,
        );
        let rl: Vec<String> = sh
            .rills
            .iter()
            .filter(|l| {
                l.iter()
                    .any(|p| p.0 > bx0 && p.1 > by0 && p.0 < bx1 && p.1 < by1)
            })
            .map(|l| {
                let pts: Vec<String> = l
                    .iter()
                    .map(|p| format!("[{:.4},{:.4}]", p.0 - ti0 as f64, p.1 - tj0 as f64))
                    .collect();
                format!("[{}]", pts.join(","))
            })
            .collect();
        out.put("rills.json", format!("[{}]", rl.join(",")))?;
        // dolines (2c-4c): x, y (km from the corner), radius km, swallow hole 1
        let dl: Vec<String> = sh
            .dolines
            .iter()
            .filter(|d| d[0] > bx0 && d[1] > by0 && d[0] < bx1 && d[1] < by1)
            .map(|d| {
                format!(
                    "[{:.4},{:.4},{:.4},{}]",
                    d[0] - ti0 as f64,
                    d[1] - tj0 as f64,
                    d[2],
                    d[3]
                )
            })
            .collect();
        out.put("dolines.json", format!("[{}]", dl.join(",")))?;
    }
    tk.at("fine, strike, badlands");
    write_landforms(g, net, lf, ti0, tj0, count, sd, &mut out)?;
    tk.at("landforms");
    let mut seen = std::collections::BTreeSet::new();
    for tj in tj0..tj0 + count {
        for ti in ti0..ti0 + count {
            seen.extend(net.near(ti, tj).iter().copied());
        }
    }
    // river lines, broken where they run under glacier ice (2c-4a)
    let mut lines: Vec<String> = Vec::new();
    // with the detail pass only the trunks are drawn from the 100 m network
    if sheet.is_some() {
        seen.retain(|&ri| net.trunk[ri as usize]);
    }
    for &ri in &seen {
        let mut run: Vec<String> = Vec::new();
        let va = lf.valleys.at.get(ri as usize);
        // islands on this reach: the river is drawn as two arms around each (C11)
        let isl: Vec<(&crate::worldgen::valleys::Island, usize, usize, bool)> = lf
            .valleys
            .islands
            .iter()
            .flat_map(|s| {
                s.spans
                    .iter()
                    .enumerate()
                    .filter(|(_, sp)| sp.0 == ri as usize)
                    .map(move |(k, sp)| (s, sp.1, sp.2, k == 0))
            })
            .collect();
        for (i, p) in net.reaches[ri as usize].pts.iter().enumerate() {
            if let Some(&(s, a, _, first)) = isl.iter().find(|t| i >= t.1 && i <= t.2) {
                if run.len() > 1 {
                    lines.push(format!("[{}]", run.join(",")));
                }
                run.clear();
                if first && i == a {
                    let k = s.pts.len();
                    let bm = s.pts.iter().fold(1e-9f64, |m, q| m.max(q[3]));
                    for side in [1.0, -1.0] {
                        let arm: Vec<String> = (0..k)
                            .map(|j| {
                                let (a, b) =
                                    (s.pts[j.saturating_sub(2)], s.pts[(j + 2).min(k - 1)]);
                                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                                let l = dx.hypot(dy).max(1e-9);
                                let (nx, ny) = (-dy / l, dx / l);
                                let q = s.pts[j];
                                // (the arms part from one channel and meet again)
                                let off = side * (q[3] + q[4] / 2.0) * (q[3] / bm).sqrt();
                                format!(
                                    "[{:.4},{:.4},{:.1},0]",
                                    q[0] + nx * off - ti0 as f64,
                                    q[1] + ny * off - tj0 as f64,
                                    1000.0 * q[4]
                                )
                            })
                            .collect();
                        lines.push(format!("[{}]", arm.join(",")));
                    }
                }
                continue;
            }
            // on a braided bed the main thread is drawn narrower: the water is shared with
            // the other threads (C10, Proposed)
            let bk = va
                .and_then(|a| a.get(i))
                .filter(|o| o.style == crate::worldgen::valleys::BRAIDED)
                .map_or(0.0, |o| f64::from(o.k));
            let (cx, cy) = (
                (p.x.max(0.0) / crate::worldgen::tile::CELL_KM) as usize,
                (p.y.max(0.0) / crate::worldgen::tile::CELL_KM) as usize,
            );
            // (a side stream stops at an island's shore, C11)
            if ice_at(cx, cy) > 0 || lf.valleys.on_island(p.x, p.y) {
                if run.len() > 1 {
                    lines.push(format!("[{}]", run.join(",")));
                }
                run.clear();
                continue;
            }
            run.push(format!(
                "[{:.4},{:.4},{:.1},{}]",
                p.x - ti0 as f64,
                p.y - tj0 as f64,
                p.w * (1.0 - 0.5 * bk),
                u8::from(p.intermittent())
            ));
        }
        if run.len() > 1 {
            lines.push(format!("[{}]", run.join(",")));
        }
    }
    // the streams routed by the detail pass
    if let Some(sh) = &sheet {
        let (bx0, by0, bx1, by1) = (
            ti0 as f64 - 0.05,
            tj0 as f64 - 0.05,
            (ti0 + count) as f64 + 0.05,
            (tj0 + count) as f64 + 0.05,
        );
        for line in &sh.streams {
            if !line
                .iter()
                .any(|p| p.x > bx0 && p.y > by0 && p.x < bx1 && p.y < by1)
            {
                continue;
            }
            // (broken where it crosses a river island's land, C11)
            let mut pts: Vec<String> = Vec::new();
            for p in line {
                if lf.valleys.on_island(p.x, p.y) {
                    if pts.len() > 1 {
                        lines.push(format!("[{}]", pts.join(",")));
                    }
                    pts.clear();
                    continue;
                }
                pts.push(format!(
                    "[{:.4},{:.4},{:.1},{}]",
                    p.x - ti0 as f64,
                    p.y - tj0 as f64,
                    p.w,
                    u8::from(p.intermittent())
                ));
            }
            if pts.len() > 1 {
                lines.push(format!("[{}]", pts.join(",")));
            }
        }
    }
    // oxbow lakes (2c-3) are drawn as crescents of still water, like channels
    for o in &lf.valleys.oxbows {
        if o.x < ti0 as f64 - 0.3
            || o.y < tj0 as f64 - 0.3
            || o.x > (ti0 + count) as f64 + 0.3
            || o.y > (tj0 + count) as f64 + 0.3
        {
            continue;
        }
        // its cells are drawn as lake water (B5; every oxbow since 12 Dec); only one whose
        // cells were all lost (under a channel, past the tile) is drawn as a crescent line
        let joined = (0..=24).any(|a| {
            let (ox, oy) = o.point(a as f64 / 24.0);
            let (px, py) = (
                (ox - ti0 as f64) * CELLS as f64,
                (oy - tj0 as f64) * CELLS as f64,
            );
            px >= 0.0
                && py >= 0.0
                && (px as usize) < m
                && (py as usize) < m
                && water[py as usize * m + px as usize] == crate::worldgen::tile::POND
        });
        if joined {
            continue;
        }
        let pts: Vec<String> = (0..=24)
            .map(|a| {
                let u = a as f64 / 24.0;
                let (ox, oy) = o.point(u);
                // the crescent narrows a little to blunt, rounded ends (user, 7 Dec: not pointed)
                let w = 2000.0 * o.dw * (0.65 + 0.35 * (std::f64::consts::PI * u).sin());
                format!(
                    "[{:.4},{:.4},{:.1},0]",
                    ox - ti0 as f64,
                    oy - tj0 as f64,
                    w.max(4.0)
                )
            })
            .collect();
        lines.push(format!("[{}]", pts.join(",")));
    }
    // braid threads (2c-3) are drawn as streams too
    for th in &lf.valleys.threads {
        let near = th.pts.iter().any(|p| {
            p[0] > ti0 as f64 - 0.1
                && p[1] > tj0 as f64 - 0.1
                && p[0] < (ti0 + count) as f64 + 0.1
                && p[1] < (tj0 + count) as f64 + 0.1
        });
        if near {
            let pts: Vec<String> = th
                .pts
                .iter()
                .map(|p| {
                    format!(
                        "[{:.4},{:.4},{:.1},{}]",
                        p[0] - ti0 as f64,
                        p[1] - tj0 as f64,
                        th.w,
                        u8::from(th.dry)
                    )
                })
                .collect();
            lines.push(format!("[{}]", pts.join(",")));
        }
    }
    out.put("rivers.json", format!("[{}]\n", lines.join(",\n")))?;
    // waterfalls along the streams routed on the 20 m surface, off the ice (the trunks keep
    // the 100 m profile, which holds no ledge): [lip x, lip y, foot x, foot y (km from the
    // corner), height m, tiers, kind (0 free fall, 1 tiered, 2 cascade, 3 dry fall), channel
    // width m, labelled 1]
    let flines: Vec<&[crate::worldgen::rivers::RPoint]> = sheet
        .as_ref()
        .map(|sh| sh.streams.iter().map(|l| l.as_slice()).collect())
        .unwrap_or_default();
    // the ledges the detail pass built first, then the falls over cliffs already there
    let built = sheet
        .as_ref()
        .map(|sh| sh.falls.clone())
        .unwrap_or_default();
    let merged =
        crate::worldgen::falls::merge(built, crate::worldgen::falls::find(flines.iter().copied()));
    let fl: Vec<String> = crate::worldgen::falls::settle(merged, flines.iter().copied())
        .iter()
        .filter(|f| {
            let (x, y) = (f.lip.0 - ti0 as f64, f.lip.1 - tj0 as f64);
            x >= 0.0
                && y >= 0.0
                && x < count as f64
                && y < count as f64
                && ice_at(
                    (f.lip.0 / crate::worldgen::tile::CELL_KM) as usize,
                    (f.lip.1 / crate::worldgen::tile::CELL_KM) as usize,
                ) == 0
        })
        .map(|f| {
            use crate::worldgen::falls::Kind;
            format!(
                "[{:.4},{:.4},{:.4},{:.4},{:.0},{},{},{:.1},{}]",
                f.lip.0 - ti0 as f64,
                f.lip.1 - tj0 as f64,
                f.foot.0 - ti0 as f64,
                f.foot.1 - tj0 as f64,
                f.h,
                f.tiers,
                match f.kind {
                    Kind::Plunge => 0,
                    Kind::Tiered => 1,
                    Kind::Cascade => 2,
                    Kind::Dry => 3,
                },
                f.w,
                u8::from(f.label)
            )
        })
        .collect();
    if std::env::var("FALLS_DBG").is_ok() {
        eprintln!("falls {}", fl.len());
        for f in &fl {
            eprintln!("  {f}");
        }
    }
    out.put("falls.json", format!("[{}]\n", fl.join(",\n")))?;
    // resurgences: [x, y, a point a little downstream (km from the corner), width m]
    let sp: Vec<String> = sheet
        .as_ref()
        .map(|sh| sh.springs.clone())
        .unwrap_or_default()
        .iter()
        .filter(|r| {
            let (x, y) = (r[0] - ti0 as f64, r[1] - tj0 as f64);
            x >= 0.0 && y >= 0.0 && x < count as f64 && y < count as f64
        })
        .map(|r| {
            format!(
                "[{:.4},{:.4},{:.4},{:.4},{:.1}]",
                r[0] - ti0 as f64,
                r[1] - tj0 as f64,
                r[2] - ti0 as f64,
                r[3] - tj0 as f64,
                r[4]
            )
        })
        .collect();
    out.put("springs.json", format!("[{}]\n", sp.join(",\n")))?;
    tk.at("rivers, falls, springs");
    out.put(
        "meta.json",
        format!("{{\"n\":{m},\"cell\":20,\"x0\":{ti0},\"y0\":{tj0}}}\n"),
    )?;
    Ok(out)
}

/// landforms.json for a square of tiles: {"crests": [[kind, side, [[x, y], ...]], ...],
/// "stacks": [[x, y, r], ...], "items": [[kind, x, y], ...], "boulders": [[x, y, size m], ...]},
/// in km from the square's corner.
#[allow(clippy::too_many_arguments)]
fn write_landforms(
    g: &crate::worldgen::global::Global,
    net: &crate::worldgen::rivers::Network,
    lf: &crate::worldgen::landforms::Landforms,
    ti0: usize,
    tj0: usize,
    count: usize,
    sd: f64,
    out: &mut Files,
) -> std::io::Result<()> {
    use crate::worldgen::landforms::{TOR, crests};
    let (ox, oy) = (ti0 as f64, tj0 as f64);
    let bbox = [ox, oy, ox + count as f64, oy + count as f64];
    let inside = |x: f64, y: f64| {
        x >= bbox[0] - 0.3 && y >= bbox[1] - 0.3 && x <= bbox[2] + 0.3 && y <= bbox[3] + 0.3
    };
    let cr: Vec<String> = crests(lf, g, net, sd, bbox)
        .iter()
        .map(|(k, side, pts)| {
            let p: Vec<String> = pts
                .iter()
                .map(|q| format!("[{:.4},{:.4}]", q[0] - ox, q[1] - oy))
                .collect();
            format!("[{k},{side},[{}]]", p.join(","))
        })
        .collect();
    let mut stacks = Vec::new();
    let mut items = Vec::new();
    for it in &lf.items {
        if !inside(it.x, it.y) && !matches!(it.kind, 0 | 1) {
            continue;
        }
        items.push(format!("[{},{:.4},{:.4}]", it.kind, it.x - ox, it.y - oy));
        if it.kind == TOR {
            for kb in &it.knobs {
                stacks.push(format!(
                    "[{:.4},{:.4},{:.4}]",
                    kb[0] - ox,
                    kb[1] - oy,
                    kb[2]
                ));
            }
        }
    }
    let bl: Vec<String> = lf
        .boulders
        .iter()
        .filter(|b| inside(b[0], b[1]))
        .map(|b| format!("[{:.4},{:.4},{:.1}]", b[0] - ox, b[1] - oy, b[2]))
        .collect();
    out.put(
        "landforms.json",
        format!(
            "{{\"crests\":[{}],\"stacks\":[{}],\"items\":[{}],\"boulders\":[{}]}}",
            cr.join(","),
            stacks.join(","),
            items.join(","),
            bl.join(",")
        ),
    )
}

/// `worldgen::cover::lin` (private there): a grid read between its nodes.
fn lin(v: &[f32], n: usize, fx: f64, fy: f64) -> f64 {
    let fx = fx.clamp(0.0, n as f64 - 1.0);
    let fy = fy.clamp(0.0, n as f64 - 1.0);
    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
    let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
    let a = f64::from(v[y0 * n + x0]) * (1.0 - tx) + f64::from(v[y0 * n + x1]) * tx;
    let b = f64::from(v[y1 * n + x0]) * (1.0 - tx) + f64::from(v[y1 * n + x1]) * tx;
    a * (1.0 - ty) + b * ty
}
