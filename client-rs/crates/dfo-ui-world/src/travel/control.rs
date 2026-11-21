//! The travel control strip, ported from `src/ui/travel/travelControlUI.js` (Travel Options' TravelControlUI): the
//! strip across the top of the screen while an accelerated journey runs, with the destination, the rate in force and
//! the Map, Camp and Exit buttons. The rate is the journey's (the caller hands it in); the strip only shows it.

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img, Metrics, NATIVE_W};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

use super::TEXT;
use crate::kit::in_rect;

/// The strip's rects, relative to its own left edge (the strip is centred on the 320 screen).
pub const PANEL: [f64; 4] = [0.0, 0.0, 320.0, 27.0];
pub const DEST: [f64; 4] = [5.0, 14.0, 152.0, 7.0];
pub const TIME_ACCEL: [f64; 2] = [163.0, 4.0];
pub const MAP: [f64; 4] = [183.0, 3.0, 45.0, 21.0];
pub const CAMP: [f64; 4] = [230.0, 3.0, 45.0, 21.0];
pub const EXIT: [f64; 4] = [279.0, 3.0, 38.0, 21.0];
/// Where a message stands, and for how long.
pub const MESSAGE_POS: [f64; 2] = [0.0, 32.0];
pub const MESSAGE_SECONDS: f64 = 3.0;
/// The spinner's value rect `[x, y, w, h]` inside the rate's box.
pub const UD_SPINNER_VALUE: [f64; 4] = [0.0, 7.0, 15.0, 6.0];

/// What a press asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlRequest {
    /// Open the travel map over the journey (M, or the Map button).
    OpenMap,
    /// Stop to camp: the journey pauses (C, Escape, or the Camp button).
    Close,
    /// Leave the journey (the TravelExit key, or the Exit button).
    Cancel,
    /// A press the strip swallowed and nothing more.
    Swallowed,
}

/// `stripTakesClick`: the strip answers a left click only when it shows over a running, unlocked journey and the
/// enhanced DOM bar is not standing in for it.
pub fn strip_takes_click(showing: bool, paused: bool, locked: bool, button: u8, enhanced_dom: bool) -> bool {
    showing && !paused && !locked && button == 0 && !enhanced_dom
}

/// `TravelControlUI`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TravelControl {
    pub showing: bool,
    pub rate: f64,
    pub on_road: bool,
    pub destination: String,
    pub message: String,
    pub message_timer: f64,
}

fn x0() -> f64 {
    ((NATIVE_W - PANEL[2]) / 2.0).trunc()
}

impl TravelControl {
    pub fn show(&mut self) {
        self.showing = true;
    }

    fn pop(&mut self) {
        self.showing = false;
        self.message.clear();
        self.message_timer = 0.0;
    }

    pub fn set_rate(&mut self, rate: f64, on_road: bool) {
        self.rate = rate;
        self.on_road = on_road;
    }

    pub fn show_message(&mut self, message: &str) {
        self.message = message.into();
        self.message_timer = MESSAGE_SECONDS;
    }

    pub fn tick(&mut self, dt: f64) {
        if self.message_timer > 0.0 {
            self.message_timer -= dt;
            if self.message_timer <= 0.0 {
                self.message.clear();
                self.message_timer = 0.0;
            }
        }
    }

    /// A key; `exit_key` is whether it is bound to TravelExit.
    pub fn key(&mut self, code: &str, exit_key: bool) -> Option<ControlRequest> {
        if !self.showing {
            return None;
        }
        let r = if exit_key {
            ControlRequest::Cancel
        } else {
            match code {
                "KeyM" => return Some(ControlRequest::OpenMap),
                "KeyC" | "Escape" => ControlRequest::Close,
                _ => return None,
            }
        };
        self.pop();
        Some(r)
    }

    /// `tooltipAt`.
    pub fn tooltip_at(&self, vx: f64, vy: f64) -> Option<&'static str> {
        if !self.showing {
            return None;
        }
        let px = vx - x0();
        if in_rect(MAP, px, vy) {
            Some(TEXT.tip_map)
        } else if in_rect(CAMP, px, vy) {
            Some(TEXT.tip_camp)
        } else {
            None
        }
    }

    /// A left click at virtual `(vx, vy)`; `None` when it missed the strip.
    pub fn click(&mut self, vx: f64, vy: f64) -> Option<ControlRequest> {
        if !self.showing {
            return None;
        }
        let px = vx - x0();
        if !in_rect(PANEL, px, vy) {
            return None;
        }
        if in_rect(MAP, px, vy) {
            return Some(ControlRequest::OpenMap);
        }
        let r = if in_rect(CAMP, px, vy) {
            ControlRequest::Close
        } else if in_rect(EXIT, px, vy) {
            ControlRequest::Cancel
        } else {
            return Some(ControlRequest::Swallowed);
        };
        self.pop();
        Some(r)
    }

    /// The strip (TOcontrolUI.png, the caller's upload; none leaves the words alone), the words and the message.
    pub fn draw(&self, out: &mut Quads, m: Metrics, font: &Font, strip: Option<Art>) {
        if !self.showing {
            return;
        }
        let x0 = x0();
        if let Some(a) = strip {
            draw_img(out, Art { w: PANEL[2], h: PANEL[3], ..a }, m, x0, 0.0);
        }
        let centred = |w| Label { center_in: Some(w), ..Label::default() };
        if !self.destination.is_empty() {
            shadow_text(out, font, &self.destination, m, x0 + DEST[0], DEST[1], centred(DEST[2]));
        }
        let [vx, vy, vw, _] = UD_SPINNER_VALUE;
        let rate = format!("{}", self.rate);
        shadow_text(out, font, &rate, m, x0 + TIME_ACCEL[0] + vx, TIME_ACCEL[1] + vy, centred(vw));
        if !self.message.is_empty() {
            shadow_text(out, font, &self.message, m, MESSAGE_POS[0], MESSAGE_POS[1], centred(NATIVE_W));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_answer_and_close_the_strip() {
        let mut c = TravelControl { showing: true, ..Default::default() };
        assert_eq!(c.click(190.0, 10.0), Some(ControlRequest::OpenMap));
        assert!(c.showing);
        assert_eq!(c.click(100.0, 10.0), Some(ControlRequest::Swallowed));
        assert_eq!(c.tooltip_at(240.0, 10.0), Some("Stop to Camp"));
        assert_eq!(c.click(290.0, 10.0), Some(ControlRequest::Cancel));
        assert!(!c.showing);
        assert_eq!(c.click(290.0, 10.0), None);
    }
}
