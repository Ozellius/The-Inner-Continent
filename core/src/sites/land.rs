//! The finished land a finder reads: the 20 m bake (heights, water, dunes, falls, streams) and,
//! rebuilt band by band as the map does, each cell's ground (rock, scree) and the cliffs of caps.

use crate::worldgen::cache::Terrain;
use crate::worldgen::detail::{Area, Baked};
use crate::worldgen::falls;
use crate::worldgen::rivers::RPoint;
use crate::worldgen::tile::{CELL_KM, SEA};

/// The least slope of a face: the ground is rebuilt only where some cell is this steep, so no
/// cliff rule may ask for less (checked by `sites::index`).
pub const MIN_FACE_SLOPE: f64 = 0.55;

pub struct Land {
    /// Cells per side.
    pub side: usize,
    /// Final height, km (water surface on water).
    pub e: Vec<f32>,
    /// Water code of each cell (`tile::DRY` to `tile::POND`).
    pub water: Vec<u8>,
    /// Dune height, m.
    pub dune: Vec<f32>,
    /// 1 bare rock, 2 scree, 3 ice, 0 any other ground.
    pub ground: Vec<u8>,
    /// A cap's cliff: the height of its top edge, km; 0 elsewhere.
    pub cap: Vec<f32>,
    /// High mountains (the drawing's `alp` over 64): per 100 m block, row by row.
    pub high: Vec<bool>,
    /// The main biome of each world sheet cell, and the sheet's size and km per cell.
    pub biome: Vec<String>,
    pub sheet_n: usize,
    pub sheet_km: f64,
    pub falls: Vec<crate::worldgen::falls::Fall>,
    /// Every water line: the trunk rivers, then the streams of the 20 m pass.
    pub lines: Vec<Vec<RPoint>>,
    /// Dolines of the bake: [x, y, radius km, 0 dry, 1 a stream sinks in it, 2 the swallow hole
    /// of a blind valley].
    pub dolines: Vec<[f64; 4]>,
    /// Resurgences the map shows: [x, y, a point a little downstream, width m], km.
    pub springs: Vec<[f64; 5]>,
}

impl Land {
    pub fn k(&self, cx: usize, cy: usize) -> usize {
        cy * self.side + cx
    }
    /// Centre of a cell, km.
    pub fn pos(&self, k: usize) -> (f64, f64) {
        (
            ((k % self.side) as f64 + 0.5) * CELL_KM,
            ((k / self.side) as f64 + 0.5) * CELL_KM,
        )
    }
    pub fn sea(&self, k: usize) -> bool {
        self.water[k] == SEA
    }
    /// The main biome at a point, km.
    pub fn biome_at(&self, x: f64, y: f64) -> &str {
        let n = self.sheet_n;
        let i = ((x / self.sheet_km) as usize).min(n - 1);
        let j = ((y / self.sheet_km) as usize).min(n - 1);
        &self.biome[j * n + i]
    }
    pub fn high_at(&self, k: usize) -> bool {
        let nb = self.side.div_ceil(5);
        let (cx, cy) = (k % self.side, k / self.side);
        self.high[(cy / 5) * nb + cx / 5]
    }
}

pub(crate) fn ground_index(id: &str) -> Result<u8, String> {
    #[derive(serde::Deserialize)]
    struct Row {
        id: String,
    }
    let rows: Vec<Row> =
        serde_json::from_str(include_str!("../../../data/game/world/ground_types.json"))
            .map_err(|e| format!("ground_types.json: {e}"))?;
    rows.iter()
        .position(|r| r.id == id)
        .map(|p| p as u8)
        .ok_or_else(|| format!("no ground {id} in ground_types.json"))
}

/// The ground (rock 1, scree 2, ice 3) and the caps' cliffs, rebuilt from the cover, or read
/// back from the bake folder, where the first rebuild keeps them (they come from generator
/// code only, which the bake's stamp covers).
fn ground_and_caps(
    t: &Terrain,
    bk: &Baked,
    dir: &std::path::Path,
) -> Result<(Vec<u8>, Vec<f32>), String> {
    use crate::worldgen::tile::window_with;
    let (g, net, lf, sd) = (&t.g, &t.net, &t.lf, t.sd);
    let side = net.nt * crate::worldgen::tile::CELLS;
    let (gp, cp) = (dir.join("sites_ground.u8"), dir.join("sites_cap.f32"));
    if let (Ok(gr), Ok(cb)) = (std::fs::read(&gp), std::fs::read(&cp))
        && gr.len() == side * side
        && cb.len() == 4 * side * side
    {
        let cap = cb
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect();
        return Ok((gr, cap));
    }
    let (rock, scree, ice) = (
        ground_index("rock")?,
        ground_index("scree")?,
        ground_index("ice")?,
    );
    let wnet = net.with_routed(&bk.streams);
    // the cover is rebuilt only on the 1 km tiles that can hold a face: a cell steeper than the
    // least face slope (a cap's cliff); elsewhere no cell can be one
    let tc = crate::worldgen::tile::CELLS;
    let nt = net.nt;
    let tiles: Vec<usize> = (0..nt * nt).collect();
    let steep: Vec<bool> = super::par::par_map(&tiles, |&ti| {
        let (x0, y0) = ((ti % nt) * tc, (ti / nt) * tc);
        (y0.max(1)..(y0 + tc).min(side - 1)).any(|y| {
            (x0.max(1)..(x0 + tc).min(side - 1)).any(|x| {
                let e = |a: usize, b: usize| f64::from(bk.e[b * side + a]);
                let gx = (e(x + 1, y) - e(x - 1, y)) / (2.0 * CELL_KM);
                let gy = (e(x, y + 1) - e(x, y - 1)) / (2.0 * CELL_KM);
                gx.hypot(gy) >= MIN_FACE_SLOPE
            })
        })
    });
    let picked: Vec<usize> = tiles.into_iter().filter(|&ti| steep[ti]).collect();
    if std::env::var("SITES_TIME").is_ok_and(|v| v == "1") {
        eprintln!(
            "  index / cover rebuilt on {} of {} tiles",
            picked.len(),
            nt * nt
        );
    }
    let parts = super::par::par_map(&picked, |&ti| {
        let (x0, y0) = ((ti % nt) * tc, (ti / nt) * tc);
        // a margin: the cover reads the heights 4 cells around its window
        let (sx0, sy0) = (x0.saturating_sub(5), y0.saturating_sub(5));
        let (sx1, sy1) = ((x0 + tc + 5).min(side), (y0 + tc + 5).min(side));
        let sh = bk.sheet(
            g,
            net,
            lf,
            sd,
            Area {
                cx0: sx0,
                cy0: sy0,
                nx: sx1 - sx0,
                ny: sy1 - sy0,
            },
        );
        let c = window_with(g, net, &wnet, lf, x0, y0, tc, tc, sd, |cx, cy| {
            sh.at(cx, cy).expect("inside the margin").clone()
        });
        let gr: Vec<u8> = c
            .ground
            .iter()
            .map(|&v| {
                if v == rock {
                    1
                } else if v == scree {
                    2
                } else if v == ice {
                    3
                } else {
                    0
                }
            })
            .collect();
        let cap: Vec<f32> = c
            .cliff
            .iter()
            .zip(&c.cap)
            .map(|(&cl, &cp)| if cl != 0 { cp.max(1e-6) } else { 0.0 })
            .collect();
        (gr, cap)
    });
    let mut ground = vec![0u8; side * side];
    let mut cap = vec![0f32; side * side];
    for (&ti, (gr, cp)) in picked.iter().zip(parts) {
        let (x0, y0) = ((ti % nt) * tc, (ti / nt) * tc);
        for b in 0..tc {
            for a in 0..tc {
                ground[(y0 + b) * side + x0 + a] = gr[b * tc + a];
                cap[(y0 + b) * side + x0 + a] = cp[b * tc + a];
            }
        }
    }
    std::fs::write(&gp, &ground).map_err(|e| e.to_string())?;
    let cb: Vec<u8> = cap.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(&cp, cb).map_err(|e| e.to_string())?;
    Ok((ground, cap))
}

/// Reads the bake in `dir` and rebuilds the ground of the whole world.
pub fn load(t: &Terrain, code: &str, dir: &std::path::Path) -> Result<Land, String> {
    use crate::worldgen::{biomes, js::smoothc, world};
    let (g, net, lf) = (&t.g, &t.net, &t.lf);
    let bk = Baked::read(dir, code).map_err(|e| e.to_string())?;
    let side = net.nt * crate::worldgen::tile::CELLS;
    if bk.cx0 != 0 || bk.cy0 != 0 || bk.nx != side || bk.ny != side {
        return Err(format!(
            "{} is not a bake of the whole world",
            dir.display()
        ));
    }
    let (ground, cap) = ground_and_caps(t, &bk, dir)?;
    // high mountains per 100 m block, as the drawing (rugged strength, or 1 near ice)
    let nb = side.div_ceil(5);
    let rows: Vec<usize> = (0..nb).collect();
    let high: Vec<bool> = super::par::par_map(&rows, |&j| {
        (0..nb)
            .map(|i| {
                let (x, y) = ((i as f64 + 0.5) * 0.1, (j as f64 + 0.5) * 0.1);
                let near_ice = smoothc(1.5, 0.5, lf.cold.ice_dist(g, x, y));
                (lf.rugged.strength(g, x, y).max(near_ice) * 255.0).round() > 64.0
            })
            .collect::<Vec<bool>>()
    })
    .into_iter()
    .flatten()
    .collect();
    // the main biome of each world sheet cell
    let w = world::generate(&t.settings, &biomes::load_default()?);
    let nc = w.cand.len();
    let biome = (0..w.n * w.n)
        .map(|k| {
            let ws = &w.w[k * nc..(k + 1) * nc];
            let best = (0..nc)
                .max_by(|&a, &b| ws[a].total_cmp(&ws[b]).then(b.cmp(&a)))
                .unwrap_or(0);
            if w.sea[k] == 1 || nc == 0 {
                "sea".to_string()
            } else {
                w.cand[best].clone()
            }
        })
        .collect();
    // the falls as the map draws them (`mapdraw/cells.rs`): the bake's ledges, then the falls over
    // cliffs already there, each checked against its stream. A fall whose stream runs only part
    // of the year is a dry fall, one without a stream is none
    let streams = || bk.streams.iter().map(|v| v.as_slice());
    let falls = falls::settle(falls::merge(bk.falls, falls::find(streams())), streams());
    let mut lines: Vec<Vec<RPoint>> = net
        .reaches
        .iter()
        .zip(&net.trunk)
        .filter(|(_, tr)| **tr)
        .map(|(r, _)| r.pts.clone())
        .collect();
    lines.extend(bk.streams.iter().cloned());
    Ok(Land {
        side,
        e: bk.e,
        water: bk.water,
        dune: if bk.dune.len() == side * side {
            bk.dune
        } else {
            vec![0.0; side * side]
        },
        ground,
        cap,
        high,
        biome,
        sheet_n: w.n,
        sheet_km: w.kmpp,
        falls,
        lines,
        dolines: bk.dolines,
        springs: bk.springs,
    })
}

#[cfg(test)]
impl Land {
    /// A small made-up land for the finders' tests: heights in km, all dry, temperate.
    pub fn test(side: usize, e: impl Fn(f64, f64) -> f64) -> Land {
        let mut h = Vec::with_capacity(side * side);
        for y in 0..side {
            for x in 0..side {
                h.push(e((x as f64 + 0.5) * CELL_KM, (y as f64 + 0.5) * CELL_KM) as f32);
            }
        }
        Land {
            side,
            e: h,
            water: vec![crate::worldgen::tile::DRY; side * side],
            dune: vec![0.0; side * side],
            ground: vec![0; side * side],
            cap: vec![0.0; side * side],
            high: vec![false; side.div_ceil(5).pow(2)],
            biome: vec!["temperate".to_string()],
            sheet_n: 1,
            sheet_km: 1000.0,
            falls: Vec::new(),
            lines: Vec::new(),
            dolines: Vec::new(),
            springs: Vec::new(),
        }
    }
}

/// The map's own cover rebuilt on demand, one 1 km tile at a time and kept: for the few spots
/// where a finder must know what the map draws there (slice 4: a forest camp stands among the
/// trees the map shows).
pub struct Probe<'a> {
    t: &'a Terrain,
    bk: Baked,
    wnet: crate::worldgen::rivers::Network,
    stands: std::cell::RefCell<std::collections::HashMap<usize, std::rc::Rc<[u8]>>>,
}

impl<'a> Probe<'a> {
    pub fn new(t: &'a Terrain, code: &str, dir: &std::path::Path) -> Result<Probe<'a>, String> {
        let bk = Baked::read(dir, code).map_err(|e| e.to_string())?;
        let wnet = t.net.with_routed(&bk.streams);
        Ok(Probe {
            t,
            bk,
            wnet,
            stands: Default::default(),
        })
    }

    /// The forest stand of each cell of 1 km tile `ti` (0 where no tree grows).
    fn tile(&self, ti: usize) -> std::rc::Rc<[u8]> {
        if let Some(v) = self.stands.borrow().get(&ti) {
            return std::rc::Rc::clone(v);
        }
        use crate::worldgen::tile::window_with;
        let (g, net, lf, sd) = (&self.t.g, &self.t.net, &self.t.lf, self.t.sd);
        let tc = crate::worldgen::tile::CELLS;
        let side = net.nt * tc;
        let (x0, y0) = ((ti % net.nt) * tc, (ti / net.nt) * tc);
        let (sx0, sy0) = (x0.saturating_sub(5), y0.saturating_sub(5));
        let (sx1, sy1) = ((x0 + tc + 5).min(side), (y0 + tc + 5).min(side));
        let sh = self.bk.sheet(
            g,
            net,
            lf,
            sd,
            Area {
                cx0: sx0,
                cy0: sy0,
                nx: sx1 - sx0,
                ny: sy1 - sy0,
            },
        );
        // strips of rows on all cores: windows agree across their edges, so it is the same tile
        const ROWS: usize = 5;
        let wnet = &self.wnet;
        let strips: Vec<usize> = (0..tc).step_by(ROWS).collect();
        let parts = super::par::par_map(&strips, |&b| {
            let rows = ROWS.min(tc - b);
            window_with(g, net, wnet, lf, x0, y0 + b, tc, rows, sd, |cx, cy| {
                sh.at(cx, cy).expect("inside the margin").clone()
            })
            .stand
        });
        let st: std::rc::Rc<[u8]> = parts.concat().into();
        self.stands.borrow_mut().insert(ti, std::rc::Rc::clone(&st));
        st
    }

    /// Share of the cells within `r` km of (x, y) where the map draws a forest.
    pub fn forest(&self, x: f64, y: f64, r: f64) -> f64 {
        let tc = crate::worldgen::tile::CELLS;
        let nt = self.t.net.nt;
        let side = nt * tc;
        let n = (r / CELL_KM).ceil() as i64;
        let (cx, cy) = ((x / CELL_KM) as i64, (y / CELL_KM) as i64);
        let (mut hit, mut all) = (0usize, 0usize);
        // (the tile in hand: looked up again only when the next cell is in another)
        let mut held: Option<(usize, std::rc::Rc<[u8]>)> = None;
        for j in cy - n..=cy + n {
            for i in cx - n..=cx + n {
                if i < 0 || j < 0 || i >= side as i64 || j >= side as i64 {
                    continue;
                }
                let (i, j) = (i as usize, j as usize);
                let ti = (j / tc) * nt + i / tc;
                if held.as_ref().is_none_or(|h| h.0 != ti) {
                    held = Some((ti, self.tile(ti)));
                }
                let st = &held.as_ref().expect("just set").1;
                all += 1;
                if st[(j % tc) * tc + i % tc] > 0 {
                    hit += 1;
                }
            }
        }
        hit as f64 / all.max(1) as f64
    }
}
