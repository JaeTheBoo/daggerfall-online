//! DFU's virtual 320x200 screen on the window, ported from `src/ui/native/nativePanel.js`: an integer scale (at least
//! 1) and a centred letterbox, so classic art stays crisp.

pub const NATIVE_W: f64 = 320.0;
pub const NATIVE_H: f64 = 200.0;
/// DFU's DaggerfallDefaultTextColor (243, 239, 44).
pub const DEFAULT_TEXT_COLOR: [f64; 4] = [243.0 / 255.0, 239.0 / 255.0, 44.0 / 255.0, 1.0];
/// DFU's DaggerfallDefaultShadowColor (93, 77, 12).
pub const DEFAULT_SHADOW_COLOR: [f64; 4] = [93.0 / 255.0, 77.0 / 255.0, 12.0 / 255.0, 1.0];

/// The mapping from virtual to window pixels: `window = o + virtual * s`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub s: f64,
    pub ox: f64,
    pub oy: f64,
}

/// `nativeMetrics(canvas)`.
pub fn native_metrics(width: f64, height: f64) -> Metrics {
    let s = (width / NATIVE_W).min(height / NATIVE_H).floor().max(1.0);
    Metrics { s, ox: ((width - NATIVE_W * s) / 2.0).floor(), oy: ((height - NATIVE_H * s) / 2.0).floor() }
}

/// `pointToNative`: a window point in virtual pixels, or `None` outside the 320x200 panel.
pub fn point_to_native(m: Metrics, px: f64, py: f64) -> Option<(f64, f64)> {
    let (x, y) = ((px - m.ox) / m.s, (py - m.oy) / m.s);
    (x >= 0.0 && y >= 0.0 && x < NATIVE_W && y < NATIVE_H).then_some((x, y))
}

use crate::hud::Art;
use crate::{Quad, Quads, FULL_UV, WHITE};

/// `drawImg`: a picture at virtual `(x, y)` at its own size.
pub fn draw_img(out: &mut Quads, art: Art, m: Metrics, x: f64, y: f64) {
    draw_img_crop(out, art, m, [0.0, 0.0, art.w, art.h], [x, y, art.w, art.h]);
}

/// `drawImgSub`: the picture's own sub-rect `[x, y, w, h]` drawn back at the same virtual place.
pub fn draw_img_sub(out: &mut Quads, art: Art, m: Metrics, r: [f64; 4]) {
    draw_img_crop(out, art, m, r, r);
}

/// `drawImgCrop`: source rect `src` of the picture (its pixels) into virtual rect `dst`.
pub fn draw_img_crop(out: &mut Quads, art: Art, m: Metrics, src: [f64; 4], dst: [f64; 4]) {
    let [sx, sy, sw, sh] = src;
    let uv = [sx / art.w, sy / art.h, (sx + sw) / art.w, (sy + sh) / art.h];
    out.push(Quad {
        tex: Some(art.tex),
        x: m.ox + dst[0] * m.s,
        y: m.oy + dst[1] * m.s,
        w: dst[2] * m.s,
        h: dst[3] * m.s,
        uv,
        color: WHITE,
    });
}

/// `drawRect`: a flat colour in virtual pixels.
pub fn draw_rect(out: &mut Quads, m: Metrics, x: f64, y: f64, w: f64, h: f64, color: [f64; 4]) {
    out.push(Quad { tex: None, x: m.ox + x * m.s, y: m.oy + y * m.s, w: w * m.s, h: h * m.s, uv: FULL_UV, color });
}

/// `drawMenuBackdrop`: one solid quad over the whole window (black for DaggerfallBaseWindow's parent panel; clear for
/// `drawScreenDimBackdrop`, DFU's ScreenDimColor, which paints nothing but is still drawn).
pub fn draw_backdrop(out: &mut Quads, width: f64, height: f64, color: [f64; 4]) {
    out.push(Quad { tex: None, x: 0.0, y: 0.0, w: width, h: height, uv: FULL_UV, color });
}

/// DaggerfallBaseWindow's parent panel.
pub const BLACK: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
/// DaggerfallPopupWindow.ScreenDimColor: Color.clear.
pub const SCREEN_DIM: [f64; 4] = [0.0, 0.0, 0.0, 0.0];
