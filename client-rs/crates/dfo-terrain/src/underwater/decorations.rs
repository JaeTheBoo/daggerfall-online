//! underwaterDecorations.js: Iliac Puddle No More's seafloor decorations (UnderwaterDecorationCatalog.cs,
//! UnderwaterDecorations.cs and the placement half of UnderwaterDecorationBatchFactory.cs).
//!
//! The catalog: six weighted pools of Daggerfall flats, one per water biome. The placement, per map pixel and seeded
//! by it: passes over the heightmap three samples at a time, each keeping a sample under the sea on the floor mesh's
//! own triangle (8 m of water, 35 degrees of slope at most), 5 m from every other, trimmed to the cap. The mod seeds
//! UnityEngine.Random; the port seeds Unity.Mathematics' xorshift with the same seed. The pacing (a pixel a frame) is
//! the host's.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::sampler::HEIGHTMAP_DIMENSION;
use crate::seafloor::{dw_ocean_local_y, dw_water_threshold, sample_mesh_local_y_and_slope, FloorHeights, MapData};

fn f32r(x: f64) -> f64 {
    x as f32 as f64
}

/// WaterBiome's flags.
pub mod water_biome {
    pub const NONE: u32 = 0;
    pub const OPEN_OCEAN: u32 = 1;
    pub const TROPICAL: u32 = 2;
    pub const TEMPERATE: u32 = 4;
    pub const SWAMP: u32 = 8;
    pub const COLD: u32 = 0x10;
    pub const DESERT: u32 = 0x20;
    pub const ANY: u32 = 0x3f;
}
use water_biome as wb;

/// ClimateToBiome: the pixel's climate to its water biome (the open ocean for any other).
pub fn climate_to_biome(climate_index: i32) -> u32 {
    match climate_index {
        223 => wb::OPEN_OCEAN,
        229 | 227 => wb::TROPICAL,
        228 => wb::SWAMP,
        231 | 232 => wb::TEMPERATE,
        230 | 226 => wb::COLD,
        224 | 225 => wb::DESERT,
        _ => wb::OPEN_OCEAN,
    }
}

/// A flat: its texture archive and record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rec {
    pub archive: u32,
    pub record: u32,
}

const fn r(archive: u32, record: u32) -> Rec {
    Rec { archive, record }
}

fn add(l: &mut Vec<Rec>, rec: Rec, weight: usize) {
    l.extend(std::iter::repeat_n(rec, weight));
}
fn add_many(l: &mut Vec<Rec>, weight: usize, recs: &[Rec]) {
    for &x in recs {
        add(l, x, weight);
    }
}
fn add_common_water(l: &mut Vec<Rec>) {
    add(l, r(106, 6), 8);
    add(l, r(106, 2), 3);
    add(l, r(106, 3), 3);
}
fn add_dead_sea_life(l: &mut Vec<Rec>, weight: usize) {
    add_many(l, weight, &[r(305, 0), r(305, 1), r(305, 2), r(306, 0), r(380, 1)]);
}

fn open_ocean_pool() -> Vec<Rec> {
    let mut l = Vec::new();
    add_common_water(&mut l);
    for (rec, w) in [
        (r(106, 2), 12),
        (r(106, 3), 10),
        (r(211, 9), 10),
        (r(211, 10), 6),
        (r(253, 24), 8),
        (r(501, 29), 8),
        (r(502, 2), 8),
        (r(105, 5), 8),
        (r(105, 6), 8),
        (r(105, 7), 8),
        (r(105, 8), 8),
        (r(105, 9), 8),
        (r(105, 10), 8),
        (r(206, 29), 3),
        (r(206, 30), 3),
        (r(206, 31), 3),
        (r(206, 32), 3),
    ] {
        add(&mut l, rec, w);
    }
    add_dead_sea_life(&mut l, 3);
    l
}
fn tropical_pool() -> Vec<Rec> {
    let mut l = Vec::new();
    add_common_water(&mut l);
    add_many(&mut l, 12, &[r(105, 2), r(105, 3), r(105, 4)]);
    add_many(&mut l, 12, &[r(211, 9), r(211, 10)]);
    add_many(&mut l, 16, &[r(213, 15)]);
    add_many(&mut l, 12, &[r(253, 63)]);
    add_many(&mut l, 16, &[r(501, 1), r(501, 18), r(501, 21), r(501, 23), r(501, 26), r(501, 29), r(501, 31)]);
    add_many(
        &mut l,
        14,
        &[r(502, 1), r(502, 2), r(502, 11), r(502, 21), r(502, 22), r(502, 27), r(502, 28), r(502, 29), r(502, 31)],
    );
    add(&mut l, r(105, 0), 2);
    add(&mut l, r(105, 5), 2);
    add_dead_sea_life(&mut l, 1);
    l
}
fn temperate_pool() -> Vec<Rec> {
    let mut l = Vec::new();
    add_common_water(&mut l);
    add_many(&mut l, 14, &[r(106, 2), r(106, 3), r(106, 4), r(106, 5)]);
    add(&mut l, r(105, 1), 10);
    add_many(&mut l, 12, &[r(213, 11), r(213, 12), r(213, 15)]);
    add_many(&mut l, 12, &[r(501, 18), r(501, 21), r(501, 23), r(501, 26), r(501, 29), r(501, 31)]);
    add_many(
        &mut l,
        10,
        &[r(502, 7), r(502, 8), r(502, 21), r(502, 23), r(502, 26), r(502, 27), r(502, 28), r(502, 31)],
    );
    add_many(&mut l, 6, &[r(211, 9), r(211, 10), r(253, 24)]);
    add(&mut l, r(105, 5), 3);
    add(&mut l, r(105, 6), 3);
    add_dead_sea_life(&mut l, 1);
    l
}
fn swamp_pool() -> Vec<Rec> {
    let mut l = Vec::new();
    add_common_water(&mut l);
    add(&mut l, r(105, 1), 10);
    add_many(&mut l, 16, &[r(106, 4), r(106, 5)]);
    add(&mut l, r(211, 10), 6);
    add_many(&mut l, 14, &[r(213, 15)]);
    add_many(
        &mut l,
        16,
        &[
            r(502, 3),
            r(502, 4),
            r(502, 5),
            r(502, 6),
            r(502, 7),
            r(502, 8),
            r(502, 9),
            r(502, 10),
            r(502, 21),
            r(502, 22),
            r(502, 29),
            r(502, 30),
        ],
    );
    add_many(&mut l, 10, &[r(501, 18), r(501, 21), r(501, 23), r(501, 26), r(501, 27), r(501, 28), r(501, 29)]);
    add(&mut l, r(105, 5), 4);
    add(&mut l, r(105, 10), 4);
    add_dead_sea_life(&mut l, 2);
    l
}
fn cold_pool() -> Vec<Rec> {
    let mut l = Vec::new();
    add_common_water(&mut l);
    add(&mut l, r(106, 6), 14);
    add_many(&mut l, 10, &[r(206, 0), r(206, 1), r(206, 3), r(206, 4), r(206, 5), r(206, 6)]);
    add_many(&mut l, 8, &[r(105, 5), r(105, 6), r(105, 7), r(105, 8), r(105, 9), r(105, 10)]);
    add_many(&mut l, 7, &[r(206, 29), r(206, 30), r(206, 31), r(206, 32)]);
    add_many(&mut l, 5, &[r(211, 10), r(253, 24), r(502, 4), r(502, 5), r(502, 6), r(502, 11)]);
    add_many(&mut l, 3, &[r(206, 0), r(206, 1), r(206, 29), r(206, 30), r(206, 31), r(206, 32)]);
    add_dead_sea_life(&mut l, 4);
    l
}
fn desert_pool() -> Vec<Rec> {
    let mut l = Vec::new();
    add_common_water(&mut l);
    add(&mut l, r(211, 10), 6);
    add_many(&mut l, 8, &[r(105, 3), r(105, 4), r(105, 9)]);
    add_many(&mut l, 4, &[r(502, 4), r(502, 5), r(502, 6), r(502, 11)]);
    add(&mut l, r(305, 1), 4);
    l
}

/// The biomes that own a pool, in DECORATION_POOLS' order.
pub const POOL_BIOMES: [u32; 6] = [wb::OPEN_OCEAN, wb::TROPICAL, wb::TEMPERATE, wb::SWAMP, wb::COLD, wb::DESERT];

/// PoolForBiome: the biome's pool, the open ocean's for any other.
pub fn pool_for_biome(biome: u32) -> &'static [Rec] {
    static POOLS: OnceLock<[Vec<Rec>; 6]> = OnceLock::new();
    let p = POOLS.get_or_init(|| {
        [open_ocean_pool(), tropical_pool(), temperate_pool(), swamp_pool(), cold_pool(), desert_pool()]
    });
    &p[POOL_BIOMES.iter().position(|&b| b == biome).unwrap_or(0)]
}

/// Unity.Mathematics.Random (umRandom.js UMRandom), the draws the placement makes.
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
}

/// seededUnityRandom: the stand-in for UnityEngine.Random after Random.InitState(seed) (a zero seed, which the
/// xorshift cannot take, becomes a fixed one). An int range's max is exclusive.
pub struct SeededRandom(UmRandom);

impl SeededRandom {
    pub fn new(seed: i32) -> Self {
        let s = seed as u32;
        SeededRandom(UmRandom::new(if s == 0 { 0x6e624eb7 } else { s }))
    }
    /// range(min, maxExclusive): min when the range is empty.
    pub fn range(&mut self, min: i32, max_exclusive: i32) -> i32 {
        if max_exclusive <= min {
            return min;
        }
        ((self.0.next_state() as u64 * (max_exclusive - min) as u64) >> 32) as i32 + min
    }
    /// value(): a float in [0, 1).
    pub fn value(&mut self) -> f64 {
        (f32::from_bits(0x3f800000 | (self.0.next_state() >> 9)) - 1.0) as f64
    }
}

/// PickRecord: a uniform draw from the climate's biome's pool.
pub fn pick_record(climate_index: i32, rng: &mut SeededRandom) -> Rec {
    let pool = pool_for_biome(climate_to_biome(climate_index));
    pool[rng.range(0, pool.len() as i32) as usize]
}

/// Archive 106 animates at 5 frames a second, nothing else does.
pub const TEXTURE_106_FPS: u32 = 5;
pub fn frames_per_second_of(archive: u32) -> u32 {
    if archive == 106 {
        TEXTURE_106_FPS
    } else {
        0
    }
}
/// UsesArchiveAnimation: archive 106, records 2 to 6.
pub fn uses_archive_animation(rec: Rec) -> bool {
    rec.archive == 106 && (2..=6).contains(&rec.record)
}

pub const MAX_DECORATIONS_PER_TILE_HARD_CAP: i32 = 2304;
pub const SAMPLE_STRIDE: usize = 3;
pub const MINIMUM_DECORATION_SPACING: f64 = 5.0;
pub const MINIMUM_SEAFLOOR_DEPTH: f64 = 8.0;
pub const DECORATION_SEAFLOOR_CLEARANCE: f64 = 0.25;
pub const ANIMATED_DECORATION_SEAFLOOR_CLEARANCE: f64 = 0.75;
pub const SURFACE_DECORATION_CLEARANCE: f64 = 0.5;
pub const MAX_DECORATION_SLOPE_DEGREES: f64 = 35.0;
pub const DECORATION_SCALE_MIN: f64 = 0.7;
pub const DECORATION_SCALE_MAX: f64 = 1.2;
/// Archive 106's height where the record has none, in metres (72 native units), as a float.
pub const BUBBLE_FALLBACK_VISUAL_HEIGHT: f64 = 1.8000001_f32 as f64;

/// GetSeafloorClearance.
pub fn seafloor_clearance(rec: Rec) -> f64 {
    if uses_archive_animation(rec) {
        ANIMATED_DECORATION_SEAFLOOR_CLEARANCE
    } else {
        DECORATION_SEAFLOOR_CLEARANCE
    }
}

/// TileDecorationSeed (and GetSpacingCellKey): (x * 73856093) ^ (y * 19349663) in int32.
pub fn tile_decoration_seed(x: i32, y: i32) -> i32 {
    x.wrapping_mul(73856093) ^ y.wrapping_mul(19349663)
}
pub fn spacing_cell_key(x: i32, z: i32) -> i32 {
    tile_decoration_seed(x, z)
}

/// RollDecorationPasses: the frequency's whole passes, and its fraction as a chance of one more.
pub fn roll_decoration_passes(frequency: f64, rng: &mut SeededRandom) -> i64 {
    let num = frequency.max(0.0);
    let n = num.floor();
    if rng.value() < f32r(num - n) {
        n as i64 + 1
    } else {
        n as i64
    }
}

/// DecorationPassesForBiome: the open ocean 1.35x the passes, the desert 0.55x (rounded up).
pub fn decoration_passes_for_biome(passes: i64, climate_index: i32) -> i64 {
    if passes <= 0 {
        return 0;
    }
    let k = match climate_to_biome(climate_index) {
        wb::OPEN_OCEAN => 1.35f32,
        wb::DESERT => 0.55f32,
        _ => return passes,
    };
    f32r(passes as f64 * k as f64).ceil() as i64
}

/// The spacing grid: placed decorations' (x, z) by their 5 m cell.
pub type SpacingGrid = HashMap<i32, Vec<[f64; 2]>>;

/// CanPlaceDecoration: 5 m clear of every placed decoration (the 3 x 3 cells around); a yes records it.
pub fn can_place_decoration(local: [f64; 3], grid: &mut SpacingGrid) -> bool {
    let cx = (local[0] / MINIMUM_DECORATION_SPACING).floor() as i32;
    let cz = (local[2] / MINIMUM_DECORATION_SPACING).floor() as i32;
    let min_sq = MINIMUM_DECORATION_SPACING * MINIMUM_DECORATION_SPACING;
    let (x, z) = (local[0], local[2]);
    for i in -1..=1 {
        for j in -1..=1 {
            let Some(cell) = grid.get(&spacing_cell_key(cx + j, cz + i)) else { continue };
            if cell.iter().any(|p| (p[0] - x) * (p[0] - x) + (p[1] - z) * (p[1] - z) < min_sq) {
                return false;
            }
        }
    }
    grid.entry(spacing_cell_key(cx, cz)).or_default().push([x, z]);
    true
}

/// A record's billboard height (m), for [`authored_visual_height`].
pub type SizeOf<'a> = &'a dyn Fn(Rec) -> Option<f64>;

/// TryGetAuthoredDecorationVisualHeight: the record's scaled billboard height (archive 106's 1.8 m where it has
/// none); with a replacement (and not an animated record) the replacement's height when taller; 0 when unreadable.
/// The JS's sizes are `{w, h}`: only the height is read, so the closures answer it.
pub fn authored_visual_height(rec: Rec, scaled_size: SizeOf, replacement_size: Option<SizeOf>) -> f64 {
    let mut h = 0.0;
    match scaled_size(rec) {
        Some(s) if s > 0.0 => h = f32r(s),
        _ if rec.archive == 106 => h = BUBBLE_FALLBACK_VISUAL_HEIGHT,
        _ => {}
    }
    if !uses_archive_animation(rec) {
        if let Some(b) = replacement_size.and_then(|f| f(rec)).filter(|&b| b > 0.0) {
            h = f64::max(h, f32r(b));
        }
    }
    h
}

/// A placed decoration: its flat and its pixel-local position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub rec: Rec,
    pub local: [f64; 3],
}

/// A placement's inputs (generateBillboardPositions' and buildDecorationPositions').
pub struct Placement<'a> {
    pub map_data: &'a MapData<'a>,
    pub floor: Option<&'a FloorHeights>,
    pub climate_index: i32,
    /// The record's authored height (0: never placed).
    pub visual_height: &'a dyn Fn(Rec) -> f64,
}

/// GenerateBillboardPositions: one pass over the pixel's heightmap.
pub fn generate_billboard_positions(
    a: &Placement,
    positions: &mut Vec<Placed>,
    grid: &mut SpacingGrid,
    rng: &mut SeededRandom,
) {
    let ocean = dw_ocean_local_y();
    let threshold = dw_water_threshold();
    let len = HEIGHTMAP_DIMENSION;
    let size = f32r(crate::seafloor::TILE_WORLD_SIZE);
    for i in (0..len - 1).step_by(SAMPLE_STRIDE) {
        for j in (0..len - 1).step_by(SAMPLE_STRIDE) {
            let num3 = i + rng.range(0, 3) as usize;
            let num4 = j + rng.range(0, 3) as usize;
            if num3 >= len || num4 >= len || a.map_data.height(num3, num4) > threshold {
                continue;
            }
            let lx = f32r(f32r(num4 as f64 / (len - 1) as f64) * size);
            let lz = f32r(f32r(num3 as f64 / (len - 1) as f64) * size);
            let Some((local_y, slope)) = a.floor.and_then(|f| sample_mesh_local_y_and_slope(f, lx, lz)) else {
                continue;
            };
            if ocean - local_y < MINIMUM_SEAFLOOR_DEPTH || slope > MAX_DECORATION_SLOPE_DEGREES {
                continue;
            }
            let rec = pick_record(a.climate_index, rng);
            // the authored height at the largest a replacement may draw
            let authored = (a.visual_height)(rec);
            if authored.is_nan() || authored <= 0.0 {
                continue;
            }
            let vh = f32r(authored * DECORATION_SCALE_MAX.max(0.01));
            let y = f32r(local_y + seafloor_clearance(rec));
            if y >= ocean || f32r(y + vh) > f32r(ocean - SURFACE_DECORATION_CLEARANCE) {
                continue;
            }
            let local = [lx, y, lz];
            if can_place_decoration(local, grid) {
                positions.push(Placed { rec, local });
            }
        }
    }
}

/// BuildDecorationPositions: the biome's passes until the cap (checked after each pass).
pub fn build_decoration_positions(a: &Placement, passes: i64, cap: i32, rng: &mut SeededRandom) -> Vec<Placed> {
    let mut positions = Vec::new();
    let mut grid = SpacingGrid::new();
    for _ in 0..decoration_passes_for_biome(passes, a.climate_index) {
        generate_billboard_positions(a, &mut positions, &mut grid, rng);
        if positions.len() as i64 >= cap as i64 {
            break;
        }
    }
    positions
}

/// TrimDecorationPositions: past the cap, a Fisher-Yates shuffle from the end, then cut.
pub fn trim_decoration_positions(positions: &mut Vec<Placed>, cap: i32, rng: &mut SeededRandom) {
    let cap = cap.max(0) as usize;
    if positions.len() <= cap {
        return;
    }
    for i in (1..positions.len()).rev() {
        let k = rng.range(0, i as i32 + 1) as usize;
        positions.swap(i, k);
    }
    positions.truncate(cap);
}

/// The JS's `v | 0`.
fn to_int32(v: f64) -> i32 {
    if v.is_finite() {
        v.trunc().rem_euclid(4294967296.0) as u32 as i32
    } else {
        0
    }
}

/// GetDecorationCap: the setting, 1..2304.
pub fn decoration_cap(max_per_tile: f64) -> i32 {
    to_int32(max_per_tile).clamp(1, MAX_DECORATIONS_PER_TILE_HARD_CAP)
}
/// GetPopulateRadius: the setting, 1..3.
pub fn populate_radius(radius: f64) -> i32 {
    to_int32(radius).clamp(1, 3)
}

/// PopulateTile's placement: the pixel's own stream, the passes rolled, the positions built and trimmed. None when
/// the roll gave no pass; otherwise the positions (maybe none).
pub fn place_tile_decorations(
    map_pixel_x: i32,
    map_pixel_y: i32,
    a: &Placement,
    frequency: f64,
    cap: i32,
) -> Option<Vec<Placed>> {
    let mut rng = SeededRandom::new(tile_decoration_seed(map_pixel_x, map_pixel_y));
    let passes = roll_decoration_passes(frequency, &mut rng);
    if passes <= 0 {
        return None;
    }
    let mut positions = build_decoration_positions(a, passes, cap, &mut rng);
    if !positions.is_empty() {
        trim_decoration_positions(&mut positions, cap, &mut rng);
    }
    Some(positions)
}

/// IsTransparentPadding: alpha under 16, or a near-black texel (every channel 12 or less).
pub fn is_transparent_padding(data: &[u8], i: usize) -> bool {
    data[i + 3] < 16 || (data[i] <= 12 && data[i + 1] <= 12 && data[i + 2] <= 12)
}

/// ClearEdgeBlackPixels: a flood from the four edges through the padding (4-neighbours); every texel it reaches is
/// made fully transparent. `data` is RGBA, row by row. True when a texel changed.
pub fn clear_edge_black_pixels(width: usize, height: usize, data: &mut [u8]) -> bool {
    if width == 0 || height == 0 {
        return false;
    }
    let mut queued = vec![false; width * height];
    let mut queue: Vec<usize> = Vec::with_capacity(width * height);
    let enqueue = |x: usize, y: usize, queued: &mut Vec<bool>, queue: &mut Vec<usize>, data: &[u8]| {
        let n = y * width + x;
        if !queued[n] && is_transparent_padding(data, n * 4) {
            queued[n] = true;
            queue.push(n);
        }
    };
    for i in 0..width {
        enqueue(i, 0, &mut queued, &mut queue, data);
        enqueue(i, height - 1, &mut queued, &mut queue, data);
    }
    for j in 1..height.saturating_sub(1) {
        enqueue(0, j, &mut queued, &mut queue, data);
        enqueue(width - 1, j, &mut queued, &mut queue, data);
    }
    let mut changed = false;
    let mut head = 0;
    while head < queue.len() {
        let n = queue[head];
        head += 1;
        if data[n * 4 + 3] != 0 {
            data[n * 4 + 3] = 0;
            changed = true;
        }
        let (x, y) = (n % width, n / width);
        if x > 0 {
            enqueue(x - 1, y, &mut queued, &mut queue, data);
        }
        if x + 1 < width {
            enqueue(x + 1, y, &mut queued, &mut queue, data);
        }
        if y > 0 {
            enqueue(x, y - 1, &mut queued, &mut queue, data);
        }
        if y + 1 < height {
            enqueue(x, y + 1, &mut queued, &mut queue, data);
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_flood_clears_the_outline_black_but_not_the_inside() {
        // 3 x 3: black all round, a lit centre
        let mut d = [0u8, 0, 0, 255].repeat(9);
        d[16..20].copy_from_slice(&[200, 200, 200, 255]);
        assert!(clear_edge_black_pixels(3, 3, &mut d));
        assert!((0..9).filter(|&i| i != 4).all(|i| d[i * 4 + 3] == 0));
        assert_eq!(d[19], 255);
    }
}
