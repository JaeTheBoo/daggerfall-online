//! The travel pace steppers, ported from `src/ui/travel/travelPaceControls.js`: Speed and Near enemies, each a
//! number on the ladder 5..100 with a slower and a faster button. The ladder and its caps are the journey's rule
//! (`src/systems/travel/travelPace.js`): the caller says what each dial reads and whether it may rise.
//!
//! Departure: the JS draws a DOM box at the screen's top right; this draws the same rows as a small panel on the
//! 320x200 screen at [`BOX`].

use dfo_ui::native::{draw_rect, Metrics};
use dfo_ui::page::{BAR_BG, DIM_COLOR, PANEL_BG, TITLE_COLOR};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

use crate::kit::in_rect;

/// The two dials, in the JS's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dial {
    Speed,
    Foe,
}

pub const DIALS: [Dial; 2] = [Dial::Speed, Dial::Foe];
/// The ladder's lowest rung (`PACE_STEPS[0]`): the slower button stops there.
pub const PACE_MIN: i64 = 5;
/// The top off a road (`OPEN_PACE_MAX`) and on one (`ROAD_PACE_MAX`).
pub const OPEN_PACE_MAX: i64 = 60;
pub const ROAD_PACE_MAX: i64 = 100;

pub const TITLE: &str = "Travel speed";
pub const SLOWER: &str = "Slower";
pub const FASTER: &str = "Faster";

impl Dial {
    pub fn word(self) -> &'static str {
        match self {
            Dial::Speed => "Speed",
            Dial::Foe => "Near enemies",
        }
    }

    /// The row's tip (`TRAVEL_PACE_TEXT.tip`).
    pub fn tip(self) -> String {
        match self {
            Dial::Speed => {
                format!("How fast a journey runs (×{ROAD_PACE_MAX} on roads only, ×{OPEN_PACE_MAX} off them)")
            }
            Dial::Foe => format!("The slowest the clock runs while enemies are near (×{ROAD_PACE_MAX} on a road only)"),
        }
    }
}

/// "×100 only on a road": the faster button's tip when the open ground's cap stops it.
pub fn road_only() -> String {
    format!("×{ROAD_PACE_MAX} only on a road")
}

/// What the steppers read.
pub trait PaceState {
    fn pace_now(&self, d: Dial) -> i64;
    fn can_rise(&self, d: Dial) -> bool;
    fn on_road(&self) -> bool;
}

/// A press: step `dial` one rung (`dir` -1 or +1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaceRequest {
    pub dial: Dial,
    pub dir: i32,
}

/// The panel's virtual rect.
pub const BOX: [f64; 4] = [204.0, 20.0, 112.0, 36.0];
const ROW_H: f64 = 11.0;
const STEP_W: f64 = 10.0;
const NUM_W: f64 = 22.0;

fn row_y(i: usize) -> f64 {
    BOX[1] + 12.0 + i as f64 * ROW_H
}

fn down_rect(i: usize) -> [f64; 4] {
    [BOX[0] + BOX[2] - 2.0 * STEP_W - NUM_W - 3.0, row_y(i), STEP_W, ROW_H - 2.0]
}

fn up_rect(i: usize) -> [f64; 4] {
    [BOX[0] + BOX[2] - STEP_W - 3.0, row_y(i), STEP_W, ROW_H - 2.0]
}

/// The steppers' hit test; a disabled button answers nothing.
pub fn pace_hit(vx: f64, vy: f64, s: &dyn PaceState) -> Option<PaceRequest> {
    for (i, &dial) in DIALS.iter().enumerate() {
        if in_rect(down_rect(i), vx, vy) && s.pace_now(dial) > PACE_MIN {
            return Some(PaceRequest { dial, dir: -1 });
        }
        if in_rect(up_rect(i), vx, vy) && s.can_rise(dial) {
            return Some(PaceRequest { dial, dir: 1 });
        }
    }
    None
}

/// The tip under the pointer, as the JS titles its rows and buttons.
pub fn pace_tip(vx: f64, vy: f64, s: &dyn PaceState) -> Option<String> {
    for (i, &dial) in DIALS.iter().enumerate() {
        let low = dial.word().to_lowercase();
        if in_rect(down_rect(i), vx, vy) {
            return Some(format!("{SLOWER} - {low}"));
        }
        if in_rect(up_rect(i), vx, vy) {
            let stopped = !s.can_rise(dial) && !s.on_road() && s.pace_now(dial) >= OPEN_PACE_MAX;
            return Some(if stopped { road_only() } else { format!("{FASTER} - {low}") });
        }
        if in_rect([BOX[0], row_y(i), BOX[2], ROW_H], vx, vy) {
            return Some(dial.tip());
        }
    }
    None
}

pub fn draw_pace(out: &mut Quads, m: Metrics, font: &Font, s: &dyn PaceState) {
    let [x, y, w, h] = BOX;
    draw_rect(out, m, x, y, w, h, PANEL_BG);
    let dim = Label { color: DIM_COLOR, ..Label::default() };
    shadow_text(out, font, TITLE, m, x + 3.0, y + 2.0, dim);
    for (i, &dial) in DIALS.iter().enumerate() {
        let ry = row_y(i);
        shadow_text(out, font, dial.word(), m, x + 3.0, ry + 1.0, Label::default());
        let v = s.pace_now(dial);
        for (r, label, on) in [(down_rect(i), "-", v > PACE_MIN), (up_rect(i), "+", s.can_rise(dial))] {
            draw_rect(out, m, r[0], r[1], r[2], r[3], BAR_BG);
            let l = Label { center_in: Some(r[2]), color: if on { Label::default().color } else { DIM_COLOR }, ..dim };
            shadow_text(out, font, label, m, r[0], r[1] + 1.0, l);
        }
        let num = Label { center_in: Some(NUM_W), color: TITLE_COLOR, ..Label::default() };
        shadow_text(out, font, &format!("x{v}"), m, down_rect(i)[0] + STEP_W, ry + 1.0, num);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Open;
    impl PaceState for Open {
        fn pace_now(&self, d: Dial) -> i64 {
            if d == Dial::Speed {
                60
            } else {
                5
            }
        }
        fn can_rise(&self, d: Dial) -> bool {
            d == Dial::Foe
        }
        fn on_road(&self) -> bool {
            false
        }
    }

    #[test]
    fn a_capped_dial_says_why_and_a_floored_one_does_not_step_down() {
        let up0 = up_rect(0);
        assert_eq!(pace_hit(up0[0] + 1.0, up0[1] + 1.0, &Open), None);
        assert_eq!(pace_tip(up0[0] + 1.0, up0[1] + 1.0, &Open).unwrap(), "×100 only on a road");
        let down1 = down_rect(1);
        assert_eq!(pace_hit(down1[0] + 1.0, down1[1] + 1.0, &Open), None);
        let up1 = up_rect(1);
        assert_eq!(pace_hit(up1[0] + 1.0, up1[1] + 1.0, &Open), Some(PaceRequest { dial: Dial::Foe, dir: 1 }));
    }
}
