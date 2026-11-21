//! The menu's pixel night (src/ui/pixelGround.js `drawPixelGround`): a dithered fog ramp with seeded stars, the
//! loading screen's floor whatever stands on it. Byte for byte the JS's still frame (`t` 0).

const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
const RAMP: [[u8; 3]; 6] = [
    [0x07, 0x08, 0x0d],
    [0x0b, 0x0d, 0x14],
    [0x10, 0x14, 0x1d],
    [0x16, 0x1c, 0x27],
    [0x1e, 0x26, 0x32],
    [0x28, 0x31, 0x3f],
];
/// SCALE: one art pixel is 4 css pixels. OVER: the canvas overdraws 150% so the drift never shows an edge.
const SCALE: f64 = 4.0;
const OVER: f64 = 1.5;

/// The sky for a `w` x `h` viewport at `t` seconds: its size and RGBA.
pub fn draw(w: f64, h: f64, t: f64) -> (u32, u32, Vec<u8>) {
    let wd = ((w * OVER) / SCALE).ceil().max(4.0) as usize;
    let ht = ((h * OVER) / SCALE).ceil().max(4.0) as usize;
    let (wf, hf) = (wd as f64, ht as f64);
    let mut data = vec![0u8; wd * ht * 4];
    let mut seed: u32 = 0xda66e4;
    let mut rnd = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(seed) / 4_294_967_296.0
    };
    let fogs = [
        (wf * (0.3 + 0.05 * (t / 41.0).sin()), hf * (0.72 + 0.03 * (t / 53.0).cos()), hf * 0.55, 1.4),
        (wf * (0.78 + 0.06 * (t / 47.0).cos()), hf * (0.35 + 0.04 * (t / 59.0).sin()), hf * 0.45, 0.9),
    ];
    for y in 0..ht {
        for x in 0..wd {
            let mut v = y as f64 / hf;
            for &(fx, fy, r, k) in &fogs {
                let (dx, dy) = (x as f64 - fx, y as f64 - fy);
                if dx >= r || dx <= -r || dy >= r || dy <= -r {
                    continue;
                }
                let d = dx.hypot(dy) / r;
                if d < 1.0 {
                    v += (1.0 - d) * (1.0 - d) * 0.22 * k;
                }
            }
            let tt = v.clamp(0.0, 1.0) * (RAMP.len() - 1) as f64;
            let i0 = tt.floor() as usize;
            let th = (f64::from(BAYER[y & 3][x & 3]) + 0.5) / 16.0;
            let c = RAMP[(i0 + usize::from(tt - i0 as f64 > th)).min(RAMP.len() - 1)];
            let o = (y * wd + x) * 4;
            data[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    let n = ((wf * hf) / 1440.0).round() as usize;
    for _ in 0..n {
        let x = (rnd() * wf) as usize;
        let y = (rnd() * hf * 0.55) as usize;
        let bright = rnd() < 0.25;
        let phase = rnd() * std::f64::consts::TAU;
        let mut b: u8 = if bright { 200 } else { 120 };
        if bright {
            b = [140, 170, 200, 230][(2.0 + 1.99 * (t / 1.7 + phase).sin()).floor() as usize];
        }
        let o = (y * wd + x) * 4;
        data[o..o + 3].copy_from_slice(&[b, b, b - 10]);
    }
    (wd as u32, ht as u32, data)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_still_sky_is_the_menus() {
        let (w, h, rgba) = super::draw(1280.0, 720.0, 0.0);
        assert_eq!((w, h), (480, 270));
        assert_eq!(&rgba[0..4], &[0x07, 0x08, 0x0d, 255], "the top left is the ramp's darkest");
        let stars = rgba.chunks(4).filter(|p| p[0] >= 120 && p[0] == p[1]).count();
        assert!((80..=90).contains(&stars), "about W*H/1440 stars: {stars}");
    }
}
