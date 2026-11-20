//! Small drawing helpers the play group's screens share and the kit does not have: a CSS border of four colours, a
//! HUD word's ink (the sheet's `text-shadow: 2px 2px 0` pair, outlined under Plus), a word cut to a width with an
//! ellipsis, and a word in capitals (`text-transform: uppercase`).

use crate::kit::{Ink, Rect};
use crate::sheet::{Face, Item, Sheet, View};
use crate::skin::Skin;
use crate::tones::{c, Rgba};

/// A `w`-pixel border inside `r`, one colour a side (top, right, bottom, left), as CSS draws `border-color`.
pub fn border<R: Clone>(s: &mut Sheet<R>, r: Rect, w: f64, sides: [Rgba; 4]) {
    s.fill(Rect::new(r.x, r.y, r.w, w), sides[0]);
    s.fill(Rect::new(r.right() - w, r.y + w, w, (r.h - 2.0 * w).max(0.0)), sides[1]);
    s.fill(Rect::new(r.x, r.bottom() - w, r.w, w), sides[2]);
    s.fill(Rect::new(r.x, r.y + w, w, (r.h - 2.0 * w).max(0.0)), sides[3]);
}

/// A border of one colour.
pub fn frame<R: Clone>(s: &mut Sheet<R>, r: Rect, w: f64, color: Rgba) {
    border(s, r, w, [color; 4]);
}

/// A ground and a one-colour border over it: the HUD's `background` + `border: 2px solid` pair.
pub fn plate<R: Clone>(s: &mut Sheet<R>, r: Rect, ground: &str, edge: &str, w: f64) {
    s.fill(r, c(ground));
    frame(s, r, w, c(edge));
}

/// The HUD's word in `color`: a hard drop under plain Enhanced, the kit's outline under Plus.
pub fn ink(v: &View, color: &str) -> Ink {
    ink_rgba(v, c(color))
}

pub fn ink_rgba(v: &View, color: Rgba) -> Ink {
    let plus = v.dress.skin == Skin::EnhancedPlus;
    Ink { color, shadow: Some(c("rgba(0,0,0,0.85)")), outline: plus }
}

/// DFU's yellow with its gold shadow (`rgb(243,239,44)` over `rgb(93,77,12)`), the popup's and the lit word's.
pub fn gold(v: &View) -> Ink {
    Ink { shadow: Some(c("rgb(93,77,12)")), ..ink(v, "rgb(243,239,44)") }
}

/// `text` cut to `max_w` with an ellipsis (`text-overflow: ellipsis`).
pub fn fit(v: &View, face: Face, text: &str, max_w: f64) -> String {
    if v.measure.width(face, text) <= max_w {
        return text.to_string();
    }
    let mut out: String = text.to_string();
    while !out.is_empty() {
        out.pop();
        let cut = format!("{}...", out.trim_end());
        if v.measure.width(face, &cut) <= max_w {
            return cut;
        }
    }
    String::new()
}

/// `text-transform: uppercase`.
pub fn upper(text: &str) -> String {
    text.to_uppercase()
}

/// The width of a word in a face.
pub fn width(v: &View, face: Face, text: &str) -> f64 {
    v.measure.width(face, text)
}

/// A sheet laid out at the origin, moved to where it stands (a block measured before it is placed).
pub fn shift<R: Clone>(s: Sheet<R>, dx: f64, dy: f64) -> Sheet<R> {
    let items = s
        .items
        .into_iter()
        .map(|i| match i {
            Item::Box { r, role, look } => Item::Box { r: r.shift(dx, dy), role, look },
            Item::Fill { r, color } => Item::Fill { r: r.shift(dx, dy), color },
            Item::Meter { r, frac, color } => Item::Meter { r: r.shift(dx, dy), frac, color },
            Item::Text { x, y, text, face, ink, align } => Item::Text { x: x + dx, y: y + dy, text, face, ink, align },
            Item::Image { r, tex, uv, tint } => Item::Image { r: r.shift(dx, dy), tex, uv, tint },
            Item::Backdrop { r } => Item::Backdrop { r: r.shift(dx, dy) },
            Item::Hit { r, req } => Item::Hit { r: r.shift(dx, dy), req },
            Item::Clip { r } => Item::Clip { r: r.map(|r| r.shift(dx, dy)) },
        })
        .collect();
    Sheet { items }
}

/// Whether a box stands wholly inside another (tests).
pub fn inside(outer: Rect, r: Rect) -> bool {
    r.x >= outer.x - 0.5
        && r.y >= outer.y - 0.5
        && r.right() <= outer.right() + 0.5
        && r.bottom() <= outer.bottom() + 0.5
}

#[cfg(test)]
pub mod testing {
    //! A view and checks the play group's unit tests share.
    use crate::kit::Rect;
    use crate::sheet::{Item, MonoMeasure, Sheet, View};
    use crate::skin::{Dress, Skin};

    pub const MONO: MonoMeasure = MonoMeasure { glyph: 6.0 };

    pub fn view(w: f64, h: f64, skin: Skin) -> View<'static> {
        View::new(w, h, Dress::new(skin, None), &MONO)
    }

    /// Every box, fill and hit of the sheet stands inside the screen.
    pub fn assert_inside<R: Clone + std::fmt::Debug>(v: &View, s: &Sheet<R>) {
        let screen = Rect::new(0.0, 0.0, v.w, v.h);
        for item in &s.items {
            let r = match item {
                Item::Box { r, .. } | Item::Fill { r, .. } | Item::Meter { r, .. } | Item::Hit { r, .. } => *r,
                _ => continue,
            };
            if r.w <= 0.0 || r.h <= 0.0 {
                continue;
            }
            assert!(super::inside(screen, r), "{item:?} outside {}x{}", v.w, v.h);
        }
    }
}
