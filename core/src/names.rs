//! Where the name of a place can lie on the map (design, Unnamed landmarks; user, 31 Dec,
//! TRANSMISSION 607). The place index knows a lake or a glacier by one point: here its cells are
//! found again, with the middle of the shape, how wide it is there, and the line that runs along
//! it. What the names say, and which show, is the page's (`data/source/map/names.csv`).

use crate::mapdraw::Cover;
use crate::sites::{glaciers, rules};
use crate::testmap::cell_of;
use crate::worldgen::cover::{G_ICE, G_ICEFALL};
use crate::worldgen::tile::{CELLS, LAKE, OXBOW, POND};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{HashMap, VecDeque};
use std::path::Path;

/// The line along a shape bends at so many points at most.
const BENDS: usize = 7;

/// A row of `names.csv`, as far as it matters here.
#[derive(Clone, Debug, Deserialize)]
pub struct Row {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub measure: Option<String>,
    pub lies: String,
}

pub fn rows(root: &Path) -> Result<Vec<Row>, String> {
    let p = root.join("data/game/map/names.json");
    let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
}

/// The cells around a point.
fn beside(k: usize, n: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (k % n, k / n);
    let all = [
        (x > 0).then(|| k - 1),
        (x + 1 < n).then(|| k + 1),
        (y > 0).then(|| k - n),
        (y + 1 < n).then(|| k + n),
    ];
    all.into_iter().flatten()
}

/// The cells of each shape: those of its like nearer to its point than to another's.
fn shapes(n: usize, points: &[usize], like: impl Fn(usize) -> bool) -> Vec<Vec<usize>> {
    let mut own = vec![usize::MAX; n * n];
    let mut out: Vec<Vec<usize>> = vec![Vec::new(); points.len()];
    let mut next = VecDeque::new();
    for (i, &k) in points.iter().enumerate() {
        if like(k) && own[k] == usize::MAX {
            own[k] = i;
            next.push_back(k);
        }
    }
    while let Some(k) = next.pop_front() {
        out[own[k]].push(k);
        for q in beside(k, n) {
            if own[q] == usize::MAX && like(q) {
                own[q] = own[k];
                next.push_back(q);
            }
        }
    }
    out
}

/// The cell of a shape farthest from its edge, the nearest to its middle among equals.
fn heart(n: usize, cells: &[usize]) -> Option<usize> {
    let mut left: HashMap<usize, u32> = cells.iter().map(|&k| (k, u32::MAX)).collect();
    let mut edge: VecDeque<usize> = VecDeque::new();
    for &k in cells {
        if beside(k, n).count() < 4 || beside(k, n).any(|q| !left.contains_key(&q)) {
            edge.push_back(k);
        }
    }
    for k in &edge {
        left.insert(*k, 0);
    }
    while let Some(k) = edge.pop_front() {
        let far = left[&k] + 1;
        for q in beside(k, n) {
            if let Some(v) = left.get_mut(&q)
                && *v == u32::MAX
            {
                *v = far;
                edge.push_back(q);
            }
        }
    }
    let m = cells.len() as f64;
    let mid = |f: &dyn Fn(usize) -> usize| cells.iter().map(|&k| f(k) as f64).sum::<f64>() / m;
    let (mx, my) = (mid(&|k| k % n), mid(&|k| k / n));
    let off = |k: usize| ((k % n) as f64 - mx).hypot((k / n) as f64 - my);
    (cells.iter().copied()).max_by(|a, b| {
        (left[a].cmp(&left[b]))
            .then(off(*b).total_cmp(&off(*a)))
            .then(b.cmp(a))
    })
}

/// The line along a shape, in cells: the middles of its slices across its longest way.
fn along(n: usize, cells: &[usize]) -> Vec<[f64; 2]> {
    let m = cells.len() as f64;
    let at: Vec<[f64; 2]> = (cells.iter())
        .map(|&k| [(k % n) as f64 + 0.5, (k / n) as f64 + 0.5])
        .collect();
    let mid = [0, 1].map(|c| at.iter().map(|p| p[c]).sum::<f64>() / m);
    let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0);
    for p in &at {
        let d = [p[0] - mid[0], p[1] - mid[1]];
        (xx, xy, yy) = (xx + d[0] * d[0], xy + d[0] * d[1], yy + d[1] * d[1]);
    }
    let turn = 0.5 * (2.0 * xy).atan2(xx - yy);
    let (c, s) = (turn.cos(), turn.sin());
    let on = |p: &[f64; 2]| (p[0] - mid[0]) * c + (p[1] - mid[1]) * s;
    let (lo, hi) = (at.iter().map(on)).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
    let mut part = [([0.0; 2], 0.0); BENDS];
    for p in &at {
        let i = ((on(p) - lo) / (hi - lo).max(1e-9) * BENDS as f64) as usize;
        let q = &mut part[i.min(BENDS - 1)];
        *q = ([q.0[0] + p[0], q.0[1] + p[1]], q.1 + 1.0);
    }
    (part.iter().filter(|q| q.1 > 0.0))
        .map(|(s, m)| [s[0] / m, s[1] / m])
        .collect()
}

/// The places of a map that can bear a name, as rows: its row in the table, its key, its point,
/// height and measure, and where a name can lie: `at`, `wide` (km across the shape there) and the
/// `cells` of the shape (row, first, last) for a lake, a glacier or an island; the `line` along it.
/// `inside`: whether a point is on the map (the cells may reach a little beyond).
pub fn lay(
    cv: &Cover,
    places: &[Value],
    rows: &[Row],
    inside: impl Fn(f64, f64) -> bool,
) -> Result<Vec<Value>, String> {
    let (n, per_km) = (cv.n, CELLS as f64);
    let round = |v: f64| (v * 1e4).round() / 1e4;
    let km = |p: [f64; 2]| [round(cv.x0 + p[0] / per_km), round(cv.y0 + p[1] / per_km)];
    let still = |k: usize| matches!(cv.w[k], LAKE | OXBOW | POND);
    let ice = |k: usize| matches!(cv.g[k], G_ICE | G_ICEFALL);
    let mut out = Vec::new();
    for row in rows {
        let all: Vec<(&Value, f64, f64)> = (places.iter())
            .filter(|p| p["kind"] == row.kind.as_str())
            .filter_map(|p| Some((p, p["x"].as_f64()?, p["y"].as_f64()?)))
            .filter(|&(_, x, y)| inside(x, y))
            .collect();
        let points: Option<Vec<usize>> = all.iter().map(|&(_, x, y)| cell_of(cv, x, y)).collect();
        let points = points.unwrap_or_default();
        let shaped = match row.kind.as_str() {
            "lake" => shapes(n, &points, still),
            // (split where they flow, as in the index)
            "glacier" if !points.is_empty() => {
                let all = glaciers::split(n, &cv.e, ice, &rules::load()?.glacier);
                let of = |k: &usize| all.iter().find(|g| g.cells.contains(k));
                let own = |k| of(k).map_or(Vec::new(), |g| g.cells.clone());
                points.iter().map(own).collect()
            }
            "island" => shapes(n, &points, |k| !still(k)),
            _ => Vec::new(),
        };
        for (i, &(p, x, y)) in all.iter().enumerate() {
            let mut o = json!({
                "id": row.id, "key": format!("{} {x:.3} {y:.3}", row.kind), "x": x, "y": y,
                "z": p["z"], "at": [x, y],
            });
            if let Some(m) = &row.measure {
                o["m"] = p["m"][m].clone();
            }
            let cells = shaped.get(i).filter(|c| !c.is_empty());
            // (an island whose shores are not all on the map would take in the land around)
            let least = p["m"]["area_ha"].as_f64().unwrap_or(0.0) * 100.0;
            let cells =
                cells.filter(|c| row.kind != "island" || c.len() as f64 * 4.0 <= least * 1.5);
            if let Some(cells) = cells
                && let Some(k) = heart(n, cells)
            {
                let set: std::collections::BTreeSet<usize> = cells.iter().copied().collect();
                let left = (1..=k % n).take_while(|d| set.contains(&(k - d))).count();
                let right = (1..n - k % n)
                    .take_while(|d| set.contains(&(k + d)))
                    .count();
                let mid = (k % n) as f64 + 0.5 + (right as f64 - left as f64) / 2.0;
                o["at"] = json!(km([mid, (k / n) as f64 + 0.5]));
                o["wide"] = json!(round((left + right + 1) as f64 / per_km));
                let mut runs: Vec<[usize; 3]> = Vec::new();
                for &k in &set {
                    let (c, r) = (k % n, k / n);
                    match runs.last_mut() {
                        Some(l) if l[0] == r && l[2] + 1 == c => l[2] = c,
                        _ => runs.push([r, c, c]),
                    }
                }
                let first = [cv.y0, cv.x0].map(|v| (v * per_km).round() as usize);
                let world = |r: &[usize; 3]| [r[0] + first[0], r[1] + first[1], r[2] + first[1]];
                o["cells"] = json!(runs.iter().map(world).collect::<Vec<_>>());
                if row.lies == "line" {
                    let line: Vec<[f64; 2]> = along(n, cells).into_iter().map(km).collect();
                    o["line"] = json!(line);
                }
            } else if row.lies == "line" {
                let parts = p["line"].as_array().into_iter().flatten();
                let long = parts.max_by_key(|l| l.as_array().map_or(0, Vec::len));
                o["line"] = long.cloned().unwrap_or(Value::Null);
            }
            out.push(o);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shape on a sheet of 12 by 12 cells.
    fn cells(rows: &[&str]) -> Vec<usize> {
        let on = |(j, r): (usize, &&str)| -> Vec<usize> {
            let c = r.char_indices().filter(|(_, c)| *c == '#');
            c.map(|(i, _)| j * 12 + i).collect()
        };
        rows.iter().enumerate().flat_map(on).collect()
    }

    #[test]
    fn the_middle_and_the_line_of_a_shape() {
        // a lake with a long narrow arm: its name goes to the wide part
        let lake = cells(&[
            "............",
            ".####.......",
            ".#####......",
            ".##########.",
            ".#####......",
            ".####.......",
        ]);
        assert_eq!(heart(12, &lake), Some(3 * 12 + 4));
        // a glacier that comes down to the right: its line follows it
        let ice = cells(&[
            "##..........",
            "####........",
            "..#####.....",
            "....######..",
            "........####",
        ]);
        let l = along(12, &ice);
        assert!(
            l.len() >= 5
                && l.windows(2)
                    .all(|w| w[1][0] > w[0][0] && w[1][1] >= w[0][1])
        );
    }

    #[test]
    fn two_lakes_that_touch_keep_their_own_water() {
        let water = cells(&["##########.."]);
        let on = |k: usize| water.contains(&k);
        let s = shapes(12, &[0, 9], on);
        assert_eq!((s[0].len(), s[1].len()), (5, 5));
        // a point on dry ground has none
        assert!(shapes(12, &[30], on)[0].is_empty());
    }

    #[test]
    fn the_names_of_the_test_map() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let dir = root.join("data/sandbox/testmap");
        let cv = Cover::read(&dir, None).unwrap();
        let places = crate::testmap::places(&dir).unwrap();
        let all = lay(&cv, &places, &rows(root).unwrap(), |_, _| true).unwrap();
        let of = |id: &str| all.iter().filter(|o| o["id"] == id).collect::<Vec<_>>();
        assert_eq!(
            (of("lake").len(), of("glacier").len(), of("cave").len()),
            (4, 24, 3)
        );
        for o in of("lake") {
            // in the lake, whose cells make its area
            let at: [f64; 2] = serde_json::from_value(o["at"].clone()).unwrap();
            assert!(cell_of(&cv, at[0], at[1]).is_some_and(|k| cv.w[k] != 0));
            let runs: Vec<[f64; 3]> = serde_json::from_value(o["cells"].clone()).unwrap();
            let ha = runs.iter().map(|r| r[2] - r[1] + 1.0).sum::<f64>() * 0.04;
            assert!((ha / o["m"].as_f64().unwrap() - 1.0).abs() < 0.2, "{o}");
        }
        assert!(
            of("ridge")
                .iter()
                .chain(&of("gorge"))
                .all(|o| o["line"].is_array())
        );
        assert_eq!(of("cave")[0]["key"], "cave 79.510 85.310");
    }
}
