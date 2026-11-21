//! The carvings' pictures: `src/world/ships/figureheadArt.js`. Beaten gilt, carved wood under each ship paint, the
//! bracket's oak, an eye's pitch and a tooth's ivory, made with the yards' painting tools under FIGUREHEAD_ARCHIVE.
//! The paints are the rules' (src/systems/naval/shipLivery.js SHIP_PAINTS) and come in as data: `paints[i - 1]` is
//! paint i's colour, and PAINT_MAX is `paints.len()`.

use crate::makers::js::round;
use crate::makers::paint::{rng, Picture};
use crate::merchant::art::{image, mix, noise_field, put, Rgb};

/// FIGUREHEAD_ARCHIVE.
pub const ARCHIVE: u32 = 38194;
/// CARVING_ART_SIZE.
pub const SIZE: u32 = 32;
/// CARVING_REC.gilt; the paints are 1..=PAINT_MAX, then oak, pitch and ivory follow.
pub const GILT: u32 = 0;
pub fn oak(paint_max: u32) -> u32 {
    paint_max + 1
}
pub fn pitch(paint_max: u32) -> u32 {
    paint_max + 2
}
pub fn ivory(paint_max: u32) -> u32 {
    paint_max + 3
}

/// ROLE: what a carving's faces wear.
pub mod role {
    pub const BODY: u32 = 0;
    pub const TRIM: u32 = 1;
    pub const BASE: u32 = 2;
    pub const EYE: u32 = 3;
    pub const BONE: u32 = 4;
}

/// roleRecords: the record each role wears under `paint` (0, a fraction or out of range: as built), by role.
pub fn role_records(paint: f64, paint_max: u32) -> [u32; 5] {
    let whole = paint.is_finite() && paint.fract() == 0.0;
    let p = if whole && paint > 0.0 && paint <= paint_max as f64 { paint as u32 } else { 0 };
    [if p > 0 { p } else { GILT }, GILT, oak(paint_max), pitch(paint_max), ivory(paint_max)]
}

pub const GILT_RGB: Rgb = [206.0, 160.0, 58.0];
pub const OAK_RGB: Rgb = [112.0, 76.0, 44.0];
pub const PITCH_RGB: Rgb = [26.0, 20.0, 16.0];
pub const IVORY_RGB: Rgb = [226.0, 214.0, 184.0];

/// recordRgb: each record's middle colour (a paint's own, gilt for one unknown).
pub fn record_rgb(rec: u32, paints: &[Rgb]) -> Rgb {
    let pm = paints.len() as u32;
    match rec {
        GILT => GILT_RGB,
        r if r == oak(pm) => OAK_RGB,
        r if r == pitch(pm) => PITCH_RGB,
        r if r == ivory(pm) => IVORY_RGB,
        r => paints.get((r as usize).wrapping_sub(1)).copied().unwrap_or(GILT_RGB),
    }
}

fn each(mut f: impl FnMut(i64, i64)) {
    for y in 0..SIZE as i64 {
        for x in 0..SIZE as i64 {
            f(x, y);
        }
    }
}
const S: f64 = SIZE as f64;

/// Beaten gilt: warm, a hammered light across it.
fn gilt_art() -> Picture {
    let mut img = image(SIZE, SIZE);
    let n = noise_field(0x9117, 5, S, S, 5);
    each(|x, y| {
        put(&mut img, x, y, mix([150.0, 106.0, 30.0], [252.0, 214.0, 118.0], 0.25 + 0.7 * n(x as f64, y as f64)))
    });
    img
}
/// Carved wood under a paint: the paint at the grain's light, a worn fleck of wood here and there.
fn painted_art(rgb: Rgb, seed: u32) -> Picture {
    let mut img = image(SIZE, SIZE);
    let g = noise_field(seed, 3, S, S, 12);
    let mut r = rng(seed + 1);
    let dark = rgb.map(|v| v * 0.72);
    let light = rgb.map(|v| (v * 1.12 + 6.0).min(255.0));
    each(|x, y| {
        let c = if r() < 0.012 { mix(OAK_RGB, rgb, 0.4) } else { mix(dark, light, 0.2 + 0.75 * g(x as f64, y as f64)) };
        put(&mut img, x, y, c);
    });
    img
}
/// The bracket's oak: grain along u, a darker check now and then.
fn oak_art() -> Picture {
    let seed = 0x0a6;
    let mut img = image(SIZE, SIZE);
    let g = noise_field(seed, 2, S, S, 14);
    let mut r = rng(seed + 1);
    each(|x, y| {
        let c = if r() < 0.006 {
            [40.0, 26.0, 14.0]
        } else {
            mix([80.0, 52.0, 28.0], [146.0, 104.0, 62.0], 0.2 + 0.7 * g(x as f64, y as f64))
        };
        put(&mut img, x, y, c);
    });
    img
}
/// A flat material with a little noise in it.
fn flat_art(rgb: Rgb, seed: u32, spread: f64) -> Picture {
    let mut img = image(SIZE, SIZE);
    let n = noise_field(seed, 4, S, S, 4);
    each(|x, y| {
        let t = n(x as f64, y as f64);
        put(&mut img, x, y, rgb.map(|v| round(v + (t - 0.5) * spread).clamp(0.0, 255.0)));
    });
    img
}

/// carvingArt: every picture of the archive by record, `paints` the ship paints 1..=PAINT_MAX.
pub fn carving_art(paints: &[Rgb]) -> Vec<(u32, Picture)> {
    let pm = paints.len() as u32;
    let mut out = vec![(GILT, gilt_art())];
    for (i, &rgb) in paints.iter().enumerate() {
        let i = i as u32 + 1;
        out.push((i, painted_art(rgb, 0xf1600 + i * 97)));
    }
    out.push((oak(pm), oak_art()));
    out.push((pitch(pm), flat_art(PITCH_RGB, 0x717c, 14.0)));
    out.push((ivory(pm), flat_art(IVORY_RGB, 0x1704, 22.0)));
    out
}
