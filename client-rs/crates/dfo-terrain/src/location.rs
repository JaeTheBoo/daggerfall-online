//! A location flattened into its pixel's ground, DFU's way: src/world/terrain/terrainTiles.js setLocationTiles (the
//! blocks' ground tiles stamped at the town's tile origin), calcAvgMaxHeight and blendLocationTerrain (the rect at the
//! pixel's mean, the land eased to it).
//!
//! **Departure:** the JS stamps and flattens a town to its outline (src/world/townShape.js), and a capital to
//! its plan. Neither is ported: every location here takes DFU's whole-rect stamp and blend (TerrainHelper.cs).

use std::collections::HashMap;

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::Location;

use dfo_assets::blocks::{RmbBlock, RmbGroundTile};

use crate::sampler::HEIGHTMAP_DIMENSION;
use crate::tiles::{convert_tile, WORLD_MAP_TILE_DIM};
use crate::water::{water_mask_table, SHALLOW_DRAWN, SHALLOW_WHOLE};

/// A ground record at or over this is none of the location's (src/world/terrain/terrainTiles.js GROUND_RECORD_LIMIT).
pub const GROUND_RECORD_LIMIT: u8 = 56;
const RMB_TILES_PER_BLOCK: i32 = 16;
const RMB_TILES_PER_TERRAIN: i32 = 128;
/// DFRegion.LocationTypes.TownCity.
const LOCATION_TYPE_TOWN_CITY: u32 = 0;

/// A location's rect in the pixel's tiles, with its clearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocationRect {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
}

/// GetLocationTerrainTileOrigin: the town centred in its pixel's tiles (a 1 x 1 CUST block at its own place).
pub fn tile_origin(loc: &Location) -> (i32, i32) {
    let e = &loc.exterior.exterior_data;
    let (w, h) = (e.width as i32, e.height as i32);
    if w == 1 && h == 1 && e.block_names.first().is_some_and(|n| n.starts_with("CUST")) {
        return (72, 55);
    }
    ((RMB_TILES_PER_TERRAIN - w * RMB_TILES_PER_BLOCK) / 2, (RMB_TILES_PER_TERRAIN - h * RMB_TILES_PER_BLOCK) / 2)
}

/// SetLocationTiles: stamps the blocks' ground (a zero tile as 0xFF, so assignTiles keeps it) into `tilemap`
/// (`x + y * 128`) and answers the stamped tiles' rect with the location type's clearance; None when no tile stamps.
pub fn set_location_tiles(loc: &Location, blocks: &BlocksFile, tilemap: &mut [u8]) -> Option<LocationRect> {
    set_location_tiles_with(loc, blocks, None, tilemap)
}

/// [`set_location_tiles`] with the port's own blocks (`own`, by grid name) served before BLOCKS.BSA's, as the JS
/// world-data door serves them: an own block's ground is stamped and flattened as a BSA block's is. Both are dried of
/// puddles, as dfo-scene's block layout dries the ground meshes the stamp lies under.
pub fn set_location_tiles_with(
    loc: &Location,
    blocks: &BlocksFile,
    own: Option<&HashMap<String, RmbBlock>>,
    tilemap: &mut [u8],
) -> Option<LocationRect> {
    let (ox, oy) = tile_origin(loc);
    let e = &loc.exterior.exterior_data;
    let (width, height) = (e.width as i32, e.height as i32);
    let (mut x_min, mut y_min, mut x_max, mut y_max) = (i32::MAX, i32::MAX, 0, 0);
    for by in 0..height {
        for bx in 0..width {
            let Some(raw) = e.block_names.get((by * width + bx) as usize) else { continue };
            let name = blocks.check_name(raw);
            // a walled city's wall carrier (TESW*.RMB) is open ground the JS never stamps
            if [raw, &name].iter().any(|n| n.to_ascii_uppercase().starts_with("TESW")) {
                continue;
            }
            let mut ground = match own.and_then(|o| o.get(raw)) {
                Some(rmb) => rmb.fld_header.ground_data.ground_tiles.clone(),
                None => {
                    let Some(index) = blocks.block_index(&name) else { continue };
                    let Some(rmb) = blocks.block(index).ok().and_then(|b| b.rmb_block) else { continue };
                    rmb.fld_header.ground_data.ground_tiles
                }
            };
            dry_puddles(&mut ground);
            for ty in 0..RMB_TILES_PER_BLOCK {
                for tx in 0..RMB_TILES_PER_BLOCK {
                    let tile = &ground[tx as usize][(RMB_TILES_PER_BLOCK - 1 - ty) as usize];
                    let (x, y) = (ox + bx * RMB_TILES_PER_BLOCK + tx, oy + by * RMB_TILES_PER_BLOCK + ty);
                    if tile.texture_record >= GROUND_RECORD_LIMIT {
                        continue;
                    }
                    x_min = x_min.min(x);
                    x_max = x_max.max(x);
                    y_min = y_min.min(y);
                    y_max = y_max.max(y);
                    // never false for MAPS.BSA (8 x 8 blocks fill the pixel); a guard, not a law
                    if (0..128).contains(&x) && (0..128).contains(&y) {
                        let i = (x + y * WORLD_MAP_TILE_DIM as i32) as usize;
                        tilemap[i] = if tile.tile_bitfield == 0 { 0xff } else { tile.tile_bitfield };
                    }
                }
            }
        }
    }
    if x_min == i32::MAX {
        return None;
    }
    let clear = if loc.map_table_data.location_type == LOCATION_TYPE_TOWN_CITY { 3 } else { 2 };
    Some(LocationRect { x_min: x_min - clear, x_max: x_max + clear, y_min: y_min - clear, y_max: y_max + clear })
}

/// src/world/puddleDry.js dryPuddles: a block's ground as the game serves it (src/formats/blocksFile.js getBlock) - each
/// patch of wet tiles that is a single tile or all shallow-water art takes its dry neighbours' commonest tile.
/// `ground` is the reader's `[x][y]` 16 x 16 grid.
pub fn dry_puddles(ground: &mut [Vec<RmbGroundTile>]) -> usize {
    const DIM: i32 = 16;
    if ground.len() != DIM as usize {
        return 0;
    }
    let table = water_mask_table(true);
    let wet_tile = |t: &RmbGroundTile| {
        t.texture_record < GROUND_RECORD_LIMIT && table[convert_tile(t.tile_bitfield) as usize] != 0
    };
    let at = |g: &[Vec<RmbGroundTile>], x: i32, y: i32| -> Option<RmbGroundTile> {
        (x >= 0 && y >= 0 && x < DIM && y < DIM).then(|| g[x as usize].get(y as usize).cloned()).flatten()
    };
    let wet = |g: &[Vec<RmbGroundTile>], x: i32, y: i32| at(g, x, y).is_some_and(|t| wet_tile(&t));
    let puddle = |r: u8| SHALLOW_DRAWN.contains(&r) || SHALLOW_WHOLE.contains(&r);
    let mut seen = [false; 256];
    let mut plan = Vec::new();
    for x in 0..DIM {
        for y in 0..DIM {
            if seen[(x * DIM + y) as usize] || !wet(ground, x, y) {
                continue;
            }
            let (mut patch, mut stack) = (Vec::new(), vec![(x, y)]);
            seen[(x * DIM + y) as usize] = true;
            while let Some((cx, cy)) = stack.pop() {
                patch.push((cx, cy));
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if wet(ground, nx, ny) && !seen[(nx * DIM + ny) as usize] {
                        seen[(nx * DIM + ny) as usize] = true;
                        stack.push((nx, ny));
                    }
                }
            }
            if patch.len() > 1 && !patch.iter().all(|&(px, py)| puddle(ground[px as usize][py as usize].texture_record))
            {
                continue;
            }
            for &(px, py) in &patch {
                // the JS's Map: first seen wins a tie
                let mut count: Vec<(u8, u32)> = Vec::new();
                for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                    let Some(n) = at(ground, px + dx, py + dy) else { continue };
                    if n.texture_record >= GROUND_RECORD_LIMIT || wet_tile(&n) {
                        continue;
                    }
                    match count.iter_mut().find(|(b, _)| *b == n.tile_bitfield) {
                        Some((_, c)) => *c += 1,
                        None => count.push((n.tile_bitfield, 1)),
                    }
                }
                let (mut best, mut most) = (None, 0);
                for &(bits, n) in &count {
                    if n > most {
                        most = n;
                        best = Some(bits);
                    }
                }
                if let Some(bits) = best {
                    plan.push((px, py, bits));
                }
            }
        }
    }
    for &(x, y, bits) in &plan {
        ground[x as usize][y as usize] = RmbGroundTile {
            tile_bitfield: bits,
            texture_record: bits & 0x3f,
            is_rotated: bits & 0x40 != 0,
            is_flipped: bits & 0x80 != 0,
        };
    }
    plan.len()
}

/// CalcAvgMaxHeight: the samples' mean and highest.
pub fn calc_avg_max_height(samples: &[f32]) -> (f64, f64) {
    let (mut sum, mut max) = (0f64, 0f64);
    for &h in samples {
        sum += h as f64;
        max = max.max(h as f64);
    }
    (sum / samples.len() as f64, max)
}

/// BlendLocationTerrain (rect path): the rect stands at `avg`, the land round it eased to it toward the pixel's edges.
/// Samples are `[x * 129 + y]`.
pub fn blend_location_terrain(samples: &mut [f32], avg: f64, rect: &LocationRect) {
    let h_dim = HEIGHTMAP_DIMENSION;
    let t = WORLD_MAP_TILE_DIM as f64;
    let (x_min, x_max) = (rect.x_min as f64 / t, rect.x_max as f64 / t);
    let (y_min, y_max) = (rect.y_min as f64 / t, rect.y_max as f64 / t);
    let (left, right) = (1.0 / x_min, 1.0 / (1.0 - x_max));
    let (top, bottom) = (1.0 / y_min, 1.0 / (1.0 - y_max));
    // DFU carries `strength` across iterations; a cell in neither band keeps the last one
    let mut strength = 0f64;
    for y in 0..h_dim {
        let v = y as f64 / (h_dim - 1) as f64;
        let inside_y = v >= y_min && v <= y_max;
        for x in 0..h_dim {
            let u = x as f64 / (h_dim - 1) as f64;
            let inside_x = u >= x_min && u <= x_max;
            if inside_x || inside_y {
                if inside_y && u <= x_min {
                    strength = u * left;
                } else if inside_y && u >= x_max {
                    strength = (1.0 - u) * right;
                } else if inside_x && v <= y_min {
                    strength = v * top;
                } else if inside_x && v >= y_max {
                    strength = (1.0 - v) * bottom;
                }
            } else {
                let xs = if u <= x_min {
                    u * left
                } else if u >= x_max {
                    (1.0 - u) * right
                } else {
                    0.0
                };
                let ys = if v <= y_min {
                    v * top
                } else if v >= y_max {
                    (1.0 - v) * bottom
                } else {
                    0.0
                };
                // BilinearInterpolator(0, 0, 0, 1, xs, ys)
                strength = (1.0 - xs) * ((1.0 - ys) * 0.0 + ys * 0.0) + xs * ((1.0 - ys) * 0.0 + ys * 1.0);
            }
            let i = y + x * h_dim;
            let h = samples[i] as f64;
            samples[i] = if inside_x && inside_y { avg as f32 } else { (h + (avg - h) * strength) as f32 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(bits: u8) -> RmbGroundTile {
        RmbGroundTile {
            tile_bitfield: bits,
            texture_record: bits & 0x3f,
            is_rotated: bits & 0x40 != 0,
            is_flipped: bits & 0x80 != 0,
        }
    }

    #[test]
    fn a_lone_puddle_dries_to_its_neighbours_ground() {
        let mut g: Vec<Vec<RmbGroundTile>> = (0..16).map(|_| (0..16).map(|_| tile(2)).collect()).collect();
        g[5][5] = tile(23);
        // a pond of bare water two tiles wide is not a puddle and stays
        g[10][10] = tile(0);
        g[10][11] = tile(0);
        assert_eq!(dry_puddles(&mut g), 1);
        assert_eq!(g[5][5].tile_bitfield, 2);
        assert_eq!((g[10][10].tile_bitfield, g[10][11].tile_bitfield), (0, 0));
    }

    #[test]
    fn mean_and_max() {
        assert_eq!(calc_avg_max_height(&[0.25, 0.75, 0.5]), (0.5, 0.75));
    }

    #[test]
    fn the_rect_stands_level_and_the_edges_keep_their_ground() {
        let d = HEIGHTMAP_DIMENSION;
        let mut s: Vec<f32> = (0..d * d).map(|i| (i % d) as f32 / d as f32).collect();
        let was = s.clone();
        let rect = LocationRect { x_min: 40, x_max: 88, y_min: 40, y_max: 88 };
        blend_location_terrain(&mut s, 0.3, &rect);
        // the middle sample, (64, 64), stands at the target
        assert_eq!(s[64 * d + 64], 0.3);
        // the pixel's corner sample is untouched (strength 0 at u = v = 0)
        assert_eq!(s[0], was[0]);
        // halfway to the edge on the rect's row the land is half eased
        let i = 20 * d + 64;
        let want = was[i] as f64 + (0.3 - was[i] as f64) * (20.0 / 128.0 * 128.0 / 40.0);
        assert!((s[i] as f64 - want).abs() < 1e-6);
    }
}
