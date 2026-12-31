//! What the player writes and draws on their maps (design, Planning layer and PN0; user, 31 Dec,
//! TRANSMISSION 607): notes, names of places and of areas, freehand lines, in three inks. They are
//! the player's own: the walk never reads them. Each can be changed or removed, and every step
//! undone. Limits: `data/source/map/note_rules.csv`.

use super::{At, Game};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Name,
    Note,
    Drawing,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ink {
    #[default]
    Graphite,
    White,
    /// The colour of the explorer's cross (Settings).
    Cross,
}

/// A note, a name or a line drawn; km from the world's corner.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    #[serde(default)]
    pub id: u64,
    pub kind: Kind,
    #[serde(default)]
    pub ink: Ink,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// The middle of what is written, or the first point of the line.
    pub at: At,
    /// The line drawn; for the name of an area, its outline.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub line: Vec<At>,
    /// The place it names, by its kind and its point ("cave 79.510 85.310").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// Metres a pixel of the map it was written on.
    #[serde(default)]
    pub scale: f64,
    #[serde(default)]
    pub day: f64,
    #[serde(default)]
    pub hour: f64,
}

/// Marks as they were before a step; none: not there yet.
type Before = Vec<(u64, Option<Mark>)>;

#[derive(Default)]
pub(super) struct Notes {
    /// By their number, the oldest first.
    all: BTreeMap<u64, Mark>,
    next: u64,
    steps: Vec<Before>,
    /// What the window has not been told of yet.
    new: BTreeSet<u64>,
    again: bool,
}

impl Notes {
    pub fn keep(&self) -> Vec<Mark> {
        self.all.values().cloned().collect()
    }

    pub fn recall(marks: Vec<Mark>) -> Notes {
        let mut n = Notes {
            again: true,
            ..Notes::default()
        };
        for m in marks {
            n.next = n.next.max(m.id + 1);
            n.all.insert(m.id, m);
        }
        n
    }

    fn put(&mut self, id: u64, to: Option<Mark>) -> (u64, Option<Mark>) {
        self.new.insert(id);
        let was = match to {
            Some(m) => self.all.insert(id, m),
            None => self.all.remove(&id),
        };
        (id, was)
    }

    fn step(&mut self, all: Before, most: usize) {
        let before = all.into_iter().map(|(id, to)| self.put(id, to)).collect();
        self.steps.push(before);
        let over = self.steps.len().saturating_sub(most);
        self.steps.drain(..over);
    }

    /// What changed since the last time.
    pub fn news(&mut self) -> Option<Value> {
        let new = std::mem::take(&mut self.new);
        if std::mem::take(&mut self.again) {
            return Some(json!({"all": true, "set": self.keep(), "gone": []}));
        }
        let set: Vec<&Mark> = new.iter().filter_map(|id| self.all.get(id)).collect();
        let gone: Vec<&u64> = new.iter().filter(|id| !self.all.contains_key(id)).collect();
        (!new.is_empty()).then(|| json!({"all": false, "set": set, "gone": gone}))
    }
}

/// Whether a point lies in an outline.
fn holds(outline: &[At], [x, y]: At) -> bool {
    let next = outline.iter().skip(1).chain(outline.first());
    let sides = outline.iter().zip(next);
    let crossed = sides.filter(|(a, b)| {
        (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0]
    });
    crossed.count() % 2 == 1
}

/// The share of the smaller of two areas that lies in the other, read on a grid.
fn shared(a: &[At], b: &[At]) -> f64 {
    const SIDE: usize = 64;
    let of = |l: &[At], c: usize| {
        let v = l.iter().map(|p| p[c]);
        (
            v.clone().fold(f64::MAX, f64::min),
            v.fold(f64::MIN, f64::max),
        )
    };
    let within = |x: (f64, f64), y: (f64, f64), all: &[&[At]]| -> f64 {
        let (w, h) = ((x.1 - x.0) / SIDE as f64, (y.1 - y.0) / SIDE as f64);
        if w <= 0.0 || h <= 0.0 {
            return 0.0;
        }
        let at = |i: usize| {
            [
                x.0 + ((i % SIDE) as f64 + 0.5) * w,
                y.0 + ((i / SIDE) as f64 + 0.5) * h,
            ]
        };
        let on = (0..SIDE * SIDE).filter(|&i| all.iter().all(|l| holds(l, at(i))));
        on.count() as f64 * w * h
    };
    let both = |c: usize| {
        let (p, q) = (of(a, c), of(b, c));
        (p.0.max(q.0), p.1.min(q.1))
    };
    let common = within(both(0), both(1), &[a, b]);
    if common == 0.0 {
        return 0.0;
    }
    let size = |l: &[At]| within(of(l, 0), of(l, 1), &[l]);
    common / size(a).min(size(b)).max(1e-12)
}

impl Game {
    /// The name of an area already on the map that an outline runs over (user, 31 Dec: two areas
    /// named never overlap), but for the area `own`.
    pub fn area_taken(&self, outline: &[At], own: Option<u64>) -> Option<String> {
        let most = self.land.notes.get("area_overlap").copied().unwrap_or(0.0);
        let areas = self
            .notes
            .all
            .values()
            .filter(|m| m.kind == Kind::Name && m.line.len() > 2);
        let mut others = areas.filter(|m| Some(m.id) != own);
        let over = others.find(|m| shared(outline, &m.line) > most)?;
        Some(over.text.replace('\n', " "))
    }

    fn free(&self, m: &Mark, own: Option<u64>) -> Result<(), String> {
        let area = m.kind == Kind::Name && !m.line.is_empty();
        match self.area_taken(&m.line, own).filter(|_| area) {
            Some(name) => Err(format!("it runs over \"{name}\"")),
            None => Ok(()),
        }
    }

    /// What is written, as it may be kept: its spaces trimmed, within the limits.
    fn proper(&self, m: Mark) -> Result<Mark, String> {
        let rule = |id: &str| -> Result<usize, String> {
            let v = self.land.notes.get(id);
            Ok(*v.ok_or_else(|| format!("note_rules.csv has no {id}"))? as usize)
        };
        let ends = |l: &str| l.trim_end().to_string();
        let text: Vec<String> = m.text.lines().map(ends).collect();
        let text = text.join("\n").trim().to_string();
        let (long, lines) = (text.chars().count(), text.lines().count());
        let on = |p: &At| p.iter().all(|v| (0.0..=self.at.world_km).contains(v));
        if !on(&m.at) || !m.line.iter().all(on) || !m.scale.is_finite() {
            return Err("outside the world".into());
        }
        if m.line.len() > rule("line_points")? {
            return Err("the line is too long".into());
        }
        match m.kind {
            Kind::Drawing if m.line.len() < 2 => return Err("no line".into()),
            Kind::Drawing => {}
            _ if text.is_empty() => return Err("nothing written".into()),
            Kind::Note if long > rule("note_longest")? => return Err("too long a note".into()),
            Kind::Name if long > rule("name_longest")? => return Err("too long a name".into()),
            Kind::Name if lines > rule("name_lines")? => return Err("too many lines".into()),
            _ => {}
        }
        Ok(Mark {
            text,
            day: self.at.day,
            hour: self.at.hour,
            ..m
        })
    }

    fn step(&mut self, all: Before) {
        let most = self.land.notes.get("undo_steps").map_or(0, |&n| n as usize);
        self.notes.step(all, most);
    }

    /// One more note, name or line; its number. A place has one name: the new one takes the
    /// place of the old.
    pub fn write(&mut self, m: Mark) -> Result<u64, String> {
        let mut m = self.proper(m)?;
        self.free(&m, None)?;
        let most = self.land.notes.get("marks_most");
        if most.is_some_and(|&n| self.notes.all.len() >= n as usize) {
            return Err("the map is full".into());
        }
        let same = |o: &&Mark| m.place.is_some() && o.place == m.place && o.kind == m.kind;
        let old = self.notes.all.values().filter(same).map(|o| (o.id, None));
        let mut all: Before = old.collect();
        m.id = self.notes.next;
        self.notes.next += 1;
        let id = m.id;
        all.push((id, Some(m)));
        self.step(all);
        Ok(id)
    }

    /// Changes one: what it says, its ink, where it stands.
    pub fn rewrite(&mut self, id: u64, m: Mark) -> Result<(), String> {
        let old = self.notes.all.get(&id).ok_or("no such note")?;
        let same = old.line == m.line;
        let m = Mark {
            id,
            ..self.proper(m)?
        };
        // (renamed, an area stays where it is)
        if !same {
            self.free(&m, Some(id))?;
        }
        self.step(vec![(id, Some(m))]);
        Ok(())
    }

    /// Removes some, in one step.
    pub fn rub_out(&mut self, ids: &[u64]) {
        let here = ids.iter().filter(|id| self.notes.all.contains_key(id));
        let all: Before = here.map(|&id| (id, None)).collect();
        if !all.is_empty() {
            self.step(all);
        }
    }

    /// Takes the last step back; false when there is none.
    pub fn take_back(&mut self) -> bool {
        let Some(before) = self.notes.steps.pop() else {
            return false;
        };
        for (id, was) in before.into_iter().rev() {
            self.notes.put(id, was);
        }
        true
    }

    pub fn marks(&self) -> impl Iterator<Item = &Mark> {
        self.notes.all.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::tests::on_the_test_map;

    fn mark(kind: Kind, text: &str) -> Mark {
        Mark {
            id: 0,
            kind,
            ink: Ink::Graphite,
            text: text.into(),
            at: [77.0, 84.0],
            line: Vec::new(),
            place: None,
            scale: 1.0,
            day: 0.0,
            hour: 0.0,
        }
    }

    #[test]
    fn what_is_written_can_be_changed_removed_and_undone() {
        on_the_test_map("notes", |land| {
            let mut g = Game::new(land, true);
            let texts = |g: &Game| -> Vec<String> { g.marks().map(|m| m.text.clone()).collect() };
            let a = g.write(mark(Kind::Note, "  water here \n\n")).unwrap();
            let cave = |t: &str| Mark {
                place: Some("cave 79.510 85.310".into()),
                ..mark(Kind::Name, t)
            };
            g.write(cave("Bear\nCave")).unwrap();
            // a place has one name
            g.write(cave("Cold Hole")).unwrap();
            assert_eq!(texts(&g), ["water here", "Cold Hole"]);
            g.rewrite(a, mark(Kind::Note, "no water")).unwrap();
            let line = Mark {
                line: vec![[77.0, 84.0], [77.1, 84.1]],
                ink: Ink::White,
                ..mark(Kind::Drawing, "")
            };
            let l = g.write(line).unwrap();
            // the window hears of each change once
            let told = g.news().unwrap().unwrap().told["marks"].clone();
            let n = |k: &str| told[k].as_array().unwrap().len();
            assert_eq!((n("set"), n("gone")), (3, 1));
            g.rub_out(&[a, l, 99]);
            let told = g.news().unwrap().unwrap().told["marks"].clone();
            assert_eq!(told, json!({"all": false, "set": [], "gone": [a, l]}));
            assert_eq!(texts(&g), ["Cold Hole"]);
            // back, one step at a time
            assert!(g.take_back());
            assert_eq!(texts(&g), ["no water", "Cold Hole", ""]);
            assert!(g.take_back() && g.take_back());
            assert_eq!(texts(&g), ["water here", "Cold Hole"]);
            assert!(g.take_back());
            assert_eq!(texts(&g), ["water here", "Bear\nCave"]);
            // kept with the game, and new ones never take an old number
            let k = g.keep().unwrap();
            let k: super::super::Kept =
                serde_json::from_value(serde_json::to_value(&k).unwrap()).unwrap();
            assert!(g.take_back() && g.take_back() && !g.take_back());
            assert!(texts(&g).is_empty());
            g.open(k, None).unwrap();
            assert_eq!(texts(&g), ["water here", "Bear\nCave"]);
            assert_eq!(g.news().unwrap().unwrap().told["marks"]["all"], true);
            assert_eq!(g.write(mark(Kind::Note, "x")).unwrap(), 2);
            // forgetting what was seen leaves them
            g.forget();
            assert_eq!(texts(&g).len(), 3);
        });
    }

    /// Two areas named never overlap; side by side, they may touch (user, 31 Dec).
    #[test]
    fn areas_do_not_overlap() {
        on_the_test_map("areas", |land| {
            let mut g = Game::new(land, true);
            let area = |x: f64, y: f64, r: f64, t: &str| Mark {
                line: (0..24)
                    .map(|i| f64::from(i) / 24.0 * std::f64::consts::TAU)
                    .map(|a| [x + r * a.cos(), y + r * a.sin()])
                    .collect(),
                ..mark(Kind::Name, t)
            };
            let first = g.write(area(77.0, 84.0, 0.5, "Low\nWoods")).unwrap();
            let taken = |g: &Game, m: &Mark| g.area_taken(&m.line, None);
            for (x, r) in [(77.7, 0.5), (77.1, 0.1), (77.0, 2.0)] {
                let m = area(x, 84.0, r, "High Woods");
                assert_eq!(taken(&g, &m).unwrap(), "Low Woods");
                assert!(g.write(m).unwrap_err().contains("Low Woods"));
            }
            // beside it, a hair over the border
            let m = area(77.995, 84.0, 0.5, "High Woods");
            assert!(taken(&g, &m).is_none());
            g.write(m).unwrap();
            // renamed, it is not in its own way; a place inside it still has its name
            g.rewrite(first, area(77.0, 84.0, 0.5, "Old Woods"))
                .unwrap();
            assert!(
                g.rewrite(first, area(77.4, 84.0, 0.5, "Old Woods"))
                    .is_err()
            );
            g.write(mark(Kind::Name, "Cold Hole")).unwrap();
            // removed, its ground is free again
            g.rub_out(&[first]);
            g.write(area(77.1, 84.0, 0.1, "Glade")).unwrap();
        });
    }

    #[test]
    fn what_cannot_be_written_is_refused() {
        on_the_test_map("refused", |land| {
            let mut g = Game::new(land, true);
            let bad = [
                mark(Kind::Note, "  \n "),
                mark(Kind::Note, &"a".repeat(401)),
                mark(Kind::Name, "a\nb\nc\nd\ne"),
                mark(Kind::Drawing, ""),
                Mark {
                    at: [77.0, 1e9],
                    ..mark(Kind::Note, "lost")
                },
                Mark {
                    line: vec![[77.0, f64::NAN]; 3],
                    ..mark(Kind::Drawing, "")
                },
            ];
            for m in bad {
                assert!(g.write(m).is_err());
            }
            assert!(g.rewrite(7, mark(Kind::Note, "x")).is_err());
            assert!(g.marks().count() == 0 && !g.take_back());
        });
    }
}
