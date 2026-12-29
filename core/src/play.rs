//! The game as a server of one: `worldgen testmap play` keeps a game running and talks with the
//! window. Each line that comes in is an intent as JSON, `{"id": 3, "do": "add", "x": …}`; each
//! line that goes out is the answer to one (`{"re": 3, "ok": …}` or `{"re": 3, "error": "…"}`) or
//! what has changed (`{"up": {…}, "maps": [["best", 250000], …]}`), the bytes of its maps right
//! behind it. The time runs here: the window only draws.

use crate::game::{Game, Kept, Said};
use crate::land::Land;
use crate::testmap::State;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

/// The walk goes on this often.
const TICK: Duration = Duration::from_millis(30);
/// A computer that stops for longer does not make the explorer jump ahead.
const LONGEST: f64 = 0.2;
/// While the hour runs, what shows is looked at again this often.
const LOOK: Duration = Duration::from_millis(140);
/// Fastest walk in the sandbox, times the game's pace.
const FASTEST: f64 = 100.0;

/// The game and how fast it runs.
struct Server<'a> {
    land: &'a Land<'a>,
    game: Game<'a>,
    speed: f64,
}

impl Server<'_> {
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
                g.wear(Default::default());
                g.set(self.land.start.clone())?;
            }
            // a situation: a state, a skill and gear, nothing before it
            "open" => {
                let st: State = serde_json::from_value(v["state"].clone())
                    .map_err(|e| format!("state: {e}"))?;
                self.land.check(&st)?;
                g.clear()?;
                g.equip(num("skill")?, yes("rig"), yes("lamp"));
                g.set(st)?;
            }
            "equip" => g.equip(num("skill")?, yes("rig"), yes("lamp")),
            "choose" => g.choose(yes("straight"), yes("own_map")),
            "speed" => self.speed = num("speed")?.clamp(0.0, FASTEST),
            "again" => g.again(num("times")? as usize)?,
            "forget" => g.forget(),
            "hash" => return Ok(json!(self.land.hash(g.state())?)),
            "keep" => return serde_json::to_value(g.keep()?).map_err(|e| e.to_string()),
            "load" => {
                let k: Kept =
                    serde_json::from_value(v["kept"].clone()).map_err(|e| format!("game: {e}"))?;
                return Ok(json!(g.open(k)?));
            }
            o => return Err(format!("unknown intent {o:?}")),
        }
        Ok(Value::Null)
    }

    /// Goes on with the game by so many real seconds; what goes wrong ends the walk and is said.
    fn run(&mut self, seconds: f64, all: bool) {
        let hours = seconds.min(LONGEST) / 3600.0 * self.land.walk.get("game_speed") * self.speed;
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

    fn serve(&mut self, lines: &Receiver<String>, out: &mut impl Write) -> Result<(), String> {
        let (mut last, mut looked) = (Instant::now(), Instant::now());
        self.run(0.0, true);
        self.tell(out)?;
        // (an answer goes out once what it changed has)
        let mut answers = Vec::new();
        loop {
            let wait = if self.game.walking() {
                TICK.saturating_sub(last.elapsed())
            } else if self.game.waits() {
                LOOK.saturating_sub(looked.elapsed())
            } else {
                Duration::from_secs(3600)
            };
            let mut line = match lines.recv_timeout(wait) {
                Ok(l) => Some(l),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            };
            let walked = self.game.walking();
            while let Some(l) = line {
                let v: Value = serde_json::from_str(&l).map_err(|e| format!("{e}: {l}"))?;
                let re = match self.act(&v) {
                    Ok(ok) => json!({"re": v["id"], "ok": ok}),
                    Err(e) => json!({"re": v["id"], "error": e}),
                };
                answers.push(re);
                line = lines.try_recv().ok();
            }
            // (a walk that has just begun begins now)
            let passed = if walked {
                last.elapsed()
            } else {
                Duration::ZERO
            };
            if passed < TICK && walked && self.game.walking() {
                continue;
            }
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
        }
    }
}

/// Runs a game on a square until its window closes. `year_dir`: where `testmap::year` wrote its
/// files.
pub fn play(root: &Path, dir: &Path, year_dir: &Path) -> Result<(), String> {
    let land = Land::load(root, dir, year_dir)?;
    let (send, lines) = channel();
    std::thread::spawn(move || {
        for l in std::io::stdin().lock().lines() {
            let Ok(l) = l else { break };
            if send.send(l).is_err() {
                break;
            }
        }
    });
    let mut server = Server {
        game: Game::new(&land, true),
        land: &land,
        speed: 1.0,
    };
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    server.serve(&lines, &mut out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each intent is answered in its turn, after what it changed; what cannot be done says why
    /// and changes nothing.
    #[test]
    fn intents_and_answers() {
        crate::land::tests::on_the_test_map("play", |land| {
            let mut server = Server {
                game: Game::new(land, true),
                land,
                speed: 1.0,
            };
            let (send, lines) = channel();
            for l in [
                json!({"id": 1, "do": "add", "x": 77.33, "y": 84.6}),
                json!({"id": 2, "do": "fly"}),
                json!({"id": 3, "do": "set", "hour": 31}),
                json!({"id": 4, "do": "set", "day": 40}),
                json!({"id": 5, "do": "keep"}),
            ] {
                send.send(l.to_string()).unwrap();
            }
            drop(send);
            let mut out = Vec::new();
            server.serve(&lines, &mut out).unwrap();
            let (mut left, mut re, mut ways, mut maps) = (&out[..], Vec::new(), 0, 0);
            while let Some(end) = left.iter().position(|&b| b == b'\n') {
                let v: Value = serde_json::from_slice(&left[..end]).unwrap();
                left = &left[end + 1..];
                for m in v["maps"].as_array().into_iter().flatten() {
                    left = &left[m[1].as_u64().unwrap() as usize..];
                    maps += 1;
                }
                if v["re"].is_null() {
                    assert!(re.is_empty(), "told after the answers");
                    ways += usize::from(v["up"]["way"].is_object());
                } else {
                    re.push(v);
                }
            }
            assert!(left.is_empty() && ways == 1 && maps >= 5);
            let ids: Vec<_> = re.iter().map(|v| v["re"].as_u64().unwrap()).collect();
            assert_eq!(ids, [1, 2, 3, 4, 5]);
            let failed: Vec<_> = re.iter().map(|v| v["error"].is_string()).collect();
            assert_eq!(failed, [false, true, true, false, false]);
            assert_eq!(re[4]["ok"]["state"]["day"], 40.0);
            assert_eq!(re[4]["ok"]["state"]["hour"], land.start.hour);
        });
    }
}
