//! The two small boxes many screens raise: a Yes / No decision (src/ui/decisionBox.js `DecisionBoxWindow`) and a
//! line of typed text (src/ui/inputMessageBox.js `InputMessageBoxWindow`). Each answers its own keys and says what
//! the player chose; the caller sends it.

use dfo_ui::msgbox::{draw_message_box, layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt};
use dfo_ui::native::{draw_rect, native_metrics, NATIVE_W};
use dfo_ui::text::{measure_text, shadow_text, Font, Label};
use dfo_ui::Quads;

/// What a box answered.
#[derive(Debug, Clone, PartialEq)]
pub enum BoxAnswer {
    Yes,
    No,
    Text(String),
    Cancel,
}

/// `drawScreenDimBackdrop`: the world dimmed under a box.
fn dim(q: &mut Quads, w: f64, h: f64) {
    q.push(dfo_ui::Quad { tex: None, x: 0.0, y: 0.0, w, h, uv: dfo_ui::FULL_UV, color: [0.0, 0.0, 0.0, 0.5] });
}

/// decisionBox.js `DecisionBoxWindow`.
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionBox {
    pub rows: Vec<String>,
    /// `ok`: one OK button (Return, Space, Escape or Y answers it) instead of Yes / No.
    pub ok: bool,
    pub done: bool,
    laid: Option<BoxLayout>,
}

impl DecisionBox {
    pub fn new(rows: Vec<String>, ok: bool) -> DecisionBox {
        DecisionBox { rows, ok, done: false, laid: None }
    }

    fn answer(&mut self, yes: bool) -> Option<BoxAnswer> {
        if self.done {
            return None;
        }
        self.done = true;
        Some(if yes { BoxAnswer::Yes } else { BoxAnswer::No })
    }

    /// `input(code)`: Y yes; N and Return no (DFU's box); an OK box takes Return, Space, Escape or Y.
    pub fn key(&mut self, code: &str) -> Option<BoxAnswer> {
        if self.ok {
            return ["Enter", "NumpadEnter", "Space", "Escape", "KeyY"].contains(&code).then(|| self.answer(true))?;
        }
        match code {
            "KeyY" => self.answer(true),
            "KeyN" | "Enter" | "NumpadEnter" => self.answer(false),
            _ => None,
        }
    }

    /// `click(vx, vy)` in virtual pixels.
    pub fn click(&mut self, vx: f64, vy: f64) -> Option<BoxAnswer> {
        match self.laid.as_ref().and_then(|b| message_box_hit(b, vx, vy))? {
            MbButton::Ok if self.ok => self.answer(true),
            MbButton::Yes if !self.ok => self.answer(true),
            MbButton::No if !self.ok => self.answer(false),
            _ => None,
        }
    }

    pub fn draw(&mut self, q: &mut Quads, font: &Font, art: Option<&MsgBoxArt>, w: f64, h: f64) {
        if self.done {
            return;
        }
        let m = native_metrics(w, h);
        dim(q, w, h);
        let buttons: &[MbButton] = if self.ok { &[MbButton::Ok] } else { &[MbButton::Yes, MbButton::No] };
        let rows = self.rows.iter().map(BoxRow::centred).collect();
        let b = layout_message_box(font, rows, buttons);
        match art.filter(|a| a.slices.len() >= 9) {
            Some(a) => draw_message_box(q, a, m, font, &b, None, [1.0, 1.0, 1.0, 1.0]),
            None => {
                // no art: the words and the keys, plainly
                for (i, r) in self.rows.iter().enumerate() {
                    shadow_text(q, font, r, m, 20.0, 20.0 + i as f64 * b.row_h, Label::default());
                }
                let keys = if self.ok { "Return - OK" } else { "Y - yes   N - no" };
                shadow_text(q, font, keys, m, 20.0, 24.0 + self.rows.len() as f64 * b.row_h, Label::default());
            }
        }
        self.laid = Some(b);
    }
}

/// `DEFAULT_INPUT_MAX`: TextBox.maxCharacters' default.
pub const DEFAULT_INPUT_MAX: usize = 31;
/// `INPUT_BOX_HINT`.
pub const INPUT_BOX_HINT: &str = "Enter to accept \u{b7} Escape to cancel";

/// inputMessageBox.js `InputMessageBoxWindow`.
#[derive(Debug, Clone, PartialEq)]
pub struct InputBox {
    pub lines: Vec<String>,
    pub label: String,
    pub value: String,
    pub cursor: usize,
    pub max: usize,
    pub numeric: bool,
    pub done: bool,
}

impl InputBox {
    pub fn new(lines: Vec<String>, label: &str, value: &str, max: usize, numeric: bool) -> InputBox {
        let value = value.to_string();
        InputBox { lines, label: label.into(), cursor: value.chars().count(), value, max, numeric, done: false }
    }

    fn at(&self, n: usize) -> usize {
        self.value.char_indices().nth(n).map_or(self.value.len(), |(i, _)| i)
    }

    fn close(&mut self, submit: bool) -> Option<BoxAnswer> {
        if self.done {
            return None;
        }
        self.done = true;
        Some(if submit { BoxAnswer::Text(self.value.clone()) } else { BoxAnswer::Cancel })
    }

    /// `input(code)`: Return accepts, Escape cancels, the arrows, Home, End, Delete and Backspace edit, a typed
    /// character goes in at the cursor (capped at `max`, digits only when numeric).
    pub fn key(&mut self, code: &str, ch: Option<char>) -> Option<BoxAnswer> {
        let len = self.value.chars().count();
        match code {
            "Enter" | "NumpadEnter" => return self.close(true),
            "Escape" => return self.close(false),
            "ArrowLeft" => self.cursor = self.cursor.saturating_sub(1),
            "ArrowRight" => self.cursor = (self.cursor + 1).min(len),
            "Home" => self.cursor = 0,
            "End" => self.cursor = len,
            "Delete" if self.cursor < len => {
                let i = self.at(self.cursor);
                self.value.remove(i);
            }
            "Backspace" if self.cursor > 0 => {
                self.cursor -= 1;
                let i = self.at(self.cursor);
                self.value.remove(i);
            }
            _ => {
                let mut c = ch?;
                if len >= self.max {
                    return None;
                }
                if self.numeric && !c.is_ascii_digit() {
                    let d = code.strip_prefix("Digit").or_else(|| code.strip_prefix("Numpad"))?;
                    c = d.chars().next().filter(|c| c.is_ascii_digit() && d.len() == 1)?;
                }
                let i = self.at(self.cursor);
                self.value.insert(i, c);
                self.cursor += 1;
            }
        }
        None
    }

    /// `entryText()`: the label, then the text with `_` at the cursor.
    pub fn entry_text(&self) -> String {
        let i = self.at(self.cursor);
        format!("{}{}_{}", self.label, &self.value[..i], &self.value[i..])
    }

    pub fn draw(&self, q: &mut Quads, font: &Font, w: f64, h: f64) {
        if self.done {
            return;
        }
        let m = native_metrics(w, h);
        dim(q, w, h);
        let row = font.fnt.fixed_height as f64 + 1.0;
        let entry = self.entry_text();
        let tw = self.lines.iter().chain([&entry]).map(|l| measure_text(&font.fnt, l)).fold(120.0, f64::max);
        let bw = tw + 20.0;
        let bh = (self.lines.len() as f64 + 2.0) * row + 16.0;
        let (x, y) = ((NATIVE_W - bw) / 2.0, (200.0 - bh) / 2.0);
        draw_rect(q, m, x, y, bw, bh, [0.05, 0.05, 0.09, 0.92]);
        let ink = Label { color: [0.86, 0.82, 0.68, 1.0], ..Label::default() };
        for (i, l) in self.lines.iter().enumerate() {
            shadow_text(q, font, l, m, x + 10.0, y + 8.0 + i as f64 * row, ink);
        }
        let ey = y + 8.0 + self.lines.len() as f64 * row;
        shadow_text(q, font, &entry, m, x + 10.0, ey, ink);
        let dimmed = Label { color: [0.55, 0.52, 0.45, 1.0], ..Label::default() };
        shadow_text(q, font, INPUT_BOX_HINT, m, x + 10.0, ey + row, dimmed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decision_answers_y_and_return_is_no() {
        assert_eq!(DecisionBox::new(vec!["Go?".into()], false).key("KeyY"), Some(BoxAnswer::Yes));
        let mut b = DecisionBox::new(vec![], false);
        assert_eq!(b.key("Enter"), Some(BoxAnswer::No));
        assert_eq!(b.key("KeyY"), None, "answered once");
        assert_eq!(DecisionBox::new(vec![], true).key("Escape"), Some(BoxAnswer::Yes));
    }

    #[test]
    fn the_field_edits_at_its_cursor_and_caps() {
        let mut b = InputBox::new(vec![], "> ", "ab", 3, false);
        b.key("ArrowLeft", None);
        b.key("KeyX", Some('x'));
        assert_eq!(b.entry_text(), "> ax_b");
        b.key("KeyY", Some('y'));
        assert_eq!(b.value, "axb");
        b.key("Backspace", None);
        assert_eq!(b.value, "ab");
        let mut n = InputBox::new(vec![], "", "", 5, true);
        n.key("KeyA", Some('a'));
        n.key("Digit7", Some('&'));
        assert_eq!(n.value, "7");
        assert_eq!(n.key("Enter", None), Some(BoxAnswer::Text("7".into())));
    }
}
