//! The guns' flash on one shot frame (src/combat/gun/gunFlash.js): the white-hot core's largest 8-connected body,
//! that body's centre (where the shot leaves), and the flame grown out of it. Both guns' art reads these, so the
//! gilded leaf and the muzzle point stay off the flash. Pure: RGBA bytes in, 0/1 masks out.

/// White-hot: a texel at or over this luma (0..255) is the flash's core.
pub const FLASH_LUMA: f64 = 215.0;

const NB: [(i64, i64); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

fn luma(data: &[u8], i: usize) -> f64 {
    f64::from(data[i * 4]) * 0.299 + f64::from(data[i * 4 + 1]) * 0.587 + f64::from(data[i * 4 + 2]) * 0.114
}

/// Texels joined to `seeds` (8-connected) that are drawn and pass `ok`, marked 1 in `into`.
fn flood(w: usize, h: usize, data: &[u8], seeds: Vec<usize>, into: &mut [u8], ok: impl Fn(usize) -> bool) {
    for &i in &seeds {
        into[i] = 1;
    }
    let mut st = seeds;
    while let Some(i) = st.pop() {
        let (x, y) = ((i % w) as i64, (i / w) as i64);
        for (dx, dy) in NB {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                continue;
            }
            let j = ny as usize * w + nx as usize;
            if into[j] == 0 && data[j * 4 + 3] >= 128 && ok(j) {
                into[j] = 1;
                st.push(j);
            }
        }
    }
}

/// The flash's core: the largest 8-connected body of drawn white-hot texels (the first found wins a tie), or None
/// with no flash.
pub fn flash_body(w: usize, h: usize, data: &[u8]) -> Option<Vec<u8>> {
    let hot = |i: usize| luma(data, i) >= FLASH_LUMA;
    let mut seen = vec![0u8; w * h];
    let (mut body, mut size) = (None, 0);
    for i in 0..w * h {
        if seen[i] != 0 || data[i * 4 + 3] < 128 || !hot(i) {
            continue;
        }
        let mut one = vec![0u8; w * h];
        flood(w, h, data, vec![i], &mut one, hot);
        let mut n = 0;
        for (s, &o) in seen.iter_mut().zip(&one) {
            if o != 0 {
                *s = 1;
                n += 1;
            }
        }
        if n > size {
            size = n;
            body = Some(one);
        }
    }
    body
}

/// Where the shot leaves: the core's centre as fractions of the frame (x from its left, y from its top), or None
/// with no flash.
pub fn flash_body_point(w: usize, h: usize, data: &[u8]) -> Option<[f64; 2]> {
    let body = flash_body(w, h, data)?;
    let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
    for (i, &b) in body.iter().enumerate() {
        if b != 0 {
            sx += (i % w) as f64 + 0.5;
            sy += (i / w) as f64 + 0.5;
            n += 1.0;
        }
    }
    Some([sx / n / w as f64, sy / n / h as f64])
}

/// The flash's texels: the core grown through the flame's glow, the touching texels at burnt-out red (an additive
/// flame clips red, the brass does not) and bright. All zero on a frame with no flash.
pub fn flash_mask(w: usize, h: usize, data: &[u8]) -> Vec<u8> {
    let mut mask = vec![0u8; w * h];
    let Some(body) = flash_body(w, h, data) else {
        return mask;
    };
    let seeds = (0..w * h).filter(|&k| body[k] != 0).collect();
    flood(w, h, data, seeds, &mut mask, |j| data[j * 4] >= 245 && luma(data, j) >= 150.0);
    mask
}
