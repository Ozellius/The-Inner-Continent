//! What the explorer sees from where they stand (design: Viewshed, Real vision; a port of the
//! prototype's `walkView`): rays all round from eye height, the relief hides what lies behind
//! it, and plants dim the view below their height (density x dimming a metre). Only the ground
//! counts here, neither the light nor the weather: they shorten the distances afterwards.

use crate::atlas::{FAR_PER_KM, Far};
use crate::know::smooth;
use crate::mapdraw::Cover;
use crate::mapdraw::js::fbm;
use crate::sites::par::par_map;
use crate::sky::Sky;
use crate::testmap::PER_KM;
use crate::worldgen::climate::tree_line;
use crate::worldgen::cover::V_KRUMMHOLZ;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

/// Metres of a cell.
const CELL: f64 = 20.0;
/// Rays advance by this share of a cell.
const STEP: f64 = 0.5;

pub struct Seen {
    /// Each cell: 0 hidden, else how clearly it shows, 1 to 255 (255: nothing in between).
    pub clear: Vec<u8>,
    /// How much farther a cell seems than it is, so the zones of sight never form circles:
    /// 0 to 255 for x 0.75 to 1.25.
    pub stretch: Vec<u8>,
}

/// Mean height of the trees of each stand, m, by its row in `forest_stands.csv`: the middle of
/// each species' usual heights (`tree_heights.csv`), weighed by its share of the stand.
pub fn stand_heights(root: &Path) -> Result<Vec<f64>, String> {
    let mut tall = HashMap::new();
    for t in table(root, "sky/tree_heights.json")? {
        let (id, a, b) = (t["id"].as_str(), t["from"].as_f64(), t["to"].as_f64());
        let (Some(id), Some(a), Some(b)) = (id, a, b) else {
            return Err(format!("tree_heights.json: {t}"));
        };
        tall.insert(id.to_string(), (a + b) / 2.0);
    }
    table(root, "world/forest_stands.json")?
        .iter()
        .map(|s| {
            let (mut sum, mut all) = (0.0, 0.0);
            for part in s["species_mix"].as_str().unwrap_or("").split(';') {
                let Some((id, share)) = part.trim().split_once(':') else {
                    continue;
                };
                let share: f64 = share.parse().map_err(|_| format!("species mix: {part}"))?;
                let h = tall
                    .get(id)
                    .ok_or(format!("tree_heights.csv has no {id}"))?;
                sum += h * share;
                all += share;
            }
            Ok(if all > 0.0 { sum / all } else { 0.0 })
        })
        .collect()
}

/// The stand of the cold bogs (`forest_stands.csv`): its trees are stunted wherever it grows.
const BOG_STAND: &str = "bogspruce";

/// Mean height of the trees on each cell, m (0 without trees): their stand's, lower where they
/// are sparse, on a bog, and near the tree line (`warm`: the world's warmth at sea level, °C).
pub fn tree_heights(root: &Path, cv: &Cover, sky: &Sky, warm: f64) -> Result<Vec<f64>, String> {
    let (stands, grounds) = (
        stand_heights(root)?,
        table(root, "world/ground_types.json")?,
    );
    let row = |t: &[Value], id: &str| t.iter().position(|v| v["id"] == id);
    let bog = row(&grounds, "bog").ok_or("ground_types.csv has no bog")?;
    let names = table(root, "world/forest_stands.json")?;
    let bog_stand = row(&names, BOG_STAND).ok_or("forest_stands.csv has no bog stand")?;
    let line = tree_line(warm);
    let (low, full, wet) = (
        sky.rule("trees_at_line"),
        sky.rule("trees_full"),
        sky.rule("trees_on_bog"),
    );
    Ok((0..cv.n * cv.n)
        .map(|k| {
            if !crate::testmap::trees(cv.v[k]) {
                return 0.0;
            }
            let stand = cv.stand.as_ref().map_or(0, |s| s[k] as usize);
            let h = stands.get(stand).copied().unwrap_or(0.0);
            let sparse = (f64::from(cv.vd[k]) / 255.0 / 0.25).min(1.0);
            // (the crawling pines are the trees of the line itself)
            if cv.v[k] == V_KRUMMHOLZ {
                return h * sparse;
            }
            let cold = cv.temp.as_ref().map_or(1.0, |t| {
                let above = f64::from(t[k]) / 4.0 - 30.0 - line;
                low + (1.0 - low) * (above / full).clamp(0.0, 1.0)
            });
            let boggy = cv.g[k] as usize == bog || stand == bog_stand;
            h * sparse * if boggy { cold.min(wet) } else { cold }
        })
        .collect())
}

fn table(root: &Path, f: &str) -> Result<Vec<Value>, String> {
    let p = root.join("data/game").join(f);
    let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&s).map_err(|e| format!("{f}: {e}"))
}

/// Height (m) and dimming (a metre) of what stands on each cell, smoothed over about 60 m: a
/// forest is a zone, not single trees.
pub(crate) fn screens(
    root: &Path,
    cv: &Cover,
    trees: &[f64],
) -> Result<(Vec<f64>, Vec<f64>), String> {
    let rows = |f: &str, h: &str| -> Result<Vec<(f64, f64)>, String> {
        let num = |t: &Value, k: &str| t[k].as_f64().unwrap_or(0.0);
        Ok(table(root, f)?
            .iter()
            .map(|t| (num(t, h), num(t, "sight_dimming")))
            .collect())
    };
    let plants = rows("world/vegetation_types.json", "canopy")?;
    let grounds = rows("world/ground_types.json", "obstacle_height")?;
    let of = |t: &[(f64, f64)], k: u8| t.get(k as usize).copied().unwrap_or((0.0, 0.0));
    let (mut h, mut dim) = (Vec::new(), Vec::new());
    for k in 0..cv.n * cv.n {
        let d = f64::from(cv.vd[k]) / 255.0;
        let ((ch, cd), (gh, gd)) = (of(&plants, cv.v[k]), of(&grounds, cv.g[k]));
        let plants = if trees[k] > 0.0 {
            trees[k]
        } else {
            ch * (d / 0.25).min(1.0)
        };
        h.push(plants.max(gh));
        dim.push(cd * d + gd);
    }
    Ok((blur(&h, cv.n, 3), blur(&dim, cv.n, 3)))
}

/// Means over 3 x 3 cells, `times` over.
fn blur(v: &[f64], n: usize, times: usize) -> Vec<f64> {
    let mut a = v.to_vec();
    for _ in 0..times {
        let b = a.clone();
        for (k, o) in a.iter_mut().enumerate() {
            let (i, j) = (k % n, k / n);
            let (mut t, mut c) = (0.0, 0.0);
            for y in j.saturating_sub(1)..(j + 2).min(n) {
                for x in i.saturating_sub(1)..(i + 2).min(n) {
                    t += b[y * n + x];
                    c += 1.0;
                }
            }
            *o = t / c;
        }
    }
    a
}

/// What shows from the point `at`, km from the square's corner, up to `far` m away, over trees
/// of the heights `trees` (`tree_heights`).
pub fn from(
    root: &Path,
    cv: &Cover,
    trees: &[f64],
    at: (f64, f64),
    far: f64,
    eye: f64,
    most: f64,
) -> Result<Seen, String> {
    let (tall, dim) = screens(root, cv, trees)?;
    let km = |v: f64| v.round() as usize;
    let clear = look((cv.n, &cv.e, &tall, &dim), at, far, eye, most);
    Ok(Seen {
        clear,
        stretch: stretch(cv.n, (km(cv.x0), km(cv.y0))),
    })
}

/// `Seen::stretch`: the same from wherever one looks, on any square (its corner, km).
pub(crate) fn stretch(n: usize, (x0, y0): (usize, usize)) -> Vec<u8> {
    let at = |v: usize, o: usize| (o * PER_KM + v) as f64 / 14.0;
    let v = |k: usize| fbm(at(k % n, x0), at(k / n, y0), 4561.0, 3);
    (0..n * n)
        .map(|k| (v(k).clamp(0.0, 1.0) * 255.0) as u8)
        .collect()
}

/// `Seen::clear`, over a square of cells: its side, their heights (km), the height (m) of what stands
/// on them and its dimming (a metre). A line runs from the eye to each place: it shows when no
/// ground crosses the line, dimmed by the plants whose tops the line passes under.
pub(crate) fn look(
    (n, e, tall, dim): (usize, &[f32], &[f64], &[f64]),
    (x, y): (f64, f64),
    far: f64,
    eye: f64,
    most: f64,
) -> Vec<u8> {
    let (x0, y0) = (x * 1000.0 / CELL - 0.5, y * 1000.0 / CELL - 0.5);
    let ground = |x: f64, y: f64| {
        let (x, y) = (
            x.clamp(0.0, n as f64 - 1.001),
            y.clamp(0.0, n as f64 - 1.001),
        );
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f64, y - j as f64);
        let h = |a: usize, b: usize| f64::from(e[b * n + a]) * 1000.0;
        (h(i, j) * (1.0 - fx) + h(i + 1, j) * fx) * (1.0 - fy)
            + (h(i, j + 1) * (1.0 - fx) + h(i + 1, j + 1) * fx) * fy
    };
    let z0 = ground(x0, y0) + eye;
    // no farther than the square's farthest corner
    let c = n as f64;
    let reach = (far / CELL).min(x0.max(c - x0).hypot(y0.max(c - y0)));
    let rays = ((std::f64::consts::TAU * reach * 1.2).ceil() as usize).max(360);
    let one = |a: &usize| -> Vec<(usize, f32)> {
        let (dy, dx) = (*a as f64 / rays as f64 * std::f64::consts::TAU).sin_cos();
        let mut out = Vec::new();
        // the steps behind: distance, top of the plants, their dimming (only where there is any)
        let mut screen: Vec<(f64, f64, f64)> = Vec::new();
        let mut horizon = f64::MIN;
        let mut r = STEP;
        while r <= reach {
            let (x, y) = (x0 + dx * r, y0 + dy * r);
            if x < 0.0 || y < 0.0 || x > c - 1.0 || y > c - 1.0 {
                break;
            }
            let k = y.round() as usize * n + x.round() as usize;
            let (g, m) = (ground(x, y), r * CELL);
            let rise = (g + tall[k].max(0.3) - z0) / m;
            if rise >= horizon {
                let mut dimmed = 0.0;
                for &(d, top, by) in &screen {
                    if z0 + rise * d < top {
                        dimmed += by * STEP * CELL;
                        if dimmed > most {
                            break;
                        }
                    }
                }
                if dimmed <= most {
                    out.push((k, (1.0 - 0.6 * dimmed / most) as f32));
                }
            }
            horizon = horizon.max((g - z0) / m);
            if dim[k] > 1e-5 {
                screen.push((m, g + tall[k], dim[k]));
            }
            r += STEP;
        }
        out
    };
    let mut best = vec![0.0f64; n * n];
    for (k, v) in par_map(&(0..rays).collect::<Vec<_>>(), one)
        .into_iter()
        .flatten()
    {
        best[k] = best[k].max(f64::from(v));
    }
    // the ground round one's feet
    for (k, v) in best.iter_mut().enumerate() {
        if ((k % n) as f64 - x0).hypot((k / n) as f64 - y0) <= 2.3 {
            *v = 1.0;
        }
    }
    // a cell missed between seen ones is filled, a lone one is kept
    let soft = blur(&best, n, 1);
    (0..n * n)
        .map(|k| {
            let v = if best[k] > 0.0 {
                best[k]
            } else if soft[k] > 0.3 {
                soft[k].max(0.4)
            } else {
                0.0
            };
            (v * 255.0).round() as u8
        })
        .collect()
}

/// Whether something `high` m above the ground at a point shows from another (cells from the
/// corner of the square, as in `look`): no ground in between, plants that dim it by `most` at
/// most. `look` tells whether a place shows by its treetops; what stands under the trees of a
/// closed forest (dimming over `closed` a metre) is hidden from above, however near.
pub(crate) fn shows(
    (n, e, tall, dim): (usize, &[f32], &[f64], &[f64]),
    [a, b]: [(f64, f64); 2],
    (eye, high): (f64, f64),
    most: f64,
    closed: f64,
) -> bool {
    /// The crowns of a closed forest: from this share of its height up.
    const CROWNS: f64 = 0.5;
    let last = n as f64 - 1.001;
    let cell = |v: f64| (v * 1000.0 / CELL - 0.5).clamp(0.0, last);
    let (a, b) = ((cell(a.0), cell(a.1)), (cell(b.0), cell(b.1)));
    let ground = |x: f64, y: f64| {
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f64, y - j as f64);
        let h = |a: usize, b: usize| f64::from(e[b * n + a]) * 1000.0;
        (h(i, j) * (1.0 - fx) + h(i + 1, j) * fx) * (1.0 - fy)
            + (h(i, j + 1) * (1.0 - fx) + h(i + 1, j + 1) * fx) * fy
    };
    let at = |x: f64, y: f64| y.round() as usize * n + x.round() as usize;
    let far = (b.0 - a.0).hypot(b.1 - a.1);
    let (from, to) = (ground(a.0, a.1) + eye, ground(b.0, b.1) + high);
    let over = at(b.0, b.1);
    let covered = tall[over] > high && dim[over] > closed;
    let mut dimmed = 0.0;
    let mut r = STEP;
    // (up to the cell it stands on)
    while r < far - 1.0 {
        let t = r / far;
        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let (z, g, k) = (from + (to - from) * t, ground(x, y), at(x, y));
        if z < g {
            return false;
        }
        // (down through the crowns, or from above them)
        if covered && dim[k] > closed && z - g >= CROWNS * tall[over] {
            return false;
        }
        if z < g + tall[k] {
            dimmed += dim[k] * STEP * CELL;
            if dimmed > most {
                return false;
            }
        }
        r += STEP;
    }
    true
}

/// What shows beyond the square, up to `far` m away: cells of 100 m of the world (`Far`), each
/// with its distance, m. In the square the line of sight meets the ground and the plants as in
/// `look`; beyond it the relief is known, lower with the distance as the Earth curves, but not
/// what grows there: the last plants met go on, fewer and fewer, so that a wooded slope does not
/// go out of sight along the edge of the square.
pub(crate) fn beyond(
    (n, e, tall, dim): (usize, &[f32], &[f64], &[f64]),
    corner: (f64, f64),
    (x, y): (f64, f64),
    wide: &Far,
    far: f64,
    eye: f64,
    most: f64,
) -> Vec<(usize, f64)> {
    /// The drop at a metre squared of distance, less what the air bends the light, m.
    const DROP: f64 = 0.87 / (2.0 * 6_371_000.0);
    const WIDE: f64 = 1000.0 / FAR_PER_KM as f64;
    /// The last plants: over so many cells, whole up to so far past the edge, none from there on, m.
    const LAST: usize = 15;
    const GOES_ON: f64 = 1000.0;
    const GONE: f64 = 4000.0;
    let (x0, y0) = (x * 1000.0 / CELL - 0.5, y * 1000.0 / CELL - 0.5);
    let near = |x: f64, y: f64| {
        let on = |v: f64| v >= 0.0 && v <= n as f64 - 1.0;
        (on(x) && on(y)).then(|| y.round() as usize * n + x.round() as usize)
    };
    let Some(k0) = near(x0.max(0.0), y0.max(0.0)) else {
        return Vec::new();
    };
    let z0 = f64::from(e[k0]) * 1000.0 + eye;
    // (cells of the square from its corner, then those of the world)
    let cell = |x: f64, y: f64| {
        let at = |v: f64, o: f64| (o * 1000.0 + (v + 0.5) * CELL) / WIDE;
        let (i, j) = (at(x, corner.0).floor(), at(y, corner.1).floor());
        let on = |v: f64| v >= 0.0 && v < wide.n as f64;
        (on(i) && on(j)).then(|| j as usize * wide.n + i as usize)
    };
    let rays = ((std::f64::consts::TAU * far / WIDE * 1.2).ceil() as usize).max(360);
    let one = |a: &usize| -> Vec<(usize, f64)> {
        let (dy, dx) = (*a as f64 / rays as f64 * std::f64::consts::TAU).sin_cos();
        let mut out = Vec::new();
        let mut screen: Vec<(f64, f64, f64)> = Vec::new();
        let mut horizon = f64::MIN;
        let mut m = CELL;
        let mut last = [(0.0, 0.0); LAST];
        while let Some(k) = near(x0 + dx * m / CELL, y0 + dy * m / CELL) {
            let g = f64::from(e[k]) * 1000.0;
            horizon = horizon.max((g - z0) / m);
            if dim[k] > 1e-5 {
                screen.push((m, g + tall[k], dim[k] * CELL));
            }
            last[(m / CELL) as usize % LAST] = (tall[k], dim[k]);
            m += CELL;
        }
        let mean = |v: fn(&(f64, f64)) -> f64| last.iter().map(v).sum::<f64>() / LAST as f64;
        let (high, thick, edge) = (mean(|v| v.0), mean(|v| v.1), m);
        while m <= far {
            let Some(k) = cell(x0 + dx * m / CELL, y0 + dy * m / CELL) else {
                break;
            };
            let g = f64::from(wide.e[k]) - m * m * DROP;
            let still = 1.0 - smooth(GOES_ON, GONE, m - edge);
            let rise = (g + high * still - z0) / m;
            if rise >= horizon {
                let under = screen.iter().filter(|&&(d, top, _)| z0 + rise * d < top);
                if under.map(|s| s.2).sum::<f64>() <= most {
                    out.push((k, m));
                }
            }
            horizon = horizon.max((g - z0) / m);
            if thick * still > 1e-5 {
                screen.push((m, g + high * still, thick * still * WIDE / 2.0));
            }
            m += WIDE / 2.0;
        }
        out
    };
    let mut seen = std::collections::BTreeMap::new();
    for (k, m) in par_map(&(0..rays).collect::<Vec<_>>(), one)
        .into_iter()
        .flatten()
    {
        seen.entry(k).or_insert(m);
    }
    seen.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat plain, a wood 20 m high across it, and the explorer on a knoll of each height: what
    /// shows of the treetops, and how far behind the wood the ground shows again.
    #[test]
    fn one_sees_over_a_wood_from_higher_up() {
        let n = 200;
        let wood = |i: usize| (40..60).contains(&i);
        let at = |v: f64| {
            (0..n * n)
                .map(|k| if wood(k % n) { v } else { 0.0 })
                .collect()
        };
        let (tall, dim): (Vec<f64>, Vec<f64>) = (at(20.0), at(0.05));
        // the knoll stands 600 m before the wood; shares of the cells seen on the middle row
        let sees = |knoll: f32| {
            let mut e = vec![0.0f32; n * n];
            for (k, h) in e.iter_mut().enumerate() {
                if (k % n).abs_diff(10) <= 1 && (k / n).abs_diff(100) <= 1 {
                    *h = knoll / 1000.0;
                }
            }
            let s = look((n, &e, &tall, &dim), (0.21, 2.01), 4000.0, 2.0, 2.3);
            let row = |i: &usize| s[100 * n + i] > 0;
            let tops = (43..60).filter(row).count() as f64 / 17.0;
            // the ground shows again this far behind the wood, m
            let behind = (62..n).find(row).map(|i| (i - 60) as f64 * CELL);
            (tops, behind)
        };
        // the eye below the tops: the front of the wood only
        assert_eq!(sees(17.0), (0.0, None));
        // the eye a metre over the tops: the treetops, not the ground behind (20 km of it hidden)
        let (tops, behind) = sees(19.0);
        assert!(tops > 0.9 && behind.is_none(), "{tops} {behind:?}");
        // from higher the ground shows again: trees 20 m high, whose far edge is 1 km away, hide
        // 1 km x 20 / (eye - 20) of it, a little less through the thin tops
        for (knoll, hidden) in [(28.0, 2000.0), (38.0, 1000.0), (78.0, 333.0)] {
            let (tops, behind) = sees(knoll);
            let m = behind.unwrap();
            assert!(
                tops > 0.9 && m <= hidden + 20.0 && m > 0.7 * hidden,
                "{knoll}: {m}"
            );
        }
    }

    /// A cave under the trees: hidden from a height by their crowns, seen from close by among
    /// them; in a clearing, or under thin trees, it shows from the height too.
    #[test]
    fn a_closed_forest_hides_what_is_under_it_from_above() {
        let n = 200;
        let sees = |thick: f64, clearing: usize, eye_at: usize, knoll: f32| {
            let mut e = vec![0.0f32; n * n];
            let near = |k: usize, i: usize, r: usize| {
                (k % n).abs_diff(i) <= r && (k / n).abs_diff(100) <= r
            };
            let wood = |k: &usize| k % n >= 30 && (clearing == 0 || !near(*k, 60, clearing));
            for (k, h) in e.iter_mut().enumerate() {
                if near(k, eye_at, 0) {
                    *h = knoll / 1000.0;
                }
            }
            let of = |v: f64| -> Vec<f64> {
                (0..n * n).map(|k| if wood(&k) { v } else { 0.0 }).collect()
            };
            let at = |i: usize| ((i as f64 + 0.5) * 0.02, 2.01);
            let (tall, dim) = (of(20.0), of(thick));
            shows(
                (n, &e, &tall, &dim),
                [at(eye_at), at(60)],
                (2.0, 3.0),
                2.3,
                0.02,
            )
        };
        // from a hill 200 m high, 1 km away, and from its foot; from 40 m away under the trees
        assert!(!sees(0.0455, 0, 10, 200.0) && !sees(0.0455, 0, 10, 0.0));
        // and from a rock just above it
        assert!(!sees(0.0455, 0, 57, 60.0));
        assert!(sees(0.0455, 0, 58, 0.0));
        assert!(sees(0.0455, 6, 10, 200.0), "in a clearing");
        assert!(sees(0.015, 0, 10, 200.0), "under thin trees");
        assert!(sees(0.0, 0, 10, 0.0), "on open ground");
    }

    /// Far beyond a flat square: a range 6 km past its edge shows from the open, its far side
    /// does not, nor anything from inside a wood or behind a rise by one's feet.
    #[test]
    fn a_range_shows_from_afar() {
        let n = 100;
        let mut wide = Far {
            n: 200,
            e: vec![0.0; 200 * 200],
        };
        for (k, h) in wide.e.iter_mut().enumerate() {
            *h = match k % 200 {
                160..163 => 900.0,
                163..166 => 400.0,
                _ => 0.0,
            };
        }
        let none = vec![0.0; n * n];
        let sees = |e: &[f32], tall: &[f64], dim: &[f64]| {
            let v = beyond(
                (n, e, tall, dim),
                (9.0, 9.0),
                (1.0, 1.0),
                &wide,
                20000.0,
                2.0,
                2.3,
            );
            let on = |i: usize| v.iter().any(|c| c.0 == 100 * 200 + i);
            (on(160), on(164), on(180))
        };
        let flat = vec![0.0f32; n * n];
        assert_eq!(sees(&flat, &none, &none), (true, false, false));
        assert_eq!(
            sees(&flat, &vec![1000.0; n * n], &vec![0.05; n * n]),
            (false, false, false)
        );
        let mut rise = flat.clone();
        for (k, h) in rise.iter_mut().enumerate() {
            *h = if k % n == 60 { 0.1 } else { 0.0 };
        }
        assert_eq!(sees(&rise, &none, &none), (false, false, false));
    }

    /// A wooded slope that faces the explorer shows on both sides of the edge of the square.
    #[test]
    fn a_wooded_slope_shows_past_the_edge() {
        let n = 100;
        // level for a km, then 100 m up a km, seen from a clearing 30 m up
        let high = |km: f64| (km - 1.0).max(0.0) * 100.0;
        let mut e: Vec<f32> = (0..n * n)
            .map(|k| (high(((k % n) as f64 + 0.5) * 0.02) / 1000.0) as f32)
            .collect();
        e[50 * n + 10] = 0.03;
        let wide = Far {
            n: 100,
            e: (0..100 * 100)
                .map(|k| high(((k % 100) as f64 + 0.5) * 0.1) as f32)
                .collect(),
        };
        let wood = |v: f64| -> Vec<f64> {
            let open = |k: usize| (k % n).abs_diff(10) <= 3 && (k / n).abs_diff(50) <= 3;
            (0..n * n).map(|k| if open(k) { 0.0 } else { v }).collect()
        };
        let (tall, dim) = (wood(15.0), wood(0.05));
        let ground = (n, &e[..], &tall[..], &dim[..]);
        let at = (0.21, 1.01);
        let inside = look(ground, at, 20000.0, 2.0, 2.3);
        assert!((90..99).all(|i| inside[50 * n + i] > 0));
        let past = beyond(ground, (0.0, 0.0), at, &wide, 20000.0, 2.0, 2.3);
        let on = |i: usize| past.iter().any(|c| c.0 == 10 * 100 + i);
        assert!((20..40).all(on), "{:?}", (20..40).filter(|&i| !on(i)));
    }

    /// The same wood grows shorter towards the tree line and on a bog.
    #[test]
    fn trees_are_stunted_by_cold_and_bog() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let sky = Sky::load(&root).unwrap();
        let mut cv = Cover::read(&root.join("data/sandbox/testmap"), None).unwrap();
        let at = |cv: &Cover| tree_heights(&root, cv, &sky, 8.0).unwrap();
        let line = tree_line(8.0);
        let k = (0..cv.n * cv.n)
            .find(|&k| cv.v[k] == 5 && cv.vd[k] > 100 && cv.g[k] == 0)
            .unwrap();
        cv.stand.as_mut().unwrap()[k] = 6;
        let mut on = |t: f64, g: u8| {
            cv.temp.as_mut().unwrap()[k] = ((t + 30.0) * 4.0) as u8;
            cv.g[k] = g;
            at(&cv)[k]
        };
        let (warm, half, cold, bog) = (
            on(line + 6.0, 0),
            on(line + 1.5, 0),
            on(line, 0),
            on(line + 6.0, 20),
        );
        assert!(warm > 1.3 * half && half > 1.3 * cold && cold > 8.0);
        assert!(bog < 0.5 * warm, "{warm} {bog}");
    }

    #[test]
    fn stands_have_their_own_heights() {
        let h = stand_heights(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).unwrap();
        assert_eq!((h.len(), h[0]), (27, 0.0));
        // crawling pine to flooded forest
        assert!(h[1..].iter().all(|v| (1.0..45.0).contains(v)), "{h:?}");
        let mut m: Vec<i64> = h[1..].iter().map(|v| (v / 3.0) as i64).collect();
        m.sort_unstable();
        m.dedup();
        assert!(m.len() >= 8, "{h:?}");
    }
}
