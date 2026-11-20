//! DFU's use-magic-item window (src/ui/useMagicItemWindow.js): the usable items (cast-when-used enchantments and potions,
//! filtered by the caller with the item rules) in a DaggerfallListPickerWindow over PICK00I0. Escape or the
//! UseMagicItem key closes it on the key's release. A pick answers [`MagicItemRequest::Use`].
//!
//! The list picker here is the classic one (src/ui/listPicker.js's layout, colours and keys) without the enhanced skin's
//! DOM picker.

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img, Metrics, DEFAULT_TEXT_COLOR};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

use crate::scrollbar::VerticalScrollBar;

pub const NO_ITEM_TO_ACTIVATE_TEXT: &str = "You have no usable magic item";
pub const PICKER_IMG: &str = "PICK00I0.IMG";
pub const PICKER_X: f64 = 60.0;
pub const PICKER_Y: f64 = 36.0;
pub const PICKER_W: f64 = 200.0;
pub const PICKER_H: f64 = 128.0;
pub const LIST: [f64; 4] = [26.0, 27.0, 138.0, 72.0];
pub const PREVIOUS: [f64; 4] = [179.0, 10.0, 9.0, 9.0];
pub const NEXT: [f64; 4] = [179.0, 108.0, 9.0, 9.0];
pub const SCROLL_BAR: [f64; 4] = [181.0, 23.0, 5.0, 82.0];
pub const ROWS_DISPLAYED: usize = 9;
pub const DOUBLE_CLICK_S: f64 = 0.3;
pub const SELECTED_TEXT_COLOR: [f64; 4] = [162.0 / 255.0, 36.0 / 255.0, 12.0 / 255.0, 1.0];
pub const HIGHLIGHTED_TEXT_COLOR: [f64; 4] = [1.0, 130.0 / 255.0, 40.0 / 255.0, 1.0];
pub const HIGHLIGHTED_SELECTED_TEXT_COLOR: [f64; 4] = [254.0 / 255.0, 56.0 / 255.0, 18.0 / 255.0, 1.0];

/// `rowTextColor`.
pub fn row_text_color(selected: bool, highlighted: bool) -> [f64; 4] {
    match (selected, highlighted) {
        (true, true) => HIGHLIGHTED_SELECTED_TEXT_COLOR,
        (true, false) => SELECTED_TEXT_COLOR,
        (false, true) => HIGHLIGHTED_TEXT_COLOR,
        _ => DEFAULT_TEXT_COLOR,
    }
}

fn in_panel([x, y, w, h]: [f64; 4], vx: f64, vy: f64) -> bool {
    vx >= x + PICKER_X && vy >= y + PICKER_Y && vx < x + PICKER_X + w && vy < y + PICKER_Y + h
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerAct {
    Pick(usize),
    Cancel,
}

/// DaggerfallListPickerWindow.
#[derive(Debug, Clone, PartialEq)]
pub struct ListPicker {
    pub items: Vec<String>,
    pub selected: usize,
    pub scroll: usize,
    pub highlighted: Option<usize>,
    pub allow_cancel: bool,
    pub done: bool,
    bar: VerticalScrollBar,
    last_row_click: Option<f64>,
}

impl ListPicker {
    pub fn new(items: Vec<String>, allow_cancel: bool) -> ListPicker {
        let bar =
            VerticalScrollBar::new([PICKER_X + SCROLL_BAR[0], PICKER_Y + SCROLL_BAR[1], SCROLL_BAR[2], SCROLL_BAR[3]]);
        let mut p = ListPicker {
            items,
            selected: 0,
            scroll: 0,
            highlighted: None,
            allow_cancel,
            done: false,
            bar,
            last_row_click: None,
        };
        p.clamp();
        p
    }

    fn clamp(&mut self) {
        self.scroll = self.scroll.min(self.items.len().saturating_sub(ROWS_DISPLAYED));
    }

    fn pick(&mut self, i: usize) -> Option<PickerAct> {
        (i < self.items.len()).then(|| {
            self.done = true;
            PickerAct::Pick(i)
        })
    }

    fn cancel(&mut self) -> Option<PickerAct> {
        self.allow_cancel.then(|| {
            self.done = true;
            PickerAct::Cancel
        })
    }

    fn step(&mut self, dir: i64) {
        let next = self.selected as i64 + dir;
        if next < 0 || next >= self.items.len() as i64 {
            return;
        }
        self.selected = next as usize;
        if self.selected < self.scroll {
            self.scroll = self.selected;
        }
        if self.selected > self.scroll + ROWS_DISPLAYED - 1 {
            self.scroll += 1;
        }
        self.clamp();
    }

    pub fn key(&mut self, code: &str) -> Option<PickerAct> {
        match code {
            "Escape" => return self.cancel(),
            "Enter" => return self.pick(self.selected),
            "ArrowDown" | "KeyN" => self.selected = (self.selected + 1).min(self.items.len().saturating_sub(1)),
            "ArrowUp" | "KeyP" => self.selected = self.selected.saturating_sub(1),
            _ => {}
        }
        if self.selected < self.scroll {
            self.scroll = self.selected;
        }
        if self.selected >= self.scroll + ROWS_DISPLAYED {
            self.scroll = self.selected + 1 - ROWS_DISPLAYED;
        }
        self.clamp();
        let d = code.strip_prefix("Digit").and_then(|d| d.parse::<usize>().ok()).filter(|d| (1..=9).contains(d))?;
        self.pick(self.scroll + d - 1)
    }

    pub fn wheel(&mut self, dir: f64) {
        if dir > 0.0 {
            self.scroll += 1;
        } else if dir < 0.0 {
            self.scroll = self.scroll.saturating_sub(1);
        }
        self.clamp();
    }

    fn row_at(&self, font: &Font, vy: f64) -> Option<usize> {
        let rh = font.fnt.fixed_height as f64 + 1.0;
        let row = ((vy - PICKER_Y - LIST[1]) / rh).floor();
        let i = self.scroll as f64 + row;
        (row >= 0.0 && row < ROWS_DISPLAYED as f64 && i < self.items.len() as f64).then_some(i as usize)
    }

    /// The pointer moved; `held` is the left button (a thumb drag).
    pub fn hover(&mut self, font: &Font, vx: f64, vy: f64, held: bool) {
        self.highlighted = if in_panel(LIST, vx, vy) { self.row_at(font, vy) } else { None };
        self.sync_bar();
        if self.bar.update(held, vy) {
            self.scroll = self.bar.scroll as usize;
            self.clamp();
        }
    }

    fn sync_bar(&mut self) {
        self.bar.total = self.items.len() as i64;
        self.bar.display = ROWS_DISPLAYED as i64;
        if !self.bar.dragging {
            self.bar.set_scroll(self.scroll as i64);
        }
    }

    /// A press at `now` seconds: a second press on a row within 0.3 s picks it; off the panel cancels.
    pub fn click(&mut self, font: &Font, vx: f64, vy: f64, now: f64) -> Option<PickerAct> {
        if in_panel(PREVIOUS, vx, vy) {
            self.step(-1);
            return None;
        }
        if in_panel(NEXT, vx, vy) {
            self.step(1);
            return None;
        }
        self.sync_bar();
        if self.bar.contains(vx, vy) {
            self.bar.press(vx, vy);
            self.scroll = self.bar.scroll as usize;
            self.clamp();
            return None;
        }
        if in_panel(LIST, vx, vy) {
            if let Some(i) = self.row_at(font, vy) {
                let double = self.last_row_click.is_some_and(|t| now - t < DOUBLE_CLICK_S);
                self.selected = i;
                self.last_row_click = Some(now);
                if double {
                    return self.pick(i);
                }
            }
            return None;
        }
        if in_panel([0.0, 0.0, PICKER_W, PICKER_H], vx, vy) {
            return None;
        }
        self.cancel()
    }

    pub fn draw(&mut self, out: &mut Quads, art: Option<Art>, m: Metrics, font: &Font) {
        if let Some(a) = art {
            draw_img(out, a, m, PICKER_X, PICKER_Y);
        }
        self.clamp();
        let rh = font.fnt.fixed_height as f64 + 1.0;
        for (r, label) in self.items.iter().enumerate().skip(self.scroll).take(ROWS_DISPLAYED) {
            let sel = r == self.selected;
            let l = Label {
                color: row_text_color(sel, self.highlighted == Some(r)),
                shadow_offset: if sel { 0.0 } else { 1.0 },
                ..Label::default()
            };
            let y = PICKER_Y + LIST[1] + (r - self.scroll) as f64 * rh;
            shadow_text(out, font, label, m, PICKER_X + LIST[0], y, l);
        }
        self.sync_bar();
        self.bar.draw(out, m);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MagicItemRequest {
    /// Use the usable item at this index (the caller's list order).
    Use(usize),
    Close,
}

/// The window: `None` from [`UseMagicItemWindow::new`] when nothing is usable (the caller says
/// [`NO_ITEM_TO_ACTIVATE_TEXT`]).
#[derive(Debug, Clone, PartialEq)]
pub struct UseMagicItemWindow {
    pub picker: ListPicker,
    close_deferred: bool,
}

impl UseMagicItemWindow {
    /// `names`: the usable items' long names.
    pub fn new(names: Vec<String>) -> Option<UseMagicItemWindow> {
        (!names.is_empty()).then(|| UseMagicItemWindow { picker: ListPicker::new(names, false), close_deferred: false })
    }

    fn act(a: Option<PickerAct>) -> Option<MagicItemRequest> {
        match a? {
            PickerAct::Pick(i) => Some(MagicItemRequest::Use(i)),
            PickerAct::Cancel => Some(MagicItemRequest::Close),
        }
    }

    /// A key's down edge; `closes` is true for Escape or the UseMagicItem binding (the caller reads the bindings).
    pub fn key_down(&mut self, code: &str, closes: bool) -> Option<MagicItemRequest> {
        if closes {
            self.close_deferred = true;
        }
        Self::act(self.picker.key(code))
    }

    /// A key's release: the window closes on the up edge of the key that asked.
    pub fn key_up(&mut self, closes: bool) -> Option<MagicItemRequest> {
        if !self.close_deferred || !closes {
            return None;
        }
        self.close_deferred = false;
        self.picker.done = true;
        Some(MagicItemRequest::Close)
    }

    pub fn click(&mut self, font: &Font, vx: f64, vy: f64, now: f64) -> Option<MagicItemRequest> {
        Self::act(self.picker.click(font, vx, vy, now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picker_keys() {
        let mut p = ListPicker::new((0..12).map(|i| i.to_string()).collect(), false);
        assert_eq!(p.key("Escape"), None); // no cancel
        for _ in 0..9 {
            p.key("ArrowDown");
        }
        assert_eq!((p.selected, p.scroll), (9, 1));
        assert_eq!(p.key("Digit2"), Some(PickerAct::Pick(2)));
        assert!(UseMagicItemWindow::new(vec![]).is_none());
        let mut w = UseMagicItemWindow::new(vec!["Ring".into()]).unwrap();
        assert_eq!(w.key_down("KeyU", true), None);
        assert_eq!(w.key_up(true), Some(MagicItemRequest::Close));
    }
}
