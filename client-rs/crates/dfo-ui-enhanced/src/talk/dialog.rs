//! The decision box and the keyed menu, ported from `src/ui/enhanced/enhancedDialog.js` (layout from
//! `src/ui/enhanced/enhancedDialogStyle.js` DIALOG_CSS).
//!
//! A box with buttons (`MessageBox`) and a keyed menu (`choice_sheet`) share one window: centred rows over a footer of
//! presses, each press with its key cap. The window behind still decides: a press answers the button's number or the
//! option's key code, never what it means.
//!
//! Departures: the JS replays a press onto the classic button's own canvas spot; here the press goes out as a
//! request and the app hands it to the owning window. The draw watchdog and the box signature are the app's frame
//! loop's concern (a sheet is built each frame). The JS draws this only under Enhanced Plus; under plain Enhanced
//! the same window is drawn in the plain paint.

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::common::{act, act_w, ink_of, modal, wrap_centred};

/// `BUTTON_LABELS`: MessageBoxButtons in words, by number.
pub const BUTTON_LABELS: [&str; 22] = [
    "Accept",
    "Reject",
    "Cancel",
    "Yes",
    "No",
    "OK",
    "Male",
    "Female",
    "Add",
    "Delete",
    "Edit",
    "Counter",
    "12 Months",
    "36 Months",
    "Copy",
    "Guilty",
    "Not Guilty",
    "Debate",
    "Lie",
    "Anchor",
    "Teleport",
    "5 Days",
];

/// `BUTTON_LABELS[n]`.
pub fn button_label(n: u8) -> Option<&'static str> {
    BUTTON_LABELS.get(n as usize).copied()
}

/// `BUTTON_KEYS`: the key a window already answers to, shown on its button.
pub fn button_key(n: u8) -> Option<&'static str> {
    match n {
        3 => Some("Y"),
        4 => Some("N"),
        _ => None,
    }
}

/// `PRIMARY_BUTTONS`: the answers that go ahead, drawn in brass.
pub fn is_primary(n: u8) -> bool {
    matches!(n, 0 | 3 | 5)
}

/// `DIALOG_WATCHDOG_MS`.
pub const DIALOG_WATCHDOG_MS: u32 = 150;

/// One line of a box: plain words, or cells side by side.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DialogRow {
    pub text: String,
    pub cells: Vec<String>,
    pub highlight: bool,
}

impl DialogRow {
    pub fn line(text: impl Into<String>) -> DialogRow {
        DialogRow { text: text.into(), ..DialogRow::default() }
    }
}

/// A `src/ui/messageBox.js` layout as the dialog reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MessageBox {
    pub rows: Vec<DialogRow>,
    /// MessageBoxButtons numbers, in order.
    pub buttons: Vec<u8>,
    /// The box carries a painting (it stays classic).
    pub image: bool,
}

/// `dialogFits`: drawn here only when every button has words and the box carries no painting.
pub fn dialog_fits(b: &MessageBox) -> bool {
    !b.buttons.is_empty() && !b.image && b.buttons.iter().all(|&n| button_label(n).is_some())
}

/// `choiceLabel`: "Y - yes" is key Y, label Yes; a label with no key prefix keeps its words, first letter raised.
pub fn choice_label(text: &str) -> (Option<String>, String) {
    fn word(t: &str) -> String {
        let mut cs = t.chars();
        cs.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + cs.as_str())
    }
    let t = text.trim_start();
    if let Some((k, rest)) = t.split_once(' ') {
        let rest_t = rest.trim_start();
        let k_ok = (1..=5).contains(&k.len()) && k.chars().all(|ch| ch.is_ascii_alphanumeric());
        if k_ok && rest_t.starts_with('-') {
            let after = &rest_t[1..];
            if after.starts_with(char::is_whitespace) && !after.trim_start().is_empty() {
                return (Some(k.to_string()), word(after.trim_start()));
            }
        }
    }
    (None, word(text))
}

/// One option of a keyed menu: the key code its press sends, and its label (none: a key only, no button).
#[derive(Debug, Clone, PartialEq)]
pub struct ChoiceOption {
    pub code: String,
    pub label: Option<String>,
}

/// What a press answers.
#[derive(Debug, Clone, PartialEq)]
pub enum DialogRequest {
    /// A box's button, by MessageBoxButtons number (the owning window's `messageBoxHit` answers it).
    Button(u8),
    /// A keyed menu's option, by key code (the owning ChoiceWindow's `input(code)`).
    Choice(String),
}

struct Press {
    key: Option<String>,
    label: String,
    primary: bool,
    req: DialogRequest,
}

fn window(v: &View, rows: &[DialogRow], presses: &[Press], live: bool) -> Sheet<DialogRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    let max_w = 560f64.min(v.w * 0.92);
    let min_w = 340f64.min(v.w * 0.92);
    let lh = v.measure.line_h(Face::Body) * 1.2;
    let widths: Vec<f64> = presses.iter().map(|p| act_w(v, p.key.as_deref(), &p.label)).collect();
    let words = |r: &DialogRow| if r.cells.is_empty() { r.text.clone() } else { r.cells.join("   ") };
    let text_w = rows.iter().map(|r| v.measure.width(Face::Body, &words(r))).fold(0.0, f64::max);
    let acts_w = dfo_js::sum(widths.iter().copied()) + 12.0 * widths.len().saturating_sub(1) as f64 + 40.0;
    let w = (text_w + 56.0).max(acts_w).clamp(min_w, max_w);
    let inner = w - 56.0;
    let lines: Vec<Vec<String>> = rows.iter().map(|r| v.measure.wrap(Face::Body, &words(r), inner)).collect();
    let body_h = 40.0 + dfo_js::sum(lines.iter().map(|l| l.len().max(1) as f64 * lh));
    let (_, acts_h) = wrap_centred(&widths, w - 40.0, 12.0, 44.0, 0.0, 0.0);
    let h = body_h + 26.0 + acts_h;
    let win = modal(v, &mut s, w, h);
    let mut y = win.y + 22.0;
    for (row, ls) in rows.iter().zip(&lines) {
        let ink = if row.highlight { ink_of(v, "rgb(219,130,40)") } else { k.body() };
        for l in ls.iter().chain(ls.is_empty().then(String::new).iter()) {
            s.text(win.x + win.w / 2.0, y, l.clone(), Face::Body, ink, Align::Centre);
            y += lh;
        }
    }
    let (foot, _) = win.cut_bottom(acts_h + 26.0);
    s.boxed(foot, Role::Footer, Look::REST);
    let (at, _) = wrap_centred(&widths, w - 40.0, 12.0, 44.0, win.x + win.w / 2.0, foot.y + 12.0);
    for ((p, (x, y)), bw) in presses.iter().zip(at).zip(&widths) {
        let r = Rect::new(x, y, *bw, 44.0);
        act(v, &mut s, r, p.key.as_deref(), &p.label, p.primary, Look::REST, p.req.clone());
    }
    if !live {
        // a menu another window covers is painted and takes no pointer
        s.items.retain(|i| !matches!(i, crate::sheet::Item::Hit { .. }));
    }
    s
}

/// The decision box: `b`'s rows over its buttons.
pub fn sheet(v: &View, b: &MessageBox) -> Sheet<DialogRequest> {
    let presses: Vec<Press> = b
        .buttons
        .iter()
        .filter_map(|&n| {
            Some(Press {
                key: button_key(n).map(String::from),
                label: button_label(n)?.to_string(),
                primary: is_primary(n),
                req: DialogRequest::Button(n),
            })
        })
        .collect();
    window(v, &b.rows, &presses, true)
}

/// The keyed menu (`drawEnhancedChoice`): `lines` over a press per labelled option. `covered`: another window
/// stands over its owner, so it is painted and answers nothing.
pub fn choice_sheet(v: &View, lines: &[String], options: &[ChoiceOption], covered: bool) -> Sheet<DialogRequest> {
    let rows: Vec<DialogRow> = lines.iter().map(DialogRow::line).collect();
    let presses: Vec<Press> = options
        .iter()
        .filter_map(|o| {
            let (key, label) = choice_label(o.label.as_deref()?);
            Some(Press { key, label, primary: o.code == "KeyY", req: DialogRequest::Choice(o.code.clone()) })
        })
        .collect();
    window(v, &rows, &presses, !covered)
}

/// The box's keys: Y and N answer the buttons that show them.
pub fn key(code: &str, b: &MessageBox) -> Option<DialogRequest> {
    let n = match code {
        "KeyY" => 3,
        "KeyN" => 4,
        _ => return None,
    };
    b.buttons.contains(&n).then_some(DialogRequest::Button(n))
}

/// A keyed menu's keys: every option's own code, labelled or not.
pub fn choice_key(code: &str, options: &[ChoiceOption]) -> Option<DialogRequest> {
    options.iter().any(|o| o.code == code).then(|| DialogRequest::Choice(code.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};

    fn yes_no() -> MessageBox {
        MessageBox {
            rows: vec![DialogRow::line("Overwrite this save?"), DialogRow::line("")],
            buttons: vec![3, 4],
            image: false,
        }
    }

    #[test]
    fn presses_answer_their_button_and_stay_inside() {
        for v in views() {
            let s = sheet(&v, &yes_no());
            let hits = s.hits();
            assert_eq!(hits.len(), 2);
            assert_eq!(hits[0].1, DialogRequest::Button(3));
            let r = hits[1].0;
            assert_eq!(s.hit_at(r.x + 2.0, r.y + 2.0), Some(DialogRequest::Button(4)));
            assert!(inside(&v, &s));
        }
    }

    #[test]
    fn a_covered_menu_takes_no_press() {
        let v = &views()[0];
        let opts = vec![
            ChoiceOption { code: "KeyY".into(), label: Some("Y - yes".into()) },
            ChoiceOption { code: "KeyN".into(), label: Some("N - no".into()) },
            ChoiceOption { code: "Escape".into(), label: None },
        ];
        assert_eq!(choice_sheet(v, &["Plead guilty?".into()], &opts, false).hits().len(), 2);
        assert!(choice_sheet(v, &["Plead guilty?".into()], &opts, true).hits().is_empty());
        assert_eq!(choice_key("Escape", &opts), Some(DialogRequest::Choice("Escape".into())));
    }

    #[test]
    fn labels_and_fit() {
        assert_eq!(choice_label("Y - yes"), (Some("Y".into()), "Yes".into()));
        assert_eq!(choice_label("Invite to party"), (None, "Invite to party".into()));
        assert!(dialog_fits(&yes_no()));
        assert!(!dialog_fits(&MessageBox { buttons: vec![40], ..yes_no() }));
        assert_eq!(key("KeyN", &yes_no()), Some(DialogRequest::Button(4)));
    }
}
