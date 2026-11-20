//! DFU's VerticalScrollBar (src/ui/verticalScrollBar.js): the thumb's span, a click on the rail pages, a drag moves by whole
//! units. Drawn with dfo-ui's `inventory::draw_thumb`, the same 5-column greys.

use dfo_ui::inventory::draw_thumb;
use dfo_ui::native::Metrics;
use dfo_ui::Quads;

pub const THUMB_MIN_H: f64 = 10.0;

/// `clampScrollIndex`: `value` kept in `0..=total-display`.
pub fn clamp_scroll_index(value: i64, total: i64, display: i64) -> i64 {
    value.clamp(0, (total - display).max(0))
}

/// `thumbSpan`: the thumb's `(y, h)` bar-local, none when everything fits.
pub fn thumb_span(bar_h: f64, total: i64, display: i64, scroll: i64) -> Option<(f64, f64)> {
    if total <= display {
        return None;
    }
    let h = (bar_h * (display as f64 / total as f64)).max(THUMB_MIN_H);
    Some(((scroll as f64 * (bar_h - h)) / (total - display) as f64, h))
}

/// `scrollBarClick`: a press above the thumb pages up, below it pages down.
pub fn scroll_bar_click(local_y: f64, span: Option<(f64, f64)>, scroll: i64, total: i64, display: i64) -> i64 {
    let (lo, hi) = span.map_or((0.0, 0.0), |(y, h)| (y, y + h));
    let next = if local_y < lo {
        scroll - display
    } else if local_y > hi {
        scroll + display
    } else {
        scroll
    };
    clamp_scroll_index(next, total, display)
}

/// `dragScrollIndex`: whole units moved since the drag began.
pub fn drag_scroll_index(local_y: f64, start_y: f64, start: i64, bar_h: f64, total: i64, display: i64) -> i64 {
    let moved = (local_y - start_y) / (bar_h / total as f64);
    clamp_scroll_index(start + moved.trunc() as i64, total, display)
}

/// The bar's state. Each method answers whether the index moved, in place of the JS's `onScroll`.
#[derive(Debug, Clone, PartialEq)]
pub struct VerticalScrollBar {
    pub rect: [f64; 4],
    pub total: i64,
    pub display: i64,
    pub scroll: i64,
    pub dragging: bool,
    drag_start_y: f64,
    drag_start: i64,
}

impl Default for VerticalScrollBar {
    fn default() -> Self {
        VerticalScrollBar::new([0.0, 0.0, 5.0, 82.0])
    }
}

impl VerticalScrollBar {
    pub fn new(rect: [f64; 4]) -> VerticalScrollBar {
        VerticalScrollBar { rect, total: 0, display: 0, scroll: 0, dragging: false, drag_start_y: 0.0, drag_start: 0 }
    }

    pub fn reset(&mut self, display: i64, total: i64, scroll: i64) {
        (self.display, self.total, self.scroll) = (display, total, scroll);
    }

    /// `setScrollIndex`: clamps; true when it moved.
    pub fn set_scroll(&mut self, value: i64) -> bool {
        let next = clamp_scroll_index(value, self.total, self.display);
        let moved = next != self.scroll;
        self.scroll = next;
        moved
    }

    pub fn thumb_span(&self) -> Option<(f64, f64)> {
        thumb_span(self.rect[3], self.total, self.display, self.scroll)
    }

    pub fn contains(&self, x: f64, y: f64) -> bool {
        let [rx, ry, rw, rh] = self.rect;
        x >= rx && y >= ry && x < rx + rw && y < ry + rh
    }

    /// A press in virtual pixels: `None` off the bar, else whether the index moved (a press on the thumb starts a drag).
    pub fn press(&mut self, x: f64, y: f64) -> Option<bool> {
        if !self.contains(x, y) {
            return None;
        }
        let local = y - self.rect[1];
        let span = self.thumb_span();
        if let Some((sy, sh)) = span {
            if local >= sy && local <= sy + sh {
                (self.dragging, self.drag_start_y, self.drag_start) = (true, local, self.scroll);
                return Some(false);
            }
        }
        Some(self.set_scroll(scroll_bar_click(local, span, self.scroll, self.total, self.display)))
    }

    /// Each frame with the button state and pointer y: whether the index moved.
    pub fn update(&mut self, held: bool, y: f64) -> bool {
        if !held {
            self.dragging = false;
            return false;
        }
        if !self.dragging {
            return false;
        }
        let next = drag_scroll_index(
            y - self.rect[1],
            self.drag_start_y,
            self.drag_start,
            self.rect[3],
            self.total,
            self.display,
        );
        self.set_scroll(next)
    }

    pub fn scroll_up(&mut self) -> bool {
        self.set_scroll(self.scroll - 1)
    }

    pub fn scroll_down(&mut self) -> bool {
        self.set_scroll(self.scroll + 1)
    }

    /// `drawScrollThumb`.
    pub fn draw(&self, out: &mut Quads, m: Metrics) {
        draw_thumb(out, m, self.rect, self.thumb_span());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_and_drags() {
        let mut b = VerticalScrollBar::new([10.0, 20.0, 5.0, 80.0]);
        b.reset(8, 32, 0);
        assert_eq!(b.thumb_span(), Some((0.0, 20.0)));
        assert_eq!(b.press(11.0, 90.0), Some(true));
        assert_eq!(b.scroll, 8);
        // the thumb now sits at 8 * 60 / 24 = 20
        assert_eq!(b.press(11.0, 45.0), Some(false));
        assert!(b.dragging);
        assert!(b.update(true, 55.0)); // 10 px at 2.5 px a unit = 4 units
        assert_eq!(b.scroll, 12);
        assert!(!b.update(false, 0.0));
        assert_eq!(b.press(0.0, 0.0), None);
        assert_eq!(clamp_scroll_index(99, 5, 8), 0);
        assert_eq!(thumb_span(80.0, 100, 1, 0), Some((0.0, THUMB_MIN_H)));
    }
}
