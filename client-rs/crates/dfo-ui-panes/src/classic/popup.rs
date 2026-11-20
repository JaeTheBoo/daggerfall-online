//! What the two controls popups (`src/ui/mouseControlsWindow.js` and `src/ui/joystickControlsWindow.js`) share: the
//! panel and its numbers, and how a key row, a checkbox and a slider draw. Every rect is panel-relative, as in the JS.

use dfo_ui::native::{draw_backdrop, draw_rect, Metrics, BLACK};
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::Quads;

use super::slider::{Slider, SLIDER_HEIGHT, SLIDER_INDICATOR_OFFSET, TINT, TROUGH_COLOR};

pub const MOUSE_PANEL: [f64; 4] = [1.0, 15.0, 318.0, 170.0];
pub const PANEL_COLOR: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
pub const KEYBIND_BG: [f64; 4] = [0.2, 0.2, 0.2, 1.0];
pub const CONTINUE_BG: [f64; 4] = [0.5, 0.0, 0.0, 1.0];
pub const CONTINUE_RECT: [f64; 4] = [238.0, 160.0, 80.0, 10.0];
pub const TITLE_Y: f64 = 4.0;
pub const ROW_H: f64 = 15.0;
pub const ROW_LABEL_W: f64 = 40.0;
/// The key button inside a row: `[x, y, w, h]` from the row's corner.
pub const ROW_BUTTON: [f64; 4] = [42.0, 2.5, 43.0, 10.0];
pub const SLIDER_W: f64 = 70.0;
pub const TROUGH_Y: f64 = 6.0;
pub const CHECK_SIZE: f64 = 7.0;
pub const CHECK_TEXT_OFFSET: [f64; 2] = [2.0, 1.0];
pub const TEXT_COLOR: [f64; 4] = [0.9, 0.9, 0.75, 1.0];
pub const WHITE: [f64; 4] = [1.0, 1.0, 1.0, 1.0];

/// The JS draws through a y-flipped GL target, so an edge on a half pixel (the key buttons sit at y + 2.5) covers
/// the row below it; this nudge (window pixels, above the rasteriser's 1/256 snap) breaks the tie the same way.
const HALF_PIXEL_TIE: f64 = 1.0 / 64.0;

/// JS `Math.round`: halves go up.
pub fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

pub fn in_rect(r: [f64; 4], x: f64, y: f64) -> bool {
    x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]
}

/// `toNative`: panel-relative to virtual.
pub fn to_native(r: [f64; 4]) -> [f64; 4] {
    [MOUSE_PANEL[0] + r[0], MOUSE_PANEL[1] + r[1], r[2], r[3]]
}

pub fn row_button_rect(x: f64, y: f64) -> [f64; 4] {
    [x + ROW_BUTTON[0], y + ROW_BUTTON[1], ROW_BUTTON[2], ROW_BUTTON[3]]
}

pub fn trough_rect(x: f64, y: f64) -> [f64; 4] {
    [x, y + TROUGH_Y, SLIDER_W, SLIDER_HEIGHT]
}

/// Checkbox.cs's own size: the art, the gap and the label are all one hit rect. With no width measured yet it is
/// the art alone, as DFU's first frame is.
pub fn check_rect(x: f64, y: f64, label_w: Option<f64>, glyph_h: f64) -> [f64; 4] {
    match label_w {
        Some(w) => [x, y, CHECK_SIZE + CHECK_TEXT_OFFSET[0] + w, CHECK_SIZE.max(glyph_h)],
        None => [x, y, CHECK_SIZE, CHECK_SIZE],
    }
}

/// A thumb drag in progress: which slider, the pointer's x and the index when it began.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drag {
    pub id: usize,
    pub from_x: f64,
    pub from_index: usize,
}

/// A press on a slider trough (virtual rect `rect`): a drag when it lands on the thumb, else a page.
pub fn slider_press(s: &mut Slider, id: usize, rect: [f64; 4], vx: f64) -> Option<Drag> {
    let local = vx - rect[0];
    match s.thumb([0.0, 0.0, SLIDER_W, SLIDER_HEIGHT]) {
        Some([tx, _, tw, _]) if local >= tx && local <= tx + tw => Some(Drag { id, from_x: vx, from_index: s.index }),
        _ => {
            s.click(SLIDER_W, local);
            None
        }
    }
}

/// Draws panel-relative text through the metrics.
pub struct Pen<'a> {
    pub m: Metrics,
    pub font: &'a Font,
}

impl Pen<'_> {
    pub fn w(&self, text: &str) -> f64 {
        measure_text(&self.font.fnt, text)
    }

    pub fn glyph_h(&self) -> f64 {
        self.font.fnt.fixed_height as f64
    }

    pub fn put(&self, out: &mut Quads, text: &str, x: f64, y: f64, color: [f64; 4]) {
        let m = self.m;
        let (sx, sy) = (m.ox + (MOUSE_PANEL[0] + x) * m.s, m.oy + (MOUSE_PANEL[1] + y) * m.s + HALF_PIXEL_TIE);
        draw_text(out, self.font, text, sx, sy, m.s, color);
    }

    pub fn fill(&self, out: &mut Quads, r: [f64; 4], color: [f64; 4]) {
        let [x, y, w, h] = to_native(r);
        draw_rect(out, self.m, x, y + HALF_PIXEL_TIE / self.m.s, w, h, color);
    }

    /// A one-pixel outline.
    pub fn outline(&self, out: &mut Quads, [x, y, w, h]: [f64; 4], color: [f64; 4]) {
        for r in [[x, y, w, 1.0], [x, y + h - 1.0, w, 1.0], [x, y, 1.0, h], [x + w - 1.0, y, 1.0, h]] {
            self.fill(out, r, color);
        }
    }

    /// The backdrop, the black panel with its white outline, the title and CONTINUE.
    pub fn frame(&self, out: &mut Quads, width: f64, height: f64, title: &str) {
        draw_backdrop(out, width, height, BLACK);
        let [_, _, pw, ph] = MOUSE_PANEL;
        self.fill(out, [0.0, 0.0, pw, ph], PANEL_COLOR);
        self.outline(out, [0.0, 0.0, pw, ph], WHITE);
        self.put(out, title, js_round((pw - self.w(title)) / 2.0), TITLE_Y, TEXT_COLOR);
        let [cx, cy, cw, ch] = CONTINUE_RECT;
        self.fill(out, CONTINUE_RECT, CONTINUE_BG);
        let cont = "CONTINUE";
        let ty = cy + js_round((ch - self.glyph_h()) / 2.0);
        self.put(out, cont, cx + js_round((cw - self.w(cont)) / 2.0), ty, TEXT_COLOR);
    }

    /// A key row: its name right-aligned to the label column, then the key's face centred on the button.
    pub fn row(&self, out: &mut Quads, x: f64, y: f64, name: &str, key: &str, color: [f64; 4]) {
        let gh = self.glyph_h();
        self.put(out, name, x + ROW_LABEL_W - self.w(name), y + js_round((ROW_H - gh) / 2.0), TEXT_COLOR);
        let [bx, by, bw, bh] = row_button_rect(x, y);
        self.fill(out, [bx, by, bw, bh], KEYBIND_BG);
        self.put(out, key, bx + js_round((bw - self.w(key)) / 2.0), by + js_round((bh - gh) / 2.0), color);
    }

    /// A checkbox: the 7x7 outline, the inner square when on, the label after the gap.
    pub fn check(&self, out: &mut Quads, x: f64, y: f64, label: &str, on: bool) {
        self.outline(out, [x, y, CHECK_SIZE, CHECK_SIZE], TEXT_COLOR);
        if on {
            self.fill(out, [x + 2.0, y + 2.0, CHECK_SIZE - 4.0, CHECK_SIZE - 4.0], TEXT_COLOR);
        }
        self.put(out, label, x + CHECK_SIZE + CHECK_TEXT_OFFSET[0], y + CHECK_TEXT_OFFSET[1], TEXT_COLOR);
    }

    /// A slider: its label centred over the trough, the trough, the thumb and the indicator.
    pub fn slider(&self, out: &mut Quads, x: f64, y: f64, label: &str, s: &Slider) {
        self.put(out, label, x + js_round((SLIDER_W - self.w(label)) / 2.0), y, TEXT_COLOR);
        let r = trough_rect(x, y);
        self.fill(out, r, TROUGH_COLOR);
        if let Some(t) = s.thumb(r) {
            self.fill(out, t, TINT);
        }
        self.put(out, &s.indicator(), r[0] + r[2] + SLIDER_INDICATOR_OFFSET, r[1], WHITE);
    }
}
