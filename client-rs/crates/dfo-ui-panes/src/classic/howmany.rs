//! `src/ui/howManyField.js`: the Plus inventory's and trade counter's "How many [ n ] of N" field, one constructor for
//! both counters. It is a DOM piece, not a classic one, so it draws on a dfo-ui-enhanced [`Sheet`] from the
//! `.qtyfield` CSS. The text is the caller's; [`type_into`] is the field's own edit.

use dfo_ui_enhanced::kit::{Ink, Rect};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet, View};
use dfo_ui_enhanced::tones::{c, tokens};

pub const LEAD: &str = "How many";
/// `SPLIT_INPUT_MAX`: the field's maxLength.
pub const SPLIT_INPUT_MAX: usize = 8;
/// `.qtyfield input`: 64px wide, at least 36px tall, 8px padding and a 1px border each side.
pub const FIELD_W: f64 = 64.0;
pub const FIELD_H: f64 = 36.0;
pub const FIELD_PAD: f64 = 9.0;
pub const FIELD_GROUND: &str = "#0b0e12";
/// `.qtyfield`'s flex gap.
pub const GAP: f64 = 6.0;

/// `HOW_MANY_ITEMS(max)`: the field's accessible name.
pub fn how_many_items(max: u32) -> String {
    format!("Pick how many items (max {max})?")
}

/// A typed character, refused past [`SPLIT_INPUT_MAX`] (the input takes any character, as a text input does).
pub fn type_into(text: &mut String, ch: char) -> bool {
    if text.chars().count() >= SPLIT_INPUT_MAX {
        return false;
    }
    text.push(ch);
    true
}

fn ink(css: &str) -> Ink {
    Ink { color: c(css), shadow: None, outline: false }
}

/// Draws the field with its row's left edge at `x` and top at `y`, and its hit as `req`; answers the row's box.
pub fn draw<R: Clone>(
    sheet: &mut Sheet<R>,
    v: &View,
    (x, y): (f64, f64),
    max: u32,
    text: &str,
    focus: bool,
    req: R,
) -> Rect {
    let mid = |face: Face| (y + (FIELD_H - v.measure.line_h(face)) / 2.0 + 2.0).floor();
    sheet.text(x, mid(Face::Small), LEAD, Face::Small, ink(tokens::DIM), Align::Left);
    let fx = x + v.measure.width(Face::Small, LEAD) + GAP;
    let field = Rect::new(fx, y, FIELD_W, FIELD_H);
    // `.qtyfield input`: its own ground and a 1px iron border (brass while focused), not the kit's Input well
    sheet.fill(field, c(FIELD_GROUND));
    let edge = c(if focus { tokens::BRASS } else { tokens::IRON });
    for r in [
        Rect::new(fx, y, FIELD_W, 1.0),
        Rect::new(fx, y + FIELD_H - 1.0, FIELD_W, 1.0),
        Rect::new(fx, y, 1.0, FIELD_H),
        Rect::new(fx + FIELD_W - 1.0, y, 1.0, FIELD_H),
    ] {
        sheet.fill(r, edge);
    }
    sheet.clip(field);
    sheet.text(fx + FIELD_PAD, mid(Face::Body), text, Face::Body, ink(tokens::BONE), Align::Left);
    sheet.unclip();
    sheet.hit(field, req);
    let of = format!("of {max}");
    let ox = field.right() + GAP;
    sheet.text(ox, mid(Face::Small), of.as_str(), Face::Small, ink(tokens::DIM), Align::Left);
    Rect::new(x, y, ox + v.measure.width(Face::Small, &of) - x, FIELD_H)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::MonoMeasure;
    use dfo_ui_enhanced::skin::{Dress, Skin};

    #[test]
    fn the_field_caps_its_text_and_hits_its_box() {
        let mut t = String::from("1234567");
        assert!(type_into(&mut t, '8'));
        assert!(!type_into(&mut t, '9'));
        assert_eq!(how_many_items(12), "Pick how many items (max 12)?");
        let m = MonoMeasure { glyph: 6.0 };
        let v = View::new(400.0, 200.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let mut s: Sheet<u8> = Sheet::new();
        let r = draw(&mut s, &v, (10.0, 20.0), 12, &t, false, 1);
        assert_eq!(s.hit_at(10.0 + 48.0 + 6.0 + 1.0, 21.0), Some(1));
        assert_eq!(r.w, 48.0 + 6.0 + 64.0 + 6.0 + 30.0);
    }
}
