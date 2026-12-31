//! The game as a server of one: `worldgen testmap play` keeps a game running and talks with the
//! window. Each line that comes in is an intent as JSON, `{"id": 3, "do": "add", "x": …}`; each
//! line that goes out is the answer to one (`{"re": 3, "ok": …}` or `{"re": 3, "error": "…"}`) or
//! what has changed (`{"up": {…}, "maps": [["best", 250000], …]}`), the bytes of its maps right
//! behind it. The time runs here: the window only draws.
//!
//! In a world the ground follows the explorer: `wants` in what changed names the corner of the
//! next square; `ground` reads it from its folder while the game goes on, and is answered once
//! it is read; `enter` goes on on it. Without it the walk waits near the edge.

use crate::atlas::Far;
use crate::game::{Game, Kept, Mark, Said};
use crate::land::Land;
use crate::testmap::State;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The walk goes on this often.
const TICK: Duration = Duration::from_millis(30);
/// A computer that stops for longer does not make the explorer jump ahead.
const LONGEST: f64 = 0.2;
/// While the hour runs, what shows is looked at again this often.
const LOOK: Duration = Duration::from_millis(140);
/// Fastest walk in the sandbox, times the game's pace.
const FASTEST: f64 = 100.0;

/// The game and how fast it runs.
struct Server {
    root: PathBuf,
    /// The state of the start.
    start: State,
    game: Game,
    speed: f64,
    /// The next ground, once it is read.
    next: Option<Arc<Land>>,
    /// Where a ground being read comes back.
    back: Sender<In>,
}

fn mark(v: &Value) -> Result<Mark, String> {
    serde_json::from_value(v["mark"].clone()).map_err(|e| format!("mark: {e}"))
}

/// What reaches the server: a line of the window, its end, or a ground read for an intent.
enum In {
    Line(String),
    End,
    Ground(Value, Result<Box<Land>, String>),
}

impl Server {
    fn new(root: &Path, land: Arc<Land>, back: Sender<In>) -> Server {
        Server {
            root: root.into(),
            start: land.start.clone(),
            game: Game::new(land, true),
            speed: 1.0,
            next: None,
            back,
        }
    }

    /// Reads a ground beside the game.
    fn read(&self, v: &Value) -> Result<(), String> {
        let dir = |k: &str| v[k].as_str().map(PathBuf::from).ok_or("no folder");
        let (dir, year) = (dir("dir")?, dir("year")?);
        let (root, back, id) = (self.root.clone(), self.back.clone(), v["id"].clone());
        std::thread::spawn(move || {
            let land = Land::load(&root, &dir, &year).map(Box::new);
            // (nobody listens any more once the game is over)
            let _ = back.send(In::Ground(id, land));
        });
        Ok(())
    }

    /// Does what one line asks.
    fn act(&mut self, v: &Value) -> Result<Value, String> {
        let num = |k: &str| {
            let n = v[k].as_f64().filter(|n| n.is_finite());
            n.ok_or_else(|| format!("no number {k}"))
        };
        let yes = |k: &str| v[k] == true;
        let g = &mut self.game;
        match v["do"].as_str().unwrap_or("") {
            "add" => g.add([num("x")?, num("y")?])?,
            "go" => g.go()?,
            "back" => return Ok(json!(g.back()?)),
            // (the parts of the state that change)
            "set" => {
                let mut st = serde_json::to_value(g.state()).map_err(|e| e.to_string())?;
                for k in ["x", "y", "day", "hour", "weather"] {
                    if !v[k].is_null() {
                        st[k] = v[k].clone();
                    }
                }
                g.set(serde_json::from_value(st).map_err(|e| format!("state: {e}"))?)?;
            }
            "start" => {
                let s = &self.start;
                if (g.state().x0, g.state().y0) != (s.x0, s.y0) {
                    let on = |l: &Arc<Land>| (l.start.x0, l.start.y0) == (s.x0, s.y0);
                    let land = self.next.take().filter(on);
                    g.enter_at(land.ok_or("the ground of the start is missing")?, s.clone())?;
                }
                g.wear(Default::default());
                g.raise(Vec::new());
                g.quiet();
                g.set(s.clone())?;
            }
            // a situation: a state, a skill and gear, nothing before it
            "open" => {
                let st: State = serde_json::from_value(v["state"].clone())
                    .map_err(|e| format!("state: {e}"))?;
                g.check(&st)?;
                g.clear()?;
                g.equip(num("skill")?, yes("rig"), yes("lamp"));
                g.load_boat(false)?;
                g.set(st)?;
            }
            "equip" => g.equip(num("skill")?, yes("rig"), yes("lamp")),
            "boat" => g.load_boat(yes("on"))?,
            "progress" => {
                let to = serde_json::from_value(v["to"].clone())
                    .map_err(|e| format!("progress: {e}"))?;
                g.progress(v["place"].as_str().ok_or("no place")?, to);
            }
            // what the player writes and draws
            "write" => return Ok(json!(g.write(mark(v)?)?)),
            "rewrite" => g.rewrite(num("mark_id")? as u64, mark(v)?)?,
            "rub" => {
                let ids: Vec<u64> =
                    serde_json::from_value(v["ids"].clone()).map_err(|e| format!("ids: {e}"))?;
                g.rub_out(&ids);
            }
            "unwrite" => return Ok(json!(g.take_back())),
            // whether an outline is free to be named: the name of the area it runs over
            "area" => {
                let line: Vec<[f64; 2]> =
                    serde_json::from_value(v["line"].clone()).map_err(|e| format!("line: {e}"))?;
                return Ok(json!(g.area_taken(&line, None)));
            }
            "writing" => g.writes(yes("on")),
            "pause" => g.set_pause(
                serde_json::from_value(v["how"].clone()).map_err(|e| format!("pause: {e}"))?,
            ),
            "build" => g.build_cairn(v["cairn"].as_str().ok_or("no kind of cairn")?)?,
            "repair" => g.repair_cairn()?,
            "choose" => g.choose(yes("straight"), yes("own_map")),
            "learn" => g.learn(v["skill"].as_str().ok_or("no skill")?, num("level")?),
            // what the menu of a point can offer, and Look, which takes no time
            "aim" => return g.aim([num("x")?, num("y")?]),
            "look" => return g.look_at([num("x")?, num("y")?]),
            "observe" | "analyse" => {
                let act = serde_json::from_value(v["do"].clone()).map_err(|e| e.to_string())?;
                let at = (!v["x"].is_null()).then(|| Ok::<_, String>([num("x")?, num("y")?]));
                g.start(act, at.transpose()?)?;
            }
            "speed" => {
                self.speed = num("speed")?.clamp(0.0, FASTEST);
                g.hurry(self.speed);
            }
            "voices" => g.listen(
                serde_json::from_value(v["often"].clone()).map_err(|e| format!("often: {e}"))?,
            ),
            "again" => g.again(num("times")? as usize)?,
            "forget" => g.forget(),
            "hash" => return Ok(json!(g.hash()?)),
            "keep" => return serde_json::to_value(g.keep()?).map_err(|e| e.to_string()),
            "load" => {
                let k: Kept =
                    serde_json::from_value(v["kept"].clone()).map_err(|e| format!("game: {e}"))?;
                let on = |l: &&Arc<Land>| (l.start.x0, l.start.y0) == (k.state.x0, k.state.y0);
                let next = self.next.as_ref().filter(on).cloned();
                return Ok(json!(g.open(k, next)?));
            }
            "world" => g.show_world(),
            "enter" => {
                let next = self.next.take().ok_or("no next ground")?;
                g.enter(next)?;
            }
            o => return Err(format!("unknown intent {o:?}")),
        }
        Ok(Value::Null)
    }

    /// Goes on with the game by so many real seconds; what goes wrong ends the walk and is said.
    fn run(&mut self, seconds: f64, all: bool) {
        let hours =
            seconds.min(LONGEST) / 3600.0 * self.game.pace() * self.speed * self.game.slowed();
        let done = (self.game.advance(hours)).and_then(|()| self.game.settle(all));
        if let Err(text) = done {
            self.game.fail(Said::Failed { text });
        }
    }

    fn tell(&mut self, out: &mut impl Write) -> Result<(), String> {
        let Some(news) = self.game.news()? else {
            return Ok(());
        };
        let maps: Vec<_> = news.maps.iter().map(|(k, m)| (k, m.len())).collect();
        let mut send = || {
            writeln!(out, "{}", json!({"up": news.told, "maps": maps}))?;
            news.maps.values().try_for_each(|m| out.write_all(m))?;
            out.flush()
        };
        send().map_err(|e: std::io::Error| e.to_string())
    }

    fn serve(&mut self, lines: &Receiver<In>, out: &mut impl Write) -> Result<(), String> {
        let (mut last, mut looked) = (Instant::now(), Instant::now());
        self.run(0.0, true);
        self.tell(out)?;
        // (an answer goes out once what it changed has)
        let mut answers = Vec::new();
        loop {
            let wait = if self.game.busy() {
                TICK.saturating_sub(last.elapsed())
            } else if self.game.waits() {
                LOOK.saturating_sub(looked.elapsed())
            } else {
                Duration::from_secs(3600)
            };
            let mut next = match lines.recv_timeout(wait) {
                Ok(l) => Some(l),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => Some(In::End),
            };
            let mut over = false;
            let walked = self.game.busy();
            while let Some(it) = next {
                let (id, done) = match it {
                    In::End => {
                        over = true;
                        break;
                    }
                    In::Ground(id, Ok(land)) => {
                        self.next = Some(Arc::from(land));
                        (id, Ok(Value::Null))
                    }
                    In::Ground(id, Err(e)) => (id, Err(e)),
                    In::Line(l) => {
                        let v: Value = serde_json::from_str(&l).map_err(|e| format!("{e}: {l}"))?;
                        if v["do"] == "ground" && self.read(&v).is_ok() {
                            // (answered once it is read)
                            next = lines.try_recv().ok();
                            continue;
                        }
                        (v["id"].clone(), self.act(&v))
                    }
                };
                answers.push(match done {
                    Ok(ok) => json!({"re": id, "ok": ok}),
                    Err(e) => json!({"re": id, "error": e}),
                });
                next = lines.try_recv().ok();
            }
            // (a walk that has just begun begins now)
            let passed = if walked {
                last.elapsed()
            } else {
                Duration::ZERO
            };
            if passed < TICK && walked && self.game.busy() && !over {
                continue;
            }
            // (real time goes on while the explorer stands)
            if !walked {
                self.game.rest(last.elapsed().as_secs_f64());
            }
            let now = SystemTime::now().duration_since(UNIX_EPOCH);
            self.game
                .today(now.map_or(0.0, |d| d.as_secs_f64() / 86400.0));
            last = Instant::now();
            let all = looked.elapsed() >= LOOK;
            if all {
                looked = last;
            }
            self.run(passed.as_secs_f64(), all);
            self.tell(out)?;
            for re in answers.drain(..) {
                writeln!(out, "{re}").map_err(|e| e.to_string())?;
            }
            out.flush().map_err(|e| e.to_string())?;
            if over {
                return Ok(());
            }
        }
    }
}

/// Runs a game on a square until its window closes. `year_dir`: where `testmap::year` wrote its
/// files; `bake`: the baked world it is a part of, for what shows from afar.
pub fn play(root: &Path, dir: &Path, year_dir: &Path, bake: Option<&Path>) -> Result<(), String> {
    let land = Arc::new(Land::load(root, dir, year_dir)?);
    let (send, lines) = channel();
    let back = send.clone();
    std::thread::spawn(move || {
        for l in std::io::stdin().lock().lines() {
            let Ok(l) = l else { break };
            if send.send(In::Line(l)).is_err() {
                return;
            }
        }
        let _ = send.send(In::End);
    });
    let far = bake.map(|b| Far::read(b, land.start.world_km));
    let mut server = Server::new(root, land, back);
    server.game.around(far.transpose()?.map(Arc::new));
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    server.serve(&lines, &mut out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What was told, each with how many maps came with it.
    fn messages(mut left: &[u8]) -> Vec<(Value, usize)> {
        let mut all = Vec::new();
        while let Some(end) = left.iter().position(|&b| b == b'\n') {
            let v: Value = serde_json::from_slice(&left[..end]).unwrap();
            left = &left[end + 1..];
            let sizes: Vec<_> = (v["maps"].as_array().into_iter().flatten())
                .map(|m| m[1].as_u64().unwrap() as usize)
                .collect();
            left = &left[sizes.iter().sum()..];
            all.push((v, sizes.len()));
        }
        assert!(left.is_empty());
        all
    }

    /// Each intent is answered in its turn, after what it changed; what cannot be done says why
    /// and changes nothing.
    #[test]
    fn intents_and_answers() {
        crate::land::tests::on_the_test_map("play", |land| {
            let start = land.start.clone();
            let (send, lines) = channel();
            let mut server = Server::new(Path::new("."), land, send.clone());
            for l in [
                json!({"id": 1, "do": "add", "x": 77.33, "y": 84.6}),
                json!({"id": 2, "do": "fly"}),
                json!({"id": 3, "do": "set", "hour": 31}),
                json!({"id": 4, "do": "set", "day": 40}),
                json!({"id": 5, "do": "keep"}),
            ] {
                send.send(In::Line(l.to_string())).unwrap();
            }
            send.send(In::End).unwrap();
            let mut out = Vec::new();
            server.serve(&lines, &mut out).unwrap();
            let (mut re, mut ways, mut maps) = (Vec::new(), 0, 0);
            for (v, with) in messages(&out) {
                maps += with;
                if v["re"].is_null() {
                    assert!(re.is_empty(), "told after the answers");
                    ways += usize::from(v["up"]["way"].is_object());
                } else {
                    re.push(v);
                }
            }
            assert!(ways == 1 && maps >= 5);
            let ids: Vec<_> = re.iter().map(|v| v["re"].as_u64().unwrap()).collect();
            assert_eq!(ids, [1, 2, 3, 4, 5]);
            let failed: Vec<_> = re.iter().map(|v| v["error"].is_string()).collect();
            assert_eq!(failed, [false, true, true, false, false]);
            assert_eq!(re[4]["ok"]["state"]["day"], 40.0);
            assert_eq!(re[4]["ok"]["state"]["hour"], start.hour);
        });
    }

    /// The boat and the places used or done are told as they change, and kept with the game.
    #[test]
    fn the_boat_and_the_places_done_are_kept() {
        crate::land::tests::on_the_test_map("marks", |land| {
            let (send, lines) = channel();
            let mut server = Server::new(Path::new("."), land, send.clone());
            let (a, b) = ("cave 79.510 85.310", "way 79.670 78.050");
            for l in [
                json!({"id": 1, "do": "boat", "on": true}),
                json!({"id": 2, "do": "progress", "place": a, "to": "used"}),
                json!({"id": 3, "do": "progress", "place": b, "to": "done"}),
                json!({"id": 4, "do": "progress", "place": b, "to": "eaten"}),
                json!({"id": 5, "do": "keep"}),
            ] {
                send.send(In::Line(l.to_string())).unwrap();
            }
            send.send(In::End).unwrap();
            let mut out = Vec::new();
            server.serve(&lines, &mut out).unwrap();
            let all = messages(&out);
            let last = |k: &str| {
                let told = all.iter().rev().find(|(v, _)| !v["up"][k].is_null());
                told.unwrap().0["up"][k].clone()
            };
            let done = json!({a: "used", b: "done"});
            assert_eq!(
                (last("progress"), last("gear")["boat"].clone()),
                (done.clone(), json!(true))
            );
            let answer = |id: u64| &all.iter().find(|(v, _)| v["re"] == id).unwrap().0;
            assert!(answer(4)["error"].is_string());
            let kept = &answer(5)["ok"];
            assert_eq!((&kept["progress"], &kept["boat"]), (&done, &json!(true)));
            // a game opened again has them; one begun anew does not
            let k: Kept = serde_json::from_value(kept.clone()).unwrap();
            let g = &mut server.game;
            g.forget();
            g.load_boat(false).unwrap();
            assert!(g.keep().unwrap().progress.is_empty());
            g.open(k, None).unwrap();
            let again = g.keep().unwrap();
            assert!(again.boat && again.progress.len() == 2);
        });
    }

    /// What is written on the map is told back and can be undone; what cannot be done says why.
    #[test]
    fn writing_on_the_map() {
        crate::land::tests::on_the_test_map("write", |land| {
            let (send, lines) = channel();
            let mut server = Server::new(Path::new("."), land, send.clone());
            let note = |t: &str| json!({"kind": "note", "text": t, "at": [77.0, 84.0]});
            for l in [
                json!({"id": 1, "do": "writing", "on": true}),
                json!({"id": 2, "do": "write", "mark": note("water")}),
                json!({"id": 3, "do": "rewrite", "mark_id": 0, "mark": note("no water")}),
                json!({"id": 4, "do": "write", "mark": {"kind": "map"}}),
                json!({"id": 5, "do": "pause", "how": "real"}),
                json!({"id": 6, "do": "build", "cairn": "snow"}),
                json!({"id": 7, "do": "rub", "ids": [0]}),
                json!({"id": 8, "do": "unwrite"}),
                json!({"id": 9, "do": "keep"}),
            ] {
                send.send(In::Line(l.to_string())).unwrap();
            }
            send.send(In::End).unwrap();
            let mut out = Vec::new();
            server.serve(&lines, &mut out).unwrap();
            let all = messages(&out);
            let answer = |id: u64| &all.iter().find(|(v, _)| v["re"] == id).unwrap().0;
            assert_eq!(
                (&answer(2)["ok"], &answer(8)["ok"]),
                (&json!(0), &json!(true))
            );
            assert!([4, 6].iter().all(|&id| answer(id)["error"].is_string()));
            assert_eq!(answer(9)["ok"]["notes"][0]["text"], "no water");
            let last = |k: &str| {
                let told = all.iter().rev().find(|(v, _)| !v["up"][k].is_null());
                told.unwrap().0["up"][k].clone()
            };
            assert_eq!(last("marks")["set"][0]["ink"], "graphite");
            assert_eq!(last("gear")["slowed"], 0.0);
        });
    }

    /// The next ground is read while the game goes on, and entered; a ground that is not there
    /// says so.
    #[test]
    fn the_next_ground() {
        crate::land::tests::on_two_squares("next", |[a, b]| {
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
            let (send, lines) = channel();
            let land = Arc::new(Land::load(&root, &a[0], &a[1]).unwrap());
            let mut server = Server::new(&root, land, send.clone());
            let line = |v: Value| send.send(In::Line(v.to_string())).unwrap();
            line(json!({"id": 1, "do": "enter"}));
            line(json!({"id": 2, "do": "ground"}));
            // (read beside the game: each comes back when it is ready)
            for (id, dir) in [(3, Path::new("nowhere")), (4, &b[0])] {
                server
                    .read(&json!({"id": id, "dir": dir, "year": b[1]}))
                    .unwrap();
            }
            let mut read = Vec::new();
            while read.len() < 2 {
                match lines.recv().unwrap() {
                    In::Line(l) => send.send(In::Line(l)).unwrap(),
                    ground => read.push(ground),
                }
            }
            for ground in read {
                send.send(ground).unwrap();
            }
            line(json!({"id": 5, "do": "enter"}));
            send.send(In::End).unwrap();
            let mut out = Vec::new();
            server.serve(&lines, &mut out).unwrap();
            let failed: Vec<_> = (messages(&out).iter())
                .filter(|(v, _)| !v["re"].is_null())
                .map(|(v, _)| (v["re"].as_u64().unwrap(), v["error"].is_string()))
                .collect();
            for (id, bad) in [(1, true), (2, true), (3, true), (4, false), (5, false)] {
                assert!(failed.contains(&(id, bad)), "{failed:?}");
            }
            assert!(server.game.state().y0 == 80.0 && server.next.is_none());
        });
    }

    /// A number from 0 to `n`, not included, of a fixed row of them.
    fn draw(row: &mut u64, n: usize) -> usize {
        *row ^= *row << 13;
        *row ^= *row >> 7;
        *row ^= *row << 17;
        (*row % n.max(1) as u64) as usize
    }

    /// Damages one value somewhere in `v`, as a broken disk, another version or a player with a
    /// text editor could; where, for the report.
    fn damage(v: &mut Value, row: &mut u64) -> String {
        const NUMBERS: [f64; 12] = [
            -1.0, 0.0, 0.5, 1.0, 9.0, 77.5, 366.0, -1e-9, 1e9, -1e9, 1e300, -1e300,
        ];
        const TEXTS: [&str; 6] = [
            "",
            "x",
            "cave 1 1",
            "G8",
            "\u{1f343}\u{e9}\n",
            "0.1 0.2 0.3",
        ];
        let deeper = draw(row, 8) > 0;
        match v {
            Value::Object(o) if deeper && !o.is_empty() => {
                let k = o.keys().nth(draw(row, o.len())).unwrap().clone();
                format!(".{k}{}", damage(&mut o[&k], row))
            }
            Value::Array(a) if deeper && !a.is_empty() => {
                let i = draw(row, a.len());
                format!("[{i}]{}", damage(&mut a[i], row))
            }
            Value::Array(a) if !a.is_empty() && draw(row, 3) > 0 => {
                let i = draw(row, a.len());
                match draw(row, 3) {
                    0 => a.truncate(i),
                    1 => drop(a.remove(i)),
                    _ => a.push(a[i].clone()),
                }
                format!(" now {} long", a.len())
            }
            _ => {
                *v = match (draw(row, 10), &*v) {
                    (0, _) => Value::Null,
                    (1, _) => json!([]),
                    (2, _) => json!({}),
                    (3, _) => json!(TEXTS[draw(row, TEXTS.len())]),
                    (_, Value::String(_)) => json!(TEXTS[draw(row, TEXTS.len())]),
                    (_, Value::Bool(b)) => json!(!b),
                    (4, _) => json!(draw(row, 1 << 20)),
                    _ => json!(NUMBERS[draw(row, NUMBERS.len())]),
                };
                format!(" = {v}")
            }
        }
    }

    /// Damaged saved games and orders that make no sense are refused or lived with: the game goes
    /// on, tells what changed and can be kept again (own rule of the review, 31 Dec).
    #[test]
    fn nothing_it_is_sent_stops_the_game() {
        let times: usize = std::env::var("FUZZ").map_or(150, |n| n.parse().unwrap());
        crate::land::tests::on_the_test_map("fuzz", |land| {
            let (send, _lines) = channel();
            let mut server = Server::new(Path::new("."), land, send);
            let (x, y) = (server.start.x, server.start.y);
            let at = |dx: f64, dy: f64| [x + dx, y + dy];
            let note = json!({"kind": "note", "text": "water", "at": at(0.1, 0.1)});
            let orders = [
                json!({"do": "equip", "skill": 40, "rig": true, "lamp": true}),
                json!({"do": "learn", "skill": "Observation", "level": 60}),
                json!({"do": "boat", "on": true}),
                json!({"do": "voices", "often": "often"}),
                json!({"do": "write", "mark": note}),
                json!({"do": "area", "line": [at(0.0, 0.0), at(0.2, 0.0), at(0.2, 0.2)]}),
                json!({"do": "build", "cairn": "stone"}),
                json!({"do": "progress", "place": "cave 79.510 85.310", "to": "used"}),
                json!({"do": "aim", "x": x + 0.1, "y": y}),
                json!({"do": "look", "x": x + 0.1, "y": y}),
                json!({"do": "observe", "x": x + 0.3, "y": y}),
                json!({"do": "analyse"}),
                json!({"do": "add", "x": x + 0.2, "y": y + 0.1}),
                json!({"do": "add", "x": x + 0.4, "y": y + 0.1}),
                json!({"do": "speed", "speed": 100}),
                json!({"do": "go"}),
                json!({"do": "back"}),
                json!({"do": "set", "day": 340, "hour": 2, "weather": "clear"}),
                json!({"do": "again", "times": 2}),
                json!({"do": "rewrite", "mark_id": 0, "mark": note}),
                json!({"do": "rub", "ids": [0]}),
                json!({"do": "unwrite"}),
                json!({"do": "pause", "how": "slowed"}),
                json!({"do": "choose", "straight": true, "own_map": false}),
                json!({"do": "repair"}),
                json!({"do": "start"}),
                json!({"do": "world"}),
                json!({"do": "forget"}),
            ];
            let goes_on = |server: &mut Server, order: &Value| -> bool {
                let done = server.act(order).is_ok();
                for _ in 0..4 {
                    server.run(LONGEST, true);
                }
                server.tell(&mut std::io::sink()).unwrap();
                done
            };
            for o in &orders[..16] {
                goes_on(&mut server, o);
            }
            let kept = server.act(&json!({"do": "keep"})).unwrap();
            let mut row = 0x1F2E_3D4C_5B6A_7988_u64;
            let (mut taken, mut bad) = (0, Vec::new());
            for i in 0..times {
                let mut o = if i % 2 == 0 {
                    json!({"do": "load", "kept": kept})
                } else {
                    orders[draw(&mut row, orders.len())].clone()
                };
                let what = o["do"].clone();
                let on = if i % 2 == 0 { &mut o["kept"] } else { &mut o };
                let mut wound: Vec<_> = (0..1 + draw(&mut row, 3))
                    .map(|_| damage(on, &mut row))
                    .collect();
                wound.insert(0, what.to_string());
                let begun = Instant::now();
                let one = std::panic::AssertUnwindSafe(|| goes_on(&mut server, &o));
                match std::panic::catch_unwind(one) {
                    Ok(done) => taken += usize::from(done),
                    Err(_) => {
                        bad.push(format!("stopped by {}", wound.join(", ")));
                        goes_on(&mut server, &json!({"do": "load", "kept": kept}));
                    }
                }
                if begun.elapsed().as_secs() >= 5 {
                    bad.push(format!("{:?} for {}", begun.elapsed(), wound.join(", ")));
                }
            }
            assert!(
                bad.is_empty(),
                "{} of {times}:\n{}",
                bad.len(),
                bad.join("\n")
            );
            assert!(taken > times / 10, "only {taken} of {times} were taken");
            // and the game kept before all that still opens as it was
            server.act(&json!({"do": "load", "kept": kept})).unwrap();
            let again = server.act(&json!({"do": "keep"})).unwrap();
            assert_eq!(again["state"], kept["state"]);
        });
    }
}
