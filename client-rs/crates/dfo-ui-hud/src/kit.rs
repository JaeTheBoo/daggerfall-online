//! Screen-pixel drawing for the JS's DOM HUD pieces: the JS lays these out in CSS pixels over the game, not on DFU's
//! 320x200 panel, so they draw through [`PX`] (one window pixel a unit). Text is the classic bitmap font scaled to the
//! CSS font size the JS sheet names.

use dfo_ui::native::{draw_rect, Metrics};
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::Quads;

/// Window pixels as they are.
pub const PX: Metrics = Metrics { s: 1.0, ox: 0.0, oy: 0.0 };

/// A colour from `0xRRGGBB` and an alpha.
pub const fn rgb(hex: u32, a: f64) -> [f64; 4] {
    [((hex >> 16) & 0xff) as f64 / 255.0, ((hex >> 8) & 0xff) as f64 / 255.0, (hex & 0xff) as f64 / 255.0, a]
}

/// `[x, y, w, h]` contains `(px, py)`.
pub fn in_rect([x, y, w, h]: [f64; 4], px: f64, py: f64) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

/// A filled rectangle in window pixels.
pub fn fill(out: &mut Quads, [x, y, w, h]: [f64; 4], color: [f64; 4]) {
    draw_rect(out, PX, x, y, w, h, color);
}

/// A `t`-pixel border inside `[x, y, w, h]`.
pub fn border(out: &mut Quads, [x, y, w, h]: [f64; 4], t: f64, color: [f64; 4]) {
    fill(out, [x, y, w, t], color);
    fill(out, [x, y + h - t, w, t], color);
    fill(out, [x, y + t, t, h - 2.0 * t], color);
    fill(out, [x + w - t, y + t, t, h - 2.0 * t], color);
}

/// A dashed `t`-pixel outline around `[x, y, w, h]`, `off` pixels out from it (CSS `outline: dashed; outline-offset`).
pub fn dashed(out: &mut Quads, [x, y, w, h]: [f64; 4], t: f64, off: f64, color: [f64; 4]) {
    let (x0, y0, x1, y1) = (x - off - t, y - off - t, x + w + off, y + h + off);
    let dash = 3.0 * t;
    let mut run = |horizontal: bool, fixed: f64, from: f64, to: f64| {
        let mut a = from;
        while a < to {
            let len = dash.min(to - a);
            if horizontal {
                fill(out, [a, fixed, len, t], color);
            } else {
                fill(out, [fixed, a, t, len], color);
            }
            a += dash * 2.0;
        }
    };
    run(true, y0, x0, x1 + t);
    run(true, y1, x0, x1 + t);
    run(false, x0, y0, y1 + t);
    run(false, x1, y0, y1 + t);
}

/// The font scale that draws glyphs `size` window pixels tall.
pub fn scale_for(font: &Font, size: f64) -> f64 {
    size / f64::from(font.fnt.fixed_height.max(1))
}

/// The width of `text` at `size` pixels tall.
pub fn text_w(font: &Font, text: &str, size: f64) -> f64 {
    measure_text(&font.fnt, text) * scale_for(font, size)
}

/// `text` with its top-left at `(x, y)`, `size` pixels tall. Answers its width.
pub fn text(out: &mut Quads, font: &Font, s: &str, x: f64, y: f64, size: f64, color: [f64; 4]) -> f64 {
    draw_text(out, font, s, x, y, scale_for(font, size), color)
}

/// `text` with a one-pixel drop shadow (the sheets' `text-shadow: 1px 1px 0 #050608`).
pub fn text_shadow(out: &mut Quads, font: &Font, s: &str, x: f64, y: f64, size: f64, color: [f64; 4]) -> f64 {
    text(out, font, s, x + 1.0, y + 1.0, size, rgb(0x050608, color[3]));
    text(out, font, s, x, y, size, color)
}

/// `text` centred on `cx`.
pub fn text_centred(out: &mut Quads, font: &Font, s: &str, cx: f64, y: f64, size: f64, color: [f64; 4]) -> f64 {
    let w = text_w(font, s, size);
    text_shadow(out, font, s, cx - w / 2.0, y, size, color)
}

/// `text` cut with an ellipsis to fit `w` pixels (CSS `text-overflow: ellipsis`).
pub fn ellipsis(font: &Font, s: &str, size: f64, w: f64) -> String {
    if text_w(font, s, size) <= w {
        return s.to_string();
    }
    let mut cut: String = s.to_string();
    while !cut.is_empty() && text_w(font, &format!("{cut}..."), size) > w {
        cut.pop();
    }
    format!("{cut}...")
}

/// Words wrapped to `w` pixels at `size`.
pub fn wrap(font: &Font, s: &str, size: f64, w: f64) -> Vec<String> {
    dfo_ui::text::wrap_text(&font.fnt, s, w / scale_for(font, size))
}

/// A straight `w`-pixel line from `(x0, y0)` to `(x1, y1)`, as one square a pixel step (the JS strokes it on a canvas).
pub fn line(out: &mut Quads, (x0, y0): (f64, f64), (x1, y1): (f64, f64), w: f64, color: [f64; 4]) {
    let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0);
    for i in 0..=n as usize {
        let t = i as f64 / n;
        fill(out, [x0 + (x1 - x0) * t - w / 2.0, y0 + (y1 - y0) * t - w / 2.0, w, w], color);
    }
}

/// A filled disc of radius `r` at `(cx, cy)`, one row a pixel.
pub fn disc(out: &mut Quads, (cx, cy): (f64, f64), r: f64, color: [f64; 4]) {
    let mut y = -r;
    while y < r {
        let half = (r * r - (y + 0.5) * (y + 0.5)).max(0.0).sqrt();
        fill(out, [cx - half, cy + y, half * 2.0, 1.0], color);
        y += 1.0;
    }
}

/// The stone-and-brass kit's raised frame (src/ui/enhanced/enhancedFrame.js), as the Plus sheet paints it: a 3 px drop shadow, a 1 px
/// #050608 outline, a 2 px bevel (`[top, left, right, bottom]`), then `ground` inside. Answers the inside rect.
pub fn kit_frame(
    out: &mut Quads,
    [x, y, w, h]: [f64; 4],
    bevel: [u32; 4],
    ground: [f64; 4],
    shadow: [f64; 4],
) -> [f64; 4] {
    fill(out, [x + 3.0, y + h, w, 3.0], shadow);
    fill(out, [x + w, y + 3.0, 3.0, h - 3.0], shadow);
    border(out, [x, y, w, h], 1.0, rgb(0x050608, 1.0));
    let [t, l, r, b] = bevel;
    fill(out, [x + 1.0, y + 1.0, w - 2.0, 2.0], rgb(t, 1.0));
    fill(out, [x + 1.0, y + 3.0, 2.0, h - 4.0], rgb(l, 1.0));
    fill(out, [x + w - 3.0, y + 3.0, 2.0, h - 4.0], rgb(r, 1.0));
    fill(out, [x + 3.0, y + h - 3.0, w - 6.0, 2.0], rgb(b, 1.0));
    let inner = [x + 3.0, y + 3.0, w - 6.0, h - 6.0];
    fill(out, inner, ground);
    inner
}
