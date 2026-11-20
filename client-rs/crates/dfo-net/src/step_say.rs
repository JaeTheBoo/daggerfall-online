//! src/net/stepSay.js: what a page says of how its body moved, beside each pose it sends (src/net/realm/stepLaw.js): a count
//! of the times the game itself put the body somewhere (`jp`), for a while after each, and the top pace an
//! accelerated journey ran at (`tv`), for a while after it ran. A pose that says neither keeps the bytes it had.
//!
//! Left out: `poseTrailed` and `stepBack` (the live body's trail and its put-back): they move the motor's body,
//! which is the game's.

use serde_json::{json, Map, Value};

/// src/net/realm/stepLaw.js `STEP_PACE_MAX`: the top journey pace said.
pub const STEP_PACE_MAX: f64 = 100.0;
/// src/net/realm/stepLaw.js `STEP_PLACED_MAX`: the placement count goes round past this.
pub const STEP_PLACED_MAX: u32 = 255;
/// src/net/realm/stepLaw.js `STEP_SAY_MS`: how long each word is said after it happened.
pub const STEP_SAY_MS: f64 = 65_000.0;

/// The placement count and until when it is said, the top pace held and until when, and the game's time scale now
/// (`timeScale()`, which the game sets: 1 when no journey runs).
#[derive(Debug, Clone, PartialEq)]
pub struct StepSay {
    placed: u32,
    until: f64,
    pace: f64,
    pace_until: f64,
    pub time_scale: f64,
}

impl Default for StepSay {
    fn default() -> Self {
        Self { placed: 0, until: 0.0, pace: 1.0, pace_until: 0.0, time_scale: 1.0 }
    }
}

impl StepSay {
    /// `bodyPlaced(now)`: the game put the body somewhere (the motor's `onBodyPlaced`): counted, round past its top
    /// and never to nothing.
    pub fn body_placed(&mut self, now: f64) {
        self.placed = self.placed % STEP_PLACED_MAX + 1;
        self.until = now + STEP_SAY_MS;
    }

    /// `stepWords(now)`: the pose's step words now, `jp` then `tv`, each only while it is said.
    pub fn words(&mut self, now: f64) -> Map<String, Value> {
        if now >= self.pace_until {
            self.pace = 1.0;
        }
        // timeScale() is always finite (setTimeScale reads anything else as 1)
        let scale = if self.time_scale.is_finite() { self.time_scale } else { 1.0 };
        let pace = STEP_PACE_MAX.min(scale.ceil());
        // the top pace stands for its while; a slower one takes its place only once that has run out
        if pace > 1.0 && pace >= self.pace {
            self.pace = pace;
            self.pace_until = now + STEP_SAY_MS;
        }
        let mut m = Map::new();
        if self.placed > 0 && now < self.until {
            m.insert("jp".into(), json!(self.placed));
        }
        if self.pace > 1.0 {
            m.insert("tv".into(), crate::js::num(self.pace));
        }
        m
    }
}
