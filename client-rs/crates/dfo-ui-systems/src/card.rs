//! A small HUD card: a dark box of lines at a virtual-pixel spot on DFU's 320x200 screen, for the JS's DOM HUD
//! panels (the profession bar, the ketch and starfall trackers, the remnant bar). It draws and hit-tests only.

use dfo_ui::native::DEFAULT_TEXT_COLOR;
use dfo_ui::native::{draw_rect, Metrics};
use dfo_ui::page::{fit, Tone, BAD_COLOR, BAR_BG, DIM_COLOR, GOOD_COLOR, TITLE_COLOR};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

/// One line height in virtual pixels.
pub const LINE_H: f64 = 9.0;
pub const PAD: f64 = 3.0;
pub const CARD_BG: [f64; 4] = [0.06, 0.05, 0.03, 0.82];

/// A page-kit tone's colour.
pub fn tone_color(t: Tone) -> [f64; 4] {
    match t {
        Tone::Plain => DEFAULT_TEXT_COLOR,
        Tone::Title => TITLE_COLOR,
        Tone::Note | Tone::Dim => DIM_COLOR,
        Tone::Good => GOOD_COLOR,
        Tone::Bad => BAD_COLOR,
    }
}

/// One line of a card, with an optional fill bar under it (`0.0..=1.0`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardLine {
    pub text: String,
    pub tone: Tone,
    pub bar: Option<f64>,
}

impl CardLine {
    pub fn new(text: impl Into<String>, tone: Tone) -> CardLine {
        CardLine { text: text.into(), tone, bar: None }
    }
}

/// The card's box `[x, y, w, h]` for `lines` at `(x, y)`, `w` wide.
pub fn card_rect(x: f64, y: f64, w: f64, lines: &[CardLine]) -> [f64; 4] {
    let h = lines.iter().map(|l| if l.bar.is_some() { LINE_H + 3.0 } else { LINE_H }).sum::<f64>();
    [x, y, w, h + PAD * 2.0]
}

/// Draws the card; answers its box.
pub fn draw_card(out: &mut Quads, m: Metrics, font: &Font, x: f64, y: f64, w: f64, lines: &[CardLine]) -> [f64; 4] {
    let r = card_rect(x, y, w, lines);
    draw_rect(out, m, r[0], r[1], r[2], r[3], CARD_BG);
    let mut ly = y + PAD;
    for l in lines {
        let lab = Label { color: tone_color(l.tone), ..Label::default() };
        shadow_text(out, font, &fit(font, &l.text, w - PAD * 2.0), m, x + PAD, ly, lab);
        ly += LINE_H;
        if let Some(f) = l.bar {
            draw_rect(out, m, x + PAD, ly - 1.0, w - PAD * 2.0, 2.0, BAR_BG);
            draw_rect(out, m, x + PAD, ly - 1.0, (w - PAD * 2.0) * f.clamp(0.0, 1.0), 2.0, TITLE_COLOR);
            ly += 3.0;
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_line_is_taller() {
        let lines = [CardLine::new("a", Tone::Plain), CardLine { bar: Some(0.5), ..CardLine::default() }];
        assert_eq!(card_rect(1.0, 2.0, 50.0, &lines), [1.0, 2.0, 50.0, LINE_H * 2.0 + 3.0 + PAD * 2.0]);
    }
}
