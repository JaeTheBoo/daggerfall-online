//! The Enhanced Plus kit's stone-and-brass roles (src/ui/enhanced/enhancedFrame.js) as the desk windows wear them: a
//! raised panel or button, a sunk well, a tile, a light chip. Each role is a 2 px bevel inside a 1 px dark ring.

use dfo_ui::Quads;
use dfo_ui_world::canvas::hex;
use dfo_ui_world::gate::Hud;

/// The ring every role stands in.
pub const RING: u32 = 0x050608;
/// The pixel face's tones (`--sf-ink`, `--sf-soft`, `--sf-dim`, `--sf-hi`).
pub const INK: u32 = 0xefe8d6;
pub const SOFT: u32 = 0xcfc6af;
pub const DIM: u32 = 0xa39a84;
pub const HI: u32 = 0xf3cf86;

/// A role's dress: its four 2 px sides (top, left, right, bottom) and its ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Role {
    pub sides: [u32; 4],
    pub ground: u32,
}

/// The raised stone of a panel or a window.
pub const PANEL: Role = Role { sides: [0x9a9079, 0x7a7260, 0x3a352a, 0x25221b], ground: 0x0e1014 };
/// A button: the panel's stone, a cooler ground.
pub const BUTTON: Role = Role { sides: [0x9a9079, 0x7a7260, 0x3a352a, 0x25221b], ground: 0x1c1f26 };
/// A headline tile.
pub const TILE: Role = Role { sides: [0x7a7260, 0x5a5446, 0x2e2a21, 0x25221b], ground: 0x0c0e12 };
/// A well: sunk, lit from below.
pub const WELL: Role = Role { sides: [0x25221b, 0x3a352a, 0x7a7260, 0x9a9079], ground: 0x0b0c10 };
/// A chip: the light marble face.
pub const CHIP: Role = Role { sides: [0x5a5446, 0x5a5446, 0x3a352a, 0x3a352a], ground: 0xebe7e1 };
/// The chip that is on: a brass rim.
pub const CHIP_ON: Role = Role { sides: [0xc08a3e, 0xc08a3e, 0x7a5424, 0x7a5424], ground: 0xebe7e1 };

/// Draws `role` with its border box at `r` (window pixels): the ring 1 px outside, the 2 CSS px sides, the ground.
pub fn bevel(hud: &Hud, out: &mut Quads, r: [f64; 4], role: Role) {
    let [x, y, w, h] = r;
    hud.frame(out, [x - 1.0, y - 1.0, w + 2.0, h + 2.0], 1.0, hex(RING, 1.0));
    let t = hud.css(2.0);
    let [top, left, right, bottom] = role.sides.map(|c| hex(c, 1.0));
    hud.rect(out, x, y, w, t, top);
    hud.rect(out, x, y + h - t, w, t, bottom);
    hud.rect(out, x, y + t, t, h - 2.0 * t, left);
    hud.rect(out, x + w - t, y + t, t, h - 2.0 * t, right);
    hud.rect(out, x + t, y + t, w - 2.0 * t, h - 2.0 * t, hex(role.ground, 1.0));
}

/// The classic face's scale for a CSS font size of the Plus pixel face. The classic face runs wider and taller than
/// Pixelify Sans at one size, so it is drawn smaller to come near the JS's line widths.
pub fn px(size: f64) -> f64 {
    size / 13.0 * 0.85
}

/// The top of a line of `scale` text centred in a CSS line box `line` high at `y`.
pub fn line_top(hud: &Hud, font: &dfo_ui::text::Font, y: f64, line: f64, scale: f64) -> f64 {
    y + (hud.css(line) - hud.line_h(font, scale)) / 2.0
}

/// The classic face is ASCII: the JS's typographic marks are written out.
pub fn ascii(s: &str) -> String {
    s.replace('\u{b7}', "-")
        .replace(['\u{2013}', '\u{2014}'], "-")
        .replace('\u{d7}', "x")
        .replace('\u{2019}', "'")
        .replace('\u{b1}', "+/-")
}

/// The 9 px studs at a window's four outer corners.
pub fn corner_studs(r: [f64; 4]) -> [[f64; 4]; 4] {
    let s = 9.0;
    let (x1, y1) = (r[0] + r[2] - s, r[1] + r[3] - s);
    [[r[0], r[1], s, s], [x1, r[1], s, s], [r[0], y1, s, s], [x1, y1, s, s]]
}

/// A brass stud: a lit rim, a shadowed foot, a dark socket with a bright pin.
fn stud(hud: &Hud, out: &mut Quads, r: [f64; 4]) {
    hud.rect(out, r[0], r[1], r[2], r[3], hex(0x7a5424, 1.0));
    hud.rect(out, r[0], r[1], r[2] - 1.0, r[3] - 1.0, hex(0xf3cf86, 1.0));
    hud.rect(out, r[0] + 1.0, r[1] + 1.0, r[2] - 2.0, r[3] - 2.0, hex(0xc08a3e, 1.0));
    hud.rect(out, r[0] + 3.0, r[1] + 3.0, 3.0, 3.0, hex(0x3d2a12, 1.0));
    hud.rect(out, r[0] + 4.0, r[1] + 4.0, 1.0, 1.0, hex(0xf3cf86, 1.0));
}

/// The studs at the four corners of `r`.
pub fn studs(hud: &Hud, out: &mut Quads, r: [f64; 4]) {
    for c in corner_studs(r) {
        stud(hud, out, c);
    }
}

/// The Plus window's frame (a pale outline, a brass edge fading in, a dark rule and lip, the corner studs) around the
/// border box `r`; the caller lays its ground from `r` inset 5.
pub fn window_frame(hud: &Hud, out: &mut Quads, r: [f64; 4]) {
    let [x0, y0, w, h] = r;
    for (i, c) in [0x9a9079, 0x7a7260, 0x5a5446, RING].into_iter().enumerate() {
        let d = i as f64;
        hud.frame(out, [x0 + d, y0 + d, w - 2.0 * d, h - 2.0 * d], 1.0, hex(c, 1.0));
    }
    hud.frame(out, [x0 - 1.0, y0 - 1.0, w + 2.0, h + 2.0], 1.0, hex(0xc2b79a, 1.0));
    hud.frame(out, [x0 + 4.0, y0 + 4.0, w - 8.0, h - 8.0], 1.0, hex(0x16140f, 1.0));
    studs(hud, out, [x0 - 1.0, y0 - 1.0, w + 2.0, h + 2.0]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_studs_sit_on_the_outer_corners() {
        let st = corner_studs([193.0, 36.0, 574.0, 528.0]);
        assert_eq!(st[0], [193.0, 36.0, 9.0, 9.0]);
        assert_eq!(st[3], [758.0, 555.0, 9.0, 9.0]);
    }

    #[test]
    fn the_ascii_face_writes_marks_out() {
        assert_eq!(ascii("avg 1.5 \u{b7} crit 1\u{2013}3 \u{d7}2 \u{b1}0"), "avg 1.5 - crit 1-3 x2 +/-0");
    }

    #[test]
    fn a_bevel_stands_in_its_ring() {
        let hud = Hud::new(960.0, 600.0);
        let mut q = Quads::new();
        bevel(&hud, &mut q, [10.0, 10.0, 20.0, 20.0], PANEL);
        assert_eq!((q[0].x, q[0].y, q[0].w), (9.0, 9.0, 22.0));
        assert_eq!(q.last().map(|g| (g.x, g.w)), Some((12.0, 16.0)));
    }
}
