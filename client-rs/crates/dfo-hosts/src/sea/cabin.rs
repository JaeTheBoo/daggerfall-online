//! A ship's cabin stained (src/scenes/cabinLook.js): every picture of the room built below her deck given a stained twin,
//! uploaded under [`CABIN_ARCHIVE`] and set in the room's remap in its place, so her walls, floor, beams and built
//! furniture are one wood with their grain kept. A window's or a glass picture is left as built. The stain is her Fleet
//! record's (`cabin`), the server's word.

use std::collections::HashMap;

use dfo_scene::df_look::{look_seed, DfLook};

/// The pseudo-archive a cabin's stained pictures go up under.
pub const CABIN_ARCHIVE: u32 = 38192;
/// How much of the stain lies over the room's pictures.
pub const CABIN_STAIN: f64 = 0.55;

/// src/systems/naval/shipLivery.js SHIP_PAINTS: each paint's colour by its index (0 is none).
pub const SHIP_PAINTS: [Option<[u8; 3]>; 15] = [
    None,
    Some([118, 34, 27]),
    Some([152, 32, 30]),
    Some([28, 26, 24]),
    Some([32, 44, 80]),
    Some([46, 66, 94]),
    Some([38, 92, 96]),
    Some([58, 92, 70]),
    Some([40, 64, 36]),
    Some([176, 128, 48]),
    Some([196, 152, 62]),
    Some([206, 200, 182]),
    Some([112, 110, 104]),
    Some([86, 40, 80]),
    Some([150, 112, 72]),
];

fn lum(c: [f64; 3]) -> f64 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}

/// JS Math.round then a clamp to a byte.
fn clamp8(v: f64) -> u8 {
    if v < 0.0 {
        0
    } else if v > 255.0 {
        255
    } else {
        (v + 0.5).floor() as u8
    }
}

/// src/systems/naval/shipLivery.js `tintPicture`: `paint` laid over an RGBA picture at `strength`, each texel the paint at its lightness
/// against the picture's mean (its grain kept), mixed over its own colour. A clear texel stays as it is.
pub fn tint_picture(rgba: &[u8], paint: [u8; 3], strength: f64) -> Vec<u8> {
    let (mut s, mut n) = (0.0, 0.0);
    for p in rgba.chunks_exact(4).filter(|p| p[3] != 0) {
        s += lum([p[0] as f64, p[1] as f64, p[2] as f64]);
        n += 1.0;
    }
    let mean = if n > 0.0 { s / n } else { 0.0 }.max(1.0);
    let base = lum([mean, mean, mean]).max(1.0);
    let mut out = rgba.to_vec();
    for p in out.chunks_exact_mut(4).filter(|p| p[3] != 0) {
        let k = lum([p[0] as f64, p[1] as f64, p[2] as f64]) / base;
        for i in 0..3 {
            let c = clamp8(paint[i] as f64 * k) as f64;
            p[i] = clamp8(p[i] as f64 * (1.0 - strength) + c * strength);
        }
    }
    out
}

/// The cabin's restyle (`cabinRestyle`): one record a picture and paint, kept for the session.
#[derive(Default)]
pub struct CabinStains {
    records: HashMap<(String, usize), u32>,
}

impl CabinStains {
    /// A picture of the room stained: `key` its "archive_record" as the climate resolved it, `rgba` its pixels, `glass`
    /// whether the renderer holds a window or glass mask for it. Answers the remap's new key and the picture to upload
    /// under it (None: a glass picture, or paint 0 / an unknown paint, which leave the room as built).
    pub fn stain(
        &mut self,
        look: &mut DfLook,
        key: &str,
        rgba: &[u8],
        width: usize,
        paint: usize,
        glass: bool,
    ) -> Option<(String, Vec<u8>)> {
        let rgb = SHIP_PAINTS.get(paint).copied().flatten()?;
        if glass {
            return None;
        }
        let mut parts = key.split('_').map(|v| v.parse::<i32>().unwrap_or(0));
        let (archive, record) = (parts.next().unwrap_or(0), parts.next().unwrap_or(0));
        let next = self.records.len() as u32;
        let rec = *self.records.entry((key.to_string(), paint)).or_insert(next);
        let pic = look.apply(&tint_picture(rgba, rgb, CABIN_STAIN), width, look_seed(archive, record));
        Some((format!("{CABIN_ARCHIVE}_{rec}"), pic))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tint_matches_the_js() {
        // tintPicture({ data: [100,80,60,255, 200,150,100,255, 0,0,0,0] }, [118,34,27], 0.55), from Node
        let pic = [100, 80, 60, 255, 200, 150, 100, 255, 0, 0, 0, 0];
        assert_eq!(tint_picture(&pic, [118, 34, 27], CABIN_STAIN), vec![90, 49, 37, 255, 175, 92, 64, 255, 0, 0, 0, 0]);
    }

    #[test]
    fn records_are_kept_by_picture_and_paint() {
        let mut look = DfLook::new([0; 768]);
        let mut c = CabinStains::default();
        let px = [10, 20, 30, 255];
        assert_eq!(c.stain(&mut look, "38_1", &px, 1, 0, false), None);
        assert_eq!(c.stain(&mut look, "38_1", &px, 1, 1, true), None);
        assert_eq!(c.stain(&mut look, "38_1", &px, 1, 1, false).unwrap().0, "38192_0");
        assert_eq!(c.stain(&mut look, "38_2", &px, 1, 1, false).unwrap().0, "38192_1");
        assert_eq!(c.stain(&mut look, "38_1", &px, 1, 1, false).unwrap().0, "38192_0");
    }
}
