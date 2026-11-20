//! The box filter for RGBA pictures (src/formats/resample.js): fits a mod's hi-res sprite into its classic rect, and
//! shrinks a picture past the chosen texture detail when it carries no smaller mip.

/// src/formats/resample.js mipFitSize: the size a mip chain reaches under `max_size` on its longer side, halved until it fits.
pub fn mip_fit_size(width: u32, height: u32, max_size: f64) -> (u32, u32) {
    let (mut w, mut h) = (width, height);
    while (w.max(h) as f64) > max_size && (w > 1 || h > 1) {
        w = (w >> 1).max(1);
        h = (h >> 1).max(1);
    }
    (w, h)
}

/// A store into a Uint8ClampedArray: clamped to 0..255, rounded half to even.
fn clamp8(v: f64) -> u8 {
    if v.is_nan() {
        return 0;
    }
    v.clamp(0.0, 255.0).round_ties_even() as u8
}

/// src/formats/resample.js resampleRgba: box-filter an RGBA picture to w x h, alpha-weighted so a sprite's clear edge does not
/// bleed dark. Sizes round as Math.round does; the same size returns the picture unchanged.
pub fn resample_rgba(src: &[u8], sw: usize, sh: usize, w: f64, h: f64) -> (usize, usize, Vec<u8>) {
    let w = (w + 0.5).floor().max(1.0) as usize;
    let h = (h + 0.5).floor().max(1.0) as usize;
    if sw == w && sh == h {
        return (w, h, src.to_vec());
    }
    let mut out = vec![0u8; w * h * 4];
    let (fx, fy) = (sw as f64 / w as f64, sh as f64 / h as f64);
    for y in 0..h {
        let y0 = y as f64 * fy;
        let y1 = y0 + fy;
        for x in 0..w {
            let x0 = x as f64 * fx;
            let x1 = x0 + fx;
            let (mut r, mut g, mut b, mut a, mut area) = (0.0, 0.0, 0.0, 0.0, 0.0);
            let mut sy = y0.floor() as usize;
            while (sy as f64) < (sh as f64).min(y1.ceil()) {
                let wy = (sy as f64 + 1.0).min(y1) - (sy as f64).max(y0);
                let mut sx = x0.floor() as usize;
                while (sx as f64) < (sw as f64).min(x1.ceil()) {
                    let wgt = wy * ((sx as f64 + 1.0).min(x1) - (sx as f64).max(x0));
                    let i = (sy * sw + sx) * 4;
                    let al = src[i + 3] as f64 * wgt;
                    r += src[i] as f64 * al;
                    g += src[i + 1] as f64 * al;
                    b += src[i + 2] as f64 * al;
                    a += al;
                    area += wgt;
                    sx += 1;
                }
                sy += 1;
            }
            let o = (y * w + x) * 4;
            if a > 0.0 {
                out[o] = clamp8(r / a);
                out[o + 1] = clamp8(g / a);
                out[o + 2] = clamp8(b / a);
            }
            let alpha = if area != 0.0 { a / area } else { 0.0 };
            out[o + 3] = if alpha >= 127.5 {
                255
            } else if alpha < 8.0 {
                0
            } else {
                clamp8(alpha)
            };
        }
    }
    (w, h, out)
}
