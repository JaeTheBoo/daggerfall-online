//! src/world/superDungeon/sdHangArt.js: the two pictures what hangs under the islands wears: the Works' dark brass (record 80, its tip band
//! alight) and the chains' links (record 81).

use super::look::SD_RAMP;
use super::pixel_kit::{bevel, image, noise_field, palette_of, put, quantize, ramp, rivet, rng, scale, step, Rgb};
use super::realm_art::Art;

/// The Works' tooth tips' light, of their colour.
pub const SD_WORKS_TIP_GLOW: f64 = 0.42;
/// The rows of the Works' picture its tip band takes.
pub const SD_WORKS_TIP_ROWS: i64 = 7;

/// worksArt: the Works' dark brass, 64 texels.
pub fn works_art(seed: u32) -> Art {
    let (br, vg, vo) = (&SD_RAMP.brass[..], &SD_RAMP.verdigris[..], &SD_RAMP.void[..]);
    let blackened: [Rgb; 4] = [vo[1], vo[2], br[0], br[1]];
    const S: i64 = 64;
    let (mut albedo, mut emission) = (image(64, 64), image(64, 64));
    let mut r = rng(seed);
    let broad = noise_field(seed, 4, 64.0, 64.0, None);
    let grain = noise_field(seed.wrapping_add(1), 8, 64.0, 64.0, None);
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f64, y as f64);
            if y < SD_WORKS_TIP_ROWS {
                let c = step(br, if y < 2 { 5.0 } else { 4.0 });
                put(&mut albedo, xf, yf, c);
                put(&mut emission, xf, yf, scale(c, SD_WORKS_TIP_GLOW));
                continue;
            }
            let t = 0.1 + 0.32 * broad(xf, yf) + 0.16 * (grain(xf, yf) - 0.5);
            put(&mut albedo, xf, yf, ramp(&blackened, t, xf, yf));
            put(&mut emission, xf, yf, [0, 0, 0]);
        }
    }
    let mut py = SD_WORKS_TIP_ROWS + 1;
    while py + 16 <= S + 8 {
        let mut px = 0;
        while px < S {
            let h = 16.min(S - py);
            if h >= 4 {
                bevel(&mut albedo, px, py, 16, h, step(br, 1.0), step(vo, 0.0));
                if h >= 8 {
                    rivet(&mut albedo, (px + 4) as f64, (py + 4) as f64, step(br, 1.0), step(vo, 0.0), step(br, 2.0));
                }
                if r() < 0.5 {
                    for k in 0..4 {
                        put(&mut albedo, (px + 15) as f64, (py + h - 1 - k) as f64, step(vg, 0.0));
                    }
                }
            }
            px += 16;
        }
        py += 16;
    }
    quantize(&mut albedo, &palette_of(&[br, vg, vo]));
    Art { albedo, emission }
}

/// chainArt: the chains' links, 32 texels in four bands of eight rows.
pub fn chain_art(seed: u32) -> Art {
    let (br, vg) = (&SD_RAMP.brass[..], &SD_RAMP.verdigris[..]);
    let (mut albedo, mut emission) = (image(32, 32), image(32, 32));
    let tone = noise_field(seed, 4, 32.0, 32.0, None);
    for y in 0..32 {
        for x in 0..32 {
            let (xf, yf) = (x as f64, y as f64);
            let t = tone(xf, yf);
            let c = match y / 8 {
                0 => ramp(br, 0.12 + 0.2 * t, xf, yf),
                2 => ramp(br, 0.3 + 0.25 * t, xf, yf),
                3 if t > 0.6 => step(vg, 1.0),
                3 => ramp(br, 0.05 + 0.15 * t, xf, yf),
                _ => ramp(br, 0.1 + 0.2 * t, xf, yf),
            };
            put(&mut albedo, xf, yf, c);
            put(&mut emission, xf, yf, [0, 0, 0]);
        }
    }
    for x in 0..32 {
        let xf = x as f64;
        put(&mut albedo, xf, 0.0, step(br, 3.0));
        put(&mut albedo, xf, 16.0, step(br, 4.0));
        put(&mut albedo, xf, 7.0, step(br, 0.0));
    }
    quantize(&mut albedo, &palette_of(&[br, vg]));
    Art { albedo, emission }
}

/// hangArt: the hang's pictures by record (80 the Works, 81 the chains).
pub fn hang_art() -> Vec<(u32, Art)> {
    vec![(80, works_art(0x5d1180)), (81, chain_art(0x5d1181))]
}
