//! Step times for profiling the world build. `WORLD_TIME=1` prints how long each step took,
//! on the error stream; otherwise nothing is measured or printed.

use std::time::Instant;

/// A stopwatch that prints the time since its last reading, labelled, when `WORLD_TIME=1`.
pub struct Steps {
    on: bool,
    what: &'static str,
    t: Instant,
}

impl Steps {
    /// A stopwatch for one part of the build (`what` prefixes its lines).
    pub fn new(what: &'static str) -> Steps {
        Steps {
            on: std::env::var("WORLD_TIME").is_ok_and(|v| v == "1"),
            what,
            t: Instant::now(),
        }
    }

    /// Prints the time since the last reading under `step`, and starts again.
    pub fn tick(&mut self, step: &str) {
        if self.on {
            eprintln!(
                "  {} / {step}: {:.1} s",
                self.what,
                self.t.elapsed().as_secs_f64()
            );
            self.t = Instant::now();
        }
    }
}
