//! `src/ui/teleportPopUp.js`: the "teleport to ...?" popup (DFU's DaggerfallTeleportPopUp) over TELE00I0.IMG. It
//! names the destination and answers Yes or No; the fade to black and the travel are the caller's.

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img, draw_rect, native_metrics};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

pub const TELEPORT_IMG: &str = "TELE00I0.IMG";
pub const TELEPORT_PANEL: [f64; 4] = [75.0, 72.0, 171.0, 57.0];
/// Panel-relative.
pub const DESTINATION_RECT: [f64; 4] = [5.0, 15.0, 161.0, 8.0];
pub const YES_RECT: [f64; 4] = [4.0, 38.0, 52.0, 15.0];
pub const NO_RECT: [f64; 4] = [115.0, 38.0, 52.0, 15.0];
pub const DESTINATION_LABEL_OFFSET: [f64; 2] = [1.0, 1.0];
/// The plain panel drawn when the art is missing.
pub const FALLBACK_COLOR: [f64; 4] = [0.05, 0.04, 0.03, 0.95];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeleportIntent {
    None,
    /// Smash the HUD to black and travel to the destination.
    Teleport,
    /// Leave without travelling.
    Exit,
}

pub struct TeleportPopUp {
    pub art: Option<Art>,
    pub name: String,
}

fn in_panel(r: [f64; 4], x: f64, y: f64) -> bool {
    let (rx, ry) = (r[0] + TELEPORT_PANEL[0], r[1] + TELEPORT_PANEL[1]);
    x >= rx && y >= ry && x < rx + r[2] && y < ry + r[3]
}

impl TeleportPopUp {
    pub fn key_down(&self, code: &str) -> TeleportIntent {
        match code {
            "KeyY" | "Enter" => TeleportIntent::Teleport,
            "KeyN" | "Escape" | "KeyE" => TeleportIntent::Exit,
            _ => TeleportIntent::None,
        }
    }

    /// A press anywhere is the popup's: only Yes and No answer.
    pub fn click(&self, vx: f64, vy: f64) -> TeleportIntent {
        if in_panel(YES_RECT, vx, vy) {
            TeleportIntent::Teleport
        } else if in_panel(NO_RECT, vx, vy) {
            TeleportIntent::Exit
        } else {
            TeleportIntent::None
        }
    }

    pub fn draw(&self, out: &mut Quads, width: f64, height: f64, font: &Font) {
        let m = native_metrics(width, height);
        let [px, py, pw, ph] = TELEPORT_PANEL;
        match self.art {
            Some(a) => draw_img(out, a, m, px, py),
            None => draw_rect(out, m, px, py, pw, ph, FALLBACK_COLOR),
        }
        let [dx, dy, dw, _] = DESTINATION_RECT;
        let (x, y) = (px + dx + DESTINATION_LABEL_OFFSET[0], py + dy + DESTINATION_LABEL_OFFSET[1]);
        shadow_text(out, font, &self.name, m, x, y, Label { center_in: Some(dw), ..Label::default() });
        if self.art.is_none() {
            for (word, r) in [("Yes (Y)", YES_RECT), ("No (N)", NO_RECT)] {
                shadow_text(out, font, word, m, px + r[0] + 4.0, py + r[1] + 4.0, Label::default());
            }
        }
    }
}
