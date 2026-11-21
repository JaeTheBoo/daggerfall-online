//! The frame's parts at their own rates (src/systems/frameRates.js): a part that need not run every frame asks its
//! [`Rate`] whether it is due. A rate is in real time: a part runs as often at 60 frames a second as at 144, never
//! more than once a frame, and its average holds when frames come unevenly.

/// The JS's rate for the HUD's status tiles (src/systems/frameRates.js RATE_HZ.hudStatus): the HUD's values are read this often.
pub const HUD_STATUS_HZ: f64 = 10.0;
/// How often the mobiles' billboards are rebuilt. Not a JS rate: the JS draws its foes every frame, but dfo-render
/// can only replace its whole scene, so a rebuild re-uploads every mesh.
pub const MOBILES_HZ: f64 = 20.0;
/// How often a dungeon's nearest lights are picked again. Not a JS rate (src/scenes/dungeon.js picks them every frame).
pub const LIGHTS_HZ: f64 = 5.0;

/// A frame may come this long before a part is owed and still run it (ms): a frame's own jitter is not a missed turn.
pub const RATE_SLACK_MS: f64 = 1.0;

/// createRate: `hz` turns a second.
pub struct Rate {
    period: f64,
    owed: f64,
}

impl Rate {
    pub fn new(hz: f64) -> Rate {
        Rate { period: 1000.0 / hz, owed: f64::NEG_INFINITY }
    }

    /// Is the part due at `now` (ms)? Also when `fresh` says its last answer no longer stands.
    pub fn due(&mut self, now: f64, fresh: bool) -> bool {
        if !fresh && now < self.owed - RATE_SLACK_MS {
            return false;
        }
        // counted from when it was owed, so the average holds; from now where it fell a whole turn behind
        self.owed = if fresh || now - self.owed >= self.period { now + self.period } else { self.owed + self.period };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(hz: f64, fps: f64, ms: f64) -> usize {
        let mut r = Rate::new(hz);
        let step = 1000.0 / fps;
        (0..(ms / step) as usize).filter(|&i| r.due(i as f64 * step, false)).count()
    }

    #[test]
    fn runs_as_often_at_60_as_at_144_frames() {
        for fps in [60.0, 144.0, 240.0] {
            let n = count(10.0, fps, 10_000.0);
            assert!((100..=101).contains(&n), "{fps} fps ran {n} in 10 s");
        }
        // Slower frames than the rate: once a frame, never more.
        assert_eq!(count(30.0, 20.0, 1000.0), 20);
    }

    #[test]
    fn the_first_ask_and_a_fresh_ask_are_due() {
        let mut r = Rate::new(5.0);
        assert!(r.due(0.0, false));
        assert!(!r.due(10.0, false));
        assert!(r.due(20.0, true));
        // A fresh answer restarts the count from it.
        assert!(!r.due(200.0, false));
        assert!(r.due(219.5, false), "within the slack of when it was owed");
    }
}
