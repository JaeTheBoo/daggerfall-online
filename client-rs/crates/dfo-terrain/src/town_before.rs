//! src/world/terrain/townBlendBefore.js: a town's ground and blend as they stood before the edge band (the outline's tiles less
//! those past the sea margin over water; the land's mean eased back over 12 samples, faded out in the pixel's last
//! four). Kept for a record's move alone (src/world/landforms.js) and the yards' ground (src/world/terrain/terrainGen.js).
//!
//! shapeBefore (the outline less its crop fields) is not here: this crate's outline carries no fields, so its shape
//! is already the one before.

use crate::sampler::{MAX_TERRAIN_HEIGHT, SCALED_BEACH_ELEVATION, SCALED_OCEAN_ELEVATION};
use crate::tiles::WORLD_MAP_TILE_DIM;
use crate::town::{shape_field_distance, tile_distance, SEA_MARGIN};

const D: usize = WORLD_MAP_TILE_DIM;
const BLEND_TILES: f64 = 12.0;
const EDGE_TILES: f64 = 4.0;

fn wet(s: f32) -> bool {
    ((s as f64 * MAX_TERRAIN_HEIGHT) as f32 as f64) <= SCALED_OCEAN_ELEVATION
}

/// townGroundMaskBefore: the outline's tiles, less those past the sea margin over water; `ground` the samples before
/// any blend (`x * h_dim + y`).
pub fn town_ground_mask_before(shape: &[u8], ground: &[f32], h_dim: usize) -> Vec<u8> {
    let wet_at = |x: usize, y: usize| wet(ground[y.min(h_dim - 1) + x.min(h_dim - 1) * h_dim]);
    let mut mask = vec![0u8; D * D];
    for i in 0..D * D {
        let (x, y) = (i % D, i / D);
        if shape[i] != 0 {
            let keep = shape_field_distance(shape[i]) <= SEA_MARGIN || !(wet_at(x, y) || wet_at(x + 1, y + 1));
            mask[i] = keep as u8;
        }
    }
    mask
}

/// blendShapedBefore: `samples` (mutated) flattened to the town's ground at its land's mean and eased back, the sea
/// past its margin kept, every sample faded out in the pixel's last four. Answers the height, or None on no dry ground.
pub fn blend_shaped_before(samples: &mut [f32], shape: &[u8], ground: &[f32], h_dim: usize) -> Option<f32> {
    let mask = town_ground_mask_before(shape, ground, h_dim);
    let on =
        |x: i64, y: i64| x >= 0 && y >= 0 && x < D as i64 && y < D as i64 && mask[(x + y * D as i64) as usize] == 1;
    let mut inside = vec![0u8; h_dim * h_dim];
    for y in 0..h_dim {
        for x in 0..h_dim {
            let (xi, yi) = (x as i64, y as i64);
            inside[y * h_dim + x] = (on(xi, yi) || on(xi - 1, yi) || on(xi, yi - 1) || on(xi - 1, yi - 1)) as u8;
        }
    }
    let (mut sum, mut n) = (0.0f64, 0usize);
    for y in 0..h_dim {
        for x in 0..h_dim {
            let idx = y + x * h_dim;
            if inside[y * h_dim + x] != 0 && !wet(ground[idx]) {
                sum += samples[idx] as f64;
                n += 1;
            }
        }
    }
    if n == 0 {
        return None;
    }
    let floor = ((SCALED_BEACH_ELEVATION + 1.0) / MAX_TERRAIN_HEIGHT) as f32;
    let target = ((sum / n as f64) as f32).max(floor);
    let dist = tile_distance(&inside, h_dim, h_dim);
    for y in 0..h_dim {
        for x in 0..h_dim {
            let idx = y + x * h_dim;
            let d = dist[y * h_dim + x];
            let edge = 1f64.min(x.min(y).min(h_dim - 1 - x).min(h_dim - 1 - y) as f64 / EDGE_TILES);
            let mut s = if d == 0.0 { 1.0 } else { 0f64.max(1.0 - d / BLEND_TILES) };
            s = s * s * (3.0 - 2.0 * s);
            if d > SEA_MARGIN && wet(ground[idx]) {
                s = 0.0;
            }
            s *= edge * edge * (3.0 - 2.0 * edge);
            if s > 0.0 {
                let h = samples[idx] as f64;
                samples[idx] = (h + (target as f64 - h) * s) as f32;
            }
        }
    }
    Some(target)
}
