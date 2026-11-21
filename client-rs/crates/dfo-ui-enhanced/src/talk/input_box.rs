//! The field's own window, ported from `src/ui/enhanced/enhancedInputBox.js` (layout from ENHANCED_CSS's `.inputbox`
//! and `.notice-hint`): DaggerfallInputMessageBox in the skin's face. Centred (or at the top), the text rows above,
//! the label and the live entry with its caret on a field line, and a caption that says what closes it.
//!
//! It takes no pointer (the keys are the host's, routed to the box), so it has no requests. Departure: the caret
//! does not blink here (the CSS's `steps(1)` blink is the app's clock to give; `caret_on` takes it).

use crate::kit::Rect;
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::common::ink_of;
use crate::tones::{c, tokens};

/// `INPUT_BOX_WATCHDOG_MS`.
pub const INPUT_BOX_WATCHDOG_MS: u32 = 400;

/// One frame of the box (`drawEnhancedInputBox`'s `frame`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InputBoxFrame {
    pub rows: Vec<String>,
    pub label: String,
    pub value: String,
    /// The caret, in characters; clamped to the value.
    pub cursor: Option<usize>,
    pub at_top: bool,
    pub hint: String,
    pub caret_on: bool,
}

/// The box answers nothing: it takes no pointer.
#[derive(Debug, Clone, PartialEq)]
pub enum InputBoxRequest {}

/// The value split at the clamped caret.
pub fn split_at_caret(f: &InputBoxFrame) -> (String, String) {
    let n = f.value.chars().count();
    let cur = f.cursor.unwrap_or(n).min(n);
    (f.value.chars().take(cur).collect(), f.value.chars().skip(cur).collect())
}

pub fn sheet(v: &View, f: &InputBoxFrame) -> Sheet<InputBoxRequest> {
    let mut s = Sheet::new();
    let lh = v.measure.line_h(Face::Body);
    let (before, after) = split_at_caret(f);
    let caret_w = (v.measure.width(Face::Body, "M") * 0.55).ceil().max(6.0);
    let field_text_w = v.measure.width(Face::Body, &format!("{}{before}{after}", f.label)) + caret_w;
    let rows_w = f.rows.iter().map(|r| v.measure.width(Face::Body, r)).fold(0.0, f64::max);
    let w = (field_text_w + 16.0).max(rows_w).max(0.0) + 42.0;
    let w = w.clamp(340f64.min(v.w * 0.88), 520f64.min(v.w * 0.88)).floor();
    let inner_w = w - 42.0;
    let rows: Vec<String> = f.rows.iter().flat_map(|r| v.measure.wrap(Face::Body, r, inner_w)).collect();
    let rows_h = if rows.is_empty() { 0.0 } else { rows.len() as f64 * lh + 8.0 };
    let hint_h = if f.hint.is_empty() { 0.0 } else { 16.0 + v.measure.line_h(Face::Small) };
    let h = 14.0 + rows_h + lh + 8.0 + hint_h + 10.0;
    let x = ((v.w - w) / 2.0).floor();
    let y = if f.at_top { 8.0 } else { (v.h * 0.46 - h / 2.0).floor() };
    let r = Rect::new(x, y, w, h);
    s.fill(r, c("rgba(10,12,17,0.92)"));
    let edge = c("rgba(125,116,96,0.6)");
    s.fill(Rect::new(r.x, r.y, r.w, 2.0), edge);
    s.fill(Rect::new(r.x, r.bottom() - 2.0, r.w, 2.0), edge);
    s.fill(Rect::new(r.right() - 2.0, r.y, 2.0, r.h), edge);
    s.fill(Rect::new(r.x, r.y, 4.0, r.h), c(tokens::BRASS));
    let body = ink_of(v, "#d8cfae");
    let mut ty = r.y + 14.0;
    for row in &rows {
        s.text(r.x + 4.0 + (r.w - 4.0) / 2.0, ty, row.clone(), Face::Body, body, Align::Centre);
        ty += lh;
    }
    if !rows.is_empty() {
        ty += 8.0;
    }
    let field = Rect::new(r.x + 18.0, ty, inner_w, lh + 8.0);
    s.fill(field, c("rgba(0,0,0,0.35)"));
    let fe = c("rgba(125,116,96,0.6)");
    for e in [
        Rect::new(field.x, field.y, field.w, 1.0),
        Rect::new(field.x, field.bottom() - 1.0, field.w, 1.0),
        Rect::new(field.x, field.y, 1.0, field.h),
        Rect::new(field.right() - 1.0, field.y, 1.0, field.h),
    ] {
        s.fill(e, fe);
    }
    let mut fx = field.x + 8.0;
    let fy = field.y + 4.0;
    s.text(fx, fy, f.label.clone(), Face::Body, ink_of(v, "#a89c7a"), Align::Left);
    fx += v.measure.width(Face::Body, &f.label);
    s.text(fx, fy, before.clone(), Face::Body, body, Align::Left);
    fx += v.measure.width(Face::Body, &before);
    if f.caret_on {
        s.fill(Rect::new(fx, fy + lh - 4.0, caret_w, 2.0), c(tokens::BRASS));
    }
    s.text(fx + caret_w, fy, after, Face::Body, body, Align::Left);
    if !f.hint.is_empty() {
        let hy = field.bottom() + 10.0;
        s.fill(Rect::new(r.x + 18.0, hy, inner_w, 1.0), c("rgba(125,116,96,0.35)"));
        s.text(r.right() - 20.0, hy + 6.0, f.hint.to_uppercase(), Face::Small, ink_of(v, "#9c937d"), Align::Right);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};

    #[test]
    fn caret_clamps_and_the_box_stays_inside() {
        let f = InputBoxFrame {
            rows: vec!["Name your horse:".into()],
            label: "> ".into(),
            value: "Shadowmere".into(),
            cursor: Some(99),
            hint: "Enter to accept".into(),
            ..Default::default()
        };
        assert_eq!(split_at_caret(&f), ("Shadowmere".into(), String::new()));
        assert_eq!(split_at_caret(&InputBoxFrame { cursor: Some(3), ..f.clone() }).1, "dowmere");
        for v in views() {
            let s = sheet(&v, &f);
            assert!(s.hits().is_empty());
            for i in &s.items {
                if let crate::sheet::Item::Fill { r, .. } = i {
                    assert!(r.x >= 0.0 && r.right() <= v.w && r.bottom() <= v.h);
                }
            }
            assert!(inside(&v, &s));
        }
    }
}
