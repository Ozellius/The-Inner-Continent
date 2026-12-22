//! Old glacial valleys (M1 step 2c-4i; user's maps of the Vénéon, Muzelle, Lavey and Étages
//! valleys, 10 Dec): in the 100 m pass, after the erosion and before the rivers are traced, the
//! ice of the last cold age digs the high valleys into deep U's.
//!
//! 1. Ice builds up where the cold age was well below freezing, runs down the valleys the
//!    erosion left and melts on warmer ground (as the world sheet's `glaciate`).
//! 2. Along each of its valleys a floor is set: it climbs gently from the low end, with a shelf
//!    and a steep lip under the head. A side glacier's floor hangs above the trunk's. More or
//!    less ice by place, so valleys end at all altitudes.
//! 3. The ground is cut to the floor and to walls that steepen to about 40 degrees; walls of
//!    neighbouring valleys meet in sharp ridges.
//! 4. Some floors are dug deeper behind a rock bar: a glacial lake.
//!
//! In any hard rock (user, 17 Dec: a massif high and cold enough for ice was carved all round,
//! whatever its rock and even if no ice is left today; only crystalline rock before). Not in
//! soft beds, whose valleys have worn open since, nor in the folded limestone strips, which
//! have their own forms. Only cut, never raised. All values Proposed.

use super::js::{exp, smoothc, sqrt};
use super::noise::{fbm, h2, rid};
use super::v2;
use super::world::priority_flood;

/// Seed offset of this module's noises.
const SEED: f64 = 1960.0;
/// A valley glacier from this much snowfield, km²; its cirque from this much.
const VALLEY: f64 = 1.2;
const HEAD: f64 = 0.25;
/// A small side glacier that never reaches `VALLEY` is kept with this chance (side cirques).
const SIDE: f64 = 0.3;
/// Wall slope far from the floor.
const WALL: f64 = 0.9;

/// Carves the old glacial valleys into the 100 m ground `e`, in hard rock. `keep` is how
/// far each cell's ground is left as it is (folded limestone, 0 to 1). Marks the carved ground
/// in `ice` (0 to 1) and returns the cells of the lake basins it dug.
#[allow(clippy::too_many_arguments)]
pub fn carve(
    e: &mut [f32],
    ice: &mut [f32],
    glac: &mut [f32],
    sea: &[u8],
    lith: &[u8],
    keep: &[f32],
    p: &[f32],
    t: &[f32],
    t_at: &[f32],
    n: usize,
    gk: f64,
    sd: f64,
) -> Vec<bool> {
    let nn = n * n;
    let s = sd + SEED;
    let cell = gk * gk;
    let mut lakes = vec![false; nn];
    let xy = |k: usize| (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
    // how far the rock is crystalline, over half a kilometre: the walls fade into other rock
    let crys = v2::smooth(
        &(0..nn)
            .map(|k| f64::from(u8::from(lith[k] == v2::CRYSTALLINE)))
            .collect::<Vec<f64>>(),
        n,
        (0.3 / gk).round() as usize,
    );
    let hard = v2::smooth(
        &(0..nn)
            .map(|k| f64::from(u8::from(lith[k] != v2::SOFT)))
            .collect::<Vec<f64>>(),
        n,
        (0.3 / gk).round() as usize,
    );
    // the relief around (3 km)
    let sweep = |e: &[f32]| {
        let g: Vec<f32> = (0..nn)
            .map(|k| if sea[k] != 0 { 0.0 } else { e[k] })
            .collect();
        let r = (1.5 / gk).round() as usize;
        (
            super::midmtn::sweep(&g, n, r, f32::min),
            super::midmtn::sweep(&g, n, r, f32::max),
        )
    };
    let (lo, hi) = sweep(e);
    // an irregular massif (user, 11 Dec): its upper slopes carry rough spurs and knobs, more in
    // some parts than in others (raised only, so no hollow is dug)
    for k in 0..nn {
        let rel = f64::from(hi[k] - lo[k]);
        if sea[k] != 0 || rel < 0.4 || crys[k] < 0.3 {
            continue;
        }
        let (x, y) = xy(k);
        let hr = (f64::from(e[k] - lo[k]) / rel).clamp(0.0, 1.0);
        let part = smoothc(0.42, 0.58, fbm(x / 6.0, y / 6.0, s + 22.0, 2));
        let (wx, wy) = (
            x + 0.8 * (fbm(x / 1.5, y / 1.5, s + 23.0, 2) - 0.5),
            y + 0.8 * (fbm(x / 1.5, y / 1.5, s + 24.0, 2) - 0.5),
        );
        // (eased in from 400 m of relief: cut off there, it left right-angled steps up to 80 m
        // high along the box the relief is read in; user, 22 Dec)
        let up = 0.2
            * rel
            * smoothc(0.4, 0.65, rel)
            * part
            * smoothc(0.35, 0.7, hr)
            * smoothc(0.3, 0.8, crys[k]);
        e[k] += (up * rid(wx / 2.2, wy / 2.2, s + 25.0, 3) * (1.0 - f64::from(keep[k]).min(1.0)))
            as f32;
    }
    // the ice ran thick over the low ridges: it follows a ground bent by a noise, so valleys run
    // aslant into each other and not side by side down the slope
    let bent: Vec<f32> = (0..nn)
        .map(|k| {
            let (x, y) = (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
            let high = smoothc(0.2, 0.9, f64::from(e[k]));
            e[k] + (0.7 * (fbm(x / 4.5, y / 4.5, s + 10.0, 2) - 0.5) * high) as f32
        })
        .collect();
    let fz = priority_flood(&bent, sea, n);
    let mut order: Vec<usize> = (0..nn).filter(|&k| sea[k] == 0).collect();
    order.sort_by(|&a, &b| fz[b].total_cmp(&fz[a]).then(a.cmp(&b)));
    // ice, km² of snowfield, down the valleys
    let mut flux = vec![0f64; nn];
    let mut down = vec![usize::MAX; nn];
    for &k in &order {
        // (each massif, side and valley had more or less ice, so some glaciers reached far down
        // and others stopped high)
        let (x, y) = (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
        let cool = super::climate::COLD_AGE + 9.0 * (fbm(x / 4.0, y / 4.0, s + 11.0, 2) - 0.5);
        let ta = f64::from(t[k]) - 6.5 * (f64::from(e[k]) - f64::from(t_at[k])) - cool;
        flux[k] += super::climate::old_ice(ta, f64::from(p[k])) * cell;
        flux[k] = (flux[k] - 0.05 * ta.max(0.0) * gk).max(0.0);
        let (d, _) = v2::receiver(&fz, n, k, gk, s);
        if d >= 0 && sea[d as usize] == 0 {
            down[k] = d as usize;
            flux[d as usize] += flux[k];
        }
    }
    let on = |k: usize| flux[k] >= HEAD && lith[k] != v2::SOFT && f64::from(keep[k]) < 0.3;
    if !(0..nn).any(|k| flux[k] >= VALLEY) {
        return lakes;
    }
    let at = |k: usize| (((k % n) as f64 + 0.5) * gk, ((k / n) as f64 + 0.5) * gk);
    // the valleys as lines of cells, head to junction
    let mut ups = vec![0u8; nn];
    let mut main_up = vec![usize::MAX; nn];
    for k in 0..nn {
        if on(k) && down[k] != usize::MAX {
            let d = down[k];
            ups[d] = ups[d].saturating_add(1);
            if main_up[d] == usize::MAX || flux[k] > flux[main_up[d]] {
                main_up[d] = k;
            }
        }
    }
    let mut out: Vec<f32> = e.to_vec();
    let mut mark = vec![0f32; nn];
    let mut cutk = vec![false; nn];
    let mut lines: Vec<(f64, Vec<usize>)> = Vec::new();
    for (start, &up) in ups.iter().enumerate() {
        // a line runs from a head down to the first valley it is not the main feeder of
        if !on(start) || up != 0 {
            continue;
        }
        let mut line = vec![start];
        let mut k = start;
        while down[k] != usize::MAX && on(down[k]) {
            let d = down[k];
            line.push(d);
            if main_up[d] != k {
                break;
            }
            k = d;
        }
        let most = line[..line.len() - 1]
            .iter()
            .map(|&k| flux[k])
            .fold(0.0, f64::max);
        let (sx, sy) = ((start % n) as f64, (start / n) as f64);
        if line.len() < 5
            || most < VALLEY * (0.6 + 2.2 * h2(sx, sy, s + 12.0)) && h2(sx, sy, s + 2.0) > SIDE
        {
            continue;
        }
        lines.push((most, line));
    }
    // the trunks first: a side valley is hung over the floor it joins
    lines.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1[0].cmp(&b.1[0])));
    // broad, gently rolling ground above today's snow line: the country of an ice cap
    let frozen: Vec<f64> = (0..nn)
        .map(|k| {
            let cold = f64::from(t[k]) - 6.5 * (f64::from(e[k]) - f64::from(t_at[k]));
            smoothc(-3.0, -6.0, cold) * crys[k]
        })
        .collect();
    let cap: Vec<f64> = {
        let c: Vec<f64> = (0..nn)
            .map(|k| smoothc(0.75, 0.45, f64::from(hi[k] - lo[k])) * frozen[k])
            .collect();
        v2::smooth(&c, n, (0.4 / gk).round() as usize)
    };
    // lobes: a valley too near a bigger one is left out, so broad high ground is cut into a few
    // valleys with the old plateau left between them and not planed flat by many side by side
    // (user, 11 Dec); 0.8 to 1.9 km apart, by place
    let mut taken = vec![false; nn];
    lines.retain(|(_, line)| {
        let m = line.len() * 6 / 10;
        if line[..m].iter().filter(|&&k| taken[k]).count() * 10 > m * 4 {
            return false;
        }
        for &k in line {
            let (x, y) = at(k);
            let gap = 0.8 + 1.1 * smoothc(0.35, 0.65, fbm(x / 5.0, y / 5.0, s + 29.0, 2));
            let gap = gap + 0.7 * cap[k];
            let r = (gap / gk) as i64;
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            for b in (j - r).max(0)..=(j + r).min(n as i64 - 1) {
                for a in (i - r).max(0)..=(i + r).min(n as i64 - 1) {
                    if (a - i).pow(2) + (b - j).pow(2) <= r * r {
                        taken[b as usize * n + a as usize] = true;
                    }
                }
            }
        }
        true
    });
    // between an ice cap's outlet lobes the ground stands as plateaus with a low dome on each,
    // higher the farther from the lobes (so no hollow is closed)
    let mut far = vec![f64::MAX; nn];
    for (_, line) in &lines {
        for &k in line {
            far[k] = 0.0;
        }
    }
    let dg = gk * std::f64::consts::SQRT_2;
    for pass in 0..2 {
        for m in 0..nn {
            let k = if pass == 0 { m } else { nn - 1 - m };
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            let o: i64 = if pass == 0 { -1 } else { 1 };
            for (di, dj, w) in [(o, 0, gk), (0, o, gk), (o, o, dg), (-o, o, dg)] {
                let (a, b) = (i + di, j + dj);
                if a >= 0 && b >= 0 && a < n as i64 && b < n as i64 {
                    far[k] = far[k].min(far[b as usize * n + a as usize] + w);
                }
            }
        }
    }
    for k in 0..nn {
        if sea[k] == 0 && cap[k] > 0.0 && far[k] < f64::MAX {
            let (x, y) = xy(k);
            let d = far[k] * (0.75 + 0.5 * fbm(x / 1.2, y / 1.2, s + 36.0, 3));
            let up = 0.24 * smoothc(0.35, 0.7, d) + 0.16 * smoothc(0.6, 2.2, d);
            e[k] += (cap[k] * up) as f32;
        }
    }
    // (a hollow closed between two plateaus is filled into a dome of its own)
    let fz = priority_flood(e, sea, n);
    for k in 0..nn {
        let deep = fz[k] - e[k];
        if sea[k] == 0 && frozen[k] > 0.0 && deep > 0.004 {
            e[k] += (deep + 0.6 * deep.min(0.2)) * (3.0 * frozen[k]).min(1.0) as f32;
        }
    }
    // (and their edges are softened)
    for _ in 0..5 {
        let b = e.to_vec();
        for k in 0..nn {
            let (i, j) = (k % n, k / n);
            let w = frozen[k].min(1.0) as f32;
            if sea[k] == 0 && w > 0.0 && i > 0 && j > 0 && i < n - 1 && j < n - 1 {
                let lap = b[k - 1] + b[k + 1] + b[k - n] + b[k + n] - 4.0 * b[k];
                e[k] = b[k] + 0.2 * w * lap;
            }
        }
    }
    out.copy_from_slice(e);
    let mut zl = vec![f64::MAX; nn];
    for (_, line) in &lines {
        let start = line[0];
        let (sx, sy) = ((start % n) as f64, (start / n) as f64);
        // the axis smoothed: the ice cut the corners (the ends stay)
        let mut p: Vec<(f64, f64)> = line.iter().map(|&k| at(k)).collect();
        for _ in 0..2 {
            let q = p.clone();
            for (i, v) in p.iter_mut().enumerate() {
                let r = 7.min(i).min(q.len() - 1 - i);
                let (mut a, mut b) = (0.0, 0.0);
                for w in &q[i - r..=i + r] {
                    (a, b) = (a + w.0, b + w.1);
                }
                let m = (2 * r + 1) as f64;
                *v = (a / m, b / m);
            }
        }
        // the floor along it. From the low end up it climbs gently, as deep as the ice was
        // strong; a side valley's hangs 80 to 300 m over the trunk's
        let len = line.len();
        let ground = |i: usize| f64::from(e[line[i]]);
        let ds = |i: usize| (p[i + 1].0 - p[i].0).hypot(p[i + 1].1 - p[i].1);
        let end = line[len - 1];
        let mut z = vec![0f64; len];
        z[len - 1] = if zl[end] < f64::MAX {
            let share = flux[line[len - 2]] / flux[end].max(1e-9);
            let hang = (0.08 + 0.22 * h2(sx, sy, s + 4.0)) * smoothc(0.7, 0.35, share);
            (zl[end] + hang).min(ground(len - 1))
        } else {
            ground(len - 1)
        };
        let mut arc = vec![0f64; len];
        for i in 1..len {
            arc[i] = arc[i - 1] + ds(i - 1);
        }
        for i in (0..len - 1).rev() {
            let k = line[i];
            let rel = f64::from(hi[k] - lo[k]);
            let deep =
                (0.3 + 0.7 * smoothc(0.6, 5.0, flux[k])).min(0.85 * rel) * smoothc(0.25, 0.5, rel);
            // (some parts keep their old shape, barely deepened)
            let deep = deep
                * (0.2 + 0.8 * smoothc(0.38, 0.5, fbm(p[i].0 / 7.0, p[i].1 / 7.0, s + 20.0, 2)));
            z[i] = ground(i).min((ground(i) - deep).max(z[i + 1] + 0.06 * ds(i)));
        }
        // the cirque at its head, and in a long valley a second tread under it: a shelf nearly
        // level, then a steep lip down to the floor below
        let mut shelves: Vec<(usize, f64)> = Vec::new();
        let mut from = 0usize;
        for q in 0..if h2(sx, sy, s + 19.0) > 0.65 {
            0
        } else if arc[len - 1] > 7.0 {
            2
        } else {
            1
        } {
            let l = 0.6 + 0.6 * h2(sx, sy, s + 5.0 + q as f64);
            let Some(to) = (from..len).find(|&i| arc[i] - arc[from] >= l) else {
                break;
            };
            if to + 4 >= len {
                break;
            }
            let lip = ground(to) - (0.1 + 0.08 * h2(sx, sy, s + 7.0 + q as f64));
            // (only where the valley below is well under it)
            if lip - z[(to + 4).min(len - 1)] > 0.06 {
                for i in from..len {
                    let up = if i <= to {
                        lip + 0.05 * (arc[to] - arc[i])
                    } else {
                        lip - 0.9 * (arc[i] - arc[to])
                    };
                    z[i] = z[i].max(up).min(ground(i));
                }
                shelves.push(((from * 2 + to) / 3, l));
            }
            let Some(nx) = (to..len).find(|&i| arc[i] - arc[to] >= 1.2) else {
                break;
            };
            from = nx;
        }
        for i in 1..len {
            z[i] = z[i].min(z[i - 1]);
        }
        // a lake in three valleys of five, behind a rock bar, on a shelf or on the floor
        let mut wide = vec![0f64; len];
        if h2(sx, sy, s + 14.0) < 0.6 {
            let c = match shelves.last() {
                Some(&(i, _)) if h2(sx, sy, s + 15.0) < 0.6 => i,
                _ => ((0.3 + 0.5 * h2(sx, sy, s + 16.0)) * len as f64) as usize,
            };
            let half = 0.25 + 0.4 * h2(sx, sy, s + 17.0);
            let i0 = (0..=c).find(|&i| arc[c] - arc[i] <= half).unwrap_or(c);
            let i1 = (c..len).rfind(|&i| arc[i] - arc[c] <= half).unwrap_or(c);
            let bar = (i1..len).rfind(|&i| arc[i] - arc[i1] <= 0.4).unwrap_or(i1);
            let level = z[i1];
            let warm = f64::from(t[line[c]]) - 6.5 * (level - f64::from(t_at[line[c]]));
            // (no lake where the ice still lies, nor where the ground is too low for the bar)
            if i1 > i0 + 2 && bar + 1 < len && warm > -1.0 && ground(bar) >= level {
                let deep = 0.035 + 0.045 * h2(sx, sy, s + 18.0);
                for i in i0..=bar {
                    if i <= i1 {
                        let u = (i - i0) as f64 / (i1 - i0) as f64;
                        z[i] = level - deep * 4.0 * u * (1.0 - u);
                        wide[i] = 0.24
                            * u.sqrt()
                            * (1.0 - u).sqrt()
                            * (0.2 + 1.4 * fbm(p[i].0 / 0.35, p[i].1 / 0.35, s + 28.0, 2));
                        lakes[line[i]] = true;
                    } else {
                        z[i] = level;
                    }
                }
            }
        }
        for i in 0..len {
            zl[line[i]] = zl[line[i]].min(z[i]);
        }
        let dir = |i: usize| {
            let a = p[i];
            let b = p[(i + 6).min(p.len() - 1)];
            let (u, v) = (b.0 - a.0, b.1 - a.1);
            let l = u.hypot(v).max(1e-9);
            (u / l, v / l)
        };
        for (i, &(x, y)) in p.iter().enumerate() {
            let (ax, ay) = dir(i);
            let w0 = (0.05 + 0.045 * sqrt(flux[line[i]])).min(0.2)
                * (0.5 + fbm(x / 0.9, y / 0.9, s + 13.0, 2))
                + wide[i];
            let w0 = w0.max(0.12);
            let (ci, cj) = ((x / gk) as i64, (y / gk) as i64);
            let rad = (2.4 / gk) as i64;
            for dj in -rad..=rad {
                for di in -rad..=rad {
                    let (a, b) = (ci + di, cj + dj);
                    if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                        continue;
                    }
                    let q = b as usize * n + a as usize;
                    if sea[q] != 0 || f64::from(out[q]) <= z[i] {
                        continue;
                    }
                    let (qx, qy) = at(q);
                    let d = (qx - x).hypot(qy - y);
                    // (the cheap bound first: no wall is steeper than 1)
                    if d > 2.4 {
                        continue;
                    }
                    let xw = (d - w0).max(0.0);
                    // (up the valley it is steeper: the lips of the treads)
                    let back = -((qx - x) * ax + (qy - y) * ay) / d.max(1e-9);
                    let xw = xw * (1.0 + 0.4 * smoothc(0.6, 0.95, back));
                    let wall = WALL * xw - 0.75 * 0.2 * (1.0 - exp(-xw / 0.2));
                    if z[i] + 0.36 * wall - 0.06 >= f64::from(out[q]) {
                        continue;
                    }
                    // no two sides alike (user, 11 Dec): cliffs here, long ramps there, steeper on
                    // the shaded side; some walls in steps, a ledge under each face
                    let side = fbm(qx / 1.3, qy / 1.3, s + 3.0, 3);
                    let shade = (qy - y) / d.max(1e-9);
                    let wild = (0.4 + 1.1 * smoothc(0.28, 0.72, side)) * (1.0 + 0.2 * shade)
                        + 0.5 * (fbm(qx / 0.5, qy / 0.5, s + 38.0, 2) - 0.5);
                    let wild = wild.max(0.4);
                    let wall = {
                        let step = 0.13 + 0.14 * fbm(qx / 2.5, qy / 2.5, s + 39.0, 2);
                        let u = (wall + 0.2 * fbm(qx / 0.7, qy / 0.7, s + 40.0, 2)) / step;
                        let f = u - u.floor();
                        let ledge = step * (smoothc(0.35, 1.0, f) - f);
                        let some = smoothc(0.5, 0.62, fbm(qx / 1.8, qy / 1.8, s + 41.0, 2));
                        (wall + some * ledge * smoothc(0.05, 0.2, wall)).max(0.0)
                    };
                    let free = (1.0 - f64::from(keep[q]).min(1.0)) * smoothc(0.3, 0.8, hard[q]);
                    if free <= 0.0 {
                        continue;
                    }
                    // buttresses and couloirs on the walls, capes on the shores
                    let rough = 0.2 * rid(qx / 0.8, qy / 0.8, s + 26.0, 3) * smoothc(0.1, 0.6, xw)
                        + 0.22
                            * (fbm(qx / 0.4, qy / 0.4, s + 27.0, 2) - 0.4).max(0.0)
                            * smoothc(0.0, 0.08, d - 0.6 * w0);
                    let eq = f64::from(e[q]);
                    let to = eq + (z[i] + wild * wall + rough - eq) * free.min(1.0);
                    if to < f64::from(out[q]) {
                        out[q] = to.max(0.002) as f32;
                        cutk[q] = true;
                        mark[q] = mark[q].max(smoothc(0.9, 0.3, d) as f32);
                        glac[q] = glac[q].max(smoothc(2.2, 1.2, d) as f32);
                    }
                }
            }
        }
    }
    // (the cells left beside the cuts too, or they stand as pegs on the ridges)
    let near: Vec<bool> = (0..nn)
        .map(|k| {
            let (i, j) = (k % n, k / n);
            cutk[k]
                || i > 0
                    && j > 0
                    && i < n - 1
                    && j < n - 1
                    && (cutk[k - 1] || cutk[k + 1] || cutk[k - n] || cutk[k + n])
        })
        .collect();
    // the scars soften: rounded foot and shoulders
    for _ in 0..5 {
        let b = out.clone();
        for k in 0..nn {
            let (i, j) = (k % n, k / n);
            if !near[k] || i == 0 || j == 0 || i == n - 1 || j == n - 1 {
                continue;
            }
            let lap = b[k - 1] + b[k + 1] + b[k - n] + b[k + n] - 4.0 * b[k];
            out[k] = (b[k] + 0.15 * lap).min(e[k]);
        }
    }
    // some parts have rounded summits: their crests are worn down, their floors left
    let part = |k: usize| {
        let (x, y) = xy(k);
        fbm(x / 5.0, y / 5.0, s + 21.0, 2)
    };
    let close = v2::smooth(
        &cutk
            .iter()
            .map(|&c| f64::from(u8::from(c)))
            .collect::<Vec<f64>>(),
        n,
        (0.4 / gk).round() as usize,
    );
    let worn: Vec<f32> = (0..nn)
        .map(|k| (smoothc(0.52, 0.64, part(k)) * smoothc(0.05, 0.5, close[k]) * crys[k]) as f32)
        .collect();
    let mut soft = out.clone();
    for _ in 0..24 {
        let b = soft.clone();
        for k in 0..nn {
            let (i, j) = (k % n, k / n);
            if sea[k] == 0 && i > 0 && j > 0 && i < n - 1 && j < n - 1 {
                soft[k] = b[k] + 0.2 * (b[k - 1] + b[k + 1] + b[k - n] + b[k + n] - 4.0 * b[k]);
            }
        }
    }
    for k in 0..nn {
        out[k] += (soft[k] - out[k]).min(0.0) * worn[k];
    }
    // and some have horns: where crests meet, a summit is a pyramid of three or four faces
    let (lo, hi) = sweep(&out);
    let r = (0.8 / gk).round() as usize;
    let tops = super::midmtn::sweep(&out, n, r, f32::max);
    let mut horns = Vec::new();
    for k in 0..nn {
        let (i, j) = (k % n, k / n);
        let rel = f64::from(hi[k] - lo[k]);
        if sea[k] != 0
            || out[k] < tops[k]
            || rel < 0.7
            || crys[k] < 0.7
            || f64::from(keep[k]) > 0.2
            || part(k) > 0.5
            || h2(i as f64, j as f64, s + 30.0) > 0.45
        {
            continue;
        }
        // (with a carved valley under it)
        let w = (0.7 / gk) as usize;
        if (j.saturating_sub(w)..(j + w).min(n))
            .any(|b| (i.saturating_sub(w)..(i + w).min(n)).any(|a| cutk[b * n + a]))
        {
            horns.push((
                k,
                (0.1 + 0.1 * h2(i as f64, j as f64, s + 31.0)) * (rel / 1.2).min(1.2),
            ));
        }
    }
    for (k, h) in horns {
        let (cx, cy) = xy(k);
        let (i, j) = ((k % n) as i64, (k / n) as i64);
        let id = (i as f64, j as f64);
        let faces = if h2(id.0, id.1, s + 32.0) < 0.5 { 3 } else { 4 };
        let turn = h2(id.0, id.1, s + 33.0) * std::f64::consts::TAU;
        let wide = 0.45 + 0.3 * h2(id.0, id.1, s + 34.0);
        let w = (1.6 / gk) as i64;
        for b in (j - w).max(0)..=(j + w).min(n as i64 - 1) {
            for a in (i - w).max(0)..=(i + w).min(n as i64 - 1) {
                let q = b as usize * n + a as usize;
                let (dx, dy) = (xy(q).0 - cx, xy(q).1 - cy);
                // (rounded corners, broken by a noise: not a drawn pyramid)
                let mut d = 0.75
                    * dx.hypot(dy)
                    * (0.7 + 0.6 * fbm(xy(q).0 / 0.4, xy(q).1 / 0.4, s + 37.0, 3));
                for f in 0..faces {
                    let t = turn
                        + (f as f64 + 0.35 * (h2(id.0 + f as f64, id.1, s + 35.0) - 0.5))
                            * std::f64::consts::TAU
                            / faces as f64;
                    d = d.max(dx * super::js::cos(t) + dy * super::js::sin(t));
                }
                let u = (1.0 - d / wide).max(0.0);
                if sea[q] == 0 {
                    out[q] += (h * u * u) as f32;
                }
            }
        }
    }
    e.copy_from_slice(&out);
    for k in 0..nn {
        ice[k] = ice[k].max(mark[k]);
    }
    lakes
}
