//! A ground set's water written into its layers' alpha (`src/world/puddleMask.js` markPuddleWater, markShoreWater,
//! carryPuddleMask): 255 where a puddle or shore record's art paints water, 0 where it paints ground, cleaned into
//! shapes. The water pass's per-record masks are [`crate::water::puddle_masks`]; these are the layers the ground
//! set uploads (src/render/labGrass.js reads the grass's puddles off them, the bed's silt the shores).
//!
//! **Departure:** the JS marks a record a breath (a generator the build's breather walks between frames); this marks
//! the set whole, in the same order and the same arithmetic, so the bytes are the JS's.

use crate::dress::Layer;
use crate::water::{clean_mask, water_mask_table, MIN_PATCH_TEXELS, PUDDLE_RECORDS, WATER_COLOUR_TOLERANCE};
use std::collections::{HashMap, HashSet};

/// The records a ground archive paints (DFU's 56).
const GROUND_RECORDS: u8 = 56;
/// How much rarer on the dry tiles than on the wet ones a colour must be to be the water's.
pub const SHORE_DRY_RATIO: f64 = 0.05;

fn any_turn(table: &[u8; 256], r: u8) -> bool {
    (0..4).any(|t| table[((r as usize) << 2) | t] != 0)
}

/// SHORE_RECORDS: the records the water pass draws part water and part ground (not the puddles).
pub fn shore_records() -> Vec<u8> {
    let t = water_mask_table(true);
    (1..GROUND_RECORDS).filter(|&r| any_turn(&t, r) && !PUDDLE_RECORDS.contains(&r)).collect()
}

/// DRY_RECORDS: the records with no water at any turn.
pub fn dry_records() -> Vec<u8> {
    let t = water_mask_table(true);
    (1..GROUND_RECORDS).filter(|&r| !any_turn(&t, r)).collect()
}

fn rgb_key(b: &[u8]) -> u32 {
    (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32
}

/// waterColours: every RGB record 0 paints, once each, in first-seen order.
pub fn water_colours(layer0: &Layer) -> Vec<[i32; 3]> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for c in layer0.colors.chunks_exact(4).take(layer0.width * layer0.height) {
        if seen.insert(rgb_key(c)) {
            out.push([c[0] as i32, c[1] as i32, c[2] as i32]);
        }
    }
    out
}

/// markPuddleWater: the set with each puddle record's water in its alpha, then each shore's (markShoreWater). Other
/// layers come back as they were. A set with no record 0 comes back untouched.
pub fn mark_puddle_water(layers: &[Layer], tolerance: i32) -> Vec<Layer> {
    let Some(l0) = layers.first() else { return layers.to_vec() };
    let water = water_colours(l0);
    let t2 = tolerance * tolerance;
    let mut verdict: HashMap<u32, bool> = HashMap::new();
    let mut out = layers.to_vec();
    for rec in PUDDLE_RECORDS {
        let Some(layer) = layers.get(rec as usize) else { continue };
        let n = layer.width * layer.height;
        let mut b = layer.colors[..n * 4].to_vec();
        let mut wet: Vec<u8> = b
            .chunks_exact(4)
            .map(|c| {
                *verdict.entry(rgb_key(c)).or_insert_with(|| {
                    let (r, g, bb) = (c[0] as i32, c[1] as i32, c[2] as i32);
                    water.iter().any(|w| (r - w[0]).pow(2) + (g - w[1]).pow(2) + (bb - w[2]).pow(2) <= t2)
                }) as u8
            })
            .collect();
        clean_mask(&mut wet, layer.width, layer.height, MIN_PATCH_TEXELS);
        for (i, w) in wet.iter().enumerate() {
            b[i * 4 + 3] = if *w != 0 { 255 } else { 0 };
        }
        out[rec as usize] = Layer { width: layer.width, height: layer.height, colors: b };
    }
    mark_shore_water(&out)
}

/// markPuddleWater at WATER_COLOUR_TOLERANCE, the build's own call.
pub fn mark_puddle_water_default(layers: &[Layer]) -> Vec<Layer> {
    mark_puddle_water(layers, WATER_COLOUR_TOLERANCE)
}

fn count(layers: &[Layer], records: &[u8]) -> (HashMap<u32, f64>, f64) {
    let mut c: HashMap<u32, f64> = HashMap::new();
    let mut total = 0usize;
    for &r in records {
        let Some(l) = layers.get(r as usize) else { continue };
        let n = l.width * l.height;
        total += n;
        for px in l.colors[..n * 4].chunks_exact(4) {
            *c.entry(rgb_key(px)).or_insert(0.0) += 1.0;
        }
    }
    (c, total.max(1) as f64)
}

/// shoreWaterColours: the colours the wet tiles (record 0 and the shores) paint and the dry tiles paint twenty times
/// more rarely, as a share of their texels.
pub fn shore_water_colours(layers: &[Layer]) -> HashSet<u32> {
    let mut wet_records = vec![0u8];
    wet_records.extend(shore_records());
    let (wet, wet_total) = count(layers, &wet_records);
    let (dry, dry_total) = count(layers, &dry_records());
    wet.iter()
        .filter(|(k, n)| dry.get(k).copied().unwrap_or(0.0) / dry_total < SHORE_DRY_RATIO * **n / wet_total)
        .map(|(k, _)| *k)
        .collect()
}

/// markShoreWater: each shore record's own water in its alpha, cleaned (a speck scales with the tile's size).
pub fn mark_shore_water(layers: &[Layer]) -> Vec<Layer> {
    if layers.is_empty() {
        return Vec::new();
    }
    let water = shore_water_colours(layers);
    let mut out = layers.to_vec();
    for rec in shore_records() {
        let Some(layer) = layers.get(rec as usize) else { continue };
        let n = layer.width * layer.height;
        let mut b = layer.colors[..n * 4].to_vec();
        let mut wet: Vec<u8> = b.chunks_exact(4).map(|c| water.contains(&rgb_key(c)) as u8).collect();
        let min_area = (MIN_PATCH_TEXELS as f64 * (n as f64 / 4096.0).max(1.0)) as usize;
        clean_mask(&mut wet, layer.width, layer.height, min_area);
        for (i, w) in wet.iter().enumerate() {
            b[i * 4 + 3] = 255 * w;
        }
        out[rec as usize] = Layer { width: layer.width, height: layer.height, colors: b };
    }
    out
}

/// palettedSet: does the set's water tile paint in at most 256 colours?
pub fn paletted_set(layers: &[Layer]) -> bool {
    let Some(l0) = layers.first() else { return false };
    let mut seen = HashSet::new();
    for c in l0.colors.chunks_exact(4).take(l0.width * l0.height) {
        seen.insert(rgb_key(c));
        if seen.len() > 256 {
            return false;
        }
    }
    true
}

/// carryPuddleMask: a mod's set takes each puddle and shore record's alpha from the classic set's marks, stretched
/// nearest to its size; a paletted mod set has its shores marked again by its own colours.
pub fn carry_puddle_mask(mod_layers: &[Layer], classic_marked: &[Layer]) -> Vec<Layer> {
    let mut out = mod_layers.to_vec();
    for rec in PUDDLE_RECORDS.iter().copied().chain(shore_records()) {
        let (Some(m), Some(c)) = (mod_layers.get(rec as usize), classic_marked.get(rec as usize)) else { continue };
        let mut b = m.colors[..m.width * m.height * 4].to_vec();
        for y in 0..m.height {
            let sy = (c.height - 1).min(y * c.height / m.height);
            for x in 0..m.width {
                let sx = (c.width - 1).min(x * c.width / m.width);
                b[(y * m.width + x) * 4 + 3] = c.colors[(sy * c.width + sx) * 4 + 3];
            }
        }
        out[rec as usize] = Layer { width: m.width, height: m.height, colors: b };
    }
    if paletted_set(mod_layers) {
        mark_shore_water(&out)
    } else {
        out
    }
}

/// turnFraction: a fraction across the tile, in the tilemap's frame, to the fraction across the record's own art.
pub fn turn_fraction(turn: u8, fx: f64, fz: f64) -> [f64; 2] {
    match turn & 3 {
        1 => [fz, 1.0 - fx],
        2 => [1.0 - fx, 1.0 - fz],
        3 => [1.0 - fz, fx],
        _ => [fx, fz],
    }
}

/// puddleWetAt: does the marked record's art paint water under this point of its tile?
pub fn puddle_wet_at(layer: &Layer, byte: u8, fx: f64, fz: f64) -> bool {
    let [u, v] = turn_fraction(byte & 3, fx, fz);
    let x = ((u * layer.width as f64).floor().max(0.0) as usize).min(layer.width - 1);
    let y = ((v * layer.height as f64).floor().max(0.0) as usize).min(layer.height - 1);
    layer.colors[(y * layer.width + x) * 4 + 3] >= 128
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv(layers: &[Layer]) -> u32 {
        let mut h: u32 = 0x811c9dc5;
        for l in layers {
            for &b in &l.colors {
                h = (h ^ b as u32).wrapping_mul(0x01000193);
            }
        }
        h
    }

    /// A 56-record set: record 0 a few blues, the rest blue/brown patterns by a fixed law (the Node pin's set).
    fn set(size: usize) -> Vec<Layer> {
        (0..56)
            .map(|r| {
                let mut colors = vec![0u8; size * size * 4];
                for i in 0..size * size {
                    let (x, y) = (i % size, i / size);
                    let blue = r == 0 || (x + r * 3) % size < size / 2 && (y * 7 + r) % 11 > 2;
                    let c = if blue {
                        [20 + (i % 3) as u8 * 10, 40, 160 + (r % 5) as u8]
                    } else {
                        [120 + (r % 7) as u8, 90, 40 + (x % 4) as u8]
                    };
                    colors[i * 4..i * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
                }
                Layer { width: size, height: size, colors }
            })
            .collect()
    }

    #[test]
    fn the_records_match_the_js_lists() {
        assert_eq!(shore_records(), [4, 5, 6, 7, 19, 20, 21, 22, 29, 30, 31, 32, 37, 38, 40, 41, 43, 44, 48, 49, 50]);
        assert_eq!(dry_records().len(), 27);
    }

    #[test]
    fn the_marks_are_the_js_bytes() {
        let marked = mark_puddle_water_default(&set(16));
        // pinned by running src/world/puddleMask.js markPuddleWater on the same set under node
        assert_eq!(fnv(&marked), PIN_MARKED);
        let carried = carry_puddle_mask(&set(32), &marked);
        assert_eq!(fnv(&carried), PIN_CARRIED);
    }

    const PIN_MARKED: u32 = 2035899785;
    const PIN_CARRIED: u32 = 490755887;

    #[test]
    fn a_turned_point_reads_the_turned_texel() {
        assert_eq!(turn_fraction(1, 0.25, 0.75), [0.75, 0.75]);
        assert_eq!(turn_fraction(6, 0.25, 0.75), [0.75, 0.25]);
    }
}
