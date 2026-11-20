//! Classic bitmap-font text, ported from `src/ui/text.js` (DFU's DaggerfallFont + TextLabel), `wrapText` from
//! `src/ui/talkWindow.js` and `shadowText` from `src/ui/native/nativePanel.js`.
//!
//! One white atlas a font (240 glyphs, 16 columns of 16x16 cells); each draw tints it. A string is folded to ASCII
//! first (every code above 127 becomes '?'), glyph = code - 33. A code with no glyph is DRAWN as a space and MEASURED
//! as '?'. A measured glyph advances its width + 1 (the trailing spacing included); a drawn space advances
//! `FixedWidth - 1` with no spacing, DFU's own asymmetry.
//!
//! Departures: the SDF arm (a UI pack's or a locale's TrueType face) is not ported, so every font draws its classic
//! glyphs; `wrap_text` breaks at spaces only (the JS also breaks CJK runs between characters, so a long CJK run
//! wraps there and stays one word here).

use dfo_assets::fnt::{FntFile, FNT_ASCII_START, FNT_GLYPH_COUNT, FNT_GLYPH_DIM, FNT_GLYPH_SPACING};

use crate::native::{Metrics, DEFAULT_SHADOW_COLOR, DEFAULT_TEXT_COLOR};
use crate::{Quad, Quads, TexId};

pub const ATLAS_COLS: usize = 16;
pub const ATLAS_ROWS: usize = FNT_GLYPH_COUNT / ATLAS_COLS;
pub const FNT_SPACE_CODE: u32 = 32;
pub const FNT_ERROR_CODE: u32 = 63;

/// A font ready to draw: the FNT and its uploaded atlas.
pub struct Font {
    pub fnt: FntFile,
    pub tex: TexId,
}

/// The white atlas: `(width, height, rgba)`, top row first.
pub fn build_font_atlas(fnt: &FntFile) -> (u32, u32, Vec<u8>) {
    let (w, h) = (ATLAS_COLS * FNT_GLYPH_DIM, ATLAS_ROWS * FNT_GLYPH_DIM);
    let mut rgba = vec![0u8; w * h * 4];
    for gi in 0..FNT_GLYPH_COUNT {
        let px = fnt.glyph_pixels(gi as i32, 255).expect("glyph index in range");
        let (cx, cy) = ((gi % ATLAS_COLS) * FNT_GLYPH_DIM, (gi / ATLAS_COLS) * FNT_GLYPH_DIM);
        for y in 0..FNT_GLYPH_DIM {
            for x in 0..FNT_GLYPH_DIM {
                if px[y * FNT_GLYPH_DIM + x] != 0 {
                    let o = ((cy + y) * w + cx + x) * 4;
                    rgba[o..o + 4].fill(255);
                }
            }
        }
    }
    (w as u32, h as u32, rgba)
}

/// `Encoding.ASCII`'s fold: a code above 127 becomes '?'.
fn ascii_fold(ch: char) -> u32 {
    // A JS string's charCodeAt(0) of an astral character is a surrogate, above 127 too.
    let code = ch as u32;
    if code > 127 {
        FNT_ERROR_CODE
    } else {
        code
    }
}

/// The space, or one of the 240 glyphs from code 33.
fn has_glyph(code: u32) -> bool {
    code == FNT_SPACE_CODE || (FNT_ASCII_START..FNT_ASCII_START + FNT_GLYPH_COUNT as u32).contains(&code)
}

fn space_width(fnt: &FntFile) -> f64 {
    fnt.fixed_width as f64 - 1.0
}

/// `measureText`: the string's width at scale 1, each glyph's spacing included.
pub fn measure_text(fnt: &FntFile, text: &str) -> f64 {
    let mut w = 0.0;
    for ch in text.chars() {
        let mut code = ascii_fold(ch);
        if !has_glyph(code) {
            code = FNT_ERROR_CODE;
        }
        let gw = if code == FNT_SPACE_CODE {
            space_width(fnt)
        } else {
            fnt.glyph_width((code - FNT_ASCII_START) as i32) as f64
        };
        w += gw + FNT_GLYPH_SPACING as f64;
    }
    w
}

/// `drawText`: one quad a visible glyph at window pixel `(x, y)` (top-left), `scale` window pixels a font pixel.
/// Answers the drawn advance.
pub fn draw_text(out: &mut Quads, font: &Font, text: &str, x: f64, y: f64, scale: f64, color: [f64; 4]) -> f64 {
    let fnt = &font.fnt;
    let (cell, cols, rows) = (FNT_GLYPH_DIM as f64, ATLAS_COLS as f64, ATLAS_ROWS as f64);
    let mut cx = x;
    for ch in text.chars() {
        let mut code = ascii_fold(ch);
        if !has_glyph(code) {
            code = FNT_SPACE_CODE;
        }
        if code == FNT_SPACE_CODE {
            cx += space_width(fnt) * scale;
            continue;
        }
        let gi = code - FNT_ASCII_START;
        let gw = fnt.glyph_width(gi as i32) as f64;
        if gw > 0.0 {
            // the cell is 16 wide; the glyph fills its left gw columns and its top FixedHeight rows
            let (gx, gy) = ((gi % ATLAS_COLS as u32) as f64, (gi / ATLAS_COLS as u32) as f64);
            let (u0, v0) = ((gx * cell) / (cols * cell), (gy * cell) / (rows * cell));
            let (u1, v1) = (((gx + 1.0) * cell) / (cols * cell), ((gy + 1.0) * cell) / (rows * cell));
            out.push(Quad {
                tex: Some(font.tex),
                x: cx,
                y,
                w: gw * scale,
                h: fnt.fixed_height as f64 * scale,
                uv: [u0, v0, u0 + (u1 - u0) * (gw / cell), v0 + (v1 - v0) * (fnt.fixed_height as f64 / cell)],
                color,
            });
        }
        cx += (gw + FNT_GLYPH_SPACING as f64) * scale;
    }
    cx - x
}

/// `wrapText`: words greedily joined while the line measures at most `max_width`; a word wider than that stands
/// alone on its line.
pub fn wrap_text(fnt: &FntFile, text: &str, max_width: f64) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        let probe = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if !line.is_empty() && measure_text(fnt, &probe) > max_width {
            lines.push(std::mem::replace(&mut line, word.to_string()));
        } else {
            line = probe;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// How `shadow_text` draws a label; the default is DFU's default shadowed label.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Label {
    pub color: [f64; 4],
    pub shadow: [f64; 4],
    /// Centre the text within this many virtual pixels from `x`; `None` is left-aligned.
    pub center_in: Option<f64>,
    /// TextLabel.TextScale: the glyphs scale, the shadow offset stays in virtual pixels.
    pub scale: f64,
    /// TextLabel.ShadowPosition in virtual pixels; 0 draws no shadow at all.
    pub shadow_offset: f64,
}

impl Default for Label {
    fn default() -> Self {
        Label {
            color: DEFAULT_TEXT_COLOR,
            shadow: DEFAULT_SHADOW_COLOR,
            center_in: None,
            scale: 1.0,
            shadow_offset: 1.0,
        }
    }
}

/// `shadowText`: a label at virtual `(x, y)` through the metrics, the shadow first. Answers its virtual width.
pub fn shadow_text(out: &mut Quads, font: &Font, text: &str, m: Metrics, x: f64, y: f64, l: Label) -> f64 {
    let tw = measure_text(&font.fnt, text) * l.scale;
    let ax = l.center_in.map_or(x, |w| x + (w - tw) / 2.0);
    if l.shadow_offset != 0.0 {
        let so = l.shadow_offset;
        draw_text(out, font, text, m.ox + (ax + so) * m.s, m.oy + (y + so) * m.s, m.s * l.scale, l.shadow);
    }
    draw_text(out, font, text, m.ox + ax * m.s, m.oy + y * m.s, m.s * l.scale, l.color);
    tw
}
