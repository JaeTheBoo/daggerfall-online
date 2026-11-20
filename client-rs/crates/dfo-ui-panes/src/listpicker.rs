//! DFU's list picker (`src/ui/listPicker.js`, DaggerfallListPickerWindow) on PICK00I0.IMG: the generic "choose one of
//! these" popup (guild training, the spell and item makers' effect lists, the teleport list), with its rows' colours,
//! the previous / next arrows, the scroll bar and its thumb (`src/ui/verticalScrollBar.js`), the keys, the wheel and
//! the double click. The items and what a pick means are the caller's: a pick or a cancel comes back as a
//! [`PickerAnswer`].
//!
//! Under Enhanced Plus the JS draws the list as its own DOM window (src/ui/enhanced/enhancedPicker.js); that face is not here.

use dfo_ui::hud::Art;
use dfo_ui::inventory::draw_thumb;
use dfo_ui::native::{
    draw_backdrop, draw_img, native_metrics, Metrics, BLACK, DEFAULT_SHADOW_COLOR, DEFAULT_TEXT_COLOR,
};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

pub const PICKER_IMG: &str = "PICK00I0.IMG";
pub const PICKER_W: f64 = 200.0;
pub const PICKER_H: f64 = 128.0;
pub const PICKER_X: f64 = 60.0;
pub const PICKER_Y: f64 = 36.0;
pub const LIST: [f64; 4] = [26.0, 27.0, 138.0, 72.0];
pub const PREVIOUS: [f64; 4] = [179.0, 10.0, 9.0, 9.0];
pub const NEXT: [f64; 4] = [179.0, 108.0, 9.0, 9.0];
pub const SCROLL_BAR: [f64; 4] = [181.0, 23.0, 5.0, 82.0];
pub const ROWS_DISPLAYED: usize = 9;
pub const ROW_SPACING: f64 = 1.0;
/// The SmallFont (FONT0002) pickers' rows.
pub const SMALL_FONT_PICKER_ROWS: usize = 12;
/// `DOUBLE_CLICK_DELAY_MS` (src/ui/chargenArt.js).
pub const DOUBLE_CLICK_MS: f64 = 300.0;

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

/// `clampScrollIndex`.
pub fn clamp_scroll(v: i64, total: usize, display: usize) -> usize {
    v.clamp(0, total.saturating_sub(display) as i64) as usize
}

/// `thumbSpan`: the thumb's `(y, h)` bar-local, none when the list fits.
pub fn thumb_span(bar_h: f64, total: usize, display: usize, scroll: usize) -> Option<(f64, f64)> {
    if total <= display {
        return None;
    }
    let h = (bar_h * display as f64 / total as f64).max(10.0);
    Some((scroll as f64 * (bar_h - h) / (total - display) as f64, h))
}

/// `VerticalScrollBar`'s press and drag over one bar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScrollBar {
    pub rect: [f64; 4],
    pub dragging: bool,
    start_y: f64,
    start_index: usize,
}

impl ScrollBar {
    pub fn contains(&self, x: f64, y: f64) -> bool {
        in_rect(self.rect, x, y)
    }

    /// A press: on the thumb starts a drag; above or below it pages by `display` (`scrollBarClick`).
    pub fn press(&mut self, y: f64, scroll: usize, total: usize, display: usize) -> usize {
        let local = y - self.rect[1];
        let span = thumb_span(self.rect[3], total, display, scroll);
        if let Some((sy, sh)) = span {
            if local >= sy && local <= sy + sh {
                self.dragging = true;
                self.start_y = local;
                self.start_index = scroll;
                return scroll;
            }
        }
        let (lo, hi) = span.map_or((0.0, 0.0), |(sy, sh)| (sy, sy + sh));
        let to = if local < lo {
            scroll as i64 - display as i64
        } else if local > hi {
            (scroll + display) as i64
        } else {
            scroll as i64
        };
        clamp_scroll(to, total, display)
    }

    /// The pointer moved with the button `held`: a drag's new index (`dragScrollIndex`), or none.
    pub fn drag(&mut self, held: bool, y: f64, total: usize, display: usize) -> Option<usize> {
        if !held {
            self.dragging = false;
            return None;
        }
        if !self.dragging || total == 0 {
            return None;
        }
        let units = ((y - self.rect[1]) - self.start_y) / (self.rect[3] / total as f64);
        Some(clamp_scroll(self.start_index as i64 + units.trunc() as i64, total, display))
    }
}

/// What the picker answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerAnswer {
    Pick(usize),
    Cancel,
}

fn in_rect([x, y, w, h]: [f64; 4], px: f64, py: f64) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

fn in_panel(r: [f64; 4], x: f64, y: f64) -> bool {
    in_rect([r[0] + PICKER_X, r[1] + PICKER_Y, r[2], r[3]], x, y)
}

/// The picker's state.
#[derive(Debug, Clone, PartialEq)]
pub struct ListPicker {
    pub items: Vec<String>,
    pub selected: usize,
    pub highlighted: Option<usize>,
    pub scroll: usize,
    pub rows: usize,
    pub allow_cancel: bool,
    /// The black menu backdrop under it (`backdrop: 'menu'`), or nothing.
    pub backdrop: bool,
    /// The font's FixedHeight (6 for FONT0003), for the rows' pitch.
    pub font_h: f64,
    pub bar: ScrollBar,
    last_row_click: Option<f64>,
}

impl ListPicker {
    pub fn new(items: Vec<String>, selected: usize) -> ListPicker {
        let n = items.len();
        let mut p = ListPicker {
            items,
            selected: selected.min(n.saturating_sub(1)),
            highlighted: None,
            scroll: 0,
            rows: ROWS_DISPLAYED,
            allow_cancel: true,
            backdrop: true,
            font_h: 6.0,
            bar: ScrollBar {
                rect: [PICKER_X + SCROLL_BAR[0], PICKER_Y + SCROLL_BAR[1], SCROLL_BAR[2], SCROLL_BAR[3]],
                ..ScrollBar::default()
            },
            last_row_click: None,
        };
        p.scroll = p.clamp(p.selected as i64);
        p
    }

    fn clamp(&self, v: i64) -> usize {
        clamp_scroll(v, self.items.len(), self.rows)
    }

    fn row_h(&self) -> f64 {
        self.font_h + ROW_SPACING
    }

    fn cancel(&self) -> Option<PickerAnswer> {
        self.allow_cancel.then_some(PickerAnswer::Cancel)
    }

    fn pick(&self, i: usize) -> Option<PickerAnswer> {
        (i < self.items.len()).then_some(PickerAnswer::Pick(i))
    }

    /// `_select(dir)`: the arrows, refused at the ends.
    fn step(&mut self, dir: i64) {
        let next = self.selected as i64 + dir;
        if next < 0 || next >= self.items.len() as i64 {
            return;
        }
        self.selected = next as usize;
        if dir < 0 && self.selected < self.scroll {
            self.scroll = self.selected;
        }
        if dir > 0 && self.selected > self.scroll + self.rows - 1 {
            self.scroll += 1;
        }
        self.scroll = self.clamp(self.scroll as i64);
    }

    pub fn key(&mut self, code: &str) -> Option<PickerAnswer> {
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
        if self.selected >= self.scroll + self.rows {
            self.scroll = self.selected + 1 - self.rows;
        }
        self.scroll = self.clamp(self.scroll as i64);
        let d = code.strip_prefix("Digit").and_then(|d| d.parse::<usize>().ok()).filter(|d| (1..=9).contains(d))?;
        self.pick(self.scroll + d - 1)
    }

    pub fn wheel(&mut self, dir: f64) {
        if dir != 0.0 {
            self.scroll = self.clamp(self.scroll as i64 + dir.signum() as i64);
        }
    }

    /// The pointer at native `(vx, vy)`, the left button `held`: the row under it lights; a held thumb drags.
    pub fn hover(&mut self, vx: f64, vy: f64, held: bool) {
        self.highlighted = None;
        if !self.items.is_empty() && in_panel(LIST, vx, vy) {
            let i = self.scroll as i64 + ((vy - PICKER_Y - LIST[1]) / self.row_h()).floor() as i64;
            if i >= 0 && (i as usize) < self.items.len() {
                self.highlighted = Some(i as usize);
            }
        }
        if let Some(s) = self.bar.drag(held, vy, self.items.len(), self.rows) {
            self.scroll = s;
        }
    }

    /// A click at native `(vx, vy)`, `now_ms` the clock (a second click on a row within 300 ms picks it).
    pub fn click(&mut self, vx: f64, vy: f64, now_ms: f64) -> Option<PickerAnswer> {
        if in_panel(PREVIOUS, vx, vy) {
            self.step(-1);
            return None;
        }
        if in_panel(NEXT, vx, vy) {
            self.step(1);
            return None;
        }
        if self.bar.contains(vx, vy) {
            self.scroll = self.bar.press(vy, self.scroll, self.items.len(), self.rows);
            return None;
        }
        if in_panel(LIST, vx, vy) {
            let row = ((vy - PICKER_Y - LIST[1]) / self.row_h()).floor() as usize;
            let i = self.scroll + row;
            if row < self.rows && i < self.items.len() {
                let double = self.last_row_click.is_some_and(|t| now_ms - t < DOUBLE_CLICK_MS);
                self.selected = i;
                self.last_row_click = Some(now_ms);
                if double {
                    return self.pick(i);
                }
            }
            return None;
        }
        if in_rect([PICKER_X, PICKER_Y, PICKER_W, PICKER_H], vx, vy) {
            return None;
        }
        self.cancel()
    }

    /// The backdrop, PICK00I0, the rows and the thumb.
    pub fn draw(&mut self, out: &mut Quads, width: f64, height: f64, art: Art, font: &Font) -> Metrics {
        let m = native_metrics(width, height);
        if self.backdrop {
            draw_backdrop(out, width, height, BLACK);
        }
        draw_img(out, art, m, PICKER_X, PICKER_Y);
        self.font_h = font.fnt.fixed_height as f64;
        self.scroll = self.clamp(self.scroll as i64);
        let rh = self.row_h();
        for (r, label) in self.items.iter().enumerate().skip(self.scroll).take(self.rows) {
            let selected = r == self.selected;
            let l = Label {
                color: row_text_color(selected, self.highlighted == Some(r)),
                shadow: DEFAULT_SHADOW_COLOR,
                shadow_offset: if selected { 0.0 } else { 1.0 },
                ..Label::default()
            };
            let y = PICKER_Y + LIST[1] + (r - self.scroll) as f64 * rh;
            shadow_text(out, font, label, m, PICKER_X + LIST[0], y, l);
        }
        draw_thumb(out, m, self.bar.rect, thumb_span(self.bar.rect[3], self.items.len(), self.rows, self.scroll));
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picker(n: usize) -> ListPicker {
        ListPicker::new((0..n).map(|i| format!("Row {i}")).collect(), 0)
    }

    #[test]
    fn keys_scroll_and_pick() {
        let mut p = picker(20);
        for _ in 0..10 {
            p.key("ArrowDown");
        }
        assert_eq!((p.selected, p.scroll), (10, 2));
        assert_eq!(p.key("Digit3"), Some(PickerAnswer::Pick(4)));
        assert_eq!(p.key("Enter"), Some(PickerAnswer::Pick(10)));
        p.allow_cancel = false;
        assert_eq!(p.key("Escape"), None);
        p.wheel(100.0);
        assert_eq!(p.scroll, 3);
    }

    #[test]
    fn clicks_select_double_click_picks_and_outside_cancels() {
        let mut p = picker(3);
        let (x, y) = (PICKER_X + LIST[0] + 2.0, PICKER_Y + LIST[1] + 7.0 + 1.0);
        assert_eq!(p.click(x, y, 0.0), None);
        assert_eq!(p.selected, 1);
        assert_eq!(p.click(x, y, 200.0), Some(PickerAnswer::Pick(1)));
        assert_eq!(p.click(x, y, 1000.0), None, "a slow second click only selects");
        assert_eq!(p.click(5.0, 5.0, 0.0), Some(PickerAnswer::Cancel));
        assert_eq!(p.click(PICKER_X + 5.0, PICKER_Y + 5.0, 0.0), None, "the panel itself swallows");
        let mut long = picker(30);
        let bar = long.bar.rect;
        long.click(bar[0] + 1.0, bar[1] + bar[3] - 1.0, 0.0);
        assert_eq!(long.scroll, 9, "below the thumb pages by the rows shown");
        assert_eq!(thumb_span(82.0, 30, 9, 0).map(|(y, h)| (y, (h * 100.0).round())), Some((0.0, 2460.0)));
    }
}
