//! A chain of service message boxes, ported from `src/ui/guildServiceWindows.js`'s ServiceFlowWindow (DFU's
//! training, donation and cure boxes) and the box queue of `src/ui/guildServiceWindow.js`: the top box is drawn as the
//! parchment message box; a click-anywhere box, a Yes/No box, a box of other buttons, a box with a field (a pushed
//! DaggerfallInputMessageBox) or a list picker.
//!
//! The rules (prices, training, the donation's checks) are the caller's: each answer is handed back with the box's
//! `id` and the caller pushes what follows ([`ServiceBoxes::advance`]). Departures: the list picker is drawn as the
//! box's own rows with the pick highlighted, not as ListPickerWindow's art; the quest note's grace delay is the
//! caller's.

use crate::msgbox::{
    draw_message_box, fit_box_rows, layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt,
    BOX_FIT_W,
};
use crate::native::Metrics;
use crate::text::{shadow_text, Font, Label};
use crate::Quads;

/// What a box asks for.
#[derive(Debug, Clone, PartialEq)]
pub enum BoxKind {
    /// Any key or click moves on.
    Click,
    YesNo,
    /// Only these buttons answer (`buttonsMulti`); Y and N reach Yes and No.
    Buttons(Vec<MbButton>),
    /// A text field under the rows: its label, digits only, the most characters, the value.
    Field {
        label: String,
        numeric: bool,
        max: usize,
        value: String,
    },
    /// A list to pick from, and the row the pick stands on.
    Picker {
        items: Vec<String>,
        at: usize,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ServiceBox {
    /// The caller's key for this box.
    pub id: u32,
    pub rows: Vec<BoxRow>,
    pub kind: BoxKind,
    /// Escape has its own answer (`onEscape`), not No's.
    pub own_escape: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BoxAnswer {
    Click,
    Yes,
    No,
    Escape,
    Button(MbButton),
    Input(String),
    Pick(usize),
    Cancel,
}

/// A box was answered: the caller acts and calls [`ServiceBoxes::advance`] with what follows.
#[derive(Debug, Clone, PartialEq)]
pub struct Answered {
    pub id: u32,
    pub answer: BoxAnswer,
}

#[derive(Debug, Default)]
pub struct ServiceBoxes {
    pub boxes: Vec<ServiceBox>,
    boxed: Option<BoxLayout>,
}

impl ServiceBoxes {
    pub fn new(boxes: Vec<ServiceBox>) -> Self {
        ServiceBoxes { boxes, boxed: None }
    }

    pub fn top(&self) -> Option<&ServiceBox> {
        self.boxes.first()
    }

    /// Nothing left: the window closes.
    pub fn done(&self) -> bool {
        self.boxes.is_empty()
    }

    /// `_advance`: the top box goes, `next` stands in front of the rest.
    pub fn advance(&mut self, next: Vec<ServiceBox>) {
        if !self.boxes.is_empty() {
            self.boxes.remove(0);
        }
        self.boxes.splice(0..0, next);
    }

    /// `push`: boxes in front of the top (`behind` ones go to the back with [`ServiceBoxes::push_behind`]).
    pub fn push(&mut self, front: Vec<ServiceBox>) {
        self.boxes.splice(0..0, front);
    }

    pub fn push_behind(&mut self, b: ServiceBox) {
        self.boxes.push(b);
    }

    fn answered(&self, answer: BoxAnswer) -> Option<Answered> {
        self.top().map(|t| Answered { id: t.id, answer })
    }

    /// A key's down edge (`e.code`); `typed` is the character it typed, for a field.
    pub fn key_down(&mut self, code: &str, typed: Option<char>) -> Option<Answered> {
        let top = self.boxes.first_mut()?;
        match &mut top.kind {
            BoxKind::Picker { items, at } => match code {
                "ArrowUp" => *at = at.saturating_sub(1),
                "ArrowDown" => *at = (*at + 1).min(items.len().saturating_sub(1)),
                "Enter" | "NumpadEnter" if !items.is_empty() => {
                    let i = *at;
                    return self.answered(BoxAnswer::Pick(i));
                }
                "Escape" => return self.answered(BoxAnswer::Cancel),
                _ => {}
            },
            BoxKind::Field { numeric, max, value, .. } => match code {
                "Enter" | "NumpadEnter" => {
                    let v = value.clone();
                    return self.answered(BoxAnswer::Input(v));
                }
                "Escape" => return self.answered(BoxAnswer::Cancel),
                "Backspace" => {
                    value.pop();
                }
                _ => {
                    if let Some(c) = typed.filter(|c| !c.is_control() && (!*numeric || c.is_ascii_digit())) {
                        if value.chars().count() < *max {
                            value.push(c);
                        }
                    }
                }
            },
            BoxKind::YesNo => {
                return match code {
                    "KeyY" => self.answered(BoxAnswer::Yes),
                    "Escape" if top.own_escape => self.answered(BoxAnswer::Escape),
                    "KeyN" | "Escape" => self.answered(BoxAnswer::No),
                    _ => None,
                };
            }
            BoxKind::Buttons(b) => {
                let hit = match code {
                    "KeyY" => Some(MbButton::Yes),
                    "KeyN" => Some(MbButton::No),
                    _ => None,
                };
                let hit = hit.filter(|h| b.contains(h))?;
                return self.answered(BoxAnswer::Button(hit));
            }
            BoxKind::Click => return self.answered(BoxAnswer::Click),
        }
        None
    }

    /// A press at virtual `(vx, vy)`.
    pub fn click(&mut self, vx: f64, vy: f64) -> Option<Answered> {
        let hit = self.boxed.as_ref().and_then(|b| message_box_hit(b, vx, vy));
        let row = self.boxed.as_ref().and_then(|b| {
            let r = ((vy - b.text_y) / b.row_h).floor();
            (vx >= b.x && vx < b.x + b.w && r >= 0.0).then_some(r as usize)
        });
        let top = self.boxes.first_mut()?;
        match &mut top.kind {
            BoxKind::YesNo => match hit? {
                MbButton::Yes => self.answered(BoxAnswer::Yes),
                MbButton::No => self.answered(BoxAnswer::No),
                _ => None,
            },
            BoxKind::Buttons(b) => {
                let h = hit.filter(|h| b.contains(h))?;
                self.answered(BoxAnswer::Button(h))
            }
            BoxKind::Picker { items, .. } => {
                let i = row?.checked_sub(top.rows.len())?;
                (i < items.len()).then_some(())?;
                self.answered(BoxAnswer::Pick(i))
            }
            BoxKind::Field { .. } => None,
            BoxKind::Click => self.answered(BoxAnswer::Click),
        }
    }

    /// The top box, over whatever the caller drew.
    pub fn draw(&mut self, out: &mut Quads, m: Metrics, font: &Font, boxes: Option<&MsgBoxArt>) {
        self.boxed = None;
        let Some(top) = self.boxes.first() else { return };
        let mut rows = top.rows.clone();
        let buttons: Vec<MbButton> = match &top.kind {
            BoxKind::YesNo => vec![MbButton::Yes, MbButton::No],
            BoxKind::Buttons(b) => b.clone(),
            BoxKind::Field { label, value, .. } => {
                rows.push(BoxRow { text: format!("{label}{value}_"), center: false, highlight: false });
                vec![]
            }
            BoxKind::Picker { items, at } => {
                rows.extend(items.iter().enumerate().map(|(i, t)| BoxRow {
                    text: t.clone(),
                    center: true,
                    highlight: i == *at,
                }));
                vec![]
            }
            BoxKind::Click => vec![],
        };
        let picker = matches!(top.kind, BoxKind::Picker { .. });
        let rows = if picker { rows } else { fit_box_rows(font, rows, BOX_FIT_W) };
        let b = layout_message_box(font, rows, &buttons);
        match boxes {
            Some(art) => draw_message_box(out, art, m, font, &b, None, crate::msgbox::DEFAULT_HIGHLIGHT_COLOR),
            None => {
                for (i, r) in b.rows.iter().enumerate() {
                    shadow_text(out, font, &r.text, m, 20.0, 20.0 + i as f64 * b.row_h, Label::default());
                }
            }
        }
        self.boxed = Some(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bx(id: u32, kind: BoxKind) -> ServiceBox {
        ServiceBox { id, rows: vec![BoxRow::centred("Train?")], kind, own_escape: false }
    }

    #[test]
    fn answers_carry_the_box_and_the_chain_advances() {
        let mut s = ServiceBoxes::new(vec![bx(1, BoxKind::YesNo), bx(2, BoxKind::Click)]);
        assert_eq!(s.key_down("KeyQ", None), None);
        assert_eq!(s.key_down("Escape", None), Some(Answered { id: 1, answer: BoxAnswer::No }));
        s.advance(vec![bx(7, BoxKind::Buttons(vec![MbButton::Ok]))]);
        assert_eq!(s.top().unwrap().id, 7);
        assert_eq!(s.key_down("KeyY", None), None); // Yes is not among its buttons
        s.advance(vec![]);
        assert_eq!(s.key_down("Space", None), Some(Answered { id: 2, answer: BoxAnswer::Click }));
        s.advance(vec![]);
        assert!(s.done());
    }

    #[test]
    fn a_field_takes_digits_up_to_its_most() {
        let field =
            BoxKind::Field { label: "Donate how much money : ".into(), numeric: true, max: 3, value: "1".into() };
        let mut s = ServiceBoxes::new(vec![bx(3, field)]);
        for (code, ch) in [("KeyA", 'a'), ("Digit2", '2'), ("Digit5", '5'), ("Digit9", '9')] {
            assert_eq!(s.key_down(code, Some(ch)), None);
        }
        assert_eq!(s.key_down("Backspace", None), None);
        assert_eq!(s.key_down("Enter", None), Some(Answered { id: 3, answer: BoxAnswer::Input("12".into()) }));
    }

    #[test]
    fn a_picker_steps_and_picks() {
        let picker = BoxKind::Picker { items: vec!["Axe".into(), "Archery".into()], at: 0 };
        let mut s = ServiceBoxes::new(vec![bx(4, picker)]);
        s.key_down("ArrowDown", None);
        s.key_down("ArrowDown", None);
        assert_eq!(s.key_down("Enter", None), Some(Answered { id: 4, answer: BoxAnswer::Pick(1) }));
        assert_eq!(s.key_down("Escape", None), Some(Answered { id: 4, answer: BoxAnswer::Cancel }));
    }
}
