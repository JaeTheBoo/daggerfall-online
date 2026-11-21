//! The arena's HUD drawn (src/ui/arena/arenaHud.js drawArenaHud and ARENA_HUD_CSS): the plate at the top centre, my
//! side's rows left and the other's right (name, darling or villain tag, how it went out, its health track), the timer
//! and the `vs` between, my stamina, the crowd's meter, the yield hint, the crowd's bark, and the stands' cheer and boo
//! presses while I watch a relay's bout. Sizes are the CSS's, in the overlays' frame (dfo-ui-world gate `Hud`).

use dfo_arena::arena::scenes::{HudModel, HudRow, ARENA_HUD_WIDTH};
use dfo_ui::text::Font;
use dfo_ui::Quads;
use dfo_ui_world::canvas::hex;
use dfo_ui_world::gate::Hud;

const INK: u32 = 0xefe8d6;
const MINE: u32 = 0xf3cf86;
const OUT: u32 = 0xd98074;
const EDGE: u32 = 0x5a5446;
const TRACK_EDGE: u32 = 0x3a352a;
const HEALTH: u32 = 0xb53a2e;
const STAMINA: u32 = 0x2f9152;
const CROWD: u32 = 0xc08a3e;
const BOO_EDGE: u32 = 0x6b3a32;

/// The stands' presses as drawn: cheer's and boo's boxes, window pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StandsHit {
    pub cheer: [f64; 4],
    pub boo: [f64; 4],
}

/// Which press, if any, a click at `(x, y)` lands on: 1 cheer, -1 boo.
pub fn stands_press(hit: &StandsHit, x: f64, y: f64) -> Option<i64> {
    let inside = |[rx, ry, rw, rh]: [f64; 4]| x >= rx && x < rx + rw && y >= ry && y < ry + rh;
    if inside(hit.cheer) {
        Some(1)
    } else if inside(hit.boo) {
        Some(-1)
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
fn track(out: &mut Quads, hud: Hud, x: f64, y: f64, w: f64, h: f64, frac: f64, fill: u32, right: bool) {
    hud.rect(out, x, y, w, h, [5.0 / 255.0, 6.0 / 255.0, 8.0 / 255.0, 0.75]);
    let fw = (w - 2.0) * frac.clamp(0.0, 1.0);
    let fx = if right { x + w - 1.0 - fw } else { x + 1.0 };
    hud.rect(out, fx, y + 1.0, fw, h - 2.0, hex(fill, 1.0));
    hud.frame(out, [x, y, w, h], 1.0, hex(TRACK_EDGE, 1.0));
}

#[allow(clippy::too_many_arguments)]
fn row(out: &mut Quads, font: &Font, hud: Hud, r: &HudRow, x: f64, y: f64, w: f64, right: bool) -> f64 {
    let s = 0.9;
    let gap = hud.css(6.0);
    let mut head = Vec::new();
    if !r.team.is_empty() {
        head.push((String::from("|"), if r.team == "red" { 0xc23a2b } else { 0x3768b8 }, s));
    }
    let name_c = if r.you { MINE } else { INK };
    let tag_w = if r.tag.is_empty() { 0.0 } else { hud.text_w(font, r.tag, 0.7) + gap };
    let out_w = if r.out.is_empty() { 0.0 } else { hud.text_w(font, &r.out.to_uppercase(), 0.7) + gap };
    let name = hud.fit(font, &r.name, s, (w - tag_w - out_w).max(hud.css(20.0)));
    head.push((name, name_c, s));
    if !r.tag.is_empty() {
        head.push((r.tag.to_string(), MINE, 0.7));
    }
    if !r.out.is_empty() {
        head.push((r.out.to_uppercase(), OUT, 0.7));
    }
    let alpha = if r.out.is_empty() { 1.0 } else { 0.6 };
    let total: f64 = head.iter().map(|(t, _, sc)| hud.text_w(font, t, *sc) + gap).sum::<f64>() - gap;
    let mut cx = if right { x + w - total } else { x };
    for (t, c, sc) in &head {
        hud.text(out, font, t, cx, y, *sc, hex(*c, alpha));
        cx += hud.text_w(font, t, *sc) + gap;
    }
    let ty = y + hud.line_h(font, s) + hud.css(2.0);
    let th = hud.css(10.0);
    track(out, hud, x, ty, w, th, r.frac, HEALTH, right);
    ty + th - y
}

/// Draw `m` (arenaHud.js drawArenaHud); answers the stands' presses where drawn.
pub fn draw_arena_hud(out: &mut Quads, font: &Font, hud: Hud, m: &HudModel) -> Option<StandsHit> {
    let w = hud.css(ARENA_HUD_WIDTH).min(hud.w * 0.94);
    let x = (hud.w - w) / 2.0;
    let top = hud.css(18.0 + 28.0 + 12.0);
    let (px, py) = (hud.css(10.0), hud.css(6.0));
    let inner = w - 2.0 * px;
    let mid_w = hud.css(64.0);
    let side_w = (inner - mid_w) / 2.0;
    // the plate's height: the taller side, then stamina and the crowd and the hint
    let row_h = hud.line_h(font, 0.9) + hud.css(2.0 + 10.0);
    let rows = m.left.len().max(m.right.len()).max(1) as f64;
    let sides_h = rows * row_h + (rows - 1.0) * hud.css(4.0);
    let stam_h = if m.stamina.is_some() { hud.css(4.0) + hud.line_h(font, 0.7) } else { 0.0 };
    let crowd_h = if m.crowd.is_some() { hud.css(5.0) + hud.line_h(font, 0.7) } else { 0.0 };
    let hint_h = if m.hint.is_empty() { 0.0 } else { hud.css(5.0) + hud.line_h(font, 0.8) };
    let plate_h = py * 2.0 + sides_h + stam_h + crowd_h + hint_h;
    hud.rect(out, x, top, w, plate_h, [12.0 / 255.0, 14.0 / 255.0, 18.0 / 255.0, 0.78]);
    hud.frame(out, [x, top, w, plate_h], hud.css(2.0), hex(EDGE, 1.0));
    let (lx, rx) = (x + px, x + px + side_w + mid_w);
    let mut y = top + py;
    for (i, r) in m.left.iter().enumerate() {
        row(out, font, hud, r, lx, y + i as f64 * (row_h + hud.css(4.0)), side_w, false);
    }
    for (i, r) in m.right.iter().enumerate() {
        row(out, font, hud, r, rx, y + i as f64 * (row_h + hud.css(4.0)), side_w, true);
    }
    // the timer in its box, `vs` under it
    let cx = lx + side_w + mid_w / 2.0;
    let tw = hud.text_w(font, &m.timer, 1.2) + hud.css(12.0);
    let th = hud.line_h(font, 1.2) + hud.css(2.0);
    hud.frame(out, [cx - tw / 2.0, y, tw, th], 1.0, hex(EDGE, 1.0));
    hud.text_c(out, font, &m.timer, cx, y + hud.css(1.0), 1.2, hex(INK, 1.0));
    hud.text_c(out, font, &m.vs.to_uppercase(), cx, y + th + hud.css(2.0), 0.7, hex(INK, 0.85));
    y += sides_h;
    let label_w = hud.css(64.0);
    if let Some(st) = m.stamina {
        y += hud.css(4.0);
        hud.text(out, font, dfo_arena::arena::text::hud::STAMINA, lx, y, 0.7, hex(INK, 1.0));
        let lh = hud.line_h(font, 0.7);
        track(out, hud, lx + label_w, y + (lh - hud.css(6.0)) / 2.0, inner - label_w, hud.css(6.0), st, STAMINA, false);
        y += lh;
    }
    if let Some(c) = &m.crowd {
        y += hud.css(5.0);
        let lh = hud.line_h(font, 0.7);
        hud.text(out, font, dfo_arena::arena::text::hud::CROWD, lx, y, 0.7, hex(INK, 1.0));
        let word_w = hud.css(74.0);
        let tw = inner - label_w - word_w - hud.css(8.0);
        let ty = y + (lh - hud.css(8.0)) / 2.0;
        track(out, hud, lx + label_w, ty, tw, hud.css(8.0), c.frac, CROWD, false);
        hud.rect(out, lx + label_w + tw / 2.0 - 1.0, ty - 2.0, 2.0, hud.css(8.0) + 4.0, hex(INK, 0.6));
        let ww = hud.text_w(font, c.word, 0.7);
        hud.text(out, font, c.word, lx + inner - ww, y, 0.7, hex(INK, 1.0));
        y += lh;
    }
    if !m.hint.is_empty() {
        y += hud.css(5.0);
        hud.text_c(out, font, m.hint, x + w / 2.0, y, 0.8, hex(MINE, 1.0));
    }
    let mut below = top + plate_h;
    if !m.bark.is_empty() {
        below += hud.css(4.0);
        hud.text_c(out, font, &m.bark, x + w / 2.0, below, 0.9, hex(INK, 1.0));
        below += hud.line_h(font, 0.9);
    }
    let s = m.stands.as_ref()?;
    below += hud.css(6.0);
    let (bw, bh, gap) = (hud.css(96.0).max(hud.css(24.0)), hud.css(36.0), hud.css(10.0));
    let alpha = if s.ready { 1.0 } else { 0.55 };
    let press = |out: &mut Quads, bx: f64, word: &str, key: &str, edge: u32| {
        hud.rect(out, bx, below, bw, bh, [12.0 / 255.0, 14.0 / 255.0, 18.0 / 255.0, 0.82 * alpha]);
        hud.frame(out, [bx, below, bw, bh], hud.css(2.0), hex(edge, alpha));
        let label = format!("{word} ({key})");
        hud.text_c(out, font, &label, bx + bw / 2.0, below + (bh - hud.line_h(font, 0.9)) / 2.0, 0.9, hex(INK, alpha));
        [bx, below, bw, bh]
    };
    let left = hud.w / 2.0 - gap / 2.0 - bw;
    let cheer = press(out, left, s.cheer, s.cheer_key, EDGE);
    let boo = press(out, hud.w / 2.0 + gap / 2.0, s.boo, s.boo_key, BOO_EDGE);
    Some(StandsHit { cheer, boo })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_finds_its_press() {
        let h = StandsHit { cheer: [0.0, 0.0, 10.0, 10.0], boo: [20.0, 0.0, 10.0, 10.0] };
        assert_eq!(stands_press(&h, 5.0, 5.0), Some(1));
        assert_eq!(stands_press(&h, 25.0, 5.0), Some(-1));
        assert_eq!(stands_press(&h, 15.0, 5.0), None);
    }
}
