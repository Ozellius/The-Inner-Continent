//! What the drawing reads: the 20 m cells of a square of tiles (`worldgen tiles-batch`, one
//! file per layer) and the places of the land index that change the ground or draw over it
//! (geothermal fields, beaver ponds, special places), prepared as tools/parity/tiles.mjs does
//! (lines 101 to 205).

use super::js;
use serde_json::Value;
use std::path::Path;

/// One point of a water line: x, y (km from the square's corner), width m, dry 1.
pub type RPoint = [f64; 4];

/// Adds the second outlet of a lake to the streams. Where it comes to a bed that goes its way, it
/// runs in it: one stream there, with water all year.
fn outlet(rivers: &mut Vec<Vec<RPoint>>, new: &[RPoint]) {
    const SAME_KM: f64 = 0.04;
    // the nearest point of a line: how far, where, and the way the line goes there
    let near = |l: &[RPoint], p: &RPoint| -> Option<(f64, RPoint, [f64; 2])> {
        let on = l.windows(2).map(|s| {
            let (dx, dy) = (s[1][0] - s[0][0], s[1][1] - s[0][1]);
            let l2 = (dx * dx + dy * dy).max(1e-12);
            let t = (((p[0] - s[0][0]) * dx + (p[1] - s[0][1]) * dy) / l2).clamp(0.0, 1.0);
            let q = [s[0][0] + dx * t, s[0][1] + dy * t, p[2], 0.0];
            let long = l2.sqrt();
            (
                js::hypot(q[0] - p[0], q[1] - p[1]),
                q,
                [dx / long, dy / long],
            )
        });
        on.min_by(|a, b| a.0.total_cmp(&b.0))
    };
    let along = |l: &[RPoint], i: usize| {
        let (a, b) = (l[i.saturating_sub(2)], l[(i + 2).min(l.len() - 1)]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let long = js::hypot(dx, dy).max(1e-9);
        [dx / long, dy / long]
    };
    let same = |a: [f64; 2], b: [f64; 2]| a[0] * b[0] + a[1] * b[1] > 0.5;
    if new.len() < 2 {
        return;
    }
    let shared: Vec<Option<RPoint>> = (0..new.len())
        .map(|i| {
            let all = rivers.iter().filter_map(|l| near(l, &new[i]));
            // (it always leaves the lake)
            all.filter(|(d, _, way)| i > 0 && *d < SAME_KM && same(*way, along(new, i)))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, q, _)| q)
        })
        .collect();
    for l in rivers.iter_mut() {
        for i in 0..l.len() {
            if let Some((d, q, way)) = near(new, &l[i])
                && d < SAME_KM
                && l[i][3] != 0.0
                && same(way, along(l, i))
            {
                (l[i][2], l[i][3]) = (l[i][2].max(q[2]), 0.0);
            }
        }
    }
    let mut run: Vec<RPoint> = Vec::new();
    for (i, q) in shared.iter().enumerate() {
        match q {
            None => {
                if let (true, Some(j)) = (run.is_empty(), i.checked_sub(1)) {
                    run.extend(shared[j]);
                }
                run.push(new[i]);
            }
            Some(q) if !run.is_empty() => {
                run.push(*q);
                rivers.push(std::mem::take(&mut run));
            }
            Some(_) => {}
        }
    }
    if run.len() > 1 {
        rivers.push(run);
    }
}

#[derive(Default, Clone)]
pub struct Landforms {
    /// kind, side, points (km from the corner)
    pub crests: Vec<(i64, f64, Vec<[f64; 2]>)>,
    /// x, y, r
    pub stacks: Vec<[f64; 3]>,
    /// x, y, size m
    pub boulders: Vec<[f64; 3]>,
}

/// A special place's line or mark, km from the corner.
#[derive(Clone)]
pub struct Spl {
    pub lines: Vec<(String, Vec<[f64; 2]>)>,
    pub marks: Vec<(String, f64, f64)>,
}

/// The cover of a square (`cover_draw.mjs` `cv`). Cells are N × N, 20 m.
pub struct Cover {
    pub n: usize,
    /// the square's corner in the world, km
    pub x0: f64,
    pub y0: f64,
    pub e: Vec<f32>,
    pub w: Vec<u8>,
    pub g: Vec<u8>,
    pub v: Vec<u8>,
    pub vd: Vec<u8>,
    pub t: Vec<u8>,
    pub f: Vec<u8>,
    pub shrub: Option<Vec<u8>>,
    pub rub: Option<Vec<u8>>,
    pub stand: Option<Vec<u8>>,
    pub temp: Option<Vec<u8>>,
    pub fine: Option<Vec<u8>>,
    pub wet: Option<Vec<u8>>,
    pub a: Vec<u8>,
    pub r: Vec<u8>,
    pub du: Option<Vec<u8>>,
    pub sl: Option<Vec<u8>>,
    pub cl: Option<Vec<u8>>,
    pub cap: Option<Vec<f32>>,
    pub lf: Option<Landforms>,
    pub bad: Option<Vec<u8>>,
    pub co: Option<Vec<u8>>,
    pub bu: Option<Vec<f32>>,
    pub rills: Option<Vec<Vec<[f64; 2]>>>,
    /// x, y, radius km, kind
    pub dol: Option<Vec<[f64; 4]>>,
    /// lip x, lip y, foot x, foot y, height m, tiers, kind, width m, labelled
    pub falls: Option<Vec<[f64; 9]>>,
    /// x, y, downstream x, y, width m
    pub springs: Option<Vec<[f64; 5]>>,
    pub geo: Option<Vec<u8>>,
    /// kind, x, y, class
    pub geom: Vec<(String, f64, f64, f64)>,
    pub geol: Vec<Vec<[f64; 2]>>,
    pub daml: Vec<Vec<[f64; 2]>>,
    pub spl: Option<Spl>,
    pub strike: Option<Vec<f32>>,
    pub rivers: Vec<Vec<RPoint>>,
    /// cells from the corner the points are measured from to this square's corner (a crop
    /// keeps its points as they were, so every tile puts them on the same pixels)
    pub sh: (usize, usize),
}

impl Cover {
    /// Days a cell runs behind the calendars, from its mean temperature and its facing.
    pub(super) fn delay_of(&self, ssn: &super::season::Season, temp: &[u8], k: usize) -> f64 {
        let (n, e) = (self.n, &self.e);
        let j = k / n;
        let (a, b, i) = (j.saturating_sub(1), (j + 1).min(n - 1), k % n);
        let north =
            ((f64::from(e[b * n + i]) - f64::from(e[a * n + i])) / ((b - a) as f64 * 0.02) / 0.3)
                .clamp(-1.0, 1.0);
        ssn.delay(f64::from(temp[k]) / 4.0 - 30.0, north)
    }
}

fn f32s(b: &[u8]) -> Vec<f32> {
    b.as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect()
}

fn json(p: &Path) -> Result<Value, String> {
    let s = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
}

fn nums(v: &Value) -> Vec<f64> {
    v.as_array()
        .map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect())
        .unwrap_or_default()
}

fn pts2(v: &Value) -> Vec<[f64; 2]> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|p| {
                    let q = nums(p);
                    [
                        q.first().copied().unwrap_or(0.0),
                        q.get(1).copied().unwrap_or(0.0),
                    ]
                })
                .collect()
        })
        .unwrap_or_default()
}

fn arr<const K: usize>(v: &Value) -> Vec<[f64; K]> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|p| {
                    let q = nums(p);
                    let mut o = [0.0; K];
                    for (i, x) in q.iter().take(K).enumerate() {
                        o[i] = *x;
                    }
                    o
                })
                .collect()
        })
        .unwrap_or_default()
}

impl Cover {
    /// The `m` x `m` cells from cell (`i0`, `j0`): a smaller square of the same world, every
    /// point moved to its corner (to draw a tile with a margin around it).
    pub fn crop(&self, i0: usize, j0: usize, m: usize) -> Cover {
        let n = self.n;
        fn g<T: Copy>(v: &[T], n: usize, i0: usize, j0: usize, m: usize) -> Vec<T> {
            (0..m)
                .flat_map(|j| v[(j0 + j) * n + i0..(j0 + j) * n + i0 + m].iter().copied())
                .collect()
        }
        let go = |v: &Option<Vec<u8>>| v.as_ref().map(|v| g(v, n, i0, j0, m));
        let gf = |v: &Option<Vec<f32>>| v.as_ref().map(|v| g(v, n, i0, j0, m));
        let (dx, dy) = (i0 as f64 * 0.02, j0 as f64 * 0.02);
        Cover {
            n: m,
            x0: self.x0 + dx,
            y0: self.y0 + dy,
            e: g(&self.e, n, i0, j0, m),
            w: g(&self.w, n, i0, j0, m),
            g: g(&self.g, n, i0, j0, m),
            v: g(&self.v, n, i0, j0, m),
            vd: g(&self.vd, n, i0, j0, m),
            t: g(&self.t, n, i0, j0, m),
            f: g(&self.f, n, i0, j0, m),
            shrub: go(&self.shrub),
            rub: go(&self.rub),
            stand: go(&self.stand),
            temp: go(&self.temp),
            fine: go(&self.fine),
            wet: go(&self.wet),
            a: g(&self.a, n, i0, j0, m),
            r: g(&self.r, n, i0, j0, m),
            du: go(&self.du),
            sl: go(&self.sl),
            cl: go(&self.cl),
            cap: gf(&self.cap),
            lf: self.lf.clone(),
            bad: go(&self.bad),
            co: go(&self.co),
            bu: gf(&self.bu),
            rills: self.rills.clone(),
            dol: self.dol.clone(),
            falls: self.falls.clone(),
            springs: self.springs.clone(),
            geo: go(&self.geo),
            geom: self.geom.clone(),
            geol: self.geol.clone(),
            daml: self.daml.clone(),
            spl: self.spl.clone(),
            strike: gf(&self.strike),
            rivers: self.rivers.clone(),
            sh: (self.sh.0 + i0, self.sh.1 + j0),
        }
    }

    /// Reads a square written by `worldgen tiles-batch` and the land index of its world
    /// (`index`: the index JSON, or none).
    pub fn read(dir: &Path, index: Option<&Path>) -> Result<Cover, String> {
        let get = |f: &str| std::fs::read(dir.join(f)).ok();
        Self::read_with(&get, &dir.display().to_string(), index)
    }

    /// The cells made in memory (`cells::cells`), as [`Cover::read`] reads them from a folder.
    pub fn from_files(f: &super::cells::Files, index: Option<&Path>) -> Result<Cover, String> {
        let get = |k: &str| f.get(k).map(<[u8]>::to_vec);
        Self::read_with(&get, "cells", index)
    }

    fn read_with(
        get: &dyn Fn(&str) -> Option<Vec<u8>>,
        src: &str,
        index: Option<&Path>,
    ) -> Result<Cover, String> {
        let rd = |f: &str| get(f).ok_or(format!("{src}/{f}: missing"));
        let opt = |f: &str| get(f);
        let jf = |f: &str| -> Result<Value, String> {
            let b = rd(f)?;
            serde_json::from_slice(&b).map_err(|e| format!("{src}/{f}: {e}"))
        };
        let meta = jf("meta.json")?;
        let n = meta["n"].as_u64().ok_or("meta.json: n")? as usize;
        let cell = meta["cell"].as_f64().unwrap_or(20.0);
        let (x0, y0) = (
            meta["x0"].as_f64().unwrap_or(0.0),
            meta["y0"].as_f64().unwrap_or(0.0),
        );
        let mut c = Cover {
            n,
            x0,
            y0,
            e: f32s(&rd("e.f32")?),
            w: rd("water.u8")?,
            g: rd("ground.u8")?,
            v: rd("veg.u8")?,
            vd: rd("vden.u8")?,
            t: rd("trees.u8")?,
            f: rd("form.u8")?,
            shrub: opt("shrub.u8"),
            rub: opt("rub.u8"),
            stand: opt("stand.u8"),
            temp: opt("temp.u8"),
            fine: opt("fine.u8"),
            wet: opt("wet.u8"),
            a: rd("alp.u8")?,
            r: rd("rock.u8")?,
            du: opt("dune.u8"),
            sl: opt("slip.u8"),
            cl: opt("cliff.u8"),
            cap: opt("cap.f32").map(|b| f32s(&b)),
            lf: None,
            bad: opt("bad.u8"),
            co: opt("coast.u8"),
            bu: opt("badu.f32").map(|b| f32s(&b)),
            rills: None,
            dol: None,
            falls: None,
            springs: None,
            geo: None,
            geom: Vec::new(),
            geol: Vec::new(),
            daml: Vec::new(),
            spl: None,
            strike: opt("strike.f32").map(|b| f32s(&b)),
            rivers: Vec::new(),
            sh: (0, 0),
        };
        if let Ok(l) = jf("landforms.json") {
            let mut lf = Landforms::default();
            for cr in l["crests"].as_array().into_iter().flatten() {
                lf.crests.push((
                    cr[0].as_i64().unwrap_or(0),
                    cr[1].as_f64().unwrap_or(0.0),
                    pts2(&cr[2]),
                ));
            }
            lf.stacks = arr::<3>(&l["stacks"]);
            lf.boulders = arr::<3>(&l["boulders"]);
            c.lf = Some(lf);
        }
        if let Ok(r) = jf("rivers.json") {
            c.rivers = r
                .as_array()
                .map(|a| a.iter().map(arr::<4>).collect())
                .unwrap_or_default();
        }
        if let Ok(r) = jf("rills.json") {
            c.rills = Some(
                r.as_array()
                    .map(|a| a.iter().map(pts2).collect())
                    .unwrap_or_default(),
            );
        }
        let mut falls: Vec<[f64; 9]> = jf("falls.json").map(|v| arr::<9>(&v)).unwrap_or_default();
        if let Ok(s) = jf("springs.json") {
            c.springs = Some(arr::<5>(&s));
        }
        // the places of the index
        let ix = match index {
            Some(p) if p.exists() => Some(json(p)?),
            _ => None,
        };
        let mut spl = Spl {
            lines: Vec::new(),
            marks: Vec::new(),
        };
        if let Some(ix) = &ix {
            let places: &[Value] = ix["places"].as_array().map(|v| v.as_slice()).unwrap_or(&[]);
            let cpk = (1000.0 / cell).round() as i64;
            let (i0, j0) = (x0 as i64 * cpk, y0 as i64 * cpk);
            let ni = n as i64;
            let zone = |p: &Value| -> Vec<[i64; 3]> {
                p["zone"]
                    .as_array()
                    .map(|z| {
                        z.iter()
                            .map(|r| {
                                [
                                    r[0].as_i64().unwrap_or(0),
                                    r[1].as_i64().unwrap_or(0),
                                    r[2].as_i64().unwrap_or(-1),
                                ]
                            })
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let lines = |p: &Value| -> Vec<Vec<[f64; 2]>> {
                p["line"]
                    .as_array()
                    .map(|a| a.iter().map(pts2).collect())
                    .unwrap_or_default()
            };
            let marks = |p: &Value| -> Vec<(String, f64, f64)> {
                p["marks"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|m| {
                                (
                                    m[0].as_str().unwrap_or("").to_string(),
                                    m[1].as_f64().unwrap_or(0.0),
                                    m[2].as_f64().unwrap_or(0.0),
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let m = |p: &Value, k: &str| p["m"].get(k).and_then(Value::as_f64);
            // geothermal fields (slice 3): the field's ground per cell, elements, warm stream
            let mut geo = vec![0u8; n * n];
            for p in places.iter().filter(|p| p["kind"] == "geothermal") {
                let cls = m(p, "class").unwrap_or(0.0);
                let tone = if cls == 5.0 {
                    5
                } else if cls == 4.0 {
                    4
                } else if m(p, "crust").unwrap_or(0.0) > 0.5 {
                    3
                } else if m(p, "terraces").unwrap_or(0.0) > 0.5 {
                    2
                } else {
                    1
                };
                for [r, a, b] in zone(p) {
                    let j = r - j0;
                    if j < 0 || j >= ni {
                        continue;
                    }
                    for cc in a.max(i0)..=b.min(i0 + ni - 1) {
                        geo[(j * ni + cc - i0) as usize] = tone;
                    }
                }
                for (k, x, y) in marks(p) {
                    c.geom.push((k, x - x0, y - y0, cls));
                }
                for seg in lines(p) {
                    c.geol
                        .push(seg.iter().map(|q| [q[0] - x0, q[1] - y0]).collect());
                }
            }
            c.geo = Some(geo);
            // beaver ponds (slice 5, GC7): still water at the pond's level, marsh just above it
            let marsh_m = 0.0005;
            for p in places.iter().filter(|p| p["kind"] == "beaver dam") {
                let lv = m(p, "level_m").unwrap_or(0.0) / 1000.0;
                let mut mine = Vec::new();
                for [r, a, b] in zone(p) {
                    let j = r - j0;
                    if j < -3 || j >= ni + 3 {
                        continue;
                    }
                    for cc in a..=b {
                        mine.push((cc - i0, j));
                    }
                }
                for &(i, j) in &mine {
                    for dj in -2..=2 {
                        for di in -2..=2 {
                            let (ii, jj) = (i + di, j + dj);
                            if ii < 0 || jj < 0 || ii >= ni || jj >= ni {
                                continue;
                            }
                            let k = (jj * ni + ii) as usize;
                            if (c.w[k] == 0 || c.w[k] == 1)
                                && f64::from(c.e[k]) < lv + marsh_m
                                && c.g[k] != 5
                            {
                                c.g[k] = 5;
                                c.v[k] = 0;
                                c.vd[k] = 0;
                                c.t[k] = 0;
                            }
                        }
                    }
                }
                for &(i, j) in &mine {
                    if i < 0 || j < 0 || i >= ni || j >= ni {
                        continue;
                    }
                    let k = (j * ni + i) as usize;
                    c.w[k] = 7;
                    c.e[k] = (f64::from(c.e[k]).min(lv)) as f32;
                    c.g[k] = 13;
                    c.v[k] = 0;
                    c.vd[k] = 0;
                    c.t[k] = 0;
                }
                for seg in lines(p) {
                    c.daml
                        .push(seg.iter().map(|q| [q[0] - x0, q[1] - y0]).collect());
                }
            }
            // special places (slice 5; PL13 extended): small changes to the ground
            let ck = cell / 1000.0;
            for p in places {
                let kd = p["kind"].as_str().unwrap_or("");
                let (px, py) = (
                    p["x"].as_f64().unwrap_or(0.0),
                    p["y"].as_f64().unwrap_or(0.0),
                );
                for [r, a, b] in zone(p) {
                    let j = r - j0;
                    if j < 0 || j >= ni {
                        continue;
                    }
                    for cc in a.max(i0)..=b.min(i0 + ni - 1) {
                        let (i, k) = (cc - i0, (j * ni + cc - i0) as usize);
                        match kd {
                            "doline far from limestone" => {
                                let rad = m(p, "radius_m").unwrap_or(0.0).max(1.0);
                                let d = crate::mapdraw::js::hypot(
                                    (i as f64 + 0.5) * ck + x0 - px,
                                    (j as f64 + 0.5) * ck + y0 - py,
                                ) * 1000.0
                                    / rad;
                                c.e[k] = (f64::from(c.e[k])
                                    - m(p, "depth_m").unwrap_or(f64::NAN) / 1000.0
                                        * (1.0 - d * d).max(0.0))
                                    as f32;
                                c.t[k] = 0;
                            }
                            "frost hollow" => {
                                if c.w[k] == 0 {
                                    c.g[k] = 7;
                                    c.v[k] = 0;
                                    c.vd[k] = 0;
                                    c.t[k] = 0;
                                }
                            }
                            "rock pillar or sea stack" => {
                                c.w[k] = 0;
                                c.g[k] = 1;
                                c.v[k] = 0;
                                c.vd[k] = 0;
                                c.t[k] = 0;
                            }
                            "open fissure" => {
                                c.e[k] = (f64::from(c.e[k])
                                    - m(p, "depth_m").unwrap_or(f64::NAN) / 1000.0)
                                    as f32;
                                c.g[k] = 1;
                                c.v[k] = 0;
                                c.t[k] = 0;
                            }
                            _ => {}
                        }
                    }
                }
            }
            for p in places {
                let kd = p["kind"].as_str().unwrap_or("");
                if ![
                    "natural bridge",
                    "lake with two outlets",
                    "open fissure",
                    "waterfall into a hole",
                    "natural arch",
                    "oldest tree",
                    "doline far from limestone",
                    "rock pillar or sea stack",
                    "erratic",
                ]
                .contains(&kd)
                {
                    continue;
                }
                if kd == "waterfall into a hole" {
                    for seg in lines(p) {
                        if seg.len() >= 2 {
                            let h = m(p, "fall_m")
                                .filter(|&v| v != 0.0)
                                .or_else(|| m(p, "drop_m"))
                                .unwrap_or(f64::NAN);
                            falls.push([
                                seg[0][0] - x0,
                                seg[0][1] - y0,
                                seg[1][0] - x0,
                                seg[1][1] - y0,
                                h,
                                1.0,
                                0.0,
                                2.0,
                                0.0,
                            ]);
                        }
                    }
                } else if kd == "lake with two outlets" {
                    // its second outlet is a stream like the others, that grows on its way
                    for seg in lines(p) {
                        let last = (seg.len().max(2) - 1) as f64;
                        let point = |(i, q): (usize, &[f64; 2])| {
                            [q[0] - x0, q[1] - y0, 1.2 + 1.3 * i as f64 / last, 0.0]
                        };
                        outlet(
                            &mut c.rivers,
                            &seg.iter().enumerate().map(point).collect::<Vec<_>>(),
                        );
                    }
                } else {
                    let kd = match kd {
                        "natural bridge" if m(p, "crossable") == Some(1.0) => "bridge",
                        kd => kd,
                    };
                    for seg in lines(p) {
                        spl.lines.push((
                            kd.to_string(),
                            seg.iter().map(|q| [q[0] - x0, q[1] - y0]).collect(),
                        ));
                    }
                }
                for (k, x, y) in marks(p) {
                    spl.marks.push((k, x - x0, y - y0));
                }
                if kd == "erratic" {
                    let at = |k: &str| p[k].as_f64().unwrap_or(0.0);
                    spl.marks.push((kd.to_string(), at("x") - x0, at("y") - y0));
                }
            }
        }
        if let Ok(d) = jf("dolines.json") {
            // no doline sign under a swallow hole's mark
            let holes: Vec<(f64, f64)> = spl
                .marks
                .iter()
                .filter(|m| m.0 == "hole")
                .map(|m| (m.1, m.2))
                .collect();
            c.dol = Some(
                arr::<4>(&d)
                    .into_iter()
                    .filter(|q| {
                        holes
                            .iter()
                            .all(|&(mx, my)| crate::mapdraw::js::hypot(mx - q[0], my - q[1]) > 0.04)
                    })
                    .collect(),
            );
        }
        c.falls = (!falls.is_empty()).then_some(falls);
        if ix.is_some() {
            c.spl = Some(spl);
        }
        Ok(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_outlet_runs_in_the_bed_it_meets() {
        // a dry bed eastward, and an outlet that comes down to it and goes its way 20 m beside it
        let line = |p: &[(f64, f64)], dry: f64| -> Vec<RPoint> {
            p.iter().map(|&(x, y)| [x, y, 1.0, dry]).collect()
        };
        let bed: Vec<_> = (0..=20).map(|i| (0.05 * f64::from(i), 0.5)).collect();
        let mut rivers = vec![line(&bed, 1.0)];
        let mut new: Vec<_> = (0..10).map(|i| (0.4, 0.05 * f64::from(i))).collect();
        new.extend((0..=10).map(|i| (0.42 + 0.05 * f64::from(i), 0.48)));
        outlet(&mut rivers, &line(&new, 0.0));
        assert_eq!(rivers.len(), 2);
        let end = rivers[1][rivers[1].len() - 1];
        assert!((end[1] - 0.5).abs() < 1e-9, "it ends in the bed: {end:?}");
        assert!(rivers[1].iter().rev().skip(1).all(|p| p[0] < 0.48));
        assert_eq!(rivers[0][2][3], 1.0, "dry above");
        assert_eq!(rivers[0][15][3], 0.0, "water below");
        // where nothing is near, it is a stream of its own
        let mut alone = vec![line(&[(0.0, 5.0), (1.0, 5.0)], 1.0)];
        outlet(&mut alone, &line(&new, 0.0));
        assert_eq!((alone.len(), alone[1].len()), (2, new.len()));
    }
}
