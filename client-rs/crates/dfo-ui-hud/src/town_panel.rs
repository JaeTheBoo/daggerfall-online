//! The town's panel, ported from `src/ui/hud/townPanel.js`: hung under the compass while the player is in a
//! settlement, it shows the town's name, its lines, and the Notice Board and Bounty Board buttons. A press on the
//! heading folds the panel to its name. Presses answer [`TownPress`]; the app (townPanelHost) opens the boards.

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::kit::{border, fill, in_rect, kit_frame, rgb, text_shadow, text_w, wrap};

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
const BRASS_HI: [f64; 4] = rgb(0xf3cf86, 1.0);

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

    /// Draws the panel in the Plus dress with its top middle at `(cx, top)` (the fixed seat is `(view.0 / 2, 52)`).
    /// Answers its rect. The places are the Plus sheet's, measured off the JS: the frame stands 3 px out on the left.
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
        let lines: Vec<String> = v.lines.iter().flat_map(|l| wrap(font, l, 11.0, w - 24.0)).collect();
        let h = if self.folded { 30.0 } else { 39.0 + 15.0 * (lines.len().max(1) - 1) as f64 + 54.0 };
        let r = [x - 3.0, top - 1.0, w + 6.0, h];
        let shadow = [0.0, 0.0, 0.0, 0.4];
        let inner = kit_frame(out, r, [0x9a9079, 0x7a7260, 0x3a352a, 0x25221b], GROUND, shadow);
        border(out, inner, 1.0, rgb(0x07090b, 1.0));
        let tx = x + 11.0;
        text_shadow(out, font, &v.name.to_uppercase(), tx, top + 11.0, 13.0, rgb(0xefe8d6, 1.0));
        // the fold mark: a small triangle, down when open, right when folded
        let (fx, fy) = (x + w - 16.0, top + 14.0);
        for i in 0..3 {
            let k = f64::from(i);
            let row = if self.folded {
                [fx - 1.0 + k, fy - 2.0 + k, 1.0, 5.0 - 2.0 * k]
            } else {
                [fx - 2.0 + k, fy + k, 5.0 - 2.0 * k, 1.0]
            };
            fill(out, row, rgb(0xb3a684, 1.0));
        }
        let mut hits = vec![([x, top, w, 27.0], TownPress::Fold(self.folded))];
        if !self.folded {
            fill(out, [inner[0] + 1.0, top + 27.0, inner[2] - 2.0, 1.0], GROOVE);
            let mut y = top + 37.0;
            for l in &lines {
                text_shadow(out, font, l, tx, y, 11.0, rgb(0xc9bfa4, 1.0));
                y += 15.0;
            }
            let by = y + 4.0;
            let n = if v.bounty { 2.0 } else { 1.0 };
            let bw = (w - 17.0 - 5.0 * (n - 1.0)) / n;
            let new = unseen_word(v.unseen);
            let mut bx = x + 9.0;
            for (label, press) in [(NOTICE, TownPress::Notice), (BOUNTY, TownPress::Bounty)] {
                if press == TownPress::Bounty && !v.bounty {
                    continue;
                }
                let b = [bx, by, bw, 26.0];
                let (bevel, ground) = if press == TownPress::Notice {
                    ([0xf3cf86, 0xc08a3e, 0x7a5424, 0x5c3f1a], rgb(0x262a33, 1.0))
                } else {
                    ([0x9a9079, 0x7a7260, 0x3a352a, 0x25221b], rgb(0x1c1f26, 1.0))
                };
                let bi = kit_frame(out, b, bevel, ground, rgb(0x080a0c, 1.0));
                fill(out, [bi[0], bi[1], bi[2], 2.0], [1.0, 1.0, 1.0, 0.1]);
                fill(out, [bi[0], bi[1] + bi[3] - 3.0, bi[2], 3.0], [0.0, 0.0, 0.0, 0.3]);
                let tail =
                    if press == TownPress::Notice && !new.is_empty() { 5.0 + text_w(font, &new, 11.0) } else { 0.0 };
                let lx = bx + (bw - text_w(font, label, 11.0) - tail) / 2.0;
                let end = text_shadow(out, font, label, lx, by + 9.0, 11.0, rgb(0xefe0b8, 1.0));
                if tail > 0.0 {
                    text_shadow(out, font, &new, lx + end + 5.0, by + 9.0, 11.0, BRASS_HI);
                }
                hits.push((b, press));
                bx += bw + 5.0;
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
