//! The bank's purchase window (`src/ui/bankPurchaseWindow.js`, DFU's DaggerfallBankPurchasePopUp): BANK01I0 centred
//! over a dimmed screen, a ten-row price list with its arrows and scroll bar, BUY and EXIT, and a 104x91 panel where
//! the host draws the picked building or ship turning.
//!
//! One window serves both markets, as in DFU: `ships` picks the shipyard arm. The rows (their price text and model)
//! come from the host, which owns the prices and the purchase; a press answers a [`PurchaseRequest`].

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img, draw_img_crop, native_metrics, Metrics};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;
use dfo_ui_cards::scrollbar::VerticalScrollBar;
use dfo_ui_social::chargen_art::draw_dim;

pub const BASE_IMG: &str = "BANK01I0.IMG";
pub const GREEN_ARROWS: &str = "BANK01I1.IMG";
pub const RED_ARROWS: &str = "BANK01I2.IMG";

pub const PANEL_W: f64 = 225.0;
pub const PANEL_H: f64 = 129.0;
/// Centred on the 320x200 screen, rounded as the JS rounds it: (48, 36).
pub const PANEL_X: f64 = 48.0;
pub const PANEL_Y: f64 = 36.0;

pub const PRICE_LIST: [f64; 4] = [5.0, 24.0, 99.0, 78.0];
pub const UP_ARROW: [f64; 4] = [105.0, 23.0, 9.0, 16.0];
pub const DOWN_ARROW: [f64; 4] = [105.0, 87.0, 9.0, 16.0];
pub const SCROLL_BAR: [f64; 4] = [106.0, 39.0, 7.0, 48.0];
pub const DISPLAY: [f64; 4] = [117.0, 12.0, 104.0, 91.0];
pub const BUY: [f64; 4] = [38.0, 106.0, 40.0, 19.0];
pub const EXIT: [f64; 4] = [150.0, 106.0, 40.0, 19.0];
/// The arrow strips' crops: up at the top, down at y 64.
pub const UP_ARROW_SRC: [f64; 4] = [0.0, 0.0, 9.0, 16.0];
pub const DOWN_ARROW_SRC: [f64; 4] = [0.0, 64.0, 9.0, 16.0];

pub const LIST_ROWS: usize = 10;
/// FONT0003's height 7 plus the list's row spacing 1.
pub const LIST_ROW_H: f64 = 8.0;
/// The preview turns one degree the other way every 0.02 s.
pub const PREVIEW_ROT_SPEED: f64 = 0.02;
const SELECTED_TEXT: [f64; 4] = [1.0, 0.85, 0.4, 1.0];

/// `priceRow`: the `bankPurchasePrice` line with its `%s` filled.
pub fn price_row(template: &str, price: &str) -> String {
    template.replace("%s", price)
}

/// One row on the market, as the host prices it.
#[derive(Debug, Clone, PartialEq)]
pub struct PurchaseRow {
    pub text: String,
    /// The model the preview shows, if there is one.
    pub model: Option<u32>,
}

/// What the window asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurchaseRequest {
    /// Buy the row at this index (the ship type's index on the shipyard arm). The window has already closed.
    Buy {
        index: usize,
        ships: bool,
    },
    Close,
    /// The press was the window's own (a row, an arrow, the bar).
    None,
}

/// What the host's second camera pass draws, in canvas pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Preview {
    pub model: u32,
    pub rect: [f64; 4],
    pub yaw_deg: f64,
    /// Camera `(y, z)`: houses from (3, -20); ships from 12 and their own distance, which the host knows.
    pub camera: (f64, f64),
}

/// The three images.
#[derive(Debug, Clone, Copy)]
pub struct PurchaseArt {
    pub base: Art,
    /// `(green, red)`; `None` keeps the base image's own arrows.
    pub arrows: Option<(Art, Art)>,
}

fn in_rect([rx, ry, rw, rh]: [f64; 4], x: f64, y: f64) -> bool {
    x >= rx + PANEL_X && y >= ry + PANEL_Y && x < rx + PANEL_X + rw && y < ry + PANEL_Y + rh
}

#[derive(Debug, Clone)]
pub struct BankPurchaseWindow {
    pub ships: bool,
    pub done: bool,
    pub selected: Option<usize>,
    pub scroll: usize,
    pub yaw_deg: f64,
    rot_acc: f64,
    pub bar: VerticalScrollBar,
}

impl BankPurchaseWindow {
    pub fn new(ships: bool) -> BankPurchaseWindow {
        let [x, y, w, h] = SCROLL_BAR;
        BankPurchaseWindow {
            ships,
            done: false,
            selected: None,
            scroll: 0,
            yaw_deg: 0.0,
            rot_acc: 0.0,
            bar: VerticalScrollBar::new([PANEL_X + x, PANEL_Y + y, w, h]),
        }
    }

    fn max_scroll(n: usize) -> usize {
        n.saturating_sub(LIST_ROWS)
    }

    /// Both scroll handlers as one sync: the bar leads while its thumb is dragged, the list the rest of the time.
    fn sync(&mut self, n: usize) {
        self.bar.total = n as i64;
        self.bar.display = LIST_ROWS as i64;
        if self.bar.dragging {
            self.scroll = self.bar.scroll.max(0) as usize;
        } else {
            self.bar.scroll = self.scroll as i64;
        }
    }

    pub fn can_scroll_up(&self) -> bool {
        self.scroll > 0
    }

    pub fn can_scroll_down(&self, n: usize) -> bool {
        self.scroll < Self::max_scroll(n)
    }

    fn scroll_by(&mut self, by: i64, n: usize) {
        self.scroll = (self.scroll as i64 + by).clamp(0, Self::max_scroll(n) as i64) as usize;
    }

    pub fn tick(&mut self, dt: f64) {
        self.rot_acc += dt;
        while self.rot_acc >= PREVIEW_ROT_SPEED {
            self.rot_acc -= PREVIEW_ROT_SPEED;
            self.yaw_deg -= 1.0;
        }
    }

    /// Pointer motion with the left button state; a negative `vy` is the host's off-panel sentinel and is skipped.
    pub fn hover(&mut self, vy: f64, held: bool, n: usize) {
        self.sync(n);
        if vy >= 0.0 && self.bar.update(held, vy) {
            self.sync(n);
        }
    }

    pub fn release(&mut self) {
        self.bar.dragging = false;
    }

    /// BUY: nothing until a row is picked; then the window closes before the answer is known, on every outcome.
    fn buy(&mut self, n: usize) -> PurchaseRequest {
        match self.selected.filter(|&i| i < n) {
            Some(index) => {
                self.done = true;
                PurchaseRequest::Buy { index, ships: self.ships }
            }
            None => PurchaseRequest::None,
        }
    }

    fn close(&mut self) -> PurchaseRequest {
        self.done = true;
        PurchaseRequest::Close
    }

    /// A press in virtual pixels. The window owns every click.
    pub fn click(&mut self, vx: f64, vy: f64, n: usize) -> PurchaseRequest {
        if in_rect(EXIT, vx, vy) {
            return self.close();
        }
        if in_rect(BUY, vx, vy) {
            return self.buy(n);
        }
        self.sync(n);
        if self.bar.press(vx, vy).is_some() {
            self.scroll = self.bar.scroll.max(0) as usize;
            return PurchaseRequest::None;
        }
        if in_rect(UP_ARROW, vx, vy) {
            self.scroll_by(-1, n);
        } else if in_rect(DOWN_ARROW, vx, vy) {
            self.scroll_by(1, n);
        } else {
            let [lx, ly, lw, _] = PRICE_LIST;
            let row = ((vy - (ly + PANEL_Y)) / LIST_ROW_H).floor();
            if vx >= lx + PANEL_X && vx < lx + PANEL_X + lw && (0.0..LIST_ROWS as f64).contains(&row) {
                let pick = self.scroll + row as usize;
                if pick < n {
                    self.selected = Some(pick);
                }
            }
        }
        PurchaseRequest::None
    }

    /// A key code: Escape or E leaves, Enter or B buys, the arrows move the pick and keep it in view.
    pub fn key(&mut self, code: &str, n: usize) -> PurchaseRequest {
        match code {
            "Escape" | "KeyE" => return self.close(),
            "Enter" | "KeyB" => return self.buy(n),
            "ArrowUp" => {
                if let Some(s) = self.selected.filter(|&s| s > 0) {
                    self.selected = Some(s - 1);
                    self.scroll = self.scroll.min(s - 1);
                }
            }
            "ArrowDown" => {
                let next = self.selected.map_or(0, |s| s + 1);
                if next < n {
                    self.selected = Some(next);
                    if next >= self.scroll + LIST_ROWS {
                        self.scroll = next + 1 - LIST_ROWS;
                    }
                }
            }
            _ => {}
        }
        PurchaseRequest::None
    }

    pub fn wheel(&mut self, dy: f64, n: usize) {
        self.scroll_by(if dy > 0.0 { 1 } else { -1 }, n);
    }

    /// Draws the window; answers the preview the host paints over it.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        out: &mut Quads,
        art: &PurchaseArt,
        font: &Font,
        rows: &[PurchaseRow],
        width: f64,
        height: f64,
        ship_camera_z: f64,
    ) -> Option<Preview> {
        let n = rows.len();
        self.scroll = self.scroll.min(Self::max_scroll(n));
        let m: Metrics = native_metrics(width, height);
        draw_dim(out, m);
        draw_img(out, art.base, m, PANEL_X, PANEL_Y);
        if let Some((green, red)) = art.arrows {
            for (rect, src, up) in
                [(UP_ARROW, UP_ARROW_SRC, self.can_scroll_up()), (DOWN_ARROW, DOWN_ARROW_SRC, self.can_scroll_down(n))]
            {
                let strip = if up { green } else { red };
                draw_img_crop(out, strip, m, src, [PANEL_X + rect[0], PANEL_Y + rect[1], rect[2], rect[3]]);
            }
        }
        self.sync(n);
        self.bar.draw(out, m);
        let [lx, ly, _, _] = PRICE_LIST;
        for (i, r) in rows.iter().enumerate().skip(self.scroll).take(LIST_ROWS) {
            let y = ly + (i - self.scroll) as f64 * LIST_ROW_H;
            let l = if self.selected == Some(i) {
                Label { color: SELECTED_TEXT, ..Label::default() }
            } else {
                Label::default()
            };
            shadow_text(out, font, &r.text, m, PANEL_X + lx + 2.0, PANEL_Y + y, l);
        }
        let model = self.selected.and_then(|i| rows.get(i)).and_then(|r| r.model)?;
        let [dx, dy, dw, dh] = DISPLAY;
        Some(Preview {
            model,
            rect: [m.ox + (PANEL_X + dx) * m.s, m.oy + (PANEL_Y + dy) * m.s, dw * m.s, dh * m.s],
            yaw_deg: self.yaw_deg,
            camera: if self.ships { (12.0, ship_camera_z) } else { (3.0, -20.0) },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(n: usize) -> Vec<PurchaseRow> {
        (0..n)
            .map(|i| PurchaseRow { text: price_row("Price : %s gold", &i.to_string()), model: Some(i as u32) })
            .collect()
    }

    #[test]
    fn buy_waits_for_a_pick_and_closes_on_it() {
        let mut w = BankPurchaseWindow::new(true);
        let (bx, by) = (PANEL_X + BUY[0] + 1.0, PANEL_Y + BUY[1] + 1.0);
        assert_eq!(w.click(bx, by, 2), PurchaseRequest::None);
        assert!(!w.done);
        // the second row of the list
        assert_eq!(w.click(PANEL_X + 10.0, PANEL_Y + 24.0 + 9.0, 2), PurchaseRequest::None);
        assert_eq!(w.selected, Some(1));
        assert_eq!(w.click(bx, by, 2), PurchaseRequest::Buy { index: 1, ships: true });
        assert!(w.done);
        assert_eq!(rows(1)[0].text, "Price : 0 gold");
    }

    #[test]
    fn keys_and_scroll_stay_in_range() {
        let mut w = BankPurchaseWindow::new(false);
        w.key("ArrowUp", 12);
        assert_eq!((w.selected, w.scroll), (None, 0));
        for _ in 0..11 {
            w.key("ArrowDown", 12);
        }
        assert_eq!((w.selected, w.scroll), (Some(10), 1));
        assert!(w.can_scroll_up() && w.can_scroll_down(12));
        w.wheel(1.0, 12);
        w.wheel(1.0, 12);
        assert_eq!(w.scroll, 2);
        assert!(!w.can_scroll_down(12));
        w.tick(0.05);
        assert_eq!(w.yaw_deg, -2.0);
        assert_eq!(w.key("KeyE", 12), PurchaseRequest::Close);
    }
}
