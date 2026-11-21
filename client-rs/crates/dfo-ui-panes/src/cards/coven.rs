//! The witches coven's popup (`src/ui/covenWindow.js`, DFU's DaggerfallWitchesCovenPopupWindow): DAED00I0.IMG centred
//! on the native screen with the room left visible behind it, its Talk / Daedra Summoning / Quest rows and Exit, and
//! the DialogShortcuts keys T / D / Q / E. The art paints the words; the window draws none of its own.
//!
//! Talking, the summoning (its price, the day, the Daedra's answer) and the coven's quest are the host's: a press goes
//! out as a [`CovenRequest`], and the boxes an answer raises are pushed onto [`ServiceBoxes`], which take the keys and
//! clicks while any is up.
use dfo_intent::UiAsk;
use dfo_ui::hud::Art;
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::native::{draw_backdrop, draw_img, native_metrics, Metrics, SCREEN_DIM};
use dfo_ui::servicebox::ServiceBoxes;
use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::shortcuts::first_hotkey;

pub const COVEN_IMG: &str = "DAED00I0.IMG";
/// mainPanel.Size, the size of the IMG, centred on the 320x200 panel: (95, 75).
pub const COVEN_PANEL_W: f64 = 130.0;
pub const COVEN_PANEL_H: f64 = 51.0;
pub const COVEN_PANEL_X: f64 = 95.0;
pub const COVEN_PANEL_Y: f64 = 75.0;
/// The rows and Exit, panel-relative.
pub const TALK: [f64; 4] = [5.0, 5.0, 120.0, 7.0];
pub const SUMMON: [f64; 4] = [5.0, 14.0, 120.0, 7.0];
pub const QUEST: [f64; 4] = [5.0, 23.0, 120.0, 7.0];
pub const EXIT: [f64; 4] = [44.0, 33.0, 43.0, 15.0];
/// The window's DaggerfallShortcut buttons, in the order the panel asks them.
pub const COVEN_BUTTONS: [&str; 4] = ["WitchesTalk", "WitchesDaedraSummon", "WitchesQuest", "WitchesExit"];

/// What a press asks for. Every press but Escape and Enter also plays ButtonClick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CovenRequest {
    Talk,
    Summon,
    Quest,
    Exit,
}

impl CovenRequest {
    pub fn ask(self) -> UiAsk {
        let verb = match self {
            CovenRequest::Talk => "talk",
            CovenRequest::Summon => "summon",
            CovenRequest::Quest => "quest",
            CovenRequest::Exit => "exit",
        };
        UiAsk { screen: "coven".into(), verb: verb.into(), args: Vec::new() }
    }
}

/// The popup, with the box chain the host pushes over it.
#[derive(Default)]
pub struct CovenWindow {
    pub art: Option<Art>,
    pub box_art: Option<MsgBoxArt>,
    pub boxes: ServiceBoxes,
}

fn in_rect([rx, ry, rw, rh]: [f64; 4], x: f64, y: f64) -> bool {
    let (x0, y0) = (rx + COVEN_PANEL_X, ry + COVEN_PANEL_Y);
    x >= x0 && y >= y0 && x < x0 + rw && y < y0 + rh
}

impl CovenWindow {
    /// A key on the popup (not while a box is up: those go to [`ServiceBoxes::key_down`]).
    pub fn key_down(&self, code: &str, mods: u32) -> Option<CovenRequest> {
        if !self.boxes.done() {
            return None;
        }
        if code == "Escape" || code == "Enter" {
            return Some(CovenRequest::Exit);
        }
        Some(match first_hotkey(&COVEN_BUTTONS, code, mods)? {
            "WitchesTalk" => CovenRequest::Talk,
            "WitchesDaedraSummon" => CovenRequest::Summon,
            "WitchesQuest" => CovenRequest::Quest,
            _ => CovenRequest::Exit,
        })
    }

    /// A click in native pixels.
    pub fn click(&self, vx: f64, vy: f64) -> Option<CovenRequest> {
        if !self.boxes.done() {
            return None;
        }
        [
            (TALK, CovenRequest::Talk),
            (SUMMON, CovenRequest::Summon),
            (QUEST, CovenRequest::Quest),
            (EXIT, CovenRequest::Exit),
        ]
        .into_iter()
        .find(|(r, _)| in_rect(*r, vx, vy))
        .map(|(_, q)| q)
    }

    /// The room left showing (a clear backdrop), the panel, then the top box over it.
    pub fn draw(&mut self, out: &mut Quads, width: f64, height: f64, font: &Font) -> Metrics {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, SCREEN_DIM);
        if let Some(art) = self.art {
            draw_img(out, art, m, COVEN_PANEL_X, COVEN_PANEL_Y);
        }
        if !self.boxes.done() {
            self.boxes.draw(out, m, font, self.box_art.as_ref());
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_exit_and_keys() {
        let w = CovenWindow::default();
        assert_eq!(w.click(100.0, 80.0), Some(CovenRequest::Talk));
        assert_eq!(w.click(100.0, 89.0), Some(CovenRequest::Summon));
        assert_eq!(w.click(100.0, 98.0), Some(CovenRequest::Quest));
        assert_eq!(w.click(95.0 + 44.0, 75.0 + 33.0), Some(CovenRequest::Exit));
        assert_eq!(w.click(95.0 + 30.0, 75.0 + 40.0), None, "beside Exit");
        assert_eq!(w.key_down("KeyD", 0), Some(CovenRequest::Summon), "the table's D, not S");
        assert_eq!(w.key_down("KeyS", 0), None);
        assert_eq!(w.key_down("Escape", 0), Some(CovenRequest::Exit));
        assert_eq!(CovenRequest::Quest.ask().screen, "coven");
    }
}
