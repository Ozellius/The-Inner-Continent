//! The colours of the plants on every day of the year, as tables: how the ground of each kind of
//! cell differs from the undated map (`tints`), and the leaves of each species (`leaves`). The
//! live map is drawn once without a date; the client colours it with these at once for any day,
//! pixel by pixel (`draw::Drawn::season`), and draws the plants themselves (`draw::plants`).

use super::draw::{V_FOREST, V_GRASS, V_KRUMM, V_RAIN, V_SCRUB, V_SWAMP};
use super::input::Cover;
use super::js::{fbm, mix, round, u8of};
use super::season::Season;

/// Delays the tables hold, days: from `-LATE_FROM` on.
pub const LATES: usize = 112;
const LATE_FROM: f64 = 52.0;
/// A patch of the map turns as one: the delays go by steps of so many days, so that the colours
/// of a season meet along hard edges, never through a gradient (user, 26 Dec; the step Proposed).
const PATCH_DAYS: f64 = 7.0;
/// The table's units: the colour added is in 1/32, the share of the undated colour in 1/8192.
const ADD: f64 = 32.0;
const SHARE: f64 = 8192.0;
/// How much of a cell's own colour the finished map keeps: under trees; in the open, where the
/// drawing blends the ground around in (measured between pictures of day 196 and day 264).
const KEPT: [f64; 2] = [0.8, 0.42];

/// What gives a cell its colour through the year: 0 nothing, 1 a forest, 2 grass, 3 shrubs,
/// 4 shrubs in grass; and its stand.
pub(super) type What = (u8, u8);

/// The place in a table of a delay, days: `late` by steps for the ground, `own` for one plant.
pub(super) fn late(delay: f64) -> u8 {
    own((delay / PATCH_DAYS).round() * PATCH_DAYS)
}
pub(super) fn own(delay: f64) -> u8 {
    (round(delay) + LATE_FROM).clamp(0.0, LATES as f64 - 1.0) as u8
}
/// The days of a place in a table.
pub(super) fn days(late: u8) -> f64 {
    f64::from(late) - LATE_FROM
}

pub(super) fn what(cv: &Cover, ssn: &Season, k: usize) -> What {
    let (Some(stand), Some(temp)) = (cv.stand.as_ref(), cv.temp.as_ref()) else {
        return (0, 0);
    };
    let meadow = f64::from(temp[k]) / 4.0 - 30.0 < ssn.rule.grass_warmth_max;
    let open_marsh = cv.wet.as_ref().is_some_and(|w| w[k] & 3 == 3);
    let shrub = cv.shrub.as_ref().map_or(0, |s| s[k]);
    if [V_FOREST, V_RAIN, V_KRUMM, V_SWAMP].contains(&cv.v[k]) && !open_marsh {
        if stand[k] == 0 { (0, 0) } else { (1, stand[k]) }
    } else if cv.v[k] == V_GRASS && meadow {
        (2, 0)
    } else if shrub != 0 {
        (if cv.v[k] != V_SCRUB && meadow { 4 } else { 3 }, shrub)
    } else {
        (0, 0)
    }
}

/// The number of a kind in the table: nothing, the forests by stand, grass, the shrubs by stand
/// alone, then in grass.
pub(super) fn kind(ssn: &Season, (what, st): What) -> u8 {
    let (f, h) = ssn.stands();
    let st = usize::from(st);
    (match what {
        1 => 1 + st,
        2 => 1 + f,
        3 => 2 + f + st,
        4 => 2 + f + h + st,
        _ => 0,
    }) as u8
}
fn kinds(ssn: &Season) -> usize {
    let (f, h) = ssn.stands();
    2 + f + 2 * h
}

/// The colour a kind adds to the undated ground, and the share of it that stays.
pub(super) fn tone(ssn: &Season, (what, st): What, delay: f64) -> ([f64; 3], f64) {
    match what {
        1 => (ssn.under(st, delay), 1.0),
        2 => (ssn.grass(delay).map(|v| v * ssn.rule.share_grass), 1.0),
        3 | 4 => {
            let (c, u) = ssn.scrub(st, delay);
            let g = if what == 4 {
                ssn.grass(delay)
            } else {
                [0.0; 3]
            };
            let t = ssn.rule.share_tussock;
            let add = |q: usize| g[q] * t * (1.0 - u) + c[q] * u;
            ([add(0), add(1), add(2)], 1.0 - u)
        }
        _ => ([0.0; 3], 1.0),
    }
}

pub struct Tints {
    /// each cell's kind of ground (0: its colour never changes) and its delay's place in the table
    pub kind: Vec<u8>,
    pub late: Vec<u8>,
    /// how many kinds there are, 0 included
    pub kinds: usize,
    /// days x kinds x `LATES` x (red, green, blue added; share kept); a kind this map has not
    /// changes nothing
    pub table: Vec<i16>,
}

pub fn tints(cv: &Cover, ssn: &mut Season, days: usize) -> Option<Tints> {
    let temp = cv.temp.as_ref()?;
    cv.stand.as_ref()?;
    let n = cv.n;
    let whats: Vec<What> = (0..n * n).map(|k| what(cv, ssn, k)).collect();
    let mut there: Vec<Option<What>> = vec![None; kinds(ssn)];
    let (mut kind_of, mut late_of) = (vec![0u8; n * n], vec![0u8; n * n]);
    for (k, &w) in whats.iter().enumerate() {
        let q = kind(ssn, w);
        if q == 0 {
            continue;
        }
        there[usize::from(q)] = Some(w);
        let place = |c: usize| (c as f64 + 0.5) * 0.02 / 0.25;
        let d = cv.delay_of(ssn, temp, k)
            + ssn.rule.days_place * (fbm(place(k % n), place(k / n), 171.0, 3) - 0.5);
        (kind_of[k], late_of[k]) = (q, late(d));
    }
    let mut table = Vec::with_capacity(days * there.len() * LATES * 4);
    for day in 1..=days {
        ssn.set_day(day as f64);
        for w in &there {
            for l in 0..LATES {
                let (add, share) = w.map_or(([0.0; 3], 1.0), |w| tone(ssn, w, self::days(l as u8)));
                let kept = KEPT[usize::from(w.is_none_or(|w| w.0 != 1))];
                table.extend(add.map(|v| (v * kept * ADD).round() as i16));
                table.push(((1.0 - (1.0 - share) * kept) * SHARE).round() as i16);
            }
        }
    }
    Some(Tints {
        kind: kind_of,
        late: late_of,
        kinds: there.len(),
        table,
    })
}

/// Rows of `leaves` that no calendar gives, those of the stones after them: trees with no stand (broadleaf, tropical, alone in
/// the open), a thorn tree, a shrub, a tussock, a tree of the marsh islands.
pub(super) const R_TREE: u8 = 0;
pub(super) const R_TROPICAL: u8 = 1;
pub(super) const R_LONE: u8 = 2;
pub(super) const R_THORN: u8 = 3;
pub(super) const R_SHRUB: u8 = 4;
pub(super) const R_TUSSOCK: u8 = 5;
pub(super) const R_ISLAND: u8 = 6;
const FIXED: usize = 7 + STONES.len();

/// A kind of stone: its row in `leaves`; its colour and strength painted on a picture; its flat
/// colour drawn live (the painted one over its usual ground).
pub(super) struct Stone {
    pub row: u8,
    pub col: [f64; 3],
    pub a: f64,
    live: [f64; 3],
}
const fn stone(row: u8, col: [f64; 3], a: f64, live: [f64; 3]) -> Stone {
    Stone { row, col, a, live }
}
/// The stones of rock, of rubble, of talus; the dots of scree, gravel, fans and moraines; rough
/// lava, volcanic sand; termite mounds.
pub(super) const STONES: [Stone; 10] = {
    use super::draw::c;
    [
        stone(7, [112.0, 104.0, 96.0], 0.45, [174.0, 164.0, 151.0]),
        stone(8, [140.0, 130.0, 116.0], 0.75, [163.0, 153.0, 139.0]),
        stone(9, [120.0, 112.0, 102.0], 0.75, [150.0, 141.0, 130.0]),
        stone(10, c::SCREE, 1.0, c::SCREE),
        stone(11, c::GRAVEL_DOT, 0.8, [152.0, 151.0, 146.0]),
        stone(12, c::FAN_DOT, 0.85, [184.0, 172.0, 147.0]),
        stone(13, c::MORAINE_DOT, 0.85, [152.0, 124.0, 95.0]),
        stone(14, [90.0, 82.0, 76.0], 0.9, [100.0, 92.0, 86.0]),
        stone(15, [142.0, 138.0, 128.0], 0.85, [150.0, 146.0, 137.0]),
        stone(16, [176.0, 138.0, 90.0], 0.95, [178.0, 141.0, 94.0]),
    ]
};

/// The row of a tree's species, or of a shrub's (its flowers or fruits are the row after).
pub(super) fn tree_row(i: usize) -> u8 {
    (FIXED + i) as u8
}
pub(super) fn bush_row(ssn: &Season, i: usize) -> u8 {
    (FIXED + ssn.species().0.len() + 2 * i) as u8
}

/// The colours of the plants themselves: days x rows x `LATES` x (red, green, blue; how much of
/// its flowers or fruits a shrub shows, on their own row). Returns the table and its rows.
pub fn leaves(ssn: &mut Season, days: usize) -> (Vec<u8>, usize) {
    use super::draw::c;
    let fixed = [
        c::TREE,
        c::TROPIC,
        c::SAV_TREE,
        [138.0, 154.0, 85.0],
        c::SHRUB,
        c::TUSSOCK,
        [79.0, 122.0, 64.0],
    ];
    let (trees, bushes) = ssn.species();
    let (trees, bushes) = (trees.to_vec(), bushes.to_vec());
    let rows = FIXED + trees.len() + 2 * bushes.len();
    let mut out = Vec::with_capacity(days * rows * LATES * 4);
    for day in 1..=days {
        ssn.set_day(day as f64);
        let mut row = |f: &dyn Fn(f64) -> ([f64; 3], f64)| {
            for l in 0..LATES {
                let (col, a) = f(self::days(l as u8));
                out.extend(col.map(u8of));
                out.push(u8of(a * 255.0));
            }
        };
        for col in fixed.into_iter().chain(STONES.iter().map(|s| s.live)) {
            row(&|_| (col, 0.0));
        }
        for t in &trees {
            row(&|d| (ssn.symbol(t, d), 0.0));
        }
        for b in &bushes {
            let own = |v: [f64; 3]| mix(v, [168.0, 182.0, 148.0], 0.2);
            row(&|d| (own(ssn.leaf(b, d)), 0.0));
            row(&|d| (own(b.show.map_or([0.0; 3], |s| s.2)), ssn.shows(b, d)));
        }
    }
    (out, rows)
}
