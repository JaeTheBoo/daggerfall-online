//! What happens to a pixel's own ground once the sea under it is carved (src/world/deepWater/deepWaterCap.js, the
//! mod's DeepWaterTerrainCapRenderer.cs). A pure-ocean pixel is not drawn at all. Otherwise a water tile whose
//! corners all sit on the sea is clipped (its tilemap byte becomes [`CLIP_SENTINEL`], discarded by the terrain
//! program's clip variant), and a water tile above the sea is repainted with the nearest solid tile within eight.

use super::bake::DeepWatersBake;
use super::tile::{map_data_fully_submerged, map_data_has_water};
use crate::sampler::HEIGHTMAP_DIMENSION;
use crate::seafloor::{dw_water_threshold, f32r, MapData};
use crate::tiles::WORLD_MAP_TILE_DIM;
use crate::HeightSource;

/// The byte a clipped texel carries in the R8UI tilemap (terrainSurface.js CLIP_SENTINEL): converted bytes never reach
/// it, the tileset has 56 records.
pub const CLIP_SENTINEL: u8 = 255;

const DIM: usize = WORLD_MAP_TILE_DIM;

/// IsClippedWaterTileData over the converted byte (record = byte >> 2).
pub fn is_clipped_water_tile_data(byte: u8) -> bool {
    matches!(byte >> 2, 0 | 5 | 6 | 7 | 48)
}

fn clamp_usize(v: f64, hi: usize) -> usize {
    if v < 0.0 {
        0
    } else if v > hi as f64 {
        hi
    } else {
        v as usize
    }
}

/// IsPromotedTerrainTexelSafeToClip: every heightmap sample the texel spans sits on the sea.
pub fn is_promoted_terrain_texel_safe_to_clip(m: &MapData, tx: usize, tz: usize, dim: usize) -> bool {
    if m.samples.is_none() || dim == 0 {
        return true;
    }
    let top = (HEIGHTMAP_DIMENSION - 1) as f64;
    let d = dim as f64;
    let hi = HEIGHTMAP_DIMENSION - 1;
    let num2 = clamp_usize(f32r(f32r(tx as f64 * top) / d).floor(), hi);
    let num3 = clamp_usize(f32r(f32r((tx + 1) as f64 * top) / d).ceil(), hi);
    let num4 = clamp_usize(f32r(f32r(tz as f64 * top) / d).floor(), hi);
    let num5 = clamp_usize(f32r(f32r((tz + 1) as f64 * top) / d).ceil(), hi);
    let t = dw_water_threshold();
    (num4..=num5).all(|i| (num2..=num3).all(|j| m.height(i, j) <= t))
}

/// ShouldClipPromotedWaterTexel.
pub fn should_clip_promoted_water_texel(m: &MapData, byte: u8, tx: usize, tz: usize, dim: usize) -> bool {
    is_clipped_water_tile_data(byte) && is_promoted_terrain_texel_safe_to_clip(m, tx, tz, dim)
}

/// TryFindNearestSolidTexel: ring by ring out to 8, rows then columns, the first non-water texel of the source.
fn nearest_solid_texel(source: &[u8], tx: usize, tz: usize) -> Option<u8> {
    for i in 1..=8i32 {
        for j in -i..=i {
            for k in -i..=i {
                if k.abs() != i && j.abs() != i {
                    continue;
                }
                let (x, z) = (tx as i32 + k, tz as i32 + j);
                if x >= 0 && z >= 0 && x < DIM as i32 && z < DIM as i32 {
                    let v = source[z as usize * DIM + x as usize];
                    if !is_clipped_water_tile_data(v) {
                        return Some(v);
                    }
                }
            }
        }
    }
    None
}

/// ApplyTilemapTextureClip over the converted tilemap bytes (`z * 128 + x`): the patched copy, or None when no texel
/// changed.
pub fn patch_tilemap_for_clip(bytes: &[u8], m: &MapData) -> Option<Vec<u8>> {
    if bytes.len() != DIM * DIM {
        return None;
    }
    let mut out = bytes.to_vec();
    let mut changed = false;
    for i in 0..DIM {
        for j in 0..DIM {
            let k = i * DIM + j;
            if !is_clipped_water_tile_data(bytes[k]) {
                continue;
            }
            if is_promoted_terrain_texel_safe_to_clip(m, j, i, DIM) {
                out[k] = CLIP_SENTINEL;
                changed = true;
            } else if let Some(r) = nearest_solid_texel(bytes, j, i) {
                out[k] = r;
                changed = true;
            }
        }
    }
    changed.then_some(out)
}

/// ShouldHidePureOceanCap: the bake calls every cell sea and none land, and the pixel's heights all sit on the sea.
pub fn should_hide_pure_ocean_cap<G: HeightSource>(
    px: i32,
    py: i32,
    m: &MapData,
    bake: Option<&DeepWatersBake<'_, G>>,
) -> bool {
    let Some(b) = bake else { return false };
    if !b.map_pixel_has_water_cells(px, py) || b.map_pixel_has_land_cells(px, py) {
        return false;
    }
    map_data_has_water(m) && map_data_fully_submerged(m)
}

/// The cap's decision: hide the pixel's ground, or a patched tilemap, or neither.
pub struct CapDecision {
    pub hide: bool,
    pub tilemap: Option<Vec<u8>>,
}

/// capDecision.
pub fn cap_decision<G: HeightSource>(
    px: i32,
    py: i32,
    m: &MapData,
    bytes: &[u8],
    bake: Option<&DeepWatersBake<'_, G>>,
) -> CapDecision {
    let hide = should_hide_pure_ocean_cap(px, py, m, bake);
    let clip = !hide && map_data_has_water(m);
    CapDecision { hide, tilemap: if clip { patch_tilemap_for_clip(bytes, m) } else { None } }
}

/// clippedTerrainIndices: the pixel's index set (build_indices' layout) less every quad whose tiles are all clipped,
/// and, on a strided grid, every skirt segment whose edge tiles are all clipped. `ring` cuts a clipped tile only when
/// it and the eight about it are clipped. None when nothing is dropped.
pub fn clipped_terrain_indices(bytes: &[u8], stride: usize, ring: bool) -> Option<Vec<u32>> {
    let g = (HEIGHTMAP_DIMENSION - 1) / stride + 1;
    let q = g - 1;
    let gone = ring.then(|| whole_cut(bytes));
    let cut = |t: usize| match &gone {
        Some(w) => w[t] == 1,
        None => bytes[t] == CLIP_SENTINEL,
    };
    let mut out = Vec::new();
    let mut dropped = 0;
    let gu = g as u32;
    for z in 0..q {
        for x in 0..q {
            let clipped =
                (z * stride..(z + 1) * stride).all(|tz| (x * stride..(x + 1) * stride).all(|tx| cut(tz * DIM + tx)));
            if clipped {
                dropped += 1;
                continue;
            }
            let i0 = (z * g + x) as u32;
            let (i1, i2) = (i0 + 1, i0 + gu);
            let i3 = i2 + 1;
            out.extend_from_slice(&[i0, i2, i3, i0, i3, i1]);
        }
    }
    if stride > 1 {
        let last = DIM - 1;
        let edges: [&dyn Fn(usize) -> usize; 4] = [&|i| i, &|i| (g - 1) * g + i, &|i| i * g, &|i| i * g + (g - 1)];
        let tiles: [&dyn Fn(usize) -> usize; 4] = [&|t| t, &|t| last * DIM + t, &|t| t * DIM, &|t| t * DIM + last];
        for e in 0..4 {
            let base = (g * g + e * g) as u32;
            for i in 0..q {
                if (i * stride..(i + 1) * stride).all(|t| cut(tiles[e](t))) {
                    dropped += 1;
                    continue;
                }
                let (t0, t1) = (edges[e](i) as u32, edges[e](i + 1) as u32);
                let (b0, b1) = (base + i as u32, base + i as u32 + 1);
                out.extend_from_slice(&[t0, b0, b1, t0, b1, t1, t0, b1, b0, t0, t1, b1]);
            }
        }
    }
    (dropped > 0).then_some(out)
}

/// 1 where a clipped tile and the eight about it (clamped to the pixel) are all clipped.
fn whole_cut(bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; DIM * DIM];
    for z in 0..DIM {
        for x in 0..DIM {
            let all = (-1i32..=1).all(|dz| {
                let r = (z as i32 + dz).clamp(0, DIM as i32 - 1) as usize * DIM;
                (-1i32..=1).all(|dx| bytes[r + (x as i32 + dx).clamp(0, DIM as i32 - 1) as usize] == CLIP_SENTINEL)
            });
            if all {
                out[z * DIM + x] = 1;
            }
        }
    }
    out
}
