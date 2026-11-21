//! The enhanced list, ported from `src/ui/enhanced/enhancedPicker.js` (layout from PORT_CSS's `.pick-*` rules over
//! DIALOG_CSS's shell): DaggerfallListPickerWindow as a window of its own, every row in one column, the chosen one
//! marked, the first nine numbered, and Cancel when the owner allows it.
//!
//! Departures: the JS replays a pick as the classic double-click on that row (after scrolling the classic list to
//! it) and Cancel as a click outside the classic panel; here both go out as requests and the app hands them to the
//! owner. The DOM column scrolls itself; here it starts at `first` and `sheet` keeps the selection in sight. The
//! row mark (`◆`) is a brass diamond.

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::common::{act, act_w, diamond, ink_of, modal, GOLD, QUIET};
use crate::tones::c;

/// `PICKER_WATCHDOG_MS`.
pub const PICKER_WATCHDOG_MS: u32 = 150;

/// What the classic ListPickerWindow shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PickerData {
    pub items: Vec<String>,
    /// The classic selection (the keys move it), or -1.
    pub selected: i32,
    pub allow_cancel: bool,
    /// The first row the column shows.
    pub first: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PickerRequest {
    /// Use row `i` (the classic double-click on it).
    Pick(usize),
    /// Move the classic selection (the arrows).
    Select(usize),
    /// Esc or the Cancel press: the classic click outside the panel.
    Cancel,
}

const ROW_H: f64 = 38.0;

/// The rows that fit and the first one shown, with the selection kept in sight.
pub fn visible(d: &PickerData, fit: usize) -> (usize, usize) {
    let fit = fit.max(1);
    let mut first = d.first.min(d.items.len().saturating_sub(fit));
    if d.selected >= 0 {
        let s = d.selected as usize;
        if s < first {
            first = s;
        } else if s >= first + fit {
            first = s + 1 - fit;
        }
    }
    (first, fit.min(d.items.len()))
}

pub fn sheet(v: &View, d: &PickerData) -> Sheet<PickerRequest> {
    let mut s = Sheet::new();
    let foot_h = if d.allow_cancel { 70.0 } else { 0.0 };
    let max_h = (v.h * 0.8).min(640.0);
    let fit = ((max_h - foot_h - 16.0) / ROW_H).floor().max(1.0) as usize;
    let (first, n) = visible(d, fit);
    let h = n as f64 * ROW_H + 16.0 + foot_h;
    let win = modal(v, &mut s, 460.0, h);
    let (list, foot) = win.cut_top(h - foot_h);
    let k = v.kit();
    for (row_i, i) in (first..first + n).enumerate() {
        let r = Rect::new(list.x + 6.0, list.y + 8.0 + row_i as f64 * ROW_H, list.w - 12.0, ROW_H);
        let lit = d.selected == i as i32 || r.contains(v.pointer.x, v.pointer.y);
        if lit {
            diamond(&mut s, r.x + 16.0, r.y + ROW_H / 2.0, 8.0, c(GOLD));
        }
        let ink = if lit { k.gold() } else { k.body() };
        let ty = (r.y + (ROW_H - v.measure.line_h(Face::Body)) / 2.0 + 2.0).floor();
        s.text(r.x + 30.0, ty, d.items[i].clone(), Face::Body, ink, Align::Left);
        if i < 9 {
            let ny = (r.y + (ROW_H - v.measure.line_h(Face::Small)) / 2.0).floor();
            s.text(r.right() - 12.0, ny, (i + 1).to_string(), Face::Small, ink_of(v, QUIET), Align::Right);
        }
        s.hit(r, PickerRequest::Pick(i));
    }
    if d.allow_cancel {
        s.boxed(foot, Role::Footer, Look::REST);
        let w = act_w(v, Some("Esc"), "Cancel");
        let r = Rect::new((foot.x + (foot.w - w) / 2.0).floor(), foot.y + 12.0, w, 44.0);
        act(v, &mut s, r, Some("Esc"), "Cancel", false, Look::REST, PickerRequest::Cancel);
    }
    s
}

/// The owner's keys, as the classic list answers them: arrows move, Enter uses, Esc cancels, 1-9 pick.
pub fn key(code: &str, d: &PickerData) -> Option<PickerRequest> {
    let n = d.items.len();
    if n == 0 {
        return (code == "Escape" && d.allow_cancel).then_some(PickerRequest::Cancel);
    }
    let cur = d.selected.max(-1);
    match code {
        "ArrowDown" => Some(PickerRequest::Select(((cur + 1) as usize).min(n - 1))),
        "ArrowUp" => Some(PickerRequest::Select((cur - 1).max(0) as usize)),
        "Enter" | "NumpadEnter" if cur >= 0 => Some(PickerRequest::Pick(cur as usize)),
        "Escape" if d.allow_cancel => Some(PickerRequest::Cancel),
        _ => {
            let digit = code.strip_prefix("Digit").or_else(|| code.strip_prefix("Numpad"))?;
            let i = digit.parse::<usize>().ok().filter(|&i| (1..=9).contains(&i))? - 1;
            (i < n).then_some(PickerRequest::Pick(i))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};

    fn data(n: usize, sel: i32) -> PickerData {
        PickerData {
            items: (0..n).map(|i| format!("Skill {i}")).collect(),
            selected: sel,
            allow_cancel: true,
            first: 0,
        }
    }

    #[test]
    fn rows_pick_and_the_selection_stays_in_sight() {
        for v in views() {
            let d = data(40, 30);
            let s = sheet(&v, &d);
            assert!(inside(&v, &s));
            assert!(s.hits().iter().any(|(_, r)| *r == PickerRequest::Pick(30)));
            assert!(s.hits().iter().any(|(_, r)| *r == PickerRequest::Cancel));
        }
        let s = sheet(&views()[0], &PickerData { allow_cancel: false, ..data(3, -1) });
        assert_eq!(s.hits().len(), 3);
        assert_eq!(key("Digit2", &data(3, -1)), Some(PickerRequest::Pick(1)));
        assert_eq!(key("ArrowDown", &data(3, 2)), Some(PickerRequest::Select(2)));
        assert_eq!(key("Escape", &PickerData { allow_cancel: false, ..data(3, 0) }), None);
    }
}
