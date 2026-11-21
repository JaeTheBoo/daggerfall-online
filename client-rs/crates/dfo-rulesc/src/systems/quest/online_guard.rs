//! src/systems/quest/onlineGuard.js: a quest's watch kept online, in the quest's clock (the character's own).
//!
//! Full paths of the JS this module ports: `src/systems/quest/onlineGuard.js`.

/// A watch's place and window, in seconds of the quest's clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuardWindow {
    /// The script's own Place symbol, without its underscores.
    pub place: &'static str,
    pub delay_seconds: f64,
    pub length_seconds: f64,
}

/// `ONLINE_GUARD_WINDOWS`: the quests that keep one, by name.
pub const ONLINE_GUARD_WINDOWS: [(&str, GuardWindow); 1] =
    [("N0B10Y03", GuardWindow { place: "magesguild", delay_seconds: 600.0, length_seconds: 3600.0 })];

/// The watching action's own state (saved with it): `guardAnchor` (the arrival) and `guardAway`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GuardState {
    pub anchor: Option<f64>,
    pub away: bool,
}

/// `guardWindowStep(s, here, now, win)`: whether the window stands, the state moved. `here` whether the player stands
/// in the place, `now` the quest's clock in seconds.
pub fn guard_window_step(s: &mut GuardState, here: bool, now: f64, win: &GuardWindow) -> bool {
    let anchor = match s.anchor {
        Some(a) => a,
        None => {
            if !here {
                return false;
            }
            s.anchor = Some(now);
            s.away = false;
            now
        }
    };
    let t = now - anchor;
    if t < 0.0 {
        s.anchor = here.then_some(now);
        s.away = false;
        return false;
    }
    if t > win.delay_seconds + win.length_seconds {
        if !here {
            s.away = true;
            return false;
        }
        if !s.away {
            return false;
        }
        s.anchor = Some(now);
        s.away = false;
        return false;
    }
    t >= win.delay_seconds
}
