//! The tavern's four-button panel (`src/ui/tavernWindow.js`, DFU's DaggerfallTavernWindow): TVRN00I0.IMG centred on
//! the native screen over the black menu backdrop, its Room / Talk / Food / Exit rows and the R / T / F / G keys.
//!
//! The rental, the price, the meal and the survival menu are the rules crate's: a press goes out as a
//! [`TavernRequest`], and the box chain the answer raises is drawn with dfo-ui's [`ServiceBoxes`] (the host pushes
//! the boxes; while any is up it takes the keys and clicks).

use dfo_intent::UiAsk;
use dfo_ui::hud::Art;
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::native::{draw_backdrop, draw_img, native_metrics, Metrics, BLACK};
use dfo_ui::servicebox::ServiceBoxes;
use dfo_ui::text::Font;
use dfo_ui::Quads;

pub const TAVERN_IMG: &str = "TVRN00I0.IMG";
/// mainPanel.Size, and the size TVRN00I0.IMG ships.
pub const TAVERN_PANEL_W: f64 = 130.0;
pub const TAVERN_PANEL_H: f64 = 44.0;
/// Centre/Middle on the 320x200 native panel: (95, 78).
pub const TAVERN_PANEL_X: f64 = 95.0;
pub const TAVERN_PANEL_Y: f64 = 78.0;
/// The four rows, panel-relative.
pub const ROOM: [f64; 4] = [5.0, 5.0, 120.0, 7.0];
pub const TALK: [f64; 4] = [5.0, 14.0, 120.0, 7.0];
pub const FOOD: [f64; 4] = [5.0, 23.0, 120.0, 7.0];
pub const EXIT: [f64; 4] = [5.0, 32.0, 120.0, 7.0];

/// What a press asks for. A row press or hotkey also plays ButtonClick; Escape and Enter leave without it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TavernRequest {
    Room,
    Talk,
    Food,
    Exit,
}

impl TavernRequest {
    /// The press as the server reads it (the room and the meal are the realm's acts online).
    pub fn ask(self) -> UiAsk {
        let verb = match self {
            TavernRequest::Room => "room",
            TavernRequest::Talk => "talk",
            TavernRequest::Food => "food",
            TavernRequest::Exit => "exit",
        };
        UiAsk { screen: "tavern".into(), verb: verb.into(), args: Vec::new() }
    }
}

/// The panel, with the box chain the host pushes over it.
#[derive(Default)]
pub struct TavernWindow {
    pub art: Option<Art>,
    /// The parchment box art for the chain (dfo-ui's message box).
    pub box_art: Option<MsgBoxArt>,
    pub boxes: ServiceBoxes,
}

fn in_row([rx, ry, rw, rh]: [f64; 4], x: f64, y: f64) -> bool {
    let (x0, y0) = (rx + TAVERN_PANEL_X, ry + TAVERN_PANEL_Y);
    x >= x0 && y >= y0 && x < x0 + rw && y < y0 + rh
}

/// `TAVERN_BUTTONS` in DialogShortcuts order: R, T, F, G.
pub fn tavern_hotkey(code: &str) -> Option<TavernRequest> {
    Some(match code {
        "KeyR" => TavernRequest::Room,
        "KeyT" => TavernRequest::Talk,
        "KeyF" => TavernRequest::Food,
        "KeyG" => TavernRequest::Exit,
        _ => return None,
    })
}

impl TavernWindow {
    /// A key on the panel (not while a box is up: the host hands those to [`ServiceBoxes::key_down`]).
    pub fn key_down(&self, code: &str) -> Option<TavernRequest> {
        if !self.boxes.done() {
            return None;
        }
        if code == "Escape" || code == "Enter" {
            return Some(TavernRequest::Exit);
        }
        tavern_hotkey(code)
    }

    /// A click in native pixels.
    pub fn click(&self, vx: f64, vy: f64) -> Option<TavernRequest> {
        if !self.boxes.done() {
            return None;
        }
        [
            (ROOM, TavernRequest::Room),
            (TALK, TavernRequest::Talk),
            (FOOD, TavernRequest::Food),
            (EXIT, TavernRequest::Exit),
        ]
        .into_iter()
        .find(|(r, _)| in_row(*r, vx, vy))
        .map(|(_, q)| q)
    }

    /// The backdrop, then the top box or the panel. Without the art the JS closes the window; this draws the backdrop
    /// alone and the host closes it.
    pub fn draw(&mut self, out: &mut Quads, width: f64, height: f64, font: &Font) -> Metrics {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, BLACK);
        if !self.boxes.done() {
            self.boxes.draw(out, m, font, self.box_art.as_ref());
        } else if let Some(art) = self.art {
            draw_img(out, art, m, TAVERN_PANEL_X, TAVERN_PANEL_Y);
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_and_keys() {
        let w = TavernWindow::default();
        assert_eq!(w.click(95.0 + 5.0, 78.0 + 5.0), Some(TavernRequest::Room));
        assert_eq!(w.click(95.0 + 124.9, 78.0 + 38.9), Some(TavernRequest::Exit));
        assert_eq!(w.click(95.0 + 125.0, 78.0 + 5.0), None);
        assert_eq!(w.click(95.0 + 5.0, 78.0 + 12.5), None, "the gap between rows");
        assert_eq!(w.key_down("KeyF"), Some(TavernRequest::Food));
        assert_eq!(w.key_down("Escape"), Some(TavernRequest::Exit));
        assert_eq!(w.key_down("KeyX"), None);
        assert_eq!(TavernRequest::Talk.ask().verb, "talk");
    }
}
