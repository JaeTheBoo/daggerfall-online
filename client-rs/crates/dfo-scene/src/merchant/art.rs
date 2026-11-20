//! The yards' own pictures: `src/world/merchantYards/merchantYardArt.js`. Every picture the Stable, the Wagon Yard and
//! the Joinery wear is made from seeded noise and drawn shapes, under the YARD_ARCHIVE pseudo-archive. Nothing of
//! Daggerfall's is read. The sign words are the rules' (src/systems/merchantYards.js YARD_KINDS `sign`), kept here.

use crate::makers::js::{atan2, cos, hypot, round, sin, PI};
use crate::makers::paint::{rng, Picture};

pub type Rgb = [f64; 3];

/// YARD_ARCHIVE: the pseudo-archive the yards' pictures stand under.
pub const ARCHIVE: u32 = 38221;
/// YARD_REC: its records.
pub mod rec {
    pub const WOOD: u32 = 0;
    pub const PLANK: u32 = 1;
    pub const SHINGLE: u32 = 2;
    pub const HAY: u32 = 3;
    pub const DIRT: u32 = 4;
    pub const GRAVEL: u32 = 5;
    pub const WATER: u32 = 6;
    pub const IRON: u32 = 7;
    pub const SIGN_STABLE: u32 = 8;
    pub const SIGN_TRANSPORT: u32 = 9;
    pub const SIGN_CARPENTER: u32 = 10;
    pub const SHAVINGS: u32 = 11;
    pub const ENDGRAIN: u32 = 12;
    pub const BARK: u32 = 13;
}
/// YARD_ART_SIZE: a material picture's side, texels.
pub const SIZE: u32 = 64;
/// SIGN_ART_W / SIGN_ART_H: a signboard's picture, texels.
pub const SIGN_W: u32 = 224;
pub const SIGN_H: u32 = 96;
pub const GLYPH_W: usize = 5;
pub const GLYPH_H: usize = 7;
/// SIGN_LETTER_SCALE: texels a glyph texel.
pub const LETTER_SCALE: i64 = 3;
/// SIGN_EMBLEM: the emblem's square on the board's left, texels.
pub const EMBLEM: i64 = 80;
/// HORSESHOE_GAP: the shoe's opening either side of straight up, radians.
pub const HORSESHOE_GAP: f64 = 0.62;

pub const IRON_DARK: Rgb = [40.0, 38.0, 38.0];
pub const IRON_LIGHT: Rgb = [92.0, 88.0, 86.0];
const BOARD_DARK: Rgb = [52.0, 34.0, 22.0];
const BOARD_LIGHT: Rgb = [92.0, 62.0, 38.0];
const PAINT: Rgb = [232.0, 214.0, 166.0];
const PAINT_SHADOW: Rgb = [26.0, 16.0, 10.0];

/// Tileable value noise over an n x m lattice, sampled at (x, y) in texels of a w x h tile. The lattice is a
/// Float32Array in the JS, so each value is held to f32.
pub fn noise_field(seed: u32, n: i64, w: f64, h: f64, m: i64) -> impl Fn(f64, f64) -> f64 {
    let mut r = rng(seed);
    let lat: Vec<f64> = (0..n * m).map(|_| r() as f32 as f64).collect();
    let at = move |i: i64, j: i64| lat[(j.rem_euclid(m) * n + i.rem_euclid(n)) as usize];
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    move |x, y| {
        let fx = (x / w) * n as f64;
        let fy = (y / h) * m as f64;
        let (i, j) = (fx.floor(), fy.floor());
        let tx = smooth(fx - i);
        let ty = smooth(fy - j);
        let (i, j) = (i as i64, j as i64);
        let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
        a + (b - a) * tx + (c - a) * ty + (a - b - c + d) * tx * ty
    }
}
fn noise(seed: u32, n: i64) -> impl Fn(f64, f64) -> f64 {
    noise_field(seed, n, SIZE as f64, SIZE as f64, n)
}

pub fn image(w: u32, h: u32) -> Picture {
    Picture { width: w, height: h, rgba: vec![0; (w * h * 4) as usize] }
}
/// A texel set, opaque; off the picture it is dropped.
pub fn put(img: &mut Picture, x: i64, y: i64, rgb: Rgb) {
    if x < 0 || y < 0 || x >= img.width as i64 || y >= img.height as i64 {
        return;
    }
    let i = ((y * img.width as i64 + x) * 4) as usize;
    for (px, c) in img.rgba[i..i + 3].iter_mut().zip(rgb) {
        *px = c as u8;
    }
    img.rgba[i + 3] = 255;
}
pub fn get(img: &Picture, x: i64, y: i64) -> Rgb {
    let i = ((y * img.width as i64 + x) * 4) as usize;
    [img.rgba[i] as f64, img.rgba[i + 1] as f64, img.rgba[i + 2] as f64]
}
/// `a` toward `b` by t (held to 0..1), each channel rounded as Math.round.
pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let k = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| round(a[i] + (b[i] - a[i]) * k))
}

fn each(w: u32, h: u32, mut f: impl FnMut(i64, i64)) {
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            f(x, y);
        }
    }
}

/// Fence timber: weathered grey-brown, its grain along u, a darker check now and then.
pub fn wood_art() -> Picture {
    let seed = 0x7d01;
    let s = SIZE as f64;
    let mut img = image(SIZE, SIZE);
    let grain = noise_field(seed, 2, s, s, 16);
    let blot = noise(seed + 1, 4);
    let mut r = rng(seed + 2);
    each(SIZE, SIZE, |x, y| {
        let (fx, fy) = (x as f64, y as f64);
        let mut c =
            mix([78.0, 64.0, 50.0], [142.0, 126.0, 104.0], 0.2 + 0.55 * grain(fx, fy) + 0.25 * (blot(fx, fy) - 0.5));
        if r() < 0.03 {
            c = mix(c, [52.0, 42.0, 32.0], 0.6);
        }
        put(&mut img, x, y, c);
    });
    img
}

/// Shed boards: upright planks eight texels wide, a dark seam between them, each its own shade, a few knots.
pub fn plank_art() -> Picture {
    let seed = 0x91a7;
    let (s, si) = (SIZE as f64, SIZE as i64);
    let mut img = image(SIZE, SIZE);
    let grain = noise_field(seed, 16, s, s, 2);
    let mut r = rng(seed + 1);
    let shades: Vec<f64> = (0..SIZE / 8).map(|_| 0.75 + 0.35 * r()).collect();
    each(SIZE, SIZE, |x, y| {
        let board = (x / 8) as usize;
        let mut c =
            mix([118.0, 88.0, 58.0], [160.0, 124.0, 84.0], (0.15 + 0.6 * grain(x as f64, y as f64)) * shades[board]);
        if x % 8 == 0 {
            c = [58.0, 40.0, 26.0];
        } else if x % 8 == 7 {
            c = mix(c, [70.0, 50.0, 32.0], 0.5);
        }
        put(&mut img, x, y, c);
    });
    for _ in 0..5 {
        let kx = (r() * s).floor() as i64;
        let ky = (r() * s).floor() as i64;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let x = (kx + dx + si) % si;
                let y = (ky + dy + si) % si;
                if x % 8 != 0 {
                    let t = if dx == 0 && dy == 0 { 0.8 } else { 0.4 };
                    let c = mix(get(&img, x, y), [62.0, 42.0, 24.0], t);
                    put(&mut img, x, y, c);
                }
            }
        }
    }
    img
}

/// Roof shingles: rows eight texels high, each shingle its own width and shade, its foot ragged, rows staggered.
pub fn shingle_art() -> Picture {
    let seed = 0x5a1e;
    let (s, si) = (SIZE as f64, SIZE as i64);
    let mut img = image(SIZE, SIZE);
    let mut r = rng(seed);
    let grain = noise_field(seed + 1, 32, s, s, 4);
    for row in 0..si / 8 {
        let mut cuts = vec![0i64];
        while *cuts.last().unwrap() < si - 11 {
            let next = cuts.last().unwrap() + 5 + (r() * 7.0).floor() as i64;
            cuts.push(next);
        }
        let shift = (r() * s).floor() as i64;
        let shade: Vec<f64> = cuts.iter().map(|_| 0.55 + 0.45 * r()).collect();
        let ragged: Vec<i64> = (0..si).map(|_| if r() < 0.35 { 1 } else { 0 }).collect();
        for y in row * 8..row * 8 + 8 {
            for x0 in 0..si {
                let x = (x0 + shift) % si;
                let mut k = 0;
                while k + 1 < cuts.len() && cuts[k + 1] <= x0 {
                    k += 1;
                }
                let mut c =
                    mix([70.0, 58.0, 50.0], [138.0, 118.0, 98.0], shade[k] * (0.55 + 0.45 * grain(x as f64, y as f64)));
                let foot = row * 8 + 7 - ragged[x0 as usize];
                if y >= foot {
                    c = mix(c, [28.0, 22.0, 18.0], 0.75);
                } else if x0 == cuts[k] {
                    c = mix(c, [36.0, 28.0, 22.0], 0.7);
                }
                put(&mut img, x, y, c);
            }
        }
    }
    img
}

/// Straw: pale gold, streaked along u.
pub fn hay_art() -> Picture {
    let seed = 0x4a77;
    let s = SIZE as f64;
    let mut img = image(SIZE, SIZE);
    let streak = noise_field(seed, 2, s, s, 32);
    let blot = noise(seed + 1, 4);
    each(SIZE, SIZE, |x, y| {
        let (fx, fy) = (x as f64, y as f64);
        let t = 0.25 + 0.6 * streak(fx, fy) + 0.2 * (blot(fx, fy) - 0.5);
        put(&mut img, x, y, mix([150.0, 116.0, 48.0], [222.0, 194.0, 112.0], t));
    });
    img
}

/// The paddock's floor: trodden brown earth, straws scattered over it.
pub fn dirt_art() -> Picture {
    let seed = 0xd127;
    let (s, si) = (SIZE as f64, SIZE as i64);
    let mut img = image(SIZE, SIZE);
    let n = noise(seed, 8);
    let fine = noise(seed + 1, 32);
    let mut r = rng(seed + 2);
    each(SIZE, SIZE, |x, y| {
        let (fx, fy) = (x as f64, y as f64);
        let t = 0.3 + 0.45 * n(fx, fy) + 0.25 * (fine(fx, fy) - 0.5);
        put(&mut img, x, y, mix([74.0, 56.0, 38.0], [122.0, 96.0, 66.0], t));
    });
    for _ in 0..40 {
        let mut x = r() * s;
        let mut y = r() * s;
        let a = r() * PI;
        let len = 3 + (r() * 4.0).floor() as i64;
        for _ in 0..len {
            put(&mut img, (x.floor() as i64 + si) % si, (y.floor() as i64 + si) % si, [196.0, 168.0, 92.0]);
            x += cos(a);
            y += sin(a);
        }
    }
    img
}

/// The wagon yard's floor: packed grey gravel, darker and lighter stones in it.
pub fn gravel_art() -> Picture {
    let seed = 0x6a3e;
    let mut img = image(SIZE, SIZE);
    let n = noise(seed, 8);
    let mut r = rng(seed + 1);
    each(SIZE, SIZE, |x, y| {
        let mut c = mix([92.0, 88.0, 80.0], [140.0, 134.0, 122.0], 0.3 + 0.5 * n(x as f64, y as f64));
        let g = r();
        if g < 0.12 {
            c = mix(c, [58.0, 54.0, 50.0], 0.6);
        } else if g > 0.9 {
            c = mix(c, [176.0, 170.0, 158.0], 0.5);
        }
        put(&mut img, x, y, c);
    });
    img
}

/// The trough's water: dark, a faint sheen that tiles.
pub fn water_art() -> Picture {
    let s = 32.0;
    let mut img = image(32, 32);
    let n = noise_field(0x3a7e, 4, s, s, 4);
    each(32, 32, |x, y| {
        let (fx, fy) = (x as f64, y as f64);
        let t = 0.3 + 0.5 * n(fx, fy) * (0.6 + 0.4 * sin(((fx + fy) / s) * PI * 6.0));
        put(&mut img, x, y, mix([28.0, 40.0, 44.0], [74.0, 98.0, 102.0], t));
    });
    img
}

/// Dark iron, a little rust in it.
pub fn iron_art() -> Picture {
    let seed = 0x1207;
    let s = 32.0;
    let mut img = image(32, 32);
    let n = noise_field(seed, 4, s, s, 4);
    let mut r = rng(seed + 1);
    each(32, 32, |x, y| {
        let mut c = mix(IRON_DARK, IRON_LIGHT, 0.3 + 0.5 * n(x as f64, y as f64));
        if r() < 0.06 {
            c = mix(c, [118.0, 62.0, 30.0], 0.5);
        }
        put(&mut img, x, y, c);
    });
    img
}

/// SIGN_GLYPHS: the sign-painter's capitals, five texels by seven, `#` painted; None for a letter not drawn.
pub fn sign_glyph(ch: char) -> Option<[&'static str; 7]> {
    Some(match ch {
        'A' => [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
        'B' => ["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####."],
        'C' => [".###.", "#...#", "#....", "#....", "#....", "#...#", ".###."],
        'D' => ["####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####."],
        'E' => ["#####", "#....", "#....", "####.", "#....", "#....", "#####"],
        'G' => [".###.", "#...#", "#....", "#.###", "#...#", "#...#", ".###."],
        'H' => ["#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
        'I' => [".###.", "..#..", "..#..", "..#..", "..#..", "..#..", ".###."],
        'J' => ["..###", "....#", "....#", "....#", "#...#", "#...#", ".###."],
        'L' => ["#....", "#....", "#....", "#....", "#....", "#....", "#####"],
        'N' => ["#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#", "#...#"],
        'O' => [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
        'P' => ["####.", "#...#", "#...#", "####.", "#....", "#....", "#...."],
        'R' => ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"],
        'S' => [".####", "#....", "#....", ".###.", "....#", "....#", "####."],
        'T' => ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."],
        'W' => ["#...#", "#...#", "#...#", "#.#.#", "#.#.#", "##.##", "#...#"],
        'Y' => ["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#.."],
        _ => return None,
    })
}

/// The board itself: dark-stained planks, a seam every 24 rows, a cream border and a worn inner line.
pub fn board(seed: u32) -> Picture {
    let (w, h) = (SIGN_W as i64, SIGN_H as i64);
    let mut img = image(SIGN_W, SIGN_H);
    let grain = noise_field(seed, 4, w as f64, h as f64, 24);
    each(SIGN_W, SIGN_H, |x, y| {
        let mut c = mix(BOARD_DARK, BOARD_LIGHT, 0.2 + 0.6 * grain(x as f64, y as f64));
        if y % 24 == 0 {
            c = [30.0, 20.0, 12.0];
        }
        put(&mut img, x, y, c);
    });
    let (b, inner) = (4, 7);
    each(SIGN_W, SIGN_H, |x, y| {
        let d = x.min(y).min(w - 1 - x).min(h - 1 - y);
        if d >= b && d < b + 2 {
            put(&mut img, x, y, PAINT);
        } else if d == inner {
            put(&mut img, x, y, mix(PAINT, BOARD_DARK, 0.45));
        }
    });
    img
}

/// The yard's word in the glyphs, centred in the board's right part, its shadow a texel down and right.
pub fn paint_word(img: &mut Picture, word: &str) {
    let s = LETTER_SCALE;
    let (w, h) = (img.width as i64, img.height as i64);
    let gw = GLYPH_W as i64;
    let width = ((word.chars().count() as i64) * (gw + 1) - 1) * s;
    let left = EMBLEM + round((w - EMBLEM - 8 - width) as f64 / 2.0) as i64;
    let top = round((h - GLYPH_H as i64 * s) as f64 / 2.0) as i64;
    let mut cells = Vec::new();
    for (k, ch) in word.chars().enumerate() {
        let Some(g) = sign_glyph(ch) else { continue };
        for (gy, row) in g.iter().enumerate() {
            for (gx, b) in row.bytes().enumerate() {
                if b != b'#' {
                    continue;
                }
                for sy in 0..s {
                    for sx in 0..s {
                        cells.push((left + (k as i64 * (gw + 1) + gx as i64) * s + sx, top + gy as i64 * s + sy));
                    }
                }
            }
        }
    }
    for &(x, y) in &cells {
        put(img, x + 1, y + 1, PAINT_SHADOW);
    }
    for &(x, y) in &cells {
        put(img, x, y, PAINT);
    }
}

/// The Stable's horseshoe, its opening up, lit from the upper left, a painted edge and eight nail holes.
fn paint_horseshoe(img: &mut Picture) {
    let cx = EMBLEM as f64 / 2.0 + 4.0;
    let cy = SIGN_H as f64 / 2.0 + 2.0;
    let (r0, r1) = (17.0, 31.0);
    let shoe = |x: i64, y: i64| {
        let dx = x as f64 - cx;
        let dy = y as f64 - cy;
        let r = hypot(&[dx, dy]);
        if r < r0 || r > r1 {
            return false;
        }
        atan2(dx, -dy).abs() > HORSESHOE_GAP
    };
    let (w, h) = (EMBLEM + 8, SIGN_H as i64);
    for y in 0..h {
        for x in 0..w {
            if !shoe(x, y) && (shoe(x - 1, y) || shoe(x + 1, y) || shoe(x, y - 1) || shoe(x, y + 1)) {
                put(img, x, y, PAINT);
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            if !shoe(x, y) {
                continue;
            }
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let across = (hypot(&[dx, dy]) - r0) / (r1 - r0);
            let t = 0.25 + 0.45 * across + 0.25 * ((dx + dy) / (2.0 * r1) + 0.5);
            put(img, x, y, mix([150.0, 146.0, 142.0], IRON_DARK, t));
        }
    }
    let mid = (r0 + r1) / 2.0;
    for k in 0..8 {
        let side = if k < 4 { -1.0 } else { 1.0 };
        let t = (k % 4) as f64 / 3.0;
        let a = side * (HORSESHOE_GAP + 0.45 + t * 1.55);
        let hx = round(cx + sin(a) * mid) as i64;
        let hy = round(cy - cos(a) * mid) as i64;
        for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            put(img, hx + ox, hy + oy, [18.0, 16.0, 16.0]);
        }
    }
}

const WOOD: Rgb = [168.0, 120.0, 70.0];
const WOOD_DARK: Rgb = [112.0, 76.0, 42.0];

/// The Wagon Yard's wheel: a wooden felloe in an iron tyre, eight spokes, an iron-capped hub.
fn paint_wheel(img: &mut Picture) {
    let cx = EMBLEM as f64 / 2.0 + 4.0;
    let cy = SIGN_H as f64 / 2.0;
    let (rr, tyre, felloe, hub) = (32.0, 3.0, 6.0, 8.0);
    for y in 0..SIGN_H as i64 {
        for x in 0..EMBLEM + 8 {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let r = hypot(&[dx, dy]);
            if r > rr {
                continue;
            }
            if r > rr - tyre {
                put(img, x, y, mix(IRON_LIGHT, IRON_DARK, (r - (rr - tyre)) / tyre));
                continue;
            }
            if r > rr - tyre - felloe {
                put(img, x, y, mix(WOOD, WOOD_DARK, (dx + dy) / (2.0 * rr) + 0.4));
                continue;
            }
            if r <= hub {
                put(img, x, y, if r <= hub - 3.0 { IRON_LIGHT } else { IRON_DARK });
                continue;
            }
            let a = atan2(dy, dx);
            let spoke = (sin(a * 4.0).abs() * r) / 4.0;
            if spoke < 1.9 {
                put(img, x, y, mix(WOOD, WOOD_DARK, spoke / 2.4));
            }
        }
    }
}

/// SAW_BLADE: the blade's ends, its back, its foot at the heel and at the toe, and its teeth's height, texels.
pub const SAW_X0: i64 = 28;
pub const SAW_X1: i64 = 78;
pub const SAW_BACK: i64 = 38;
pub const SAW_HEEL_FOOT: f64 = 60.0;
pub const SAW_TOE_FOOT: f64 = 51.0;
pub const SAW_TEETH: i64 = 3;

/// The Joinery's hand saw, its toe to the right: a tapering toothed blade, three brass rivets, a wooden handle.
fn paint_saw(img: &mut Picture) {
    let foot =
        |x: i64| SAW_HEEL_FOOT + ((SAW_TOE_FOOT - SAW_HEEL_FOOT) * (x - SAW_X0) as f64) / (SAW_X1 - SAW_X0) as f64;
    let blade = |x: i64, y: i64| {
        if !(SAW_X0..=SAW_X1).contains(&x) || y < SAW_BACK {
            return false;
        }
        let f = foot(x);
        let yf = y as f64;
        if yf <= f - SAW_TEETH as f64 {
            return true;
        }
        yf <= f && (((x - SAW_X0) % (SAW_TEETH + 1)) as f64) <= f - yf
    };
    let (hx0, hx1, hy0, hy1, gx0, gx1, gy0, gy1) = (14, 31, 32, 66, 19, 25, 41, 57);
    let handle = |x: i64, y: i64| {
        if x < hx0 || x > hx1 || y < hy0 || y > hy1 {
            return false;
        }
        if x >= gx0 && x <= gx1 && y >= gy0 && y <= gy1 {
            return false;
        }
        let cx = x.clamp(hx0 + 4, hx1 - 4);
        let cy = y.clamp(hy0 + 4, hy1 - 4);
        (x - cx).pow(2) + (y - cy).pow(2) <= 16
    };
    let any = |x, y| blade(x, y) || handle(x, y);
    let (w, h) = (EMBLEM + 4, SIGN_H as i64);
    for y in 0..h {
        for x in 0..w {
            if !any(x, y) && (any(x - 1, y) || any(x + 1, y) || any(x, y - 1) || any(x, y + 1)) {
                put(img, x, y, PAINT);
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            if blade(x, y) {
                let across = (y - SAW_BACK) as f64 / (foot(x) - SAW_BACK as f64).max(1.0);
                let c = if y <= SAW_BACK + 1 {
                    [196.0, 194.0, 188.0]
                } else {
                    mix([170.0, 168.0, 164.0], IRON_DARK, 0.15 + 0.55 * across)
                };
                put(img, x, y, c);
            } else if handle(x, y) {
                let t = ((x - hx0) as f64 / (hx1 - hx0) as f64) * 0.6 + ((y - hy0) as f64 / (hy1 - hy0) as f64) * 0.3;
                put(img, x, y, mix(WOOD, WOOD_DARK, t));
            }
        }
    }
    let (x0, back) = (SAW_X0 as f64, SAW_BACK as f64);
    for (rx, ry) in [(x0 + 3.0, back + 5.0), (x0 + 3.0, back + 14.0), (x0 + 8.0, back + 9.5)] {
        for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            put(img, round(rx) as i64 + ox, round(ry) as i64 + oy, [206.0, 172.0, 92.0]);
        }
    }
}

/// YARD_KINDS[kind].sign (src/systems/merchantYards.js): the word a yard's board carries.
pub fn sign_word(kind: &str) -> &'static str {
    match kind {
        "transport" => "WAGONS",
        "carpenter" => "JOINERY",
        _ => "STABLES",
    }
}

/// yardSignArt: a yard's signboard (`stable`, `transport` or `carpenter`; anything else the stable's).
pub fn sign_art(kind: &str) -> Picture {
    let k = if kind == "transport" || kind == "carpenter" { kind } else { "stable" };
    let mut img = board(match k {
        "transport" => 0x51a9,
        "carpenter" => 0x51ab,
        _ => 0x51a5,
    });
    match k {
        "transport" => paint_wheel(&mut img),
        "carpenter" => paint_saw(&mut img),
        _ => paint_horseshoe(&mut img),
    }
    paint_word(&mut img, sign_word(k));
    img
}

/// The Joinery's floor: pale sawdust, curls of shaving and dark chips. Tileable.
pub fn shavings_art() -> Picture {
    let seed = 0x5a3d;
    let (s, si) = (SIZE as f64, SIZE as i64);
    let mut img = image(SIZE, SIZE);
    let n = noise(seed, 8);
    let fine = noise(seed + 1, 32);
    let mut r = rng(seed + 2);
    each(SIZE, SIZE, |x, y| {
        let (fx, fy) = (x as f64, y as f64);
        let t = 0.35 + 0.4 * n(fx, fy) + 0.3 * (fine(fx, fy) - 0.5);
        put(&mut img, x, y, mix([132.0, 104.0, 66.0], [214.0, 186.0, 132.0], t));
    });
    for _ in 0..24 {
        let mut x = r() * s;
        let mut y = r() * s;
        let mut a = r() * PI * 2.0;
        let len = 4 + (r() * 4.0).floor() as i64;
        let turn = (r() - 0.5) * 0.9;
        for _ in 0..len {
            put(&mut img, (x.floor() as i64 + si) % si, (y.floor() as i64 + si) % si, [236.0, 214.0, 160.0]);
            x += cos(a);
            y += sin(a);
            a += turn;
        }
    }
    for _ in 0..30 {
        let x = (r() * s).floor() as i64;
        let y = (r() * s).floor() as i64;
        put(&mut img, x, y, [88.0, 64.0, 40.0]);
    }
    img
}

/// A log's bark: dark, its furrows along u, a lighter ridge between them. Tileable.
pub fn bark_art() -> Picture {
    let seed = 0xba4c;
    let s = SIZE as f64;
    let mut img = image(SIZE, SIZE);
    let furrow = noise_field(seed, 2, s, s, 12);
    let blot = noise(seed + 1, 6);
    let mut r = rng(seed + 2);
    each(SIZE, SIZE, |x, y| {
        let (fx, fy) = (x as f64, y as f64);
        let t = 0.15 + 0.65 * libm::pow(furrow(fx, fy), 1.5) + 0.2 * (blot(fx, fy) - 0.5);
        let mut c = mix([46.0, 34.0, 24.0], [106.0, 82.0, 58.0], t);
        if r() < 0.04 {
            c = mix(c, [30.0, 22.0, 16.0], 0.6);
        }
        put(&mut img, x, y, c);
    });
    img
}

/// A sawn log's end: pale wood, growth rings about the middle, darker toward the bark, a check across them.
pub fn end_grain_art() -> Picture {
    let seed = 0xe9d4;
    let s = 32.0;
    let c = (s - 1.0) / 2.0;
    let mut img = image(32, 32);
    let wob = noise_field(seed, 4, s, s, 4);
    let mut r = rng(seed + 1);
    let check = r() * PI;
    each(32, 32, |x, y| {
        let dx = x as f64 - c;
        let dy = y as f64 - c;
        let d = (dx * dx + dy * dy).sqrt() / c;
        let ring = ((sin((d * 7.0 + wob(x as f64, y as f64) * 0.8) * PI * 2.0) + 1.0) / 2.0) * 0.55;
        let mut col = mix([206.0, 168.0, 112.0], [150.0, 108.0, 64.0], ring);
        col = mix(col, [92.0, 64.0, 40.0], (d - 0.75).max(0.0) * 3.0);
        let across = (dx * sin(check) - dy * cos(check)).abs();
        if across < 0.6 && d > 0.15 && d < 0.8 {
            col = mix(col, [70.0, 48.0, 30.0], 0.7);
        }
        put(&mut img, x, y, col);
    });
    img
}

/// yardArt: every picture the yards wear, by record.
pub fn yard_art() -> Vec<(u32, Picture)> {
    vec![
        (rec::WOOD, wood_art()),
        (rec::PLANK, plank_art()),
        (rec::SHINGLE, shingle_art()),
        (rec::HAY, hay_art()),
        (rec::DIRT, dirt_art()),
        (rec::GRAVEL, gravel_art()),
        (rec::WATER, water_art()),
        (rec::IRON, iron_art()),
        (rec::SIGN_STABLE, sign_art("stable")),
        (rec::SIGN_TRANSPORT, sign_art("transport")),
        (rec::SIGN_CARPENTER, sign_art("carpenter")),
        (rec::SHAVINGS, shavings_art()),
        (rec::ENDGRAIN, end_grain_art()),
        (rec::BARK, bark_art()),
    ]
}
