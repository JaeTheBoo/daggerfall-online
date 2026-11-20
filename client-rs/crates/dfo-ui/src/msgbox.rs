//! DFU's DaggerfallMessageBox on the 320x200 screen, ported from `src/ui/messageBox.js`: the SPOP.RCI parchment in
//! 22-pixel slices, centred rows in the default shadowed label, and the BUTTONS.RCI strip under them.
//!
//! Departures: no scrolling panel (`maxTextHeight`), no picture (`image`), no fixed `rect` or width override, and no
//! tab-stopped `cells` rows; the boxes these screens raise use none of them. Without a fixed rect a box's sides are
//! whole slices, so the JS's scissor for a sheared frame never applies. The caller runs the grammar pass on its rows.
//! The enhanced skin's dialog and a UI pack's or a mod's button pictures are not ported: the classic RCI art draws.

use crate::hud::Art;
use crate::native::{Metrics, NATIVE_H, NATIVE_W};
use crate::text::{measure_text, shadow_text, Font, Label};
use crate::{Quad, Quads, FULL_UV, WHITE};

/// `MB_BUTTONS`: a button's id is its BUTTONS.RCI record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MbButton {
    Accept = 0,
    Reject = 1,
    Cancel = 2,
    Yes = 3,
    No = 4,
    Ok = 5,
}

pub const SLICE: f64 = 22.0;
pub const MARGIN: f64 = 10.0;
pub const MIN_BOX_WIDTH: f64 = 132.0;
pub const MIN_BOX_SIDE: f64 = 44.0;
pub const BUTTON_W: f64 = 32.0;
pub const BUTTON_H: f64 = 16.0;
pub const BUTTON_SPACING: f64 = 32.0;
pub const BUTTON_TEXT_DISTANCE: f64 = 4.0;
pub const SINGLE_BUTTON_NUDGE: f64 = 11.0;
pub const DEFAULT_HIGHLIGHT_COLOR: [f64; 4] = [219.0 / 255.0, 130.0 / 255.0, 40.0 / 255.0, 1.0];
/// `BOX_FIT_W`: the widest row `fit_box_rows` lets stand.
pub const BOX_FIT_W: f64 = 14.0 * SLICE - 2.0 * MARGIN;

/// One row of text: a plain string row is centred.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoxRow {
    pub text: String,
    pub center: bool,
    pub highlight: bool,
}

impl BoxRow {
    pub fn centred(text: impl Into<String>) -> BoxRow {
        BoxRow { text: text.into(), center: true, highlight: false }
    }
}

/// `layoutMessageBox`'s answer, in virtual pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct BoxLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub text_y: f64,
    pub text_w: f64,
    pub text_h: f64,
    pub row_h: f64,
    pub rows: Vec<BoxRow>,
    pub buttons: Vec<(MbButton, [f64; 4])>,
}

fn round_up_slice(v: f64) -> f64 {
    if v > MIN_BOX_SIDE {
        (v / SLICE).ceil() * SLICE
    } else {
        MIN_BOX_SIDE
    }
}

/// JS `Math.round`: halves go up.
pub(crate) fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// `fitBoxRows`: a row wider than `width` breaks at spaces into rows of its own kind.
pub fn fit_box_rows(font: &Font, rows: Vec<BoxRow>, width: f64) -> Vec<BoxRow> {
    let mut out = Vec::new();
    for r in rows {
        if measure_text(&font.fnt, &r.text) <= width {
            out.push(r);
            continue;
        }
        let mut line = String::new();
        for w in r.text.split(' ') {
            let probe = if line.is_empty() { w.to_string() } else { format!("{line} {w}") };
            if !line.is_empty() && measure_text(&font.fnt, &probe) > width {
                out.push(BoxRow { text: std::mem::replace(&mut line, w.to_string()), ..r.clone() });
            } else {
                line = probe;
            }
        }
        if !line.is_empty() {
            out.push(BoxRow { text: line, ..r });
        }
    }
    out
}

/// `layoutMessageBox(font, rows, buttons)`: the box sized to its widest row (at least 132) and centred on the screen.
pub fn layout_message_box(font: &Font, rows: Vec<BoxRow>, buttons: &[MbButton]) -> BoxLayout {
    let row_h = font.fnt.fixed_height as f64;
    let text_w = rows.iter().map(|r| measure_text(&font.fnt, &r.text)).fold(f64::NEG_INFINITY, f64::max).max(0.0);
    let text_w = if rows.is_empty() { 0.0 } else { text_w };
    let text_h = rows.len() as f64 * row_h;
    let n = buttons.len() as f64;
    let strip_w = if buttons.is_empty() { 0.0 } else { n * BUTTON_W + (n - 1.0) * BUTTON_SPACING };
    let strip_h = if buttons.is_empty() { 0.0 } else { BUTTON_H };
    let label_h = text_h + if strip_h > 0.0 { strip_h + BUTTON_TEXT_DISTANCE } else { 0.0 };
    let w = round_up_slice((strip_w.max(text_w) + MARGIN * 2.0).max(MIN_BOX_WIDTH));
    let h = round_up_slice(label_h + MARGIN * 2.0);
    let (x, y) = (js_round((NATIVE_W - w) / 2.0), js_round((NATIVE_H - h) / 2.0));
    let text_y = y + js_round((h - label_h) / 2.0);
    let mut strip_y = 0.0;
    if !buttons.is_empty() {
        strip_y = y + h - js_round((h - label_h) / 2.0) - strip_h - MARGIN;
        if buttons.len() == 1 {
            strip_y += SINGLE_BUTTON_NUDGE;
        }
        strip_y = strip_y.max(text_y + text_h + BUTTON_TEXT_DISTANCE);
    }
    let strip_x = x + js_round((w - strip_w) / 2.0);
    let buttons = buttons
        .iter()
        .enumerate()
        .map(|(i, &b)| (b, [strip_x + i as f64 * (BUTTON_W + BUTTON_SPACING), strip_y, BUTTON_W, BUTTON_H]))
        .collect();
    BoxLayout { x, y, w, h, text_y, text_w, text_h, row_h, rows, buttons }
}

/// SPOP.RCI's nine slices (TL, T, TR, L, fill, R, BL, B, BR) and BUTTONS.RCI by record.
pub struct MsgBoxArt {
    pub slices: Vec<Art>,
    pub buttons: Vec<Art>,
}

/// `drawMessageBox`: the parchment, the rows (highlighted rows in `highlight`), then the buttons.
pub fn draw_message_box(
    out: &mut Quads,
    art: &MsgBoxArt,
    m: Metrics,
    font: &Font,
    b: &BoxLayout,
    text_color: Option<[f64; 4]>,
    highlight: [f64; 4],
) {
    // a short SPOP.RCI (a broken or replaced file) draws no box, as the JS draws none without its art
    if art.slices.len() < 9 {
        return;
    }
    let at = |out: &mut Quads, i: usize, x: f64, y: f64| {
        let tex = Some(art.slices[i].tex);
        out.push(Quad {
            tex,
            x: m.ox + x * m.s,
            y: m.oy + y * m.s,
            w: SLICE * m.s,
            h: SLICE * m.s,
            uv: FULL_UV,
            color: WHITE,
        });
    };
    let cols = ((b.w - SLICE * 2.0) / SLICE).ceil() as i32;
    let rows = ((b.h - SLICE * 2.0) / SLICE).ceil() as i32;
    for r in 0..rows {
        for c in 0..cols {
            at(out, 4, b.x + SLICE + c as f64 * SLICE, b.y + SLICE + r as f64 * SLICE);
        }
    }
    for c in 0..cols {
        at(out, 1, b.x + SLICE + c as f64 * SLICE, b.y);
        at(out, 7, b.x + SLICE + c as f64 * SLICE, b.y + b.h - SLICE);
    }
    for r in 0..rows {
        at(out, 3, b.x, b.y + SLICE + r as f64 * SLICE);
        at(out, 5, b.x + b.w - SLICE, b.y + SLICE + r as f64 * SLICE);
    }
    at(out, 0, b.x, b.y);
    at(out, 2, b.x + b.w - SLICE, b.y);
    at(out, 6, b.x, b.y + b.h - SLICE);
    at(out, 8, b.x + b.w - SLICE, b.y + b.h - SLICE);
    let label_x = b.x + js_round((b.w - b.text_w) / 2.0);
    for (i, r) in b.rows.iter().enumerate() {
        let rx = if r.center { b.x + js_round((b.w - measure_text(&font.fnt, &r.text)) / 2.0) } else { label_x };
        let color = if r.highlight { Some(highlight) } else { text_color };
        let label = Label { color: color.unwrap_or(Label::default().color), ..Label::default() };
        shadow_text(out, font, &r.text, m, rx, b.text_y + i as f64 * b.row_h, label);
    }
    for (button, [x, y, w, h]) in &b.buttons {
        if let Some(a) = art.buttons.get(*button as usize) {
            out.push(Quad {
                tex: Some(a.tex),
                x: m.ox + x * m.s,
                y: m.oy + y * m.s,
                w: w * m.s,
                h: h * m.s,
                uv: FULL_UV,
                color: WHITE,
            });
        }
    }
}

/// `messageBoxHit`: the button under virtual `(vx, vy)`. The caller plays ButtonClick on a hit.
pub fn message_box_hit(b: &BoxLayout, vx: f64, vy: f64) -> Option<MbButton> {
    b.buttons.iter().find(|(_, [x, y, w, h])| vx >= *x && vy >= *y && vx < x + w && vy < y + h).map(|(id, _)| *id)
}
