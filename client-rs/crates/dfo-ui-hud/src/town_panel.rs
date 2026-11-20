//! The town's panel, ported from `src/ui/hud/townPanel.js`: hung under the compass while the player is in a
//! settlement, it shows the town's name, its lines, and the Notice Board and Bounty Board buttons. A press on the
//! heading folds the panel to its name. Presses answer [`TownPress`]; the app (townPanelHost) opens the boards.

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::kit::{border, fill, in_rect, rgb, text, text_shadow, text_w, wrap};

/// `TOWN_PANEL_TEXT.notice`.
pub const NOTICE: &str = "Notice Board";
/// `TOWN_PANEL_TEXT.bounty`.
pub const BOUNTY: &str = "Bounty Board";

/// `TOWN_PANEL_TEXT.unseen`: the Notice Board's count of new notes, empty for none.
pub fn unseen_word(n: u32) -> String {
    if n > 0 {
        format!("{n} new")
    } else {
        String::new()
    }
}

/// What the panel shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TownView {
    pub name: String,
    pub lines: Vec<String>,
    pub unseen: u32,
    pub bounty: bool,
}

/// A press on the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TownPress {
    /// The heading: the panel folded or unfolded (the new state, for the app to keep).
    Fold(bool),
    Notice,
    Bounty,
}

const GROUND: [f64; 4] = [15.0 / 255.0, 17.0 / 255.0, 22.0 / 255.0, 0.92];
const GROOVE: [f64; 4] = [163.0 / 255.0, 152.0 / 255.0, 128.0 / 255.0, 0.26];
const BRASS: [f64; 4] = rgb(0xc08a3e, 1.0);
const BRASS_HI: [f64; 4] = rgb(0xf3cf86, 1.0);
const BUTTON: [f64; 4] = rgb(0x1c1f26, 1.0);
const STONE_LO: [f64; 4] = rgb(0x5a5446, 1.0);

/// The panel.
#[derive(Debug, Clone, Default)]
pub struct TownPanel {
    pub folded: bool,
    hits: Vec<([f64; 4], TownPress)>,
}

impl TownPanel {
    /// A press at `(px, py)`. While the HUD is being arranged the panel takes no presses.
    pub fn press(&mut self, px: f64, py: f64, arranging: bool) -> Option<TownPress> {
        if arranging {
            return None;
        }
        let hit = self.hits.iter().find(|(r, _)| in_rect(*r, px, py))?.1;
        if let TownPress::Fold(_) = hit {
            self.folded = !self.folded;
            return Some(TownPress::Fold(self.folded));
        }
        Some(hit)
    }

    /// The panel's width in `view`: min(300, 70vw).
    pub fn width(view: (f64, f64)) -> f64 {
        300.0f64.min(view.0 * 0.7)
    }

    /// Draws the panel with its top middle at `(cx, top)` (the fixed seat is `(view.0 / 2, 52)`). Answers its rect.
    pub fn draw(
        &mut self,
        out: &mut Quads,
        font: &Font,
        v: &TownView,
        view: (f64, f64),
        (cx, top): (f64, f64),
    ) -> [f64; 4] {
        let w = Self::width(view);
        let x = (cx - w / 2.0).round();
        let inner = w - 4.0;
        // the heading: 13 px caps, padding 5 10 4, the fold mark at its right
        let head_h = 5.0 + 13.0 + 4.0;
        let line_h = 11.0 * 1.35;
        let lines: Vec<String> = v.lines.iter().flat_map(|l| wrap(font, l, 11.0, inner - 20.0)).collect();
        let body_h = if self.folded { 0.0 } else { 6.0 + lines.len() as f64 * (line_h + 4.0) + 4.0 + 24.0 + 8.0 };
        let r = [x, top, w, 2.0 + head_h + body_h + 2.0];
        fill(out, r, GROUND);
        border(out, r, 2.0, STONE_LO);
        let (ix, iy) = (x + 2.0, top + 2.0);
        let name = v.name.to_uppercase();
        text_shadow(out, font, &name, ix + 10.0, iy + 5.0, 13.0, rgb(0xefe8d6, 1.0));
        let mark = if self.folded { ">" } else { "v" };
        text(out, font, mark, ix + inner - 10.0 - text_w(font, mark, 10.0), iy + 7.0, 10.0, rgb(0xb3a684, 1.0));
        let mut hits = vec![([ix, iy, inner, head_h], TownPress::Fold(self.folded))];
        if !self.folded {
            fill(out, [ix, iy + head_h, inner, 1.0], GROOVE);
            let mut y = iy + head_h + 6.0;
            for l in &lines {
                text_shadow(out, font, l, ix + 10.0, y + 1.0, 11.0, rgb(0xc9bfa4, 1.0));
                y += line_h + 4.0;
            }
            y += 4.0;
            let n = if v.bounty { 2.0 } else { 1.0 };
            let bw = (inner - 20.0 - 6.0 * (n - 1.0)) / n;
            let new = unseen_word(v.unseen);
            let mut bx = ix + 10.0;
            for (label, press) in [(NOTICE, TownPress::Notice), (BOUNTY, TownPress::Bounty)] {
                if press == TownPress::Bounty && !v.bounty {
                    continue;
                }
                let b = [bx, y, bw, 24.0];
                fill(out, b, BUTTON);
                border(out, b, 2.0, BRASS);
                let tail =
                    if press == TownPress::Notice && !new.is_empty() { 5.0 + text_w(font, &new, 11.0) } else { 0.0 };
                let tx = bx + (bw - text_w(font, label, 11.0) - tail) / 2.0;
                let end = text_shadow(out, font, label, tx, y + 6.5, 11.0, rgb(0xefe0b8, 1.0));
                if tail > 0.0 {
                    text_shadow(out, font, &new, tx + end + 5.0, y + 6.5, 11.0, BRASS_HI);
                }
                hits.push((b, press));
                bx += bw + 6.0;
            }
        }
        self.hits = hits;
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heading_folds_and_arranging_takes_no_press() {
        let mut p = TownPanel {
            hits: vec![([0.0, 0.0, 10.0, 10.0], TownPress::Fold(false)), ([0.0, 20.0, 10.0, 10.0], TownPress::Notice)],
            ..TownPanel::default()
        };
        assert_eq!(p.press(5.0, 5.0, true), None);
        assert_eq!(p.press(5.0, 5.0, false), Some(TownPress::Fold(true)));
        assert!(p.folded);
        assert_eq!(p.press(5.0, 25.0, false), Some(TownPress::Notice));
        assert_eq!(unseen_word(0), "");
        assert_eq!(unseen_word(3), "3 new");
    }
}
