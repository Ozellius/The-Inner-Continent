//! Cairns (design, Movement, Cairns): piles of loose stones the explorer builds where they stand,
//! small or large, never of snow (user, 31 Dec, TRANSMISSION 607). One in sight is a landmark; a
//! line of them, each showing from the last, is followed without drifting (`drift.rs`). It stands
//! a season as it was built, then it wears and falls, unless it is put right again. Rules:
//! `data/source/move/cairns.csv`, `cairn_grounds.csv` and the `cairn_*` of `walk_rules.csv`.

use crate::walk::table;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Days of a year.
const YEAR: f64 = 365.0;

/// A size of cairn.
#[derive(Clone, Debug)]
pub struct Kind {
    pub id: String,
    pub minutes: f64,
    /// How far it shows on a clear day, m, and how much farther than the map detail does in bad
    /// weather or in the dark.
    pub seen: f64,
    pub bad: f64,
    pub height: f64,
}

pub struct Rules {
    pub kinds: Vec<Kind>,
    /// Whether each ground has loose stones.
    stones: Vec<bool>,
}

impl Rules {
    pub fn load(root: &Path) -> Result<Rules, String> {
        let kinds = (table(root, "move/cairns.json")?.iter())
            .map(|v| {
                let n = |c: &str| v[c].as_f64().ok_or_else(|| format!("cairns: no {c}"));
                Ok(Kind {
                    id: v["id"].as_str().ok_or("cairns: no ID")?.into(),
                    minutes: n("minutes")?,
                    seen: n("seen_from")?,
                    bad: n("in_bad_weather")?,
                    height: n("height")?,
                })
            })
            .collect::<Result<_, String>>()?;
        let rows = table(root, "move/cairn_grounds.json")?;
        let has = |id: &str| {
            let listed = rows.iter().filter_map(|v| v["grounds"].as_str());
            (listed.flat_map(|l| l.split(';'))).any(|g| g.trim() == id)
        };
        let stones = (table(root, "world/ground_types.json")?.iter())
            .map(|g| has(g["id"].as_str().unwrap_or("")))
            .collect();
        Ok(Rules { kinds, stones })
    }

    pub fn kind(&self, id: &str) -> Option<&Kind> {
        self.kinds.iter().find(|k| k.id == id)
    }

    pub fn stony(&self, ground: u8) -> bool {
        self.stones.get(usize::from(ground)) == Some(&true)
    }
}

/// A cairn, km from the world's corner; kept with the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cairn {
    pub x: f64,
    pub y: f64,
    pub kind: String,
    /// The day of the year it was built or last put right, and the days it stands from then on.
    pub day: f64,
    pub stands: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Whole,
    Worn,
    Fallen,
}

impl Cairn {
    pub fn age(&self, day: f64) -> f64 {
        (day.round() - self.day).rem_euclid(YEAR)
    }

    /// How it is on a day. `wears`: days from worn to fallen.
    pub fn state(&self, day: f64, wears: f64) -> State {
        match self.age(day) - self.stands {
            over if over <= 0.0 => State::Whole,
            over if over <= wears => State::Worn,
            _ => State::Fallen,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cairn_stands_wears_and_falls() {
        let c = |stands: f64| Cairn {
            x: 0.0,
            y: 0.0,
            kind: "small".into(),
            day: 300.0,
            stands,
        };
        let on = |c: &Cairn, day: f64| c.state(day, 91.25);
        // (over the turn of the year)
        assert_eq!(on(&c(91.25), 300.0), State::Whole);
        assert_eq!(on(&c(91.25), 26.0), State::Whole);
        assert_eq!(on(&c(91.25), 27.0), State::Worn);
        assert_eq!(on(&c(91.25), 118.0), State::Fallen);
        assert_eq!(on(&c(182.5), 117.0), State::Whole);
    }

    #[test]
    fn stones_come_from_stony_ground() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let r = Rules::load(&root).unwrap();
        let grounds = table(&root, "world/ground_types.json").unwrap();
        let of = |id: &str| grounds.iter().position(|g| g["id"] == id).unwrap() as u8;
        assert!(["rock", "scree", "boulders"].iter().all(|g| r.stony(of(g))));
        // (no cairn of snow: user)
        let bare = ["snow", "ice", "sand", "soil", "bog", "water"];
        assert!(bare.iter().all(|g| !r.stony(of(g))));
        let (small, large) = (r.kind("small").unwrap(), r.kind("large").unwrap());
        assert!(large.seen > small.seen && large.minutes > small.minutes);
    }
}
