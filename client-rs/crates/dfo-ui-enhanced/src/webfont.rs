//! The Plus skin's own faces: the JS sets Enhanced Plus in `Pixelify Five` (Pixelify Sans, Silkscreen's 5, DFO's own
//! 2 and Z; `src/ui/pixelifyFive.js`). The TrueType files are vendored in `fonts/` with their licences; each face is
//! rasterised once at its CSS size into a white atlas the app uploads, and words are drawn glyph by glyph from it.
//!
//! The three `Face`s stand for the CSS's sizes: Title 20px at weight 400 (the `h2`s' 300 resolves to the face's 400),
//! Body 15px and Small 12px at 500. Line boxes are CSS's `line-height: normal`, the face's ascent plus descent (1.2em).
//! Departures: one size per `Face` (the CSS also sets 11, 14 and 16px); a word set all in capitals takes the CSS's
//! letter-spacing (0.18em for a title, 0.12em else), as nearly every uppercase label in the skin's sheet does; the
//! glyphs are cut out at half cover (dfo-ui's textured quads), not smoothed.

use std::collections::HashMap;

use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
use dfo_ui::image::UiImage;
use dfo_ui::{Quad, Quads, TexId};

const SANS_400: &[u8] = include_bytes!("../fonts/PixelifySans-400.ttf");
const SANS_500: &[u8] = include_bytes!("../fonts/PixelifySans-500.ttf");
const FIVE: &[u8] = include_bytes!("../fonts/pixelify-five.ttf");
const TWO_Z: &[u8] = include_bytes!("../fonts/pixelify-glyphs.ttf");

/// The atlas's width, pixels.
const ATLAS_W: u32 = 512;

/// One glyph's place in its atlas and how it stands on the line: `left`/`top` from the pen and the line box's top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glyph {
    pub uv: [f64; 4],
    pub w: f64,
    pub h: f64,
    pub left: f64,
    pub top: f64,
    pub advance: f64,
}

/// A face at one size: its glyphs, the line box's height and the texture the app uploaded its atlas as.
#[derive(Debug, Clone)]
pub struct WebFace {
    pub tex: TexId,
    pub px: f64,
    pub line_h: f64,
    /// The letter-spacing a word in capitals takes, pixels.
    pub caps_tracking: f64,
    glyphs: HashMap<char, Glyph>,
}

/// A face rasterised, before its atlas is uploaded.
pub struct Raster {
    pub atlas: UiImage,
    pub px: f64,
    pub line_h: f64,
    glyphs: HashMap<char, Glyph>,
}

/// The font a character is drawn from: the 5 and the 2 and Z have faces of their own, ahead of Pixelify Sans.
fn source(ch: char, sans: &'static [u8]) -> &'static [u8] {
    match ch {
        '5' => FIVE,
        '2' | 'Z' => TWO_Z,
        _ => sans,
    }
}

/// A glyph's cover before packing: its character, cover, width, height, left, top and advance.
type Cell = (char, Vec<f32>, u32, u32, f64, f64, f64);

/// Every character Pixelify Sans holds, at `px` (the CSS font-size) in the weight given.
pub fn rasterise(px: f64, weight: u16) -> Raster {
    let sans = if weight >= 500 { SANS_500 } else { SANS_400 };
    let main = FontRef::try_from_slice(sans).expect("vendored Pixelify Sans");
    let em = |f: &FontRef| f.units_per_em().unwrap_or(1000.0) as f64;
    let ascent = main.ascent_unscaled() as f64 / em(&main) * px;
    let line_h = (main.ascent_unscaled() - main.descent_unscaled()) as f64 / em(&main) * px;
    let mut chars: Vec<char> = main.codepoint_ids().map(|(_, c)| c).collect();
    chars.sort_unstable();
    chars.dedup();
    // shelf packing: each glyph's cover, one pixel apart
    let mut cells: Vec<Cell> = Vec::new();
    for &ch in &chars {
        let font = FontRef::try_from_slice(source(ch, sans)).expect("vendored face");
        let scale = PxScale::from((px * font.height_unscaled() as f64 / em(&font)) as f32);
        let id = font.glyph_id(ch);
        let advance = font.as_scaled(scale).h_advance(id) as f64;
        let Some(outline) = font.outline_glyph(id.with_scale_and_position(scale, point(0.0, ascent as f32))) else {
            cells.push((ch, Vec::new(), 0, 0, 0.0, 0.0, advance));
            continue;
        };
        let b = outline.px_bounds();
        let (w, h) = (b.width() as u32, b.height() as u32);
        let mut cover = vec![0.0f32; (w * h) as usize];
        outline.draw(|x, y, c| {
            if x < w && y < h {
                cover[(y * w + x) as usize] = c;
            }
        });
        cells.push((ch, cover, w, h, b.min.x as f64, b.min.y as f64, advance));
    }
    let (mut x, mut y, mut row_h) = (1u32, 1u32, 0u32);
    let mut places = Vec::with_capacity(cells.len());
    for (_, _, w, h, ..) in &cells {
        if x + w + 1 > ATLAS_W {
            (x, y, row_h) = (1, y + row_h + 1, 0);
        }
        places.push((x, y));
        x += w + 1;
        row_h = row_h.max(*h);
    }
    let atlas_h = (y + row_h + 1).next_power_of_two();
    let mut rgba = vec![0u8; (ATLAS_W * atlas_h * 4) as usize];
    let mut glyphs = HashMap::with_capacity(cells.len());
    for ((ch, cover, w, h, left, top, advance), (gx, gy)) in cells.into_iter().zip(places) {
        for yy in 0..h {
            for xx in 0..w {
                let o = (((gy + yy) * ATLAS_W + gx + xx) * 4) as usize;
                rgba[o..o + 3].fill(255);
                rgba[o + 3] = (cover[(yy * w + xx) as usize].clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
        let (aw, ah) = (ATLAS_W as f64, atlas_h as f64);
        let uv = [gx as f64 / aw, gy as f64 / ah, (gx + w) as f64 / aw, (gy + h) as f64 / ah];
        glyphs.insert(ch, Glyph { uv, w: w as f64, h: h as f64, left, top, advance });
    }
    Raster { atlas: UiImage { width: ATLAS_W, height: atlas_h, rgba }, px, line_h, glyphs }
}

impl Raster {
    /// The face, its atlas uploaded as `tex`.
    pub fn face(self, tex: TexId, caps_em: f64) -> WebFace {
        WebFace { tex, px: self.px, line_h: self.line_h, caps_tracking: self.px * caps_em, glyphs: self.glyphs }
    }
}

/// Every letter of `text` a capital or not a letter, with at least one capital.
fn in_capitals(text: &str) -> bool {
    text.chars().any(char::is_uppercase) && !text.chars().any(char::is_lowercase)
}

impl WebFace {
    fn glyph(&self, ch: char) -> Option<&Glyph> {
        self.glyphs.get(&ch)
    }

    /// The characters drawn for `text`: a mark the face lacks is folded to the ASCII the FNT faces use.
    pub fn chars(&self, text: &str) -> Vec<char> {
        text.chars()
            .flat_map(|ch| {
                if self.glyphs.contains_key(&ch) {
                    vec![ch]
                } else {
                    crate::sheet::fold_typography(&ch.to_string()).chars().collect()
                }
            })
            .collect()
    }

    fn tracking(&self, text: &str) -> f64 {
        if in_capitals(text) {
            self.caps_tracking
        } else {
            0.0
        }
    }

    /// `text`'s advance, letter-spacing included (CSS adds it after every character).
    pub fn width(&self, text: &str) -> f64 {
        let t = self.tracking(text);
        dfo_js::sum(self.chars(text).iter().map(|&c| self.glyph(c).map_or(0.0, |g| g.advance) + t))
    }

    /// One quad a glyph, the line box's top-left at `(x, y)`.
    pub fn draw(&self, out: &mut Quads, text: &str, x: f64, y: f64, color: [f64; 4]) {
        let t = self.tracking(text);
        let mut pen = x;
        for c in self.chars(text) {
            let Some(g) = self.glyph(c) else { continue };
            if g.w > 0.0 {
                let (gx, gy) = ((pen + g.left).round(), (y + g.top).round());
                // soft: the cover's edge blends as the browser's text does, where the half-alpha cut chips it
                out.push(Quad { tex: Some(self.tex), x: gx, y: gy, w: g.w, h: g.h, uv: g.uv, color }.soft());
            }
            pen += g.advance + t;
        }
    }
}

/// The three faces the Plus skin's screens draw with.
#[derive(Debug, Clone)]
pub struct WebFaces {
    pub title: WebFace,
    pub body: WebFace,
    pub small: WebFace,
    /// The small face at 0.06em (the pack's tabs), on the small face's atlas.
    pub tight: WebFace,
}

impl WebFaces {
    /// Rasterise the three sizes and upload each atlas with `up`.
    pub fn load(up: &mut dyn FnMut(&UiImage) -> TexId) -> WebFaces {
        let mut face = |px: f64, weight: u16, caps_em: f64| {
            let r = rasterise(px, weight);
            let tex = up(&r.atlas);
            r.face(tex, caps_em)
        };
        let small = face(12.0, 500, 0.12);
        let tight = WebFace { caps_tracking: small.px * 0.06, ..small.clone() };
        WebFaces { title: face(20.0, 400, 0.18), body: face(15.0, 500, 0.12), small, tight }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_faces_hold_the_latin_letters_and_the_line_box_is_css_normal() {
        let r = rasterise(12.0, 500);
        for ch in ('a'..='z').chain('A'..='Z').chain('0'..='9').chain(['\u{b7}', ' ']) {
            assert!(r.glyphs.contains_key(&ch), "{ch:?}");
        }
        assert!((r.line_h - 14.4).abs() < 1e-6, "ascent 920 + descent 280 over 1000");
        let f = r.face(TexId(1), 0.12);
        // the five, the two and the Z come from their own faces: each has ink and an advance
        for ch in ['5', '2', 'Z'] {
            let g = f.glyph(ch).unwrap();
            assert!(g.w > 0.0 && g.advance > 0.0, "{ch:?}");
        }
        // capitals take the letter-spacing, mixed case none
        let n = "PACK".chars().count() as f64;
        let plain: f64 = "PACK".chars().map(|c| f.glyph(c).unwrap().advance).sum();
        assert!((f.width("PACK") - plain - n * 12.0 * 0.12).abs() < 1e-9);
        // a mark the face lacks folds to ASCII
        assert_eq!(
            f.chars("a\u{2192}b"),
            if f.glyphs.contains_key(&'\u{2192}') { vec!['a', '\u{2192}', 'b'] } else { vec!['a', '-', '>', 'b'] }
        );
    }
}
