//! The on-screen controls' held actions, ported from `src/ui/touch/touchHeld.js` (the set the touch buttons hold and
//! the input router reads), and the Elite Breach's flick from `src/ui/touch/touch.js`. The rest of src/ui/touch/touch.js binds DOM
//! touch events to the canvas: a native touch layer is the app's to build.

use std::collections::BTreeSet;

/// The actions a touch button holds down.
#[derive(Debug, Clone, Default)]
pub struct TouchHeld(BTreeSet<String>);

impl TouchHeld {
    pub fn set(&mut self, action: &str, down: bool) {
        if down {
            self.0.insert(action.into());
        } else {
            self.0.remove(action);
        }
    }
    pub fn held(&self, action: &str) -> bool {
        self.0.contains(action)
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// A flick up at least this far (px) inside this long (ms) throws in the Elite Breach.
pub const EG_FLICK_PX: f64 = 40.0;
pub const EG_FLICK_MS: f64 = 150.0;

/// `egTouchFlick`: a finger from `(y0, t0)` to `(y, t)` is a flick up.
pub fn eg_touch_flick(y0: f64, t0: f64, y: f64, t: f64) -> bool {
    y0 - y >= EG_FLICK_PX && t - t0 <= EG_FLICK_MS
}

/// `egFullThrow`: the stick's direction at full length (zero for none).
pub fn eg_full_throw(x: f64, y: f64) -> (f64, f64) {
    let m = x.hypot(y);
    if m > 1e-9 {
        (x / m, y / m)
    } else {
        (0.0, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_actions_and_flicks() {
        let mut h = TouchHeld::default();
        h.set("Jump", true);
        assert!(h.held("Jump"));
        h.set("Jump", false);
        assert!(!h.held("Jump"));
        assert!(eg_touch_flick(300.0, 0.0, 250.0, 100.0));
        assert!(!eg_touch_flick(300.0, 0.0, 250.0, 200.0));
        assert_eq!(eg_full_throw(3.0, 4.0), (0.6, 0.8));
    }
}
