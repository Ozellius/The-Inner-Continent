//! Places fixed at world creation (M1 step 2d; design reference PL1 to PL13).
//!
//! Slice 1, the land index: the places the land already holds (PL2, found places), found on the
//! finished 20 m land of a bake: summits and cols, ridges (RJ1 to RJ4), cliffs, falls, rapids
//! (KC2, KC10), lakes and lake islands, and the world's records (superlatives). Slice 2 adds
//! the placed places underground (`caves`): caves and their networks, karst springs, lava tubes
//! and rock shelters. The code sits
//! outside `worldgen`, so changing it keeps the saved worlds and bakes valid.

pub mod access;
pub mod beavers;
pub mod canyons;
pub mod caves;
pub mod cliffs;
pub mod finds;
pub mod geothermal;
pub mod glaciers;
pub mod land;
pub mod par;
pub mod peaks;
pub mod ridges;
pub mod rules;
pub mod specials;
pub mod traces;
pub mod trails;
pub mod walls;
pub mod water;

use serde::Serialize;
use std::collections::BTreeMap;

/// One place of the index (PL1): kind, position, measures, links to other places, the seed of
/// its detail map, and why it is there.
#[derive(Serialize, Clone, Debug)]
pub struct Place {
    pub id: u32,
    pub kind: &'static str,
    /// Position, km, and height, m.
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// The main biome of the world sheet cell it is in.
    pub biome: String,
    /// Measures by name (m, km, ha, grade...).
    pub m: BTreeMap<&'static str, f64>,
    /// A line, for ridges (each stretch, km); a head-to-foot pair for rapids, cliffs and falls.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub line: Vec<Vec<[f32; 2]>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<u32>,
    /// The ground it covers, for reviews (SITES_ZONES=1): runs of cells, [row, first column,
    /// last column], 20 m cells.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub zone: Vec<[u32; 3]>,
    /// Elements standing in it, for the map (geothermal fields): kind, x and y, km.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<(&'static str, f32, f32)>,
    /// The hint on a lost team's logbook page here, pointing to the team's next site (LP7).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    pub seed: u64,
    pub why: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct Record {
    pub what: &'static str,
    pub id: u32,
    pub value: f64,
    pub unit: &'static str,
}

#[derive(Serialize)]
pub struct Index {
    pub code: String,
    pub stamp: &'static str,
    pub counts: BTreeMap<String, usize>,
    pub records: Vec<Record>,
    pub places: Vec<Place>,
    /// Every crystal and fossil of the collection lists and what became of it here (CF2):
    /// placed, revealed by an event, absent (and why) or waiting for its special place.
    pub finds: Vec<FindRow>,
}

#[derive(Serialize, Clone, Debug)]
pub struct FindRow {
    pub id: String,
    pub name: String,
    pub collection: String,
    pub rarity: String,
    pub status: &'static str,
    pub why: String,
}

fn seed(sd: f64, kind: &str, x: f64, y: f64) -> u64 {
    // FNV-1a over the world seed, the kind and the position to the metre
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: &[u8]| {
        for &c in b {
            h ^= u64::from(c);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    eat(&sd.to_le_bytes());
    eat(kind.as_bytes());
    eat(&((x * 1000.0).round() as i64).to_le_bytes());
    eat(&((y * 1000.0).round() as i64).to_le_bytes());
    h
}

/// A number in [0, 1) from the world seed, a tag and a position.
fn unit(sd: f64, tag: &str, x: f64, y: f64) -> f64 {
    (seed(sd, tag, x, y) >> 11) as f64 / (1u64 << 53) as f64
}

/// The head of the group `a` belongs to, in a table of groups (union-find).
fn root(p: &mut [u32], mut a: u32) -> u32 {
    while p[a as usize] != a {
        p[a as usize] = p[p[a as usize] as usize];
        a = p[a as usize];
    }
    a
}

struct Builder<'a> {
    l: &'a land::Land,
    zones: bool,
    sd: f64,
    places: Vec<Place>,
}

impl Builder<'_> {
    fn add(&mut self, kind: &'static str, (x, y): (f64, f64), z: f64, why: String) -> usize {
        let id = self.places.len();
        self.places.push(Place {
            id: id as u32,
            kind,
            x: (x * 1000.0).round() / 1000.0,
            y: (y * 1000.0).round() / 1000.0,
            z: (z * 10.0).round() / 10.0,
            biome: self.l.biome_at(x, y).to_string(),
            m: BTreeMap::new(),
            line: Vec::new(),
            links: Vec::new(),
            zone: Vec::new(),
            marks: Vec::new(),
            hint: None,
            seed: seed(self.sd, kind, x, y),
            why,
        });
        id
    }
    fn m(&mut self, id: usize, name: &'static str, v: f64) {
        self.places[id].m.insert(name, (v * 100.0).round() / 100.0);
    }
    fn zone(&mut self, id: usize, cells: &[usize]) {
        if self.zones {
            self.ground(id, cells);
        }
    }
    /// The ground a place covers, written always (geothermal fields: the map draws it).
    fn ground(&mut self, id: usize, cells: &[usize]) {
        let n = self.l.side;
        let mut c = cells.to_vec();
        c.sort_unstable();
        let mut runs: Vec<[u32; 3]> = Vec::new();
        for k in c {
            let (x, y) = ((k % n) as u32, (k / n) as u32);
            match runs.last_mut() {
                Some(r) if r[0] == y && r[2] + 1 == x => r[2] = x,
                _ => runs.push([y, x, x]),
            }
        }
        self.places[id].zone = runs;
    }
    fn link(&mut self, a: usize, b: usize) {
        if !self.places[a].links.contains(&(b as u32)) {
            self.places[a].links.push(b as u32);
        }
        if !self.places[b].links.contains(&(a as u32)) {
            self.places[b].links.push(a as u32);
        }
    }
}

/// A climbing way added so that a place is reached, outside the budget of the walls. One that goes
/// down to water starts at its top.
fn add_way(b: &mut Builder, w: &walls::Line, what: &str) -> usize {
    let l = b.l;
    let z = |k: usize| f64::from(l.e[k]) * 1000.0;
    let from = if l.water[w.foot] == crate::worldgen::tile::DRY {
        w.foot
    } else {
        w.top
    };
    let why = format!(
        "{what}: {:.0} m, {:.0} % on the wall",
        w.height,
        w.steep * 100.0
    );
    let id = b.add("way", l.pos(from), z(from), why);
    b.m(id, "ways", 1.0);
    b.m(id, "height", w.height);
    b.m(id, "access", 1.0);
    b.places[id].line = vec![vec![pt(l.pos(w.foot)), pt(l.pos(w.top))]];
    b.zone(id, &w.cells);
    id
}

/// Adds the ways without which places could not be reached (user, 31 Dec), and says which places
/// stay: those reached, and those one only sees.
fn opened(
    b: &mut Builder,
    ac: &mut access::Access,
    r: &rules::Rules,
    lines: &[walls::Line],
    ridge_node: &std::collections::HashMap<usize, u32>,
) -> Vec<bool> {
    let l = b.l;
    let of = |v: &[String], kind: &str| v.iter().any(|k| k == kind);
    let c = |v: f64| ((v.max(0.0) / crate::worldgen::tile::CELL_KM) as usize).min(l.side - 1);
    // the nodes a place is reached from: a summit or a pass by its ridge too, a way by either end
    let nodes = |b: &Builder, ac: &access::Access, i: usize| -> Vec<u32> {
        let p = &b.places[i];
        match p.kind {
            "ridge" => vec![ridge_node[&i]],
            "way" | "crag" => (p.line.iter())
                .flat_map(|s| [s[0], s[s.len() - 1]])
                .flat_map(|q| ac.touches(f64::from(q[0]), f64::from(q[1])))
                .collect(),
            _ => (p.links.iter())
                .filter(|_| matches!(p.kind, "summit" | "col"))
                .filter_map(|&q| ridge_node.get(&(q as usize)).copied())
                .chain(ac.touches(p.x, p.y))
                .collect(),
        }
    };
    let reached = |b: &Builder, ac: &access::Access, i: usize| {
        let p = &b.places[i];
        match p.kind {
            // (`Access::canyons` saw to it)
            "canyon" => true,
            "rapid" | "portage" => p.line.iter().any(|s| ac.along(s)),
            k if of(&r.access.only_seen, k) => true,
            _ => nodes(b, ac, i).into_iter().any(|q| ac.is(q)),
        }
    };
    for (any, most) in [(true, r.wall.max_height), (false, r.access.rope_m)] {
        let out: Vec<(Vec<u32>, usize)> = (0..b.places.len())
            .filter(|&i| {
                let k = b.places[i].kind;
                of(&r.access.any_height, k) == any
                    && !of(&r.access.only_walked, k)
                    && !reached(b, ac, i)
            })
            .map(|i| {
                let p = &b.places[i];
                (nodes(b, ac, i), l.k(c(p.x), c(p.y)))
            })
            .collect();
        if out.is_empty() {
            continue;
        }
        for w in ac.open(lines, &out, most) {
            add_way(b, &w, "way onto ground ringed by cliffs");
        }
    }
    (0..b.places.len()).map(|i| reached(b, ac, i)).collect()
}

/// The kinds that may touch a glacier: the ice itself, what rises above it (a wall is bare rock
/// climbed from the ice), and what people left on it.
const ON_ICE: [&str; 11] = [
    "glacier",
    "summit",
    "col",
    "ridge",
    "way",
    "crag",
    "lore",
    "remains",
    "landing",
    "empty region",
    "animal trail",
];

fn pt((x, y): (f64, f64)) -> [f32; 2] {
    [x as f32, y as f32]
}

/// Steps timed when SITES_TIME=1.
struct Clock(Option<std::time::Instant>);
impl Clock {
    fn tick(&mut self, what: &str) {
        if let Some(t) = self.0 {
            eprintln!("  index / {what}: {:.1} s", t.elapsed().as_secs_f64());
            self.0 = Some(std::time::Instant::now());
        }
    }
}

/// The land index of a world, from its terrain and its bake.
pub fn index(
    t: &crate::worldgen::cache::Terrain,
    code: &str,
    bake: &std::path::Path,
) -> Result<Index, String> {
    let mut clock = Clock(
        std::env::var("SITES_TIME")
            .is_ok_and(|v| v == "1")
            .then(std::time::Instant::now),
    );
    let r = rules::load()?;
    if r.cliff.cap_slope.min(r.cliff.slope_high).min(r.cliff.slope) < land::MIN_FACE_SLOPE {
        return Err(format!(
            "land_index.json: no cliff slope may be under {} (sites::land::MIN_FACE_SLOPE)",
            land::MIN_FACE_SLOPE
        ));
    }
    let l = land::load(t, code, bake)?;
    clock.tick("land read and ground rebuilt");
    let n = l.side;
    let h = |k: usize| f64::from(l.e[k]) * 1000.0;
    let ck = crate::worldgen::tile::CELL_KM;
    // the map-edge tiles cannot be entered (user): no place in them
    let bc = ((r.border.km / ck).round() as usize).max(1);
    let inside = |k: usize| {
        let (x, y) = (k % n, k / n);
        x >= bc && y >= bc && x + bc < n && y + bc < n
    };
    // nothing under a glacier: no one could reach or collect it (user, 30 Dec). Bare rock, scree
    // and open water show, so no ice lies on them; elsewhere the ice cover is asked, rubble on the
    // ice included (the land's ground code 3 is bare ice only)
    let under_ice = |x: f64, y: f64| {
        let at = |v: f64| ((v.max(0.0) / ck) as usize).min(n - 1);
        let k = l.k(at(x), at(y));
        l.ground[k] == 3
            || (l.ground[k] == 0
                && l.water[k] == crate::worldgen::tile::DRY
                && crate::worldgen::cold::at(
                    &t.lf.cold,
                    &t.g,
                    x,
                    y,
                    f64::from(l.e[k]),
                    0.0,
                    || 0.0,
                )
                .ice > 0)
    };
    let covered = |k: usize| {
        let (x, y) = l.pos(k);
        under_ice(x, y)
    };
    let side_km = n as f64 * ck;
    let inside_pt = |x: f64, y: f64| x.min(y) >= r.border.km && x.max(y) <= side_km - r.border.km;
    let mut b = Builder {
        l: &l,
        zones: std::env::var("SITES_ZONES").is_ok_and(|v| v == "1"),
        sd: t.sd,
        places: Vec::new(),
    };

    // summits: tops of sizeable massifs, the highest of each cluster
    let peaks = peaks::find_peaks(
        &l,
        (r.col.min_rise.min(r.summit.min_prominence) / 1000.0) as f32,
    );
    clock.tick("tops");
    let bucket = |k: usize| ((k % n) / 50, (k / n) / 50); // 1 km buckets
    let near_in = |grid: &BTreeMap<(usize, usize), Vec<usize>>, k: usize, rad_km: f64| {
        let (bx, by) = bucket(k);
        let rb = (rad_km / (50.0 * ck)).ceil() as usize;
        let mut out = Vec::new();
        for gy in by.saturating_sub(rb)..=by + rb {
            for gx in bx.saturating_sub(rb)..=bx + rb {
                for &q in grid.get(&(gx, gy)).map_or(&[][..], |v| &v[..]) {
                    let d = ((q % n) as f64 - (k % n) as f64)
                        .hypot((q / n) as f64 - (k / n) as f64)
                        * ck;
                    if d <= rad_km {
                        out.push(q);
                    }
                }
            }
        }
        out
    };
    // the lowest ground on the straight way between two cells, km
    let line_min = |a: usize, c: usize| {
        let (ax, ay) = ((a % n) as f64, (a / n) as f64);
        let (cx, cy) = ((c % n) as f64, (c / n) as f64);
        let steps = (cx - ax).abs().max((cy - ay).abs()).ceil().max(1.0) as usize;
        (0..=steps)
            .map(|i| {
                let t = i as f64 / steps as f64;
                let (x, y) = (
                    (ax + (cx - ax) * t).round() as usize,
                    (ay + (cy - ay) * t).round() as usize,
                );
                l.e[y * n + x]
            })
            .fold(f32::MAX, f32::min)
    };
    // the share of the ground round a cell that stands as high as it, or nearly: a piece of a cut
    // plateau or a bump in a canyon has much of it, a top that stands off hardly any
    let level = |k: usize| {
        let r2 = (r.summit.level_radius / 1000.0 / ck).round() as i64;
        let (cx, cy) = ((k % n) as i64, (k / n) as i64);
        let from = l.e[k] - (r.summit.level_drop / 1000.0) as f32;
        let (mut all, mut high) = (0u32, 0u32);
        for dy in (-r2..=r2).step_by(2) {
            for dx in (-r2..=r2).step_by(2) {
                let (x, y) = (cx + dx, cy + dy);
                if dx * dx + dy * dy > r2 * r2 || x < 0 || y < 0 || x >= n as i64 || y >= n as i64 {
                    continue;
                }
                all += 1;
                high += u32::from(l.e[y as usize * n + x as usize] > from);
            }
        }
        f64::from(high) / f64::from(all.max(1))
    };
    let mut summit_of: BTreeMap<usize, usize> = BTreeMap::new();
    // every top, those that do not stand off too: a ridge may stop there
    let mut tgrid: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    let mut sgrid: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for p in &peaks {
        let prom = f64::from(p.prom) * 1000.0;
        if prom < r.summit.min_prominence
            || !inside(p.k)
            || f64::from(l.dune[p.k]) > r.summit.max_dune
            || l.water[p.k] != crate::worldgen::tile::DRY
        {
            continue;
        }
        let (px, py) = l.pos(p.k);
        let biome = l.biome_at(px, py).to_string();
        let karst = crate::worldgen::karst::tower_k(&t.g, px, py)
            .max(crate::worldgen::karst::cone_k(&t.g, px, py));
        let wide = r.summit.wide_biomes.contains(&biome)
            || karst >= r.summit.wide_karst
            || (r.summit.low_relief_biomes.contains(&biome) && prom < r.summit.low_relief);
        // a tower or a cone of jungle karst (they grow nowhere else, whatever the plant cover),
        // never a real mountain that stands in it
        let tower = karst >= r.summit.wide_karst && prom < r.summit.notable_prominence;
        let rad = if tower {
            r.summit.jungle_karst_cluster
        } else if wide {
            r.summit.wide_cluster
        } else {
            r.summit.cluster
        } / 1000.0;
        let shadowed = near_in(&tgrid, p.k, rad).into_iter().any(|q| {
            wide || f64::from(l.e[p.k] - line_min(q, p.k)) * 1000.0 < r.summit.valley_drop
        });
        if shadowed {
            continue;
        }
        tgrid.entry(bucket(p.k)).or_default().push(p.k);
        let flat = level(p.k);
        // (the more it stands above its col, the more high ground may surround it)
        let t = (prom - r.summit.min_prominence)
            / (r.summit.notable_prominence - r.summit.min_prominence);
        let most = r.summit.level_share + (1.0 - r.summit.level_share) * t.max(0.0);
        if flat > most {
            continue;
        }
        let tier = if prom >= r.summit.major_prominence {
            "major"
        } else if prom >= r.summit.notable_prominence {
            "notable"
        } else {
            "minor"
        };
        let id = b.add(
            "summit",
            (px, py),
            h(p.k),
            format!("{tier} top, {prom:.0} m above its key col"),
        );
        b.m(id, "prominence", prom);
        if let Some(i) = p.iso {
            b.m(id, "isolation_km", i);
        }
        b.m(
            id,
            "tier",
            match tier {
                "major" => 3.0,
                "notable" => 2.0,
                _ => 1.0,
            },
        );
        b.m(id, "cluster_m", rad * 1000.0);
        b.m(id, "level_share", flat);
        if b.zones {
            // the top down to its key col, within 3 km
            let floor = p.col.map_or(f32::MIN, |c| l.e[c]);
            let (tx, ty) = ((p.k % n) as i64, (p.k / n) as i64);
            let lim = (3.0 / ck) as i64;
            let mut seen = std::collections::HashSet::from([p.k]);
            let mut stack = vec![p.k];
            while let Some(k) = stack.pop() {
                let (x, y) = ((k % n) as i64, (k / n) as i64);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (a, c) = (x + dx, y + dy);
                    if a < 0 || c < 0 || a >= n as i64 || c >= n as i64 {
                        continue;
                    }
                    if (a - tx).abs() > lim || (c - ty).abs() > lim {
                        continue;
                    }
                    let j = c as usize * n + a as usize;
                    if l.e[j] > floor && !l.sea(j) && seen.insert(j) {
                        stack.push(j);
                    }
                }
            }
            let cells: Vec<usize> = seen.into_iter().collect();
            b.zone(id, &cells);
        }
        summit_of.insert(p.k, id);
        sgrid.entry(bucket(p.k)).or_default().push(p.k);
    }
    clock.tick("summits");

    // cols: high passages between two higher places, joining two lower places
    let f = ridges::flow(&l);
    clock.tick("water routed");
    // the fall on one side: down the water's way from the two lowest opposite neighbours, up
    // to 2 km
    let fall_at = |c: usize| {
        let (cx, cy) = ((c % n) as i64, (c / n) as i64);
        let mut nb: Vec<(f32, i64, i64)> = Vec::new();
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                let (x, y) = (cx + dx, cy + dy);
                if (dx, dy) != (0, 0) && x >= 0 && y >= 0 && x < n as i64 && y < n as i64 {
                    nb.push((l.e[y as usize * n + x as usize], dx, dy));
                }
            }
        }
        nb.sort_by(|a, b| a.0.total_cmp(&b.0));
        let down = |dx: i64, dy: i64| {
            let mut k = ((cy + dy) as usize) * n + (cx + dx) as usize;
            let mut low = l.e[k];
            for _ in 0..100 {
                let rc = f.recv[k];
                if rc == ridges::NONE {
                    break;
                }
                k = rc as usize;
                low = low.min(l.e[k]);
            }
            (f64::from(l.e[c]) - f64::from(low)) * 1000.0
        };
        match nb.first() {
            Some(&(_, ax, ay)) => {
                let other = nb.iter().find(|q| q.1 * ax + q.2 * ay < 0);
                down(ax, ay).min(other.map_or(0.0, |q| down(q.1, q.2)))
            }
            None => 0.0,
        }
    };
    let mut cands: Vec<(usize, f64, f64, usize, usize)> = Vec::new();
    for p in &peaks {
        let (Some(c), Some(par)) = (p.col, p.parent) else {
            continue;
        };
        let rise = f64::from(p.prom) * 1000.0;
        if rise < r.col.min_rise || l.water[c] != crate::worldgen::tile::DRY {
            continue;
        }
        let fall = fall_at(c);
        if fall >= r.col.min_drop {
            cands.push((c, fall, rise, p.k, par));
        }
    }
    cands.sort_by(|a, c| l.e[a.0].total_cmp(&l.e[c.0]).then(a.0.cmp(&c.0)));
    let mut col_of: BTreeMap<usize, usize> = BTreeMap::new();
    let mut cgrid: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (c, fall, rise, lo, hi) in cands {
        let (px, py) = l.pos(c);
        let karst = crate::worldgen::karst::tower_k(&t.g, px, py)
            .max(crate::worldgen::karst::cone_k(&t.g, px, py));
        let rad = if karst >= r.summit.wide_karst
            || r.summit.wide_biomes.iter().any(|w| w == l.biome_at(px, py))
        {
            r.summit.wide_cluster
        } else {
            r.col.cluster
        };
        if !inside(c) || col_of.contains_key(&c) || !near_in(&cgrid, c, rad / 1000.0).is_empty() {
            continue;
        }
        let id = b.add(
            "col",
            l.pos(c),
            h(c),
            format!(
                "passage between two heights, rising {rise:.0} m to the lower; the ground falls {fall:.0} m on its lesser side"
            ),
        );
        b.m(id, "fall", fall);
        b.m(id, "rise", rise);
        b.m(id, "cluster_m", rad);
        for t in [lo, hi] {
            if let Some(&s) = summit_of.get(&t) {
                b.link(id, s);
            }
        }
        col_of.insert(c, id);
        cgrid.entry(bucket(c)).or_default().push(c);
    }
    clock.tick("cols");

    // cliff cells
    let cmask = cliffs::mask(&l, &r.cliff);
    clock.tick("cliffs");

    // walkable ground: dry, no cliff, gentler than walk_slope; its pieces, and which are wide
    // (plain ground) or reached by a cliff place (a climbing wall)
    let walk: Vec<bool> = {
        let rows: Vec<usize> = (0..n).collect();
        par::par_map(&rows, |&y| {
            (0..n)
                .map(|x| {
                    let k = y * n + x;
                    inside(k) && l.water[k] == crate::worldgen::tile::DRY && !cmask[k] && {
                        let (gx, gy) = cliffs::slope(&l, x, y);
                        gx.hypot(gy) < r.ridge.walk_slope
                    }
                })
                .collect::<Vec<bool>>()
        })
        .concat()
    };
    let mut wlab = vec![u32::MAX; n * n];
    let mut wsize: Vec<usize> = Vec::new();
    for s in 0..n * n {
        if !walk[s] || wlab[s] != u32::MAX {
            continue;
        }
        let id = wsize.len() as u32;
        wlab[s] = id;
        let mut stack = vec![s];
        let mut size = 0;
        while let Some(k) = stack.pop() {
            size += 1;
            let (x, y) = (k % n, k / n);
            for j in [
                k - 1,
                k + 1,
                k - n,
                k + n,
                k - n - 1,
                k - n + 1,
                k + n - 1,
                k + n + 1,
            ] {
                let _ = (x, y);
                if walk[j] && wlab[j] == u32::MAX {
                    wlab[j] = id;
                    stack.push(j);
                }
            }
        }
        wsize.push(size);
    }
    // water line points by 100 m square
    let mut lgrid: std::collections::HashMap<(i64, i64), Vec<(usize, usize)>> = Default::default();
    for (li, pts) in l.lines.iter().enumerate() {
        for (pi, q) in pts.iter().enumerate() {
            lgrid
                .entry(((q.x / 0.1) as i64, (q.y / 0.1) as i64))
                .or_default()
                .push((li, pi));
        }
    }
    // climbing walls: a water line within 30 m makes a way wet
    let wet = |k: usize| {
        let (x, y) = l.pos(k);
        let (gx, gy) = ((x / 0.1) as i64, (y / 0.1) as i64);
        (gy - 1..=gy + 1).any(|j| {
            (gx - 1..=gx + 1).any(|i| {
                lgrid.get(&(i, j)).is_some_and(|v| {
                    v.iter().any(|&(li, pi)| {
                        let q = &l.lines[li][pi];
                        (q.x - x).hypot(q.y - y) < 0.03
                    })
                })
            })
        })
    };
    // walkable pieces that can be reached: wide ones (plain ground), and those a chosen way
    // climbs onto (walls::find adds them)
    let plain_cells = r.ridge.plain_area_km2 / (ck * ck);
    let mut reach: Vec<bool> = wsize.iter().map(|&s| s as f64 >= plain_cells).collect();
    let wl = walls::find(&l, &r.wall, &cmask, &walk, &wet, &wlab, &mut reach);
    clock.tick("climbing walls");
    drop(walk);
    for w in wl.picks.iter().flat_map(|p| p.ways.iter()) {
        let (x, y) = (w.top % n, w.top / n);
        for j in y.saturating_sub(1)..=(y + 1).min(n - 1) {
            for i in x.saturating_sub(1)..=(x + 1).min(n - 1) {
                let w = wlab[j * n + i];
                if w != u32::MAX {
                    reach[w as usize] = true;
                }
            }
        }
    }
    drop(wsize);
    // an end can be reached when walkable ground that can be reached lies within 60 m of it
    let reached = |k: usize| {
        let (x, y) = (k % n, k / n);
        (y.saturating_sub(3)..=(y + 3).min(n - 1)).any(|j| {
            (x.saturating_sub(3)..=(x + 3).min(n - 1)).any(|i| {
                let w = wlab[j * n + i];
                w != u32::MAX && reach[w as usize]
            })
        })
    };

    // the best way line ending at each top cell (for the ridges' face routes)
    let mut tops: std::collections::HashMap<usize, usize> = Default::default();
    // (from reachable feet only; ways up to the rare height first, user, 18 Dec)
    let rare = r.wall.tall.first().map_or(f64::MAX, |t| t.0);
    let fr = |w: &walls::Line| (u8::from(w.height <= rare), w.steep * w.height);
    for (i, w) in wl.lines.iter().enumerate() {
        let ok = |k: usize| {
            let (x, y) = (k % n, k / n);
            (y.saturating_sub(1)..=(y + 1).min(n - 1)).any(|b| {
                (x.saturating_sub(1)..=(x + 1).min(n - 1)).any(|a| {
                    let t = wlab[b * n + a];
                    t != u32::MAX && reach[t as usize]
                })
            })
        };
        if !ok(w.foot) && !ok(w.top) {
            continue;
        }
        let e = tops.entry(w.top).or_insert(i);
        if fr(w) > fr(&wl.lines[*e]) {
            *e = i;
        }
    }
    let mut ridge_cells: Vec<(usize, Vec<usize>)> = Vec::new();
    // ridges: with a summit, reached from at least one end
    let rs = ridges::find(&l, &f, &r.ridge);
    drop(f);
    clock.tick("ridges");
    let near = r.ridge.near_node / 1000.0 + 3.0 * ck;
    for rg in &rs {
        let mut cells: Vec<usize> = rg
            .stretches
            .iter()
            .flat_map(|s| s.cells.iter().copied())
            .collect();
        cells.sort_unstable();
        cells.dedup();
        let mut tops: Vec<usize> = Vec::new();
        for &k in &cells {
            for q in near_in(&tgrid, k, near) {
                if !tops.contains(&q) {
                    tops.push(q);
                }
            }
        }
        let top_summit = tops
            .iter()
            .max_by(|&&a, &&c| l.e[a].total_cmp(&l.e[c]).then(c.cmp(&a)))
            .copied();
        let (a, z) = rg.ends;
        let (ra, rz) = (reached(a), reached(z));
        if !ra && !rz {
            continue;
        }
        // a ridge reached from one end needs a summit to stop at; one reached from both ends
        // does not, and its highest point becomes a summit (user, 18 Dec)
        if top_summit.is_none() && !(ra && rz) {
            continue;
        }
        let mut keep: std::collections::HashSet<usize> = cells.iter().copied().collect();
        let mut length_km = rg.length_km;
        let (mut e1, mut e2) = (a, z);
        if ra != rz {
            // reached from one end only: the ridge stops at its highest summit
            let from = if ra { a } else { z };
            let ts = top_summit.expect("a ridge reached from one end has a summit");
            let s = *cells
                .iter()
                .min_by(|&&p, &&q| {
                    let d = |k: usize| {
                        ((k % n) as f64 - (ts % n) as f64).hypot((k / n) as f64 - (ts / n) as f64)
                    };
                    d(p).total_cmp(&d(q)).then(p.cmp(&q))
                })
                .unwrap();
            let da = ridges::cell_dist(&cells, n, from);
            let ds = ridges::cell_dist(&cells, n, s);
            let dsa = da.get(&s).copied().unwrap_or(f64::MAX);
            keep.retain(|k| {
                let (Some(&x), Some(&y)) = (da.get(k), ds.get(k)) else {
                    return false;
                };
                y < 1e-9 || x < dsa + y - 1e-6
            });
            length_km = keep
                .iter()
                .filter_map(|k| da.get(k))
                .copied()
                .fold(0.0, f64::max);
            (e1, e2) = (from, s);
            if length_km * 1000.0 < r.ridge.min_length {
                continue;
            }
        }
        let kept: Vec<usize> = cells.iter().copied().filter(|k| keep.contains(k)).collect();
        let top = *kept
            .iter()
            .max_by(|&&p, &&c| l.e[p].total_cmp(&l.e[c]).then(c.cmp(&p)))
            .unwrap();
        // a tower's own crest is not a ridge: in tower and cone karst only one that carries a
        // summit of the index is kept, else every tower made a ridge and a summit of its own
        // past the summits' spacing (22 Dec: 661 of them on one world)
        let (tx, ty) = l.pos(top);
        if top_summit.is_none()
            && crate::worldgen::karst::tower_k(&t.g, tx, ty)
                .max(crate::worldgen::karst::cone_k(&t.g, tx, ty))
                >= r.summit.wide_karst
        {
            continue;
        }
        let id = b.add(
            "ridge",
            l.pos(top),
            h(top),
            format!(
                "crest {:.1} km long, falling {:.0} m within {:.0} m on both sides at its sharpest{}",
                length_km,
                rg.sharp,
                r.ridge.side_dist,
                if ra && rz {
                    ", reached from both ends"
                } else {
                    ", reached from one end, up to its top"
                }
            ),
        );
        b.m(id, "length_km", length_km);
        b.m(id, "sharp", rg.sharp);
        b.m(id, "both_ends", f64::from(u8::from(ra && rz)));
        b.m(
            id,
            "junctions",
            rg.nodes
                .iter()
                .filter(|p| p.1 == "junction" && keep.contains(&p.0))
                .count() as f64,
        );
        b.m(
            id,
            "notches",
            rg.nodes
                .iter()
                .filter(|p| p.1 == "notch" && keep.contains(&p.0))
                .count() as f64,
        );
        b.m(id, "a_x", l.pos(e1).0);
        b.m(id, "a_y", l.pos(e1).1);
        b.m(id, "b_x", l.pos(e2).0);
        b.m(id, "b_y", l.pos(e2).1);
        // the line: each stretch, cut where cells were dropped
        let mut line = Vec::new();
        for s in &rg.stretches {
            let mut run: Vec<[f32; 2]> = Vec::new();
            for &k in &s.cells {
                if keep.contains(&k) {
                    run.push(pt(l.pos(k)));
                } else if run.len() > 1 {
                    line.push(std::mem::take(&mut run));
                } else {
                    run.clear();
                }
            }
            if run.len() > 1 {
                line.push(run);
            }
        }
        b.places[id].line = line;
        ridge_cells.push((id, kept.clone()));
        // (only one that stands off the ground round it: user, 26 Dec)
        if top_summit.is_none() && level(top) <= r.summit.level_share {
            // the ridge's highest point, as a summit
            let sid = b.add(
                "summit",
                l.pos(top),
                h(top),
                "highest point of a ridge that has no other top".into(),
            );
            b.m(sid, "tier", 1.0);
            b.m(sid, "ridge_top", 1.0);
            if let Some(p) = peaks.iter().find(|p| p.k == top) {
                b.m(sid, "prominence", f64::from(p.prom) * 1000.0);
            }
            summit_of.insert(top, sid);
            sgrid.entry(bucket(top)).or_default().push(top);
            tgrid.entry(bucket(top)).or_default().push(top);
        }
        let mut linked = Vec::new();
        for &k in kept.iter().step_by(3) {
            for q in near_in(&sgrid, k, near)
                .into_iter()
                .chain(near_in(&cgrid, k, near))
            {
                let pid = summit_of
                    .get(&q)
                    .or_else(|| col_of.get(&q))
                    .copied()
                    .unwrap();
                if !linked.contains(&pid) {
                    linked.push(pid);
                }
            }
        }
        for pid in linked {
            b.link(id, pid);
        }
    }
    clock.tick("ridges linked");

    // climbing walls: lonely ways and crag sectors
    let way_why = |w: &walls::Line| {
        format!(
            "{} {:.0} m, {:.0} % on the wall",
            if w.height >= r.wall.long_from {
                "Long Climb"
            } else {
                "Classic"
            },
            w.height,
            w.steep * 100.0
        )
    };
    for pk in &wl.picks {
        let w0 = &pk.ways[0];
        let id = if pk.crag {
            b.add(
                "crag",
                l.pos(w0.foot),
                h(w0.foot),
                format!(
                    "crag sector of {} ways side by side, up to {:.0} m, on a good wall of about {:.0} m",
                    pk.ways.len(),
                    pk.ways.iter().map(|w| w.height).fold(0.0, f64::max),
                    pk.length_m
                ),
            )
        } else {
            b.add(
                "way",
                l.pos(w0.foot),
                h(w0.foot),
                format!("lonely way: {}", way_why(w0)),
            )
        };
        b.m(id, "ways", pk.ways.len() as f64);
        b.m(
            id,
            "height",
            pk.ways.iter().map(|w| w.height).fold(0.0, f64::max),
        );
        b.m(id, "wall_m", pk.length_m);
        b.m(id, "rock", pk.rock);
        if let Some(m) = pk.round_m {
            b.m(id, "round_m", m);
        }
        b.places[id].line = pk
            .ways
            .iter()
            .map(|w| vec![pt(l.pos(w.foot)), pt(l.pos(w.top))])
            .collect();
        let cells: Vec<usize> = pk
            .ways
            .iter()
            .flat_map(|w| w.cells.iter().copied())
            .collect();
        b.zone(id, &cells);
    }
    // face routes onto the ridges (outside the budget)
    for (rid, crest) in &ridge_cells {
        let reach = (r.wall.face_route_reach / 1000.0 / ck).round() as usize;
        let mut best: Option<usize> = None;
        for &k in crest {
            let (x, y) = (k % n, k / n);
            for j in y.saturating_sub(reach)..=(y + reach).min(n - 1) {
                for i in x.saturating_sub(reach)..=(x + reach).min(n - 1) {
                    if let Some(&li) = tops.get(&(j * n + i)) {
                        let sc = |q: usize| fr(&wl.lines[q]);
                        if best.is_none_or(|bq| sc(li) > sc(bq) || (sc(li) == sc(bq) && li < bq)) {
                            best = Some(li);
                        }
                    }
                }
            }
        }
        if let Some(li) = best {
            let w = &wl.lines[li];
            let id = b.add(
                "way",
                l.pos(w.foot),
                h(w.foot),
                format!("face route onto a ridge: {}", way_why(w)),
            );
            b.m(id, "ways", 1.0);
            b.m(id, "height", w.height);
            b.m(id, "face_route", 1.0);
            b.places[id].line = vec![vec![pt(l.pos(w.foot)), pt(l.pos(w.top))]];
            b.zone(id, &w.cells);
            b.link(id, *rid);
        }
    }
    clock.tick("ways");

    // falls
    // the year-round flow at each fall: the nearest water line point within 60 m of the lip
    let flow_at = |(x, y): (f64, f64)| {
        let (gx, gy) = ((x / 0.1) as i64, (y / 0.1) as i64);
        let mut best = (0.06, -1.0);
        for j in gy - 1..=gy + 1 {
            for i in gx - 1..=gx + 1 {
                for &(li, pi) in lgrid.get(&(i, j)).map_or(&[][..], |v| &v[..]) {
                    let q = &l.lines[li][pi];
                    let d = (q.x - x).hypot(q.y - y);
                    if d < best.0 {
                        best = (d, q.f);
                    }
                }
            }
        }
        best.1
    };
    for fl in l.falls.iter().filter(|fl| {
        fl.h >= r.fall.min_height
            && fl.kind != crate::worldgen::falls::Kind::Dry
            && flow_at(fl.lip) >= r.fall.min_flow
    }) {
        let kind = match fl.kind {
            crate::worldgen::falls::Kind::Plunge => "plunge",
            crate::worldgen::falls::Kind::Tiered => "tiered",
            crate::worldgen::falls::Kind::Cascade => "cascade",
            crate::worldgen::falls::Kind::Dry => "dry fall",
        };
        let (cx, cy) = (
            (fl.lip.0 / crate::worldgen::tile::CELL_KM) as usize,
            (fl.lip.1 / crate::worldgen::tile::CELL_KM) as usize,
        );
        let z = h(cy.min(n - 1) * n + cx.min(n - 1));
        let id = b.add("fall", fl.lip, z, format!("{kind}, {:.0} m", fl.h));
        b.m(id, "height", fl.h);
        b.m(id, "tiers", f64::from(fl.tiers));
        b.m(id, "width", fl.w);
        b.places[id].line = vec![vec![pt(fl.lip), pt(fl.foot)]];
    }

    // rapids
    let rp = water::rapids(&l, &r.rapid, &under_ice);
    clock.tick("rapids");
    for ra in &rp {
        let g = ["flat", "I", "II", "III", "IV+"][ra.grade as usize];
        let (cx, cy) = (
            (ra.head.0 / crate::worldgen::tile::CELL_KM) as usize,
            (ra.head.1 / crate::worldgen::tile::CELL_KM) as usize,
        );
        let z = h(cy.min(n - 1) * n + cx.min(n - 1));
        let id = b.add(
            if ra.grade >= 4 { "portage" } else { "rapid" },
            ra.head,
            z,
            format!(
                "grade {g}: {:.0} m of water dropping {:.0} m, {:.0} m wide",
                ra.length_m, ra.drop_m, ra.width
            ),
        );
        b.m(id, "grade", f64::from(ra.grade));
        b.m(id, "length", ra.length_m);
        b.m(id, "drop", ra.drop_m);
        b.m(id, "width", ra.width);
        b.m(id, "flow", ra.flow);
        b.places[id].line = vec![ra.pts.iter().map(|&q| pt(q)).collect()];
    }

    // lakes and islands
    let lk = water::lakes(&l, &r.lake);
    clock.tick("lakes");
    let ha = crate::worldgen::tile::CELL_KM.powi(2) * 100.0;
    for la in &lk {
        let id = b.add(
            "lake",
            l.pos(la.k),
            la.level * 1000.0,
            format!("{}, {:.1} ha", la.kind, la.cells as f64 * ha),
        );
        b.m(id, "area_ha", la.cells as f64 * ha);
        b.m(id, "islands", la.islands.len() as f64);
        b.zone(id, &la.part);
        for is in &la.islands {
            let iid = b.add(
                "island",
                l.pos(is.k),
                h(is.k),
                format!(
                    "island of {:.2} ha rising {:.0} m from the lake",
                    is.cells as f64 * ha,
                    is.rise
                ),
            );
            b.m(iid, "area_ha", is.cells as f64 * ha);
            b.m(iid, "rise", is.rise);
            b.zone(iid, &is.part);
            b.link(id, iid);
        }
    }

    // glaciers (slice 2; user: they are played): the ice split by where it flows, placed at
    // each glacier's snout
    for gl in glaciers::find_all(&l, &r.glacier) {
        let id = b.add(
            "glacier",
            l.pos(gl.snout),
            h(gl.snout),
            format!(
                "glacier of {:.0} ha, {:.1} km long, from {:.0} m down to its snout at {:.0} m",
                gl.area_ha,
                gl.length_km,
                h(gl.top),
                h(gl.snout)
            ),
        );
        b.m(id, "area_ha", gl.area_ha);
        b.m(id, "length_km", gl.length_km);
        b.m(id, "top", h(gl.top));
        b.m(id, "snout", h(gl.snout));
        b.zone(id, &gl.cells);
    }
    clock.tick("glaciers");

    // where the explorer gets (user, 31 Dec): from the widest ground, by the ways and the ridges
    let shut: Vec<(usize, usize, usize)> = (rp.iter().filter(|q| q.grade >= 4))
        .map(|q| (q.line, q.span.0, q.span.1))
        .collect();
    let mut ac = access::Access::new(&l, &r, &cmask, &inside, &shut);
    let no_rope = ac.so_far();
    let cell = |x: f64, y: f64| {
        let c = |v: f64| ((v.max(0.0) / ck) as usize).min(n - 1);
        l.k(c(x), c(y))
    };
    for q in (b.places.iter().filter(|p| matches!(p.kind, "way" | "crag"))).flat_map(|p| &p.line) {
        let e = |q: [f32; 2]| cell(f64::from(q[0]), f64::from(q[1]));
        ac.way(e(q[0]), e(q[q.len() - 1]));
    }
    let ridge_node: std::collections::HashMap<usize, u32> = (ridge_cells.iter())
        .map(|(id, crest)| {
            let m = &b.places[*id].m;
            let ends = [cell(m["a_x"], m["a_y"]), cell(m["b_x"], m["b_y"])];
            (*id, ac.ridge(ends, crest))
        })
        .collect();
    clock.tick("reached ground");
    // canyons and gorges (slice 2): their cells are closed to caves (PL5)
    let mut closed = vec![false; n * n];
    let mut bed = vec![false; n * n];
    {
        let sd = t.sd;
        let g = &t.g;
        let rock_at = |x: f64, y: f64| crate::worldgen::geology::rock_at(g, x, y, sd);
        // the land before its rivers sank into it: the 100 m surface
        let (gk, gn) = (g.m / 1000.0, g.n);
        let land = |x: f64, y: f64| {
            1000.0 * crate::worldgen::global::cubic(&g.e, gn, x / gk - 0.5, y / gk - 0.5)
        };
        let (cs, gs) = canyons::find(&l, &r.canyon, &cmask, &inside, &rock_at, &land);
        clock.tick("canyons");
        // the ways to what stands above cliffs, then into the canyons and out of them
        opened(&mut b, &mut ac, &r, &wl.lines, &ridge_node);
        let canyon_ways = ac.canyons(&cs);
        clock.tick("ways into the canyons");
        let rock_name =
            |q: u8| ["crystalline", "limestone", "soft rock", "volcanic"][q.min(3) as usize];
        let segs = |spans: &[(usize, usize, usize)]| -> Vec<Vec<[f32; 2]>> {
            spans
                .iter()
                .map(|&(li, a, z)| l.lines[li][a..=z].iter().map(|q| pt((q.x, q.y))).collect())
                .collect()
        };
        let head = |spans: &[(usize, usize, usize)]| {
            let q = &l.lines[spans[0].0][spans[0].1];
            ((q.x, q.y), q.z * 1000.0)
        };
        let mut gorge_ids: Vec<(Vec<canyons::Span>, usize)> = Vec::new();
        for go in &gs {
            let (hp, hz) = head(&go.spans);
            let id = b.add(
                "gorge",
                hp,
                hz,
                format!(
                    "gorge in {}: {:.1} km between sides of {:.0} m (up to {:.0} m)",
                    rock_name(go.rock),
                    go.length_m / 1000.0,
                    go.wall_m,
                    go.wall_max_m
                ),
            );
            b.m(id, "length", go.length_m);
            b.m(id, "wall", go.wall_m);
            b.m(id, "wall_max", go.wall_max_m);
            b.m(id, "rock", f64::from(go.rock));
            b.places[id].line = segs(&go.spans);
            gorge_ids.push((go.spans.clone(), id));
        }
        for (c, ways) in cs.iter().zip(canyon_ways) {
            for &(li, a, z) in &c.spans {
                for q in &l.lines[li][a..=z] {
                    let (i, j) = ((q.x / ck) as usize, (q.y / ck) as usize);
                    if i < n && j < n {
                        bed[j * n + i] = true;
                    }
                }
            }
            for &k in &c.cells {
                closed[k] = true;
            }
            // (one no way opens is a cleft of the land, not a place)
            let Some(ways) = ways else { continue };
            let (hp, hz) = head(&c.spans);
            let water = ["dry", "seasonal", "wet"][c.water as usize];
            let id = b.add(
                "canyon",
                hp,
                hz,
                format!(
                    "{water} canyon in {}: {:.2} km falling {:.0} m between walls of {:.0} m, {} drops (biggest {:.0} m), {} exits, grade {}",
                    rock_name(c.rock),
                    c.length_m / 1000.0,
                    c.drop_m,
                    c.wall_m,
                    c.drops,
                    c.big_drop_m,
                    c.exits,
                    c.grade
                ),
            );
            b.m(id, "length", c.length_m);
            b.m(id, "drop", c.drop_m);
            b.m(id, "wall", c.wall_m);
            b.m(id, "wall_max", c.wall_max_m);
            b.m(id, "width", c.width_m);
            b.m(id, "water", f64::from(c.water));
            b.m(id, "flow", c.flow);
            b.m(id, "drops", c.drops as f64);
            b.m(id, "big_drop", c.big_drop_m);
            b.m(id, "exits", c.exits as f64);
            b.m(id, "grade", f64::from(c.grade));
            b.m(id, "rock", f64::from(c.rock));
            b.places[id].line = segs(&c.spans);
            b.zone(id, &c.cells);
            for w in &ways {
                // (one way may serve two canyons)
                let line = vec![pt(l.pos(w.foot)), pt(l.pos(w.top))];
                let same = |p: &Place| p.kind == "way" && p.line.first() == Some(&line);
                let wid = b.places.iter().position(same).unwrap_or_else(|| {
                    add_way(&mut b, w, "way between the rim of a canyon and its bed")
                });
                b.link(id, wid);
            }
            // a canyon inside a gorge
            for (gsp, gid) in &gorge_ids {
                let over = gsp.iter().any(|&(gl, ga, gb)| {
                    c.spans
                        .iter()
                        .any(|&(cl, ca, cb)| cl == gl && ca <= gb && cb >= ga)
                });
                if over {
                    b.link(id, *gid);
                }
            }
        }
    }

    // caves, springs, lava tubes and shelters (slice 2)
    let cave_area: [f64; 4];
    let mut blocked = vec![false; n * n];
    {
        let g = &t.g;
        let gn = g.n;
        let gkm = g.m / 1000.0;
        let open_water: Vec<bool> = (0..gn * gn)
            .map(|c| {
                g.sea[c] == 1
                    || g.lake[c] != 0
                    || (f64::from(g.area[c]) >= r.cave.river_area_km2 && g.flow[c] >= 1.0)
            })
            .collect();
        let cells: Vec<usize> = (0..gn * gn).collect();
        let hand: Vec<f32> = par::par_map(&cells, |&c| {
            let (x, y) = (((c % gn) as f64 + 0.5) * gkm, ((c / gn) as f64 + 0.5) * gkm);
            (g.geo.at(x, y).hand * 1000.0) as f32
        });
        let sd = t.sd;
        let rock_at = |x: f64, y: f64| crate::worldgen::geology::rock_at(g, x, y, sd);
        let schist = |x: f64, y: f64| crate::worldgen::geology::schist(g, x, y, sd);
        let ground = caves::Ground {
            n: gn,
            km: gkm,
            lith: &g.lith,
            e: &g.e,
            open_water,
            hand,
            rock_at: &rock_at,
            schist: &schist,
        };
        let cv = caves::find(&l, &ground, &r.cave, &cmask, &inside, &|k| closed[k], sd);
        clock.tick("caves");
        // springs a caver cannot enter are places of their own
        let mut spring_id: Vec<usize> = vec![usize::MAX; cv.springs.len()];
        for (s, sp) in cv.springs.iter().enumerate() {
            // (a placed spring that no cave drains to is not kept)
            if sp.cave.is_some()
                || (!sp.on_map && !cv.entrances.iter().any(|en| en.spring == Some(s)))
            {
                continue;
            }
            let id = b.add(
                "spring",
                l.pos(sp.k),
                h(sp.k),
                if sp.on_map {
                    "karst spring: a stream rises from the limestone".into()
                } else {
                    "karst spring: water from the limestone rises at the valley floor".into()
                },
            );
            b.m(id, "on_map", f64::from(u8::from(sp.on_map)));
            spring_id[s] = id;
        }
        let mut cave_id: Vec<usize> = Vec::with_capacity(cv.entrances.len());
        for en in &cv.entrances {
            let (x, y) = l.pos(en.k);
            let why = match (en.what, en.spring) {
                ("swallow hole", Some(s)) => {
                    let (sx, sy) = l.pos(cv.springs[s].k);
                    format!(
                        "swallow hole: a stream sinks into the limestone and rises at a spring {:.1} km away, {:.0} m lower",
                        (sx - x).hypot(sy - y),
                        h(en.k) - h(cv.springs[s].k)
                    )
                }
                ("spring", _) => "spring: a cave mouth where the underground river comes out".into(),
                ("shaft", _) => "shaft: an open hole in a limestone plateau, high above the spring its water reaches".into(),
                ("window", _) => "window: a cave mouth at the foot of a limestone cliff".into(),
                ("hole", _) => "hole: a crack or pothole opening in the rocky limestone ground".into(),
                ("skylight", _) => "skylight: the roof of a lava tube fallen in".into(),
                (w, _) => format!("{w}: a small cave at the foot of a cliff"),
            };
            let id = b.add("cave", (x, y), h(en.k), why);
            b.m(id, "way", f64::from(en.way));
            b.m(id, "rock", f64::from(en.rock));
            b.m(id, "active", f64::from(u8::from(en.active)));
            b.m(id, "depth", en.depth.round());
            b.m(id, "extent", en.extent.round());
            b.m(id, "floors", f64::from(en.floors));
            b.m(id, "ways", f64::from(en.ways));
            b.m(id, "length", en.length.round());
            cave_id.push(id);
        }
        for (s, sp) in cv.springs.iter().enumerate() {
            if let Some(e) = sp.cave {
                spring_id[s] = cave_id[e];
            }
        }
        for (e, en) in cv.entrances.iter().enumerate() {
            if let Some(s) = en.spring
                && spring_id[s] != cave_id[e]
            {
                b.link(cave_id[e], spring_id[s]);
                // the underground river, straight from sink to spring (its course is drawn when
                // the cave is opened)
                if en.active {
                    b.places[cave_id[e]].line =
                        vec![vec![pt(l.pos(en.k)), pt(l.pos(cv.springs[s].k))]];
                }
            }
        }
        for nw in &cv.networks {
            let top = *nw
                .entrances
                .iter()
                .max_by(|&&a, &&c| {
                    l.e[cv.entrances[a].k]
                        .total_cmp(&l.e[cv.entrances[c].k])
                        .then(c.cmp(&a))
                })
                .unwrap_or(&nw.entrances[0]);
            let k = cv.entrances[top].k;
            let tube = !nw.tube.is_empty();
            let id = if tube {
                b.add(
                    "lava tube",
                    l.pos(k),
                    h(k),
                    format!(
                        "lava tube {:.1} km long with {} skylights",
                        nw.length / 1000.0,
                        nw.entrances.len()
                    ),
                )
            } else {
                b.add(
                    "cave network",
                    l.pos(k),
                    h(k),
                    format!(
                        "{} network of {} entrances, {:.0} m deep",
                        if nw.through { "through" } else { "blind" },
                        nw.entrances.len(),
                        nw.depth
                    ),
                )
            };
            b.m(id, "through", f64::from(u8::from(nw.through)));
            b.m(id, "active", f64::from(u8::from(nw.active)));
            b.m(id, "entrances", nw.entrances.len() as f64);
            b.m(id, "depth", nw.depth.round());
            b.m(id, "drop", nw.drop.round());
            b.m(id, "extent", nw.extent.round());
            b.m(id, "floors", f64::from(nw.floors));
            b.m(id, "ways", f64::from(nw.ways));
            b.m(id, "length", nw.length.round());
            for &e in &nw.entrances {
                b.link(id, cave_id[e]);
            }
            for &s in &nw.springs {
                if spring_id[s] != usize::MAX {
                    b.link(id, spring_id[s]);
                }
            }
            if tube {
                b.places[id].line = vec![nw.tube.iter().map(|&q| pt(q)).collect()];
            }
        }
        for sh in &cv.shelters {
            let id = b.add(
                "shelter",
                l.pos(sh.k),
                h(sh.k),
                format!(
                    "sandstone overhang {:.0} m wide, reaching {:.0} m back",
                    sh.width, sh.depth
                ),
            );
            b.m(id, "depth", sh.depth.round());
            b.m(id, "width", sh.width.round());
            b.m(id, "height", sh.height.round());
        }
        cave_area = cv.area;
        // no geothermal spot on a cave entrance or a fall (within 40 m)
        let mut block_at = |k: usize| {
            let (x, y) = (k % n, k / n);
            for j in y.saturating_sub(2)..=(y + 2).min(n - 1) {
                for i in x.saturating_sub(2)..=(x + 2).min(n - 1) {
                    blocked[j * n + i] = true;
                }
            }
        };
        for en in &cv.entrances {
            block_at(en.k);
        }
        for fl in &l.falls {
            for p in [fl.lip, fl.foot] {
                let (i, j) = (
                    ((p.0 / ck) as usize).min(n - 1),
                    ((p.1 / ck) as usize).min(n - 1),
                );
                block_at(j * n + i);
            }
        }
    }

    // geothermal spots (slice 3; GT1, GT2, PL6)
    {
        let g = &t.g;
        let sd = t.sd;
        let rock_at = |x: f64, y: f64| crate::worldgen::geology::rock_at(g, x, y, sd);
        let inp = geothermal::Input {
            vents: &g.volc.vents,
            front: &g.front,
            gn: g.n,
            gkm: g.m / 1000.0,
            rift: t.settings.setting == Some(crate::worldgen::world::Setting::Rift),
            // the whole world code, so worlds that share a seed still draw apart
            world_key: code
                .bytes()
                .fold(0.0, |a: f64, c| (a * 31.0 + f64::from(c)) % 1e6),
            rock_at: &rock_at,
            inside: &inside,
            under_ice: &covered,
            blocked: &blocked,
            canyon: &closed,
            bed: &bed,
            cmask: &cmask,
            sd,
        };
        let spots = geothermal::find(&l, &r.geothermal, &inp);
        clock.tick("geothermal");
        let names = [
            "",
            "warm springs",
            "hot springs",
            "boiling field",
            "fuming field",
            "acid field",
        ];
        let rock_name =
            |q: u8| ["crystalline", "limestone", "soft rock", "volcanic"][q.min(3) as usize];
        let ha = ck * ck * 100.0;
        for sp in &spots {
            let area = sp.cells.len() as f64 * ha;
            let mut parts = vec![format!("{:.0} °C", sp.temp), format!("{area:.1} ha")];
            for (v, what) in [
                (sp.pools, "pool"),
                (sp.geysers, "geyser"),
                (sp.mud_pots, "mud pot"),
                (sp.fumaroles, "fumarole"),
                (sp.gas_hollows, "gas hollow"),
            ] {
                if v > 0 {
                    parts.push(format!("{v} {what}{}", if v == 1 { "" } else { "s" }));
                }
            }
            if sp.terraces {
                parts.push("travertine terraces".into());
            }
            if sp.crust {
                parts.push("sinter crust".into());
            }
            if let Some(w) = sp.warm {
                parts.push(format!("a warm stream for {:.0} m", w.3));
            }
            let id = b.add(
                "geothermal",
                l.pos(sp.k),
                h(sp.k),
                format!(
                    "{}{} (class {}) on {} by {}: {}",
                    ["small ", "", "big ", "extra big "][sp.size as usize],
                    names[sp.class as usize],
                    sp.class,
                    rock_name(sp.rock),
                    match sp.source {
                        "vent" => "a vent",
                        "caldera" => "a caldera floor",
                        "extinct vent" => "an extinct vent",
                        _ => "a deep fault",
                    },
                    parts.join(", ")
                ),
            );
            b.m(id, "class", f64::from(sp.class));
            b.m(id, "temp", sp.temp);
            b.m(id, "area_ha", area);
            b.m(id, "pools", sp.pools as f64);
            b.m(id, "geysers", sp.geysers as f64);
            b.m(id, "mud_pots", sp.mud_pots as f64);
            b.m(id, "fumaroles", sp.fumaroles as f64);
            b.m(id, "gas_hollows", sp.gas_hollows as f64);
            b.m(id, "terraces", f64::from(u8::from(sp.terraces)));
            b.m(id, "crust", f64::from(u8::from(sp.crust)));
            b.m(id, "rock", f64::from(sp.rock));
            b.m(id, "fault", f64::from(u8::from(sp.source == "fault")));
            b.m(id, "size", f64::from(sp.size));
            if let Some((li, a, z, len)) = sp.warm {
                b.m(id, "warm_stream", len);
                b.places[id].line =
                    vec![l.lines[li][a..=z].iter().map(|q| pt((q.x, q.y))).collect()];
            }
            b.ground(id, &sp.cells);
            b.places[id].marks = sp
                .marks
                .iter()
                .map(|&(kind, q)| {
                    let (x, y) = l.pos(q);
                    (geothermal::MARKS[kind as usize], x as f32, y as f32)
                })
                .collect();
        }
    }

    // the map's own forest, asked by the traces, the beavers and the special places: one reader
    // for the three, so a tile is rebuilt once
    let probe: std::cell::OnceCell<Option<land::Probe>> = std::cell::OnceCell::new();

    // traces (slice 4): the lost teams, single remains, empty regions and the landing spot
    {
        let tr = traces::load()?;
        let forest = |x: f64, y: f64| {
            probe
                .get_or_init(|| land::Probe::new(t, code, bake).ok())
                .as_ref()
                .map_or(1.0, |p| p.forest(x, y, 0.1))
        };
        let inp = traces::Input {
            vents: &t.g.volc.vents,
            sd: t.sd,
            world_key: code
                .bytes()
                .fold(0.0, |a: f64, c| (a * 31.0 + f64::from(c)) % 1e6),
            inside: &inside,
            ice_km: &|x, y| t.lf.cold.ice_dist(&t.g, x, y),
            forest: &forest,
            on_ice: &|x, y, e| {
                crate::worldgen::cold::at(&t.lf.cold, &t.g, x, y, e, 0.0, || 0.0).ice > 0
                    || crate::worldgen::cold::tundra(&t.lf.cold, &t.g, x, y).2
                        == crate::worldgen::cold::SNOWBED
            },
        };
        let outs = traces::find(&l, &mut b.places, &tr, &inp)?;
        for o in outs {
            let k = l.k(
                ((o.x / ck) as usize).min(n - 1),
                ((o.y / ck) as usize).min(n - 1),
            );
            let id = b.add(o.kind, (o.x, o.y), h(k), o.why);
            for (name, v) in o.m {
                b.m(id, name, v);
            }
            b.places[id].line = o.line;
            b.places[id].hint = o.hint;
        }
        clock.tick("traces");
    }

    // animal trails (slice 5, AT1 to AT4): a fixed network, hidden in play until found
    {
        let ar = trails::load()?;
        let cols: Vec<(f64, f64)> = b
            .places
            .iter()
            .filter(|p| p.kind == "col")
            .map(|p| (p.x, p.y))
            .collect();
        let on_ice = |x: f64, y: f64, e: f64| {
            crate::worldgen::cold::at(&t.lf.cold, &t.g, x, y, e, 0.0, || 0.0).ice > 0
        };
        for tr in trails::find(&l, &ar, t.sd, &inside, &on_ice, &cols) {
            let [x, y] = tr.line[tr.line.len() / 2];
            let (x, y) = (f64::from(x), f64::from(y));
            let k = l.k(
                ((x / ck) as usize).min(n - 1),
                ((y / ck) as usize).min(n - 1),
            );
            let id = b.add(
                "animal trail",
                (x, y),
                h(k),
                "a trail of the fixed network, hidden until found (AT1, AT2)".to_string(),
            );
            b.m(id, "km", tr.km);
            b.m(id, "herd", f64::from(u8::from(tr.herd)));
            b.places[id].line = vec![tr.line];
        }
        clock.tick("trails");
    }

    // beaver dams and ponds (slice 5, GC7, PL13): on small streams of the forest country
    {
        let br = beavers::load()?;
        let forest = |x: f64, y: f64, rad: f64| {
            probe
                .get_or_init(|| land::Probe::new(t, code, bake).ok())
                .as_ref()
                .map_or(1.0, |p| p.forest(x, y, rad))
        };
        let ha = ck * ck * 100.0;
        for chain in beavers::find(&l, &br, t.sd, &inside, &forest) {
            let nc = chain.len();
            let mut ids = Vec::new();
            for (ci, d) in chain.iter().enumerate() {
                let k = l.k(
                    ((d.x / ck) as usize).min(n - 1),
                    ((d.y / ck) as usize).min(n - 1),
                );
                let area = d.pond.len() as f64 * ha;
                let place = if nc > 1 {
                    format!(", dam {} of a chain of {nc} (from downstream)", ci + 1)
                } else {
                    String::new()
                };
                let id = b.add(
                    "beaver dam",
                    (d.x, d.y),
                    h(k),
                    format!(
                        "beaver dam {:.1} m high and {:.0} m long across a {:.1} m stream, holding a pond of {:.2} ha{place}",
                        d.height_m, d.length_m, d.stream_m, area
                    ),
                );
                b.m(id, "height_m", d.height_m);
                b.m(id, "length_m", d.length_m);
                b.m(id, "stream_m", d.stream_m);
                b.m(id, "pond_ha", area);
                b.m(id, "level_m", d.level_m);
                b.m(id, "chain", nc as f64);
                b.places[id].line = vec![d.crest.to_vec()];
                b.ground(id, &d.pond);
                ids.push(id);
            }
            for w in ids.windows(2) {
                b.places[w[0]].links.push(w[1] as u32);
                b.places[w[1]].links.push(w[0] as u32);
            }
        }
        clock.tick("beaver dams");
    }

    // crystal and fossil spots (slice 5; CF2, CF2a)
    let mut find_rows = Vec::new();
    {
        let fr = finds::load()?;
        let sd = t.sd;
        let g = &t.g;
        let rock_at = |x: f64, y: f64| crate::worldgen::geology::rock_at(g, x, y, sd);
        let of = |kinds: &[&str]| -> Vec<(f64, f64)> {
            b.places
                .iter()
                .filter(|p| kinds.contains(&p.kind))
                .map(|p| (p.x, p.y))
                .collect()
        };
        let caves = of(&["cave", "cave network", "lava tube", "shelter"]);
        let vents = of(&["geothermal"]);
        let rank = |r: &str| match r {
            "Common" => 1.0,
            "Uncommon" => 2.0,
            "Rare" => 3.0,
            "Very rare" => 4.0,
            _ => 5.0,
        };
        let out = |k: usize| {
            let (x, y) = l.pos(k);
            covered(k) || !ac.near(x, y)
        };
        for f in finds::find(&l, g, &fr, sd, &rock_at, &inside, &out, &caves, &vents)? {
            let e = &f.entry;
            let kind = if f.fossil { "fossil" } else { "crystal" };
            let num = e.id[3..].parse::<f64>().unwrap_or(0.0);
            let (status, why) = match &f.outcome {
                finds::Outcome::Placed { x, y, spot } => {
                    let k = l.k(
                        ((x / ck) as usize).min(n - 1),
                        ((y / ck) as usize).min(n - 1),
                    );
                    let why = format!(
                        "{} {} ({}, {}): {}; on {} ground, at a {spot} spot",
                        e.id, e.name, e.collection, e.rarity, e.where_exposed, f.host
                    );
                    let id = b.add(kind, (*x, *y), h(k), why.clone());
                    b.m(id, "entry", num);
                    b.m(id, "rarity", rank(&e.rarity));
                    ("placed", why)
                }
                finds::Outcome::Event {
                    event,
                    x,
                    y,
                    cells,
                    spot,
                } => {
                    let k = l.k(
                        ((x / ck) as usize).min(n - 1),
                        ((y / ck) as usize).min(n - 1),
                    );
                    let why = format!(
                        "{} {} ({}, {}): {}; revealed only by a {event}, on {} ground at a {spot} spot: {} spots of 100 m where it can happen, {:.0} % chance per {event} there",
                        e.id,
                        e.name,
                        e.collection,
                        e.rarity,
                        e.where_exposed,
                        f.host,
                        cells.len(),
                        fr.event_chance * 100.0
                    );
                    let id = b.add("fossil reveal zone", (*x, *y), h(k), why.clone());
                    b.m(id, "entry", num);
                    b.m(id, "rarity", rank(&e.rarity));
                    b.m(id, "spots", cells.len() as f64);
                    b.m(id, "chance", fr.event_chance);
                    b.zone(id, cells);
                    ("event", why)
                }
                finds::Outcome::Absent(w) => ("absent", w.clone()),
                finds::Outcome::Unique => ("unique", "tied to a special place (later)".to_string()),
            };
            find_rows.push(FindRow {
                id: e.id.clone(),
                name: e.name.clone(),
                collection: e.collection.clone(),
                rarity: e.rarity.clone(),
                status,
                why,
            });
        }
        clock.tick("crystals and fossils");
    }

    // special places, natural rarities, and the oldest trees (slice 5); then the homes of the
    // unique crystals and fossil (accepted proposal, 20 Dec)
    {
        let sr = specials::load()?;
        let sd = t.sd;
        let g = &t.g;
        let rock_at = |x: f64, y: f64| crate::worldgen::geology::rock_at(g, x, y, sd);
        let forest = |x: f64, y: f64, rad: f64| {
            probe
                .get_or_init(|| land::Probe::new(t, code, bake).ok())
                .as_ref()
                .map_or(0.0, |p| p.forest(x, y, rad))
        };
        let holes: Vec<(f64, f64)> = b
            .places
            .iter()
            .filter(|p| p.kind == "cave" && p.why.starts_with("swallow hole"))
            .map(|p| (p.x, p.y))
            .collect();
        let inp = specials::Inputs {
            l: &l,
            g,
            lf: &t.lf,
            lakes: &lk,
            sd,
            salt: (seed(sd, code, 0.0, 0.0) % 1_000_003) as f64 / 1_000_003.0 * 1000.0,
            rock_at: &rock_at,
            inside: &inside,
            under_ice: &covered,
            holes,
            forest: &forest,
        };
        let mut homes: Vec<(&'static str, u8, f64, f64, usize)> = Vec::new();
        for sp in specials::find(&inp, &sr) {
            let k = l.k(
                ((sp.x / ck) as usize).min(n - 1),
                ((sp.y / ck) as usize).min(n - 1),
            );
            let id = b.add(sp.kind, (sp.x, sp.y), h(k), sp.why);
            for (name, v) in sp.m {
                b.m(id, name, v);
            }
            b.places[id].line = sp.line;
            b.places[id].marks = sp.marks;
            b.ground(id, &sp.zone);
            homes.push((sp.kind, sp.rank, sp.x, sp.y, id));
        }
        clock.tick("special places");
        let stays = opened(&mut b, &mut ac, &r, &wl.lines, &ridge_node);
        homes.retain(|h| stays[h.4]);
        // a natural bridge one walks onto from both its ends is a way over the water (RC2)
        for i in 0..b.places.len() {
            if b.places[i].kind != "natural bridge" {
                continue;
            }
            let p = &b.places[i];
            let s = &p.line[0];
            let deck = p.z + p.m["height_m"];
            let on = |q: [f32; 2]| ac.stands(f64::from(q[0]), f64::from(q[1]), deck);
            let crossed = on(s[0]) && on(s[s.len() - 1]);
            b.m(i, "crossable", f64::from(u8::from(crossed)));
        }
        // the uniques: the Listening Stone in an arch, the geode in a fissure, the Sleeper in
        // the cave at the foot of a waterfall into a hole; else the rarest special place there is
        let mut taken: Vec<usize> = Vec::new();
        for row in find_rows.iter_mut().filter(|r| r.status == "unique") {
            let want = match row.id.as_str() {
                "CR-049" => "natural arch",
                "CR-050" => "open fissure",
                _ => "waterfall into a hole",
            };
            let free = |i: &usize| !taken.contains(i);
            let home = (0..homes.len())
                .filter(free)
                .find(|&i| homes[i].0 == want)
                .or_else(|| {
                    (0..homes.len())
                        .filter(free)
                        .filter(|&i| homes[i].1 < 12)
                        .min_by_key(|&i| homes[i].1)
                });
            let Some(i) = home else {
                row.status = "absent";
                row.why = "no special place in this world to hold it".to_string();
                continue;
            };
            taken.push(i);
            let (hk, _, x, y, _) = homes[i];
            let kind = if row.id.starts_with("FS") {
                "fossil"
            } else {
                "crystal"
            };
            let why = format!("{} {} (Unique): kept in the {hk} here", row.id, row.name);
            let k = l.k(
                ((x / ck) as usize).min(n - 1),
                ((y / ck) as usize).min(n - 1),
            );
            let id = b.add(kind, (x, y), h(k), why.clone());
            b.m(id, "entry", row.id[3..].parse::<f64>().unwrap_or(0.0));
            b.m(id, "rarity", 5.0);
            row.status = "placed";
            row.why = why;
        }
    }

    // nothing in the map-edge tiles: drop the places that sit, start, end or run there; nor under
    // a glacier (its own place, what stands above the ice or lies on it stays); nor where one
    // cannot get; and renumber the rest
    {
        let stays = opened(&mut b, &mut ac, &r, &wl.lines, &ridge_node);
        // a way whose foot is reached by its rope alone is met at its top: its place is there
        for i in 0..b.places.len() {
            let (kind, line) = (b.places[i].kind, &b.places[i].line);
            if kind != "way" || line.is_empty() {
                continue;
            }
            let e = |q: [f32; 2]| cell(f64::from(q[0]), f64::from(q[1]));
            let (foot, top) = (e(line[0][0]), e(line[0][line[0].len() - 1]));
            if ac.from_top(&no_rope, foot, top) {
                let ((x, y), sd) = (l.pos(top), b.sd);
                let p = &mut b.places[i];
                (p.x, p.y) = ((x * 1000.0).round() / 1000.0, (y * 1000.0).round() / 1000.0);
                p.z = (h(top) * 10.0).round() / 10.0;
                p.biome = l.biome_at(x, y).to_string();
                p.seed = seed(sd, "way", x, y);
                p.m.insert("from_top", 1.0);
            }
        }
        let keep: Vec<bool> = b
            .places
            .iter()
            .zip(&stays)
            .map(|(p, &stays)| {
                stays
                    && inside_pt(p.x, p.y)
                    && p.line
                        .iter()
                        .flatten()
                        .all(|q| inside_pt(f64::from(q[0]), f64::from(q[1])))
                    && (ON_ICE.contains(&p.kind) || !under_ice(p.x, p.y))
            })
            .collect();
        let mut new_id = vec![u32::MAX; keep.len()];
        let mut next = 0u32;
        for (i, &k) in keep.iter().enumerate() {
            if k {
                new_id[i] = next;
                next += 1;
            }
        }
        let old = std::mem::take(&mut b.places);
        for (i, mut p) in old.into_iter().enumerate() {
            if !keep[i] {
                continue;
            }
            p.id = new_id[i];
            p.links = p
                .links
                .iter()
                .map(|&q| new_id[q as usize])
                .filter(|&q| q != u32::MAX)
                .collect();
            b.places.push(p);
        }
    }

    // records (superlatives): one place each
    let mut records = Vec::new();
    let best = |b: &Builder, kind: &str, key: &dyn Fn(&Place) -> f64| {
        b.places
            .iter()
            .filter(|p| p.kind == kind)
            .max_by(|a, c| key(a).total_cmp(&key(c)).then(c.id.cmp(&a.id)))
            .map(|p| (p.id, key(p)))
    };
    let mv = |name: &'static str| move |p: &Place| p.m.get(name).copied().unwrap_or(0.0);
    for (what, kind, key, unit) in [
        (
            "highest summit",
            "summit",
            &(|p: &Place| p.z) as &dyn Fn(&Place) -> f64,
            "m",
        ),
        ("most prominent summit", "summit", &mv("prominence"), "m"),
        ("most isolated summit", "summit", &mv("isolation_km"), "km"),
        ("tallest fall", "fall", &mv("height"), "m"),
        ("tallest climbing way", "way", &mv("height"), "m"),
        ("tallest crag", "crag", &mv("height"), "m"),
        ("longest ridge", "ridge", &mv("length_km"), "km"),
        ("largest lake", "lake", &mv("area_ha"), "ha"),
        ("biggest lake island", "island", &mv("area_ha"), "ha"),
        ("longest portage", "portage", &mv("length"), "m"),
        ("deepest cave network", "cave network", &mv("depth"), "m"),
        ("longest cave network", "cave network", &mv("length"), "m"),
        ("deepest single cave", "cave", &mv("depth"), "m"),
        ("longest lava tube", "lava tube", &mv("length"), "m"),
        ("largest glacier", "glacier", &mv("area_ha"), "ha"),
        ("longest glacier", "glacier", &mv("length_km"), "km"),
        ("longest canyon", "canyon", &mv("length"), "m"),
        ("hottest geothermal spot", "geothermal", &mv("temp"), "°C"),
        (
            "largest geothermal field",
            "geothermal",
            &mv("area_ha"),
            "ha",
        ),
        ("longest warm stream", "geothermal", &mv("warm_stream"), "m"),
        ("deepest canyon", "canyon", &mv("wall_max"), "m"),
        ("hardest canyon", "canyon", &mv("grade"), "grade"),
        ("longest gorge", "gorge", &mv("length"), "m"),
        ("deepest gorge", "gorge", &mv("wall_max"), "m"),
    ] {
        if let Some((id, v)) = best(&b, kind, key) {
            let value = v;
            records.push(Record {
                what,
                id,
                value: (value * 100.0).round() / 100.0,
                unit,
            });
        }
    }
    // the lowest point, away from the sea: a basin, not a beach
    {
        let gap = ((r.records.sea_gap / ck).ceil() as usize).max(bc);
        let bs = gap.max(1);
        let nb = n.div_ceil(bs);
        let mut sea_blk = vec![false; nb * nb];
        for k in 0..n * n {
            if l.sea(k) {
                sea_blk[(k / n / bs) * nb + (k % n) / bs] = true;
            }
        }
        let low = (0..n * n)
            .filter(|&k| {
                if l.sea(k) {
                    return false;
                }
                // nor the map's edge, where rivers leave the world in their cut beds
                let (cx, cy) = (k % n, k / n);
                if cx.min(cy) < gap || cx.max(cy) + gap >= n {
                    return false;
                }
                let (bx, by) = ((k % n) / bs, (k / n) / bs);
                (by.saturating_sub(1)..=(by + 1).min(nb - 1)).all(|j| {
                    (bx.saturating_sub(1)..=(bx + 1).min(nb - 1)).all(|i| !sea_blk[j * nb + i])
                })
            })
            .min_by(|&a, &c| l.e[a].total_cmp(&l.e[c]).then(a.cmp(&c)));
        if let Some(k) = low {
            let id = b.add(
                "low point",
                l.pos(k),
                h(k),
                "the lowest ground of the world away from the sea and the map edge".into(),
            );
            records.push(Record {
                what: "lowest point",
                id: id as u32,
                value: (h(k) * 10.0).round() / 10.0,
                unit: "m",
            });
        }
    }
    clock.tick("records");
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for p in &b.places {
        *counts.entry(p.kind.to_string()).or_default() += 1;
        let sub = match p.kind {
            "way" if p.m.contains_key("access") => Some("way for access".to_string()),
            "summit" => Some(format!(
                "summit {}",
                ["", "minor", "notable", "major"][p.m["tier"] as usize]
            )),
            "rapid" => Some(format!(
                "rapid {}",
                ["", "", "II", "III", "IV+"][p.m["grade"] as usize]
            )),
            "way" if p.m.contains_key("face_route") => Some("way face route".to_string()),
            "way" if p.m["height"] >= r.wall.long_from => Some("way long".to_string()),
            "ridge" if p.m["both_ends"] > 0.5 => Some("ridge both ends".to_string()),
            "lake" => Some(format!("lake {}", p.why.split(',').next().unwrap_or(""))),
            "cave" => Some(format!("cave {}", p.why.split(':').next().unwrap_or(""))),
            "cave network" if p.m["through"] > 0.5 => Some("cave network through".to_string()),
            "cave network" => Some("cave network blind".to_string()),
            "spring" if p.m["on_map"] < 0.5 => Some("spring placed".to_string()),
            "geothermal" => Some(format!("geothermal class {}", p.m["class"])),
            "canyon" => Some(format!(
                "canyon {}",
                ["dry", "seasonal", "wet"][p.m["water"] as usize]
            )),
            _ => None,
        };
        if let Some(s) = sub {
            *counts.entry(s).or_default() += 1;
        }
    }
    counts.insert("wall good km".into(), wl.good_km.round() as usize);
    counts.insert("wall cap".into(), wl.cap.round() as usize);
    counts.insert("wall budget".into(), wl.budget);
    for (name, a) in [
        "limestone",
        "other soft rock",
        "crystalline",
        "volcanic gentle",
    ]
    .iter()
    .zip(cave_area)
    {
        counts.insert(format!("cave area km2 {name}"), a.round() as usize);
    }
    Ok(Index {
        code: code.to_string(),
        stamp: crate::worldgen::cache::STAMP,
        counts,
        records,
        places: b.places,
        finds: find_rows,
    })
}
