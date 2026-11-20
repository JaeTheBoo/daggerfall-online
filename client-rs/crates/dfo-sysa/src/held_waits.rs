//! `src/systems/heldWaits.js`: the home's held waits as the page last heard them, in real seconds, counted down on this
//! machine's clock so the page picks a night the home will take. Nothing told is nothing to wait for.

use serde_json::Value;

/// The longest wait the home tells, in seconds: training's twelve held hours.
pub const WAIT_MAX_S: f64 = 3_600.0;
/// The waits by name.
pub const WAITS: [&str; 3] = ["night", "raise", "train"];

/// The waits told and when (the monotonic clock's ms).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeldWaits {
    pub night: f64,
    pub raise: f64,
    pub train: f64,
    pub at: f64,
}

impl HeldWaits {
    /// `tellHeldWaits(w, now)`: a wait left out is open, and anything that is not a wait is none.
    pub fn tell(&mut self, w: &Value, now: f64) {
        let of = |k: &str| match w.as_object().and_then(|o| o.get(k)).and_then(Value::as_f64) {
            Some(v) if v.is_finite() && v > 0.0 => v.min(WAIT_MAX_S),
            _ => 0.0,
        };
        *self = HeldWaits { night: of("night"), raise: of("raise"), train: of("train"), at: now };
    }

    /// `heldWaitMs(which, now)`: the milliseconds left of a wait; 0 for a name that is none.
    pub fn ms(&self, which: &str, now: f64) -> f64 {
        let s = match which {
            "night" => self.night,
            "raise" => self.raise,
            "train" => self.train,
            _ => return 0.0,
        };
        crate::js::jsmath::max(0.0, s * 1000.0 - crate::js::jsmath::max(0.0, now - self.at))
    }

    /// `forgetHeldWaits()`: every wait open again.
    pub fn forget(&mut self) {
        *self = HeldWaits::default();
    }
}
