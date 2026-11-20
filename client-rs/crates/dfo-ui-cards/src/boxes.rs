//! The plain parchment boxes: DFU's input message box (src/ui/inputMessageBox.js), the Yes/No and OK box (src/ui/yesNoBox.js), the
//! decision box (src/ui/decisionBox.js), the wait window (src/ui/waitWindow.js) and the staff message box (src/ui/staffMessageBox.js).
//! Each draws dfo-ui's message box and answers a [`Reply`]; the caller acts on it.
//!
//! Departures: the enhanced skin's DOM cards (the input card, the Yes/No card, the staff card) are drawn as the
//! classic parchment; the art-less fallback is the flat shadowed rows the JS draws without SPOP.RCI.

use dfo_ui::msgbox::{
    draw_message_box, fit_box_rows, layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt,
    DEFAULT_HIGHLIGHT_COLOR, MIN_BOX_SIDE, MIN_BOX_WIDTH, SLICE,
};
use dfo_ui::native::{Metrics, NATIVE_H, NATIVE_W};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

pub const INPUT_BOX_HINT: &str = "Enter to accept \u{b7} Escape to cancel";
/// `DEFAULT_INPUT_MAX`: DaggerfallInputMessageBox's TextBox.MaxCharacters.
pub const DEFAULT_INPUT_MAX: usize = 31;
pub const YES_NO_HINT: &str = "Y yes \u{b7} N or Enter no";
pub const OK_HINT: &str = "Enter or O to close";
/// `BUSY_DOTS`: the wait window's row of dots at full.
pub const BUSY_DOTS: usize = 12;

/// What a box answered.
#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    Yes,
    No,
    /// The input box's text on Enter.
    Submit(String),
    Cancel,
}

fn round_up_slice(v: f64) -> f64 {
    if v > MIN_BOX_SIDE {
        (v / SLICE).ceil() * SLICE
    } else {
        MIN_BOX_SIDE
    }
}

/// `layoutMessageBox(font, rows, buttons, { sizingRows, widthOverride })`: the box measured on `sizing` (the widest
/// the content can get, so the parchment does not grow a slice while typing) and drawn with `rows`.
pub fn layout_sized(font: &Font, rows: Vec<BoxRow>, sizing: Vec<BoxRow>, width_override: f64) -> BoxLayout {
    let n = rows.len().max(sizing.len());
    let mut sizing = sizing;
    sizing.resize(n, BoxRow::default());
    let mut b = layout_message_box(font, sizing, &[]);
    if width_override > 0.0 {
        b.w = round_up_slice(width_override.max(MIN_BOX_WIDTH));
        b.x = ((NATIVE_W - b.w) / 2.0 + 0.5).floor();
    }
    b.rows = rows;
    b
}

fn draw_box(out: &mut Quads, art: Option<&MsgBoxArt>, m: Metrics, font: &Font, b: &BoxLayout, flat: &[String]) {
    match art {
        Some(a) => draw_message_box(out, a, m, font, b, None, DEFAULT_HIGHLIGHT_COLOR),
        None => {
            for (i, r) in flat.iter().enumerate() {
                shadow_text(out, font, r, m, 20.0, 20.0 + i as f64 * b.row_h, Label::default());
            }
        }
    }
}

/// `InputMessageBoxWindow`: rows over one text field with a caret.
#[derive(Debug, Clone, PartialEq)]
pub struct InputMessageBox {
    pub rows: Vec<BoxRow>,
    pub label: String,
    pub value: String,
    /// The caret, in characters.
    pub cursor: usize,
    pub max: usize,
    /// The box's whole width when set (the automap's note prompt: 306).
    pub width_override: f64,
    pub numeric: bool,
    /// Off: the bare centred rows the JS draws for a box without its parchment.
    pub parchment: bool,
    pub at_top: bool,
    pub done: bool,
}

impl InputMessageBox {
    pub fn new(rows: Vec<BoxRow>, label: &str, value: &str) -> InputMessageBox {
        InputMessageBox {
            rows,
            label: label.into(),
            value: value.into(),
            cursor: value.chars().count(),
            max: DEFAULT_INPUT_MAX,
            width_override: 0.0,
            numeric: false,
            parchment: true,
            at_top: false,
            done: false,
        }
    }

    fn byte_at(&self, ch: usize) -> usize {
        self.value.char_indices().nth(ch).map_or(self.value.len(), |(i, _)| i)
    }

    fn len(&self) -> usize {
        self.value.chars().count()
    }

    /// A key's down edge: `code` is `e.code`, `typed` the character it typed (none with Ctrl or Meta held).
    pub fn key(&mut self, code: &str, typed: Option<char>) -> Option<Reply> {
        if self.done {
            return None;
        }
        match code {
            "Enter" | "NumpadEnter" | "confirm" => {
                self.done = true;
                return Some(Reply::Submit(self.value.clone()));
            }
            "Escape" | "back" => {
                self.done = true;
                return Some(Reply::Cancel);
            }
            "ArrowLeft" => self.cursor = self.cursor.saturating_sub(1),
            "ArrowRight" => self.cursor = (self.cursor + 1).min(self.len()),
            "Home" => self.cursor = 0,
            "End" => self.cursor = self.len(),
            "Delete" => {
                if self.cursor < self.len() {
                    let at = self.byte_at(self.cursor);
                    self.value.remove(at);
                }
            }
            "Backspace" | "backspace" => {
                if self.cursor > 0 {
                    let at = self.byte_at(self.cursor - 1);
                    self.value.remove(at);
                    self.cursor -= 1;
                }
            }
            _ => {
                let mut ch = typed.filter(|c| !c.is_control())?;
                if self.len() >= self.max {
                    return None;
                }
                if self.numeric && !ch.is_ascii_digit() {
                    // a shifted digit key still types its digit
                    ch = code.strip_prefix("Digit").or(code.strip_prefix("Numpad"))?.chars().next()?;
                    if !ch.is_ascii_digit() {
                        return None;
                    }
                }
                let at = self.byte_at(self.cursor);
                self.value.insert(at, ch);
                self.cursor += 1;
            }
        }
        None
    }

    /// `entryText`: the label, the text and the caret as an underscore.
    pub fn entry_text(&self) -> String {
        let at = self.byte_at(self.cursor);
        format!("{}{}_{}", self.label, &self.value[..at], &self.value[at..])
    }

    pub fn layout(&self, font: &Font) -> BoxLayout {
        let mut rows = self.rows.clone();
        rows.push(BoxRow { text: self.entry_text(), center: false, highlight: false });
        let mut sizing = self.rows.clone();
        sizing.push(BoxRow {
            text: format!("{}{}_", self.label, "M".repeat(self.max)),
            center: false,
            highlight: false,
        });
        layout_sized(font, rows, sizing, self.width_override)
    }

    pub fn draw(&self, out: &mut Quads, art: Option<&MsgBoxArt>, m: Metrics, font: &Font) {
        if self.done {
            return;
        }
        if !self.parchment {
            let mut all: Vec<String> = self.rows.iter().map(|r| r.text.clone()).collect();
            all.push(self.entry_text());
            let y0 = if self.at_top { 4.0 } else { ((NATIVE_H - all.len() as f64 * 10.0) / 2.0).floor().max(0.0) };
            for (i, l) in all.iter().enumerate() {
                let lab = Label { center_in: Some(NATIVE_W), ..Label::default() };
                shadow_text(out, font, l, m, 0.0, y0 + i as f64 * 10.0, lab);
            }
            return;
        }
        let b = self.layout(font);
        let flat: Vec<String> = b.rows.iter().map(|r| r.text.clone()).collect();
        draw_box(out, art, m, font, &b, &flat);
    }
}

/// `YesNoBoxWindow`: rows over Yes and No, or over one OK.
#[derive(Debug, Clone, PartialEq)]
pub struct YesNoBox {
    pub rows: Vec<BoxRow>,
    pub ok_only: bool,
    pub done: bool,
    boxed: Option<BoxLayout>,
}

impl YesNoBox {
    pub fn new(rows: Vec<String>, ok_only: bool) -> YesNoBox {
        let rows = if rows.is_empty() { vec![String::new()] } else { rows };
        YesNoBox { rows: rows.into_iter().map(BoxRow::centred).collect(), ok_only, done: false, boxed: None }
    }

    fn answer(&mut self, yes: bool) -> Option<Reply> {
        self.done = true;
        Some(if yes { Reply::Yes } else { Reply::No })
    }

    /// Y answers Yes; N, Enter answer No (Return is the default button). The OK box takes Enter or O.
    pub fn key(&mut self, code: &str) -> Option<Reply> {
        if self.done {
            return None;
        }
        match (self.ok_only, code) {
            (true, "Enter" | "NumpadEnter" | "confirm" | "KeyO") => self.answer(true),
            (true, _) => None,
            (false, "KeyY") => self.answer(true),
            (false, "KeyN" | "Enter" | "NumpadEnter" | "confirm") => self.answer(false),
            _ => None,
        }
    }

    pub fn click(&mut self, vx: f64, vy: f64) -> Option<Reply> {
        if self.done {
            return None;
        }
        match self.boxed.as_ref().and_then(|b| message_box_hit(b, vx, vy))? {
            MbButton::Yes | MbButton::Ok => self.answer(true),
            MbButton::No => self.answer(false),
            _ => None,
        }
    }

    pub fn buttons(&self) -> Vec<MbButton> {
        if self.ok_only {
            vec![MbButton::Ok]
        } else {
            vec![MbButton::Yes, MbButton::No]
        }
    }

    pub fn draw(&mut self, out: &mut Quads, art: Option<&MsgBoxArt>, m: Metrics, font: &Font) {
        if self.done {
            return;
        }
        let b =
            layout_message_box(font, fit_box_rows(font, self.rows.clone(), dfo_ui::msgbox::BOX_FIT_W), &self.buttons());
        let mut flat: Vec<String> = b.rows.iter().map(|r| r.text.clone()).collect();
        flat.push(if self.ok_only { "Enter - OK".into() } else { "Y - yes   N - no".into() });
        draw_box(out, art, m, font, &b, &flat);
        self.boxed = Some(b);
    }
}

/// `DecisionBoxWindow`: the Yes/No (or OK) box the character screens raise; Escape and Space also close the OK one.
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionBox {
    pub inner: YesNoBox,
}

impl DecisionBox {
    pub fn new(rows: Vec<String>, ok: bool) -> DecisionBox {
        DecisionBox { inner: YesNoBox::new(rows, ok) }
    }

    pub fn key(&mut self, code: &str) -> Option<Reply> {
        if self.inner.ok_only && matches!(code, "Space" | "Escape" | "KeyY") {
            return self.inner.key("Enter");
        }
        self.inner.key(code)
    }

    pub fn click(&mut self, vx: f64, vy: f64) -> Option<Reply> {
        self.inner.click(vx, vy)
    }

    /// The decision box does not wrap its rows.
    pub fn draw(&mut self, out: &mut Quads, art: Option<&MsgBoxArt>, m: Metrics, font: &Font) {
        if self.inner.done {
            return;
        }
        let b = layout_message_box(font, self.inner.rows.clone(), &self.inner.buttons());
        let mut flat: Vec<String> = b.rows.iter().map(|r| r.text.clone()).collect();
        flat.push(if self.inner.ok_only { "Return - OK".into() } else { "Y - yes   N - no".into() });
        draw_box(out, art, m, font, &b, &flat);
        self.inner.boxed = Some(b);
    }
}

/// `WaitWindow`: "Time passes..." and a row of dots that fills over `seconds`. The caller ends it early when a foe
/// comes near (`interrupt`).
#[derive(Debug, Clone, PartialEq)]
pub struct WaitWindow {
    pub busy: String,
    pub seconds: f64,
    pub elapsed: f64,
    /// `Some(true)` ran to the end, `Some(false)` was cut short.
    pub ended: Option<bool>,
}

impl WaitWindow {
    pub fn new(busy: &str, seconds: f64) -> WaitWindow {
        WaitWindow { busy: busy.into(), seconds: seconds.max(0.01), elapsed: 0.0, ended: None }
    }

    pub fn progress(&self) -> f64 {
        (self.elapsed / self.seconds).min(1.0)
    }

    pub fn extend(&mut self, seconds: f64) {
        if self.ended.is_none() && seconds > 0.0 {
            self.seconds += seconds;
        }
    }

    pub fn dots(&self) -> String {
        ".".repeat(BUSY_DOTS.min((self.progress() * BUSY_DOTS as f64).floor() as usize + 1))
    }

    /// A frame: `interrupt` ends it at once, unfinished.
    pub fn tick(&mut self, dt: f64, interrupt: bool) {
        if self.ended.is_some() {
            return;
        }
        if interrupt {
            self.ended = Some(false);
            return;
        }
        self.elapsed += dt.max(0.0);
        if self.elapsed >= self.seconds {
            self.ended = Some(true);
        }
    }

    pub fn draw(&self, out: &mut Quads, art: Option<&MsgBoxArt>, m: Metrics, font: &Font) {
        let rows = vec![BoxRow::centred(self.busy.clone()), BoxRow::centred(self.dots())];
        let sizing = vec![BoxRow::centred(self.busy.clone()), BoxRow::centred(".".repeat(BUSY_DOTS))];
        let b = layout_sized(font, rows, sizing, 0.0);
        let flat: Vec<String> = b.rows.iter().map(|r| r.text.clone()).collect();
        draw_box(out, art, m, font, &b, &flat);
    }
}

/// `showStaffMessageBox`: a staff member's message, highlighted title, sender and text, with one OK.
pub fn staff_message_box(from: &str, text: &str) -> YesNoBox {
    let mut b = YesNoBox::new(vec![], true);
    b.rows = vec![
        BoxRow { text: "Message from staff".into(), center: true, highlight: true },
        BoxRow::centred(format!("From {from}")),
        BoxRow { text: text.into(), center: false, highlight: false },
    ];
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_field_edits_at_the_caret() {
        let mut b = InputMessageBox::new(vec![], "Name: ", "ab");
        b.key("ArrowLeft", None);
        b.key("KeyX", Some('x'));
        assert_eq!(b.entry_text(), "Name: ax_b");
        b.key("Backspace", None);
        b.key("Delete", None);
        assert_eq!(b.value, "a");
        b.numeric = true;
        b.key("KeyQ", Some('q'));
        b.key("Digit7", Some('&'));
        assert_eq!(b.value, "a7");
        b.max = 2;
        b.key("Digit1", Some('1'));
        assert_eq!(b.key("Enter", None), Some(Reply::Submit("a7".into())));
        assert_eq!(b.key("Enter", None), None);
    }

    #[test]
    fn yes_no_keys() {
        let mut b = YesNoBox::new(vec!["Sure?".into()], false);
        assert_eq!(b.key("KeyQ"), None);
        assert_eq!(b.key("Enter"), Some(Reply::No));
        let mut ok = DecisionBox::new(vec!["Done.".into()], true);
        assert_eq!(ok.key("KeyN"), None);
        assert_eq!(ok.key("Space"), Some(Reply::Yes));
    }

    #[test]
    fn the_wait_fills_its_dots() {
        let mut w = WaitWindow::new("Time passes...", 4.0);
        assert_eq!(w.dots(), ".");
        w.tick(2.0, false);
        assert_eq!(w.dots().len(), 7);
        w.tick(5.0, false);
        assert_eq!((w.dots().len(), w.ended), (BUSY_DOTS, Some(true)));
        let mut c = WaitWindow::new("x", 4.0);
        c.tick(1.0, true);
        assert_eq!(c.ended, Some(false));
    }
}
