//! The technique glyph, ported from `src/ui/techniqueGlyph.js`: a 16 px pixel sigil, plain in the text's colour on a
//! card, or as a HUD tile in a colour with the kit's black outline in an 18 px box.

use dfo_ui::Quads;

use crate::kit::fill;

/// The glyph on the 16 px grid, a row a string, `#` a pixel.
pub const TECHNIQUE_GLYPH_ROWS: [&str; 16] = [
    "................",
    "..............#.",
    "........#....##.",
    "......##...###..",
    ".....###..####..",
    "....###..####...",
    "...###..####....",
    "..##...####...#.",
    "..#...####..##..",
    ".....####..###..",
    "....####..###...",
    "...####..###....",
    "..###...##......",
    "..##....#.......",
    ".#..............",
    "................",
];
/// The technique's blue, the tile's colour unless one is given.
pub const TECHNIQUE_GLYPH_BLUE: u32 = 0x59c7ff;

fn lit(x: i32, y: i32) -> bool {
    (0..16).contains(&x) && (0..16).contains(&y) && TECHNIQUE_GLYPH_ROWS[y as usize].as_bytes()[x as usize] == b'#'
}

/// `TECHNIQUE_GLYPH_SVG`: the glyph at `(x, y)`, `cell` px a grid pixel, in `color`.
pub fn draw_technique_glyph(out: &mut Quads, x: f64, y: f64, cell: f64, color: [f64; 4]) {
    for gy in 0..16 {
        for gx in 0..16 {
            if lit(gx, gy) {
                fill(out, [x + f64::from(gx) * cell, y + f64::from(gy) * cell, cell, cell], color);
            }
        }
    }
}

/// `techniqueGlyphTileSrc`: the tile as 18 x 18 RGBA, the glyph in `color` (`0xrrggbb`) with a one-pixel #050608
/// outline (the SVG's 2-wide stroke drawn under the fill reaches one grid pixel out).
pub fn technique_tile_rgba(color: u32) -> Vec<u8> {
    let mut px = vec![0u8; 18 * 18 * 4];
    for ty in 0..18i32 {
        for tx in 0..18i32 {
            let (gx, gy) = (tx - 1, ty - 1);
            let c = if lit(gx, gy) {
                color
            } else if (-1..=1).any(|dy| (-1..=1).any(|dx| lit(gx + dx, gy + dy))) {
                0x050608
            } else {
                continue;
            };
            let i = ((ty * 18 + tx) * 4) as usize;
            px[i..i + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tile_outlines_its_pixels() {
        let t = technique_tile_rgba(TECHNIQUE_GLYPH_BLUE);
        let at = |x: usize, y: usize| &t[(y * 18 + x) * 4..(y * 18 + x) * 4 + 4];
        assert_eq!(at(15, 2), &[0x59, 0xc7, 0xff, 255], "row 1's pixel at 14, one in");
        assert_eq!(at(15, 1), &[5, 6, 8, 255], "its outline above");
        assert_eq!(at(0, 0), &[0, 0, 0, 0]);
    }
}
