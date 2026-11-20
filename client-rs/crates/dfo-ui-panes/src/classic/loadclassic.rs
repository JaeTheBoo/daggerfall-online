//! `src/ui/loadClassicWindow.js`: the classic load screen (DFU's DaggerfallLoadClassicGameWindow) over LOAD00I0.IMG.
//! Six save slots, each a picture and a name; a press selects, a double press or LOAD loads. Reading the saves and
//! loading one are the caller's.

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img, draw_rect, native_metrics, point_to_native, DEFAULT_TEXT_COLOR};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

pub const LOAD_CLASSIC_IMG: &str = "LOAD00I0.IMG";
pub const SAVE_IMAGE_RECTS: [[f64; 4]; 6] = [
    [40.0, 4.0, 80.0, 50.0],
    [40.0, 69.0, 80.0, 50.0],
    [40.0, 134.0, 80.0, 50.0],
    [200.0, 4.0, 80.0, 50.0],
    [200.0, 69.0, 80.0, 50.0],
    [200.0, 134.0, 80.0, 50.0],
];
pub const SAVE_TEXT_RECTS: [[f64; 4]; 6] = [
    [1.0, 56.0, 158.0, 9.0],
    [1.0, 121.0, 158.0, 9.0],
    [1.0, 186.0, 158.0, 9.0],
    [162.0, 56.0, 158.0, 9.0],
    [162.0, 121.0, 158.0, 9.0],
    [162.0, 186.0, 158.0, 9.0],
];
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

/// One mounted save: its picture (the save's 80x50 image) and name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SaveSlot {
    pub picture: Option<Art>,
    pub name: String,
}

/// What a press asks. `Select` and `Load` play ButtonClick (a double press plays it twice: once for each handler).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadIntent {
    Select(usize),
    Load(usize),
    Exit,
}

pub struct LoadClassicWindow {
    pub bg: Option<Art>,
    pub slots: Vec<Option<SaveSlot>>,
    /// The highlighted slot: the first mounted one at open.
    pub selected: Option<usize>,
}

fn in_rect([x, y, w, h]: [f64; 4], vx: f64, vy: f64) -> bool {
    vx >= x && vy >= y && vx < x + w && vy < y + h
}

impl LoadClassicWindow {
    pub fn new(bg: Option<Art>, slots: Vec<Option<SaveSlot>>) -> Self {
        let selected = slots.iter().position(Option::is_some);
        LoadClassicWindow { bg, slots, selected }
    }

    /// A press at window pixel `(px, py)`; `double` is the second press of a double click.
    pub fn click(&mut self, width: f64, height: f64, px: f64, py: f64, double: bool) -> Option<LoadIntent> {
        let (vx, vy) = point_to_native(native_metrics(width, height), px, py)?;
        for (i, slot) in self.slots.iter().enumerate().take(6) {
            if slot.is_some() && (in_rect(SAVE_IMAGE_RECTS[i], vx, vy) || in_rect(SAVE_TEXT_RECTS[i], vx, vy)) {
                self.selected = Some(i);
                return Some(if double { LoadIntent::Load(i) } else { LoadIntent::Select(i) });
            }
        }
        if let Some(i) = self.selected.filter(|_| in_rect(LOAD_BUTTON_RECT, vx, vy)) {
            return Some(LoadIntent::Load(i));
        }
        in_rect(EXIT_BUTTON_RECT, vx, vy).then_some(LoadIntent::Exit)
    }

    pub fn draw(&self, out: &mut Quads, width: f64, height: f64, font: Option<&Font>) {
        let m = native_metrics(width, height);
        if let Some(bg) = self.bg {
            draw_img(out, bg, m, 0.0, 0.0);
        }
        for (i, slot) in self.slots.iter().enumerate().take(6) {
            let Some(slot) = slot else { continue };
            if let Some(p) = slot.picture {
                let [x, y, w, h] = SAVE_IMAGE_RECTS[i];
                dfo_ui::native::draw_img_crop(out, p, m, [0.0, 0.0, p.w, p.h], [x, y, w, h]);
            }
            if let Some(f) = font.filter(|_| !slot.name.is_empty()) {
                let [tx, ty, tw, _] = SAVE_TEXT_RECTS[i];
                shadow_text(out, f, &slot.name, m, tx, ty + 1.0, Label { center_in: Some(tw), ..Label::default() });
            }
        }
        if let Some(i) = self.selected {
            let [x, y, w, h] = OUTLINE_RECTS[i];
            for [rx, ry, rw, rh] in [[x, y, w, 1.0], [x, y + h - 1.0, w, 1.0], [x, y, 1.0, h], [x + w - 1.0, y, 1.0, h]]
            {
                draw_rect(out, m, rx, ry, rw, rh, DEFAULT_TEXT_COLOR);
            }
        }
    }
}
