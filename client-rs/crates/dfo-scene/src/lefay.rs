//! The LeFay monument's pictures (`src/world/lefayArt.js`): its granite, marble, gilt and bronze, and a bronze plaque
//! with its lines cut in a 5 x 7 capital alphabet. The monument's words are the caller's (src/world/lefayMonument.js).

use crate::makers::js::{round, sin, PI};
use crate::makers::paint::{rng, Picture};
use crate::port::art::{fill, image, mix, noise_field, put, Rgb};

pub const LEFAY_ART_SIZE: u32 = 64;
pub const LEFAY_PLAQUE_W: u32 = 160;
pub const LEFAY_PLAQUE_H: u32 = 128;
/// src/world/lefayMonument.js LEFAY_ARCHIVE and each picture's record.
pub const LEFAY_ARCHIVE: u32 = 38211;
pub const LEFAY_GRANITE: u32 = 0;
pub const LEFAY_MARBLE: u32 = 1;
pub const LEFAY_GILT: u32 = 2;
pub const LEFAY_PLAQUE: u32 = 3;
pub const LEFAY_BRONZE: u32 = 4;
pub const STEWART_PLAQUE: u32 = 5;

const S: u32 = LEFAY_ART_SIZE;
const BRONZE_DARK: Rgb = [70, 50, 26];
const BRONZE_LIGHT: Rgb = [128, 94, 48];

/// A noise field over a `side`-texel tile, `n` lattice cells across.
fn noise(seed: u32, n: i64, side: u32) -> impl Fn(f64, f64) -> f64 {
    noise_field(seed, n, side, side, n)
}

pub fn lefay_granite_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let coarse = noise(seed, 8, S);
    let mut r = rng(seed.wrapping_add(3));
    fill(&mut img, |x, y| {
        let c = mix([86, 88, 92], [148, 150, 152], 0.25 + 0.6 * coarse(x as f64, y as f64));
        let g = r();
        if g < 0.08 {
            mix(c, [40, 40, 44], 0.7)
        } else if g > 0.95 {
            mix(c, [210, 206, 200], 0.6)
        } else {
            c
        }
    });
    img
}

pub fn lefay_marble_art(seed: u32) -> Picture {
    let mut img = image(S, S);
    let (cloud, vein) = (noise(seed, 4, S), noise(seed.wrapping_add(1), 8, S));
    fill(&mut img, |x, y| {
        let (x, y) = (x as f64, y as f64);
        let c = mix([214, 210, 200], [186, 182, 174], cloud(x, y) * 0.8);
        let v = (vein(x, y) - 0.5).abs();
        if v < 0.02 {
            mix(c, [128, 126, 124], 0.45 - v * 10.0)
        } else {
            c
        }
    });
    img
}

pub fn lefay_gilt_art(seed: u32) -> Picture {
    let side = 32;
    let mut img = image(side, side);
    let n = noise(seed, 4, side);
    fill(&mut img, |x, y| {
        let wave = 0.35 * sin((y as f64 / side as f64) * PI * 4.0) * 0.6;
        mix([150, 104, 30], [244, 204, 96], 0.5 + wave + 0.4 * (n(x as f64, y as f64) - 0.5))
    });
    img
}

pub fn lefay_bronze_art(seed: u32) -> Picture {
    let side = 32;
    let mut img = image(side, side);
    let n = noise(seed, 4, side);
    fill(&mut img, |x, y| mix(BRONZE_DARK, BRONZE_LIGHT, 0.35 + 0.5 * n(x as f64, y as f64)));
    img
}

pub const GLYPH_W: usize = 5;
pub const GLYPH_H: usize = 7;
/// PLAQUE_SCALES: each line's scale, top down; later lines 1.
pub const PLAQUE_SCALES: [u32; 4] = [2, 2, 1, 1];

/// LEFAY_GLYPHS: the plaque's alphabet, rows top down, `#` cut.
pub fn lefay_glyph(ch: char) -> Option<[&'static str; 7]> {
    Some(match ch {
        'A' => [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
        'C' => [".###.", "#...#", "#....", "#....", "#....", "#...#", ".###."],
        'D' => ["####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####."],
        'E' => ["#####", "#....", "#....", "####.", "#....", "#....", "#####"],
        'F' => ["#####", "#....", "#....", "####.", "#....", "#....", "#...."],
        'H' => ["#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
        'I' => [".###.", "..#..", "..#..", "..#..", "..#..", "..#..", ".###."],
        'J' => ["..###", "...#.", "...#.", "...#.", "...#.", "#..#.", ".##.."],
        'K' => ["#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#"],
        'L' => ["#....", "#....", "#....", "#....", "#....", "#....", "#####"],
        'M' => ["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#"],
        'N' => ["#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#", "#...#"],
        'O' => [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
        'P' => ["####.", "#...#", "#...#", "####.", "#....", "#....", "#...."],
        'R' => ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"],
        'S' => [".####", "#....", "#....", ".###.", "....#", "....#", "####."],
        'T' => ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."],
        'U' => ["#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
        'V' => ["#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#.."],
        'W' => ["#...#", "#...#", "#...#", "#.#.#", "#.#.#", "##.##", "#...#"],
        'Y' => ["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#.."],
        '0' => [".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###."],
        '1' => ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."],
        '2' => [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"],
        '5' => ["#####", "#....", "####.", "....#", "....#", "#...#", ".###."],
        '6' => ["..##.", ".#...", "#....", "####.", "#...#", "#...#", ".###."],
        '9' => [".###.", "#...#", "#...#", ".####", "....#", "...#.", ".##.."],
        '-' => [".....", ".....", ".....", "#####", ".....", ".....", "....."],
        ' ' => [".....", ".....", ".....", ".....", ".....", ".....", "....."],
        _ => return None,
    })
}

/// lineWidth: a line's width in texels at `scale` (its length in UTF-16 units, as the JS counts it).
pub fn line_width(text: &str, scale: u32) -> i64 {
    (text.encode_utf16().count() as i64 * (GLYPH_W as i64 + 1) - 1) * scale as i64
}

/// lefayPlaqueArt: the bronze plaque, bevelled, `lines` cut down its middle.
pub fn lefay_plaque_art(lines: &[&str], seed: u32) -> Picture {
    let (w, h) = (LEFAY_PLAQUE_W as i64, LEFAY_PLAQUE_H as i64);
    let mut img = image(w as u32, h as u32);
    let n = noise(seed, 8, w as u32);
    fill(&mut img, |x, y| mix(BRONZE_DARK, BRONZE_LIGHT, 0.45 + 0.35 * n(x as f64, y as f64)));
    const BEVEL: i64 = 4;
    for y in 0..h {
        for x in 0..w {
            if x.min(y).min(w - 1 - x).min(h - 1 - y) >= BEVEL {
                continue;
            }
            let lit = if x < BEVEL && x <= y && x <= h - 1 - y { true } else { y < BEVEL && y <= x && y <= w - 1 - x };
            put(&mut img, x, y, if lit { [176, 138, 76] } else { [44, 30, 14] });
        }
    }
    let scale = |i: usize| PLAQUE_SCALES.get(i).copied().unwrap_or(1);
    let heights: Vec<i64> = (0..lines.len()).map(|i| GLYPH_H as i64 * scale(i) as i64).collect();
    let gaps: Vec<i64> =
        (1..heights.len()).map(|i| round(heights[i].max(heights[i - 1]) as f64 / 2.0) as i64 + 2).collect();
    let total: i64 = heights.iter().sum::<i64>() + gaps.iter().sum::<i64>();
    let mut top = round((h - total) as f64 / 2.0) as i64;
    let mut cut = vec![false; (w * h) as usize];
    for (i, text) in lines.iter().enumerate() {
        let s = scale(i) as i64;
        let left = round((w - line_width(text, s as u32)) as f64 / 2.0) as i64;
        for (k, ch) in text.chars().enumerate() {
            let Some(g) = lefay_glyph(ch) else { continue };
            for (gy, row) in g.iter().enumerate() {
                for (gx, px) in row.bytes().enumerate() {
                    if px != b'#' {
                        continue;
                    }
                    for sy in 0..s {
                        for sx in 0..s {
                            let x = left + ((k * (GLYPH_W + 1) + gx) as i64) * s + sx;
                            let y = top + gy as i64 * s + sy;
                            if x >= 0 && y >= 0 && x < w && y < h {
                                cut[(y * w + x) as usize] = true;
                            }
                        }
                    }
                }
            }
        }
        top += heights[i] + gaps.get(i).copied().unwrap_or(0);
    }
    for y in 0..h {
        for x in 0..w {
            let at = (y * w + x) as usize;
            if cut[at] {
                put(&mut img, x, y, [34, 22, 10]);
            } else if (x > 0 && cut[at - 1]) || (y > 0 && cut[at - w as usize]) {
                put(&mut img, x, y, [196, 160, 92]);
            }
        }
    }
    img
}

/// lefayArt: the monument's pictures by record, its plaque `plaque` with `lines` on it.
pub fn lefay_art(plaque: u32, lines: &[&str]) -> Vec<(u32, Picture)> {
    vec![
        (LEFAY_GRANITE, lefay_granite_art(0x1e6a)),
        (LEFAY_MARBLE, lefay_marble_art(0x3a7b)),
        (LEFAY_GILT, lefay_gilt_art(0x9117)),
        (plaque, lefay_plaque_art(lines, 0x91a0)),
        (LEFAY_BRONZE, lefay_bronze_art(0xb802)),
    ]
}
