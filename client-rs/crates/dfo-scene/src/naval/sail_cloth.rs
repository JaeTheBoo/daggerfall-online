//! A ship's sailcloth (src/systems/naval/sailCloth.js): a pattern in two paints and, where her captain flies them,
//! the guild's arms on the sail - its door, its one-byte code, the pattern's texel test and the sail's picture
//! repainted in it.

/// The patterns, in the designer's order (a pattern's place is its number on the wire).
pub const SAIL_PATTERNS: [&str; 8] =
    ["plain", "stripes", "bands", "quartered", "chevron", "cross", "border", "saltire"];
/// The last paint a second colour may be (src/systems/naval/shipLivery.js PAINT_MAX).
pub const SAIL_SECOND_MAX: i64 = 14;
/// The emblem's width, of the sail's.
pub const SAIL_EMBLEM_FRACTION: f64 = 0.46;

/// A sailcloth: its pattern, its second paint (the livery's paints, 0 her canvas), and whether the arms fly on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SailCloth {
    pub pattern: &'static str,
    pub second: i64,
    pub arms: bool,
}

/// sailClothOf: a cloth through its door (`pattern` None is plain, `second` None is 0); None for none (plain, no
/// arms) or a field refused.
pub fn sail_cloth_of(pattern: Option<&str>, second: Option<i64>, arms: bool) -> Option<SailCloth> {
    let pattern = pattern.unwrap_or("plain");
    let second = second.unwrap_or(0);
    let pattern = *SAIL_PATTERNS.iter().find(|p| **p == pattern)?;
    if !(0..=SAIL_SECOND_MAX).contains(&second) || (pattern == "plain" && !arms) {
        return None;
    }
    // a plain cloth shows no second paint
    Some(SailCloth { pattern, second: if pattern == "plain" { 0 } else { second }, arms })
}

/// sailClothCode: a cloth as one byte (0 for none): the pattern's three bits, the second paint's four, the arms' one.
pub fn sail_cloth_code(c: Option<&SailCloth>) -> u8 {
    let Some(c) = c.and_then(|c| sail_cloth_of(Some(c.pattern), Some(c.second), c.arms)) else { return 0 };
    let p = SAIL_PATTERNS.iter().position(|x| *x == c.pattern).unwrap_or(0) as i64;
    (p | (c.second << 3) | if c.arms { 128 } else { 0 }) as u8
}

/// sailClothOfCode: the byte as a cloth, or None.
pub fn sail_cloth_of_code(code: i64) -> Option<SailCloth> {
    if !(1..256).contains(&code) {
        return None;
    }
    sail_cloth_of(Some(SAIL_PATTERNS[(code & 7) as usize]), Some((code >> 3) & 15), code & 128 != 0)
}

/// sailSecond: whether the texel at (`u`, `v`), each 0..1 across the sail and down it, wears the second paint.
pub fn sail_second(pattern: &str, u: f64, v: f64) -> bool {
    match pattern {
        "stripes" => (u * 6.0).floor() % 2.0 == 1.0,
        "bands" => (v * 5.0).floor() % 2.0 == 1.0,
        "quartered" => (u < 0.5) != (v < 0.5),
        "chevron" => v > 0.35 + (u - 0.5).abs() * 0.9 && v < 0.6 + (u - 0.5).abs() * 0.9,
        "cross" => (u - 0.42).abs() < 0.07 || (v - 0.45).abs() < 0.07,
        "border" => !(0.09..=0.91).contains(&u) || !(0.09..=0.91).contains(&v),
        "saltire" => (u - v).abs() < 0.08 || (u + v - 1.0).abs() < 0.08,
        _ => false,
    }
}

/// A top-down RGBA picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Rgba {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

fn lum(c: [f64; 3]) -> f64 {
    let l = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
    if l == 0.0 || l.is_nan() {
        1.0
    } else {
        l
    }
}

fn clamp8(v: f64) -> u8 {
    if v < 0.0 {
        0
    } else if v > 255.0 {
        255
    } else {
        // Math.round
        (v + 0.5).floor() as u8
    }
}

/// clothPicture: the sail's canvas shaded texel by texel by `first` or `second` as the pattern lays them, each
/// against `base` (the cloth's own colour, its seams and dirt kept), and the emblem (a square picture) laid over its
/// middle a little above it when the cloth flies the arms. A new picture.
pub fn cloth_picture(
    pic: &Rgba,
    first: [u8; 3],
    second: [u8; 3],
    cloth: &SailCloth,
    base: [u8; 3],
    emblem: Option<&Rgba>,
) -> Rgba {
    let (w, h) = (pic.width, pic.height);
    let mut data = pic.data.clone();
    let base_l = lum(base.map(f64::from));
    let px3 = |d: &[u8], i: usize| [d[i] as f64, d[i + 1] as f64, d[i + 2] as f64];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            if data[i + 3] == 0 {
                continue;
            }
            let paint = if sail_second(cloth.pattern, (x as f64 + 0.5) / w as f64, (y as f64 + 0.5) / h as f64) {
                second
            } else {
                first
            };
            let k = lum(px3(&data, i)) / base_l;
            for c in 0..3 {
                data[i + c] = clamp8(paint[c] as f64 * k);
            }
        }
    }
    if let (Some(e), true) = (emblem, cloth.arms) {
        let s = ((w as f64 * SAIL_EMBLEM_FRACTION + 0.5).floor()).max(4.0) as i64;
        let x0 = ((w as f64 - s as f64) / 2.0 + 0.5).floor() as i64;
        let y0 = (h as f64 * 0.4 - s as f64 / 2.0 + 0.5).floor() as i64;
        for y in 0..s {
            for x in 0..s {
                let ex = ((x as f64 / s as f64) * e.width as f64).floor() as usize;
                let ey = ((y as f64 / s as f64) * e.height as f64).floor() as usize;
                let ei = (ey * e.width + ex) * 4;
                let a = e.data[ei + 3] as f64 / 255.0;
                let (px, py) = (x0 + x, y0 + y);
                if a <= 0.0 || px < 0 || py < 0 || px >= w as i64 || py >= h as i64 {
                    continue;
                }
                let i = (py as usize * w + px as usize) * 4;
                if data[i + 3] == 0 {
                    continue;
                }
                // the cloth's light through it
                let k = (lum(px3(&pic.data, i)) / base_l).min(1.15);
                for c in 0..3 {
                    data[i + c] = clamp8(data[i + c] as f64 * (1.0 - a) + e.data[ei + c] as f64 * k * a);
                }
            }
        }
    }
    Rgba { width: w, height: h, data }
}
