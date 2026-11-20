//! Classic FNT fonts (FONT0000..FONT0004.FNT), ported from `src/formats/fntFile.js` (DFU's FntFile.cs).
//!
//! The header is `FixedWidth u16, FixedHeight u16`, then 240 entries `{ dataOffset u16, glyphWidth u16 }`. Each glyph
//! is 32 bytes at its offset: 16 rows of 2 bytes, the LEFT 8 pixels from the row's odd byte and the RIGHT 8 from its
//! even byte, each byte read most significant bit first. Glyph 0 is ASCII 33 ('!').

use crate::le::u16_at;
use crate::Result;

pub const FNT_GLYPH_COUNT: usize = 240;
pub const FNT_GLYPH_BYTES: usize = 32;
pub const FNT_GLYPH_DIM: usize = 16;
/// DaggerfallFont's defaultAsciiStart: glyph 0 is this character code.
pub const FNT_ASCII_START: u32 = 33;
/// The classic glyph spacing in pixels.
pub const FNT_GLYPH_SPACING: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FntGlyph {
    pub width: u16,
    /// The glyph's 32 bytes, cut short where the file ends (a missing byte reads as 0, as `undefined` does in the JS).
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FntFile {
    pub fixed_width: u16,
    pub fixed_height: u16,
    pub glyphs: Vec<FntGlyph>,
}

impl FntFile {
    /// Reads a font. Fails where the JS `load` throws: a header or glyph-table read past the end.
    pub fn load(bytes: &[u8]) -> Result<Self> {
        let fixed_width = u16_at(bytes, 0)?;
        let fixed_height = u16_at(bytes, 2)?;
        let mut glyphs = Vec::with_capacity(FNT_GLYPH_COUNT);
        for i in 0..FNT_GLYPH_COUNT {
            let o = 4 + i * 4;
            let offset = u16_at(bytes, o)? as usize;
            let width = u16_at(bytes, o + 2)?;
            // `subarray` clamps to the bytes there are
            let start = offset.min(bytes.len());
            let end = (offset + FNT_GLYPH_BYTES).min(bytes.len());
            glyphs.push(FntGlyph { width, data: bytes[start..end].to_vec() });
        }
        Ok(Self { fixed_width, fixed_height, glyphs })
    }

    /// 16x16 pixel indices for one glyph, top row first: `color_index` where the bit is set, 0 elsewhere. `None` for an
    /// index outside 0..240.
    pub fn glyph_pixels(&self, index: i32, color_index: u8) -> Option<Vec<u8>> {
        let g = self.glyphs.get(usize::try_from(index).ok()?)?;
        let mut out = vec![0u8; FNT_GLYPH_DIM * FNT_GLYPH_DIM];
        let byte = |k: usize| g.data.get(k).copied().unwrap_or(0);
        for y in 0..FNT_GLYPH_DIM {
            for (half, b) in [(0, byte(y * 2 + 1)), (8, byte(y * 2))] {
                for x in 0..8 {
                    if b & (0x80 >> x) != 0 {
                        out[y * FNT_GLYPH_DIM + half + x] = color_index;
                    }
                }
            }
        }
        Some(out)
    }

    /// A glyph's width in pixels; 0 outside 0..240.
    pub fn glyph_width(&self, index: i32) -> u16 {
        usize::try_from(index).ok().and_then(|i| self.glyphs.get(i)).map_or(0, |g| g.width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halves_swap_and_bits_read_msb_first() {
        let mut b = vec![0u8; 4 + FNT_GLYPH_COUNT * 4];
        b[0] = 8;
        b[2] = 11;
        let off = b.len();
        b[4..6].copy_from_slice(&(off as u16).to_le_bytes());
        b[6] = 5;
        let mut glyph = [0u8; 32];
        glyph[0] = 0x01; // row 0 even byte: right half, last pixel (x 15)
        glyph[1] = 0x80; // row 0 odd byte: left half, first pixel (x 0)
        b.extend_from_slice(&glyph);
        let f = FntFile::load(&b).unwrap();
        assert_eq!((f.fixed_width, f.fixed_height, f.glyph_width(0)), (8, 11, 5));
        let px = f.glyph_pixels(0, 7).unwrap();
        assert_eq!((px[0], px[15], px.iter().filter(|&&p| p != 0).count()), (7, 7, 2));
        assert!(f.glyph_pixels(240, 7).is_none() && f.glyph_pixels(-1, 7).is_none());
        assert!(FntFile::load(&b[..100]).is_err());
    }
}
