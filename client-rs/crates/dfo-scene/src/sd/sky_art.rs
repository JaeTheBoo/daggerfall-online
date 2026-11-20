//! src/world/superDungeon/sdSkyArt.js: the sky's signs strip and the hours' numerals (their glyphs, widths and lit cells).

use super::hall_art::SD_SIGNS;

/// A numeral glyph: its width in cells and its seven rows, each row's bits from width - 1 down to 0.
pub struct Glyph {
    pub w: i64,
    pub rows: [u32; 7],
}

/// SD_GLYPHS: I, V and X.
pub fn glyph(ch: char) -> &'static Glyph {
    const I: Glyph = Glyph { w: 1, rows: [1, 1, 1, 1, 1, 1, 1] };
    const V: Glyph = Glyph { w: 5, rows: [17, 17, 17, 10, 10, 4, 4] };
    const X: Glyph = Glyph { w: 5, rows: [17, 17, 10, 4, 10, 17, 17] };
    match ch {
        'I' => &I,
        'V' => &V,
        'X' => &X,
        _ => panic!("no glyph {ch}"),
    }
}

/// SD_HOUR_NUMERALS: the twelve hours as written, XII first.
pub const SD_HOUR_NUMERALS: [&str; 12] = ["XII", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI"];

/// SD_SKY_SIGN_GRID: a sign's grid, cells a side.
pub const SD_SKY_SIGN_GRID: usize = 11;

/// numeralWidth: a numeral's width in cells, its glyphs and a cell between each.
pub fn numeral_width(s: &str) -> i64 {
    s.chars().map(|c| glyph(c).w).sum::<i64>() + s.chars().count() as i64 - 1
}

/// numeralCell: whether cell (cx, cy) of numeral `s` is lit, cx from its left edge, cy from its top row (0..6).
pub fn numeral_cell(s: &str, cx: i64, cy: i64) -> bool {
    if !(0..=6).contains(&cy) {
        return false;
    }
    let mut x = 0;
    for ch in s.chars() {
        let g = glyph(ch);
        if cx >= x && cx < x + g.w {
            return (g.rows[cy as usize] >> (g.w - 1 - (cx - x))) & 1 == 1;
        }
        x += g.w + 1;
    }
    false
}

/// sdSkySigns: the six signs side by side, SD_SKY_SIGN_GRID square each (R8: 255 where a sign fills its cell, 128 where
/// it half-fills, 0 elsewhere). Returns (width, height, data).
pub fn sd_sky_signs() -> (usize, usize, Vec<u8>) {
    let n = SD_SKY_SIGN_GRID;
    let w = n * SD_SIGNS.len();
    let mut data = vec![0u8; w * n];
    for (i, sign) in SD_SIGNS.iter().enumerate() {
        for y in 0..n {
            for x in 0..n {
                let u = ((x as f64 + 0.5) / n as f64) * 2.0 - 1.0;
                let v = 1.0 - ((y as f64 + 0.5) / n as f64) * 2.0;
                let m = sign(u / 0.9, v / 0.9);
                data[y * w + i * n + x] = if m >= 1.0 {
                    255
                } else if m > 0.0 {
                    128
                } else {
                    0
                };
            }
        }
    }
    (w, n, data)
}
