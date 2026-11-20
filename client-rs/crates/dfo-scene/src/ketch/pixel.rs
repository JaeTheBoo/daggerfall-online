//! `src/world/superDungeon/sdPixelKit.js`: the pixel kit the ketch's pictures (and the Hour's) are painted with. Value
//! noise, wrapped texels, ramps dithered on a 4 x 4 Bayer matrix, bevels and rivets, and the snap of a picture onto its
//! ramps' palette steps (each texel's palette index kept for the palette's own colours).

use super::look::Ramp;
use crate::makers::js::{round, to_uint8};
use crate::makers::paint::Picture;

pub use crate::makers::paint::rng;

/// A colour as the JS's plain numbers.
pub type Rgb = [f64; 3];

/// noiseField: smooth value noise over an `n` x `m` lattice (kept 32-bit) tiling a `w` x `h` picture.
pub fn noise_field(seed: u32, n: i64, w: f64, h: f64, m: Option<i64>) -> impl Fn(f64, f64) -> f64 {
    let m = m.unwrap_or_else(|| i64::max(1, round((n as f64 * h) / w) as i64));
    let mut r = rng(seed);
    let lat: Vec<f64> = (0..n * m).map(|_| r() as f32 as f64).collect();
    let at = move |i: i64, j: i64| lat[(((j % m) + m) % m * n + ((i % n) + n) % n) as usize];
    let sm = |t: f64| t * t * (3.0 - 2.0 * t);
    move |x, y| {
        let (fx, fy) = ((x / w) * n as f64, (y / h) * m as f64);
        let (i, j) = (fx.floor(), fy.floor());
        let (tx, ty) = (sm(fx - i), sm(fy - j));
        let (i, j) = (i as i64, j as i64);
        let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
        a + (b - a) * tx + (c - a) * ty + (a - b - c + d) * tx * ty
    }
}
/// noiseField over the 64 x 64 picture.
pub fn noise64(seed: u32, n: i64) -> impl Fn(f64, f64) -> f64 {
    noise_field(seed, n, 64.0, 64.0, None)
}

/// `image`: a clear picture.
pub fn image(w: u32, h: u32) -> Picture {
    Picture { width: w, height: h, rgba: vec![0; (w * h * 4) as usize] }
}

/// putTexel: a texel at the rounded point, wrapped onto the picture.
pub fn put_texel(img: &mut Picture, x: f64, y: f64, rgb: Rgb, a: u8) {
    let (w, h) = (img.width as i64, img.height as i64);
    let (x, y) = (round(x) as i64, round(y) as i64);
    let i = ((((y % h) + h) % h) * w + (((x % w) + w) % w)) as usize * 4;
    img.rgba[i] = to_uint8(rgb[0]);
    img.rgba[i + 1] = to_uint8(rgb[1]);
    img.rgba[i + 2] = to_uint8(rgb[2]);
    img.rgba[i + 3] = a;
}

fn clamp8(v: f64) -> f64 {
    round(v.clamp(0.0, 255.0))
}
/// `scale`: a colour times `k`, held to a byte.
pub fn scale(c: Rgb, k: f64) -> Rgb {
    [clamp8(c[0] * k), clamp8(c[1] * k), clamp8(c[2] * k)]
}

const BAYER4: [f64; 16] = [0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0];
fn bayer(x: i64, y: i64) -> f64 {
    (BAYER4[(((y & 3) << 2) | (x & 3)) as usize] + 0.5) / 16.0
}
/// `ramp`: the step at `t` (0..1) along a ramp's colours, dithered between two steps by the texel's place.
pub fn ramp(r: &[Rgb], t: f64, x: i64, y: i64) -> Rgb {
    let f = t.clamp(0.0, 1.0) * (r.len() - 1) as f64;
    let i = f.floor() as usize;
    if i >= r.len() - 1 {
        return r[r.len() - 1];
    }
    r[if f - i as f64 > bayer(x, y) { i + 1 } else { i }]
}
/// `step`: a ramp's step `i`, rounded and held to the ramp.
pub fn step(r: &[Rgb], i: f64) -> Rgb {
    r[f64::max(0.0, f64::min((r.len() - 1) as f64, round(i))) as usize]
}

/// `bevel`: a box's edge, lit along its top and left, dark along its bottom and right.
pub fn bevel(img: &mut Picture, x0: f64, y0: f64, w: f64, h: f64, light: Rgb, dark: Rgb) {
    let mut x = x0;
    while x < x0 + w {
        put_texel(img, x, y0, light, 255);
        put_texel(img, x, y0 + h - 1.0, dark, 255);
        x += 1.0;
    }
    let mut y = y0;
    while y < y0 + h {
        put_texel(img, x0, y, light, 255);
        put_texel(img, x0 + w - 1.0, y, dark, 255);
        y += 1.0;
    }
}
/// `rivet`: a rivet's head, its shade below and right, a glint above.
pub fn rivet(img: &mut Picture, x: f64, y: f64, head: Rgb, shade: Rgb, glint: Rgb) {
    put_texel(img, x - 1.0, y - 1.0, head, 255);
    put_texel(img, x, y - 1.0, glint, 255);
    put_texel(img, x - 1.0, y, head, 255);
    put_texel(img, x, y, head, 255);
    put_texel(img, x + 1.0, y, shade, 255);
    put_texel(img, x, y + 1.0, shade, 255);
    put_texel(img, x + 1.0, y + 1.0, shade, 255);
}

/// quantizeIndexed: each texel snapped to the nearest step of the ramps (the first of equals), the picture changed in
/// place; answers each texel's palette index.
pub fn quantize_indexed(img: &mut Picture, ramps: &[Ramp]) -> Vec<u8> {
    let steps: Vec<(u8, Rgb)> =
        ramps.iter().flat_map(|r| r.idx.iter().zip(r.fallback).map(|(&i, &p)| (i, p))).collect();
    let mut out = Vec::with_capacity(img.rgba.len() / 4);
    for px in img.rgba.chunks_exact_mut(4) {
        let mut best = steps[0];
        let mut d = f64::INFINITY;
        for &s in &steps {
            let e = (s.1[0] - px[0] as f64).powi(2) + (s.1[1] - px[1] as f64).powi(2) + (s.1[2] - px[2] as f64).powi(2);
            if e < d {
                d = e;
                best = s;
            }
        }
        px[0] = best.1[0] as u8;
        px[1] = best.1[1] as u8;
        px[2] = best.1[2] as u8;
        out.push(best.0);
    }
    out
}
