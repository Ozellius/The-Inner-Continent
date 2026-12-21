//! Generator G6 (user, 21 Dec, TRANSMISSION 468): tectonic provinces. A world holds one to
//! six provinces, each with its own plate setting and trend, side by side along warped
//! boundaries; only plausible neighbours. Structures keep real sizes (a structure scale `l`
//! near 100 km, growing slowly with the province), no longer shares of the map side, so a
//! small world shows part of a structure and a big one several regions. Values Proposed.
//!
//! Each province builds the same structures as the single setting of G2 to G5 (`generate`),
//! sized by `l` across and spread over its own box `bs` (at least `l`, else its region),
//! and gives its terms of the ground at a point; the ground loop blends them by the
//! provinces' weights. Its own random streams (offsets from 3500), so nothing older moves.

use std::f64::consts::PI;

use super::super::js::{Stream, cos, exp, hypot, pow, round, sin, smoothc, sqrt};
use super::super::noise::{fbm, h2, rid};
use super::{Belt, Bend, Edifice, Fold, Massif, Plateau, Setting, VolcCtx, add_province};

/// The setting's code in the per-cell grid (0 stable, 1 collision, 2 subduction, 3 rift).
pub(super) fn code(s: Setting) -> u8 {
    match s {
        Setting::Stable => 0,
        Setting::Collision => 1,
        Setting::Subduction => 2,
        Setting::Rift => 3,
    }
}

pub(super) fn from_code(c: u8) -> Setting {
    match c {
        1 => Setting::Collision,
        2 => Setting::Subduction,
        3 => Setting::Rift,
        _ => Setting::Stable,
    }
}

/// How many provinces a world of side `s` km gets (at most 6): up to 100 km one, or two
/// about one time in four; then from about s / 250 up to two more (2 to 4 at 400 km, 4 to
/// 6 at 1,000 km).
pub fn count_range(s: f64) -> (usize, usize) {
    if s <= 100.0 {
        (1, 2)
    } else {
        let lo = ((0.4 + s / 250.0).floor() as usize).clamp(1, 6);
        (lo, (lo + 2).min(6))
    }
}

fn draw_count(s: f64, rng: &mut Stream) -> usize {
    let (lo, hi) = count_range(s);
    if s <= 100.0 {
        1 + usize::from(rng.next() < 0.25)
    } else {
        lo + ((rng.next() * (hi - lo + 1) as f64) as usize).min(hi - lo)
    }
}

/// The settings a province may take beside a neighbour, with weights (plausible pairs: a
/// collision belt beside a shield or another belt, a subduction coast beside a stable
/// interior or a belt, a rift cutting a shield).
fn next_to(n: Setting) -> [(Setting, f64); 4] {
    use Setting::*;
    match n {
        Stable => [
            (Stable, 0.25),
            (Collision, 0.35),
            (Subduction, 0.15),
            (Rift, 0.25),
        ],
        Collision => [
            (Stable, 0.45),
            (Collision, 0.3),
            (Subduction, 0.15),
            (Rift, 0.1),
        ],
        Subduction => [
            (Stable, 0.4),
            (Collision, 0.35),
            (Subduction, 0.15),
            (Rift, 0.1),
        ],
        Rift => [
            (Stable, 0.6),
            (Collision, 0.2),
            (Subduction, 0.05),
            (Rift, 0.15),
        ],
    }
}

fn pick(list: &[(Setting, f64)], rng: &mut Stream) -> Setting {
    let total: f64 = list.iter().map(|l| l.1).sum();
    let mut r = rng.next() * total;
    for &(s, w) in list {
        r -= w;
        if r <= 0.0 {
            return s;
        }
    }
    list[0].0
}

/// One province: its setting, frame and structures (as `generate` builds them for the one
/// setting of G2 to G5).
pub(super) struct Province {
    pub setting: Setting,
    /// Its centre (frame coordinates, km).
    pub cx: f64,
    pub cy: f64,
    /// Structure scale (km): widths and sizes.
    l: f64,
    /// Box size (km): lengths and where things are placed.
    bs: f64,
    sd: f64,
    pub trend1: f64,
    tc: f64,
    ts: f64,
    ax_x: f64,
    ax_y: f64,
    ax_bend: Bend,
    basin_side: f64,
    gulf_end: f64,
    gulf_reach: f64,
    pub gulf_open: bool,
    coast: bool,
    pub base_age: f64,
    belts: Vec<Belt>,
    massifs: Vec<Massif>,
    plateau: Option<Plateau>,
    fold: Option<Fold>,
    /// The structure scale's massif factor (as `sz` of `generate`).
    sz: f64,
}

/// A province's terms of the ground at a point.
#[derive(Default, Clone, Copy)]
pub(super) struct Terms {
    pub hi: f64,
    pub lo2: f64,
    pub hi_age: f64,
    pub up: f64,
    pub up_age: f64,
    pub shoulder: f64,
    /// Plateau height (km, before R) and its share.
    pub plat_h: f64,
    pub plat_k: f64,
    pub sink: f64,
    pub rift_flood: f64,
    /// Fold belt: share and the height it adds (times R).
    pub fold_band: f64,
    pub fold_e: f64,
}

impl Province {
    fn along_ax(&self, x: f64, y: f64) -> f64 {
        (x - self.ax_x) * self.tc + (y - self.ax_y) * self.ts
    }
    fn ax_off(&self, u: f64) -> f64 {
        let mut o = self.ax_bend.at(u);
        if self.setting != Setting::Stable {
            let (seg, step) = if self.setting == Setting::Rift {
                (0.22, 0.09)
            } else {
                (0.3, 0.035)
            };
            let t = u / (seg * self.bs) + 0.37;
            let i0 = t.floor();
            let f = smoothc(0.3, 0.7, t - i0);
            let o0 = h2(i0, 3.0, self.sd + 325.0) - 0.5;
            let o1 = h2(i0 + 1.0, 3.0, self.sd + 325.0) - 0.5;
            o += (o0 + (o1 - o0) * f) * step * self.l;
        }
        o
    }
    fn across_ax(&self, x: f64, y: f64) -> f64 {
        -(x - self.ax_x) * self.ts + (y - self.ax_y) * self.tc - self.ax_off(self.along_ax(x, y))
    }
    pub fn on_ax(&self, u: f64, v: f64) -> (f64, f64) {
        let v = v + self.ax_off(u);
        (
            self.ax_x + u * self.tc - v * self.ts,
            self.ax_y + u * self.ts + v * self.tc,
        )
    }
    fn rift_w(&self, l: f64) -> f64 {
        0.7 + 0.6 * fbm(l / (0.25 * self.bs), 1.7, self.sd + 320.0, 2)
    }
    fn flood(&self, x: f64, y: f64, s: f64) -> f64 {
        let l = self.along_ax(x, y);
        if self.coast && self.tc.abs() > 0.5 {
            smoothc(
                self.gulf_reach - 0.04 * self.bs,
                self.gulf_reach + 0.04 * self.bs,
                l * self.gulf_end,
            ) * (0.75 + 0.5 * fbm(l / (0.12 * self.bs), 5.3, self.sd + 323.0, 2))
        } else {
            let edge = x.min(y).min(s - x).min(s - y);
            smoothc(
                0.55,
                0.65,
                fbm(l / (0.15 * self.bs), 6.7, self.sd + 324.0, 2),
            ) * smoothc(0.04 * s, 0.1 * s, edge)
        }
    }
    fn sink(&self, x: f64, y: f64) -> f64 {
        let a = self.across_ax(x, y);
        let lu = self.along_ax(x, y);
        let fade = smoothc(0.7 * self.bs, 0.45 * self.bs, lu.abs());
        let l = self.l;
        match self.setting {
            Setting::Collision => {
                fade * exp(-pow((a - self.basin_side * 0.16 * l) / (0.07 * l), 2.0))
            }
            Setting::Rift => {
                let w = self.rift_w(lu);
                fade * smoothc(0.045 * l * w, 0.02 * l * w, a.abs())
            }
            Setting::Subduction => smoothc(0.1 * l, 0.22 * l, a) * 0.6,
            Setting::Stable => 0.0,
        }
    }
    fn shoulder(&self, x: f64, y: f64) -> f64 {
        if self.setting != Setting::Rift {
            return 0.0;
        }
        let ac = self.across_ax(x, y);
        let a = ac.abs();
        let lu = self.along_ax(x, y);
        let pol = smoothc(
            0.35,
            0.65,
            fbm(lu / (0.3 * self.bs), 2.9, self.sd + 321.0, 2),
        );
        let pol = if ac > 0.0 { pol } else { 1.0 - pol };
        let side =
            (0.3 + 1.1 * pol) * (0.55 + 0.6 * fbm(lu / (0.08 * self.bs), 4.1, self.sd + 322.0, 2));
        side * smoothc(0.7 * self.bs, 0.45 * self.bs, lu.abs())
            * exp(-pow(
                (a - 0.07 * self.l * self.rift_w(lu)) / (0.04 * self.l),
                2.0,
            ))
    }
    fn plateau_k(&self, x: f64, y: f64) -> f64 {
        let Some(pl) = &self.plateau else {
            return 0.0;
        };
        let l = self.l;
        let f = 0.06 * l;
        let rag = 0.06 * l * (fbm(x / f, y / f, self.sd + 351.0, 3) - 0.5) * 2.0;
        match self.setting {
            Setting::Stable => smoothc(
                0.5,
                0.58,
                fbm(x / (0.4 * self.bs), y / (0.4 * self.bs), self.sd + 350.0, 2) + rag / l,
            ),
            Setting::Rift => {
                smoothc(pl.depth, 0.6 * pl.depth, self.across_ax(x, y).abs() + rag)
                    * smoothc(pl.len, 0.7 * pl.len, self.along_ax(x, y).abs())
            }
            _ => {
                let d = self.across_ax(x, y) * pl.side + rag;
                smoothc(0.03 * l, 0.08 * l, d)
                    * smoothc(pl.depth, pl.depth - 0.06 * l, d)
                    * smoothc(pl.len, 0.7 * pl.len, self.along_ax(x, y).abs())
            }
        }
    }
    fn age_h(&self, a: f64) -> f64 {
        (1.0 - 0.7 * a) / (1.0 - 0.7 * self.base_age)
    }

    /// Massif q at a warped point: its height (times R), its direction there and the weight
    /// of that direction; None outside it.
    fn massif_at(&self, q: usize, wx: f64, wy: f64) -> Option<(f64, f64, f64)> {
        let g = &self.massifs[q];
        let (sd, q2, ssz) = (self.sd, q as f64, sqrt(self.sz));
        let ca = cos(g.ang);
        let sa = sin(g.ang);
        let dx = wx - g.x;
        let dy = wy - g.y;
        let al = dx * ca + dy * sa;
        let ac = -dx * sa + dy * ca - g.bend.at(al);
        let rr = hypot(al / g.a, ac / g.b);
        if rr > 1.6 {
            return None;
        }
        let env = pow(
            smoothc(
                1.45,
                0.25,
                rr + 0.25 * (fbm(al / 10.0, ac / 10.0, sd + 30.0 + q2, 2) - 0.5),
            ),
            1.3,
        );
        let reach = smoothc(1.6, 0.3, rr) * if g.ov { 0.35 } else { 1.0 };
        let tex = if g.ov {
            0.5 + 0.5 * rid(al / (5.0 * ssz), ac / (5.0 * ssz), sd + 40.0 + q2, 3)
        } else {
            0.35 + 0.65 * rid(al / (14.0 * ssz), ac / (3.5 * ssz), sd + 40.0 + q2, 3)
        };
        let tex = tex + (0.75 - tex) * 0.9 * g.age;
        let v = g.h * self.age_h(g.age) * env * if g.ov { 0.75 + 0.25 * tex } else { tex };
        Some((v, g.ang + g.bend.turn(al), reach))
    }

    /// The summit of the province's highest massif (warped frame, km), sampled on a grid.
    fn peak(&self) -> Option<(f64, f64)> {
        let q = (0..self.massifs.len()).max_by(|&a, &b| {
            self.massifs[a]
                .h
                .total_cmp(&self.massifs[b].h)
                .then(b.cmp(&a))
        })?;
        let g = &self.massifs[q];
        let rad = 1.1 * g.a.max(g.b) + g.bend.amp + g.bend.curv.abs() * g.a;
        let mut best = (g.x, g.y, -1.0);
        for j in 0..=60 {
            for i in 0..=60 {
                let x = g.x + rad * (i as f64 / 30.0 - 1.0);
                let y = g.y + rad * (j as f64 / 30.0 - 1.0);
                if let Some((v, _, _)) = self.massif_at(q, x, y)
                    && v > best.2
                {
                    best = (x, y, v);
                }
            }
        }
        Some((best.0, best.1))
    }

    /// Moves the province's structures (not its region) by (dx, dy), with its volcanoes.
    fn shift(&mut self, dx: f64, dy: f64, eds: &mut [Edifice]) {
        self.ax_x += dx;
        self.ax_y += dy;
        for b in &mut self.belts {
            b.x += dx;
            b.y += dy;
        }
        for m in &mut self.massifs {
            m.x += dx;
            m.y += dy;
        }
        for e in eds {
            e.x += dx;
            e.y += dy;
        }
    }

    /// The province's terms at the warped point (wx, wy) of frame point (x, y); `strike`
    /// takes each structure's direction and weight.
    #[allow(clippy::too_many_arguments)]
    pub fn terms(
        &self,
        wx: f64,
        wy: f64,
        x: f64,
        y: f64,
        r: f64,
        s: f64,
        strike: &mut dyn FnMut(f64, f64),
    ) -> Terms {
        let mut t = Terms {
            hi_age: self.base_age,
            up_age: self.base_age,
            ..Terms::default()
        };
        let sd = self.sd;
        for bt in &self.belts {
            let dx0 = wx - bt.x;
            let dy0 = wy - bt.y;
            let al0 = dx0 * cos(bt.a) + dy0 * sin(bt.a);
            let ac0 = -dx0 * sin(bt.a) + dy0 * cos(bt.a) - bt.bend.at(al0);
            let sb = bt.bend.seed;
            let hm = 0.4 + 0.9 * smoothc(0.3, 0.7, fbm(al0 / (0.18 * self.bs), 0.5, sb + 7.0, 2));
            let wm = 0.7 + 0.6 * smoothc(0.3, 0.7, fbm(al0 / (0.25 * self.bs), 1.5, sb + 8.0, 2));
            // a wider belt stands higher as a whole (its crust is thicker): as before up to
            // the width of a 100 km world's belt (9 km), up to 1.8 times for the widest
            let kw = (bt.w / 9.0).clamp(1.0, 1.8);
            let val = bt.h
                * kw
                * hm
                * self.age_h(bt.age)
                * exp(-pow(ac0 / (bt.w * 1.8 * wm), 2.0))
                * smoothc(bt.l * 0.75, bt.l * 0.45, al0.abs());
            if val > t.up {
                t.up = val;
                t.up_age = bt.age;
            }
            let reach = exp(-pow(ac0 / (bt.w * 3.0 * wm), 2.0))
                * smoothc(bt.l * 0.9, bt.l * 0.5, al0.abs());
            strike(bt.a + bt.bend.turn(al0), reach);
        }
        for (q, g) in self.massifs.iter().enumerate() {
            let Some((v, ang, reach)) = self.massif_at(q, wx, wy) else {
                continue;
            };
            strike(ang, reach);
            if v > t.hi {
                t.lo2 = t.hi;
                t.hi = v;
                t.hi_age = g.age;
            } else if v > t.lo2 {
                t.lo2 = v;
            }
        }
        // the regional frame: the axis and its segments, an old basement fabric, the fold belt
        let u = self.along_ax(wx, wy);
        let ax_dir = self.trend1 + libm::atan((self.ax_off(u + 1.0) - self.ax_off(u - 1.0)) / 2.0);
        if self.setting != Setting::Stable {
            strike(
                ax_dir,
                0.35 * exp(-self.across_ax(wx, wy).abs() / (0.5 * self.bs)),
            );
        }
        let f = 0.5 * self.bs;
        strike(6.2832 * fbm(x / f, y / f, sd + 340.0, 2), 0.12);
        t.shoulder = self.shoulder(wx, wy);
        if let Some(pl) = &self.plateau {
            t.plat_k = self.plateau_k(wx, wy);
            t.plat_h = pl.h;
        }
        t.sink = self.sink(wx, wy);
        if self.setting == Setting::Rift {
            t.rift_flood = t.sink * self.flood(wx, wy, s);
        }
        if let Some(fo) = &self.fold {
            let fa = self.across_ax(wx, wy) * self.basin_side / self.l;
            let band = exp(-pow((fa - fo.c) / fo.w, 2.0))
                * smoothc(0.42 * self.bs, 0.25 * self.bs, u.abs());
            strike(ax_dir, band);
            let band = band
                * smoothc(
                    0.3,
                    0.6,
                    fbm(x / (0.2 * self.bs), y / (0.2 * self.bs), sd + 210.0, 2) + 0.15,
                );
            if band > 0.02 {
                let fu = self.across_ax(wx, wy)
                    + 0.4
                        * fo.lam
                        * (fbm(x / (3.0 * fo.lam), y / (3.0 * fo.lam), sd + 211.0, 2) - 0.5)
                        * 2.0;
                let crest = pow(0.5 + 0.5 * cos(fu / fo.lam * 6.2832), 1.6);
                let plunge = smoothc(
                    0.15,
                    0.55,
                    fbm(u / (2.5 * fo.lam), fu / fo.lam, sd + 212.0, 2),
                );
                t.fold_e = r * fo.h * band * (0.25 + 0.75 * crest * plunge);
                t.fold_band = band;
            }
        }
        t
    }
}

/// The provinces of a G6 world and how they share the map.
pub(super) struct Provinces {
    pub list: Vec<Province>,
    /// Boundary softness (km) and the boundary warp.
    soft: f64,
    warp_a: f64,
    warp_f: f64,
    sd: f64,
}

/// What `build` needs from the world.
pub(super) struct Ctx<'a> {
    /// Map side, km.
    pub s: f64,
    pub sd: f64,
    pub coast: bool,
    /// How far the west shore (the main sea, in the frame) stands from the edge, km; 0 with
    /// no sea.
    pub shore: f64,
    /// Settings asked for in field A (None: left to the seed); empty: all left to the seed.
    pub asked: &'a [Option<Setting>],
    pub dv: f64,
    pub yd: f64,
    pub r: f64,
    /// Where a frame point reads the structures (the ground loop's warp).
    pub warp: &'a dyn Fn(f64, f64) -> (f64, f64),
}

impl Provinces {
    /// The provinces' weights at frame point (x, y): (index, weight), weights summing to 1,
    /// those under 1% left out.
    pub fn weights(&self, x: f64, y: f64) -> Vec<(usize, f64)> {
        if self.list.len() == 1 {
            return vec![(0, 1.0)];
        }
        // the borders wander at two scales: broad bends and smaller lobes
        let (f, f2) = (self.warp_f, 0.2 * self.warp_f);
        let wx = x
            + self.warp_a * (fbm(x / f, y / f, self.sd + 3501.0, 3) - 0.5) * 2.0
            + 0.3 * self.warp_a * (fbm(x / f2, y / f2, self.sd + 3503.0, 3) - 0.5) * 2.0;
        let wy = y
            + self.warp_a * (fbm(x / f + 9.0, y / f, self.sd + 3502.0, 3) - 0.5) * 2.0
            + 0.3 * self.warp_a * (fbm(x / f2 + 9.0, y / f2, self.sd + 3504.0, 3) - 0.5) * 2.0;
        let d: Vec<f64> = self
            .list
            .iter()
            .map(|p| hypot(wx - p.cx, wy - p.cy))
            .collect();
        let dmin = d.iter().copied().fold(f64::MAX, f64::min);
        let w: Vec<f64> = d.iter().map(|&v| exp(-(v - dmin) / self.soft)).collect();
        let tot: f64 = w.iter().sum();
        w.iter()
            .enumerate()
            .filter_map(|(i, &v)| {
                let v = v / tot;
                (v >= 0.01).then_some((i, v))
            })
            .collect()
    }

    /// Builds the provinces (G6), with the volcanoes of each (frame coordinates) and the
    /// names of their volcanic provinces.
    pub fn build(c: &Ctx, eds: &mut Vec<Edifice>, vpn: &mut Vec<&'static str>) -> Provinces {
        let (s, sd) = (c.s, c.sd);
        let mut rp = Stream::new(sd + 3500.0);
        let k = if c.asked.is_empty() {
            draw_count(s, &mut rp)
        } else {
            c.asked.len().min(6)
        };
        // the centres: spread over the map (and a little past it), apart from each other
        let reg = s / sqrt(k as f64);
        let mut centres: Vec<(f64, f64)> = Vec::new();
        for i in 0..k {
            let mut best = ((0.5 * s, 0.5 * s), -1.0);
            for _ in 0..30 {
                let p = if i == 0 {
                    ((0.2 + 0.6 * rp.next()) * s, (0.2 + 0.6 * rp.next()) * s)
                } else {
                    ((-0.05 + 1.1 * rp.next()) * s, (-0.05 + 1.1 * rp.next()) * s)
                };
                let dmin = centres
                    .iter()
                    .map(|q| hypot(p.0 - q.0, p.1 - q.1))
                    .fold(f64::MAX, f64::min);
                if dmin > best.1 {
                    best = (p, dmin);
                }
                if dmin >= 0.75 * reg {
                    break;
                }
            }
            centres.push(best.0);
        }
        // the settings: asked for, else the main pick, else beside the nearest province set
        let mut settings: Vec<Setting> = Vec::new();
        for i in 0..k {
            let asked = c.asked.get(i).copied().flatten();
            let st = match asked {
                Some(st) => st,
                None if i == 0 => pick(
                    &[
                        (Setting::Stable, 1.0),
                        (Setting::Collision, 3.0),
                        (Setting::Subduction, 2.0),
                        (Setting::Rift, 1.0),
                    ],
                    &mut rp,
                ),
                None => {
                    let (ci, cj) = centres[i];
                    let near = (0..i)
                        .min_by(|&a, &b| {
                            let da = hypot(centres[a].0 - ci, centres[a].1 - cj);
                            let db = hypot(centres[b].0 - ci, centres[b].1 - cj);
                            da.total_cmp(&db)
                        })
                        .unwrap_or(0);
                    pick(&next_to(settings[near]), &mut rp)
                }
            };
            settings.push(st);
        }
        let e0 = eds.len();
        let mut e1 = e0;
        let list: Vec<Province> = (0..k)
            .map(|i| {
                let mut rng = Stream::new(sd + 3510.0 + 13.0 * i as f64);
                let p = build_one(c, i, settings[i], centres[i], reg, k, &mut rng, eds, vpn);
                if i == 0 {
                    e1 = eds.len();
                }
                p
            })
            .collect();
        let mut pv = Provinces {
            list,
            soft: (0.012 * s).clamp(1.0, 5.0),
            warp_a: 0.25 * reg,
            warp_f: 0.5 * reg,
            sd,
        };
        // the world reaches its height (R): the main province's highest summit is moved onto
        // the map, inside the main province (a coastal range only along the coast)
        if let Some((px, py)) = pv.list[0].peak() {
            let (lo, hi) = (0.15 * s, 0.85 * s);
            let along_only = pv.list[0].setting == Setting::Subduction && pv.list[0].coast;
            let (cx, cy) = (pv.list[0].cx, pv.list[0].cy);
            let (tx, ty) = (
                if along_only { px } else { px.clamp(lo, hi) },
                py.clamp(lo, hi),
            );
            let mut to = (tx, ty);
            for f in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let p = (
                    if along_only { tx } else { tx + (cx - tx) * f },
                    ty + (cy - ty) * f,
                );
                if pv.main_idx(p.0, p.1) == 0 {
                    to = p;
                    break;
                }
            }
            // the ground at `to` reads the structures at its warped point
            let (wx, wy) = (c.warp)(to.0, to.1);
            let dx = if along_only { 0.0 } else { wx - px };
            pv.list[0].shift(dx, wy - py, &mut eds[e0..e1]);
        }
        pv
    }

    /// The province that holds the point.
    fn main_idx(&self, x: f64, y: f64) -> usize {
        self.weights(x, y)
            .into_iter()
            .fold((0, -1.0), |a, b| if b.1 > a.1 { b } else { a })
            .0
    }
}

#[allow(clippy::too_many_arguments)]
fn build_one(
    c: &Ctx,
    i: usize,
    setting: Setting,
    (cx, cy): (f64, f64),
    reg: f64,
    k: usize,
    rng: &mut Stream,
    eds: &mut Vec<Edifice>,
    vpn: &mut Vec<&'static str>,
) -> Province {
    let s = c.s;
    let sd = c.sd + 1000.0 * i as f64;
    let dv = c.dv;
    // the structure scale: about 100 km (a G5 world of 100 km), growing slowly with a large
    // province; the box it spreads over: at least that, else its region
    let l = 100.0 * pow((reg / 100.0).max(1.0), 0.35) * (0.85 + 0.3 * rng.next());
    let bs = l.max(reg);
    let sz = pow(l / 100.0, 0.6);
    // a province on the main sea's coast: a subduction range follows it, a rift may reach it
    let coastal = c.coast && cx - 0.5 * bs < c.shore + 0.25 * l;
    let mut trend1 = rng.next() * PI;
    let trend2 = {
        let a = 0.6 + 0.6 * rng.next();
        let sign = if rng.next() < 0.5 { 1.0 } else { -1.0 };
        trend1 + a * sign
    };
    // a subduction range follows the coast (west in the frame); a rift often reaches it
    if setting == Setting::Subduction && coastal {
        trend1 = PI / 2.0 + (rng.next() - 0.5) * 0.25;
    }
    if setting == Setting::Rift && coastal && rng.next() < 0.75 {
        trend1 = (rng.next() - 0.5) * 1.2;
    }
    let (tc, ts) = (cos(trend1), sin(trend1));
    let ax_bend = Bend {
        amp: (0.06 + 0.08 * rng.next()) * l,
        wl: 0.4 * bs,
        curv: (rng.next() - 0.5) * 0.8,
        len: bs,
        seed: sd + 300.0,
    };
    // the axis: a coastal range 10 to 35% of l inland from the shore; the main province's
    // axis anywhere near its centre (a small world may show only a flank); the others near
    // theirs
    let (ax_x, ax_y) = if setting == Setting::Subduction && coastal {
        (
            c.shore + (0.1 + 0.25 * rng.next()) * l,
            cy + (rng.next() - 0.5) * 0.4 * bs,
        )
    } else {
        let spread = if i == 0 { 0.55 } else { 0.3 };
        let d = (rng.next() - 0.5) * 2.0 * spread * bs.min(1.2 * l);
        let u = (rng.next() - 0.5) * 0.3 * bs;
        (cx + u * tc - d * ts, cy + u * ts + d * tc)
    };
    let basin_side = if rng.next() < 0.5 { 1.0 } else { -1.0 };
    let gulf_end = if tc.abs() > 0.3 {
        if tc > 0.0 { -1.0 } else { 1.0 }
    } else if setting == Setting::Rift && rng.next() < 0.5 {
        -1.0
    } else {
        1.0
    };
    let gulf_reach = if setting == Setting::Rift {
        (rng.next() - 0.5) * 0.6 * bs
    } else {
        0.0
    };
    let base_age = match setting {
        Setting::Collision => 0.15,
        Setting::Subduction => 0.1,
        Setting::Rift => 0.35,
        Setting::Stable => 0.8,
    };
    let yd = c.yd;
    let spread_age = |a: f64, w: f64, u: f64| (a + yd * w * (2.0 * u - 1.0)).clamp(0.0, 1.0);
    let mut p = Province {
        setting,
        cx,
        cy,
        l,
        bs,
        sd,
        trend1,
        tc,
        ts,
        ax_x,
        ax_y,
        ax_bend,
        basin_side,
        gulf_end,
        gulf_reach,
        gulf_open: coastal && tc.abs() > 0.5,
        coast: coastal,
        base_age,
        belts: Vec::new(),
        massifs: Vec::new(),
        plateau: None,
        fold: None,
        sz,
    };

    // ---- volcanism: the setting's chance, growing with the province's area ----
    let area = s * s / k as f64;
    let p_v = match setting {
        Setting::Stable => 0.03,
        Setting::Collision => 0.1,
        Setting::Subduction => 0.75,
        Setting::Rift => 0.6,
    };
    let p_prov = 1.0 - pow(1.0 - p_v, pow(area / 1e4, 0.6));
    let n_vp = if rng.next() < p_prov {
        1 + (rng.next() * (sqrt(area) / 250.0).min(4.0)).floor() as usize
    } else {
        0
    };
    let sty: Vec<(&'static str, f64)> = match setting {
        Setting::Subduction => vec![
            ("arc", 0.5),
            ("single", 0.25),
            ("plateau", if sqrt(area) >= 300.0 { 0.3 } else { 0.0 }),
            ("caldera", 0.1),
        ],
        Setting::Rift => vec![("field", 0.45), ("single", 0.3), ("caldera", 0.25)],
        Setting::Collision => vec![("field", 0.55), ("single", 0.3), ("caldera", 0.15)],
        Setting::Stable => vec![("traps", 0.4), ("shield", 0.3), ("field", 0.3)],
    };
    {
        let on_ax = |u: f64, v: f64| p.on_ax(u, v);
        let ctx = VolcCtx {
            s: bs,
            setting,
            arc_off: 0.13 * l,
            trend1,
            on_ax: &on_ax,
            origin: (cx - 0.5 * bs, cy - 0.5 * bs),
        };
        for _ in 0..n_vp {
            add_province(&ctx, &sty, rng, eds, vpn);
        }
    }

    // ---- belts and massifs ----
    let n_b = match setting {
        Setting::Stable | Setting::Rift => 0,
        _ => 1 + (bs / 350.0).floor() as usize + usize::from(rng.next() < 0.5 * dv),
    };
    let box_at = |u: f64, v: f64| (cx + (u - 0.5) * bs, cy + (v - 0.5) * bs);
    for bq in 0..n_b {
        let (x, y) = if bq == 0 {
            (ax_x, ax_y)
        } else {
            box_at(-0.1 + 1.2 * rng.next(), -0.1 + 1.2 * rng.next())
        };
        let a = if bq == 1 {
            trend2
        } else if bq > 1 {
            trend1 + (rng.next() - 0.5) * 0.3
        } else {
            trend1
        };
        // wider in a big province (about 40 to 150 km of mountains across); as G5 at 100 km
        let w = (0.06 + 0.05 * rng.next()) * l * sqrt(bs / l);
        let bl = (0.7 + 0.6 * rng.next()) * bs;
        let h = if bq > 0 { 0.55 + 0.3 * rng.next() } else { 1.0 };
        let bend = if bq == 0 {
            ax_bend
        } else {
            Bend {
                amp: (0.03 + 0.05 * rng.next()) * l,
                wl: 0.35 * bs,
                curv: (rng.next() - 0.5) * 0.8,
                len: bl,
                seed: sd + 330.0 + bq as f64,
            }
        };
        let age = if bq > 0 {
            spread_age(base_age, 0.8, rng.next())
        } else {
            base_age
        };
        p.belts.push(Belt {
            x,
            y,
            a,
            w,
            l: bl,
            h,
            bend,
            age,
        });
    }
    let n_m = match setting {
        Setting::Stable => (2.0 + round(bs / 80.0)).min(20.0),
        Setting::Rift => (2.0 + round(bs / 60.0)).min(30.0),
        // a range is filled with massifs along its whole length and width: about one per
        // 220 km² of belt at the scale of a 100 km world (as G5's 4 + s / 25 there)
        _ => {
            let fill: f64 = p.belts.iter().map(|b| b.l * b.w).sum::<f64>() / (220.0 * sz * sz);
            (4.0 + round(fill)).min(90.0)
        }
    } as usize;
    for q in 0..n_m {
        let mut ovoid = rng.next() < 0.35;
        let r_tr = rng.next();
        let mut follow: Option<(Bend, f64)> = None;
        let mut belt_age: Option<f64> = None;
        let mut tr = if r_tr < 0.65 {
            trend1
        } else if rng.next() < 0.75 {
            trend2
        } else {
            rng.next() * PI
        };
        let len = (12.0 + 38.0 * rng.next()) * sz * if q == 0 { 1.5 } else { 1.0 };
        let (mut px0, mut py0);
        if !p.belts.is_empty() && rng.next() < 0.8 {
            let bt = &p.belts[(rng.next() * p.belts.len() as f64).floor() as usize];
            belt_age = Some(bt.age);
            let u0 = (rng.next() - 0.5) * bt.l;
            let v0 = (rng.next() - 0.5) * 2.0 * bt.w + bt.bend.at(u0);
            px0 = bt.x + u0 * cos(bt.a) - v0 * sin(bt.a);
            py0 = bt.y + u0 * sin(bt.a) + v0 * cos(bt.a);
            if rng.next() < 0.5 {
                tr = bt.a + (rng.next() - 0.5) * 0.3;
                follow = Some((bt.bend, u0));
            }
        } else {
            (px0, py0) = box_at(-0.1 + 1.2 * rng.next(), -0.1 + 1.2 * rng.next());
        }
        // the main province's biggest massif stays on the map, so the world reaches R
        if i == 0 && q == 0 && setting != Setting::Rift {
            let on_map = |x: f64, y: f64| x.min(y) >= 0.12 * s && x.max(y) <= 0.88 * s;
            if !on_map(px0, py0) {
                if let Some(bt) = p.belts.first() {
                    for _ in 0..40 {
                        let u0 = (rng.next() - 0.5) * bt.l;
                        let v0 = (rng.next() - 0.5) * bt.w + bt.bend.at(u0);
                        let (x, y) = (
                            bt.x + u0 * cos(bt.a) - v0 * sin(bt.a),
                            bt.y + u0 * sin(bt.a) + v0 * cos(bt.a),
                        );
                        if on_map(x, y) {
                            (px0, py0) = (x, y);
                            follow = Some((bt.bend, u0));
                            break;
                        }
                    }
                }
                px0 = px0.clamp(0.12 * s, 0.88 * s);
                py0 = py0.clamp(0.12 * s, 0.88 * s);
            }
        }
        if setting == Setting::Rift {
            let sd2 = if rng.next() < 0.5 { 1.0 } else { -1.0 };
            let u3 = (rng.next() - 0.5) * 0.9 * bs;
            let v3 = sd2 * (0.06 + 0.04 * rng.next()) * l;
            (px0, py0) = p.on_ax(u3, v3);
            tr = trend1;
            follow = Some((ax_bend, u3));
            ovoid = rng.next() < 0.3;
        }
        let mut hh = if q == 0 && i == 0 {
            1.0
        } else if q == 0 {
            0.6 + 0.35 * rng.next()
        } else {
            0.35 + 0.6 * rng.next()
        };
        if setting == Setting::Stable {
            ovoid = rng.next() < 0.7;
            hh *= 0.35;
        }
        let ang = tr + (rng.next() - 0.5) * 0.25;
        let a = if ovoid { len * 0.5 } else { len };
        let b = if ovoid {
            len * (0.32 + 0.2 * rng.next())
        } else {
            len * (0.12 + 0.1 * rng.next())
        };
        let age = match belt_age {
            Some(a) => spread_age(a, 0.85, rng.next()),
            None => spread_age(base_age, 1.0, rng.next()),
        };
        if follow.is_none() && r_tr < 0.65 {
            follow = Some((ax_bend, p.along_ax(px0, py0)));
        }
        let turn = follow.map_or(0.0, |(bd, u)| bd.turn(u));
        let ang = ang + turn + (rng.next() - 0.5) * 0.6 * dv;
        let bend = if ovoid {
            Bend::default()
        } else {
            Bend {
                amp: a * (0.08 + 0.12 * rng.next()),
                wl: 0.6 * a,
                curv: (rng.next() - 0.5) * 0.6,
                len: a,
                seed: sd + 340.0 + q as f64,
            }
        };
        p.massifs.push(Massif {
            x: px0,
            y: py0,
            ang,
            a,
            b,
            h: hh,
            ov: ovoid,
            bend,
            age,
        });
    }
    // now and then a cordillera or twin highs (main province)
    if i == 0 && !p.belts.is_empty() && setting != Setting::Stable {
        let pick = rng.next();
        let bt = &p.belts[0];
        let len0 = p.massifs.first().map_or(0.3 * l, |m| m.a);
        if pick < 0.14 {
            if let Some(m0) = p.massifs.first_mut() {
                m0.h = 0.8;
            }
            let kk = 3 + (rng.next() * 3.0).floor() as usize;
            let mut add = Vec::new();
            for j in 0..kk {
                let u0 = ((j as f64 + 0.5) / kk as f64 - 0.5 + (rng.next() - 0.5) * 0.12) * bt.l;
                let v0 = (rng.next() - 0.5) * 0.6 * bt.w + bt.bend.at(u0);
                let a = (0.35 + 0.2 * rng.next()) * bt.l.min(l) / kk as f64;
                add.push(Massif {
                    x: bt.x + u0 * cos(bt.a) - v0 * sin(bt.a),
                    y: bt.y + u0 * sin(bt.a) + v0 * cos(bt.a),
                    ang: bt.a + bt.bend.turn(u0) + (rng.next() - 0.5) * 0.3,
                    a,
                    b: a * (0.25 + 0.15 * rng.next()),
                    h: 0.9 + 0.1 * rng.next(),
                    ov: false,
                    bend: Bend::default(),
                    age: bt.age,
                });
            }
            p.massifs.extend(add);
        } else if pick < 0.36 {
            let (fx, fy) = p.massifs.first().map_or((cx, cy), |m| (m.x, m.y));
            for _ in 0..60 {
                let u0 = (rng.next() - 0.5) * bt.l;
                let off = bt.bend.at(u0);
                let (x, y) = (
                    bt.x + u0 * cos(bt.a) - off * sin(bt.a),
                    bt.y + u0 * sin(bt.a) + off * cos(bt.a),
                );
                let inside = (0.1 * s..0.9 * s).contains(&x) && (0.1 * s..0.9 * s).contains(&y);
                if inside && hypot(x - fx, y - fy) >= (0.4 * s).min(0.4 * l) {
                    let m = Massif {
                        x,
                        y,
                        ang: bt.a + bt.bend.turn(u0) + (rng.next() - 0.5) * 0.3,
                        a: len0 * (0.8 + 0.3 * rng.next()),
                        b: len0 * (0.2 + 0.1 * rng.next()),
                        h: 0.95 + 0.05 * rng.next(),
                        ov: false,
                        bend: Bend::default(),
                        age: bt.age,
                    };
                    p.massifs.push(m);
                    break;
                }
            }
        }
    }

    // ---- a plateau beside the range, a dome around a rift, or a raised shield ----
    let chance = match setting {
        Setting::Collision => 0.55,
        Setting::Subduction => 0.5,
        Setting::Rift => 0.6,
        Setting::Stable => 0.35,
    };
    if rng.next() < chance {
        p.plateau = Some(Plateau {
            h: c.r.min(3.0) * (0.25 + 0.25 * rng.next()),
            depth: (0.15 + 0.25 * rng.next()) * l,
            len: (0.5 + 0.4 * rng.next()) * bs,
            side: match setting {
                Setting::Collision => -basin_side,
                _ => {
                    if ts >= 0.0 {
                        -1.0
                    } else {
                        1.0
                    }
                }
            },
        });
    }
    // ---- a fold belt beside a collision range ----
    if setting == Setting::Collision && rng.next() < 0.65 {
        p.fold = Some(Fold {
            c: 0.085 + 0.03 * rng.next(),
            w: 0.035 + 0.02 * rng.next(),
            lam: (0.03 * l).clamp(3.0, 12.0) * (0.8 + 0.4 * rng.next()),
            h: 0.18 + 0.1 * rng.next(),
        });
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_a_reads_province_lists() {
        use super::super::WorldSettings;
        let p =
            |a: &str| WorldSettings::parse(&format!("G6_S400_R3_T10_P900_CW_W1_A{a}_D0.6_Y0.5"));
        assert!(p("auto").unwrap().provinces.is_empty());
        let w = p("collision+random+rift").unwrap();
        assert_eq!(
            w.provinces,
            vec![Some(Setting::Collision), None, Some(Setting::Rift)]
        );
        assert_eq!(w.setting, Some(Setting::Collision));
        assert_eq!(p("random").unwrap().provinces, vec![None]);
        assert!(p("stable+stable+stable+stable+stable+stable+stable").is_err());
        assert!(p("collision+lava").is_err());
        // before G6, one setting only
        assert!(WorldSettings::parse("G5_S100_R3_T10_P900_CW_W1_Arift+stable_D0.6_Y0.5").is_err());
    }

    #[test]
    fn counts_follow_the_size() {
        assert_eq!(count_range(25.0), (1, 2));
        assert_eq!(count_range(100.0), (1, 2));
        assert_eq!(count_range(400.0), (2, 4));
        assert_eq!(count_range(1000.0), (4, 6));
        for s in [10.0, 50.0, 100.0, 200.0, 400.0, 700.0, 1000.0] {
            let (lo, hi) = count_range(s);
            assert!(lo >= 1 && hi <= 6 && lo <= hi, "{s}: {lo}..{hi}");
        }
    }
}
