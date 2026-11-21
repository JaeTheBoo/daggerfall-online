//! The Weir Key's picture, painted in code: `src/world/eliteGates/egKeyArt.js` egKeyTexel and egKeyArt. A gold key
//! with a Battlemage-blue stone in its bow, lit from the top-left through the ordered dither, a one-texel outline round
//! it, the rest clear. It stands in for record 0 of the arch block's key archive (no TEXTURE file holds it).

use crate::ketch::pixel::{image, put_texel, ramp, Rgb};
use crate::makers::js::hypot;
use crate::makers::paint::Picture;

/// WEIR_KEY_ART: the archive (src/world/eliteGates/pseudoArchives.js EG_ARCH_BLOCK.key) and record it is kept under.
pub const ARCHIVE: u32 = 38282;
pub const RECORD: u32 = 0;
/// EG_KEY_ART_SIZE.
pub const W: u32 = 32;
pub const H: u32 = 22;
/// EG_KEY_OUTLINE: the gold's own shadow, darker.
pub const OUTLINE: Rgb = [40.0, 26.0, 10.0];
/// src/world/eliteGates/egBandArt.js EG_BAND_RAMPS[0]: the Galleries' gold leaf and Battlemage blue.
const GOLD: [Rgb; 5] =
    [[140.0, 98.0, 40.0], [172.0, 124.0, 52.0], [196.0, 146.0, 64.0], [228.0, 184.0, 100.0], [246.0, 206.0, 120.0]];
const BLUE: [Rgb; 5] =
    [[36.0, 52.0, 96.0], [48.0, 68.0, 124.0], [62.0, 86.0, 150.0], [76.0, 104.0, 174.0], [92.0, 124.0, 196.0]];
/// The stone's light at its heart.
const STONE_GLINT: Rgb = [168.0, 196.0, 240.0];

/// The bow (centre, outer and inner radius), the shaft, the collar and the bit, in texels.
const BOW: (f64, f64, f64, f64) = (7.5, 10.5, 7.0, 3.6);
type Rect = (i64, i64, i64, i64);
const SHAFT: Rect = (14, 30, 9, 12);
const COLLAR: Rect = (14, 16, 7, 14);
const BIT: [Rect; 2] = [(22, 25, 12, 16), (26, 30, 12, 19)];

/// What a texel of the key is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyTexel {
    Stone,
    Gold,
}

/// egKeyTexel: what texel (x, y) is, or None (clear).
pub fn key_texel(x: i64, y: i64) -> Option<KeyTexel> {
    let d = hypot(&[x as f64 + 0.5 - BOW.0, y as f64 + 0.5 - BOW.1]);
    if d <= BOW.3 {
        return Some(KeyTexel::Stone);
    }
    if d <= BOW.2 {
        return Some(KeyTexel::Gold);
    }
    let in_box = |b: &Rect| x >= b.0 && x < b.1 && y >= b.2 && y < b.3;
    (in_box(&SHAFT) || in_box(&COLLAR) || BIT.iter().any(in_box)).then_some(KeyTexel::Gold)
}

/// src/world/superDungeon/sdPixelKit.js quantize: every texel to its nearest colour of `palette` (squared distance; the first of a tie).
fn quantize(img: &mut Picture, palette: &[Rgb]) {
    for px in img.rgba.chunks_exact_mut(4) {
        let mut best = palette[0];
        let mut d = f64::INFINITY;
        for p in palette {
            let e = (p[0] - px[0] as f64).powi(2) + (p[1] - px[1] as f64).powi(2) + (p[2] - px[2] as f64).powi(2);
            if e < d {
                d = e;
                best = *p;
            }
        }
        for k in 0..3 {
            px[k] = best[k] as u8;
        }
    }
}

/// egKeyArt: the key's picture (RGBA, rows top-down), the same pixels every call.
pub fn key_art() -> Picture {
    let mut img = image(W, H);
    let (w, h) = (W as i64, H as i64);
    for y in 0..h {
        for x in 0..w {
            match key_texel(x, y) {
                Some(KeyTexel::Stone) => {
                    let d = hypot(&[x as f64 + 0.5 - (BOW.0 - 0.8), y as f64 + 0.5 - (BOW.1 - 0.8)]) / BOW.3;
                    let c = if d < 0.35 { STONE_GLINT } else { ramp(&BLUE, 1.0 - d, x, y) };
                    put_texel(&mut img, x as f64, y as f64, c, 255);
                }
                Some(KeyTexel::Gold) => {
                    let up = key_texel(x, y - 1).is_none();
                    let down = key_texel(x, y + 1).is_none();
                    let left = key_texel(x - 1, y).is_none();
                    let t = if up || left {
                        0.95
                    } else if down {
                        0.15
                    } else {
                        0.62 - (x as f64 / w as f64) * 0.25
                    };
                    put_texel(&mut img, x as f64, y as f64, ramp(&GOLD, t, x, y), 255);
                }
                None => {}
            }
        }
    }
    let near = |x: i64, y: i64| {
        key_texel(x - 1, y).is_some()
            || key_texel(x + 1, y).is_some()
            || key_texel(x, y - 1).is_some()
            || key_texel(x, y + 1).is_some()
    };
    let outline: Vec<(i64, i64)> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| key_texel(x, y).is_none() && near(x, y))
        .collect();
    for &(x, y) in &outline {
        put_texel(&mut img, x as f64, y as f64, OUTLINE, 255);
    }
    let palette: Vec<Rgb> = GOLD.iter().chain(&BLUE).chain([&STONE_GLINT, &OUTLINE]).copied().collect();
    quantize(&mut img, &palette);
    for y in 0..h {
        for x in 0..w {
            if key_texel(x, y).is_none() && !outline.contains(&(x, y)) {
                let i = ((y * w + x) * 4) as usize;
                img.rgba[i..i + 3].fill(0);
            }
        }
    }
    img
}
