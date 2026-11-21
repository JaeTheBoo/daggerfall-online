//! DFU's Daedra summoned window (src/ui/daedraSummonedWindow.js): SUMMON.FLC full screen, the offer's text four lines a
//! page over it, a blinking caret, and Y/N on the last page. The caller plays the FLC (dfo-video) and hands the
//! frame in; the answer goes to the server's quest offer, and the reply's popup is fed back with [`DaedraSummoned::reply`].

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img_crop, draw_rect, Metrics};
use dfo_ui::text::{measure_text, shadow_text, Font, Label};
use dfo_ui::Quads;

pub const TEXT_LINES_PER_CHUNK: usize = 4;

/// One token of a quest message: text, or any formatting mark (each ends a line).
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Text(String),
    Break,
}

/// `tokensToLines`.
pub fn tokens_to_lines(tokens: &[Token]) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut saw = false;
    for t in tokens {
        match t {
            Token::Text(s) => {
                line.push_str(s);
                saw = true;
            }
            Token::Break => {
                lines.push(std::mem::take(&mut line));
                saw = false;
            }
        }
    }
    if saw {
        lines.push(line);
    }
    lines
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DaedraAct {
    /// The player answered the offer: send it; a No also brings the refusal's foes (the server's call).
    Answer(bool),
    Close,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DaedraSummoned {
    pub lines: Vec<String>,
    pub chunk: Vec<String>,
    idx: usize,
    pub last_chunk: bool,
    pub answered: bool,
    pub done: bool,
    cursor_t: f64,
}

impl DaedraSummoned {
    pub fn new(offer: &[Token]) -> DaedraSummoned {
        let mut d = DaedraSummoned { lines: tokens_to_lines(offer), ..Default::default() };
        d.advance();
        d
    }

    fn advance(&mut self) {
        let end = (self.idx + TEXT_LINES_PER_CHUNK).min(self.lines.len());
        self.chunk = self.lines[self.idx.min(end)..end].to_vec();
        self.idx += TEXT_LINES_PER_CHUNK;
        if self.idx >= self.lines.len() {
            self.last_chunk = true;
        }
    }

    fn close(&mut self) -> Option<DaedraAct> {
        if self.done {
            return None;
        }
        self.done = true;
        Some(DaedraAct::Close)
    }

    /// The server's reply popup after the answer; an empty one closes.
    pub fn reply(&mut self, popup: &[Token]) -> Option<DaedraAct> {
        self.lines = tokens_to_lines(popup);
        self.idx = 0;
        self.last_chunk = false;
        if self.lines.is_empty() {
            return self.close();
        }
        self.advance();
        None
    }

    fn page(&mut self) -> Option<DaedraAct> {
        if self.last_chunk {
            return if self.answered { self.close() } else { None };
        }
        self.advance();
        None
    }

    pub fn click(&mut self) -> Option<DaedraAct> {
        self.page()
    }

    /// The last offer page answers to Y/Enter and N/Escape alone; any other page turns on any key.
    pub fn key(&mut self, code: &str) -> Option<DaedraAct> {
        if self.last_chunk && !self.answered {
            let yes = match code {
                "KeyY" | "Enter" => true,
                "KeyN" | "Escape" => false,
                _ => return None,
            };
            self.answered = true;
            return Some(DaedraAct::Answer(yes));
        }
        self.page()
    }

    pub fn tick(&mut self, dt: f64) {
        self.cursor_t += dt;
    }

    /// `frame` is the FLC's current frame (320x200), black without one.
    pub fn draw(&self, out: &mut Quads, frame: Option<Art>, m: Metrics, font: &Font) {
        match frame {
            Some(f) => draw_img_crop(out, f, m, [0.0, 0.0, f.w, f.h], [0.0, 0.0, 320.0, 200.0]),
            None => draw_rect(out, m, 0.0, 0.0, 320.0, 200.0, [0.0, 0.0, 0.0, 1.0]),
        }
        let line_h = 8.0;
        let base_y = 200.0 - 13.0 - self.chunk.len() as f64 * line_h;
        for (i, t) in self.chunk.iter().enumerate() {
            let x = ((320.0 - measure_text(&font.fnt, t)) / 2.0 + 0.5).floor();
            shadow_text(out, font, t, m, x, base_y + i as f64 * line_h, Label::default());
        }
        if !(self.last_chunk && self.answered) && (self.cursor_t * 2.0).floor() as i64 % 2 == 0 {
            shadow_text(out, font, "_", m, 158.0, base_y + self.chunk.len() as f64 * line_h, Label::default());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_then_answers() {
        let t = |s: &str| Token::Text(s.into());
        let offer: Vec<Token> = (0..5).flat_map(|i| [t(&format!("l{i}")), Token::Break]).collect();
        assert_eq!(tokens_to_lines(&[t("a"), t("b"), Token::Break, t("c")]), ["ab", "c"]);
        let mut d = DaedraSummoned::new(&offer);
        assert_eq!(d.chunk.len(), 4);
        assert_eq!(d.key("KeyQ"), None);
        assert!(d.last_chunk);
        assert_eq!(d.key("KeyQ"), None);
        assert_eq!(d.key("KeyN"), Some(DaedraAct::Answer(false)));
        assert_eq!(d.reply(&[t("Begone")]), None);
        assert_eq!(d.click(), Some(DaedraAct::Close));
    }
}
