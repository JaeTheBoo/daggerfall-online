//! The action text boxes, ported from `src/ui/actionText.js`. ShowText pops TEXT.RSC record `index + 8600` in a box
//! any click or key closes; dismissing it shows the next chained box (`add_next`) in its place, and only the last
//! dismissal closes. The parchment art is `dfo_ui::msgbox`; this is the box's state and its art-less fallback panel.
//! ShowTextWithInput (record `index + 5400`, a 20-character " > " line) is the input message box, built with
//! [`MAX_INPUT`]; the enhanced skin's slide-in notice draws the rows instead where that skin is on.

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::kit::{fill, text, text_w};

/// DaggerfallInputMessageBox's `maxCharacters` for ShowTextWithInput.
pub const MAX_INPUT: usize = 20;
/// The ShowText record offset.
pub const SHOW_TEXT_BASE: u32 = 8600;
/// The ShowTextWithInput record offset.
pub const SHOW_TEXT_INPUT_BASE: u32 = 5400;

const PANEL: [f64; 4] = [0.05, 0.05, 0.09, 0.92];
const INK: [f64; 4] = [0.86, 0.82, 0.68, 1.0];

/// The ShowText box.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionTextBox {
    pub lines: Vec<String>,
    next: Vec<Vec<String>>,
    pub done: bool,
    /// Modal unless the box is a read-out only.
    pub pause_while_open: bool,
}

impl ActionTextBox {
    pub fn new(lines: Vec<String>) -> ActionTextBox {
        ActionTextBox { lines, next: Vec::new(), done: false, pause_while_open: true }
    }

    /// `addNext`: a box shown in this one's place when it is dismissed.
    pub fn add_next(mut self, lines: Vec<String>) -> ActionTextBox {
        self.next.push(lines);
        self
    }

    /// A key or a click anywhere: the next chained box, or the close. Answers true when the box closed, for the app
    /// to run its one `onClose` after it empties its slot.
    pub fn input(&mut self) -> bool {
        if !self.next.is_empty() {
            self.lines = self.next.remove(0);
            return false;
        }
        self.done = true;
        true
    }

    /// The art-less fallback: a flat panel in the middle of `view`, rows 12 px apart at scale `s`.
    pub fn draw_fallback(&self, out: &mut Quads, font: &Font, view: (f64, f64), s: f64) {
        let size = 7.0 * s;
        let w = self.lines.iter().map(|l| text_w(font, l, size)).fold(0.0, f64::max) + 24.0 * s;
        let h = self.lines.len() as f64 * 12.0 * s + 20.0 * s;
        let (x, y) = ((view.0 - w) / 2.0, (view.1 - h) / 2.0);
        fill(out, [x, y, w, h], PANEL);
        let mut ty = y + 12.0 * s;
        for l in &self.lines {
            text(out, font, l, x + 12.0 * s, ty - size + 2.0 * s, size, INK);
            ty += 12.0 * s;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chain_closes_on_its_last_box() {
        let mut b = ActionTextBox::new(vec!["Health".into()]).add_next(vec!["Status".into()]);
        assert!(!b.input());
        assert_eq!(b.lines, vec!["Status".to_string()]);
        assert!(b.input());
        assert!(b.done);
    }
}
