//! Ground tiles for one map pixel: src/world/terrain/terrainTiles.js (DFU's DefaultTerrainTexturing: the corner
//! classes, the marching squares' lookup), src/formats/umRandom.js (the beach jitter) and src/world/terrain/terrainSurface.js's
//! convertTile. A tile byte is [flip 128 | rotate 64 | record 0..55], the RMB layout.

use crate::sampler::{
    octave_noise, HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_BEACH_ELEVATION, SCALED_OCEAN_ELEVATION,
};

pub const WORLD_MAP_TILE_DIM: usize = 128;
const TILE_DATA_DIM: usize = WORLD_MAP_TILE_DIM + 1;
const MAX_WORLD_TILE_COORD_Z: i64 = 64000;
const BEACH_JITTER: f32 = 1.5;
const SEED: f64 = 417028.0;
const WATER: u8 = 0;
const DIRT: u8 = 1;
const GRASS: u8 = 2;
const STONE: u8 = 3;

/// Unity.Mathematics.Random as src/formats/umRandom.js has it: CreateFromIndex, then NextFloat(min, max) in float32 steps.
fn beach_jitter(index: u32) -> f32 {
    let mut n = index.wrapping_add(62);
    n = n ^ 61 ^ (n >> 16);
    n = n.wrapping_mul(9);
    n ^= n >> 4;
    n = n.wrapping_mul(0x27d4eb2d);
    n ^= n >> 15;
    let next = |s: u32| {
        let mut s = s;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        s
    };
    // the constructor burns one state; nextFloat returns the state before the next step
    let state = next(n);
    let unit = f32::from_bits(0x3f800000 | (state >> 9)) - 1.0;
    unit * (BEACH_JITTER - -BEACH_JITTER) + -BEACH_JITTER
}

fn make_lookup(index: u8, rotate: bool, flip: bool) -> u8 {
    index + if rotate { 64 } else { 0 } + if flip { 128 } else { 0 }
}

fn add_lookup_range(t: &mut [u8; 64], base_start: u8, base_end: u8, shape: u8, saddle: u8, reverse: bool, o: usize) {
    let m = make_lookup;
    let row = if reverse {
        [
            m(base_start, false, false),
            m(shape + 2, true, true),
            m(shape + 2, false, false),
            m(shape + 1, true, true),
            m(shape + 2, false, true),
            m(shape + 1, false, true),
            m(saddle, true, false),
            m(shape, true, true),
            m(shape + 2, true, false),
            m(saddle, false, false),
            m(shape + 1, false, false),
            m(shape, false, false),
            m(shape + 1, true, false),
            m(shape, false, true),
            m(shape, true, false),
            m(base_end, false, false),
        ]
    } else {
        [
            m(base_start, false, false),
            m(shape, true, false),
            m(shape, false, true),
            m(shape + 1, true, false),
            m(shape, false, false),
            m(shape + 1, false, false),
            m(saddle, false, false),
            m(shape + 2, true, false),
            m(shape, true, true),
            m(saddle, true, false),
            m(shape + 1, false, true),
            m(shape + 2, false, true),
            m(shape + 1, true, true),
            m(shape + 2, false, false),
            m(shape + 2, true, true),
            m(base_end, false, false),
        ]
    };
    t[o..o + 16].copy_from_slice(&row);
}

/// createLookupTable: marching squares' shape | ring << 4 to a tile byte.
pub fn lookup_table() -> [u8; 64] {
    let mut t = [0; 64];
    add_lookup_range(&mut t, 0, 1, 5, 48, false, 0);
    add_lookup_range(&mut t, 2, 1, 10, 51, true, 16);
    add_lookup_range(&mut t, 2, 3, 15, 53, false, 32);
    add_lookup_range(&mut t, 3, 3, 15, 53, true, 48);
    t
}

/// tileDataAt: one corner's class from its sample's float32 height.
pub(crate) fn tile_data_at(height: f32, x: usize, y: usize, px: i32, py: i32) -> u8 {
    tile_data_at_f64(height as f64, x, y, px, py)
}

/// tileDataAt at a height the JS holds as a double (the middle ring's flora reads a world height back).
pub(crate) fn tile_data_at_f64(height: f64, x: usize, y: usize, px: i32, py: i32) -> u8 {
    if height <= SCALED_OCEAN_ELEVATION {
        return WATER;
    }
    let jitter = beach_jitter((x + y * TILE_DATA_DIM) as u32);
    if height <= (SCALED_BEACH_ELEVATION + jitter as f64) as f32 as f64 {
        return DIRT;
    }
    let latitude = px as i64 * WORLD_MAP_TILE_DIM as i64 + x as i64;
    let longitude = MAX_WORLD_TILE_COORD_Z - py as i64 * WORLD_MAP_TILE_DIM as i64 + y as i64;
    let weight = octave_noise(latitude as f64, longitude as f64, 0.05, 0.9, 0.4, 3, SEED).clamp(-1.0, 1.0);
    if weight < 0.5 {
        DIRT
    } else if weight > 0.95 {
        STONE
    } else {
        GRASS
    }
}

/// generateTileData: the 129 x 129 corner classes, index `y * 129 + x`.
pub fn generate_tile_data(samples: &[f32], px: i32, py: i32) -> Vec<u8> {
    let (h, td) = (HEIGHTMAP_DIMENSION, TILE_DATA_DIM);
    let pick = |i: usize| ((h as f64 * (i as f64 / td as f64)).trunc() as usize).min(h - 1);
    (0..td * td)
        .map(|index| {
            let (x, y) = (index % td, index / td);
            let height = (samples[pick(y) + pick(x) * h] as f64 * MAX_TERRAIN_HEIGHT) as f32;
            tile_data_at(height, x, y, px, py)
        })
        .collect()
}

/// assignTiles with march on: every tile still 0 takes its corners' marching-squares byte. 128 x 128, `y * 128 + x`.
pub fn assign_tiles(tile_data: &[u8], tilemap: &mut [u8]) {
    let table = lookup_table();
    let (t, td) = (WORLD_MAP_TILE_DIM, TILE_DATA_DIM);
    for (index, tile) in tilemap.iter_mut().enumerate().take(t * t) {
        if *tile != 0 {
            continue;
        }
        let i = index % t + index / t * td;
        let (b0, b1, b2, b3) = (tile_data[i], tile_data[i + 1], tile_data[i + td], tile_data[i + td + 1]);
        let shape = (b0 & 1) | (b1 & 1) << 1 | (b2 & 1) << 2 | (b3 & 1) << 3;
        let ring = (b0 as usize + b1 as usize + b2 as usize + b3 as usize) >> 2;
        *tile = table[shape as usize | ring << 4];
    }
}

/// convertTile (UpdateTileMapDataJob): [record << 2 | flip << 1 | rotate]; the 0xFF sentinel is record 0.
pub fn convert_tile(tile: u8) -> u8 {
    if tile == 0xff {
        return 0;
    }
    tile.wrapping_mul(4) + (tile >> 6 & 1) + (tile >> 7) * 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_ends_are_whole_classes() {
        let t = lookup_table();
        assert_eq!((t[0], t[15], t[16], t[31], t[47], t[63]), (0, 1, 2, 1, 3, 3));
        assert!(t.iter().all(|&b| b & 63 < 56));
    }

    #[test]
    fn convert_keeps_record_and_bits() {
        assert_eq!(convert_tile(0xff), 0);
        assert_eq!(convert_tile(5), 20);
        assert_eq!(convert_tile(5 + 64), 21);
        assert_eq!(convert_tile(5 + 128), 22);
        assert_eq!(convert_tile(55 + 192), 223);
    }

    #[test]
    fn jitter_is_in_range() {
        for i in 0..2000 {
            let j = beach_jitter(i);
            assert!((-1.5..1.5).contains(&j));
        }
    }
}
