//! Port of src/render/grahtOakArt.js: the Graht-oak's pictures, painted from seeds (no file, nobody's picture): its
//! bark, its leaves and its cards (a spray of leaves on twigs, and a liana), each tiling at its own size, plus the
//! value noise the landmarks' pictures share and a mip chain that keeps a card's alpha at its half cut.
//!
//! Pure: RGBA bytes top row first. Left to the host: the upload through the renderer's atlas.
use dfo_js::jsmath::{cos, sin};
use dfo_js::round as js_round;

/// The pictures' sizes (texels): each a power of two, so its noise wraps whole.
pub const BARK_SIZE: (usize, usize) = (64, 128);
pub const LEAVES_SIZE: (usize, usize) = (64, 64);
pub const CARDS_SIZE: (usize, usize) = (128, 64);

/// The palettes (sRGB bytes), dark to light.
pub const BARK_PALETTE: [[u8; 3]; 6] =
    [[38, 31, 26], [58, 47, 38], [79, 66, 52], [101, 87, 70], [126, 112, 92], [150, 138, 116]];
pub const MOSS_PALETTE: [[u8; 3]; 3] = [[46, 60, 30], [66, 84, 38], [92, 110, 50]];
pub const LEAVES_PALETTE: [[u8; 3]; 6] =
    [[30, 56, 26], [42, 74, 32], [56, 92, 38], [72, 110, 44], [92, 128, 52], [118, 148, 64]];
pub const TWIG: [u8; 3] = [70, 56, 40];

/// A picture: RGBA bytes, top row first.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

/// An integer hash of a lattice point, wrapped at `w` x `h`, in [0, 1).
fn hash2(x: f64, y: f64, w: f64, h: f64, salt: i64) -> f64 {
    let xi = ((x % w) + w) % w;
    let yi = ((y % h) + h) % h;
    let mut n = (xi as i64 as u32)
        .wrapping_mul(374761393)
        .wrapping_add((yi as i64 as u32).wrapping_mul(668265263))
        .wrapping_add((salt as u32).wrapping_mul(2246822519));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    (n ^ (n >> 16)) as f64 / 4294967296.0
}

/// Value noise on a lattice of `cx` x `cy` texels a cell, wrapping at the picture's `w` x `h`.
pub fn vnoise(x: f64, y: f64, cx: f64, cy: f64, w: f64, h: f64, salt: i64) -> f64 {
    let (gx, gy) = (x / cx, y / cy);
    let (ix, iy) = (gx.floor(), gy.floor());
    let (fx, fy) = (gx - ix, gy - iy);
    let (nw, nh) = (w / cx, h / cy);
    let u = fx * fx * (3.0 - 2.0 * fx);
    let v = fy * fy * (3.0 - 2.0 * fy);
    let a = hash2(ix, iy, nw, nh, salt);
    let b = hash2(ix + 1.0, iy, nw, nh, salt);
    let c = hash2(ix, iy + 1.0, nw, nh, salt);
    let d = hash2(ix + 1.0, iy + 1.0, nw, nh, salt);
    (a + (b - a) * u) * (1.0 - v) + (c + (d - c) * u) * v
}

fn shade(pal: &[[u8; 3]], t: f64) -> [u8; 3] {
    let i = (t * pal.len() as f64).floor().min((pal.len() - 1) as f64).max(0.0);
    pal[i as usize]
}

fn paint(w: usize, h: usize, mut texel: impl FnMut(f64, f64) -> [u8; 3]) -> Picture {
    let mut data = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let c = texel(x as f64, y as f64);
            let o = (y * w + x) * 4;
            data[o..o + 3].copy_from_slice(&c);
            data[o + 3] = 255;
        }
    }
    Picture { width: w, height: h, data }
}

/// The bark: deep vertical furrows, lit ridges and dark cracks, moss in the cracks' patches.
pub fn bark_picture() -> Picture {
    let (w, h) = BARK_SIZE;
    let (wf, hf) = (w as f64, h as f64);
    paint(w, h, |x, y| {
        let warp = 3.0 * (vnoise(x, y, 16.0, 32.0, wf, hf, 7) - 0.5);
        let ridge = (vnoise(x + warp, y, 8.0, 64.0, wf, hf, 11) * 2.0 - 1.0).abs();
        let fine = vnoise(x, y, 4.0, 8.0, wf, hf, 13);
        let plate = vnoise(x, y, 16.0, 16.0, wf, hf, 17);
        let t = 0.15 + 0.6 * ridge.powf(0.7) + 0.18 * (fine - 0.5) + 0.12 * (plate - 0.5);
        let mut c = shade(&BARK_PALETTE, t);
        let moss = vnoise(x, y, 16.0, 16.0, wf, hf, 23) * 0.7 + vnoise(x, y, 4.0, 4.0, wf, hf, 29) * 0.3;
        if moss > 0.62 && ridge < 0.55 {
            c = shade(&MOSS_PALETTE, (moss - 0.62) / 0.3 + 0.2 * fine);
        }
        c
    })
}

/// The leaves: clumps of greens, lighter on their tops, darker in the hollows between.
pub fn leaves_picture() -> Picture {
    let (w, h) = LEAVES_SIZE;
    let (wf, hf) = (w as f64, h as f64);
    paint(w, h, |x, y| {
        let clump = vnoise(x, y, 8.0, 8.0, wf, hf, 31);
        let leaf = vnoise(x, y, 2.0, 2.0, wf, hf, 37);
        let broad = vnoise(x, y, 32.0, 32.0, wf, hf, 41);
        shade(&LEAVES_PALETTE, 0.18 + 0.5 * clump + 0.22 * (leaf - 0.5) + 0.2 * (broad - 0.5))
    })
}

/// The cards: the left half a spray of leaves on twigs, the third quarter a liana hung with leaves (tiling down),
/// the last quarter clear; alpha 255 where it is picture, 0 where it is not.
pub fn cards_picture() -> Picture {
    let (w, h) = CARDS_SIZE;
    let (wf, hf) = (w as f64, h as f64);
    let mut out = vec![0u8; w * h * 4];
    let mut put = |x: f64, y: f64, c: [u8; 3]| {
        let (x, y) = (js_round(x), js_round(y));
        if x < 0.0 || x >= wf || y < 0.0 || y >= hf {
            return;
        }
        let o = (y as usize * w + x as usize) * 4;
        out[o..o + 3].copy_from_slice(&c);
        out[o + 3] = 255;
    };
    // an ellipse of `len` x `wid` texels along angle `a`, lighter toward its tip
    let leaf = |put: &mut dyn FnMut(f64, f64, [u8; 3]), cx: f64, cy: f64, a: f64, len: f64, wid: f64, base: f64| {
        let (ca, sa) = (cos(a), sin(a));
        let mut v = -len;
        while v <= len {
            let mut u = -wid;
            while u <= wid {
                if (v * v) / (len * len) + (u * u) / (wid * wid) <= 1.0 {
                    let lit = ((LEAVES_PALETTE.len() - 1) as f64).min(base + if v > len * 0.3 { 1.0 } else { 0.0 });
                    put(cx + ca * v - sa * u, cy + sa * v + ca * u, LEAVES_PALETTE[lit.max(0.0) as usize]);
                }
                u += 1.0;
            }
            v += 1.0;
        }
    };
    let mut seed: u32 = 1;
    let mut rnd = || {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        seed as f64 / 4294967296.0
    };
    let half = wf / 2.0;
    for k in 0..9 {
        let a = -std::f64::consts::PI / 2.0 + (k as f64 / 8.0 - 0.5) * 2.2 + (rnd() - 0.5) * 0.2;
        let len = 34.0 + rnd() * 26.0;
        let mut x = half / 2.0 + (rnd() - 0.5) * 6.0;
        let mut y = hf - 2.0;
        let mut s = 0.0;
        while s < len {
            x += cos(a) * 0.9 + (rnd() - 0.5) * 0.6;
            y += sin(a) * 0.9;
            if x < 2.0 || x > half - 3.0 || y < 2.0 {
                break;
            }
            if s < len * 0.7 {
                put(x, y, TWIG);
            }
            if s > 6.0 && s % 3.0 == 0.0 {
                let side = if (s / 3.0) % 2.0 != 0.0 { 1.0 } else { -1.0 };
                let (lx, ly) = (x + cos(a + side * 1.2) * 3.0, y + sin(a + side * 1.2) * 3.0);
                let (len2, wid) = (3.0 + rnd() * 2.5, 1.6 + rnd());
                let base = 1.0 + (rnd() * 4.0).floor();
                leaf(&mut put, lx, ly, a + side * 0.9, len2, wid, base);
            }
            s += 1.0;
        }
    }
    let l0 = half + wf / 8.0;
    for yi in 0..h {
        let y = yi as f64;
        let x = l0 + 2.2 * sin((y / hf) * 4.0 * std::f64::consts::PI);
        put(x, y, TWIG);
        put(x + 1.0, y, TWIG);
        if yi % 8 == 3 {
            let odd = (y / 8.0) % 2.0 != 0.0;
            let base = 2.0 + (yi % 3) as f64;
            leaf(&mut put, x + if odd { 4.0 } else { -4.0 }, y + 1.0, if odd { 0.5 } else { 2.6 }, 3.2, 1.6, base);
        }
    }
    Picture { width: w, height: h, data: out }
}

/// A picture's mip chain: each level the box of the four under it, colour weighted by alpha, alpha kept at its own
/// half cut, down to 1 x 1; level 0 the picture.
pub fn mip_chain(pic: &Picture) -> Vec<Picture> {
    let mut levels = vec![pic.clone()];
    while let Some(cur) = levels.last().filter(|c| c.width > 1 || c.height > 1) {
        let (w, h) = ((cur.width >> 1).max(1), (cur.height >> 1).max(1));
        let mut d = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let (mut r, mut g, mut b, mut a, mut n) = (0.0, 0.0, 0.0, 0.0, 0.0);
                for dy in 0..2 {
                    for dx in 0..2 {
                        let (sx, sy) = ((cur.width - 1).min(x * 2 + dx), (cur.height - 1).min(y * 2 + dy));
                        let o = (sy * cur.width + sx) * 4;
                        let al = cur.data[o + 3] as f64;
                        r += cur.data[o] as f64 * al;
                        g += cur.data[o + 1] as f64 * al;
                        b += cur.data[o + 2] as f64 * al;
                        a += al;
                        n += 1.0;
                    }
                }
                let o = (y * w + x) * 4;
                if a > 0.0 {
                    d[o] = js_round(r / a) as u8;
                    d[o + 1] = js_round(g / a) as u8;
                    d[o + 2] = js_round(b / a) as u8;
                }
                d[o + 3] = if a / n >= 128.0 { 255 } else { 0 };
            }
        }
        levels.push(Picture { width: w, height: h, data: d });
    }
    levels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_wraps_at_the_picture() {
        for (x, y) in [(3.0, 5.0), (10.5, 70.25)] {
            assert_eq!(vnoise(x, y, 8.0, 16.0, 64.0, 128.0, 3), vnoise(x + 64.0, y - 128.0, 8.0, 16.0, 64.0, 128.0, 3));
        }
    }

    #[test]
    fn mips_cut_alpha_at_half() {
        let pic = Picture { width: 2, height: 1, data: vec![9, 9, 9, 255, 0, 0, 0, 0] };
        let m = mip_chain(&pic);
        assert_eq!(m[1].data, vec![9, 9, 9, 0]);
    }
}
