//! src/world/superDungeon/sdPixelKit.js: the Hour's paint box. Every picture the Hour paints in code is painted with it: a seeded rng (the
//! port's mulberry32, `makers::paint::rng`), tileable value noise, a ramp through a 4x4 ordered dither, 1-px bevels,
//! rivets and the last pass that forces every texel onto the picture's palette.

use std::collections::HashMap;

use crate::makers::js::round;
pub use crate::makers::paint::rng;

pub type Rgb = [u8; 3];

/// An RGBA picture, row 0 the texture's v 0 (`{ width, height, colors }`).
#[derive(Clone, Debug, PartialEq)]
pub struct Img {
    pub width: usize,
    pub height: usize,
    pub colors: Vec<u8>,
}

/// A picture and its own light (`{ albedo, emission }`).
#[derive(Clone, Debug, PartialEq)]
pub struct Art {
    pub albedo: Img,
    pub emission: Img,
}

/// src/world/superDungeon/sdPixelKit.js image: a blank W x H picture (all zero).
pub fn image(w: usize, h: usize) -> Img {
    Img { width: w, height: h, colors: vec![0; w * h * 4] }
}

/// src/world/superDungeon/sdPixelKit.js noiseField: value noise over an n x m lattice (32-bit floats), tileable over W x H, 0..1.
pub fn noise_field(seed: u32, n: i64, w: f64, h: f64, m: Option<i64>) -> impl Fn(f64, f64) -> f64 {
    let m = m.unwrap_or_else(|| (round((n as f64 * h) / w) as i64).max(1));
    let mut r = rng(seed);
    let lat: Vec<f64> = (0..n * m).map(|_| r() as f32 as f64).collect();
    let at = move |i: i64, j: i64| lat[(j.rem_euclid(m) * n + i.rem_euclid(n)) as usize];
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    move |x, y| {
        let (fx, fy) = ((x / w) * n as f64, (y / h) * m as f64);
        let (i, j) = (fx.floor(), fy.floor());
        let (tx, ty) = (smooth(fx - i), smooth(fy - j));
        let (i, j) = (i as i64, j as i64);
        let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
        a + (b - a) * tx + (c - a) * ty + (a - b - c + d) * tx * ty
    }
}

/// noiseField with its defaults (W 64, H W, m from the aspect).
pub fn noise(seed: u32, n: i64) -> impl Fn(f64, f64) -> f64 {
    noise_field(seed, n, 64.0, 64.0, None)
}

fn wrap_index(img: &Img, x: f64, y: f64) -> usize {
    let (w, h) = (img.width as i64, img.height as i64);
    let (x, y) = (round(x) as i64, round(y) as i64);
    ((y.rem_euclid(h) * w + x.rem_euclid(w)) * 4) as usize
}

/// src/world/superDungeon/sdPixelKit.js putTexel: paint texel (x, y), wrapping.
pub fn put_texel(img: &mut Img, x: f64, y: f64, rgb: Rgb, a: u8) {
    let i = wrap_index(img, x, y);
    img.colors[i..i + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], a]);
}

/// putTexel, opaque.
pub fn put(img: &mut Img, x: f64, y: f64, rgb: Rgb) {
    put_texel(img, x, y, rgb, 255);
}

/// src/world/superDungeon/sdPixelKit.js texelAt: texel (x, y), wrapping.
pub fn texel_at(img: &Img, x: f64, y: f64) -> Rgb {
    let i = wrap_index(img, x, y);
    [img.colors[i], img.colors[i + 1], img.colors[i + 2]]
}

/// clamp8: rounded into 0..255 (`Math.round`).
pub fn clamp8(v: f64) -> u8 {
    round(v.clamp(0.0, 255.0)) as u8
}

pub fn blend_rgb(a: Rgb, b: Rgb, t: f64) -> Rgb {
    std::array::from_fn(|k| clamp8(a[k] as f64 + (b[k] as f64 - a[k] as f64) * t))
}

pub fn scale(c: Rgb, k: f64) -> Rgb {
    std::array::from_fn(|i| clamp8(c[i] as f64 * k))
}

/// The 4x4 Bayer matrix, 0..15.
pub const BAYER4: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/// Bayer threshold at texel (x, y), in (0, 1) (the JS's `& 3` on 32-bit integers).
pub fn bayer(x: f64, y: f64) -> f64 {
    let (x, y) = (x as i64 as i32, y as i64 as i32);
    (BAYER4[(((y & 3) << 2) | (x & 3)) as usize] as f64 + 0.5) / 16.0
}

/// src/world/superDungeon/sdPixelKit.js ramp: a ramp at `t` through the ordered dither at (x, y), always one of its steps.
pub fn ramp(r: &[Rgb], t: f64, x: f64, y: f64) -> Rgb {
    let f = t.clamp(0.0, 1.0) * (r.len() - 1) as f64;
    let i = f.floor();
    if i >= (r.len() - 1) as f64 {
        return r[r.len() - 1];
    }
    r[if f - i > bayer(x, y) { i as usize + 1 } else { i as usize }]
}

/// src/world/superDungeon/sdPixelKit.js step: a ramp's step `i`, clamped.
pub fn step(r: &[Rgb], i: f64) -> Rgb {
    r[(round(i).clamp(0.0, (r.len() - 1) as f64)) as usize]
}

/// src/world/superDungeon/sdPixelKit.js bevel: a raised block's 1-px bevel, lit top-left.
pub fn bevel(img: &mut Img, x0: i64, y0: i64, w: i64, h: i64, light: Rgb, dark: Rgb) {
    for x in x0..x0 + w {
        put(img, x as f64, y0 as f64, light);
        put(img, x as f64, (y0 + h - 1) as f64, dark);
    }
    for y in y0..y0 + h {
        put(img, x0 as f64, y as f64, light);
        put(img, (x0 + w - 1) as f64, y as f64, dark);
    }
}

/// src/world/superDungeon/sdPixelKit.js rivet: a 3x3 rivet centred at (x, y).
pub fn rivet(img: &mut Img, x: f64, y: f64, head: Rgb, shade: Rgb, glint: Rgb) {
    put(img, x - 1.0, y - 1.0, head);
    put(img, x, y - 1.0, glint);
    put(img, x - 1.0, y, head);
    put(img, x, y, head);
    put(img, x + 1.0, y, shade);
    put(img, x, y + 1.0, shade);
    put(img, x + 1.0, y + 1.0, shade);
}

/// src/world/superDungeon/sdPixelKit.js paletteOf: every colour of the ramps, flattened.
pub fn palette_of(ramps: &[&[Rgb]]) -> Vec<Rgb> {
    ramps.iter().flat_map(|r| r.iter().copied()).collect()
}

/// src/world/superDungeon/sdPixelKit.js quantize: every texel to its nearest palette colour (squared sRGB distance, first wins a tie).
pub fn quantize<'a>(img: &'a mut Img, palette: &[Rgb]) -> &'a mut Img {
    let mut cache: HashMap<[u8; 3], Rgb> = HashMap::new();
    for px in img.colors.chunks_exact_mut(4) {
        let key = [px[0], px[1], px[2]];
        let best = *cache.entry(key).or_insert_with(|| {
            let mut d = i64::MAX;
            let mut best = palette[0];
            for p in palette {
                let e: i64 = (0..3).map(|k| (p[k] as i64 - key[k] as i64).pow(2)).sum();
                if e < d {
                    d = e;
                    best = *p;
                }
            }
            best
        });
        px[..3].copy_from_slice(&best);
    }
    img
}

/// src/world/superDungeon/sdPixelKit.js offPalette: how many texels are not in the palette.
pub fn off_palette(img: &Img, palette: &[Rgb]) -> usize {
    img.colors.chunks_exact(4).filter(|px| !palette.iter().any(|p| p[..] == px[..3])).count()
}
