//! A POI material's pictures baked (`src/poi/poiRuntime.js`): the albedo (`bake_albedo`: the tint multiplied in, a
//! cutout's alpha cut to all or nothing at its own cutoff, a blend's kept), every clear texel coloured from its nearest
//! (`bleed_clear`), and the emission map (`bake_emission`), each in color32 order (row 0 the picture's bottom). The JS
//! runs them as generators a slice a frame (POI_STEP_UNITS); here each runs to its end, with the same bytes. The rest of
//! poiRuntime.js (the looks, the samplers, the matrices) is dfo-actors `poi::runtime`'s.

use dfo_js::round;
use dfo_motor::jsmath::{max, min};

/// A picture: its size and RGBA bytes, row 0 its top.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

/// What a bake reads of a material.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PoiMaterial {
    /// `color` (None: white); a short list reads its missing channels as undefined (NaN).
    pub color: Option<Vec<f64>>,
    /// `alpha`: 'opaque', 'cutout' or 'blend'.
    pub alpha: Option<String>,
    pub cutoff: Option<f64>,
    /// `emissive`: an emissive picture is named.
    pub emissive: bool,
    pub emissive_color: Option<Vec<f64>>,
}

/// `Math.min(Math.max(c, 0), 1)`.
fn unit(c: f64) -> f64 {
    min(max(c, 0.0), 1.0)
}
/// A Uint8Array's store of a number.
fn byte(v: f64) -> u8 {
    if v.is_finite() {
        (v.trunc() as i64).rem_euclid(256) as u8
    } else {
        0
    }
}
fn channels(list: &Option<Vec<f64>>, default: &[f64]) -> Vec<f64> {
    let l = list.as_deref().unwrap_or(default);
    (0..default.len()).map(|i| unit(l.get(i).copied().unwrap_or(f64::NAN))).collect()
}

/// `emits(m)`: an emissive picture, or an emissive colour above nought.
pub fn emits(m: &PoiMaterial) -> bool {
    m.emissive || m.emissive_color.as_deref().unwrap_or(&[0.0, 0.0, 0.0]).iter().any(|&c| c > 0.0)
}

/// `bakeAlbedo(image, m)`: `(width, height, colors)`, or None where the picture's bytes are not its size's (the JS
/// throws).
pub fn bake_albedo(image: Option<&Picture>, m: &PoiMaterial) -> Option<(usize, usize, Vec<u8>)> {
    let c = channels(&m.color, &[1.0, 1.0, 1.0, 1.0]);
    let (w, h) = image.map_or((1, 1), |p| (p.width, p.height));
    let white = [255u8; 4];
    let src: &[u8] = image.map_or(&white, |p| &p.data);
    if src.len() != w * h * 4 {
        return None;
    }
    let mut out = vec![0u8; w * h * 4];
    let alpha = m.alpha.as_deref();
    let cut = (alpha == Some("cutout")).then(|| unit(m.cutoff.unwrap_or(0.5)));
    for y in 0..h {
        let (from, to) = (y * w * 4, (h - 1 - y) * w * 4);
        for x in (0..w * 4).step_by(4) {
            let (i, o) = (from + x, to + x);
            for k in 0..3 {
                out[o + k] = byte(round(f64::from(src[i + k]) * c[k]));
            }
            let a = (f64::from(src[i + 3]) / 255.0) * c[3];
            out[o + 3] = if alpha == Some("blend") {
                byte(round(a * 255.0))
            } else if let Some(cut) = cut {
                if a >= cut {
                    255
                } else {
                    0
                }
            } else {
                255
            };
        }
    }
    if alpha == Some("blend") || cut.is_some() {
        bleed_clear(&mut out, w, h);
    }
    Some((w, h, out))
}

/// `bleedClearSteps(c, w, h)` run whole: every clear texel coloured from its nearest, a ring at a time, alphas
/// untouched. A picture with no clear texel, or nothing but, is left as it is.
pub fn bleed_clear(c: &mut [u8], w: usize, h: usize) {
    let n = w * h;
    let mut state = vec![0u8; n];
    let mut solid = 0;
    for (i, s) in state.iter_mut().enumerate() {
        if c[i * 4 + 3] > 0 {
            *s = 2;
            solid += 1;
        }
    }
    if solid == 0 || solid == n {
        return;
    }
    let mut ring: Vec<usize> = Vec::with_capacity(n - solid);
    for i in 0..n {
        if state[i] != 0 {
            continue;
        }
        let (x, y) = (i % w, i / w);
        'near: for yy in y.saturating_sub(1)..=(y + 1).min(h - 1) {
            for xx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                if state[yy * w + xx] == 2 {
                    state[i] = 1;
                    ring.push(i);
                    break 'near;
                }
            }
        }
    }
    let mut start = 0;
    while start < ring.len() {
        let stop = ring.len();
        for q in start..stop {
            let i = ring[q];
            let (x, y) = (i % w, i / w);
            let (mut r, mut g, mut b, mut wt) = (0f64, 0f64, 0f64, 0f64);
            for yy in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for xx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    let j = yy * w + xx;
                    if state[j] == 2 {
                        // a texel of an earlier ring is clear, and counts whole
                        let k = f64::from(if c[j * 4 + 3] == 0 { 255 } else { c[j * 4 + 3] });
                        r += f64::from(c[j * 4]) * k;
                        g += f64::from(c[j * 4 + 1]) * k;
                        b += f64::from(c[j * 4 + 2]) * k;
                        wt += k;
                    } else if state[j] == 0 {
                        state[j] = 1;
                        ring.push(j);
                    }
                }
            }
            c[i * 4] = byte(round(r / wt));
            c[i * 4 + 1] = byte(round(g / wt));
            c[i * 4 + 2] = byte(round(b / wt));
        }
        for &i in &ring[start..stop] {
            state[i] = 2;
        }
        start = stop;
    }
}

/// `bakeEmission(image, m, size)`: `(width, height, colors)`, or None for a material that emits nothing.
pub fn bake_emission(
    image: Option<&Picture>,
    m: &PoiMaterial,
    size: (usize, usize),
) -> Option<(usize, usize, Vec<u8>)> {
    if !emits(m) {
        return None;
    }
    let e = channels(&m.emissive_color, &[0.0, 0.0, 0.0]);
    let (w, h) = image.map_or(size, |p| (p.width, p.height));
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        let (from, to) = (y * w * 4, (h - 1 - y) * w * 4);
        for x in (0..w * 4).step_by(4) {
            let (i, o) = (from + x, to + x);
            for k in 0..3 {
                // a byte past a short picture's end reads undefined: NaN, stored as 0
                let s = image.map_or(255.0, |p| p.data.get(i + k).map_or(f64::NAN, |&v| f64::from(v)));
                out[o + k] = byte(round(s * e[k]));
            }
            out[o + 3] = 255;
        }
    }
    Some((w, h, out))
}
