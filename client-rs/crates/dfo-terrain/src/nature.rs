//! The nature flats a pixel stands (trees, bushes, rocks by climate), as billboard data: DFU's DefaultTerrainNature
//! scatter as src/world/terrain/terrainNature.js layoutNature lays it with no forests, lands, ecotone or town outline.
//!
//! A flat is a record of the climate's nature archive ([`ClimateSettings::nature_archive`]) at a pixel-local point.
//! The renderer draws each as a billboard; the archive and its season swaps are the caller's.
//!
//! [`ClimateSettings::nature_archive`]: dfo_assets::maps::ClimateSettings

use crate::location::LocationRect;
use crate::sampler::{
    HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_BEACH_ELEVATION, STREAMING_TERRAIN_SCALE, TERRAIN_SIZE,
};
use crate::surface::hypot;
use crate::tiles::WORLD_MAP_TILE_DIM;

pub const MAX_STEEPNESS: f64 = 50.0;
pub const SLOPE_SINK_RATIO: f64 = 70.0;
pub const BASE_CHANCE_ON_DIRT: f64 = 0.2;
pub const BASE_CHANCE_ON_GRASS: f64 = 0.9;
pub const BASE_CHANCE_ON_STONE: f64 = 0.05;
pub const DESERT_NATURE_SCALE: f64 = 0.25;
/// Tiles kept clear round a location's rect.
pub const NATURE_CLEARANCE: i32 = 4;
/// DFLocation.ClimateBaseType.Desert.
const CLIMATE_TYPE_DESERT: i32 = 0;

/// One nature flat: its record in the climate's nature archive and where it stands in the pixel's frame (x, z in
/// 0..819.2 m; y the walk ground less a slope's sink).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NatureFlat {
    pub record: u32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// src/formats/umRandom.js UMRandom (Unity.Mathematics.Random), the draws the scatter makes.
struct UmRandom(u32);

impl UmRandom {
    fn new(seed: u32) -> Self {
        let mut r = UmRandom(seed);
        r.next_state();
        r
    }
    fn next_state(&mut self) -> u32 {
        let t = self.0;
        let mut s = self.0;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.0 = s;
        t
    }
    /// nextFloatRange(min, max) in float32 steps.
    fn next_float_range(&mut self, min: f32, max: f32) -> f32 {
        let unit = f32::from_bits(0x3f800000 | (self.next_state() >> 9)) - 1.0;
        unit * (max - min) + min
    }
    /// nextIntRange(min, max): (state * range) >> 32 + min.
    fn next_int_range(&mut self, min: i32, max: i32) -> i32 {
        ((self.next_state() as u64 * (max - min) as u64) >> 32) as i32 + min
    }
}

/// V8's Math.atan (fdlibm's s_atan.c), so a steepness rounds as the JS's does; the platform's atan can differ by an ulp.
// fdlibm's own literals, kept to the digit
#[allow(clippy::excessive_precision, clippy::approx_constant)]
fn fdlibm_atan(x: f64) -> f64 {
    const ATANHI: [f64; 4] = [
        4.63647609000806093515e-01,
        7.85398163397448278999e-01,
        9.82793723247329054082e-01,
        1.57079632679489655800e+00,
    ];
    const ATANLO: [f64; 4] = [
        2.26987774529616870924e-17,
        3.06161699786838301793e-17,
        1.39033110312309984516e-17,
        6.12323399573676603587e-17,
    ];
    const AT: [f64; 11] = [
        3.33333333333329318027e-01,
        -1.99999999998764832476e-01,
        1.42857142725034663711e-01,
        -1.11111104054623557880e-01,
        9.09088713343650656196e-02,
        -7.69187620504482999495e-02,
        6.66107313738753120669e-02,
        -5.83357013379057348645e-02,
        4.97687799461593236017e-02,
        -3.65315727442169155270e-02,
        1.62858201153657823623e-02,
    ];
    let hx = (x.to_bits() >> 32) as u32 as i32;
    let ix = hx & 0x7fffffff;
    if ix >= 0x44100000 {
        if x.is_nan() {
            return x + x;
        }
        return if hx > 0 { ATANHI[3] + ATANLO[3] } else { -ATANHI[3] - ATANLO[3] };
    }
    let (id, x) = if ix < 0x3fdc0000 {
        if ix < 0x3e400000 {
            return x;
        }
        (-1, x)
    } else {
        let x = x.abs();
        if ix < 0x3ff30000 {
            if ix < 0x3fe60000 {
                (0, (2.0 * x - 1.0) / (2.0 + x))
            } else {
                (1, (x - 1.0) / (x + 1.0))
            }
        } else if ix < 0x40038000 {
            (2, (x - 1.5) / (1.0 + 1.5 * x))
        } else {
            (3, -1.0 / x)
        }
    };
    let z = x * x;
    let w = z * z;
    let s1 = z * (AT[0] + w * (AT[2] + w * (AT[4] + w * (AT[6] + w * (AT[8] + w * AT[10])))));
    let s2 = w * (AT[1] + w * (AT[3] + w * (AT[5] + w * (AT[7] + w * AT[9]))));
    if id < 0 {
        return x - x * (s1 + s2);
    }
    let id = id as usize;
    let z = ATANHI[id] - ((x * (s1 + s2) - ATANLO[id]) - x);
    if hx < 0 {
        -z
    } else {
        z
    }
}

/// makeTerrainKey: the pixel's 16-bit coordinates packed, as the scatter's seed reads them.
pub fn terrain_key(px: i32, py: i32) -> u32 {
    let lo = (px as i16) as i32;
    let hi = (py as i16) as i32;
    (hi.wrapping_shl(16)).wrapping_add(lo) as u32
}

/// surfaceHeightAt at stride 1 (walkGroundAt): the near grid's drawn surface at a pixel-local point, world height.
pub fn walk_ground_at(samples: &[f32], lx: f64, lz: f64) -> f64 {
    let d = HEIGHTMAP_DIMENSION as i64;
    let quad = TERRAIN_SIZE / (d - 1) as f64;
    let last = d - 2;
    let at = |x: i64, z: i64| samples[(x.clamp(0, d - 1) * d + z.clamp(0, d - 1)) as usize] as f64;
    let qx = ((lx / quad).floor() as i64).clamp(0, last);
    let qz = ((lz / quad).floor() as i64).clamp(0, last);
    let (ax, az) = (lx / quad - qx as f64, lz / quad - qz as f64);
    let (h00, h10, h01, h11) = (at(qx, qz), at(qx + 1, qz), at(qx, qz + 1), at(qx + 1, qz + 1));
    let h =
        if az >= ax { h00 + az * (h01 - h00) + ax * (h11 - h01) } else { h00 + ax * (h10 - h00) + az * (h11 - h10) };
    h * (MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE)
}

/// dfuScatter: DFU's DefaultTerrainNature.LayoutNature. `raw_world_height` is the pixel's own small heightmap byte,
/// `climate_type` its climate's base type (0 a desert), `rect` its location's rect (none for open land).
pub fn layout_nature(
    samples: &[f32],
    tilemap: &[u8],
    px: i32,
    py: i32,
    raw_world_height: u8,
    climate_type: i32,
    rect: Option<&LocationRect>,
) -> Vec<NatureFlat> {
    layout_nature_in(samples, tilemap, px, py, raw_world_height, climate_type, rect, None)
}

/// tileDraw: draw `k` of world tile (tx, tz), uniform in [0, 1) (murmur3's finaliser over the three words).
pub fn tile_draw(tx: i32, tz: i32, k: i32) -> f64 {
    let m = |a: i32, b: u32| (a as u32).wrapping_mul(b);
    let mut h = m(tx, 0x9e3779b1) ^ m(tz, 0x85ebca77) ^ m(k.wrapping_add(0x632be5ab), 0xc2b2ae3d);
    h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2ae35);
    (h ^ (h >> 16)) as f64 / 4294967296.0
}

/// layout_nature round a town with an outline (`shape`, town.rs's field over the rect): the tiles within
/// NATURE_CLEARANCE of the outline stay clear, and a tile of the rect's square off that clearing stands what DFU's law
/// would there on the tile's own dice (dfuTiles); past the square the stream is DFU's, its clearing taken after the draws.
#[allow(clippy::too_many_arguments)]
pub fn layout_nature_in(
    samples: &[f32],
    tilemap: &[u8],
    px: i32,
    py: i32,
    raw_world_height: u8,
    climate_type: i32,
    rect: Option<&LocationRect>,
    shape: Option<&[u8]>,
) -> Vec<NatureFlat> {
    let h_dim = HEIGHTMAP_DIMENSION;
    let t_dim = WORLD_MAP_TILE_DIM;
    let world_height = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
    let cell = TERRAIN_SIZE / (h_dim - 1) as f64;
    let at = |x: usize, y: usize| samples[x * h_dim + y] as f64 * world_height;

    let grown = rect.filter(|r| r.x_min > 0 && r.y_min > 0).map(|r| LocationRect {
        x_min: r.x_min - NATURE_CLEARANCE,
        x_max: r.x_max + NATURE_CLEARANCE,
        y_min: r.y_min - NATURE_CLEARANCE,
        y_max: r.y_max + NATURE_CLEARANCE,
    });
    let elevation_scale = (raw_world_height as f64 / 128.0).clamp(0.4, 1.0);
    let climate_scale = if climate_type == CLIMATE_TYPE_DESERT { DESERT_NATURE_SCALE } else { 1.0 };
    // the JS's f64 products, compared against a float32 draw
    let chance = |base: f64| base * elevation_scale * climate_scale;
    let (on_dirt, on_grass, on_stone) =
        (chance(BASE_CHANCE_ON_DIRT), chance(BASE_CHANCE_ON_GRASS), chance(BASE_CHANCE_ON_STONE));

    let seed = terrain_key(px, py);
    let mut rng = UmRandom::new(if seed == 0 { 0x6e624eb7 } else { seed });
    let scale = TERRAIN_SIZE / t_dim as f64;

    // the tiles a town's outline keeps clear: within NATURE_CLEARANCE of it
    let cleared: Option<Vec<bool>> = shape
        .map(|sh| crate::town::tile_distance(sh, t_dim, t_dim).iter().map(|&d| d <= NATURE_CLEARANCE as f64).collect());
    // dfuTiles: DFU's tests and chances for one tile, on the world tile's own dice
    let own_tile = |x: usize, y: usize, steepness: f64, clear: &[bool]| -> Option<NatureFlat> {
        if clear[y * t_dim + x] {
            return None;
        }
        let base = match tilemap[y * t_dim + x] & 0x3f {
            1 => BASE_CHANCE_ON_DIRT,
            2 => BASE_CHANCE_ON_GRASS,
            3 => BASE_CHANCE_ON_STONE,
            _ => return None,
        };
        let chance = base * elevation_scale * if climate_type == CLIMATE_TYPE_DESERT { 0.25 } else { 1.0 };
        let (wx, wz) = (px * t_dim as i32 + x as i32, -py * t_dim as i32 + y as i32);
        if tile_draw(wx, wz, 4) > chance {
            return None;
        }
        let hx = (h_dim as f64 * (x as f64 / t_dim as f64)).trunc().clamp(0.0, (h_dim - 1) as f64) as usize;
        let hy = (h_dim as f64 * (y as f64 / t_dim as f64)).trunc().clamp(0.0, (h_dim - 1) as f64) as usize;
        if ((samples[hy + hx * h_dim] as f64 * MAX_TERRAIN_HEIGHT) as f32 as f64) < SCALED_BEACH_ELEVATION {
            return None;
        }
        let (lx, lz) = (x as f64 * scale, y as f64 * scale);
        Some(NatureFlat {
            record: 1 + (tile_draw(wx, wz, 5) * 31.0).floor() as u32,
            x: lx,
            y: walk_ground_at(samples, lx, lz) - steepness / SLOPE_SINK_RATIO,
            z: lz,
        })
    };
    let mut flats = Vec::new();
    for y in 0..t_dim {
        for x in 0..t_dim {
            let hl = at(x.saturating_sub(1), y);
            let hr = at((x + 1).min(h_dim - 1), y);
            let hd = at(x, y.saturating_sub(1));
            let hu = at(x, (y + 1).min(h_dim - 1));
            let steepness = fdlibm_atan(hypot(&[(hr - hl) / (2.0 * cell), (hu - hd) / (2.0 * cell)]))
                * (180.0 / std::f64::consts::PI);
            if steepness > MAX_STEEPNESS {
                continue;
            }
            if let Some(r) = &grown {
                let (xi, yi) = (x as i32, y as i32);
                if r.x_min > 0 && r.y_min > 0 && xi >= r.x_min && xi < r.x_max && yi >= r.y_min && yi < r.y_max {
                    if let Some(clear) = &cleared {
                        flats.extend(own_tile(x, y, steepness, clear));
                    }
                    continue;
                }
            }
            let want = match tilemap[y * t_dim + x] & 0x3f {
                1 => on_dirt,
                2 => on_grass,
                3 => on_stone,
                _ => continue,
            };
            if rng.next_float_range(0.0, 1.0) as f64 > want {
                continue;
            }
            let hx = (h_dim as f64 * (x as f64 / t_dim as f64)).trunc().clamp(0.0, (h_dim - 1) as f64) as usize;
            let hy = (h_dim as f64 * (y as f64 / t_dim as f64)).trunc().clamp(0.0, (h_dim - 1) as f64) as usize;
            let height = (samples[hy + hx * h_dim] as f64 * MAX_TERRAIN_HEIGHT) as f32 as f64;
            if height < SCALED_BEACH_ELEVATION {
                continue;
            }
            let record = rng.next_int_range(1, 32) as u32;
            if cleared.as_ref().is_some_and(|c| c[y * t_dim + x]) {
                continue;
            }
            let (lx, lz) = (x as f64 * scale, y as f64 * scale);
            flats.push(NatureFlat {
                record,
                x: lx,
                y: walk_ground_at(samples, lx, lz) - steepness / SLOPE_SINK_RATIO,
                z: lz,
            });
        }
    }
    flats
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atan_agrees_with_the_platform_within_an_ulp() {
        for &x in &[0.0, 1e-9, 0.3, 0.5, 0.7, 1.0, 1.3, 2.4, 10.0, 1e20, -0.6] {
            let (a, b) = (fdlibm_atan(x), f64::atan(x));
            assert!((a - b).abs() <= b.abs() * 4.0 * f64::EPSILON, "{x}: {a} {b}");
        }
    }

    #[test]
    fn terrain_key_packs_sixteen_bits_each() {
        assert_eq!(terrain_key(0, 0), 0);
        assert_eq!(terrain_key(207, 213), (213 << 16) + 207);
        // negative x borrows from y's half, as the JS's sum does
        assert_eq!(terrain_key(-1, 250), ((250i32 << 16) - 1) as u32);
        assert_eq!(terrain_key(5, -2), ((-2i32 << 16) + 5) as u32);
    }

    #[test]
    fn umrandom_matches_its_reference_draws() {
        // state 1: xorshift 1 -> 0x42021; the float takes the state before the step
        let mut r = UmRandom::new(1);
        assert_eq!(r.0, 0x42021);
        let f = r.next_float_range(0.0, 1.0);
        assert_eq!(f, f32::from_bits(0x3f800000 | (0x42021 >> 9)) - 1.0);
        let mut r = UmRandom::new(7);
        let i = r.next_int_range(1, 32);
        assert!((1..32).contains(&i));
    }

    #[test]
    fn flat_ground_of_grass_scatters_and_water_does_not() {
        let samples = vec![0.2f32; HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION];
        let grass = vec![2u8; WORLD_MAP_TILE_DIM * WORLD_MAP_TILE_DIM];
        let flats = layout_nature(&samples, &grass, 207, 213, 128, 300, None);
        assert!(flats.len() > 10_000 && flats.len() < 16_384, "{}", flats.len());
        assert!(flats.iter().all(|f| (1..32).contains(&f.record)));
        let y = 0.2f32 as f64 * MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
        assert!(flats.iter().all(|f| (f.y - y).abs() < 1e-9));
        let water = vec![0u8; grass.len()];
        assert!(layout_nature(&samples, &water, 207, 213, 128, 300, None).is_empty());
        // a desert's chance is a quarter
        let desert = layout_nature(&samples, &grass, 207, 213, 128, 0, None);
        assert!(desert.len() * 3 < flats.len());
        // a town's grown rect stays clear
        let rect = LocationRect { x_min: 40, x_max: 80, y_min: 40, y_max: 80 };
        let town = layout_nature(&samples, &grass, 207, 213, 128, 300, Some(&rect));
        let s = TERRAIN_SIZE / 128.0;
        assert!(town.iter().all(|f| {
            let (x, z) = ((f.x / s).round() as i32, (f.z / s).round() as i32);
            !((36..84).contains(&x) && (36..84).contains(&z))
        }));
    }
}
