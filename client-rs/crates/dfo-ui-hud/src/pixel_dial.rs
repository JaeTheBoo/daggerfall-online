//! The quick dial (Enhanced Plus), ported from `src/ui/pixelDial.js` and its sheet (`.px-dial` in src/ui/enhanced/enhancedStyle.js): a
//! rose of up to four arms (one a direction) around a diamond knot, a hint under it. Arrows or WASD choose, Enter or
//! Space opens, Escape or the QuickDial key closes, a click on an arm opens it, a click on the backdrop closes.
//! Answers [`DialOut`]: the app closes the dial first, then opens the chosen window.

use dfo_ui::hud::Art;
use dfo_ui::text::Font;
use dfo_ui::{Quad, Quads, FULL_UV};

use crate::kit::{fill, in_rect, rgb, text, text_w};

/// A direction on the rose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    N,
    E,
    S,
    W,
}

/// One arm: its direction and its label; the app keeps what it opens by the index. `art` the door's picture at its
/// drawn size (dial_classic_art.rs): drawn in place of the label.
#[derive(Debug, Clone, PartialEq)]
pub struct DialEntry {
    pub dir: Dir,
    pub label: String,
    pub art: Option<Art>,
}

/// What a key or a press did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialOut {
    /// The dial closes and the entry at this index opens.
    Open(usize),
    /// The dial closes.
    Close,
}

/// The dial.
#[derive(Debug, Clone, Default)]
pub struct PixelDial {
    /// The arms, one a direction (the first entry for a direction wins).
    pub entries: Vec<DialEntry>,
    pub selected: Option<Dir>,
    arms: Vec<([f64; 4], usize)>,
}

const HINT: &str = "ARROWS CHOOSE - ENTER OPENS - TAB CLOSES";
const MID: [f64; 4] = [125.0 / 255.0, 116.0 / 255.0, 96.0 / 255.0, 0.55];
const BRASS: [f64; 4] = rgb(0xc08a3e, 1.0);
const GOLD: [f64; 4] = [243.0 / 255.0, 239.0 / 255.0, 44.0 / 255.0, 1.0];

impl PixelDial {
    /// `mountPixelDial`: one arm per direction, no dead arms.
    pub fn new(entries: &[DialEntry]) -> PixelDial {
        let mut kept: Vec<DialEntry> = Vec::new();
        for e in entries {
            if !kept.iter().any(|k| k.dir == e.dir) {
                kept.push(e.clone());
            }
        }
        PixelDial { entries: kept, ..PixelDial::default() }
    }

    fn index_of(&self, d: Dir) -> Option<usize> {
        self.entries.iter().position(|e| e.dir == d)
    }

    /// A key (`key` the DOM key name; `quick_dial` the key is QuickDial's binding). Mods pass through.
    pub fn key(&mut self, key: &str, quick_dial: bool, repeat: bool, mods: bool) -> Option<DialOut> {
        if mods {
            return None;
        }
        match key {
            "Escape" => return Some(DialOut::Close),
            "Enter" | " " => {
                return Some(self.selected.and_then(|d| self.index_of(d)).map_or(DialOut::Close, DialOut::Open))
            }
            _ => {}
        }
        if quick_dial {
            return (!repeat).then_some(DialOut::Close);
        }
        let dir = match key {
            "ArrowUp" | "w" | "W" => Dir::N,
            "ArrowRight" | "d" | "D" => Dir::E,
            "ArrowDown" | "s" | "S" => Dir::S,
            "ArrowLeft" | "a" | "A" => Dir::W,
            _ => return None,
        };
        if self.index_of(dir).is_some() {
            self.selected = Some(dir);
        }
        None
    }

    /// The pointer over an arm selects it.
    pub fn hover(&mut self, px: f64, py: f64) {
        if let Some(&(_, i)) = self.arms.iter().find(|(r, _)| in_rect(*r, px, py)) {
            self.selected = Some(self.entries[i].dir);
        }
    }

    /// A click: on an arm opens it, elsewhere closes.
    pub fn click(&self, px: f64, py: f64) -> DialOut {
        self.arms.iter().find(|(r, _)| in_rect(*r, px, py)).map_or(DialOut::Close, |&(_, i)| DialOut::Open(i))
    }

    /// Draws the dial over `view`.
    pub fn draw(&mut self, out: &mut Quads, font: &Font, view: (f64, f64)) {
        fill(out, [0.0, 0.0, view.0, view.1], [10.0 / 255.0, 12.0 / 255.0, 17.0 / 255.0, 0.4]);
        let hint_h = 13.0 + 18.0;
        let (rw, rh) = (560.0f64.min(view.0 * 0.86), 500.0f64.min(view.1 * 0.78));
        let (rx, ry) = ((view.0 - rw) / 2.0, ((view.1 - hint_h) - rh) / 2.0);
        let (cx, cy) = (rx + rw / 2.0, ry + rh / 2.0);
        for (x, y) in [(rx, ry), (rx + rw, ry), (rx, ry + rh), (rx + rw, ry + rh)] {
            fill(out, [x - 1.0, y - 1.0, 2.0, 2.0], BRASS);
        }
        // the knot: three diamonds, one centre
        diamond(out, cx, cy, 22.0, [125.0 / 255.0, 116.0 / 255.0, 96.0 / 255.0, 0.4]);
        diamond(out, cx, cy, 12.0, BRASS);
        diamond(out, cx, cy, 5.0, GOLD);
        let mut arms = Vec::new();
        for (i, e) in self.entries.iter().enumerate() {
            let on = self.selected == Some(e.dir);
            let label = e.label.to_uppercase();
            let size = 22.0;
            // a door with its picture: the picture alone, 6 px round it
            let (w, h) = match e.art {
                Some(a) => (a.w + 12.0, a.h + 12.0),
                None => (
                    text_w(font, &label, size) + label.chars().count() as f64 * 0.18 * size + 28.0 + 25.0,
                    44.0f64.max(size + 16.0),
                ),
            };
            let r = match e.dir {
                Dir::N => [cx - w / 2.0, ry + rh * 0.05, w, h],
                Dir::S => [cx - w / 2.0, ry + rh * 0.95 - h, w, h],
                Dir::E => [rx + rw * 0.97 - w, cy - h / 2.0, w, h],
                Dir::W => [rx + rw * 0.03, cy - h / 2.0, w, h],
            };
            let rule = if on { BRASS } else { MID };
            // the rule from the arm toward the knot, its mid gem
            let (gx, gy) = match e.dir {
                Dir::N => {
                    fill(out, [cx - 1.0, r[1] + h, 2.0, 92.0], rule);
                    (cx, r[1] + h + 42.0)
                }
                Dir::S => {
                    fill(out, [cx - 1.0, r[1] - 92.0, 2.0, 92.0], rule);
                    (cx, r[1] - 42.0)
                }
                Dir::E => {
                    fill(out, [r[0] - 62.0, cy - 1.0, 62.0, 2.0], rule);
                    (r[0] - 31.0, cy)
                }
                Dir::W => {
                    fill(out, [r[0] + w, cy - 1.0, 62.0, 2.0], rule);
                    (r[0] + w + 31.0, cy)
                }
            };
            diamond(out, gx, gy, 3.5, [192.0 / 255.0, 138.0 / 255.0, 62.0 / 255.0, 0.8]);
            if let Some(a) = e.art {
                // the dress's drop shadow, and the picture a shade back unless chosen (brightness 0.78)
                let pic = |dx: f64, dy: f64, color: [f64; 4]| Quad {
                    tex: Some(a.tex),
                    x: r[0] + 6.0 + dx,
                    y: r[1] + 6.0 + dy,
                    w: a.w,
                    h: a.h,
                    uv: FULL_UV,
                    color,
                };
                out.push(pic(2.0, 3.0, [0.0, 0.0, 0.0, 0.55]));
                out.push(pic(0.0, 0.0, if on { [1.0; 4] } else { [0.78, 0.78, 0.78, 1.0] }));
                if on {
                    diamond(out, r[0] - 6.0, r[1] + h / 2.0, 4.0, GOLD);
                }
                arms.push((r, i));
                continue;
            }
            let ink = if on { GOLD } else { rgb(0xc5bda2, 1.0) };
            let shadow = if on { rgb(0x5d4d0c, 1.0) } else { rgb(0x000000, 0.85) };
            let tw = text_w(font, &label, size);
            let (tx, ty) = (r[0] + (w - tw) / 2.0, r[1] + (h - size) / 2.0);
            text(out, font, &label, tx + 2.0, ty + 2.0, size, shadow);
            text(out, font, &label, tx, ty, size, ink);
            if on {
                diamond(out, tx - 12.0, ty + size / 2.0, 4.0, GOLD);
            }
            arms.push((r, i));
        }
        let hw = text_w(font, HINT, 13.0);
        text(out, font, HINT, (view.0 - hw) / 2.0 + 2.0, view.1 - 18.0 - 13.0 + 2.0, 13.0, rgb(0x000000, 0.7));
        text(out, font, HINT, (view.0 - hw) / 2.0, view.1 - 18.0 - 13.0, 13.0, rgb(0x9c937d, 1.0));
        self.arms = arms;
    }
}

/// A filled diamond of half-diagonal `r` at `(cx, cy)`, one row a pixel.
fn diamond(out: &mut Quads, cx: f64, cy: f64, r: f64, color: [f64; 4]) {
    let mut y = -r;
    while y < r {
        let half = r - (y + 0.5).abs();
        fill(out, [cx - half, cy + y, half * 2.0, 1.0], color);
        y += 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_choose_and_enter_opens() {
        let mut d = PixelDial::new(&[
            DialEntry { dir: Dir::N, label: "Map".into(), art: None },
            DialEntry { dir: Dir::N, label: "Dup".into(), art: None },
            DialEntry { dir: Dir::E, label: "Pack".into(), art: None },
        ]);
        assert_eq!(d.entries.len(), 2);
        assert_eq!(d.key("ArrowDown", false, false, false), None);
        assert_eq!(d.selected, None, "no arm there");
        d.key("d", false, false, false);
        assert_eq!(d.key("Enter", false, false, false), Some(DialOut::Open(1)));
        assert_eq!(d.key("Tab", true, true, false), None, "the held key's repeat is not a close");
        assert_eq!(d.key("Tab", true, false, false), Some(DialOut::Close));
    }
}
