//! src/world/dfLook.js: the port's own painted pictures in Daggerfall's own colours. Each texel is GRAINED (its light jittered,
//! half by the texel and half by its 2 x 2 block) and then SNAPPED to the nearest colour of the player's ART_PAL.COL
//! (indices 1..255; 0 is a record's clear texel), nearest in OKLab with hue weighed above light. A clear texel and
//! every texel's alpha are left as they are. The grain is a hash of the picture's seed and the texel's place, so every
//! client draws the same picture and a tiling picture has no seam.
//!
//! The JS keeps the palette in module state; here a [`DfLook`] holds it (and its lookup cache) and the host keeps one.

/// How far a texel's light is jittered either way, in 0-255 steps of each channel.
pub const DF_GRAIN: f64 = 10.0;
/// How much farther a step in hue counts than a step in light.
pub const HUE_WEIGHT: f64 = 4.0;

/// V8's Math.cbrt (ieee754::cbrt, FreeBSD's s_cbrt.c). The libm crate's cbrt is correctly rounded and lands an ulp
/// apart from it now and then, which moves a texel to another palette index.
#[allow(clippy::excessive_precision)] // FreeBSD's constants, verbatim
fn cbrt(x: f64) -> f64 {
    const B1: u32 = 715094163;
    const B2: u32 = 696219795;
    const P0: f64 = 1.87595182427177009643;
    const P1: f64 = -1.88497979543377169875;
    const P2: f64 = 1.621429720105354466140;
    const P3: f64 = -0.758397934778766047437;
    const P4: f64 = 0.145996192886612446982;
    let bits = x.to_bits();
    let (mut hx, low) = ((bits >> 32) as u32, bits as u32);
    let sign = hx & 0x8000_0000;
    hx ^= sign;
    if hx >= 0x7ff0_0000 {
        return x + x;
    }
    let mut t = if hx < 0x0010_0000 {
        if (hx | low) == 0 {
            return x;
        }
        let t = f64::from_bits(0x4350_0000u64 << 32) * x;
        let high = (t.to_bits() >> 32) as u32;
        f64::from_bits(((sign | ((high & 0x7fff_ffff) / 3 + B2)) as u64) << 32)
    } else {
        f64::from_bits(((sign | (hx / 3 + B1)) as u64) << 32)
    };
    let r = (t * t) * (t / x);
    t *= (P0 + r * (P1 + r * P2)) + ((r * r) * r) * (P3 + r * P4);
    t = f64::from_bits((t.to_bits().wrapping_add(0x8000_0000)) & 0xffff_ffff_c000_0000);
    let s = t * t;
    let r = x / s;
    let w = t + t;
    let r = (r - t) / (w + r);
    t + t * r
}

/// A colour in OKLab (Ottosson's).
pub fn oklab(r: f64, g: f64, b: f64) -> [f64; 3] {
    let lin = |c: f64| {
        let c = c / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            libm::pow((c + 0.055) / 1.055, 2.4)
        }
    };
    let (r, g, b) = (lin(r), lin(g), lin(b));
    let l = cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
    let m = cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
    let s = cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
    [
        0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    ]
}

/// The palette index nearest a colour (1..255), in OKLab with hue weighed [`HUE_WEIGHT`]. `lab` holds the palette in
/// OKLab as 32-bit floats, as the JS's Float32Array does.
pub fn nearest_index(lab: &[f32], r: f64, g: f64, b: f64) -> usize {
    let [l0, a0, b0] = oklab(r, g, b);
    let (mut best, mut best_d) = (1, f64::INFINITY);
    for i in 1..256 {
        let (dl, da, db) = (l0 - lab[i * 3] as f64, a0 - lab[i * 3 + 1] as f64, b0 - lab[i * 3 + 2] as f64);
        let d = dl * dl + HUE_WEIGHT * HUE_WEIGHT * (da * da + db * db);
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    best
}

/// A texel's grain, -1..1: a hash of the picture's seed and the texel's place.
pub fn texel_grain(seed: i32, x: i32, y: i32) -> f64 {
    let mut h = (seed ^ 0x9e3779b9u32 as i32).wrapping_mul(0x85ebca6bu32 as i32)
        ^ x.wrapping_add(1).wrapping_mul(0xc2b2ae35u32 as i32)
        ^ y.wrapping_add(1).wrapping_mul(0x27d4eb2f);
    h = (h ^ ((h as u32) >> 15) as i32).wrapping_mul(0x2c1b3c6d);
    h = (h ^ ((h as u32) >> 12) as i32).wrapping_mul(0x297a2d39);
    h ^= ((h as u32) >> 15) as i32;
    ((h as u32) as f64 / 4294967295.0) * 2.0 - 1.0
}

/// A picture's seed from its archive and record: each record its own grain.
pub fn look_seed(archive: i32, record: i32) -> i32 {
    archive.wrapping_mul(1000003).wrapping_add(record)
}

/// The look laid over pictures: the palette's colours, the palette in OKLab and a 6-bit-a-channel lookup filled as asked.
pub struct DfLook {
    rgb: [u8; 768],
    lab: Vec<f32>,
    lut: Vec<i16>,
}

impl DfLook {
    /// The look over a palette's 256 colours (ART_PAL.COL, flat RGB).
    pub fn new(rgb: [u8; 768]) -> Self {
        let lab = (0..256)
            .flat_map(|i| oklab(rgb[i * 3] as f64, rgb[i * 3 + 1] as f64, rgb[i * 3 + 2] as f64))
            .map(|v| v as f32)
            .collect();
        DfLook { rgb, lab, lut: vec![-1; 1 << 18] }
    }

    /// The palette's colours, flat.
    pub fn palette_rgb(&self) -> &[u8; 768] {
        &self.rgb
    }

    /// dfLook: a painted RGBA picture `width` wide, grained and snapped, as a new picture of the same shape.
    pub fn apply(&mut self, src: &[u8], width: usize, seed: i32) -> Vec<u8> {
        let mut out = vec![0u8; src.len()];
        for (t, (o, s)) in out.chunks_exact_mut(4).zip(src.chunks_exact(4)).enumerate() {
            o[3] = s[3];
            if s[3] == 0 {
                o[..3].copy_from_slice(&s[..3]);
                continue;
            }
            let (x, y) = ((t % width) as i32, (t / width) as i32);
            let j = DF_GRAIN * 0.5 * (texel_grain(seed, x, y) + texel_grain(!seed, x >> 1, y >> 1));
            let ch = |c: u8| ((c as f64 + j).clamp(0.0, 255.0) as i32) >> 2;
            let (r, g, b) = (ch(s[0]), ch(s[1]), ch(s[2]));
            let key = ((r << 12) | (g << 6) | b) as usize;
            if self.lut[key] < 0 {
                let i = nearest_index(&self.lab, (r * 4 + 2) as f64, (g * 4 + 2) as f64, (b * 4 + 2) as f64);
                self.lut[key] = i as i16;
            }
            let idx = self.lut[key] as usize;
            o[..3].copy_from_slice(&self.rgb[idx * 3..idx * 3 + 3]);
        }
        out
    }
}
