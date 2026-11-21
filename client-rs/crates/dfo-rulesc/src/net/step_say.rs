//! What a pose says of its steps (`src/net/realm/stepLaw.js`'s page half and `src/net/stepSay.js`): a body placed by the game
//! itself (`jp`, a count), the journey's pace (`tv`), and the trail of poses a body can be stepped back along when a
//! room refuses a step. The host feeds it the live body and the time scale.

use serde_json::{Map, Value};

use crate::net::v::{int_in, num};

/// `STEP_PACE_MAX`: the fastest pace a pose says.
pub const STEP_PACE_MAX: f64 = 100.0;
/// `STEP_UNITS_PER_M`: a native room's units to a metre.
pub const STEP_UNITS_PER_M: f64 = 40.0;
/// `STEP_PLACED_MAX`: the most a placement count says.
pub const STEP_PLACED_MAX: f64 = 255.0;
/// `STEP_SAY_MS`: how long a page goes on saying a placement or a pace.
pub const STEP_SAY_MS: f64 = 65_000.0;
/// `STEP_TRAIL_MAX`: the most poses the trail keeps.
pub const STEP_TRAIL_MAX: usize = 512;

/// `stepSaidOf`: the pose's two words as the wire keeps them, each left out when out of bounds.
pub fn step_said_of(jp: Option<&Value>, tv: Option<&Value>) -> Value {
    let mut m = Map::new();
    if int_in(jp, 1.0, STEP_PLACED_MAX) {
        m.insert("jp".into(), jp.cloned().unwrap_or(Value::Null));
    }
    if int_in(tv, 2.0, STEP_PACE_MAX) {
        m.insert("tv".into(), tv.cloned().unwrap_or(Value::Null));
    }
    Value::Object(m)
}

/// A body the trail names: the host's id for it, and its position and origin when the pose was kept.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyAt {
    pub id: u64,
    pub pos: [f64; 3],
    pub origin: [f64; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Trailed {
    pose: [f64; 3],
    body: u64,
    at: [f64; 3],
}

/// The page's step words and trail (`src/net/stepSay.js`'s module state).
#[derive(Clone, Debug, PartialEq)]
pub struct StepSay {
    placed: f64,
    until: f64,
    pace: f64,
    pace_until: f64,
    trail: Vec<Trailed>,
}

impl Default for StepSay {
    fn default() -> Self {
        StepSay { placed: 0.0, until: 0.0, pace: 1.0, pace_until: 0.0, trail: Vec::new() }
    }
}

impl StepSay {
    /// `bodyPlaced`: the game put the body somewhere itself.
    pub fn body_placed(&mut self, now: f64) {
        self.placed = (self.placed % STEP_PLACED_MAX) + 1.0;
        self.until = now + STEP_SAY_MS;
    }

    /// `stepWords`: what the next pose says at `now`, the journey's `time_scale` read.
    pub fn step_words(&mut self, now: f64, time_scale: f64) -> Value {
        if now >= self.pace_until {
            self.pace = 1.0;
        }
        let pace = crate::js::min(STEP_PACE_MAX, time_scale.ceil());
        if pace > 1.0 && pace >= self.pace {
            self.pace = pace;
            self.pace_until = now + STEP_SAY_MS;
        }
        let mut m = Map::new();
        if self.placed > 0.0 && now < self.until {
            m.insert("jp".into(), num(self.placed));
        }
        if self.pace > 1.0 {
            m.insert("tv".into(), num(self.pace));
        }
        Value::Object(m)
    }

    /// `poseTrailed`: keep a pose sent, with where the live body stood relative to its origin.
    pub fn pose_trailed(&mut self, pose: [f64; 3], live: Option<BodyAt>) {
        let Some(b) = live else { return };
        if !pose.iter().all(|x| x.is_finite()) {
            return;
        }
        let at = [b.pos[0] - b.origin[0], b.pos[1] - b.origin[1], b.pos[2] - b.origin[2]];
        self.trail.push(Trailed { pose, body: b.id, at });
        if self.trail.len() > STEP_TRAIL_MAX {
            self.trail.drain(..self.trail.len() - STEP_TRAIL_MAX);
        }
    }

    /// `stepBack`: the nearest kept pose to `p` (the last of equals); where to spawn the live body (`id`, `origin`
    /// now) when it is that pose's body. Spawning empties the trail.
    pub fn step_back(&mut self, p: [f64; 3], live: Option<(u64, [f64; 3])>) -> Option<[f64; 3]> {
        if !p.iter().all(|x| x.is_finite()) {
            return None;
        }
        let mut best: Option<Trailed> = None;
        let mut near = f64::INFINITY;
        for e in &self.trail {
            let d = (e.pose[0] - p[0]).powi(2) + (e.pose[2] - p[2]).powi(2) + (e.pose[1] - p[1]).powi(2);
            if d <= near {
                near = d;
                best = Some(*e);
            }
        }
        let best = best?;
        let (id, o) = live?;
        if best.body != id {
            return None;
        }
        self.trail.clear();
        Some([best.at[0] + o[0], best.at[1] + o[1], best.at[2] + o[2]])
    }

    /// The trail's length (for the host's tests).
    pub fn trail_len(&self) -> usize {
        self.trail.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_back_along_the_trail_of_the_live_body() {
        let mut s = StepSay::default();
        let b = BodyAt { id: 7, pos: [10.0, 1.0, 5.0], origin: [2.0, 0.0, 0.0] };
        s.pose_trailed([1.0, 0.0, 1.0], Some(b));
        s.pose_trailed([f64::NAN, 0.0, 1.0], Some(b));
        s.pose_trailed([9.0, 0.0, 9.0], Some(BodyAt { pos: [20.0, 0.0, 0.0], ..b }));
        assert_eq!(s.trail_len(), 2);
        assert_eq!(s.step_back([1.0, 0.0, 1.5], Some((8, [0.0; 3]))), None);
        assert_eq!(s.step_back([1.0, 0.0, 1.5], Some((7, [3.0, 0.0, 0.0]))), Some([11.0, 1.0, 5.0]));
        assert_eq!(s.trail_len(), 0);
        for i in 0..600 {
            s.pose_trailed([f64::from(i), 0.0, 0.0], Some(b));
        }
        assert_eq!(s.trail_len(), STEP_TRAIL_MAX);
    }
}
