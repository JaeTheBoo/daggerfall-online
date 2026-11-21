//! The classic Load Game window (src/ui/loadClassicWindow.js `LoadClassicWindow`, DFU's DaggerfallLoadClassicGameWindow):
//! LOAD00I0.IMG, six save slots of a screenshot and a name, the picked one outlined, Load and Exit.

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img, draw_rect, native_metrics, DEFAULT_TEXT_COLOR};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

/// `LOAD_CLASSIC_IMG`: the window's picture.
pub const LOAD_CLASSIC_IMG: &str = "LOAD00I0.IMG";
/// `SAVE_IMAGE_RECTS`.
pub const SAVE_IMAGE_RECTS: [[f64; 4]; 6] = [
    [40.0, 4.0, 80.0, 50.0],
    [40.0, 69.0, 80.0, 50.0],
    [40.0, 134.0, 80.0, 50.0],
    [200.0, 4.0, 80.0, 50.0],
    [200.0, 69.0, 80.0, 50.0],
    [200.0, 134.0, 80.0, 50.0],
];
/// `SAVE_TEXT_RECTS`.
pub const SAVE_TEXT_RECTS: [[f64; 4]; 6] = [
    [1.0, 56.0, 158.0, 9.0],
    [1.0, 121.0, 158.0, 9.0],
    [1.0, 186.0, 158.0, 9.0],
    [162.0, 56.0, 158.0, 9.0],
    [162.0, 121.0, 158.0, 9.0],
    [162.0, 186.0, 158.0, 9.0],
];
/// `OUTLINE_RECTS`.
pub const OUTLINE_RECTS: [[f64; 4]; 6] = [
    [39.0, 3.0, 81.0, 51.0],
    [39.0, 68.0, 81.0, 51.0],
    [39.0, 133.0, 81.0, 51.0],
    [199.0, 3.0, 81.0, 51.0],
    [199.0, 68.0, 81.0, 51.0],
    [199.0, 133.0, 81.0, 51.0],
];
pub const LOAD_BUTTON_RECT: [f64; 4] = [126.0, 5.0, 68.0, 11.0];
pub const EXIT_BUTTON_RECT: [f64; 4] = [133.0, 150.0, 56.0, 19.0];

fn in_rect([x, y, w, h]: [f64; 4], vx: f64, vy: f64) -> bool {
    vx >= x && vy >= y && vx < x + w && vy < y + h
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadAct {
    Select(usize),
    Load(usize),
    Exit,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LoadClassic {
    /// Six slots' names; None for an absent save.
    pub slots: Vec<Option<String>>,
    pub selected: Option<usize>,
}

impl LoadClassic {
    pub fn new(slots: Vec<Option<String>>) -> LoadClassic {
        let selected = slots.iter().position(Option::is_some);
        LoadClassic { slots, selected }
    }

    /// `click(vx, vy, isDouble)`: a slot selects (a double press loads), Load loads the selected, Exit exits.
    pub fn click(&mut self, vx: f64, vy: f64, double: bool) -> Option<LoadAct> {
        for i in 0..self.slots.len().min(6) {
            if self.slots[i].is_some() && (in_rect(SAVE_IMAGE_RECTS[i], vx, vy) || in_rect(SAVE_TEXT_RECTS[i], vx, vy))
            {
                self.selected = Some(i);
                return Some(if double { LoadAct::Load(i) } else { LoadAct::Select(i) });
            }
        }
        if let Some(i) = self.selected.filter(|_| in_rect(LOAD_BUTTON_RECT, vx, vy)) {
            return Some(LoadAct::Load(i));
        }
        in_rect(EXIT_BUTTON_RECT, vx, vy).then_some(LoadAct::Exit)
    }

    /// LOAD00I0 under the slots (a dark plate without ARENA2).
    // shortcut: the saves' screenshots (ART_PAL over each SAVEn's IMAGE.RAW) are not drawn: no classic save is read
    // by this client; upgrade when a classic save folder is picked.
    pub fn draw(&self, q: &mut Quads, font: &Font, bg: Option<Art>, w: f64, h: f64) {
        let m = native_metrics(w, h);
        match bg {
            Some(a) => draw_img(q, a, m, 0.0, 0.0),
            None => draw_rect(q, m, 0.0, 0.0, 320.0, 200.0, [0.1, 0.08, 0.06, 1.0]),
        }
        for (i, s) in self.slots.iter().enumerate().take(6) {
            if let Some(name) = s {
                let [tx, ty, tw, _] = SAVE_TEXT_RECTS[i];
                shadow_text(q, font, name, m, tx, ty + 1.0, Label { center_in: Some(tw), ..Label::default() });
            }
        }
        if let Some(i) = self.selected {
            let [x, y, w, h] = OUTLINE_RECTS[i];
            let c = DEFAULT_TEXT_COLOR;
            draw_rect(q, m, x, y, w, 1.0, c);
            draw_rect(q, m, x, y + h - 1.0, w, 1.0, c);
            draw_rect(q, m, x, y, 1.0, h, c);
            draw_rect(q, m, x + w - 1.0, y, 1.0, h, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_selects_a_double_loads_and_exit_exits() {
        let mut l = LoadClassic::new(vec![None, Some("A".into())]);
        assert_eq!(l.selected, Some(1));
        assert_eq!(l.click(50.0, 70.0, false), Some(LoadAct::Select(1)));
        assert_eq!(l.click(50.0, 10.0, false), None, "an absent slot has no buttons");
        assert_eq!(l.click(50.0, 70.0, true), Some(LoadAct::Load(1)));
        assert_eq!(l.click(130.0, 8.0, false), Some(LoadAct::Load(1)));
        assert_eq!(l.click(140.0, 160.0, false), Some(LoadAct::Exit));
    }
}
