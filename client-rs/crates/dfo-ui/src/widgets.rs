//! Small input widgets the classic screens share: a one-line text input (DaggerfallInputMessageBox's text box, the
//! JS's `<input>` fields), a number field (the Spell Maker's and the sheets' steppers, a typed whole number held
//! between bounds) and a list picker (src/ui/listPicker.js, DaggerfallListPickerWindow's rows). Each keeps its own
//! state, takes `KeyboardEvent.code` names and window-pixel clicks, and draws into [`Quads`] with a [`Font`].
//!
//! Departures: no art frame (a solid backing and an outline), no caret blink, no selection or clipboard.

use crate::text::{draw_text, measure_text, Font};
use crate::{Quad, Quads};

const FULL_UV: [f64; 4] = [0.0, 0.0, 1.0, 1.0];
const BACK: [f64; 4] = [0.0, 0.0, 0.0, 0.72];
const EDGE: [f64; 4] = [0.55, 0.45, 0.3, 1.0];
const TEXT: [f64; 4] = [0.95, 0.9, 0.75, 1.0];
const HILITE: [f64; 4] = [0.35, 0.3, 0.2, 0.9];

fn fill(out: &mut Quads, [x, y, w, h]: [f64; 4], color: [f64; 4]) {
    if w > 0.0 && h > 0.0 {
        out.push(Quad { tex: None, x, y, w, h, uv: FULL_UV, color });
    }
}

fn frame(out: &mut Quads, r: [f64; 4]) {
    let [x, y, w, h] = r;
    fill(out, r, BACK);
    for e in [[x, y, w, 1.0], [x, y + h - 1.0, w, 1.0], [x, y, 1.0, h], [x + w - 1.0, y, 1.0, h]] {
        fill(out, e, EDGE);
    }
}

fn inside([x, y, w, h]: [f64; 4], px: f64, py: f64) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

/// What a key did to a field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldAct {
    /// Enter: the text as it stands.
    Submit(String),
    /// Escape.
    Cancel,
}

/// A one-line text input: its text, its caret (in chars) and its most chars.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextInput {
    pub text: String,
    pub caret: usize,
    pub max: usize,
    /// Only digits (and a leading minus) are taken.
    pub numeric: bool,
}

impl TextInput {
    pub fn new(text: &str, max: usize) -> TextInput {
        let text: String = text.chars().take(max).collect();
        TextInput { caret: text.chars().count(), text, max, numeric: false }
    }

    fn byte_at(&self, c: usize) -> usize {
        self.text.char_indices().nth(c).map_or(self.text.len(), |(i, _)| i)
    }

    /// One typed character at the caret (the field's `input` event); false when refused.
    pub fn type_char(&mut self, ch: char) -> bool {
        let ok = if self.numeric { ch.is_ascii_digit() || (ch == '-' && self.caret == 0) } else { !ch.is_control() };
        if !ok || self.text.chars().count() >= self.max {
            return false;
        }
        let at = self.byte_at(self.caret);
        self.text.insert(at, ch);
        self.caret += 1;
        true
    }

    /// A key's down edge: `code` the KeyboardEvent.code, `ch` the character it typed.
    pub fn key(&mut self, code: &str, ch: Option<char>) -> Option<FieldAct> {
        let n = self.text.chars().count();
        match code {
            "Enter" | "NumpadEnter" => return Some(FieldAct::Submit(self.text.clone())),
            "Escape" => return Some(FieldAct::Cancel),
            "Backspace" if self.caret > 0 => {
                let at = self.byte_at(self.caret - 1);
                self.text.remove(at);
                self.caret -= 1;
            }
            "Delete" if self.caret < n => {
                let at = self.byte_at(self.caret);
                self.text.remove(at);
            }
            "ArrowLeft" => self.caret = self.caret.saturating_sub(1),
            "ArrowRight" => self.caret = (self.caret + 1).min(n),
            "Home" => self.caret = 0,
            "End" => self.caret = n,
            _ => {
                if let Some(c) = ch {
                    self.type_char(c);
                }
            }
        }
        None
    }

    /// The field in `r` (window pixels), its text at `scale` font pixels, the caret drawn when `focused`.
    pub fn draw(&self, out: &mut Quads, font: &Font, r: [f64; 4], scale: f64, focused: bool) {
        frame(out, r);
        let h = font.fnt.fixed_height as f64 * scale;
        let (x, y) = (r[0] + 3.0, r[1] + ((r[3] - h) / 2.0).max(0.0));
        draw_text(out, font, &self.text, x, y, scale, TEXT);
        if focused {
            let before: String = self.text.chars().take(self.caret).collect();
            let cx = x + measure_text(&font.fnt, &before) * scale;
            fill(out, [cx, y, scale.max(1.0), h], TEXT);
        }
    }
}

/// A whole number held between bounds, stepped by keys or typed.
#[derive(Debug, Clone, PartialEq)]
pub struct NumberField {
    pub value: i64,
    pub min: i64,
    pub max: i64,
    pub step: i64,
    /// The digits being typed, while the field is edited.
    pub typing: Option<TextInput>,
}

impl NumberField {
    pub fn new(value: i64, min: i64, max: i64, step: i64) -> NumberField {
        NumberField { value: value.clamp(min, max), min, max, step: step.max(1), typing: None }
    }

    pub fn set(&mut self, v: i64) {
        self.value = v.clamp(self.min, self.max);
    }

    /// One step up (`dir` > 0) or down.
    pub fn nudge(&mut self, dir: i64) {
        self.set(self.value.saturating_add(dir.signum() * self.step));
    }

    /// A key: arrows and +/- step; a digit begins typing; Enter takes the typed number. True when the value moved.
    pub fn key(&mut self, code: &str, ch: Option<char>) -> bool {
        let was = self.value;
        if let Some(t) = self.typing.as_mut() {
            match t.key(code, ch) {
                Some(FieldAct::Submit(s)) => {
                    self.typing = None;
                    if let Ok(v) = s.trim().parse::<i64>() {
                        self.set(v);
                    }
                }
                Some(FieldAct::Cancel) => self.typing = None,
                None => {}
            }
            return self.value != was;
        }
        match code {
            "ArrowUp" | "ArrowRight" | "NumpadAdd" | "Equal" => self.nudge(1),
            "ArrowDown" | "ArrowLeft" | "NumpadSubtract" | "Minus" => self.nudge(-1),
            "PageUp" => self.set(self.value.saturating_add(self.step * 10)),
            "PageDown" => self.set(self.value.saturating_sub(self.step * 10)),
            _ => {
                if let Some(c) = ch.filter(char::is_ascii_digit) {
                    let mut t = TextInput::new("", 12);
                    t.numeric = true;
                    t.type_char(c);
                    self.typing = Some(t);
                }
            }
        }
        self.value != was
    }

    /// A press in the field drawn at `r`: its left third steps down, its right third up.
    pub fn click(&mut self, r: [f64; 4], x: f64, y: f64) -> bool {
        if !inside(r, x, y) {
            return false;
        }
        let was = self.value;
        let third = r[2] / 3.0;
        if x < r[0] + third {
            self.nudge(-1);
        } else if x >= r[0] + 2.0 * third {
            self.nudge(1);
        }
        self.value != was
    }

    pub fn draw(&self, out: &mut Quads, font: &Font, r: [f64; 4], scale: f64, focused: bool) {
        if let Some(t) = &self.typing {
            return t.draw(out, font, r, scale, true);
        }
        frame(out, r);
        let h = font.fnt.fixed_height as f64 * scale;
        let y = r[1] + ((r[3] - h) / 2.0).max(0.0);
        draw_text(out, font, "<", r[0] + 3.0, y, scale, if self.value > self.min { TEXT } else { EDGE });
        let s = self.value.to_string();
        let w = measure_text(&font.fnt, &s) * scale;
        draw_text(out, font, &s, r[0] + (r[2] - w) / 2.0, y, scale, if focused { [1.0, 1.0, 1.0, 1.0] } else { TEXT });
        let gw = measure_text(&font.fnt, ">") * scale;
        draw_text(out, font, ">", r[0] + r[2] - gw - 3.0, y, scale, if self.value < self.max { TEXT } else { EDGE });
    }
}

/// What a list picker answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickAct {
    Pick(usize),
    Cancel,
}

/// A list of rows to pick one of (src/ui/listPicker.js): arrows move, Enter or a double press picks, Escape cancels.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ListPick {
    pub items: Vec<String>,
    pub selected: usize,
    pub scroll: usize,
    /// Rows shown at once.
    pub rows: usize,
    pub allow_cancel: bool,
    last_press: Option<(usize, f64)>,
}

/// Two presses on one row within this many seconds pick it (DaggerfallListPickerWindow's double click).
const DOUBLE_S: f64 = 0.4;

impl ListPick {
    pub fn new(items: Vec<String>, rows: usize, allow_cancel: bool) -> ListPick {
        ListPick { items, rows: rows.max(1), allow_cancel, ..ListPick::default() }
    }

    fn show_selected(&mut self) {
        if self.selected < self.scroll {
            self.scroll = self.selected;
        } else if self.selected >= self.scroll + self.rows {
            self.scroll = self.selected + 1 - self.rows;
        }
    }

    fn select(&mut self, i: usize) {
        if !self.items.is_empty() {
            self.selected = i.min(self.items.len() - 1);
            self.show_selected();
        }
    }

    pub fn key(&mut self, code: &str) -> Option<PickAct> {
        match code {
            "ArrowUp" => self.select(self.selected.saturating_sub(1)),
            "ArrowDown" => self.select(self.selected + 1),
            "PageUp" => self.select(self.selected.saturating_sub(self.rows)),
            "PageDown" => self.select(self.selected + self.rows),
            "Home" => self.select(0),
            "End" => self.select(usize::MAX),
            "Enter" | "NumpadEnter" if !self.items.is_empty() => return Some(PickAct::Pick(self.selected)),
            "Escape" if self.allow_cancel => return Some(PickAct::Cancel),
            _ => {}
        }
        None
    }

    pub fn wheel(&mut self, dir: f64) {
        let most = self.items.len().saturating_sub(self.rows);
        self.scroll = if dir > 0.0 { (self.scroll + 1).min(most) } else { self.scroll.saturating_sub(1) };
    }

    fn row_h(font: &Font, scale: f64) -> f64 {
        (font.fnt.fixed_height as f64 + 2.0) * scale
    }

    /// A press at window pixels inside the list drawn at `r`; `now` seconds. Outside it cancels where it may.
    pub fn click(&mut self, font: &Font, r: [f64; 4], scale: f64, x: f64, y: f64, now: f64) -> Option<PickAct> {
        if !inside(r, x, y) {
            return self.allow_cancel.then_some(PickAct::Cancel);
        }
        let i = self.scroll + ((y - r[1] - 2.0).max(0.0) / Self::row_h(font, scale)) as usize;
        if i >= self.items.len() {
            return None;
        }
        let double = self.last_press.is_some_and(|(j, t)| j == i && now - t <= DOUBLE_S);
        self.select(i);
        self.last_press = Some((i, now));
        double.then_some(PickAct::Pick(i))
    }

    pub fn draw(&self, out: &mut Quads, font: &Font, r: [f64; 4], scale: f64) {
        frame(out, r);
        let rh = Self::row_h(font, scale);
        for (k, label) in self.items.iter().enumerate().skip(self.scroll).take(self.rows) {
            let y = r[1] + 2.0 + (k - self.scroll) as f64 * rh;
            if k == self.selected {
                fill(out, [r[0] + 1.0, y, r[2] - 2.0, rh], HILITE);
            }
            draw_text(out, font, label, r[0] + 4.0, y + scale, scale, TEXT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_input_edits_at_its_caret() {
        let mut t = TextInput::new("ac", 4);
        t.key("ArrowLeft", None);
        t.key("KeyB", Some('b'));
        assert_eq!((t.text.as_str(), t.caret), ("abc", 2));
        t.key("Backspace", None);
        assert_eq!(t.text, "ac");
        t.key("End", None);
        for c in "xyz".chars() {
            t.key("Key", Some(c));
        }
        assert_eq!(t.text, "acxy", "held to its most");
        assert_eq!(t.key("Enter", None), Some(FieldAct::Submit("acxy".into())));
    }

    #[test]
    fn a_number_field_steps_and_takes_typed_digits() {
        let mut n = NumberField::new(5, 1, 10, 1);
        assert!(n.key("ArrowUp", None));
        n.key("PageUp", None);
        assert_eq!(n.value, 10);
        n.key("Digit3", Some('3'));
        n.key("Digit0", Some('0'));
        n.key("Enter", None);
        assert_eq!(n.value, 10, "30 held to 10");
        n.key("Digit2", Some('2'));
        n.key("Enter", None);
        assert_eq!(n.value, 2);
        assert!(n.click([0.0, 0.0, 30.0, 10.0], 1.0, 5.0));
        assert_eq!(n.value, 1);
    }

    #[test]
    fn a_list_pick_scrolls_to_its_selection() {
        let mut p = ListPick::new((0..10).map(|i| i.to_string()).collect(), 4, true);
        for _ in 0..5 {
            p.key("ArrowDown");
        }
        assert_eq!((p.selected, p.scroll), (5, 2));
        assert_eq!(p.key("Enter"), Some(PickAct::Pick(5)));
        assert_eq!(p.key("Escape"), Some(PickAct::Cancel));
    }
}
