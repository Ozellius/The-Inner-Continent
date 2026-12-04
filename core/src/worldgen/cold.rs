//! Cold features (M1 step 2c-4a): today's glaciers with their moraines, cirques with tarns, and
//! the permafrost lowland's thaw lakes, drained basins, pingos and ice-wedge polygons.
//!
//! Design (detail sheet table, high mountains v25 to v27, permafrost v47 to v49): snow fields
//! where it is cold and snowy enough (shaded slopes and hollows hold more), tongues flowing
//! down the valleys, longer when more ice feeds them, with a smooth surface flat across; no
//! stream drawn on ice; moraines are rubble ridges just outside the lower tongue (lateral) and
//! around its end (terminal), 8 to 32 m high, breached by the meltwater stream. Cirques under
//! cold peaks, open to the north, with tarns in their floors. Thaw lakes on flat permafrost,
//! aligned on one axis, some drained with a pingo.
//!
//! Ported from the Atlas (`eLxy`, `iceFlux`, the glacier, cirque and `PFlakes` blocks), adapted
//! to the continent: the ice flux runs once per world on the 100 m pass, and each 20 m cell
//! reads the ice surface from the centreline points around it, so tiles stay seamless.
//!
//! Water first: rivers never move. Cirque bowls and basins only cut the ground; moraines,
//! basin banks and pingos raise it, and every river channel is cut after them (in `tile`), so
//! no stream is blocked. A tarn or thaw lake is kept clear of every stream and holds its water
//! behind a bank at least half a metre above it.

use super::global::{Global, cubic};
use super::js::{atan2, cos, hypot, sin, smoothc};
use super::landforms::stream_distance;
use super::noise::{fbm, h2};
use super::rivers::Network;

/// Basin kinds.
pub const TARN: u8 = 0;
pub const THAW: u8 = 1;
pub const DRAINED: u8 = 2;

/// A glacier centreline point (one per 100 m cell carrying enough ice).
pub struct Tongue {
    pub x: f64,
    pub y: f64,
    /// Ground under the ice, km; ice half-width and thickness, km; ice flux, km² of snowfield.
    pub z: f64,
    pub w: f64,
    pub th: f64,
    pub flux: f64,
    /// Below the snow line (the melting tongue: lateral moraines).
    pub melt: bool,
}

/// A glacier's end: the terminal moraine arc around it.
pub struct Snout {
    pub x: f64,
    pub y: f64,
    /// Downstream direction (unit), arc radius km, moraine height km.
    pub dx: f64,
    pub dy: f64,
    pub r: f64,
    pub h: f64,
}

/// A cirque: a bowl under a peak, open to the north.
pub struct Cirque {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    /// Peak height and floor height, km.
    pub pk: f64,
    pub fl: f64,
    pub id: f64,
}

/// A tarn, thaw lake or drained basin: an ellipse with a flat level.
pub struct Basin {
    pub kind: u8,
    pub x: f64,
    pub y: f64,
    /// Semi-axes km, angle of the long axis.
    pub a: f64,
    pub b: f64,
    pub ang: f64,
    /// Water level (or floor of a drained basin), km.
    pub level: f64,
    /// Pingo height km (0: none), drained basins only.
    pub pingo: f64,
}

pub struct Cold {
    pub tongues: Vec<Tongue>,
    pub snouts: Vec<Snout>,
    pub cirques: Vec<Cirque>,
    pub basins: Vec<Basin>,
    /// 100 m fields: hollowness (km, the smoothed ground above the ground) and facing (north
    /// positive, -1 to 1, 0 on flat ground).
    hol: Vec<f32>,
    asp: Vec<f32>,
    /// 100 m fields of the tongues: ice surface (the ground where there is none), how much
    /// of a tongue is there (0 to 1), its flux (km²) and how much of it melts (0 to 1).
    surf: Vec<f32>,
    iw: Vec<f32>,
    iflux: Vec<f32>,
    imelt: Vec<f32>,
    sd: f64,
    nt: usize,
    sindex: Vec<Vec<u32>>,
    cindex: Vec<Vec<u32>>,
    bindex: Vec<Vec<u32>>,
}

/// What the cold features give one cell.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CAt {
    /// The ground is raised to `lo` and cut to `hi`, km.
    pub lo: f64,
    pub hi: f64,
    /// 0 none, 1 glacier ice or firn, 2 icefall.
    pub ice: u8,
    /// Ice surface, km (on tongues; firn lies on the ground).
    pub surf: f64,
    /// On a moraine ridge (raised by more than 2 m).
    pub moraine: bool,
    /// In a tarn or thaw lake: its level.
    pub pond: Option<f64>,
    /// On a drained basin floor; on ice-wedge polygon ground.
    pub drained: bool,
    pub polygons: bool,
}

// ---- tunable values (Proposed, Claude, 4 Dec) ----
/// Ice flux a centreline needs to carry a tongue, km² of snowfield.
const IMIN: f64 = 0.04;
/// Melt per 100 m of flow line, per °C above the snow line, km² (scaled by the flux).
const MELT: f64 = 0.006;

fn field(g: &Global, v: &[f32], x: f64, y: f64) -> f64 {
    let n = g.n;
    let gk = g.m / 1000.0;
    let fx = (x / gk - 0.5).clamp(0.0, n as f64 - 1.0);
    let fy = (y / gk - 0.5).clamp(0.0, n as f64 - 1.0);
    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
    let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
    let a = f64::from(v[y0 * n + x0]) * (1.0 - tx) + f64::from(v[y0 * n + x1]) * tx;
    let b = f64::from(v[y1 * n + x0]) * (1.0 - tx) + f64::from(v[y1 * n + x1]) * tx;
    a * (1.0 - ty) + b * ty
}

fn height(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    cubic(&g.e, g.n, x / gk - 0.5, y / gk - 0.5)
}

fn grad(g: &Global, x: f64, y: f64, h: f64) -> (f64, f64) {
    (
        (height(g, x + h, y) - height(g, x - h, y)) / (2.0 * h),
        (height(g, x, y + h) - height(g, x, y - h)) / (2.0 * h),
    )
}

fn cell_of(g: &Global, x: f64, y: f64) -> usize {
    let gk = g.m / 1000.0;
    let i = ((x / gk).max(0.0) as usize).min(g.n - 1);
    let j = ((y / gk).max(0.0) as usize).min(g.n - 1);
    j * g.n + i
}

fn water_near(g: &Global, x: f64, y: f64, r: f64) -> bool {
    let mut hit = false;
    for a in 0..8 {
        let t = a as f64 * std::f64::consts::FRAC_PI_4;
        for rr in [0.0, r * 0.5, r] {
            let k = cell_of(g, x + rr * cos(t), y + rr * sin(t));
            hit |= g.sea[k] != 0 || g.lake[k] != 0;
        }
    }
    hit
}

/// Cold lowland, 0 to 1 (prototype `pfLow`): cold country with little relief.
fn lowland(g: &Global, x: f64, y: f64) -> f64 {
    smoothc(-1.5, -5.0, field(g, &g.t, x, y)) * smoothc(0.6, 0.25, field(g, &g.relief, x, y))
}

/// Mean temperature at height e, °C.
fn temp(g: &Global, x: f64, y: f64, e: f64) -> f64 {
    field(g, &g.t, x, y) - 6.5 * (e - field(g, &g.t_at, x, y))
}

fn mark(index: &mut [Vec<u32>], nt: usize, q: u32, b: [f64; 4]) {
    let c = |v: f64| (v.max(0.0) as usize).min(nt - 1);
    for tj in c(b[1])..=c(b[3]) {
        for ti in c(b[0])..=c(b[2]) {
            index[tj * nt + ti].push(q);
        }
    }
}

impl Cold {
    pub fn none(nt: usize) -> Cold {
        Cold {
            tongues: Vec::new(),
            snouts: Vec::new(),
            cirques: Vec::new(),
            basins: Vec::new(),
            hol: Vec::new(),
            asp: Vec::new(),
            surf: Vec::new(),
            iw: Vec::new(),
            iflux: Vec::new(),
            imelt: Vec::new(),
            sd: 0.0,
            nt,
            sindex: vec![Vec::new(); nt * nt],
            cindex: vec![Vec::new(); nt * nt],
            bindex: vec![Vec::new(); nt * nt],
        }
    }

    fn tile(&self, x: f64, y: f64) -> usize {
        let ti = (x.max(0.0) as usize).min(self.nt - 1);
        let tj = (y.max(0.0) as usize).min(self.nt - 1);
        tj * self.nt + ti
    }

    /// The snow line's lead at a point: positive where snow outlasts the summer (°C).
    fn deficit(&self, g: &Global, x: f64, y: f64, e: f64) -> f64 {
        if self.hol.is_empty() {
            return -99.0;
        }
        let p = field(g, &g.p, x, y);
        // prototype eLxy: -4.5 °C, far colder on cold lowlands (no glaciers on continental
        // plains), colder in dry lands, warmer on shaded slopes, a broad regional swing
        let line = -4.5 - 14.0 * lowland(g, x, y) - 5.0 * smoothc(1500.0, 300.0, p)
            + 1.1 * field(g, &self.asp, x, y)
            + 3.6 * (fbm(x / 2.1, y / 2.1, self.sd + 801.0, 2) - 0.5);
        // hollows hold more snow
        let hol = (field(g, &self.hol, x, y) / 0.03).clamp(-0.6, 1.0);
        line + 2.0 * hol - temp(g, x, y, e)
    }

    /// Glacier area, km², counted on the 100 m grid of tongues and an estimate of firn.
    pub fn counts(&self) -> [usize; 6] {
        let tarns = self.basins.iter().filter(|b| b.kind == TARN).count();
        let thaw = self.basins.iter().filter(|b| b.kind == THAW).count();
        let dr = self.basins.iter().filter(|b| b.kind == DRAINED).count();
        let pingos = self.basins.iter().filter(|b| b.pingo > 0.0).count();
        [
            self.snouts.len(),
            self.cirques.len(),
            tarns,
            thaw,
            dr,
            pingos,
        ]
    }
}

/// Builds the cold features of a world.
pub fn build(g: &Global, net: &Network, sd: f64) -> Cold {
    let n = g.n;
    let gk = g.m / 1000.0;
    let size = n as f64 * gk;
    let nt = size.ceil() as usize;
    let mut c = Cold::none(nt);
    c.sd = sd;
    // ---- 100 m fields: hollowness and facing ----
    let box_blur = |v: &[f64], r: usize| -> Vec<f64> {
        let mut a = vec![0f64; n * n];
        for j in 0..n {
            for i in 0..n {
                let (mut s, mut w) = (0.0, 0.0);
                for b in j.saturating_sub(r)..=(j + r).min(n - 1) {
                    for q in i.saturating_sub(r)..=(i + r).min(n - 1) {
                        s += v[b * n + q];
                        w += 1.0;
                    }
                }
                a[j * n + i] = s / w;
            }
        }
        a
    };
    let e64: Vec<f64> = g.e.iter().map(|&v| f64::from(v)).collect();
    let bl = box_blur(&box_blur(&e64, 2), 2);
    c.hol = (0..n * n).map(|k| (bl[k] - e64[k]) as f32).collect();
    c.asp = (0..n * n)
        .map(|k| {
            let (i, j) = (k % n, k / n);
            let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
            let (ex, ey) = grad(g, x, y, 0.15);
            let s = hypot(ex, ey);
            if s < 1e-9 {
                0.0
            } else {
                (ey / s * smoothc(0.06, 0.3, s)) as f32
            }
        })
        .collect();

    // ---- today's glaciers: the ice flux down the drainage, from the highest cell ----
    let cell_a = gk * gk;
    let mut order: Vec<usize> = (0..n * n).filter(|&k| g.sea[k] == 0).collect();
    order.sort_by(|&a, &b| g.e[b].total_cmp(&g.e[a]).then(a.cmp(&b)));
    let mut flux = vec![0f64; n * n];
    let mut def = vec![0f64; n * n];
    let mut peak = vec![0f64; n * n]; // largest flux upstream
    for &k in &order {
        let (x, y) = (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
        let d = c.deficit(g, x, y, e64[k]);
        def[k] = d;
        if d > 0.0 {
            let (ex, ey) = grad(g, x, y, 0.1);
            let steep = hypot(ex, ey);
            flux[k] += cell_a * (d / 2.0).min(1.0) * (1.0 + 0.5 * smoothc(0.0, 0.5, 0.6 - steep));
        } else {
            flux[k] += d * MELT * (2.0 + 3.0 * flux[k].max(0.0).powf(0.4));
        }
        flux[k] = flux[k].max(0.0);
        peak[k] = peak[k].max(flux[k]);
        let dn = g.down[k];
        if dn >= 0 && g.lake[k] == 0 {
            flux[dn as usize] += flux[k];
            peak[dn as usize] = peak[dn as usize].max(peak[k]);
        }
    }
    for &k in &order {
        let f = flux[k];
        if f < IMIN || g.lake[k] != 0 {
            continue;
        }
        let (x, y) = (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
        let w = (40.0 + 60.0 * f.powf(0.4)) / 1000.0;
        let th = (15.0 + 30.0 * f.powf(0.35)).min(150.0) / 1000.0 * smoothc(IMIN, 0.3, f);
        let q = c.tongues.len() as u32;
        c.tongues.push(Tongue {
            x,
            y,
            z: e64[k],
            w,
            th,
            flux: f,
            melt: def[k] < -0.3,
        });
        let _ = q;
        // a snout: the ice ends below this cell
        let dn = g.down[k];
        let ends = dn < 0 || flux[dn as usize] < IMIN || g.lake[dn as usize] != 0;
        if ends && peak[k] >= 0.25 && def[k] < 0.0 && dn >= 0 {
            let d = dn as usize;
            let (x2, y2) = (((d % n) as f64 + 0.5) * gk, ((d / n) as f64 + 0.5) * gk);
            let l = hypot(x2 - x, y2 - y).max(1e-9);
            let (dx, dy) = ((x2 - x) / l, (y2 - y) / l);
            let rr = w * 1.2;
            let h = (8.0 + 24.0 * smoothc(0.25, 5.0, peak[k])) / 1000.0;
            let q = c.snouts.len() as u32;
            c.snouts.push(Snout {
                x: x + dx * w * 0.4,
                y: y + dy * w * 0.4,
                dx,
                dy,
                r: rr,
                h,
            });
            let rb = rr * 1.6;
            mark(&mut c.sindex, nt, q, [x - rb, y - rb, x + rb, y + rb]);
        }
    }

    // the tongues as smooth 100 m fields: each centreline cell stamps its ice level (ground plus
    // thickness, slightly lower towards its edge) around it, the stamps are averaged, then
    // blurred so the ice reads as one body
    {
        let nn = n * n;
        let (mut sw, mut ww) = (vec![0f64; nn], vec![0f64; nn]);
        let (mut fl, mut ml) = (vec![0f64; nn], vec![0f64; nn]);
        for p in &c.tongues {
            let (ci, cj) = ((p.x / gk) as i64, (p.y / gk) as i64);
            let rr = 1.5 * p.w.max(0.75 * gk);
            let rc = (rr / gk).ceil() as i64;
            for dj in -rc..=rc {
                for di in -rc..=rc {
                    let (i, j) = (ci + di, cj + dj);
                    if i < 0 || j < 0 || i >= n as i64 || j >= n as i64 {
                        continue;
                    }
                    let u = hypot(di as f64, dj as f64) * gk / rr;
                    if u >= 1.0 {
                        continue;
                    }
                    let q = j as usize * n + i as usize;
                    let w = (1.0 - u * u).powi(2);
                    sw[q] += w * (p.z + p.th * (1.0 - 0.2 * u * u));
                    ww[q] += w;
                    fl[q] = fl[q].max(p.flux);
                    if p.melt {
                        ml[q] = ml[q].max(w);
                    }
                }
            }
        }
        let surf0: Vec<f64> = (0..nn)
            .map(|q| {
                if ww[q] > 0.0 {
                    (sw[q] / ww[q]).max(e64[q])
                } else {
                    e64[q]
                }
            })
            .collect();
        let iw0: Vec<f64> = ww.iter().map(|&w| w.min(1.0)).collect();
        c.surf = box_blur(&box_blur(&surf0, 1), 1)
            .iter()
            .map(|&v| v as f32)
            .collect();
        c.iw = box_blur(&iw0, 1).iter().map(|&v| v as f32).collect();
        c.iflux = box_blur(&fl, 1).iter().map(|&v| v as f32).collect();
        c.imelt = box_blur(&ml, 1).iter().map(|&v| v as f32).collect();
    }

    // ---- cirques under cold peaks, open to the north, with tarns ----
    let land = |x: f64, y: f64| x > 0.6 && y > 0.6 && x < size - 0.6 && y < size - 0.6;
    let rad = (0.8 / gk).round() as i64;
    let mut cand: Vec<(f64, usize)> = Vec::new();
    for j in 0..n as i64 {
        for i in 0..n as i64 {
            let k = (j as usize) * n + i as usize;
            if g.sea[k] != 0 || g.lake[k] != 0 {
                continue;
            }
            let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
            let tpk = temp(g, x, y, e64[k]);
            let k_c = smoothc(3.0, -1.0, tpk) * smoothc(0.3, 0.7, field(g, &g.relief, x, y));
            if k_c < 0.1 || !land(x, y) {
                continue;
            }
            let mut top = true;
            'p: for b in (j - rad).max(0)..=(j + rad).min(n as i64 - 1) {
                for a in (i - rad).max(0)..=(i + rad).min(n as i64 - 1) {
                    if g.e[b as usize * n + a as usize] > g.e[k] {
                        top = false;
                        break 'p;
                    }
                }
            }
            if top {
                cand.push((k_c, k));
            }
        }
    }
    for (k_c, k) in cand {
        let (px, py) = (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
        let id = c.cirques.len() as f64;
        let hh = h2(px * 7.1, py * 3.3, sd + 810.0);
        if hh > 0.3 + 0.7 * k_c {
            continue;
        }
        let r = 0.3 + 0.25 * h2(px, py, sd + 811.0);
        let cx = px + (h2(px, py, sd + 812.0) - 0.5) * 0.15;
        let cy = py - r * 0.75;
        let relief = field(g, &g.relief, px, py);
        let pk = e64[k];
        // the bowl opens to the north: its floor is never below the lowest ground of its
        // northern lip, so it drains out that way and is not a pit
        let mut lip = f64::MAX;
        for s in 0..9 {
            let t = -std::f64::consts::PI * (0.15 + 0.7 * s as f64 / 8.0);
            lip = lip.min(height(
                g,
                cx + 1.3 * r * cos(t),
                cy + 1.3 * r * 0.55f64.recip() * sin(t),
            ));
        }
        let fl = (pk - relief * 0.4 * k_c).max(lip + 0.004);
        if pk - fl < 0.08 || pk - lip < 0.15 {
            continue;
        }
        if stream_distance(net, cx, cy, 1.0) < r * 1.3
            || water_near(g, cx, cy, r * 1.3)
            || c.cirques
                .iter()
                .any(|o| hypot(o.x - cx, o.y - cy) < o.r + r)
        {
            continue;
        }
        let q = c.cirques.len() as u32;
        c.cirques.push(Cirque {
            x: cx,
            y: cy,
            r,
            pk,
            fl,
            id,
        });
        let rb = r * 2.0;
        mark(&mut c.cindex, nt, q, [cx - rb, cy - rb, cx + rb, cy + rb]);
        // a tarn in the floor, below the lowest point of its rim
        let ci = c.cirques.last().unwrap();
        let (tx, ty) = (cx, cy + r * 0.1);
        let a = r * 0.28 * (1.0 + 0.4 * h2(px, py, sd + 813.0));
        let b = r * 0.2;
        let ang = h2(px, py, sd + 814.0) * std::f64::consts::PI;
        let mut rim = f64::MAX;
        for s in 0..16 {
            let t = s as f64 / 16.0 * std::f64::consts::TAU;
            let (u, v) = (1.1 * a * cos(t), 1.1 * b * sin(t));
            let (x, y) = (
                tx + u * cos(ang) - v * sin(ang),
                ty + u * sin(ang) + v * cos(ang),
            );
            let e0 = height(g, x, y);
            rim = rim.min(cut(bowl(ci, x, y, sd), e0));
        }
        // a cirque still holding ice has no tarn
        let level = rim - 0.0008;
        if at(&c, g, tx, ty, level).ice > 0 || at(&c, g, tx, ty, height(g, tx, ty)).ice > 0 {
            continue;
        }
        let q = c.basins.len() as u32;
        c.basins.push(Basin {
            kind: TARN,
            x: tx,
            y: ty,
            a,
            b,
            ang,
            level,
            pingo: 0.0,
        });
        let rb = a * 1.5;
        mark(&mut c.bindex, nt, q, [tx - rb, ty - rb, tx + rb, ty + rb]);
    }

    // ---- thaw lakes on flat permafrost, aligned on one axis; some drained, with pingos ----
    let axis = h2(1.0, 2.0, sd + 820.0) * std::f64::consts::PI;
    let l = 0.45;
    let m = (size / l).ceil() as i64;
    for q in 0..m * m {
        let (i, j) = ((q % m) as f64, (q / m) as f64);
        let x = (i + h2(i, j, sd + 821.0)) * l;
        let y = (j + h2(i, j, sd + 822.0)) * l;
        if !land(x, y) {
            continue;
        }
        let pf = smoothc(-1.5, -5.0, temp(g, x, y, height(g, x, y)))
            * smoothc(0.6, 0.25, field(g, &g.relief, x, y));
        let (ex, ey) = grad(g, x, y, 0.1);
        if pf < 0.4 || hypot(ex, ey) > 0.02 || h2(i, j, sd + 823.0) > 0.6 * pf {
            continue;
        }
        let hs = h2(i, j, sd + 824.0);
        let a = 0.06 + 0.2 * hs * hs;
        let b = a * (0.45 + 0.25 * h2(i, j, sd + 825.0));
        let ang = axis + 0.3 * (h2(i, j, sd + 826.0) - 0.5);
        if stream_distance(net, x, y, 1.0) < 0.04 + 1.0 * a
            || water_near(g, x, y, a + 0.12)
            || c.basins
                .iter()
                .rev()
                .take(400)
                .any(|o| hypot(o.x - x, o.y - y) < 1.1 * (o.a + a))
        {
            continue;
        }
        let mut rim = f64::MAX;
        for s in 0..16 {
            let t = s as f64 / 16.0 * std::f64::consts::TAU;
            let (u, v) = (1.15 * a * cos(t), 1.15 * b * sin(t));
            rim = rim.min(height(
                g,
                x + u * cos(ang) - v * sin(ang),
                y + u * sin(ang) + v * cos(ang),
            ));
        }
        let drained = h2(i, j, sd + 827.0) < 0.35;
        let pingo = if drained && h2(i, j, sd + 828.0) < 0.45 {
            (10.0 + 25.0 * h2(i, j, sd + 829.0)) / 1000.0
        } else {
            0.0
        };
        let q = c.basins.len() as u32;
        c.basins.push(Basin {
            kind: if drained { DRAINED } else { THAW },
            x,
            y,
            a,
            b,
            ang,
            level: rim - 0.0008,
            pingo,
        });
        let rb = a * 1.5;
        mark(&mut c.bindex, nt, q, [x - rb, y - rb, x + rb, y + rb]);
    }
    c
}

/// A cirque's bowl surface at a point, km, and how fully it replaces the ground (it fades out
/// at the rim); None outside it.
fn bowl(ci: &Cirque, x: f64, y: f64, sd: f64) -> Option<(f64, f64)> {
    let (dx, dy) = (x - ci.x, y - ci.y);
    if dx.abs() > ci.r * 1.5 || dy.abs() > ci.r * 2.4 {
        return None;
    }
    // stretched to the north (open side), a wavy rim
    let d = hypot(dx, if dy < 0.0 { dy * 0.55 } else { dy }) / ci.r
        * (1.0
            + 0.45 * (fbm(atan2(dy, dx) * 1.6 + ci.id, 3.0, sd + 830.0, 3) - 0.5)
            + 0.2 * (fbm(x / 0.09, y / 0.09, sd + 831.0, 2) - 0.5));
    if d > 1.25 {
        return None;
    }
    let tg = ci.fl
        + (ci.pk - ci.fl) * d.powf(2.4)
        + 0.008 * (fbm(x / 0.1, y / 0.1, sd + 832.0, 2) - 0.5);
    Some((tg, smoothc(1.25, 0.95, d)))
}

/// The ground e cut by a bowl.
fn cut(b: Option<(f64, f64)>, e: f64) -> f64 {
    match b {
        Some((tg, k)) if tg < e => e + (tg - e) * k,
        _ => e,
    }
}

/// The cold features at a point with ground height e (km, after the valleys).
pub fn at(c: &Cold, g: &Global, x: f64, y: f64, e: f64) -> CAt {
    let mut o = CAt {
        lo: f64::MIN,
        hi: f64::MAX,
        surf: f64::MIN,
        ..CAt::default()
    };
    if c.hol.is_empty() {
        return o;
    }
    let t = c.tile(x, y);
    // cirque bowls cut the ground
    for &q in &c.cindex[t] {
        let ci = &c.cirques[q as usize];
        o.hi = o.hi.min(cut(bowl(ci, x, y, c.sd), e));
    }
    let e1 = e.min(o.hi);
    // tarns and thaw lakes: water inside, a bank around; drained floors and pingos
    for &q in &c.bindex[t] {
        let b = &c.basins[q as usize];
        let (dx, dy) = (x - b.x, y - b.y);
        let u = (dx * cos(b.ang) + dy * sin(b.ang)) / b.a;
        let v = (-dx * sin(b.ang) + dy * cos(b.ang)) / b.b;
        let wob = if b.kind == TARN { 0.15 } else { 0.1 };
        let d = hypot(u, v) * (1.0 + wob * (fbm(x / 0.04, y / 0.04, c.sd + 840.0, 2) - 0.5));
        if d < 1.0 {
            if b.kind == DRAINED {
                o.hi = o.hi.min(b.level + 0.0003);
                o.drained = true;
                if b.pingo > 0.0 {
                    let rp = (0.03 + 0.4 * b.pingo).min(b.b * 0.8);
                    let dp = hypot(dx, dy) / rp;
                    if dp < 1.0 {
                        // a mound with a small crater on top
                        let s = (1.0 - dp * dp).powf(1.3) - 0.15 * smoothc(0.25, 0.0, dp);
                        o.lo = o.lo.max(b.level + b.pingo * s);
                    }
                }
            } else {
                o.pond = Some(b.level);
                o.hi = o.hi.min(b.level - 0.002 * (1.0 - d * d));
            }
        } else if d < 1.4 {
            o.lo = o.lo.max(b.level + 0.0005 + 0.0015 * smoothc(1.0, 1.4, d));
        }
    }
    // glacier tongues: the smooth ice surface of the 100 m fields; the ice laps up the valley
    // walls to where the ground rises above it and thins to nothing at its edge
    let gk = g.m / 1000.0;
    let surf = cubic(&c.surf, g.n, x / gk - 0.5, y / gk - 0.5);
    let iw = field(g, &c.iw, x, y);
    let thick = (surf - e1).max(0.0) * smoothc(0.03, 0.25, iw);
    if thick > 0.0005 {
        o.surf = e1 + thick;
        o.ice = 1;
        o.lo = o.lo.max(o.surf);
        let (ex, ey) = grad(g, x, y, 0.06);
        if hypot(ex, ey) > 0.9 && field(g, &c.iflux, x, y) > 0.3 {
            o.ice = 2;
        }
    } else {
        // lateral moraines: a rubble ridge along the edge of the melting tongue
        let melt = field(g, &c.imelt, x, y);
        if melt > 0.05 && iw > 0.01 {
            let above = e1 - surf;
            if above > -0.002 && above < 0.02 {
                let h = (6.0 + 18.0 * smoothc(0.05, 3.0, field(g, &c.iflux, x, y))) / 1000.0;
                let bump = smoothc(0.02, 0.004, above) * smoothc(0.05, 0.25, melt);
                o.lo = o.lo.max(e1 + h * bump);
            }
        }
        // terminal moraines around snouts
        for &q in &c.sindex[t] {
            let s = &c.snouts[q as usize];
            let (dx, dy) = (x - s.x, y - s.y);
            let along = dx * s.dx + dy * s.dy;
            let d = hypot(dx, dy);
            if along < -0.3 * s.r || d > s.r * 1.6 {
                continue;
            }
            let bump = smoothc(0.3 * s.r, 0.0, (d - s.r * 1.15).abs());
            if bump > 0.0 {
                o.lo = o.lo.max(e1 + s.h * bump);
            }
        }
        // firn and snow fields where the snow outlasts the summer (not on steep rock)
        let tt = temp(g, x, y, e1);
        if tt < 4.0 {
            let dd = c.deficit(g, x, y, e1);
            if dd > 0.0 {
                let (ex, ey) = grad(g, x, y, 0.04);
                let s = hypot(ex, ey);
                let asp = field(g, &c.asp, x, y).max(0.0);
                if s < 0.6 + 0.55 * smoothc(0.0, 8.0, dd) + 0.4 * asp * smoothc(0.5, 3.0, dd) {
                    o.ice = 1;
                }
            }
        }
    }
    if o.ice == 0 && o.lo > e1 + 0.002 && !o.drained && o.pond.is_none() {
        o.moraine = true;
    }
    // ice-wedge polygons on flat permafrost (and drained floors)
    if o.ice == 0 && o.pond.is_none() {
        let pf = lowland(g, x, y) * smoothc(-1.0, -3.0, temp(g, x, y, e1));
        if pf > 0.4 {
            let (ex, ey) = grad(g, x, y, 0.05);
            if hypot(ex, ey) < 0.04 && (o.drained || fbm(x / 0.4, y / 0.4, c.sd + 850.0, 3) > 0.42)
            {
                o.polygons = true;
            }
        }
    }
    o
}
