//! Animal trails (slice 5, part 1; AT1 to AT4): a fixed network made once with the world.
//!
//! Trails link drinking water, passes and grazing ground. They follow gentle ground, never
//! cross still water or ice, and keep few on bare rock. The network is dense in open country
//! (about 1 km of trail per km²), thinner in forest and in the mountains; where the land holds
//! herds that live on rock and scree, trails may climb steeper ground (user, 19 Dec). Links
//! are walked on a 100 m grid, cheaper along trails already laid, so they merge into few long
//! trails with junctions. Every trail is hidden in play until found (AT2); the index lists
//! them all. Rules in `data/game/sites/trails.json`.

use super::land::Land;
use crate::worldgen::tile::{CELL_KM, LAKE, OXBOW, POND, RIVER, SEA, STREAM};
use serde::Deserialize;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

#[derive(Deserialize)]
pub struct Rules {
    /// Grid step, m.
    pub grid_m: f64,
    /// Target trail length per km² by cover: open, forest, mountain, bare rock.
    pub km_per_km2: [f64; 4],
    /// Spacing of the candidate nodes, km, and the longest link, km.
    pub node_km: f64,
    pub link_km: f64,
    /// Links tried from each node (nearest first).
    pub links_per_node: usize,
    /// Size of the blocks the density is counted in, km.
    pub block_km: f64,
    /// Steepest grade a trail takes (rise over run), and in herd mountains.
    pub max_grade: f64,
    pub max_grade_herd: f64,
    /// Grade from which the walk costs more, and how much more (squared).
    pub easy_grade: f64,
    pub steep_cost: f64,
    pub steep_cost_herd: f64,
    /// Cost factor on forest, mountain and bare rock ground.
    pub cover_cost: [f64; 4],
    /// Cost factor on a node already on a trail (below 1, so trails merge).
    pub reuse: f64,
    /// Extra cost of fording a river, km of walking.
    pub ford_km: f64,
    /// Rivers wider than this are not crossed, m.
    pub ford_max_m: f64,
    /// The longest route searched, as a multiple of the straight distance.
    pub detour: f64,
    /// Shortest trail kept, km (shorter pieces are not drawn; AT2, about 60 m).
    pub min_km: f64,
    /// The animals' own liking for ground: a smooth noise on the cost (its size, km, and how
    /// much it changes the cost), and the pull of gentle ground by fresh water (a factor below
    /// 1), so trails wander and keep to banks and valley floors.
    pub noise_km: f64,
    pub noise_amp: f64,
    pub water_pull: f64,
    /// Trails gather on valley floors and at passes (user, 20 Dec): the cost factor on a valley
    /// floor (in full from `valley_m` below the ground around within about 0.5 km), within
    /// `col_km` of a pass, and on an open slope steeper than `easy_grade` off the valley floors.
    pub valley_pull: f64,
    pub valley_m: f64,
    pub col_pull: f64,
    pub col_km: f64,
    pub slope_push: f64,
    /// Smoothing passes on the drawn line (Chaikin).
    pub smooth: usize,
    /// Map biomes drawn as forest.
    pub forest_biomes: Vec<String>,
    /// Map biomes whose herds live on rock and scree (read from animals.csv: grazers with the
    /// zones "rock and scree" or "cliff"; collection biomes 1, 4, 8 and 9).
    pub herd_mountain_biomes: Vec<String>,
}

pub fn load() -> Result<Rules, String> {
    serde_json::from_str(include_str!("../../../data/game/sites/trails.json"))
        .map_err(|e| format!("data/game/sites/trails.json: {e}"))
}

/// One trail: its points, km, and its length.
pub struct Trail {
    pub line: Vec<[f32; 2]>,
    pub km: f64,
    /// 1 where the trail runs in herd mountains.
    pub herd: bool,
}

fn unit(sd: f64, tag: &str, x: f64, y: f64) -> f64 {
    (super::seed(sd, tag, x, y) >> 11) as f64 / (1u64 << 53) as f64
}

const OPEN: u8 = 0;
const FOREST: u8 = 1;
const MOUNTAIN: u8 = 2;
const ROCK: u8 = 3;

/// The trail network of a world. `inside` says whether a 20 m cell may hold places; `cols`
/// are the passes the index found (x, y, km).
pub fn find(
    l: &Land,
    r: &Rules,
    sd: f64,
    inside: &dyn Fn(usize) -> bool,
    on_ice: &dyn Fn(f64, f64, f64) -> bool,
    cols: &[(f64, f64)],
) -> Vec<Trail> {
    let n = l.side;
    let step = ((r.grid_m / 1000.0 / CELL_KM).round() as usize).max(1);
    let gn = n / step;
    let gkm = step as f64 * CELL_KM;
    let centre = |g: usize| ((g / gn) * step + step / 2) * n + (g % gn) * step + step / 2;
    let pos = |g: usize| (((g % gn) as f64 + 0.5) * gkm, ((g / gn) as f64 + 0.5) * gkm);
    let node =
        |x: f64, y: f64| ((y / gkm) as usize).min(gn - 1) * gn + ((x / gkm) as usize).min(gn - 1);

    // the grid: height (m), what stands there, the widest river crossing it
    let e: Vec<f64> = (0..gn * gn)
        .map(|g| f64::from(l.e[centre(g)]) * 1000.0)
        .collect();
    let mut river = vec![0f64; gn * gn];
    for line in &l.lines {
        for p in line {
            let g = node(p.x, p.y);
            river[g] = river[g].max(p.w);
        }
    }
    let still = |w: u8| matches!(w, LAKE | SEA | POND | OXBOW);
    let mut open = vec![false; gn * gn];
    let mut cover = vec![OPEN; gn * gn];
    let mut herd = vec![false; gn * gn];
    for g in 0..gn * gn {
        let k = centre(g);
        let (x, y) = pos(g);
        if !inside(k) || still(l.water[k]) || l.ground[k] == 3 || on_ice(x, y, e[g] / 1000.0) {
            continue;
        }
        if river[g] > r.ford_max_m {
            continue;
        }
        open[g] = true;
        let b = l.biome_at(x, y);
        herd[g] = r.herd_mountain_biomes.iter().any(|h| h == b);
        cover[g] = if matches!(l.ground[k], 1 | 2) {
            ROCK
        } else if l.high_at(k) {
            MOUNTAIN
        } else if r.forest_biomes.iter().any(|f| f == b) {
            FOREST
        } else {
            OPEN
        };
    }

    // the candidate nodes: drinking water, passes and grazing ground, one per jittered cell
    // (water first, then passes, then the rest)
    let fresh = |g: usize| {
        let k = centre(g);
        matches!(l.water[k], LAKE | POND | OXBOW | RIVER | STREAM) || river[g] > 0.0
    };
    let mut water_near = vec![false; gn * gn];
    for (g, wn) in water_near.iter_mut().enumerate() {
        let (i, j) = ((g % gn) as i64, (g / gn) as i64);
        'o: for dj in -1..=1i64 {
            for di in -1..=1i64 {
                let (a, b) = (i + di, j + dj);
                if a >= 0 && b >= 0 && a < gn as i64 && b < gn as i64 {
                    let q = b as usize * gn + a as usize;
                    if fresh(q) {
                        *wn = true;
                        break 'o;
                    }
                }
            }
        }
    }
    // the liking for ground: smooth value noise times the pull of water
    let vn = |x: f64, y: f64| {
        let (u, v) = (x / r.noise_km, y / r.noise_km);
        let (i, j) = (u.floor(), v.floor());
        let (fu, fv) = (u - i, v - j);
        let sm = |t: f64| t * t * (3.0 - 2.0 * t);
        let c = |a: f64, b: f64| unit(sd, "trail noise", i + a, j + b);
        let top = c(0.0, 0.0) + (c(1.0, 0.0) - c(0.0, 0.0)) * sm(fu);
        let bot = c(0.0, 1.0) + (c(1.0, 1.0) - c(0.0, 1.0)) * sm(fu);
        top + (bot - top) * sm(fv)
    };
    // valley floors: how far a node lies below the ground around it (about 0.5 km), 0 to 1
    let around = {
        let rad = ((0.5 / gkm).round() as usize).max(1);
        let a = game_blur(&e, gn, rad, true);
        game_blur(&a, gn, rad, false)
    };
    let valley: Vec<f64> = (0..gn * gn)
        .map(|g| ((around[g] - e[g]) / r.valley_m).clamp(0.0, 1.0))
        .collect();
    let col_near: Vec<bool> = {
        let mut v = vec![false; gn * gn];
        let rc = (r.col_km / gkm).ceil() as i64;
        for &(cx, cy) in cols {
            let c = node(cx, cy);
            let (ci, cj) = ((c % gn) as i64, (c / gn) as i64);
            for dj in -rc..=rc {
                for di in -rc..=rc {
                    let (a, b) = (ci + di, cj + dj);
                    if a >= 0 && b >= 0 && a < gn as i64 && b < gn as i64 {
                        let (qx, qy) = pos(b as usize * gn + a as usize);
                        if (qx - cx).hypot(qy - cy) <= r.col_km {
                            v[b as usize * gn + a as usize] = true;
                        }
                    }
                }
            }
        }
        v
    };
    let pref: Vec<f64> = (0..gn * gn)
        .map(|g| {
            let (x, y) = pos(g);
            let mut f = 1.0 + r.noise_amp * (vn(x, y) - 0.5);
            let grade = grade_at(&e, gn, gkm, g);
            if water_near[g] && grade < r.easy_grade {
                f *= r.water_pull;
            }
            f *= 1.0 - (1.0 - r.valley_pull) * valley[g];
            if col_near[g] {
                f *= r.col_pull;
            }
            if grade > r.easy_grade && valley[g] < 0.5 && !col_near[g] {
                f *= r.slope_push;
            }
            f
        })
        .collect();
    let pref_min = pref.iter().copied().fold(f64::INFINITY, f64::min).min(1.0);
    let cell = (r.node_km / gkm).round().max(1.0) as usize;
    let cn = gn.div_ceil(cell);
    let mut nodes: Vec<usize> = Vec::new();
    for cj in 0..cn {
        for ci in 0..cn {
            let mut best: Option<(f64, usize)> = None;
            for j in cj * cell..((cj + 1) * cell).min(gn) {
                for i in ci * cell..((ci + 1) * cell).min(gn) {
                    let g = j * gn + i;
                    if !open[g] {
                        continue;
                    }
                    let (x, y) = pos(g);
                    // a drinking spot or gentle grazing ground scores best; a little noise
                    // keeps the nodes off a grid
                    let slope = grade_at(&e, gn, gkm, g);
                    let mut s = unit(sd, "trail node", x, y) * 0.6;
                    if water_near[g] {
                        s += 1.0;
                    }
                    // valley floors, and gentle grazing high up in herd mountains (the alpine
                    // grass a pass leads to)
                    s += 0.8 * valley[g];
                    if herd[g] && cover[g] == MOUNTAIN && slope < r.easy_grade {
                        s += 0.6;
                    }
                    s -= slope * 2.0;
                    if cover[g] == ROCK {
                        s -= 1.0;
                    }
                    if best.is_none_or(|(bs, _)| s > bs) {
                        best = Some((s, g));
                    }
                }
            }
            if let Some((_, g)) = best {
                nodes.push(g);
            }
        }
    }
    for &(x, y) in cols {
        let g = node(x, y);
        if open[g] {
            nodes.push(g);
        }
    }
    nodes.sort_unstable();
    nodes.dedup();

    // the links: each node to its nearest few, shortest first in a seeded shuffle of ties
    let mut links: Vec<(f64, usize, usize)> = Vec::new();
    {
        let lk = r.link_km;
        let bucket = |g: usize| {
            let (x, y) = pos(g);
            ((x / lk) as i64, (y / lk) as i64)
        };
        let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (a, &g) in nodes.iter().enumerate() {
            grid.entry(bucket(g)).or_default().push(a);
        }
        for (a, &g) in nodes.iter().enumerate() {
            let (x, y) = pos(g);
            let (bi, bj) = bucket(g);
            let mut near: Vec<(f64, usize)> = Vec::new();
            for dj in -1..=1 {
                for di in -1..=1 {
                    for &b in grid.get(&(bi + di, bj + dj)).into_iter().flatten() {
                        if b == a {
                            continue;
                        }
                        let (qx, qy) = pos(nodes[b]);
                        let d = (qx - x).hypot(qy - y);
                        if d <= lk {
                            near.push((d, b));
                        }
                    }
                }
            }
            near.sort_by(|p, q| p.0.total_cmp(&q.0));
            for &(d, b) in near.iter().take(r.links_per_node) {
                {
                    let (lo, hi) = (a.min(b), a.max(b));
                    let (mx, my) = ((x + pos(nodes[b]).0) / 2.0, (y + pos(nodes[b]).1) / 2.0);
                    // water links first, so every herd can drink; then by a seeded order
                    let w = if water_near[nodes[a]] || water_near[nodes[b]] {
                        0.0
                    } else {
                        1.0
                    };
                    links.push((w + unit(sd, "trail link", mx, my) * 0.9 + d * 1e-3, lo, hi));
                }
            }
        }
        // through every pass (user, 20 Dec): from each col to the nearest node on each side,
        // first of all and outside the density budget (key below 0), so herd trails run on
        // through the col to the grass beyond instead of ending below it
        let col_nodes: Vec<usize> = cols
            .iter()
            .map(|&(x, y)| node(x, y))
            .filter(|&g| open[g])
            .collect();
        for &cg in &col_nodes {
            let Ok(a) = nodes.binary_search(&cg) else {
                continue;
            };
            let (x, y) = pos(cg);
            let mut near: Vec<(f64, usize)> = nodes
                .iter()
                .enumerate()
                .filter(|&(b, _)| b != a)
                .map(|(b, &g)| {
                    let (qx, qy) = pos(g);
                    ((qx - x).hypot(qy - y), b)
                })
                .filter(|&(d, _)| d <= r.link_km && d > 0.0)
                .collect();
            near.sort_by(|p, q| p.0.total_cmp(&q.0));
            let Some(&(_, b1)) = near.first() else {
                continue;
            };
            let dir = |b: usize| {
                let (qx, qy) = pos(nodes[b]);
                (qx - x, qy - y)
            };
            let (ux, uy) = dir(b1);
            let opp = near.iter().find(|&&(d, b)| {
                let (vx, vy) = dir(b);
                (ux * vx + uy * vy) / (d * ux.hypot(uy)) < -0.35
            });
            for b in std::iter::once(b1).chain(opp.map(|&(_, b)| b)) {
                links.push((-1.0, a.min(b), a.max(b)));
            }
        }
        links.sort_by(|p, q| p.0.total_cmp(&q.0));
        links.dedup_by(|p, q| p.1 == q.1 && p.2 == q.2);
    }

    // walk the links, cheaper on trails already laid; stop a block once it holds its share
    let bn = ((gn as f64 * gkm) / r.block_km).ceil() as usize;
    let block = |g: usize| {
        let (x, y) = pos(g);
        ((y / r.block_km) as usize).min(bn - 1) * bn + ((x / r.block_km) as usize).min(bn - 1)
    };
    let mut budget = vec![0f64; bn * bn];
    for g in 0..gn * gn {
        if open[g] {
            budget[block(g)] += r.km_per_km2[cover[g] as usize] * gkm * gkm;
        }
    }
    let mut laid = vec![0f64; bn * bn];
    let mut on = vec![false; gn * gn];
    // the edges laid, as node pairs (low, high)
    let mut edges: std::collections::HashSet<(usize, usize)> = std::collections::HashSet::new();
    for &(key, a, b) in &links {
        let (ga, gb) = (nodes[a], nodes[b]);
        let (bx, by) = pos(gb);
        let (ax, ay) = pos(ga);
        let mid = node((ax + bx) / 2.0, (ay + by) / 2.0);
        if key >= 0.0 && laid[block(mid)] >= budget[block(mid)] {
            continue;
        }
        let Some(path) = walk(
            &e,
            &open,
            &cover,
            &herd,
            &river,
            &on,
            &pref,
            pref_min,
            gn,
            gkm,
            r,
            ga,
            gb,
            (ax - bx).hypot(ay - by) * r.detour,
        ) else {
            continue;
        };
        for w in path.windows(2) {
            let (p, q) = (w[0], w[1]);
            if edges.insert((p.min(q), p.max(q))) {
                let (px, py) = pos(p);
                let (qx, qy) = pos(q);
                laid[block(p)] += (px - qx).hypot(py - qy);
            }
        }
        for &g in &path {
            on[g] = true;
        }
    }
    let mut edges: Vec<(usize, usize)> = edges.into_iter().collect();
    edges.sort_unstable();

    // chain the edges into long trails: from each end (then from any edge left), walk on,
    // and at a junction carry straight on along the branch that turns least (AT2: few long
    // trails rather than many short links)
    let mut adj: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(p, q) in &edges {
        adj.entry(p).or_default().push(q);
        adj.entry(q).or_default().push(p);
    }
    let mut used: std::collections::HashSet<(usize, usize)> = std::collections::HashSet::new();
    let key = |p: usize, q: usize| (p.min(q), p.max(q));
    let trace = |s: usize, first: usize, used: &mut std::collections::HashSet<(usize, usize)>| {
        let mut chain = vec![s, first];
        used.insert(key(s, first));
        let (mut prev, mut cur) = (s, first);
        loop {
            let (px, py) = pos(prev);
            let (cx, cy) = pos(cur);
            let (dx, dy) = (cx - px, cy - py);
            let next = adj[&cur]
                .iter()
                .copied()
                .filter(|&q| !used.contains(&key(cur, q)))
                .map(|q| {
                    let (qx, qy) = pos(q);
                    let (ex, ey) = (qx - cx, qy - cy);
                    let cos = (dx * ex + dy * ey) / (dx.hypot(dy) * ex.hypot(ey)).max(1e-12);
                    (cos, q)
                })
                .filter(|&(cos, _)| cos > 0.0)
                .max_by(|p, q| p.0.total_cmp(&q.0));
            let Some((_, q)) = next else { break };
            used.insert(key(cur, q));
            chain.push(q);
            prev = cur;
            cur = q;
        }
        chain
    };
    let mut starts: Vec<usize> = adj
        .iter()
        .filter(|(_, v)| v.len() == 1)
        .map(|(&k, _)| k)
        .collect();
    starts.sort_unstable();
    let mut rest: Vec<usize> = adj.keys().copied().collect();
    rest.sort_unstable();
    starts.extend(rest);
    let mut chains: Vec<Vec<usize>> = Vec::new();
    let mut out = Vec::new();
    for &s in &starts {
        let nb = adj[&s].clone();
        for f in nb {
            if !used.contains(&key(s, f)) {
                chains.push(trace(s, f, &mut used));
            }
        }
    }
    for c in chains {
        let pts: Vec<(f64, f64)> = c.iter().map(|&g| pos(g)).collect();
        let km: f64 = pts
            .windows(2)
            .map(|w| (w[0].0 - w[1].0).hypot(w[0].1 - w[1].1))
            .sum();
        if km < r.min_km {
            continue;
        }
        let herd_share = c.iter().filter(|&&g| herd[g] && cover[g] != OPEN).count();
        // (Chaikin: the ends stay, so trails still meet at their junctions)
        let mut line = pts.clone();
        for _ in 0..r.smooth {
            if line.len() < 3 {
                break;
            }
            let mut nl = vec![line[0]];
            for w in line.windows(2) {
                let (a, b) = (w[0], w[1]);
                nl.push((0.75 * a.0 + 0.25 * b.0, 0.75 * a.1 + 0.25 * b.1));
                nl.push((0.25 * a.0 + 0.75 * b.0, 0.25 * a.1 + 0.75 * b.1));
            }
            nl.push(*line.last().unwrap_or(&line[0]));
            line = nl;
        }
        out.push(Trail {
            line: line
                .iter()
                .map(|&(x, y)| {
                    [
                        (x * 1000.0).round() as f32 / 1000.0,
                        (y * 1000.0).round() as f32 / 1000.0,
                    ]
                })
                .collect(),
            km,
            herd: herd_share * 2 > c.len(),
        });
    }
    out
}

/// Grade at a grid node (rise over run, from its neighbours).
fn grade_at(e: &[f64], gn: usize, gkm: f64, g: usize) -> f64 {
    let (i, j) = (g % gn, g / gn);
    if i == 0 || j == 0 || i + 1 >= gn || j + 1 >= gn {
        return 1.0;
    }
    let dx = (e[g + 1] - e[g - 1]) / (2.0 * gkm * 1000.0);
    let dy = (e[g + gn] - e[g - gn]) / (2.0 * gkm * 1000.0);
    dx.hypot(dy)
}

/// One box-blur pass of a `gn` × `gn` grid along rows or columns (running sums).
fn game_blur(v: &[f64], gn: usize, rad: usize, rows: bool) -> Vec<f64> {
    let mut out = vec![0.0; gn * gn];
    for a in 0..gn {
        let at = |t: usize| if rows { a * gn + t } else { t * gn + a };
        let (mut sum, mut cnt) = (0.0, 0usize);
        for t in 0..=rad.min(gn - 1) {
            sum += v[at(t)];
            cnt += 1;
        }
        for t in 0..gn {
            out[at(t)] = sum / cnt as f64;
            if t + rad + 1 < gn {
                sum += v[at(t + rad + 1)];
                cnt += 1;
            }
            if t >= rad {
                sum -= v[at(t - rad)];
                cnt -= 1;
            }
        }
    }
    out
}

/// The cheapest walk for an animal between two nodes (A*), within `max_km` of cost.
#[allow(clippy::too_many_arguments)]
fn walk(
    e: &[f64],
    open: &[bool],
    cover: &[u8],
    herd: &[bool],
    river: &[f64],
    on: &[bool],
    pref: &[f64],
    pref_min: f64,
    gn: usize,
    gkm: f64,
    r: &Rules,
    a: usize,
    b: usize,
    max_km: f64,
) -> Option<Vec<usize>> {
    let pos = |g: usize| ((g % gn) as f64 * gkm, (g / gn) as f64 * gkm);
    let (bx, by) = pos(b);
    let h = |g: usize| {
        let (x, y) = pos(g);
        (x - bx).hypot(y - by) * r.reuse * pref_min
    };
    let mut best: HashMap<usize, (f64, usize)> = HashMap::new();
    let mut heap = BinaryHeap::new();
    best.insert(a, (0.0, a));
    heap.push(Reverse((h(a).to_bits(), a)));
    while let Some(Reverse((fb, g))) = heap.pop() {
        let t = best[&g].0;
        if f64::from_bits(fb) > t + h(g) + 1e-9 {
            continue;
        }
        if g == b {
            let mut path = vec![b];
            let mut q = b;
            while q != a {
                q = best[&q].1;
                path.push(q);
            }
            path.reverse();
            return Some(path);
        }
        if t + h(g) > max_km {
            continue;
        }
        let (i, j) = ((g % gn) as i64, (g / gn) as i64);
        for (di, dj) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
            (2, 1),
            (1, 2),
            (-2, 1),
            (-1, 2),
            (2, -1),
            (1, -2),
            (-2, -1),
            (-1, -2),
        ] {
            let (ii, jj) = (i + di, j + dj);
            if ii < 0 || jj < 0 || ii >= gn as i64 || jj >= gn as i64 {
                continue;
            }
            let q = jj as usize * gn + ii as usize;
            if !open[q] {
                continue;
            }
            // (a long step must not jump over closed ground)
            if di.abs() + dj.abs() == 3 {
                let m = (j + dj / 2) as usize * gn + (i + di / 2) as usize;
                let m2 = (j + (dj + dj.signum()) / 2) as usize * gn
                    + (i + (di + di.signum()) / 2) as usize;
                if !open[m] || !open[m2] {
                    continue;
                }
            }
            let d = gkm * f64::from((di * di + dj * dj) as u8).sqrt();
            let grade = (e[q] - e[g]).abs() / (d * 1000.0);
            let hm = herd[q] && cover[q] != OPEN;
            let (max, cost) = if hm {
                (r.max_grade_herd, r.steep_cost_herd)
            } else {
                (r.max_grade, r.steep_cost)
            };
            if grade > max {
                continue;
            }
            let mut f = 1.0 + cost * (grade - r.easy_grade).max(0.0).powi(2);
            f *= r.cover_cost[cover[q] as usize] * pref[q];
            if on[q] {
                f *= r.reuse;
            }
            let mut dt = d * f;
            // (a ford costs more the wider the river)
            if river[q] > 0.0 && river[g] == 0.0 {
                dt += r.ford_km * (river[q] / r.ford_max_m).min(1.0);
            }
            let nt = t + dt;
            if best.get(&q).is_none_or(|&(bt, _)| nt < bt) {
                best.insert(q, (nt, g));
                heap.push(Reverse(((nt + h(q)).to_bits(), q)));
            }
        }
    }
    None
}
