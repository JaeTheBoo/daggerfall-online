//! The engine-side rig's pure parts (src/characters/engineRig.js): the classic-palette skin and boot ramps the
//! neutral body is coloured with, and the rig's vertex walk over a face list (each face fanned into triangles, each
//! vertex tagged with its face's limb group), with the scale that stands it at the classic height.
//!
//! shortcut: the rig's per-frame drive (animate.js animateTarget and neutralBody.js) is not ported; port it with the
//! neutral body when dfo-app draws the procedural character.

/// The classic height the rig is scaled to, feet on the origin.
pub const CLASSIC_HEIGHT: f64 = 1.8;

/// A bitmap of palette indices.
pub struct IndexedBitmap<'a> {
    pub width: usize,
    pub data: &'a [u8],
}

/// deriveClassicRamps: the body picture's skin (rows 40..60 within 14 of the middle) and boots (rows 132..144), each
/// its distinct indices' colours sorted dark to light by luminance.
pub fn derive_classic_ramps(palette: impl Fn(u8) -> [u8; 3], bmp: &IndexedBitmap) -> [Vec<[u8; 3]>; 2] {
    let w = bmp.width;
    let lum = |i: u8| {
        let c = palette(i);
        0.299 * c[0] as f64 + 0.587 * c[1] as f64 + 0.114 * c[2] as f64
    };
    let ramp_of = |r0: usize, r1: usize, keep: &dyn Fn(usize) -> bool| {
        let mut seen: Vec<(u8, f64)> = Vec::new();
        for y in r0..=r1 {
            for x in 0..w {
                let Some(&i) = bmp.data.get(y * w + x) else { continue };
                if i != 0 && keep(x) && !seen.iter().any(|e| e.0 == i) {
                    seen.push((i, lum(i)));
                }
            }
        }
        seen.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        seen.into_iter().map(|(i, _)| palette(i)).collect::<Vec<_>>()
    };
    let mid = (w as f64 - 1.0) / 2.0;
    [ramp_of(40, 60, &|x| (x as f64 - mid).abs() < 14.0), ramp_of(132, 144, &|_| true)]
}

/// The rig's limb groups, by the index the vertex walk writes.
pub const GROUPS: [&str; 6] = ["body", "head", "armL", "armR", "legL", "legR"];

/// The rig's rest vertices: positions (f32, as the JS's Float32Array) and groups, one per fanned triangle corner.
#[derive(Clone, Debug, PartialEq)]
pub struct RigBase {
    pub base: Vec<f32>,
    pub vgrp: Vec<u8>,
    /// Classic height over the rest's height.
    pub scale: f64,
    /// The rest's lowest y.
    pub foot_y: f64,
}

/// createCharacterRig's vertex walk: each face (`p` its corners, three floats each; `g` its group) fanned from its
/// first corner; a group the rig does not know reads as the body.
pub fn rig_base(faces: &[(&[f64], &str)]) -> RigBase {
    let mut base = Vec::new();
    let mut vgrp = Vec::new();
    for (p, g) in faces {
        let gi = GROUPS.iter().position(|n| n == g).unwrap_or(0) as u8;
        let np = p.len() / 3;
        for i in 1..np.saturating_sub(1) {
            for k in [0, i, i + 1] {
                base.extend([p[k * 3] as f32, p[k * 3 + 1] as f32, p[k * 3 + 2] as f32]);
                vgrp.push(gi);
            }
        }
    }
    let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
    for v in base.chunks(3) {
        let y = v[1] as f64;
        if y < min_y {
            min_y = y;
        }
        if y > max_y {
            max_y = y;
        }
    }
    RigBase { scale: CLASSIC_HEIGHT / (max_y - min_y), foot_y: min_y, base, vgrp }
}
