//! Dissected mountains (review E10, user maps 13 Dec, Proposed): crystalline mountains that no
//! glacier shaped and that are not worn down, and old eroded volcanic ground, are packed
//! knife-edge spurs and V ravines, with no flat ground: ravines run down the slope at about
//! 450 m, smaller ones branch between them at about 170 m. Laid before the 20 m erosion, so the
//! streams gather in the ravines.

use super::global::{Global, cubic};
use super::js::{atan2, cos, hypot, sin, smoothc};
use super::landforms::Landforms;
use super::noise::{fbm, vn};
use super::{midmtn, units, v2};

const SEED: f64 = 3101.0;

/// Height to add (km: ravines cut, spurs raised) at (x, y), on ground of rock `rock`.
pub fn at(lf: &Landforms, g: &Global, x: f64, y: f64, rock: u8, sd: f64) -> f64 {
    // (limestone is never cut this way: its water sinks, its ledges follow the beds; user, 15 Dec)
    if rock != v2::CRYSTALLINE && rock != v2::VOLCANIC {
        return 0.0;
    }
    // the hard side of a front in dry country (A10)
    let front = g.fronts.read(&g.fronts.spurs, g, x, y);
    let gk = g.m / 1000.0;
    let n = g.n;
    let hgt = |u: f64, v: f64| cubic(&g.e, n, u / gk - 0.5, v / gk - 0.5);
    // the slope read over about 600 m: its direction steers the ravines
    let h = 0.3;
    let (ex, ey) = (
        (hgt(x + h, y) - hgt(x - h, y)) / (2.0 * h),
        (hgt(x, y + h) - hgt(x, y - h)) / (2.0 * h),
    );
    let sl = hypot(ex, ey);
    let relief = cubic(&g.relief, n, x / gk - 0.5, y / gk - 0.5);
    // mountains only (not glacial ground, ice or its old troughs), steep and high enough
    // (old volcanic rock in mountain country, not a young volcano's cone)
    let (steep, high) = (smoothc(0.12, 0.3, sl), smoothc(0.25, 0.55, relief));
    let mut k = if steep * high > 0.0 {
        g.units.share(units::MOUNTAIN, x, y) * steep * high
    } else {
        0.0
    };
    if k <= 0.0 && front <= 0.0 {
        return 0.0;
    }
    let (_, old) = lf.cold.ice_at(g, x, y);
    let bare = (1.0 - old) * smoothc(0.3, 1.0, lf.cold.ice_dist(g, x, y));
    k *= bare;
    // (worn crystalline massifs keep their rounded tops)
    let (worn, _) = midmtn::worn(lf, g, x, y, rock);
    k *= 1.0 - worn / 0.75;
    // regions of about 6 km are more or less cut, a few hardly at all
    k *= smoothc(0.15, 0.35, fbm(x / 6.0, y / 6.0, sd + SEED, 2));
    k = k.max(front * bare * smoothc(0.08, 0.2, sl));
    if k <= 0.0 {
        return 0.0;
    }
    // ravines run down the slope: rows of V ravines laid in twelve fixed directions, each
    // weighted by how well it lies along the slope here (fixed directions keep the rows the
    // same wherever they are read; a turning slope hands over from one row to the next,
    // where ravines join like branches)
    let a = atan2(ey, ex);
    let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
    let jungle = smoothc(18.0, 22.0, cubic(&g.t, n, fx, fy))
        * smoothc(1300.0, 1800.0, cubic(&g.p_eff, n, fx, fy));
    let (wx, wy) = (
        x + 0.06 * (fbm(x / 0.5, y / 0.5, sd + SEED + 1.0, 2) - 0.5),
        y + 0.06 * (fbm(x / 0.5, y / 0.5, sd + SEED + 4.0, 2) - 0.5),
    );
    let (mut main, mut side, mut trib, mut wsum) = (0.0, 0.0, 0.0, 0.0);
    for b in 0..12 {
        let th = b as f64 * std::f64::consts::PI / 12.0;
        let w = cos(a - th).abs().powi(150);
        if w < 1e-3 {
            continue;
        }
        let (ct, st) = (cos(th), sin(th));
        let (u, v) = (wx * ct + wy * st, -wx * st + wy * ct);
        // where a point lies across a row of ravines: 0 to 1 from crest to crest, the axis at 0.5
        let across = |sp: f64, s: f64, bend: f64| {
            let ph = super::noise::h2(b as f64, s, sd + SEED + 5.0);
            let f = v / sp + ph + bend * (vn(u / (3.0 * sp), v / sp, sd + s) - 0.5);
            f - f.floor()
        };
        // 0 on a ravine's axis, 1 on the crest between two: a V and a knife edge
        let row = |sp: f64, s: f64, bend: f64| (2.0 * across(sp, s, bend) - 1.0).abs();
        // (ravines start and stop along their row)
        let on = smoothc(0.3, 0.5, vn(u / 1.5, v / 0.45, sd + SEED + 6.0 + b as f64));
        // packed under rainforest; about twice as far apart elsewhere, in bigger arcs
        // (user, 14 Dec)
        if jungle > 0.0 {
            main += jungle * w * (1.0 - row(0.45, 7.0, 0.25)) * (0.4 + 0.6 * on);
            side += jungle * w * (1.0 - row(0.17, 8.0, 0.25));
        }
        if jungle < 1.0 {
            main += (1.0 - jungle) * w * (1.0 - row(0.9, 9.0, 0.5)) * (0.4 + 0.6 * on);
            side += (1.0 - jungle) * w * (1.0 - row(0.34, 10.0, 0.5));
        }
        if front > 0.0 {
            // a dry front's side ravines (A10): they run down from the spur's crest and join
            // the main ravine slantwise, like the branches of a tree
            let off = (across(0.9, 9.0, 0.5) - 0.5).abs() * 0.9;
            let up = u * cos(a - th).signum();
            let q = (up - 1.1 * off) / 0.36
                + 0.7 * (fbm(x / 0.45, y / 0.45, sd + SEED + 20.0, 2) - 0.5);
            trib += w * (1.0 - (2.0 * (q - q.floor()) - 1.0).abs());
        }
        wsum += w;
    }
    if wsum <= 0.0 {
        return 0.0;
    }
    let (main, side, trib) = (main / wsum, side / wsum, trib / wsum);
    // deep as the slope allows over half the spacing: knife-edge spurs between; the ground
    // is raised on the spurs as much as it is cut in the ravines, so the slope keeps its height
    let sl = sl.min(1.0);
    let d1 = (0.9 * sl * 0.22 * (1.0 + 0.9 * front)).min(0.15 + 0.06 * front);
    let d3 = front * (0.16 * sl).min(0.07);
    let d2 = (0.9 * sl * 0.085).min(0.05);
    k * (d1 * (0.5 - main)
        + d2 * (0.5 - side) * (1.0 - 0.6 * main) * (1.0 - 0.6 * front)
        + d3 * (0.5 - trib) * (1.0 - 0.5 * main))
}
