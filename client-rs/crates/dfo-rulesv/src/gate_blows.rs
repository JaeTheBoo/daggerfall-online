//! The blows of his host on my feet (`src/scenes/gate/gateHost.js`, the frame's blow lines): each body's blow cued at
//! its word (its wind-up, when the word comes in time), heard landing (when its landing is news), and judged against
//! my feet once, at the first frame at or past its landing while I stand (co-op's law). The verdict itself is dfo-events
//! `gate::strike::host_verdict`; the blow a hit lands (`hostBlowUnder`), the cues' sounds and the places they play at
//! are the host's.
//!
//! CLIENT-DECIDES: src/scenes/gate/gateHost.js:253 (`hostVerdict` judged on my machine: a hit lands its blow on me).

use dfo_events::gate::brain::host_blow;
use dfo_events::gate::strike::{host_verdict, HostAtk};

/// `HOST_LATE_MS`: a word heard later than this is not sounded.
pub const HOST_LATE_MS: f64 = 2000.0;

/// `standing`: my feet known, a player with health, the court not fallen and no Wrath gathering.
pub fn standing(feet: bool, health: Option<f64>, fell: bool, wrath: bool) -> bool {
    feet && health.is_some_and(|h| h > 0.0) && !fell && !wrath
}

/// What one body's blow did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlowStep {
    /// Its wind-up is cued (at the blow's place).
    pub windup: bool,
    /// Its landing is heard (at the blow's place).
    pub land: bool,
    /// It landed on me.
    pub hit: bool,
}

/// One body's marks: the blow it last cued, heard landing and judged, by its landing time.
#[derive(Clone, Copy, Debug)]
pub struct BlowMarks {
    wound: f64,
    landed: f64,
    judged: f64,
}

impl Default for BlowMarks {
    fn default() -> Self {
        BlowMarks { wound: f64::NAN, landed: f64::NAN, judged: f64::NAN }
    }
}

impl BlowMarks {
    /// One frame of body kind `k`'s blow `atk` at the relay's clock `t`; `me` my feet off the court's centre (x, z) while I
    /// stand, None otherwise.
    pub fn step(&mut self, atk: Option<&HostAtk>, k: f64, t: f64, me: Option<(f64, f64)>) -> BlowStep {
        let mut out = BlowStep::default();
        let Some(a) = atk else { return out };
        let at = a.at;
        // `!==`: NaN differs from every landing, itself too
        if self.wound != at {
            self.wound = at;
            // a kind that strikes nobody says no blow; the JS would throw reading its wind-up
            let windup = host_blow(k).map_or(f64::NAN, |b| b.windup);
            out.windup = t < at && at - t <= windup + HOST_LATE_MS;
        }
        if self.landed != at && t >= at {
            self.landed = at;
            out.land = t - at <= HOST_LATE_MS;
        }
        if let Some((px, pz)) = me {
            if self.judged != at {
                let v = host_verdict(Some(a), k, px, pz, t);
                if v != "wait" {
                    self.judged = at;
                    out.hit = v == "hit";
                }
            }
        }
        out
    }
}
