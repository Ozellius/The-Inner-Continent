//! The river network as lines (M1 step 2b), traced once on the whole world from the global
//! pass. Tiles only draw rivers and cut their channels; they never decide where water goes.
//!
//! Design (Water): channel width from discharge; junctions share the exact same point; a
//! stream wanders with a drifting bend length (about 11 channel widths), a shorter second wave
//! and a small wobble, and each bank limits the swing, so streams stay straight in V valleys
//! and meander on open floors.
//!
//! 1. Every land cell draining at least 1 km² carries a stream. The network is cut into
//!    reaches between sources, junctions and outlets (sea or map edge).
//! 2. Each reach is smoothed (corner cutting, ends fixed), resampled every 20 m, then given its
//!    wander, which fades to nothing at both ends so junctions stay exact.
//! 3. The water level of each point comes from the filled surface of the global pass: it never
//!    rises downstream, and smoothing keeps it so (points are averages of their neighbours).

use super::global::{Global, channel_width};
use super::js::{atan2, cos, farther, hypot, sin, smoothc};
use super::noise::{fbm, h2};
use super::world::priority_flood;

/// Smallest drainage area that carries a stream, km².
pub const MIN_AREA: f64 = 1.0;
/// How far a channel's banks reach beyond its half-width, km.
pub const BANK: f64 = 0.06;

/// How far the banks of a channel `w` m wide reach beyond its half-width, km: 60 m for a
/// stream, more for a big river, whose banks are low and gentle (user, 7 Dec: soft banks where
/// the floor allows), up to 260 m.
pub fn bank(w: f64) -> f64 {
    BANK + (0.35 * w / 1000.0).min(0.2)
}

/// A point of a river line.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct RPoint {
    /// Position, km.
    pub x: f64,
    pub y: f64,
    /// Water level, km.
    pub z: f64,
    /// Channel width, m.
    pub w: f64,
    /// Flow all year (`Global::flow`): below 1 the stream is intermittent.
    pub f: f64,
}

impl RPoint {
    /// Runs only part of the year: a seasonal brook, or a dry wash when its bed is 6 m or wider.
    pub fn intermittent(&self) -> bool {
        self.f < 1.0
    }
}

/// A river between two nodes (source, junction, outlet). Points run downstream.
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Reach {
    pub pts: Vec<RPoint>,
}

/// The network, with the reaches near each 1 km tile listed for quick lookup.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Network {
    pub reaches: Vec<Reach>,
    /// Tiles per side.
    pub nt: usize,
    /// For each tile (row by row), the reaches whose channel or banks may touch it.
    pub index: Vec<Vec<u32>>,
    /// Trunks (detail pass, TRANSMISSION 256): reaches at least `TRUNK_W` wide somewhere, and
    /// every reach downstream of one. Their valleys are resolved at 100 m, so they stay as
    /// traced; smaller streams are routed again on the 20 m surface.
    pub trunk: Vec<bool>,
}

/// Width from which a reach is a trunk, m (the Atlas's river class; brooks are narrower).
pub const TRUNK_W: f64 = 6.0;

/// The trunk flag of each reach: wide enough, or downstream of one that is (a reach ends where
/// the next one starts, at the very same point).
fn trunks(reaches: &[Reach]) -> Vec<bool> {
    let key = |p: &RPoint| ((p.x * 1e5).round() as i64, (p.y * 1e5).round() as i64);
    let mut start = std::collections::HashMap::new();
    for (ri, r) in reaches.iter().enumerate() {
        start.entry(key(&r.pts[0])).or_insert(ri);
    }
    let mut t: Vec<bool> = reaches
        .iter()
        .map(|r| r.pts.iter().any(|p| p.w >= TRUNK_W))
        .collect();
    for ri in 0..reaches.len() {
        if !t[ri] {
            continue;
        }
        let mut cur = ri;
        let mut guard = 0;
        while let Some(&nx) = start.get(&key(reaches[cur].pts.last().unwrap())) {
            if nx == cur || guard > 100_000 {
                break;
            }
            t[nx] = true;
            cur = nx;
            guard += 1;
        }
    }
    t
}

impl Network {
    pub fn near(&self, ti: usize, tj: usize) -> &[u32] {
        &self.index[tj.min(self.nt - 1) * self.nt + ti.min(self.nt - 1)]
    }

    /// The water as finally drawn (detail pass): this network's trunks and the streams routed
    /// at 20 m. The cover reads its banks, green bands and oases from it, so the vegetation
    /// follows the rivers on the map (user, 6 Dec, TRANSMISSION 262).
    pub fn with_routed(&self, routed: &[Vec<RPoint>]) -> Network {
        let mut reaches: Vec<Reach> = Vec::new();
        let mut trunk = Vec::new();
        for (ri, r) in self.reaches.iter().enumerate() {
            if self.trunk.get(ri).copied().unwrap_or(false) {
                reaches.push(r.clone());
                trunk.push(true);
            }
        }
        for l in routed {
            if l.len() >= 2 {
                reaches.push(Reach { pts: l.clone() });
                trunk.push(false);
            }
        }
        Network {
            index: index_of(&reaches, self.nt),
            reaches,
            nt: self.nt,
            trunk,
        }
    }
}

/// Bilinear read of the global height, km, at a point in km.
fn height(g: &Global, x: f64, y: f64) -> f64 {
    let gk = g.m / 1000.0;
    let n = g.n;
    let fx = (x / gk - 0.5).clamp(0.0, n as f64 - 1.0);
    let fy = (y / gk - 0.5).clamp(0.0, n as f64 - 1.0);
    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
    let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
    let at = |i: usize, j: usize| f64::from(g.e[j * n + i]);
    let a = at(x0, y0) * (1.0 - tx) + at(x1, y0) * tx;
    let b = at(x0, y1) * (1.0 - tx) + at(x1, y1) * tx;
    a * (1.0 - ty) + b * ty
}

/// Corner cutting (Chaikin), ends kept. Keeps a falling water level falling.
pub(super) fn smooth(p: &[RPoint]) -> Vec<RPoint> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let mix = |a: &RPoint, b: &RPoint, t: f64| RPoint {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        z: a.z + (b.z - a.z) * t,
        w: a.w + (b.w - a.w) * t,
        f: a.f + (b.f - a.f) * t,
    };
    let mut out = vec![p[0]];
    for s in p.windows(2) {
        out.push(mix(&s[0], &s[1], 0.25));
        out.push(mix(&s[0], &s[1], 0.75));
    }
    out.push(p[p.len() - 1]);
    out
}

/// Points every `step` km along the line (ends kept).
pub(super) fn resample(p: &[RPoint], step: f64) -> Vec<RPoint> {
    let mut out = vec![p[0]];
    let mut carry = 0.0;
    for s in p.windows(2) {
        let (a, b) = (s[0], s[1]);
        let len = hypot(b.x - a.x, b.y - a.y);
        let mut t = step - carry;
        while t < len {
            let f = t / len;
            out.push(RPoint {
                x: a.x + (b.x - a.x) * f,
                y: a.y + (b.y - a.y) * f,
                z: a.z + (b.z - a.z) * f,
                w: a.w + (b.w - a.w) * f,
                f: a.f + (b.f - a.f) * f,
            });
            t += step;
        }
        carry = len - (t - step);
    }
    let last = p[p.len() - 1];
    let prev = out[out.len() - 1];
    if hypot(last.x - prev.x, last.y - prev.y) > 1e-6 {
        out.push(last);
    } else {
        let k = out.len() - 1;
        out[k] = last;
    }
    out
}

/// Averages positions over ±`r` points (fewer near the ends, which stay fixed), so the 8
/// directions of the 100 m grid become the real direction of the valley. Levels and widths
/// keep their place along the line, so the level still never rises.
pub(super) fn ease(p: &mut [RPoint], r: usize) {
    let n = p.len();
    if n < 3 {
        return;
    }
    let base: Vec<RPoint> = p.to_vec();
    for (i, pi) in p.iter_mut().enumerate().take(n - 1).skip(1) {
        let k = r.min(i).min(n - 1 - i);
        let (mut sx, mut sy) = (0.0, 0.0);
        for q in base.iter().take(i + k + 1).skip(i - k) {
            sx += q.x;
            sy += q.y;
        }
        let c = (2 * k + 1) as f64;
        pi.x = sx / c;
        pi.y = sy / c;
    }
}

/// The wander: a sideways offset along the reach, large on open floors, none in steep valleys,
/// fading to nothing at both ends. Each bend draws its own length and size. On wide open floors
/// some stretches of a stream that runs all year grow round, near-closed loops: the line is also
/// pulled back and forth along its course, which narrows the neck of each bend.
fn wander(p: &mut [RPoint], g: &Global, seed: f64, room: &[f64], fac: &[f64]) {
    use std::f64::consts::PI;
    let n = p.len();
    if n < 4 {
        return;
    }
    let mut s_at = vec![0.0; n];
    for i in 1..n {
        s_at[i] = s_at[i - 1] + hypot(p[i].x - p[i - 1].x, p[i].y - p[i - 1].y);
    }
    let total = s_at[n - 1];
    let base: Vec<RPoint> = p.to_vec();
    let mut phase = 2.0 * PI * h2(seed, 1.0, 7.0);
    for i in 1..n - 1 {
        let q = base[i];
        let s = s_at[i];
        let lam_w = 11.0 * q.w / 1000.0; // bend length from the width, km
        // (a small river's bends are drawn no shorter than they can be drawn round)
        let lam = lam_w.max(0.26);
        // the bend length drifts along the river, and each bend (half wave) draws its own
        // length, size and shape; they change only where the offset crosses the line (sin = 0)
        let bend = (phase / PI).floor();
        let drift = 0.75 + 0.5 * fbm(s / (6.0 * lam), seed, 31.0, 2);
        // (from short bends to long reaches: most are short, a few three times longer)
        let own = 0.5 + 1.5 * h2(bend, seed, 43.0).powi(2);
        // never under 200 m: shorter bends drew as zigzags on the 20 m points (user, 7 Dec: too
        // pointy)
        let lam_e = (lam * drift * own).max(0.2);
        phase += 2.0 * PI * (s - s_at[i - 1]) / lam_e;
        // open floor: the 100 m surface is nearly flat across a few hundred metres
        let h = 0.15;
        let sx = (height(g, q.x + h, q.y) - height(g, q.x - h, q.y)) / (2.0 * h);
        let sy = (height(g, q.x, q.y + h) - height(g, q.x, q.y - h)) / (2.0 * h);
        // multi-convex rainforest hills (2c-4g; user, 7 Dec: meanders do not fit a country of
        // domes): no loops, a lower, irregular winding between the domes
        let domes = smoothc(0.15, 0.3, super::tropical::k(g, q.x, q.y));
        let open = smoothc(0.08, 0.015, hypot(sx, sy)) * (1.0 - 0.55 * domes);
        // streams that run all year meander; intermittent beds only sway; braided beds do not
        // wander (design: braided rivers, 2c-3)
        let (ia, ib) = (i.saturating_sub(10), (i + 10).min(n - 1));
        let grad = (base[ia].z - base[ib].z) / (s_at[ib] - s_at[ia]).max(0.02);
        let braid = smoothc(
            0.2,
            0.5,
            super::valleys::braid_score(g, q.x, q.y, q.w, grad),
        );
        let year = smoothc(0.6, 1.0, q.f) * (1.0 - braid);
        // round loops: on open floors, along some stretches, about every other bend there
        let stretch = smoothc(0.4, 0.6, fbm(s / (10.0 * lam), seed, 47.0, 2));
        let loopy = smoothc(0.3, 0.6, open * year * stretch)
            * if h2(bend, seed, 49.0) < 0.55 {
                1.0
            } else {
                0.0
            }
            * (1.0 - domes);
        let size = 0.25 + 1.05 * h2(bend, seed, 45.0);
        // the river winds along some stretches and runs nearly straight along others
        let quiet = 0.5 + 0.5 * smoothc(0.35, 0.6, fbm(s / (7.0 * lam), seed, 53.0, 2));
        // (C9, Proposed: a little wider than before, 0.25 of the bend length up to 150 m)
        let plain = (0.3 * lam_e).min(0.2) * size * quiet * (0.4 + 0.6 * year);
        // loops too draw their own size, from a shallow horseshoe to a near-closed ring
        let round = ((0.28 + 0.22 * h2(bend, seed, 51.0)) * lam_e).min(0.2);
        // (on a braided bed the main thread runs with the bed: C10, Proposed)
        let amp = (open * (plain + (round - plain) * loopy) + 0.008 * (1.0 - open)) * (1.0 - braid);
        let ends = smoothc(0.0, 1.5 * lam, s.min(total - s));
        let skew = 0.6 * (h2(bend, seed, 55.0) - 0.5);
        let bends = amp
            * ends
            // (a third harmonic broadens the crests: round bends, not pointed ones)
            // (each bend leans upstream or downstream)
            * ((sin(phase + skew * sin(phase)) + 0.1 * sin(3.0 * phase)) * (0.5 + 0.5 * open)
                + 0.2 * sin(2.3 * phase + 1.0) * open * (1.0 - loopy)
                + 1.2 * (1.0 - 0.7 * loopy) * (fbm(s / (1.5 * lam), seed, 37.0, 2) - 0.5));
        // every stream also drifts gently with the ground, on a few hundred metres
        let swing = 0.06 * ends * (fbm(s / 0.4, seed, 41.0, 2) - 0.5)
            // and its course swings over a kilometre or two, more on open ground
            + (0.06 + 0.3 * open) * ends * (fbm(s / 1.5, seed, 57.0, 2) - 0.5);
        // the pull along the course, strong enough to turn the line back only in loops
        let beta = 0.85 * loopy * open * (round / (0.4 * lam_e)).min(1.0);
        let mut along = -beta * lam_e / (2.0 * PI) * ends * sin(2.0 * phase);
        // never more than 40% of the way to another stream, so streams never cross
        // (a braided river loses its bends but keeps its slow swing: across a flat neck the
        // 100 m flow path is a straight line, and a braided river followed it dead straight;
        // Q2 review, 13 Dec)
        let mut off = (bends * (1.0 - 0.8 * braid) + swing) * fac[i];
        along *= fac[i];
        let reach = hypot(off, along);
        if reach > room[i] {
            let c = room[i] / reach;
            off *= c;
            along *= c;
        }
        // along and across the smoothed line
        let (a, b) = (base[i - 1], base[i + 1]);
        let ang = atan2(b.y - a.y, b.x - a.x);
        p[i].x = q.x + along * cos(ang) - off * sin(ang);
        p[i].y = q.y + along * sin(ang) + off * cos(ang);
    }
}

/// Rounds the rivers' turns at their junctions (user, 11 Dec: no sharp corners): the widest
/// stream coming to a junction and the one leaving it are one river, eased as one line; the
/// junction moves with it, and the last 400 m of the side streams lead to its new place. The
/// junctions in `fixed` stay as they are.
fn join_stems(reaches: &mut [(Reach, f64)], fixed: &std::collections::HashSet<(u64, u64)>) {
    use std::collections::HashMap;
    const TAIL: usize = 20;
    let key = |p: &RPoint| (p.x.to_bits(), p.y.to_bits());
    let last = |r: &Reach| r.pts[r.pts.len() - 1];
    let mut main: HashMap<(u64, u64), usize> = HashMap::new();
    for (ri, (r, _)) in reaches.iter().enumerate() {
        let m = main.entry(key(&last(r))).or_insert(ri);
        if last(r).w > last(&reaches[*m].0).w {
            *m = ri;
        }
    }
    // (a reach that carries on another one is not the start of a river)
    let after: HashMap<(u64, u64), usize> = reaches
        .iter()
        .enumerate()
        .map(|(ri, (r, _))| (key(&r.pts[0]), ri))
        .collect();
    let ends: Vec<(u64, u64)> = reaches.iter().map(|(r, _)| key(&last(r))).collect();
    let mut moved: HashMap<(u64, u64), (f64, f64)> = HashMap::new();
    let starts: Vec<(u64, u64)> = reaches.iter().map(|(r, _)| key(&r.pts[0])).collect();
    for (first, start) in starts.iter().enumerate() {
        if main.contains_key(start) && !fixed.contains(start) {
            continue;
        }
        let mut stem = vec![first];
        let mut cur = first;
        while main.get(&ends[cur]) == Some(&cur)
            && !fixed.contains(&ends[cur])
            && let Some(&d) = after.get(&ends[cur])
            && d != cur
            && stem.len() < reaches.len()
        {
            stem.push(d);
            cur = d;
        }
        if stem.len() < 2 {
            continue;
        }
        let mut line: Vec<RPoint> = Vec::new();
        let mut cuts = vec![0];
        for &ri in &stem {
            line.extend_from_slice(&reaches[ri].0.pts[usize::from(!line.is_empty())..]);
            cuts.push(line.len() - 1);
        }
        ease(&mut line, 10);
        for (c, &ri) in cuts.windows(2).zip(&stem) {
            for (p, q) in reaches[ri].0.pts.iter_mut().zip(&line[c[0]..=c[1]]) {
                (p.x, p.y) = (q.x, q.y);
            }
            if ri != cur {
                moved.insert(ends[ri], (line[c[1]].x, line[c[1]].y));
            }
        }
    }
    for (ri, (r, _)) in reaches.iter_mut().enumerate() {
        if main.get(&ends[ri]) == Some(&ri) {
            continue;
        }
        if let Some(&(x, y)) = moved.get(&ends[ri]) {
            let n = r.pts.len();
            let end = r.pts[n - 1];
            let (dx, dy) = (x - end.x, y - end.y);
            let m = TAIL.min(n - 1);
            for (i, p) in r.pts[n - m..].iter_mut().enumerate() {
                let f = (i + 1) as f64 / m as f64;
                p.x += dx * f;
                p.y += dy * f;
            }
            (r.pts[n - 1].x, r.pts[n - 1].y) = (x, y);
        }
    }
}

/// Traces the network on the whole world. `sd` is the world's stream base (as for the pass).
pub fn trace(g: &Global, sd: f64) -> Network {
    let mut tm = super::timing::Steps::new("rivers");
    let n = g.n;
    let nn = n * n;
    let gk = g.m / 1000.0;
    let fz = priority_flood(&g.e, &g.sea, n);
    let is_r = |k: usize| g.sea[k] == 0 && f64::from(g.area[k]) >= MIN_AREA;
    let mut up_n = vec![0u8; nn];
    for (k, &d) in g.down.iter().enumerate() {
        if is_r(k) && d >= 0 {
            let d = d as usize;
            up_n[d] = up_n[d].saturating_add(1);
        }
    }
    let point = |k: usize, z: f64| RPoint {
        x: ((k % n) as f64 + 0.5) * gk,
        y: ((k / n) as f64 + 0.5) * gk,
        z,
        w: channel_width(f64::from(g.q[k])),
        f: f64::from(g.flow[k]),
    };
    let mut reaches = Vec::new();
    for start in 0..nn {
        if !is_r(start) || up_n[start] == 1 {
            continue;
        }
        let mut pts = vec![point(start, f64::from(fz[start]))];
        let mut cur = start;
        loop {
            let d = g.down[cur];
            if d < 0 {
                break;
            }
            let d = d as usize;
            if g.sea[d] != 0 {
                // the mouth: the river reaches sea level, with the width it had
                let RPoint { w, f, .. } = pts[pts.len() - 1];
                pts.push(RPoint {
                    w,
                    f,
                    ..point(d, 0.0)
                });
                break;
            }
            let z = f64::from(fz[d]).min(pts[pts.len() - 1].z);
            if up_n[d] != 1 {
                // a junction: the next reach starts here. This reach keeps its own width to
                // the junction (user, 7 Dec: a side stream flared to the main river's width
                // over its last 100 m)
                let RPoint { w, f, .. } = pts[pts.len() - 1];
                pts.push(RPoint {
                    w,
                    f,
                    ..point(d, z)
                });
                break;
            }
            pts.push(point(d, z));
            cur = d;
        }
        if pts.len() < 2 {
            continue;
        }
        let mut pts = resample(&smooth(&smooth(&pts)), 0.02);
        ease(&mut pts, 6);
        reaches.push((Reach { pts }, sd + start as f64 * 0.001));
    }
    // where rounding a junction or wandering would make two streams cross, those streams
    // wander less, by halves, and at the third time keep their plain course and that junction
    // its place (C9, Proposed: at once, before)
    let node = |p: &RPoint| (p.x.to_bits(), p.y.to_bits());
    let mut fixed = std::collections::HashSet::new();
    let mut damp: std::collections::HashMap<usize, u8> = std::collections::HashMap::new();
    let mut rooms = std::collections::HashMap::new();
    tm.tick("courses");
    let mut net = wandered(g, &reaches, &fixed, &damp, &mut rooms);
    tm.tick("wander");
    for _ in 0..12 {
        let cross = crossings(&net);
        tm.tick("crossings found");
        if cross.is_empty() {
            break;
        }
        let nfixed = fixed.len();
        let mut hit = std::collections::BTreeSet::new();
        for (a, b, x, y) in cross {
            // (a small stream crossed by a big river gives way first, so the river keeps its
            // bends; the river too only once the small one runs its plain course: C9,
            // Proposed)
            let wmax = |ri: usize| reaches[ri].0.pts.iter().fold(0.0f64, |m, p| m.max(p.w));
            let (wa, wb) = (wmax(a), wmax(b));
            let small = if wa < wb { a } else { b };
            let done = damp.get(&small).copied().unwrap_or(0) >= 3;
            let which: Vec<usize> = if done || (wa < 1.5 * wb && wb < 1.5 * wa) {
                vec![a, b]
            } else {
                vec![small]
            };
            for ri in which {
                if !hit.insert(ri) {
                    continue;
                }
                let d = damp.entry(ri).or_insert(0);
                *d += 1;
                if *d >= 3 {
                    let p = &reaches[ri].0.pts;
                    let (p0, p1) = (p[0], p[p.len() - 1]);
                    for q in [p0, p1] {
                        if hypot(q.x - x, q.y - y) < 0.6 {
                            fixed.insert(node(&q));
                        }
                    }
                }
            }
        }
        // (a junction that keeps its place changes the lines around it: room again)
        if fixed.len() != nfixed {
            rooms.clear();
        }
        net = wandered(g, &reaches, &fixed, &damp, &mut rooms);
        tm.tick("wander again");
    }
    net.trunk = trunks(&net.reaches);
    tm.tick("traced");
    net
}

/// The traced lines with their junctions rounded and their wander, as a network.
fn wandered(
    g: &Global,
    traced: &[(Reach, f64)],
    fixed: &std::collections::HashSet<(u64, u64)>,
    damp: &std::collections::HashMap<usize, u8>,
    rooms: &mut std::collections::HashMap<Vec<usize>, Vec<f64>>,
) -> Network {
    let mut reaches = traced.to_vec();
    join_stems(&mut reaches, fixed);
    let nt = g.size_km().ceil() as usize;
    let (lines, seeds): (Vec<Reach>, Vec<f64>) = reaches.into_iter().unzip();
    let mut net = Network {
        index: index_of(&lines, nt),
        reaches: lines,
        nt,
        trunk: Vec::new(),
    };
    // the wander, with its room measured to the other streams before any of them wanders.
    // A river wanders as one line along its whole course, across the junctions where smaller
    // streams join it (C9, Proposed: cut at every junction, with its bends fading out at both
    // ends of each piece, a big river with many tributaries ran straight); the junctions move
    // with it and the side streams' last stretch follows.
    use std::collections::HashMap;
    let key = |p: &RPoint| (p.x.to_bits(), p.y.to_bits());
    let nr = net.reaches.len();
    let level = |ri: usize| damp.get(&ri).copied().unwrap_or(0);
    let calm: std::collections::HashSet<usize> = (0..nr).filter(|&ri| level(ri) >= 3).collect();
    let last = |ri: usize| net.reaches[ri].pts[net.reaches[ri].pts.len() - 1];
    let mut main: HashMap<(u64, u64), usize> = HashMap::new();
    for ri in 0..nr {
        let m = main.entry(key(&last(ri))).or_insert(ri);
        if last(ri).w > last(*m).w {
            *m = ri;
        }
    }
    let after: HashMap<(u64, u64), usize> = (0..nr)
        .map(|ri| (key(&net.reaches[ri].pts[0]), ri))
        .collect();
    // chains of reaches: each carries on the widest one coming to its start
    let mut next: Vec<Option<usize>> = vec![None; nr];
    let mut has_prev = vec![false; nr];
    for (ri, nx) in next.iter_mut().enumerate() {
        let e = key(&last(ri));
        if calm.contains(&ri) || main.get(&e) != Some(&ri) || fixed.contains(&e) {
            continue;
        }
        if let Some(&d) = after.get(&e)
            && d != ri
            && !calm.contains(&d)
        {
            *nx = Some(d);
            has_prev[d] = true;
        }
    }
    let mut out: Vec<Option<Vec<RPoint>>> = vec![None; nr];
    let mut moved_j: HashMap<(u64, u64), (f64, f64)> = HashMap::new();
    // the chains, in order; each is wandered on its own (the room and the wander read only
    // the lines before this pass), on all cores, and the results are taken back in this order
    let mut chains: Vec<Vec<usize>> = Vec::new();
    for first in 0..nr {
        if has_prev[first] {
            continue;
        }
        if calm.contains(&first) {
            out[first] = Some(net.reaches[first].pts.clone());
            continue;
        }
        let mut chain = vec![first];
        while let Some(d) = next[*chain.last().unwrap()] {
            if chain.contains(&d) {
                break;
            }
            chain.push(d);
        }
        chains.push(chain);
    }
    let done = super::detail::par_map(&chains, |chain| {
        let first = chain[0];
        let mut line: Vec<RPoint> = Vec::new();
        let mut cuts = vec![0];
        for &ri in chain {
            line.extend_from_slice(&net.reaches[ri].pts[usize::from(!line.is_empty())..]);
            cuts.push(line.len() - 1);
        }
        // (the side streams' last 150 m do not limit the swing: they follow the junction)
        let joins: Vec<(f64, f64)> = cuts[1..cuts.len() - 1]
            .iter()
            .map(|&c| (line[c].x, line[c].y))
            .collect();
        // (the same chain on the next pass has the same room: the room is measured on the
        // lines before any wander)
        let known = rooms.get(chain);
        let room: Vec<f64> = match known {
            Some(r) => r.clone(),
            None => line
                .iter()
                .map(|p| room_at(&net, chain, &joins, p))
                .collect(),
        };
        let old = line.clone();
        let mut fac = vec![1.0; line.len()];
        for (c, &ri) in cuts.windows(2).zip(chain) {
            for f in &mut fac[c[0]..=c[1]] {
                *f = 0.5f64.powi(i32::from(level(ri)));
            }
        }
        wander(&mut line, g, seeds[first], &room, &fac);
        let new_room = if known.is_none() { Some(room) } else { None };
        (line, cuts, old, new_room)
    });
    for (chain, (line, cuts, old, new_room)) in chains.into_iter().zip(done) {
        for (c, &ri) in cuts.windows(2).zip(&chain) {
            out[ri] = Some(line[c[0]..=c[1]].to_vec());
        }
        for &c in &cuts[1..cuts.len() - 1] {
            moved_j.insert(key(&old[c]), (line[c].x, line[c].y));
        }
        if let Some(r) = new_room {
            rooms.insert(chain, r);
        }
    }
    let mut moved = Vec::with_capacity(nr);
    for (ri, o) in out.into_iter().enumerate() {
        let mut pts = o.unwrap_or_else(|| net.reaches[ri].pts.clone());
        // a side stream follows its junction where the river moved it
        let e = key(&net.reaches[ri].pts[net.reaches[ri].pts.len() - 1]);
        if main.get(&e) != Some(&ri)
            && let Some(&(x, y)) = moved_j.get(&e)
        {
            let n = pts.len();
            let end = pts[n - 1];
            let (dx, dy) = (x - end.x, y - end.y);
            let m = ((3.0 * hypot(dx, dy) / 0.02).ceil() as usize)
                .max(20)
                .min(n - 1);
            for (i, p) in pts[n - m..].iter_mut().enumerate() {
                let f = (i + 1) as f64 / m as f64;
                let f = f * f * (3.0 - 2.0 * f);
                p.x += dx * f;
                p.y += dy * f;
            }
            (pts[n - 1].x, pts[n - 1].y) = (x, y);
        }
        if calm.contains(&ri) && !moved_j.contains_key(&e) {
            moved.push(Reach { pts });
            continue;
        }
        // loops stretch the line: back to a point every 20 m
        let mut pts = resample(&pts, 0.02);
        // (no corner sharper than a bend: user, 11 Dec)
        ease(&mut pts, 3);
        moved.push(Reach { pts });
    }
    net.index = index_of(&moved, nt);
    net.reaches = moved;
    net
}

/// The least gradient a river keeps where it is lowered into a canyon (1 m per km).
const INCISE_GRAD: f64 = 0.001;
/// How far below a gorge its river must be back at its old level, km.
const GORGE_RUN: f64 = 3.0;
/// From v8, how fast a gorge deepens down its river, km per km, and how deep it may be for each
/// metre of the river's width, km (Proposed): 100 m for a stream of 7 m, 300 m for 20 m.
const GORGE_RAMP: f64 = 0.07;
pub const GORGE_DEEP: f64 = 0.015;

/// The gradient a river of width `w` m keeps when graded to its base level: about 1% for a
/// 6 m stream, 0.3% for 20 m, 0.1% for 60 m and more.
fn graded_slope(w: f64) -> f64 {
    (0.06 / w.max(1.0)).clamp(0.001, 0.03)
}

impl Network {
    /// Lowers the rivers where `depth(x, y)` (km) asks for it: canyon country, where the
    /// rivers run deep below the plateau (Atlas: canyons 80 to 260 m deep). A river may sink
    /// at most `depth`, and never below its graded profile: the gentle slope a river of its
    /// size keeps, followed up from its base level (the sea, a lake, the world's edge). A pass
    /// downstream then keeps every river running downhill (at least `INCISE_GRAD`): below
    /// canyon country the lowered river runs on until it meets its old level again, and at a
    /// junction a side stream lowered less hangs above the main one (a step, as the Atlas's
    /// hanging side valleys). A lake keeps its level. Only river levels change: the 100 m
    /// heights stay.
    ///
    /// `depth(reach, point index, point)` gives two depths, km: one free (canyon country,
    /// held only by the graded profile) and one bounded (gorges): a gorge sinks only as far as
    /// the river falls within `GORGE_RUN` below it, so the lowered river meets its old level
    /// again within that run instead of cutting a trench far down the valley.
    /// `rare`: from v8, where a gorge may be deeper than its river's size gives, 0 to 1.
    pub fn incise(
        &mut self,
        g: &Global,
        depth: &dyn Fn(usize, usize, &RPoint) -> (f64, f64),
        rare: &dyn Fn(&RPoint) -> f64,
    ) {
        let key = |p: &RPoint| ((p.x * 1e5).round() as i64, (p.y * 1e5).round() as i64);
        let m = self.reaches.len();
        let mut start = std::collections::HashMap::new();
        for (ri, r) in self.reaches.iter().enumerate() {
            start.entry(key(&r.pts[0])).or_insert(ri);
        }
        let down: Vec<Option<usize>> = self
            .reaches
            .iter()
            .enumerate()
            .map(|(ri, r)| {
                start
                    .get(&key(r.pts.last().unwrap()))
                    .copied()
                    .filter(|&d| d != ri)
            })
            .collect();
        let mut ups: Vec<Vec<usize>> = vec![Vec::new(); m];
        for (ri, d) in down.iter().enumerate() {
            if let Some(d) = *d {
                ups[d].push(ri);
            }
        }
        let gk = g.m / 1000.0;
        let n = g.n;
        let lake = |p: &RPoint| {
            let i = ((p.x / gk).max(0.0) as usize).min(n - 1);
            let j = ((p.y / gk).max(0.0) as usize).min(n - 1);
            g.lake[j * n + i] != 0 || g.sea[j * n + i] != 0
        };
        // the order from the outlets up (every reach after the one below it)
        let mut order: Vec<usize> = (0..m).filter(|&r| down[r].is_none()).collect();
        let mut i = 0;
        while i < order.len() {
            let r = order[i];
            order.extend_from_slice(&ups[r]);
            i += 1;
        }
        // 1. the graded profile, up from the base level
        let mut zg: Vec<Vec<f64>> = vec![Vec::new(); m];
        for &ri in &order {
            let p = &self.reaches[ri].pts;
            let k = p.len();
            let mut v = vec![0.0; k];
            v[k - 1] = match down[ri] {
                Some(d) if !zg[d].is_empty() => zg[d][0],
                _ => p[k - 1].z,
            }
            .min(p[k - 1].z);
            for i in (0..k - 1).rev() {
                let len = hypot(p[i].x - p[i + 1].x, p[i].y - p[i + 1].y);
                v[i] = if lake(&p[i]) {
                    p[i].z
                } else {
                    (v[i + 1] + graded_slope(p[i].w) * len).min(p[i].z)
                };
            }
            zg[ri] = v;
        }
        // the fall within `GORGE_RUN` below each point (down this reach and the ones below)
        let run_fall = |ri: usize, i: usize, run: f64| -> f64 {
            let z0 = self.reaches[ri].pts[i].z;
            let (mut r, mut j, mut len, mut best) = (ri, i, 0.0, 0.0f64);
            loop {
                let p = &self.reaches[r].pts;
                while j + 1 < p.len() {
                    len += hypot(p[j + 1].x - p[j].x, p[j + 1].y - p[j].y);
                    if len > run {
                        return best;
                    }
                    j += 1;
                    best = best.max(z0 - p[j].z - INCISE_GRAD * len);
                }
                match down[r] {
                    Some(d) => {
                        r = d;
                        j = 0;
                    }
                    None => return best,
                }
            }
        };
        // 1b. from v8 a gorge is as deep as its river can cut, and deepens little by little from
        // its head (user, 23 Dec: a brook ran in a slot 250 m deep, begun at a blunt round end)
        let mut held: Vec<Vec<f64>> = vec![Vec::new(); m];
        if g.version >= 8 {
            for &ri in order.iter().rev() {
                let p = &self.reaches[ri].pts;
                let from = |u: &usize| held[*u].last().copied().unwrap_or(0.0);
                let mut c = ups[ri].iter().map(from).fold(0.0, f64::max);
                let mut v = vec![0.0; p.len()];
                for i in 0..p.len() {
                    let odd = 1.0 + 1.5 * rare(&p[i]);
                    if i > 0 {
                        c += GORGE_RAMP * odd * hypot(p[i].x - p[i - 1].x, p[i].y - p[i - 1].y);
                    }
                    let most = GORGE_DEEP * odd * p[i].w;
                    c = c.min(most).min(depth(ri, i, &p[i]).1);
                    v[i] = c;
                }
                held[ri] = v;
            }
        }
        // 2. the wanted level: down by the canyon depth, not below the graded profile
        let want: Vec<Vec<f64>> = (0..m)
            .map(|ri| {
                self.reaches[ri]
                    .pts
                    .iter()
                    .enumerate()
                    .map(|(i, q)| {
                        if lake(q) {
                            return q.z;
                        }
                        let (free, bounded) = depth(ri, i, q);
                        let bounded = held[ri].get(i).copied().unwrap_or(bounded);
                        // (a rare deep gorge is held low further down its river)
                        let run = if g.version >= 8 {
                            GORGE_RUN * (1.0 + 1.5 * rare(q))
                        } else {
                            GORGE_RUN
                        };
                        let bounded = if bounded > 0.0 {
                            bounded.min(run_fall(ri, i, run))
                        } else {
                            0.0
                        };
                        (q.z - free.max(bounded)).max(zg[ri][i]).min(q.z)
                    })
                    .collect()
            })
            .collect();
        // 3. downstream, always descending; a junction takes the lowest arrival
        let mut lev: Vec<Vec<f64>> = vec![Vec::new(); m];
        for &ri in order.iter().rev() {
            let p = &self.reaches[ri].pts;
            let k = p.len();
            let mut v = want[ri].clone();
            for &u in &ups[ri] {
                if let Some(&e) = lev[u].last() {
                    v[0] = v[0].min(e);
                }
            }
            for i in 1..k {
                let len = hypot(p[i].x - p[i - 1].x, p[i].y - p[i - 1].y);
                if !lake(&p[i]) {
                    // a river already lowered keeps a gentle fall; one at its own level only
                    // never climbs (flat floodplains stay as traced)
                    let fall = if v[i - 1] < p[i - 1].z - 1e-4 {
                        INCISE_GRAD * len
                    } else {
                        0.0
                    };
                    v[i] = v[i].min(v[i - 1] - fall);
                }
            }
            lev[ri] = v;
        }
        // the side streams end at the level the main river finally has at the junction
        for ri in 0..m {
            if let Some(d) = down[ri] {
                let j = lev[d][0];
                if let Some(e) = lev[ri].last_mut() {
                    *e = e.min(j);
                }
            }
        }
        for (r, v) in self.reaches.iter_mut().zip(lev) {
            for (q, z) in r.pts.iter_mut().zip(v) {
                q.z = z.min(q.z);
            }
        }
    }
}

/// How far a river point may swing, km: its share of the gap to the nearest other reach (at
/// most 0.4 km).
fn room_at(net: &Network, own: &[usize], joins: &[(f64, f64)], at: &RPoint) -> f64 {
    let (x, y) = (at.x, at.y);
    // the tiles around too: a stream just across a tile edge is not listed in this tile, and
    // anything beyond them is more than 1 km away
    let (ti, tj) = (x.max(0.0) as usize, y.max(0.0) as usize);
    let mut seen: Vec<u32> = Vec::new();
    for b in tj.saturating_sub(1)..=tj + 1 {
        for a in ti.saturating_sub(1)..=ti + 1 {
            if a < net.nt && b < net.nt {
                seen.extend_from_slice(net.near(a, b));
            }
        }
    }
    seen.sort_unstable();
    seen.dedup();
    let mut best: f64 = 0.4;
    for &ri in &seen {
        if own.contains(&(ri as usize)) {
            continue;
        }
        let pts = &net.reaches[ri as usize].pts;
        let end = pts[pts.len() - 1];
        let side = joins.iter().any(|j| hypot(j.0 - end.x, j.1 - end.y) < 1e-9);
        for s in pts.windows(2) {
            let (p, q) = (s[0], s[1]);
            if side && hypot(p.x - end.x, p.y - end.y) < 0.15 {
                continue;
            }
            let (dx, dy) = (q.x - p.x, q.y - p.y);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((x - p.x) * dx + (y - p.y) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            // (two streams share the gap between them, 80% of it, by width: a big river
            // swings over most of it, a small stream beside it keeps near its course; C9,
            // Proposed; two of a size take 40% each, as before)
            let wo = p.w + (q.w - p.w) * t;
            let share = 0.8 * at.w.max(1.0) / (at.w.max(1.0) + wo.max(1.0));
            let to = (x - (p.x + dx * t), y - (p.y + dy * t));
            if farther(to, best / share) {
                continue;
            }
            best = best.min(share * hypot(to.0, to.1));
        }
    }
    best
}

/// Which reaches reach into each 1 km tile (their channel and banks, with a margin).
fn index_of(reaches: &[Reach], nt: usize) -> Vec<Vec<u32>> {
    let mut index: Vec<Vec<u32>> = vec![Vec::new(); nt * nt];
    for (ri, r) in reaches.iter().enumerate() {
        for s in r.pts.windows(2) {
            let rad = s[0].w.max(s[1].w) / 2000.0 + bank(s[0].w.max(s[1].w)) + 0.03;
            let (x0, x1) = (s[0].x.min(s[1].x) - rad, s[0].x.max(s[1].x) + rad);
            let (y0, y1) = (s[0].y.min(s[1].y) - rad, s[0].y.max(s[1].y) + rad);
            let ti0 = (x0.floor().max(0.0) as usize).min(nt - 1);
            let ti1 = (x1.floor().max(0.0) as usize).min(nt - 1);
            let tj0 = (y0.floor().max(0.0) as usize).min(nt - 1);
            let tj1 = (y1.floor().max(0.0) as usize).min(nt - 1);
            for tj in tj0..=tj1 {
                for ti in ti0..=ti1 {
                    let list = &mut index[tj * nt + ti];
                    if list.last() != Some(&(ri as u32)) {
                        list.push(ri as u32);
                    }
                }
            }
        }
    }
    index
}

/// Places where two different reaches cross (anywhere but at a shared end): water cannot do
/// that, so this must be empty. Returns (reach a, reach b, x, y).
pub fn crossings(net: &Network) -> Vec<(usize, usize, f64, f64)> {
    let near_end = |r: &Reach, x: f64, y: f64| {
        let (a, b) = (r.pts[0], r.pts[r.pts.len() - 1]);
        hypot(a.x - x, a.y - y) < 1e-6 || hypot(b.x - x, b.y - y) < 1e-6
    };
    // the pairs of reaches that share a tile, each once
    let mut pairs = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for list in &net.index {
        for (ia, &ra) in list.iter().enumerate() {
            for &rb in &list[ia + 1..] {
                let (ra, rb) = (ra.min(rb) as usize, ra.max(rb) as usize);
                if ra != rb && seen.insert((ra, rb)) {
                    pairs.push((ra, rb));
                }
            }
        }
    }
    // a line's box (west, north, east, south), 50 m wider: two lines whose boxes are apart do
    // not cross
    let around = |pts: &[RPoint]| {
        let far = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        let b = pts.iter().fold(far, |b, p| {
            [b[0].min(p.x), b[1].min(p.y), b[2].max(p.x), b[3].max(p.y)]
        });
        [b[0] - 0.05, b[1] - 0.05, b[2] + 0.05, b[3] + 0.05]
    };
    let apart =
        |a: &[f64; 4], b: &[f64; 4]| a[0] > b[2] || b[0] > a[2] || a[1] > b[3] || b[1] > a[3];
    let boxes: Vec<[f64; 4]> = super::detail::par_map(&net.reaches, |r| around(&r.pts));
    let found = super::detail::par_map(&pairs, |&(ra, rb)| {
        let mut out = Vec::new();
        if apart(&boxes[ra], &boxes[rb]) {
            return out;
        }
        let (a, b) = (&net.reaches[ra], &net.reaches[rb]);
        for s in a.pts.windows(2) {
            let sb = around(s);
            if apart(&sb, &boxes[rb]) {
                continue;
            }
            for t in b.pts.windows(2) {
                if apart(&sb, &around(t)) {
                    continue;
                }
                let (p, r) = ((s[0].x, s[0].y), (s[1].x - s[0].x, s[1].y - s[0].y));
                let (q, u) = ((t[0].x, t[0].y), (t[1].x - t[0].x, t[1].y - t[0].y));
                let den = r.0 * u.1 - r.1 * u.0;
                if den.abs() < 1e-15 {
                    continue;
                }
                let tt = ((q.0 - p.0) * u.1 - (q.1 - p.1) * u.0) / den;
                let uu = ((q.0 - p.0) * r.1 - (q.1 - p.1) * r.0) / den;
                if (0.0..=1.0).contains(&tt) && (0.0..=1.0).contains(&uu) {
                    let (x, y) = (p.0 + r.0 * tt, p.1 + r.1 * tt);
                    if !(near_end(a, x, y) && near_end(b, x, y)) {
                        out.push((ra, rb, x, y));
                    }
                }
            }
        }
        out
    });
    found.concat()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::global::{self, Fabric};
    use crate::worldgen::{biomes, world};

    #[test]
    fn every_crossing_is_found() {
        // wandering lines all over 3 km, looked at stretch against stretch
        let mut s = super::super::js::Stream::new(31.0);
        let lines: Vec<Vec<RPoint>> = (0..60)
            .map(|_| {
                let (mut x, mut y) = (3.0 * s.next(), 3.0 * s.next());
                let (dx, dy) = (0.03 * (s.next() - 0.5), 0.03 * (s.next() - 0.5));
                let pt = |_| {
                    x = (x + dx + 0.02 * (s.next() - 0.5)).clamp(0.0, 3.0);
                    y = (y + dy + 0.02 * (s.next() - 0.5)).clamp(0.0, 3.0);
                    let (z, w, f) = (0.0, 3.0, 1.0);
                    RPoint { x, y, z, w, f }
                };
                (0..80).map(pt).collect()
            })
            .collect();
        let nt = 3;
        let empty = Network {
            reaches: Vec::new(),
            nt,
            index: vec![Vec::new(); nt * nt],
            trunk: Vec::new(),
        };
        let net = empty.with_routed(&lines);
        let mut plain = std::collections::BTreeSet::new();
        for (a, la) in lines.iter().enumerate() {
            for (b, lb) in lines.iter().enumerate().skip(a + 1) {
                for s in la.windows(2) {
                    for t in lb.windows(2) {
                        // (each line's ends on either side of the other)
                        let side = |p: &RPoint, q: &RPoint, o: &RPoint| {
                            (q.x - p.x) * (o.y - p.y) - (q.y - p.y) * (o.x - p.x)
                        };
                        let cut = |s: &[RPoint], t: &[RPoint]| {
                            side(&s[0], &s[1], &t[0]) * side(&s[0], &s[1], &t[1]) < 0.0
                        };
                        if cut(s, t) && cut(t, s) {
                            plain.insert((a, b));
                        }
                    }
                }
            }
        }
        assert!(plain.len() > 50, "only {} crossings to find", plain.len());
        let found = crossings(&net);
        let pairs: std::collections::BTreeSet<_> = found.iter().map(|c| (c.0, c.1)).collect();
        // (a line pressed on the border may touch another without crossing it)
        assert!(
            plain.is_subset(&pairs),
            "missed: {:?}",
            plain.difference(&pairs)
        );
        assert!(pairs.len() < plain.len() + 40, "{} pairs", pairs.len());
    }

    #[test]
    fn rivers_never_cross() {
        let big = std::env::var("RIVER_CROSS_BIG").is_ok();
        let codes: &[&str] = if big {
            &[
                "G2_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5",
                "G2_S100_R3_T4_P1200_C1_W4_Acollision_D0.6_Y0.5",
                "G2_S100_R2_T26_P2600_C1_W19_Asubduction_D0.85_Y0.5",
            ]
        } else {
            &[
                "G2_S30_R3_T6_P1100_C1_W2_Acollision_D0.6_Y0.5",
                "G2_S30_R2_T14_P1600_C1_W7_Arift_D0.6_Y0.5",
            ]
        };
        for &code in codes {
            let ws = world::WorldSettings::parse(code).unwrap();
            let w = world::generate(&ws, &biomes::load_default().unwrap());
            let sd = ws.seed * 101.0;
            let g = global::build(&w, ws.size_km, sd, Fabric::Strike);
            let net = trace(&g, sd);
            let c = crossings(&net);
            if std::env::var("CROSS_DBG").is_ok() {
                for &(a, b, x, y) in &c {
                    for r in [a, b] {
                        let pts: Vec<String> = net.reaches[r]
                            .pts
                            .iter()
                            .filter(|p| (p.x - x).hypot(p.y - y) < 0.15)
                            .map(|p| format!("({:.3},{:.3} w{:.1})", p.x, p.y, p.w))
                            .collect();
                        let n = net.reaches[r].pts.len();
                        eprintln!(
                            "reach {r} n={n} first ({:.2},{:.2}) last ({:.2},{:.2}): {}",
                            net.reaches[r].pts[0].x,
                            net.reaches[r].pts[0].y,
                            net.reaches[r].pts[n - 1].x,
                            net.reaches[r].pts[n - 1].y,
                            pts.join(" ")
                        );
                    }
                }
            }
            assert!(
                c.is_empty(),
                "{code}: {} river crossings, first: reaches {} and {} at ({:.3}, {:.3}) km",
                c.len(),
                c[0].0,
                c[0].1,
                c[0].2,
                c[0].3
            );
        }
    }

    #[test]
    fn flow_only_grows_downstream() {
        // user rule (4 Dec): along every stream and across every junction, flow never drops,
        // so a stream that runs all year never turns intermittent further down
        let code = "G2_S30_R3_T14_P400_C1_W2_Acollision_D0.6_Y0.5";
        let ws = world::WorldSettings::parse(code).unwrap();
        let w = world::generate(&ws, &biomes::load_default().unwrap());
        let sd = ws.seed * 101.0;
        let g = global::build(&w, ws.size_km, sd, Fabric::Strike);
        for k in 0..g.n * g.n {
            let d = g.down[k];
            if g.sea[k] == 0 && d >= 0 && g.sea[d as usize] == 0 {
                assert!(
                    g.flow[d as usize] >= g.flow[k] && g.q[d as usize] >= g.q[k],
                    "{code}: flow drops from cell {k} to cell {d}"
                );
            }
        }
        let net = trace(&g, sd);
        let mut dry = 0;
        for (ri, r) in net.reaches.iter().enumerate() {
            for (i, s) in r.pts.windows(2).enumerate() {
                if s[0].intermittent() {
                    dry += 1;
                }
                assert!(
                    s[1].f >= s[0].f - 1e-9,
                    "{code}: reach {ri} loses flow at point {i} ({:.3}, {:.3}) km",
                    s[1].x,
                    s[1].y
                );
            }
        }
        assert!(dry > 0, "{code}: no intermittent stream to test");
    }
}
