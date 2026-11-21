//! The lockpick's own picture (src/systems/lockpick/lockpickArt.js): a hook pick with a leather-wrapped grip over an
//! L-shaped tension wrench, painted in code on the Hour's paint box - steel lit from the top-left through the ordered
//! dither, the grip's wraps banded, a dark outline, its ground clear. The same pixels every call. Registering it on
//! the texture door as its pseudo-archive's stand-in is the host's.

use crate::sd::pixel_kit::{image, palette_of, put, quantize, ramp, Img, Rgb};

/// The lockpick's pseudo-archive and its one record.
pub const LOCKPICK_ARCHIVE: u32 = 38321;
pub const LOCKPICK_RECORD: u32 = 0;
/// Its size in texels.
pub const LOCKPICK_W: usize = 22;
pub const LOCKPICK_H: usize = 22;
/// The picks' steel, dark to bright; the grip's leather; the outline.
pub const STEEL: [Rgb; 5] = [[64, 68, 78], [104, 110, 122], [150, 156, 168], [198, 202, 212], [236, 238, 244]];
pub const LEATHER: [Rgb; 3] = [[44, 28, 18], [72, 46, 28], [102, 68, 42]];
pub const OUTLINE: Rgb = [22, 20, 26];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Steel,
    Leather,
}

/// The strokes: x0, y0, x1, y1, half width, material - the wrench first, the pick over it.
const STROKES: [(f64, f64, f64, f64, f64, Material); 6] = [
    (5.0, 18.5, 17.5, 18.5, 0.75, Material::Steel),
    (17.5, 18.5, 17.5, 15.2, 0.75, Material::Steel),
    (2.6, 19.4, 8.2, 13.8, 1.35, Material::Leather),
    (8.2, 13.8, 17.6, 4.4, 0.62, Material::Steel),
    (17.6, 4.4, 19.4, 3.6, 0.62, Material::Steel),
    (19.4, 3.6, 19.4, 5.6, 0.6, Material::Steel),
];

/// The distance from a point to a stroke's line, and how far along it the point stands (0..1).
fn along(x: f64, y: f64, s: &(f64, f64, f64, f64, f64, Material)) -> (f64, f64) {
    let (ax, ay, bx, by) = (s.0, s.1, s.2, s.3);
    let (dx, dy) = (bx - ax, by - ay);
    let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (crate::mesh::js_hypot(&[x - (ax + t * dx), y - (ay + t * dy)]), t)
}

/// lockpickTexel: what texel (x, y) is - the last stroke that covers it - or None (clear).
pub fn lockpick_texel(x: i64, y: i64) -> Option<Material> {
    let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
    let mut k = None;
    for s in &STROKES {
        if along(cx, cy, s).0 <= s.4 {
            k = Some(s.5);
        }
    }
    k
}

/// lockpickArt: the picture, rows top-down, RGBA.
pub fn lockpick_art() -> Img {
    let (w, h) = (LOCKPICK_W as i64, LOCKPICK_H as i64);
    let mut img = image(LOCKPICK_W, LOCKPICK_H);
    for y in 0..h {
        for x in 0..w {
            let Some(k) = lockpick_texel(x, y) else { continue };
            let lit = lockpick_texel(x - 1, y).is_none() || lockpick_texel(x, y - 1).is_none();
            let (fx, fy) = (x as f64, y as f64);
            let c = if k == Material::Leather {
                let (_, t) = along(fx + 0.5, fy + 0.5, &STROKES[2]);
                // the wraps
                let band = (t * 7.0).floor() % 2.0 == 0.0;
                ramp(&LEATHER, (if band { 0.75 } else { 0.35 }) + if lit { 0.2 } else { 0.0 }, fx, fy)
            } else {
                ramp(&STEEL, if lit { 0.92 } else { 0.45 + (1.0 - fy / h as f64) * 0.25 }, fx, fy)
            };
            put(&mut img, fx, fy, c);
        }
    }
    let near = |x: i64, y: i64| {
        lockpick_texel(x - 1, y).is_some()
            || lockpick_texel(x + 1, y).is_some()
            || lockpick_texel(x, y - 1).is_some()
            || lockpick_texel(x, y + 1).is_some()
    };
    let mut outline = vec![false; LOCKPICK_W * LOCKPICK_H];
    for y in 0..h {
        for x in 0..w {
            if lockpick_texel(x, y).is_none() && near(x, y) {
                outline[(y * w + x) as usize] = true;
                put(&mut img, x as f64, y as f64, OUTLINE);
            }
        }
    }
    quantize(&mut img, &palette_of(&[&STEEL, &LEATHER, &[OUTLINE]]));
    // the ground clear again: quantize forces every texel's colour, the clear ones' too
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if lockpick_texel(x, y).is_none() && !outline[i] {
                img.colors[i * 4..i * 4 + 3].fill(0);
            }
        }
    }
    img
}
