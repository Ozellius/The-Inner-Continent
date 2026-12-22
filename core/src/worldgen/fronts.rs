//! Hard-to-soft fronts in dry country (review A10, user maps 13 Dec, Proposed): where hard rock
//! stands above soft beds, the hard range is cut into spurs and ends on a short break in slope,
//! and the soft ground at its foot is a smooth piedmont. Read by the 20 m pass only (the 100 m
//! heights stay as validated): `low` is how far the ground is brought down around the contact,
//! which gathers the fall of the slope into the last 300 m of the hard rock.

use super::detail::{box_blur, chamfer};
use super::global::Global;
use super::js::smoothc;
use super::noise::fbm;
use super::tile::CELL_KM;
use super::v2;

const SEED: f64 = 3380.0;
/// How far the piedmont reaches from the contact, km.
const FOOT: f64 = 1.3;
/// How far into the hard rock the steep front reaches, km.
const WALL: f64 = 0.3;

/// The fronts at the 100 m cells (empty: no front anywhere).
#[derive(serde::Serialize, serde::Deserialize, Clone, Default)]
pub struct Fronts {
    /// How far the ground is lowered, km.
    pub low: Vec<f32>,
    /// How strongly the hard rock is cut into spurs, 0 to 1.
    pub spurs: Vec<f32>,
    /// How much of a piedmont the ground is, 0 to 1.
    pub foot: Vec<f32>,
}

impl Fronts {
    /// A grid read at (x, y) km, 0 where there is no front.
    pub fn read(&self, v: &[f32], g: &Global, x: f64, y: f64) -> f64 {
        if v.is_empty() {
            return 0.0;
        }
        let gk = g.m / 1000.0;
        super::cover::lin(v, g.n, x / gk - 0.5, y / gk - 0.5)
    }
}

pub fn build(g: &Global, sd: f64) -> Fronts {
    let n = g.n;
    let nn = n * n;
    let gk = g.m / 1000.0;
    let land = |k: usize| g.sea[k] == 0;
    let is = |f: &dyn Fn(usize) -> bool| -> Vec<f64> {
        (0..nn).map(|k| f64::from(u8::from(f(k)))).collect()
    };
    let blur = |v: &[f64], r: usize| box_blur(&box_blur(v, n, n, r), n, n, r);
    let soft = is(&|k| land(k) && g.lith[k] == v2::SOFT);
    let hard = is(&|k| land(k) && g.lith[k] != v2::SOFT);
    if soft.iter().all(|&v| v == 0.0) || hard.iter().all(|&v| v == 0.0) {
        return Fronts::default();
    }
    // how much of the hard rock around is limestone
    let lime: Vec<f64> = {
        let v = blur(&is(&|k| land(k) && g.lith[k] == v2::LIMESTONE), 5);
        let h = blur(&hard, 5);
        v.iter()
            .zip(&h)
            .map(|(v, h)| (v / h.max(0.02)).min(1.0))
            .collect()
    };
    // the contact, simplified over about 500 m: one line, not a scatter of patches
    let (ss, hs) = (blur(&soft, 2), blur(&hard, 2));
    let on_soft: Vec<bool> = (0..nn).map(|k| ss[k] >= hs[k]).collect();
    // means over about 1.3 km on each side: the heights, and the slope of the soft ground
    let slope: Vec<f64> = (0..nn)
        .map(|k| {
            let (i, j) = (k % n, k / n);
            let (a, b) = (i.saturating_sub(1), (i + 1).min(n - 1));
            let (c, d) = (j.saturating_sub(1), (j + 1).min(n - 1));
            let e = |i: usize, j: usize| f64::from(g.e[j * n + i]).max(0.0);
            ((e(b, j) - e(a, j)) / ((b - a) as f64 * gk))
                .hypot((e(i, d) - e(i, c)) / ((d - c) as f64 * gk))
        })
        .collect();
    let mean = |m: &[f64], v: &dyn Fn(usize) -> f64| -> Vec<f64> {
        let a: Vec<f64> = (0..nn).map(|k| m[k] * v(k)).collect();
        let (a, b) = (blur(&a, 6), blur(m, 6));
        a.iter().zip(&b).map(|(a, b)| a / b.max(0.02)).collect()
    };
    let zh = mean(&hard, &|k| f64::from(g.e[k]));
    let zs = mean(&soft, &|k| f64::from(g.e[k]));
    let sl = mean(&soft, &|k| slope[k]);
    // at the contact: the front's strength, and how far its foot comes down
    let mut d = vec![1e9f64; nn];
    let (mut kv, mut dv) = (vec![0.0f64; nn], vec![0.0f64; nn]);
    for k in 0..nn {
        let (i, j) = (k % n, k / n);
        if i == 0 || j == 0 || i == n - 1 || j == n - 1 || !land(k) {
            continue;
        }
        let edge = [k - 1, k + 1, k - n, k + n]
            .iter()
            .any(|&q| on_soft[q] != on_soft[k]);
        if !edge {
            continue;
        }
        let (x, y) = ((i as f64 + 0.5) * gk, (j as f64 + 0.5) * gk);
        d[k] = 0.0;
        // dry, not frozen, no glacier's work, the hard rock clearly above the soft
        let ks = smoothc(650.0, 450.0, f64::from(g.p_eff[k]))
            * smoothc(-3.0, 1.0, f64::from(g.t[k]))
            * (1.0 - f64::from(g.glac[k]).clamp(0.0, 1.0))
            * smoothc(0.05, 0.14, zh[k] - zs[k])
            // (a few fronts stay blunt)
            * smoothc(0.28, 0.42, fbm(x / 7.0, y / 7.0, sd + SEED, 2));
        kv[k] = ks;
        dv[k] = ks * (FOOT * (sl[k] - 0.08) * 0.8).clamp(0.0, 0.13);
    }
    // (chamfer counts in 20 m cells)
    let km = gk / CELL_KM;
    let mut d2 = d.clone();
    chamfer(&mut d, &mut kv, n, n);
    chamfer(&mut d2, &mut dv, n, n);
    let (kv, dv) = (blur(&kv, 2), blur(&dv, 2));
    let mut out = Fronts {
        low: vec![0.0; nn],
        spurs: vec![0.0; nn],
        foot: vec![0.0; nn],
    };
    let mut low = vec![0.0f64; nn];
    for k in 0..nn {
        if !land(k) {
            continue;
        }
        let (x, y) = (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
        let s = d[k] * km * if on_soft[k] { -1.0 } else { 1.0 };
        // the front runs nearly straight in some places, deeply notched in others; a limestone
        // one stays clean, along its beds (user, 15 Dec)
        let notch = (0.15 + 0.95 * smoothc(0.35, 0.65, fbm(x / 6.0, y / 6.0, sd + SEED + 1.0, 2)))
            * (1.0 - 0.8 * lime[k]);
        let s = s + notch * (fbm(x / 0.9, y / 0.9, sd + SEED + 2.0, 4) - 0.5);
        // the piedmont is wide here and narrow there, never a band of one width
        let foot =
            FOOT * (0.4 + 1.2 * smoothc(0.3, 0.7, fbm(x / 1.9, y / 1.9, sd + SEED + 3.0, 2)));
        let w = if s < 0.0 {
            (1.0 + s / foot).max(0.0).powf(1.2)
        } else {
            (1.0 - s / WALL).max(0.0)
        };
        // never below the level of the river it drains to
        low[k] = (dv[k] * w).min(0.75 * f64::from(g.geo.hand_at(k)));
        out.spurs[k] = (kv[k] * smoothc(2.4, 1.4, s) * smoothc(-0.1, 0.15, s)) as f32;
        // the badlands' upper edge: frayed, with tongues that climb to the foot of the range
        // (user, 15 Dec: less geometrical)
        let fray = 1.3 * (fbm(x / 1.1, y / 1.1, sd + SEED + 4.0, 4) - 0.5);
        let tongue = smoothc(0.55, 0.64, fbm(x / 1.5, y / 1.5, sd + SEED + 5.0, 4));
        let t = s + fray;
        out.foot[k] =
            (kv[k] * smoothc(-foot - 0.25, -foot + 0.1, t) * smoothc(0.3, 0.1, s) * (1.0 - tongue))
                as f32;
    }
    out.low = box_blur(&low, n, n, 1).iter().map(|&v| v as f32).collect();
    out
}
