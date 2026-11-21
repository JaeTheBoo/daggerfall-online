//! The interaction mode wheel, ported from `src/ui/modeWheel.js`: held on its key, a flick of the mouse picks Talk,
//! Grab, Steal or Info, and the key's release (or a mouse button) chooses it. The choice is answered from
//! [`ModeWheel::release`] / [`ModeWheel::button`] for the app to apply (ChangeInteractionMode).

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::kit::{disc, fill, rgb, text, text_w};

/// The action that opens it (src/systems/inputActions.js).
pub const MODE_WHEEL_ACTION: &str = "ModeWheel";
/// The four spokes, clockwise from the top: mode and label.
pub const MODE_WHEEL_SPOKES: [(&str, &str); 4] =
    [("dialogue", "Talk"), ("grab", "Grab"), ("steal", "Steal"), ("info", "Info")];
/// How far (px of raw mouse movement) the flick must travel before a spoke is chosen.
pub const MODE_WHEEL_DEAD_ZONE: f64 = 18.0;
/// The most the pointer may wander.
pub const MODE_WHEEL_MAX_ARM: f64 = 60.0;

/// `spokeOf`: the spoke a flick of `(dx, dy)` points at (screen axes, +y down), or `None` inside the dead zone.
pub fn spoke_of(dx: f64, dy: f64, dead_zone: f64) -> Option<&'static str> {
    if dx.hypot(dy) < dead_zone || dx.hypot(dy).is_nan() {
        return None;
    }
    Some(if dy.abs() >= dx.abs() {
        if dy < 0.0 {
            "dialogue"
        } else {
            "steal"
        }
    } else if dx > 0.0 {
        "grab"
    } else {
        "info"
    })
}

/// The wheel.
#[derive(Debug, Clone, Default)]
pub struct ModeWheel {
    open: bool,
    code: Option<String>,
    x: f64,
    y: f64,
    spoke: Option<&'static str>,
    swallow_up: Vec<u8>,
}

impl ModeWheel {
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn spoke(&self) -> Option<&'static str> {
        self.spoke
    }

    /// `press`: the ModeWheel action's key went down (past the host's pause gate). A repeat is no new press.
    pub fn press(&mut self, code: &str, repeat: bool) -> bool {
        if self.open || repeat {
            return false;
        }
        *self = ModeWheel {
            open: true,
            code: Some(code.into()),
            swallow_up: std::mem::take(&mut self.swallow_up),
            ..ModeWheel::default()
        };
        true
    }

    fn close(&mut self, choose: bool) -> Option<&'static str> {
        if !self.open {
            return None;
        }
        let chosen = self.spoke;
        self.open = false;
        self.code = None;
        self.spoke = None;
        if choose {
            chosen
        } else {
            None
        }
    }

    /// `release`: the opening key's release chooses. Answers `Some(choice)` when the release was the wheel's (the
    /// choice `None` when the flick stayed in the dead zone).
    pub fn release(&mut self, code: &str) -> Option<Option<&'static str>> {
        if !self.open || self.code.as_deref().is_some_and(|c| c != code) {
            return None;
        }
        Some(self.close(true))
    }

    /// A mouse button while open confirms the choice, and its release is swallowed too.
    pub fn button(&mut self, button: u8) -> Option<Option<&'static str>> {
        if !self.open {
            return None;
        }
        self.swallow_up.push(button);
        Some(self.close(true))
    }

    /// A mouse button's release: whether the wheel swallows it.
    pub fn button_up(&mut self, button: u8) -> bool {
        match self.swallow_up.iter().position(|b| *b == button) {
            Some(i) => {
                self.swallow_up.remove(i);
                true
            }
            None => false,
        }
    }

    /// The window lost focus: closed with no choice.
    pub fn cancel(&mut self) {
        self.close(false);
    }

    /// `look`: the mouse's delta while open steers the wheel. Back inside the dead zone the choice is dropped.
    pub fn look(&mut self, dx: f64, dy: f64) -> bool {
        if !self.open {
            return false;
        }
        self.x += dx;
        self.y += dy;
        let r = self.x.hypot(self.y);
        if r > MODE_WHEEL_MAX_ARM {
            self.x *= MODE_WHEEL_MAX_ARM / r;
            self.y *= MODE_WHEEL_MAX_ARM / r;
        }
        self.spoke = spoke_of(self.x, self.y, MODE_WHEEL_DEAD_ZONE);
        true
    }

    /// Draws the 200 px wheel at the middle of `view`; `now` is the current mode (underlined; lit while no spoke is).
    pub fn draw(&self, out: &mut Quads, font: &Font, view: (f64, f64), now: &str) {
        if !self.open {
            return;
        }
        let (cx, cy) = ((view.0 / 2.0).round(), (view.1 / 2.0).round());
        disc(out, (cx, cy), 101.0, rgb(0x2b323b, 1.0));
        disc(out, (cx, cy), 100.0, rgb(0x0e1013, 0.72));
        disc(out, (cx, cy), 22.0, rgb(0x0e1013, 0.15));
        let at = |m: &str| match m {
            "dialogue" => (0.5, 0.16),
            "grab" => (0.84, 0.5),
            "steal" => (0.5, 0.84),
            _ => (0.16, 0.5),
        };
        for (mode, label) in MODE_WHEEL_SPOKES {
            let label = label.to_uppercase();
            let (fx, fy) = at(mode);
            let (px, py) = (cx - 100.0 + 200.0 * fx, cy - 100.0 + 200.0 * fy);
            let lit = self.spoke.unwrap_or(now) == mode;
            let w = text_w(font, &label, 15.0) + 16.0;
            let r = [px - w / 2.0, py - 12.0, w, 24.0];
            if lit {
                fill(out, r, rgb(0xc08a3e, 1.0));
            }
            let ink = if lit { rgb(0xe9e4d9, 1.0) } else { rgb(0x9a9486, 1.0) };
            text(out, font, &label, r[0] + 8.0, r[1] + 4.5, 15.0, ink);
            if mode == now {
                fill(out, [r[0] + 8.0, r[1] + 21.0, w - 16.0, 1.0], ink);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flick_picks_and_the_release_chooses() {
        assert_eq!(spoke_of(0.0, -20.0, 18.0), Some("dialogue"));
        assert_eq!(spoke_of(30.0, 10.0, 18.0), Some("grab"));
        assert_eq!(spoke_of(5.0, 5.0, 18.0), None);
        let mut w = ModeWheel::default();
        assert!(w.press("KeyQ", false));
        assert!(!w.press("KeyQ", true));
        w.look(-200.0, 0.0);
        w.look(100.0, 0.0);
        assert_eq!(w.spoke(), Some("grab"), "the arm is held to 60, so a flick back turns it at once");
        assert_eq!(w.release("KeyE"), None);
        assert_eq!(w.release("KeyQ"), Some(Some("grab")));
        assert!(!w.is_open());
    }
}
