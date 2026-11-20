//! src/world/fissureArt.js: a brass fissure's pictures under their own pseudo-archive, painted with the Hour's paint box (the
//! scorched earth, the crack, the slabs) and the Sky-Ketch's painters (the wreckage's brass, cogs, copper and stone).

use crate::ketch::art::{ketch_brass_art, ketch_copper_art, ketch_gear_art, ketch_stone_art};
use crate::makers::js::sin;
use crate::makers::paint::Picture;
use crate::sd::pixel_kit::{image, noise, palette_of, put, quantize, ramp, Img, Rgb};

/// The fissure's pseudo-archive.
pub const FISSURE_ARCHIVE: u32 = 38361;
/// FISSURE_REC.
pub mod rec {
    pub const EARTH: u32 = 0;
    pub const CRACK: u32 = 1;
    pub const SLAB: u32 = 2;
    pub const BRASS: u32 = 3;
    pub const GEAR: u32 = 4;
    pub const COPPER: u32 = 5;
    pub const STONE: u32 = 6;
}
/// Every picture is this square.
pub const FISSURE_ART_SIZE: usize = 64;

// FISSURE_RAMPS, darkest first.
const SCORCH: [Rgb; 5] = [[24, 20, 18], [38, 32, 27], [54, 46, 38], [72, 62, 50], [90, 79, 64]];
const ASH: [Rgb; 2] = [[96, 92, 88], [118, 114, 108]];
const FLECK: [Rgb; 2] = [[150, 112, 52], [206, 160, 74]];
const DEEP: [Rgb; 3] = [[4, 6, 12], [10, 14, 24], [20, 26, 40]];
const LIP: [Rgb; 4] = [[46, 42, 40], [66, 60, 56], [88, 80, 74], [108, 100, 92]];
const AETHER: [Rgb; 4] = [[18, 60, 120], [40, 120, 210], [110, 200, 255], [210, 246, 255]];
const SOIL: [Rgb; 4] = [[52, 40, 26], [70, 54, 34], [88, 70, 44], [74, 78, 40]];
const ROCK: [Rgb; 4] = [[58, 54, 50], [78, 72, 66], [98, 92, 84], [120, 112, 102]];
const BLACK: Rgb = [0, 0, 0];

/// A record's picture and its own light.
pub struct FissureArt {
    pub albedo: Picture,
    pub emission: Picture,
}

fn picture(img: Img) -> Picture {
    Picture { width: img.width as u32, height: img.height as u32, rgba: img.colors }
}

/// painted: texel by texel, then each image held to its palettes (the emission's with black first).
fn painted(paint: impl Fn(f64, f64) -> (Rgb, Rgb), albedo_ramps: &[&[Rgb]], emission_ramps: &[&[Rgb]]) -> FissureArt {
    let n = FISSURE_ART_SIZE;
    let (mut albedo, mut emission) = (image(n, n), image(n, n));
    for y in 0..n {
        for x in 0..n {
            let (a, e) = paint(x as f64, y as f64);
            put(&mut albedo, x as f64, y as f64, a);
            put(&mut emission, x as f64, y as f64, e);
        }
    }
    quantize(&mut albedo, &palette_of(albedo_ramps));
    let black: &[Rgb] = &[BLACK];
    let em: Vec<&[Rgb]> = std::iter::once(black).chain(emission_ramps.iter().copied()).collect();
    quantize(&mut emission, &palette_of(&em));
    FissureArt { albedo: picture(albedo), emission: picture(emission) }
}

/// The scorched earth: soot, settled ash, brass flecks, hairline cracks lit blue.
fn earth_art() -> FissureArt {
    let (n, fine, cr, fl) = (noise(0x5e01, 8), noise(0x5e02, 24), noise(0x5e03, 5), noise(0x5e04, 32));
    painted(
        |x, y| {
            let v = 0.6 * n(x, y) + 0.4 * fine(x, y);
            let c = (cr(x, y) - 0.5).abs();
            if c < 0.012 {
                return (ramp(&SCORCH, 0.05, x, y), ramp(&AETHER, 0.3 - c / 0.06, x, y));
            }
            if fl(x, y) > 0.91 {
                return (ramp(&FLECK, (fl(x, y) - 0.91) / 0.09, x, y), BLACK);
            }
            if v > 0.74 {
                return (ramp(&ASH, (v - 0.74) / 0.26, x, y), BLACK);
            }
            (ramp(&SCORCH, v / 0.74, x, y), BLACK)
        },
        &[&SCORCH, &ASH, &FLECK],
        &[&AETHER],
    )
}

/// The crack, its length along u: black depths with the aetherium's seam lit, the blue dying out at the lip.
fn crack_art() -> FissureArt {
    let nn = FISSURE_ART_SIZE as f64;
    let (warp, grain, speck) = (noise(0x5f01, 6), noise(0x5f02, 20), noise(0x5f03, 28));
    painted(
        |x, y| {
            let v = ((y + 0.5) / nn - 0.5 + (warp(x, y) - 0.5) * 0.12).abs();
            let g = grain(x, y);
            if v < 0.08 {
                return (ramp(&DEEP, 0.2 * g, x, y), ramp(&AETHER, 0.85 + 0.15 * g, x, y));
            }
            if v < 0.24 {
                let t = (v - 0.08) / 0.16;
                return (ramp(&DEEP, 0.3 + 0.7 * t, x, y), ramp(&AETHER, 0.7 * (1.0 - t) + 0.1 * g, x, y));
            }
            let e = if speck(x, y) > 0.9 { ramp(&AETHER, 0.2, x, y) } else { BLACK };
            (ramp(&LIP, 0.35 + 0.65 * g, x, y), e)
        },
        &[&DEEP, &LIP],
        &[&AETHER],
    )
}

/// The slabs: soil on top (v under a half), the rock's strata on their broken faces.
fn slab_art() -> FissureArt {
    let nn = FISSURE_ART_SIZE as f64;
    let (n, fine, strata) = (noise(0x6001, 10), noise(0x6002, 24), noise(0x6003, 3));
    painted(
        |x, y| {
            if y < nn / 2.0 {
                return (ramp(&SOIL, 0.55 * n(x, y) + 0.45 * fine(x, y), x, y), BLACK);
            }
            let band = (sin((y + strata(x, y) * 10.0) * 0.9) + 1.0) / 2.0;
            (ramp(&ROCK, 0.6 * band + 0.4 * fine(x, y), x, y), BLACK)
        },
        &[&SOIL, &ROCK],
        &[],
    )
}

/// fissureArt: each record's pictures, in record order.
pub fn fissure_art() -> Vec<(u32, FissureArt)> {
    let k = |a: crate::ketch::art::KetchArt| FissureArt { albedo: a.albedo, emission: a.emission };
    vec![
        (rec::EARTH, earth_art()),
        (rec::CRACK, crack_art()),
        (rec::SLAB, slab_art()),
        (rec::BRASS, k(ketch_brass_art(0x6101))),
        (rec::GEAR, k(ketch_gear_art())),
        (rec::COPPER, k(ketch_copper_art(0x6102))),
        (rec::STONE, k(ketch_stone_art(0x6103))),
    ]
}
