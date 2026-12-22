//! Savanna (M1 2c-4f; landmark reference "Savanna: kopjes, inselberg, sand river, waterholes",
//! Atlas test sheet "savanna" ~1729). Hot lands with a dry season: seasonal sand rivers with a
//! wide sand bed and gallery forest (in `cover`), waterholes beside them with trampled ground
//! around (here, a detail-pass step), thorn trees and termite mounds (cover and drawing).
//! Kopjes and inselbergs are the tors and inselbergs of the landforms (2c-2).

use super::global::Global;
use super::js::{hypot, smoothc};
use super::noise::h2;
use super::rivers::RPoint;
use super::tile::{CELL_KM, CellOut, DRY, POND};

/// How much a place is savanna (0 to 1): hot (from 18 to 22 °C a year), with a dry season and
/// enough rain for grass and trees (from 450 to 650 mm), not so much that forest closes (to
/// 1200 to 1600 mm). `t0` the region's mean temperature, °C, `p` the rain, mm.
pub fn mask(t0: f64, p: f64) -> f64 {
    smoothc(18.0, 22.0, t0) * smoothc(450.0, 650.0, p) * smoothc(1600.0, 1200.0, p)
}

/// How far the place has the dry season a savanna needs, 0 to 1 (v8; before, taken for granted).
/// `warm`: the share of its rain in the warm half-year.
pub fn season(g: &Global, warm: f64) -> f64 {
    if g.version >= 8 {
        super::seasons::has_dry_season(warm)
    } else {
        1.0
    }
}

/// How far a savanna is of the dry kind, 0 to 1 (user, 15 Dec; limits Proposed): up to 850 mm
/// of rain the dry African one, with sand rivers, waterholes, thorn trees and termite mounds;
/// from 1150 mm the wet one at the jungle's foot, tall grass with round-crowned trees and groves,
/// its streams without sand beds.
pub fn dry_kind(p: f64) -> f64 {
    smoothc(1150.0, 850.0, p)
}

/// How far a place may open into the wet savanna's grass glades, 0 to 1 (user, 15 Dec: also on
/// high plateaus; limits Proposed): the rain of `mask`, in a region that is hot at sea level
/// (`sea_t`, °C, from 21 to 23), up to heights where the year still averages 14 to 16.5 °C.
pub fn glade_land(t0: f64, sea_t: f64, p: f64) -> f64 {
    smoothc(14.0, 16.5, t0) * smoothc(21.0, 23.0, sea_t) * smoothc(1600.0, 1200.0, p)
}

/// The flow (km² × m of runoff) a stream needs on top of the usual to run all year through the
/// savanna's long dry season, at its driest: rivers up to about 12 m wide there, about 9 m at
/// 1000 mm, are seasonal sand rivers (Proposed; a 6 m stream carries about 14).
pub const DRY_SEASON_NEED: f64 = 60.0;

/// The extra flow a stream needs to run all year here (see `DRY_SEASON_NEED`).
pub fn dry_season_need(t0: f64, p: f64) -> f64 {
    DRY_SEASON_NEED * mask(t0, p) * smoothc(1300.0, 700.0, p)
}

/// The least width of a sand river (a seasonal stream with a sand bed), m.
pub const SAND_RIVER_W: f64 = 0.6;

/// A waterhole candidate: distance to its square's point (km), river point, river direction.
type Candidate = (f64, f64, f64, f64, f64);

/// One waterhole a lattice square at most, km (Atlas: four along a sheet's river).
const HOLE_LATTICE: f64 = 1.6;

/// Waterholes: hollows beside the sand rivers that keep water into the dry season (Atlas
/// ~1736: 190 m off the river, an ellipse), one at most in each 1.6 km lattice square, at the
/// river point nearest a point drawn in that square (so neighbouring sheets agree); a ring of
/// trampled bare ground around each.
pub fn waterholes(
    g: &Global,
    cells: &mut [CellOut],
    blk: super::detail::Area,
    streams: &[Vec<RPoint>],
    sd: f64,
) {
    let super::detail::Area { cx0, cy0, nx, ny } = blk;
    let gk = g.m / 1000.0;
    let clim = |x: f64, y: f64| {
        let (fx, fy) = (x / gk - 0.5, y / gk - 0.5);
        (
            super::cover::lin(&g.t, g.n, fx, fy),
            super::cover::lin(&g.p_eff, g.n, fx, fy),
            season(g, super::cover::lin(&g.warm, g.n, fx, fy)),
        )
    };
    // candidates by lattice square: (distance to its point, x, y, direction x, y)
    let mut best: std::collections::HashMap<(i64, i64), Candidate> =
        std::collections::HashMap::new();
    for l in streams {
        for i in 1..l.len().saturating_sub(1) {
            let p = l[i];
            if !p.intermittent() || p.w < SAND_RIVER_W {
                continue;
            }
            let (t, pr, dry) = clim(p.x, p.y);
            if mask(t, pr) * dry < 0.5 || dry_kind(pr) < 0.5 {
                continue;
            }
            let (a, b) = (l[i - 1], l[i + 1]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let dl = hypot(dx, dy).max(1e-9);
            let key = (
                (p.x / HOLE_LATTICE).floor() as i64,
                (p.y / HOLE_LATTICE).floor() as i64,
            );
            let (kx, ky) = (key.0 as f64, key.1 as f64);
            let tx = (kx + 0.15 + 0.7 * h2(kx, ky, sd + 1650.0)) * HOLE_LATTICE;
            let ty = (ky + 0.15 + 0.7 * h2(kx, ky, sd + 1651.0)) * HOLE_LATTICE;
            let d = hypot(p.x - tx, p.y - ty);
            if best.get(&key).is_none_or(|b| d < b.0) {
                best.insert(key, (d, p.x, p.y, dx / dl, dy / dl));
            }
        }
    }
    let mut keys: Vec<_> = best.keys().copied().collect();
    keys.sort_unstable();
    for key in keys {
        let (d, px, py, ux, uy) = best[&key];
        if d > 0.8 {
            continue;
        }
        let (kx, ky) = (key.0 as f64, key.1 as f64);
        let side = if h2(kx, ky, sd + 1652.0) < 0.5 {
            1.0
        } else {
            -1.0
        };
        let off = 0.12 + 0.08 * h2(kx, ky, sd + 1653.0);
        let (hx, hy) = (px - uy * off * side, py + ux * off * side);
        let ra = 0.025 + 0.02 * h2(kx, ky, sd + 1654.0);
        let rb = ra * 0.65;
        let ring = 0.035;
        let reach = ra + ring;
        let (ci0, cj0) = (
            ((hx - reach) / CELL_KM).floor() as i64 - cx0 as i64,
            ((hy - reach) / CELL_KM).floor() as i64 - cy0 as i64,
        );
        let (ci1, cj1) = (
            ((hx + reach) / CELL_KM).ceil() as i64 - cx0 as i64,
            ((hy + reach) / CELL_KM).ceil() as i64 - cy0 as i64,
        );
        if ci0 < 0 || cj0 < 0 || ci1 >= nx as i64 || cj1 >= ny as i64 {
            continue;
        }
        let idx = |i: i64, j: i64| j as usize * nx + i as usize;
        // the ellipse's own coordinates: q < 1 inside
        let q_at = |i: i64, j: i64| {
            let x = (cx0 as i64 + i) as f64 * CELL_KM + CELL_KM / 2.0 - hx;
            let y = (cy0 as i64 + j) as f64 * CELL_KM + CELL_KM / 2.0 - hy;
            let (u, v) = (x * ux + y * uy, -x * uy + y * ux);
            (hypot(u / ra, v / rb), hypot(x, y))
        };
        // only on open, dry, gentle ground, clear of other water
        let mut ok = true;
        let mut floor = f32::MAX;
        for j in cj0..=cj1 {
            for i in ci0..=ci1 {
                let (q, r) = q_at(i, j);
                let c = &cells[idx(i, j)];
                if r <= reach && (c.water != DRY || c.cliff || c.ice > 0) {
                    ok = false;
                }
                if q < 1.0 {
                    floor = floor.min(c.e);
                }
            }
        }
        if !ok || floor == f32::MAX {
            continue;
        }
        for j in cj0..=cj1 {
            for i in ci0..=ci1 {
                let (q, r) = q_at(i, j);
                let c = &mut cells[idx(i, j)];
                if q < 1.0 {
                    c.e = floor - (0.0015 * (1.0 - q * q)) as f32;
                    c.water = POND;
                } else if r <= reach {
                    c.trampled = true;
                }
            }
        }
    }
}
