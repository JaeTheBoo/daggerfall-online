//! src/world/starfall/starglassArt.js: starglass's item picture, an upright sliver of the star's glass with its vein lit and a one-texel
//! outline, the rest clear.

use super::art::STAR_RAMPS;
use crate::mesh::js_hypot;
use crate::sd::pixel_kit::{image, palette_of, put, quantize, ramp, Img, Rgb};

pub const STARGLASS_ARCHIVE: u32 = 38302;
/// STARGLASS_ART: archive, record.
pub const STARGLASS_ART: (u32, u32) = (STARGLASS_ARCHIVE, 0);
/// STARGLASS_ART_SIZE: w, h.
pub const STARGLASS_ART_SIZE: (usize, usize) = (20, 22);
pub const STARGLASS_OUTLINE: Rgb = [34, 22, 70];
const SHARD: [[f64; 2]; 7] = [[8., 1.], [13., 3.], [16., 9.], [13., 17.], [9., 21.], [5., 15.], [3., 7.]];
const VEIN: [[f64; 2]; 4] = [[10., 4.], [9., 9.], [11., 13.], [9., 18.]];

fn inside(x: f64, y: f64) -> bool {
    let mut c = false;
    let mut j = SHARD.len() - 1;
    for (i, &[xi, yi]) in SHARD.iter().enumerate() {
        let [xj, yj] = SHARD[j];
        if (yi > y) != (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi {
            c = !c;
        }
        j = i;
    }
    c
}

fn vein_dist(x: f64, y: f64) -> f64 {
    let mut best = f64::INFINITY;
    for w in VEIN.windows(2) {
        let ([ax, ay], [bx, by]) = (w[0], w[1]);
        let (dx, dy) = (bx - ax, by - ay);
        let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        best = best.min(js_hypot(&[x - (ax + t * dx), y - (ay + t * dy)]));
    }
    best
}

/// What a texel of starglass is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Texel {
    Vein,
    Glass,
}

/// starglassTexel: what texel (x, y) is (None: clear).
pub fn starglass_texel(x: i64, y: i64) -> Option<Texel> {
    let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
    if !inside(cx, cy) {
        return None;
    }
    Some(if vein_dist(cx, cy) < 0.75 { Texel::Vein } else { Texel::Glass })
}

/// starglassArt: the picture, rows top-down, RGBA, the clear ground at alpha 0.
pub fn starglass_art() -> Img {
    let (w, h) = STARGLASS_ART_SIZE;
    let (wi, hi) = (w as i64, h as i64);
    let mut img = image(w, h);
    let r = &STAR_RAMPS;
    for y in 0..hi {
        for x in 0..wi {
            let (fx, fy) = (x as f64, y as f64);
            match starglass_texel(x, y) {
                Some(Texel::Vein) => {
                    put(&mut img, fx, fy, ramp(&r.vein, 1.0 - vein_dist(fx + 0.5, fy + 0.5) / 0.75, fx, fy))
                }
                Some(Texel::Glass) => {
                    let lit = starglass_texel(x - 1, y).is_none() || starglass_texel(x, y - 1).is_none();
                    let t = if lit { 0.95 } else { 0.7 - (fy / h as f64) * 0.5 };
                    put(&mut img, fx, fy, ramp(&r.glass, t, fx, fy));
                }
                None => {}
            }
        }
    }
    let near = |x: i64, y: i64| {
        [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)].iter().any(|&(a, b)| starglass_texel(a, b).is_some())
    };
    let mut outline = vec![false; w * h];
    for y in 0..hi {
        for x in 0..wi {
            if starglass_texel(x, y).is_none() && near(x, y) {
                outline[(y * wi + x) as usize] = true;
                put(&mut img, x as f64, y as f64, STARGLASS_OUTLINE);
            }
        }
    }
    let line: &[Rgb] = &[STARGLASS_OUTLINE];
    quantize(&mut img, &palette_of(&[&r.glass, &r.vein, line]));
    for y in 0..hi {
        for x in 0..wi {
            let i = (y * wi + x) as usize;
            if starglass_texel(x, y).is_none() && !outline[i] {
                img.colors[i * 4..i * 4 + 3].fill(0);
            }
        }
    }
    img
}
