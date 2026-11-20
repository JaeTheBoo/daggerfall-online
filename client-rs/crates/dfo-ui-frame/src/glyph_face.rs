//! A face for the languages the classic fonts cannot write (`src/ui/glyphFace.js`), and which system faces each
//! language asks for (`src/ui/localeFaces.js`).
//!
//! The JS rasterises a system font's glyphs into 1024 x 1024 pages as they are first asked for, in DFU's SDF font
//! metrics (a 45-point face, so a glyph's size and advance are in that face's units). Here the packer and the metrics
//! are ported whole; the rasteriser is the caller's (`measure` and `draw`), as the browser's canvas is the JS's.

use std::collections::{HashMap, HashSet};

/// Paints a glyph into its RGBA cell: the char, the cell, its row stride, and the pen's x and y.
pub type DrawGlyph<'a> = &'a mut dyn FnMut(char, &mut [u8], u32, f64, f64);

/// DFU's SDF font point size: a glyph's metrics are in these units.
pub const FACE_POINT_SIZE: f64 = 45.0;
/// Pixels a glyph is rasterised at.
pub const FACE_RASTER: f64 = 64.0;
pub const FACE_PAGE: u32 = 1024;
const PAD: u32 = 2;

/// `isControlCode`.
pub fn is_control_code(code: u32) -> bool {
    code < 32 || (0x7f..0xa0).contains(&code)
}

/// A rasterised glyph's box, as the canvas's `measureText` answers it (pixels at the raster size).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured {
    pub width: f64,
    pub left: f64,
    pub right: f64,
    pub ascent: f64,
    pub descent: f64,
}

/// A glyph in the face's units, and where its pixels are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glyph {
    pub code: u32,
    pub advance: f64,
    pub off_x: f64,
    pub off_y: f64,
    pub w: f64,
    pub h: f64,
    /// Its page, `None` for a glyph with no ink (a space).
    pub page: Option<usize>,
    pub src: [f64; 4],
}

/// One page of glyphs: white pixels, the ink in alpha.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub rgba: Vec<u8>,
    pub dirty: bool,
    x: u32,
    y: u32,
    row_h: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlyphFace {
    pub name: String,
    pub raster: f64,
    pub page: u32,
    pub glyphs: HashMap<u32, Glyph>,
    pub missing: HashSet<u32>,
    pub pages: Vec<Page>,
}

impl GlyphFace {
    pub fn new(name: &str, raster: f64, page: u32) -> Self {
        GlyphFace {
            name: name.into(),
            raster,
            page,
            glyphs: HashMap::new(),
            missing: HashSet::new(),
            pages: Vec::new(),
        }
    }

    fn new_page(&mut self) -> usize {
        let n = (self.page * self.page * 4) as usize;
        self.pages.push(Page { rgba: vec![0; n], dirty: false, x: PAD, y: PAD, row_h: 0 });
        self.pages.len() - 1
    }

    /// `add(code)`: rasterise a glyph once. `measure` answers its box; `draw(ch, page_rgba, page_w, x, y)` writes its
    /// ink with the pen's baseline origin at `(x, y)`. Answers whether the face holds it.
    pub fn add(&mut self, code: u32, measure: &mut dyn FnMut(char) -> Option<Measured>, draw: DrawGlyph) -> bool {
        if self.glyphs.contains_key(&code) {
            return true;
        }
        if self.missing.contains(&code) {
            return false;
        }
        let (Some(ch), false) = (char::from_u32(code), is_control_code(code)) else {
            self.missing.insert(code);
            return false;
        };
        let Some(mt) = measure(ch) else {
            self.missing.insert(code);
            return false;
        };
        let k = self.raster / FACE_POINT_SIZE;
        let w = (mt.left + mt.right).ceil().max(0.0) as u32;
        let h = (mt.ascent + mt.descent).ceil().max(0.0) as u32;
        let (mut src, mut at) = ([0.0; 4], None);
        if w > 0 && h > 0 {
            if w + 2 * PAD > self.page || h + 2 * PAD > self.page {
                self.missing.insert(code);
                return false;
            }
            let mut p = match self.pages.len() {
                0 => self.new_page(),
                n => n - 1,
            };
            if self.pages[p].x + w + PAD > self.page {
                let pg = &mut self.pages[p];
                pg.x = PAD;
                pg.y += pg.row_h + PAD;
                pg.row_h = 0;
            }
            if self.pages[p].y + h + PAD > self.page {
                p = self.new_page();
            }
            let size = self.page;
            let pg = &mut self.pages[p];
            draw(ch, &mut pg.rgba, size, pg.x as f64 + mt.left, pg.y as f64 + mt.ascent);
            let f = size as f64;
            src = [pg.x as f64 / f, pg.y as f64 / f, (pg.x + w) as f64 / f, (pg.y + h) as f64 / f];
            at = Some(p);
            pg.x += w + PAD;
            pg.row_h = pg.row_h.max(h);
            pg.dirty = true;
        }
        self.glyphs.insert(
            code,
            Glyph {
                code,
                advance: mt.width / k,
                off_x: -mt.left / k,
                off_y: mt.ascent / k,
                w: w as f64 / k,
                h: h as f64 / k,
                page: at,
                src,
            },
        );
        true
    }

    /// `flush`: each dirty page's pixels made white under their alpha (no dark fringe when filtered), for upload.
    pub fn flush(&mut self) -> Vec<usize> {
        let mut out = Vec::new();
        for (i, p) in self.pages.iter_mut().enumerate().filter(|(_, p)| p.dirty) {
            for px in p.rgba.chunks_exact_mut(4) {
                px[0] = 255;
                px[1] = 255;
                px[2] = 255;
            }
            p.dirty = false;
            out.push(i);
        }
        out
    }
}

/// `CLASSIC_FONT_NAMES`: the classic fonts a language's face stands in for.
pub const CLASSIC_FONT_NAMES: [&str; 5] = ["FONT0000", "FONT0001", "FONT0002", "FONT0003", "FONT0004"];

const LATIN: &[&str] = &["Segoe UI", "Noto Sans", "Roboto", "Helvetica Neue", "Arial", "DejaVu Sans", "sans-serif"];

/// `FACE_FAMILIES`: the system faces a script asks for, first found first.
pub fn face_families(script: &str) -> &'static [&'static str] {
    match script {
        "ja" => &[
            "Hiragino Sans",
            "Hiragino Kaku Gothic ProN",
            "Yu Gothic UI",
            "Yu Gothic",
            "Meiryo",
            "Noto Sans CJK JP",
            "Noto Sans JP",
            "sans-serif",
        ],
        "zh-Hans" => &[
            "PingFang SC",
            "Microsoft YaHei UI",
            "Microsoft YaHei",
            "Noto Sans CJK SC",
            "Noto Sans SC",
            "Source Han Sans SC",
            "sans-serif",
        ],
        "zh-Hant" => &[
            "PingFang TC",
            "Microsoft JhengHei UI",
            "Microsoft JhengHei",
            "Noto Sans CJK TC",
            "Noto Sans TC",
            "Source Han Sans TC",
            "sans-serif",
        ],
        "hangul" => &[
            "Apple SD Gothic Neo",
            "Malgun Gothic",
            "Noto Sans CJK KR",
            "Noto Sans KR",
            "Source Han Sans K",
            "sans-serif",
        ],
        _ => LATIN,
    }
}

/// `faceFamilyFor(code)`: the language's own list, else its script's (the locale catalogue's), else Latin.
pub fn face_family_for(code: &str, script: Option<&str>) -> &'static [&'static str] {
    let own = face_families(code);
    if !std::ptr::eq(own, LATIN) {
        return own;
    }
    face_families(script.unwrap_or("latin"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyphs_pack_on_shelves_in_face_units() {
        let mut f = GlyphFace::new("t", 64.0, 64);
        let mut measure = |_c: char| Some(Measured { width: 30.0, left: 0.0, right: 28.0, ascent: 20.0, descent: 4.0 });
        let mut draws = Vec::new();
        let mut draw = |_c: char, _p: &mut [u8], _w: u32, x: f64, y: f64| draws.push((x, y));
        assert!(f.add('a' as u32, &mut measure, &mut draw));
        assert!(f.add('b' as u32, &mut measure, &mut draw));
        assert!(f.add('c' as u32, &mut measure, &mut draw), "a new shelf");
        assert!(!f.add(7, &mut measure, &mut draw));
        assert_eq!(draws, vec![(2.0, 22.0), (32.0, 22.0), (2.0, 48.0)]);
        let g = f.glyphs[&('a' as u32)];
        assert!((g.advance - 30.0 * 45.0 / 64.0).abs() < 1e-9);
        assert_eq!(f.flush(), vec![0]);
        assert_eq!(face_family_for("uk", Some("cyrillic"))[0], "Segoe UI");
        assert_eq!(face_family_for("ja", None)[0], "Hiragino Sans");
        assert_eq!(face_family_for("zz", Some("hangul"))[0], "Apple SD Gothic Neo");
    }
}
