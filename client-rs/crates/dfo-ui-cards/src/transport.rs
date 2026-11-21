//! DFU's transport window (src/ui/transportWindow.js): MOVE00I0 with the modes the player lacks greyed from MOVE01I0, and
//! the port's Dwarven Dragon row under it. A pick answers [`TransportPick`]; the caller asks the server for the mode.

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img, draw_img_crop, draw_rect, Metrics};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

pub const CANNOT_CHANGE_INDOORS: &str = "You cannot change transportation indoors.";
pub const TRANSPORT_BASE_IMG: &str = "MOVE00I0.IMG";
pub const TRANSPORT_DISABLED_IMG: &str = "MOVE01I0.IMG";
pub const DRAGON_TEXT: &str = "Dwarven Dragon";

pub const FOOT: [f64; 4] = [5.0, 5.0, 120.0, 7.0];
pub const HORSE: [f64; 4] = [5.0, 14.0, 120.0, 7.0];
pub const CART: [f64; 4] = [5.0, 23.0, 120.0, 7.0];
pub const SHIP: [f64; 4] = [5.0, 32.0, 120.0, 7.0];
pub const EXIT: [f64; 4] = [44.0, 42.0, 43.0, 15.0];
pub const DRAGON: [f64; 4] = [5.0, 60.0, 120.0, 9.0];
/// MOVE01I0's greyed rows for horse, cart and ship.
pub const DISABLED_RECTS: [[f64; 4]; 3] = [[1.0, 10.0, 120.0, 7.0], [1.0, 19.0, 120.0, 7.0], [1.0, 28.0, 120.0, 7.0]];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Foot,
    Horse,
    Cart,
    Ship,
    Dragon,
}

/// What a press did. Every press plays ButtonClick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportPick {
    Mode(Mode),
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Owned {
    pub horse: bool,
    pub cart: bool,
    /// A ship is near enough to board.
    pub ship: bool,
    /// No dragon row at all without one.
    pub dragon: bool,
}

pub struct TransportArt {
    pub base: Art,
    pub disabled: Art,
}

/// `transportPanelOrigin`: the panel centred on 320x200.
pub fn origin(base: Art) -> (f64, f64) {
    (((320.0 - base.w) / 2.0 + 0.5).floor(), ((200.0 - base.h) / 2.0 + 0.5).floor())
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransportWindow {
    pub owned: Owned,
    pub done: bool,
}

impl TransportWindow {
    pub fn new(owned: Owned) -> TransportWindow {
        TransportWindow { owned, done: false }
    }

    fn pick(&mut self, mode: Mode, ok: bool) -> Option<TransportPick> {
        ok.then(|| {
            self.done = true;
            TransportPick::Mode(mode)
        })
    }

    /// DFU's accelerators: F, H, C, S, E; Escape and Enter close.
    pub fn key(&mut self, code: &str) -> Option<TransportPick> {
        let o = self.owned;
        match code {
            "Escape" | "Enter" | "KeyE" => {
                self.done = true;
                Some(TransportPick::Close)
            }
            "KeyF" => self.pick(Mode::Foot, true),
            "KeyH" => self.pick(Mode::Horse, o.horse),
            "KeyC" => self.pick(Mode::Cart, o.cart),
            "KeyS" => self.pick(Mode::Ship, o.ship),
            _ => None,
        }
    }

    /// A press at virtual `(vx, vy)`; `base` places the panel.
    pub fn click(&mut self, base: Art, vx: f64, vy: f64) -> Option<TransportPick> {
        let (ox, oy) = origin(base);
        let hit = |[x, y, w, h]: [f64; 4]| vx >= x + ox && vy >= y + oy && vx < x + ox + w && vy < y + oy + h;
        let o = self.owned;
        if hit(FOOT) {
            self.pick(Mode::Foot, true)
        } else if hit(HORSE) {
            self.pick(Mode::Horse, o.horse)
        } else if hit(CART) {
            self.pick(Mode::Cart, o.cart)
        } else if hit(SHIP) {
            self.pick(Mode::Ship, o.ship)
        } else if hit(EXIT) {
            self.done = true;
            Some(TransportPick::Close)
        } else if o.dragon && hit(DRAGON) {
            self.pick(Mode::Dragon, true)
        } else {
            None
        }
    }

    pub fn draw(&self, out: &mut Quads, art: &TransportArt, m: Metrics, font: &Font) {
        let (ox, oy) = origin(art.base);
        draw_img(out, art.base, m, ox, oy);
        let o = self.owned;
        for (i, (on, row)) in [(o.horse, HORSE), (o.cart, CART), (o.ship, SHIP)].into_iter().enumerate() {
            if !on {
                let src = DISABLED_RECTS[i];
                draw_img_crop(out, art.disabled, m, src, [ox + row[0], oy + row[1], src[2], src[3]]);
            }
        }
        if o.dragon {
            let [x, y, w, h] = DRAGON;
            draw_rect(out, m, ox + x, oy + y, w, h, [0.0, 0.0, 0.0, 0.8]);
            shadow_text(
                out,
                font,
                DRAGON_TEXT,
                m,
                ox + x,
                oy + y + 1.0,
                Label { center_in: Some(w), ..Label::default() },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::TexId;

    #[test]
    fn rows_answer_only_when_owned() {
        let base = Art { tex: TexId(0), w: 130.0, h: 62.0 };
        let mut w = TransportWindow::new(Owned { horse: true, ..Owned::default() });
        assert_eq!(origin(base), (95.0, 69.0));
        assert_eq!(w.click(base, 95.0 + 6.0, 69.0 + 24.0), None); // cart, not owned
        assert_eq!(w.click(base, 95.0 + 6.0, 69.0 + 61.0), None); // no dragon row
        assert_eq!(w.key("KeyH"), Some(TransportPick::Mode(Mode::Horse)));
        assert_eq!(w.key("KeyS"), None);
    }
}
