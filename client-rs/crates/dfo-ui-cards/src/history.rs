//! DFU's player history window (src/ui/playerHistory.js): LGBK00I0 and the character's back story, 21 lines a page.

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img, Metrics};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

pub const HISTORY_IMG: &str = "LGBK00I0.IMG";
pub const MAX_PAGE_LINES: usize = 21;
pub const TEXT_X: f64 = 20.0;
pub const TEXT_Y: f64 = 25.0;
pub const NEXT_PAGE: [f64; 4] = [208.0, 188.0, 14.0, 8.0];
pub const PREV_PAGE: [f64; 4] = [181.0, 188.0, 14.0, 48.0];
pub const EXIT: [f64; 4] = [277.0, 187.0, 32.0, 10.0];
pub const NO_HISTORY: &str = "No history has been recorded.";

/// What a press did, for the caller's sound: a page turn plays OpenBook, the close ButtonClick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryAct {
    Turned,
    Close,
}

fn in_rect([x, y, w, h]: [f64; 4], px: f64, py: f64) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

/// The window over the back story's lines (already through the grammar pass).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlayerHistory {
    pub lines: Vec<String>,
    pub page_start: usize,
    pub done: bool,
}

impl PlayerHistory {
    pub fn new(lines: Vec<String>) -> PlayerHistory {
        PlayerHistory { lines, page_start: 0, done: false }
    }

    pub fn next_page(&mut self) -> Option<HistoryAct> {
        (self.page_start + MAX_PAGE_LINES < self.lines.len()).then(|| {
            self.page_start += MAX_PAGE_LINES;
            HistoryAct::Turned
        })
    }

    pub fn prev_page(&mut self) -> Option<HistoryAct> {
        (self.page_start != 0).then(|| {
            self.page_start -= MAX_PAGE_LINES;
            HistoryAct::Turned
        })
    }

    fn close(&mut self) -> Option<HistoryAct> {
        self.page_start = 0;
        self.done = true;
        Some(HistoryAct::Close)
    }

    pub fn key(&mut self, code: &str) -> Option<HistoryAct> {
        match code {
            "Escape" | "Enter" | "confirm" | "back" => self.close(),
            "ArrowRight" | "ArrowDown" => self.next_page(),
            "ArrowLeft" | "ArrowUp" => self.prev_page(),
            _ => None,
        }
    }

    /// The wheel turns pages silently: the answer is only whether it turned.
    pub fn wheel(&mut self, dy: f64) -> bool {
        if dy > 0.0 {
            self.next_page().is_some()
        } else {
            self.prev_page().is_some()
        }
    }

    pub fn click(&mut self, vx: f64, vy: f64) -> Option<HistoryAct> {
        if in_rect(EXIT, vx, vy) {
            self.close()
        } else if in_rect(NEXT_PAGE, vx, vy) {
            self.next_page()
        } else if in_rect(PREV_PAGE, vx, vy) {
            self.prev_page()
        } else {
            None
        }
    }

    pub fn draw(&self, out: &mut Quads, art: Option<Art>, m: Metrics, font: &Font) {
        if let Some(a) = art {
            draw_img(out, a, m, 0.0, 0.0);
        }
        let row_h = font.fnt.fixed_height as f64;
        for (i, l) in self.lines.iter().skip(self.page_start).take(MAX_PAGE_LINES).enumerate() {
            shadow_text(out, font, l, m, TEXT_X, TEXT_Y + i as f64 * row_h, Label::default());
        }
        if self.lines.is_empty() {
            shadow_text(out, font, NO_HISTORY, m, TEXT_X, TEXT_Y, Label::default());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_of_21() {
        let mut h = PlayerHistory::new((0..30).map(|i| i.to_string()).collect());
        assert_eq!(h.prev_page(), None);
        assert_eq!(h.key("ArrowDown"), Some(HistoryAct::Turned));
        assert_eq!(h.page_start, 21);
        assert_eq!(h.next_page(), None);
        assert_eq!(h.click(280.0, 190.0), Some(HistoryAct::Close));
        assert_eq!(h.page_start, 0);
    }
}
