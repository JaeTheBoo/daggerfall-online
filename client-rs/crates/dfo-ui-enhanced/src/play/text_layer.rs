//! The text layer (`src/ui/enhanced/enhancedTextLayer.js`): a classic window's bitmap lines set again over its canvas
//! in the skin's own face, each at the place, size, colour and shadow the classic draw gave it.
//!
//! Departures, each named:
//! - The JS sets the pixel face at nine tenths of the bitmap cell; here the cell picks the nearer FNT face (Body for a
//!   cell of 14 CSS pixels or more, else Small), since the FNT faces come in whole scales.

use crate::kit::Ink;
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::Rgba;

/// The pixel face's size against the bitmap cell.
pub const TEXT_LAYER_FIT: f64 = 0.9;

/// One line, in the canvas's device pixels: its top-left, its cell (fixed height x scale), its colour and its shadow.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerLine {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub cell: f64,
    pub color: Rgba,
    pub shadow: Rgba,
    pub shadow_pos: (f64, f64),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextLayerData {
    pub lines: Vec<LayerLine>,
    /// The canvas's device pixels over its CSS pixels.
    pub dpr: f64,
}

/// Nothing here takes a press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextLayerRequest {}

/// A line's CSS place and font size, and its shadow's offset (None where it has none).
pub fn place(l: &LayerLine, dpr: f64) -> (f64, f64, f64, Option<(f64, f64)>) {
    let dpr = if dpr > 0.0 { dpr } else { 1.0 };
    let (sx, sy) = (l.shadow_pos.0 / dpr, l.shadow_pos.1 / dpr);
    let shadow = (sx != 0.0 || sy != 0.0).then_some((sx, sy));
    (l.x / dpr, l.y / dpr, l.cell * TEXT_LAYER_FIT / dpr, shadow)
}

pub fn sheet(_v: &View, d: &TextLayerData) -> Sheet<TextLayerRequest> {
    let mut s = Sheet::new();
    for l in &d.lines {
        let (x, y, px, shadow) = place(l, d.dpr);
        let face = if px >= 14.0 { Face::Body } else { Face::Small };
        let ink = Ink { color: l.color, shadow: shadow.map(|_| l.shadow), outline: false };
        s.text(x, y, l.text.clone(), face, ink, Align::Left);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::paint::testing::view;
    use crate::skin::Skin;

    #[test]
    fn lines_land_at_css_pixels() {
        let l = LayerLine {
            text: "Come Sail Away".into(),
            x: 200.0,
            y: 100.0,
            cell: 21.0,
            color: [1.0; 4],
            shadow: [0.0, 0.0, 0.0, 1.0],
            shadow_pos: (2.0, 2.0),
        };
        assert_eq!(place(&l, 2.0), (100.0, 50.0, 21.0 * 0.9 / 2.0, Some((1.0, 1.0))));
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        let s = sheet(&v, &TextLayerData { lines: vec![l], dpr: 1.0 });
        assert_eq!(s.words(), vec!["Come Sail Away"]);
    }
}
