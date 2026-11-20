//! Deep Waters' seafloor over one streamed pixel, ported from src/world/deepWater: the depth under the sea at a point
//! (src/world/deepWater/deepBathymetry.js), the heightmap and tilemap tests the carve reads (src/world/deepWater/deepWaterClassification.js), and the hole
//! mask, the 65 x 65 floor mesh with its edge skirts, and the floor's height at a point (src/world/deepWater/deepWaterFloor.js).
//!
//! Everything is pixel-local: x east, z north, metres from the pixel's south-west corner. The distance field, the
//! climate blend and the bake's masks come in through [`FloorTile`] (DeepWaterTileData and the DeepWatersBake); they
//! are not built here.

use crate::sampler::{
    perlin_noise, HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_OCEAN_ELEVATION, STREAMING_TERRAIN_SCALE,
};
use crate::tiles::WORLD_MAP_TILE_DIM;
pub(crate) use dfo_js::round as js_round;

pub(crate) fn f32r(x: f64) -> f64 {
    x as f32 as f64
}
pub(crate) fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}
fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}
fn clamp_int(v: f64, lo: f64, hi: f64) -> usize {
    clamp(v, lo, hi) as usize
}
/// Mathf.Lerp: t clamped.
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * clamp01(t)
}
/// Mathf.SmoothStep.
fn smooth_step(from: f64, to: f64, t: f64) -> f64 {
    let t = clamp01(t);
    let t = -2.0 * t * t * t + 3.0 * t * t;
    to * t + from * (1.0 - t)
}
/// src/systems/mathf.js roundToInt (Mathf.RoundToInt): a half to even.
pub(crate) fn round_to_int(v: f64) -> f64 {
    let f = v.floor();
    if v - f != 0.5 {
        js_round(v)
    } else if f % 2.0 == 0.0 {
        f
    } else {
        f + 1.0
    }
}

// ── src/world/deepWater/deepBathymetry.js ─────────────────────────────────────────────────────────────────────────────────────────────

pub const SHELF_MIN_DEPTH: f64 = 2.7;
pub const SHELF_BREAK_DISTANCE: f64 = 360.0;
pub const SHELF_RAMP_METERS: f64 = 2700.0;
pub const MAX_ABSOLUTE_DEPTH: f64 = 250.0;

/// ClimateBaseDepth: the plain's depth off each climate's coast.
pub fn climate_base_depth(climate_index: i32) -> f64 {
    match climate_index {
        223 => 210.0,
        229 => 175.0,
        227 => 150.0,
        228 => 28.0,
        231 | 232 => 165.0,
        230 | 226 => 185.0,
        224 | 225 => 90.0,
        _ => 210.0,
    }
}

/// ClimateBandSignal: the floor's colour band per climate.
pub fn climate_band_signal(climate_index: i32) -> f64 {
    match climate_index {
        223 => 1.0,
        229 => 0.7,
        227 => 0.55,
        228 => 0.15,
        231 => 0.6,
        232 => 0.45,
        230 | 226 => 0.65,
        224 | 225 => 0.3,
        _ => 0.8,
    }
}

/// DepthBand01.
pub fn depth_band01(depth_meters: f64) -> f64 {
    clamp01(depth_meters / MAX_ABSOLUTE_DEPTH)
}

/// ResolveUserMaxDepth: the Water Depth setting clamped 1..250, or 250 with none.
pub fn resolve_user_max_depth(water_depth: Option<f64>) -> f64 {
    water_depth.map_or(MAX_ABSOLUTE_DEPTH, |d| clamp(d, 1.0, MAX_ABSOLUTE_DEPTH))
}

fn smooth01(v: f64) -> f64 {
    v * v * (3.0 - 2.0 * v)
}

fn minimum_navigable_depth(distance: f64, user_max: f64) -> f64 {
    let num = SHELF_MIN_DEPTH.min(user_max * 0.4);
    let num2 = (11.2f64).min(user_max);
    if num2 <= num {
        return num;
    }
    lerp(num, num2, smooth01(clamp01(distance / 128.0)))
}

fn near_shore_relief01(distance: f64) -> f64 {
    smooth01(clamp01(distance / 180.0))
}

fn safety_floor_relief(x: f64, z: f64, distance: f64, user_max: f64) -> f64 {
    let num = clamp01(distance / 128.0);
    if num <= 0.0 {
        return 0.0;
    }
    let num3 = (8.0f64).min(user_max * 0.12) * smooth01(num);
    let num4 = signed_perlin(x, z, 150.0, -1700.0, 3100.0) * 0.5 + 0.5;
    num3 * num4
}

fn deep_ocean01(distance: f64) -> f64 {
    smooth01(clamp01((distance - SHELF_BREAK_DISTANCE) / (1.0f64).max(2340.0)))
}

fn deep_plain_headroom(climate_base: f64, user_max: f64, minimum: f64, scale: f64, deep: f64) -> f64 {
    if scale <= 0.0 || deep <= 0.0 {
        return climate_base;
    }
    let num = (42.0f64).min(user_max * 0.28) * deep;
    let num2 = minimum.max(user_max - num);
    climate_base.min(num2 / scale)
}

fn abyssal_relief(x: f64, z: f64, deep: f64) -> f64 {
    if deep <= 0.0 {
        return 0.0;
    }
    let num = signed_perlin(x, z, 680.0, -6100.0, 2700.0) * 12.0;
    let num2 = signed_perlin(x, z, 115.0, 4200.0, -5100.0) * 5.5;
    (num + num2) * deep
}

fn peak_lift_capacity(feature_base: f64, minimum_raw: f64, fraction: f64) -> f64 {
    (0.0f64).max(feature_base - minimum_raw) * clamp01(fraction)
}

fn shelf_depth(climate_base: f64, distance: f64) -> f64 {
    if distance <= 0.0 {
        return SHELF_MIN_DEPTH;
    }
    if distance >= SHELF_RAMP_METERS {
        return climate_base;
    }
    let num = distance / SHELF_RAMP_METERS;
    lerp(SHELF_MIN_DEPTH, climate_base, 0.3 * num + 0.7 * smooth01(num))
}

fn ravine_addition(x: f64, z: f64, distance: f64) -> f64 {
    if distance < 1500.0 {
        return 0.0;
    }
    let num = perlin01(x, z, 1300.0, 9000.0, 9000.0);
    if num < 0.66 {
        return 0.0;
    }
    smooth01((num - 0.66) / 0.33999997) * 110.0
}

fn seamount_profile(x: f64, z: f64, distance: f64) -> f64 {
    if distance < 1500.0 {
        return 0.0;
    }
    let num = perlin01(x, z, 2500.0, -8400.0, 6700.0);
    if num < 0.62 {
        return 0.0;
    }
    clamp01(smooth01((num - 0.62) / 0.38))
}

fn volcanic_cone_profile(x: f64, z: f64, distance: f64) -> f64 {
    if distance < 1800.0 {
        return 0.0;
    }
    let num = perlin01(x, z, 1800.0, 1800.0, -9600.0);
    if num < 0.7 {
        return 0.0;
    }
    let num2 = (num - 0.7) / 0.3;
    clamp01(num2 * clamp01(num2).sqrt())
}

fn perlin01(x: f64, z: f64, period: f64, seed_x: f64, seed_z: f64) -> f64 {
    let num = 1.0 / (0.0001f64).max(period);
    perlin_noise((x + seed_x) * num, (z + seed_z) * num)
}

fn signed_perlin(x: f64, z: f64, period: f64, seed_x: f64, seed_z: f64) -> f64 {
    perlin01(x, z, period, seed_x, seed_z) * 2.0 - 1.0
}

/// SampleDepthMeters: the depth under the sea's surface at map-global noise coordinates `(x, z)`, off a blended
/// climate base depth, at the bake's distance to the coast.
pub fn sample_depth_meters(x: f64, z: f64, base_depth: f64, distance: f64, water_depth: Option<f64>) -> f64 {
    let num = resolve_user_max_depth(water_depth);
    let num2 = minimum_navigable_depth(distance, num);
    let num3 = num / 200.0;
    let num4 = deep_ocean01(distance);
    let climate_base = deep_plain_headroom(base_depth, num, num2, num3, num4);
    let num5 = shelf_depth(climate_base, distance);
    let num6 = near_shore_relief01(distance);
    let num7 = signed_perlin(x, z, 4200.0, 1000.0, -7000.0);
    let num8 = lerp(1.0, 0.55, num4);
    let num9 = num5 + num7 * 0.3 * num8 * num5;
    let num10 = signed_perlin(x, z, 330.0, -3300.0, 4400.0) * 24.0 * num6;
    let num11 = signed_perlin(x, z, 80.0, 5500.0, -2200.0) * 6.0 * num6;
    let num12 = abyssal_relief(x, z, num4);
    let num13 = ravine_addition(x, z, distance);
    let num14 = num9 + num10 + num11 + num12 + num13;
    let minimum_raw = num2 / (0.0001f64).max(num3);
    let num15 = seamount_profile(x, z, distance) * (0.0f64).max(peak_lift_capacity(num14, minimum_raw, 0.82));
    let num16 = volcanic_cone_profile(x, z, distance) * (0.0f64).max(peak_lift_capacity(num14, minimum_raw, 0.88));
    let num17 = (num14 - num15 - num16) * num3;
    let num18 = safety_floor_relief(x, z, distance, num);
    clamp(num17.max(num2 + num18), num2, num)
}

// ── src/world/deepWater/deepWaterClassification.js ────────────────────────────────────────────────────────────────────────────────────

/// TryGetWaterThreshold: OceanElevation / MaxTerrainHeight + 1e-5, float.
pub fn dw_water_threshold() -> f64 {
    f32r(f32r(SCALED_OCEAN_ELEVATION / MAX_TERRAIN_HEIGHT) + f32r(1e-5))
}
/// TryGetCarveWaterThreshold: (OceanElevation + 0.25) / MaxTerrainHeight, float.
pub fn dw_carve_threshold() -> f64 {
    f32r(f32r(SCALED_OCEAN_ELEVATION + 0.25) / MAX_TERRAIN_HEIGHT)
}
/// OceanElevation / MaxTerrainHeight, the float.
pub fn ocean_threshold() -> f64 {
    f32r(SCALED_OCEAN_ELEVATION / MAX_TERRAIN_HEIGHT)
}

/// The pixel's heights (129 x 129, `samples[b * 129 + a]`) and raw tilemap (128 x 128, `tilemap[b * 128 + a]`).
#[derive(Clone, Copy, Debug)]
pub struct MapData<'a> {
    pub samples: Option<&'a [f32]>,
    pub tilemap: Option<&'a [u8]>,
}

const H_LEN: usize = HEIGHTMAP_DIMENSION;
const T_LEN: usize = WORLD_MAP_TILE_DIM;

impl MapData<'_> {
    /// heightmapSamples[a, b].
    pub fn height(&self, a: usize, b: usize) -> f64 {
        self.samples.expect("heights")[b * H_LEN + a] as f64
    }
    /// tilemapSamples[a, b], DFU's 0xFF restored to 0.
    pub fn tile(&self, a: usize, b: usize) -> u8 {
        match self.tilemap.expect("tilemap")[b * T_LEN + a] {
            0xff => 0,
            t => t,
        }
    }
}

/// TileValueContainsWater: records 0, 5, 6, 7 and 48.
pub fn tile_value_contains_water(tile: u8) -> bool {
    matches!(tile & 0x3f, 0 | 5 | 6 | 7 | 48)
}

fn frac_index(frac: f64, n: usize) -> usize {
    clamp_int(f32r(clamp01(f32r(frac)) * n as f64).floor(), 0.0, (n - 1) as f64)
}

/// HeightmapPointBelowThreshold.
pub fn heightmap_point_below_threshold(m: &MapData, frac_x: f64, frac_z: f64, threshold: f64) -> bool {
    if m.samples.is_none() {
        return false;
    }
    let top = (H_LEN - 1) as f64;
    let num = clamp_int(round_to_int(f32r(clamp01(f32r(frac_x)) * top)), 0.0, top);
    let num2 = clamp_int(round_to_int(f32r(clamp01(f32r(frac_z)) * top)), 0.0, top);
    m.height(num2, num) <= threshold
}

/// IsLocalPointWater: a water tile at the carve threshold, or the heights under it.
pub fn is_local_point_water(m: &MapData, frac_x: f64, frac_z: f64) -> bool {
    let t = dw_carve_threshold();
    if m.tilemap.is_some() {
        let (num, num2) = (frac_index(frac_x, T_LEN), frac_index(frac_z, T_LEN));
        if tile_value_contains_water(m.tile(num2, num))
            && (m.samples.is_none() || heightmap_point_below_threshold(m, frac_x, frac_z, t))
        {
            return true;
        }
    }
    heightmap_point_below_threshold(m, frac_x, frac_z, t)
}

/// IsLocalPointPureWaterTile.
pub fn is_local_point_pure_water_tile(m: &MapData, frac_x: f64, frac_z: f64) -> bool {
    if m.tilemap.is_none() {
        return false;
    }
    let (num, num2) = (frac_index(frac_x, T_LEN), frac_index(frac_z, T_LEN));
    m.tile(num2, num) & 0x3f == 0
}

// ── src/world/deepWater/deepWaterFloor.js ─────────────────────────────────────────────────────────────────────────────────────────────

pub const TILE_WORLD_SIZE: f64 = 819.2;
pub const VERTEX_GRID_SIZE: usize = 65;
pub const HOLES_RESOLUTION: usize = 128;
pub const SHORE_TERRAIN_FIT_METERS: f64 = 180.0;
const WALL_MINIMUM_DROP: f64 = 0.25;
const SHORE_WALL_SURFACE_INSET: f64 = 0.15;
const SHORE_WALL_BOTTOM_OVERLAP: f64 = 0.1;
const SHORE_WALL_TOP_TEXTURE_STRENGTH: f64 = 0.35;
const SKIRT_SLOPE_TANGENT: f64 = 0.6;
const BOUNDARY_SKIRT_MIN_WIDTH: f64 = 2.0;
const BOUNDARY_SKIRT_MAX_WIDTH: f64 = 8.0;
const FLOOR_SURFACE_CLEARANCE: f64 = 0.05;

/// DW_TERRAIN_HEIGHT (terrainData.size.y) and DW_OCEAN_LOCAL_Y (the sea's local height), src/world/deepWater/deepWatersPixel.js.
pub const DW_TERRAIN_HEIGHT: f64 = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
pub fn dw_ocean_local_y() -> f64 {
    f32r(ocean_threshold() * DW_TERRAIN_HEIGHT)
}

/// What the floor reads off the pixel's DeepWaterTileData and the DeepWatersBake.
pub trait FloorTile {
    fn map_pixel(&self) -> (i32, i32);
    fn uses_local_water_fallback(&self) -> bool;
    /// getDistanceToEdgeMeters.
    fn distance_to_edge_meters(&self, lx: f64, lz: f64) -> f64;
    /// getBlendedClimate: (baseDepth, band).
    fn blended_climate(&self, lx: f64, lz: f64) -> (f64, f64);
    /// getNoiseWorldCoords.
    fn noise_world_coords(&self, lx: f64, lz: f64) -> (f64, f64);
    /// isCarvedWater, by fractions of the pixel.
    fn is_carved_water(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> bool;
    /// isCarvedWaterLocal, by local metres.
    fn is_carved_water_local(&self, lx: f64, lz: f64) -> bool;
    /// The bake's isWaterAt.
    fn bake_is_water_at(&self, px: i32, py: i32, frac_x: f64, frac_z: f64) -> bool;
}

/// ComputeHoleMask: `holes[z * 128 + x]`, 1 where the ground stays and 0 where it is carved, and whether any is.
pub fn compute_hole_mask(m: &MapData, tile: &impl FloorTile) -> Option<(Vec<u8>, bool)> {
    m.samples?;
    let n = HOLES_RESOLUTION;
    let mut holes = vec![1u8; n * n];
    let mut any = false;
    let flag = !tile.uses_local_water_fallback();
    let num2 = f32r(1.0 / n as f64);
    let lim = f32r(ocean_threshold() + f32r(1e-5));
    let (px, py) = tile.map_pixel();
    for i in 0..n {
        let frac_z = f32r(f32r(i as f64 + 0.5) * num2);
        for j in 0..n {
            let frac_x = f32r(f32r(j as f64 + 0.5) * num2);
            let flag2 = !flag
                && is_local_point_pure_water_tile(m, frac_x, frac_z)
                && tile.bake_is_water_at(px, py, frac_x, frac_z);
            let low = m.height(i, j) <= lim
                && m.height(i, j + 1) <= lim
                && m.height(i + 1, j) <= lim
                && m.height(i + 1, j + 1) <= lim;
            if is_local_point_water(m, frac_x, frac_z)
                && (low || flag2)
                && (!flag || tile.is_carved_water(px, py, frac_x, frac_z))
            {
                holes[i * n + j] = 0;
                any = true;
            }
        }
    }
    Some((holes, any))
}

/// IsFloorQuadWater: a floor quad covers 2 x 2 hole cells and is drawn when any is carved.
pub fn is_floor_quad_water(holes: Option<&[u8]>, quad_x: usize, quad_z: usize, quad_res: usize) -> bool {
    let Some(holes) = holes else { return true };
    if quad_res == 0 {
        return true;
    }
    let (len, r) = (HOLES_RESOLUTION as f64, quad_res as f64);
    let top = len - 1.0;
    let (num, num2) = (f32r(quad_x as f64 / r), f32r((quad_x + 1) as f64 / r));
    let (num3, num4) = (f32r(quad_z as f64 / r), f32r((quad_z + 1) as f64 / r));
    let num5 = clamp_int(f32r(num * len).floor(), 0.0, top);
    let num6 = clamp_int(f32r(num2 * len).ceil() - 1.0, 0.0, top);
    let num7 = clamp_int(f32r(num3 * len).floor(), 0.0, top);
    let num8 = clamp_int(f32r(num4 * len).ceil() - 1.0, 0.0, top);
    (num7..=num8).any(|i| (num5..=num6).any(|j| holes[i * HOLES_RESOLUTION + j] == 0))
}

/// CreateVertexColor: (sqrt of the depth band, the climate band, the shore distance over 360 m, the texture's
/// strength).
pub fn create_vertex_color(depth: f64, climate_band: f64, distance: f64, strength: f64) -> [f64; 4] {
    [depth_band01(depth).sqrt(), climate_band, clamp01(distance / 360.0), clamp01(strength)]
}

/// The floor's heights at its 65 x 65 vertices and which of its quads it draws, for [`sample_mesh_local_y`].
#[derive(Clone, Debug, Default)]
pub struct FloorHeights {
    pub vertex_local_y: Vec<f32>,
    pub floor_quad_water: Vec<u8>,
}

/// DeepWaterFloorMesh.Build's answer.
#[derive(Clone, Debug, Default)]
pub struct FloorMesh {
    pub positions: Vec<f32>,
    pub colors: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    /// The floor grid's own indices come first; the skirts' after.
    pub floor_grid_index_count: usize,
    pub heights: FloorHeights,
    pub terrain_height: f64,
}

/// A streamed pixel's vanilla height at a local point (past this pixel's edge, the neighbour's), or None.
pub type NearbyLocalY<'a> = &'a dyn Fn(f64, f64) -> Option<f64>;

struct Floor<'a, T: FloorTile> {
    m: &'a MapData<'a>,
    tile: &'a T,
    ocean_local_y: f64,
    water_depth: Option<f64>,
    nearby: Option<NearbyLocalY<'a>>,
}

struct Seabed {
    y: f64,
    distance: f64,
    band: f64,
}

impl<T: FloorTile> Floor<'_, T> {
    fn vanilla_local_y(&self, frac_x: f64, frac_z: f64) -> f64 {
        let ot = ocean_threshold();
        if self.m.samples.is_none() || ot <= 1e-6 {
            return self.ocean_local_y;
        }
        let top = (H_LEN - 1) as f64;
        let n = clamp01(frac_z) * top;
        let n2 = clamp01(frac_x) * top;
        let n3 = clamp_int(n.floor(), 0.0, top - 1.0);
        let n4 = clamp_int(n2.floor(), 0.0, top - 1.0);
        let (n5, n6) = (n - n3 as f64, n2 - n4 as f64);
        let m = self.m;
        let n7 = lerp(m.height(n3, n4), m.height(n3, n4 + 1), n6);
        let n8 = lerp(m.height(n3 + 1, n4), m.height(n3 + 1, n4 + 1), n6);
        (lerp(n7, n8, n5) / ot) * self.ocean_local_y
    }

    /// SampleNearbyVanillaLocalY: the highest of four points a metre out, where a terrain is streamed there.
    fn nearby_vanilla_local_y(&self, lx: f64, lz: f64, fallback: f64) -> f64 {
        let mut best = fallback;
        if let Some(f) = self.nearby {
            for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                if let Some(y) = f(lx + dx, lz + dz) {
                    if y > best {
                        best = y;
                    }
                }
            }
        }
        best
    }

    fn fit_to_shore(&self, local_y: f64, lx: f64, lz: f64, shore: f64) -> f64 {
        if shore >= SHORE_TERRAIN_FIT_METERS {
            return local_y;
        }
        let mut n = self.vanilla_local_y(lx / TILE_WORLD_SIZE, lz / TILE_WORLD_SIZE);
        n = n.max(self.nearby_vanilla_local_y(lx, lz, n));
        let n2 = (self.ocean_local_y - FLOOR_SURFACE_CLEARANCE).min(n - FLOOR_SURFACE_CLEARANCE).max(local_y);
        let n3 = 1.0 - smooth_step(0.0, 1.0, clamp01(shore / SHORE_TERRAIN_FIT_METERS));
        lerp(local_y, n2, n3)
    }

    fn seabed(&self, lx: f64, lz: f64) -> Seabed {
        let distance = self.tile.distance_to_edge_meters(lx, lz);
        let (base, band) = self.tile.blended_climate(lx, lz);
        let (nx, nz) = self.tile.noise_world_coords(lx, lz);
        let depth = sample_depth_meters(nx, nz, base, distance, self.water_depth);
        Seabed { y: self.fit_to_shore(self.ocean_local_y - depth, lx, lz, distance), distance, band }
    }
}

/// DeepWaterFloorMesh.Build: the floor grid at the bathymetry's depth (fitted up to the shore within 180 m, never
/// above 5 cm under the surface), a quad where any of its four cells is carved, and the skirts along the pixel's
/// edge where the carve stops at it.
pub fn build_floor_mesh(
    m: &MapData,
    tile: &impl FloorTile,
    holes: Option<&[u8]>,
    ocean_local_y: f64,
    terrain_height: f64,
    water_depth: Option<f64>,
    nearby: Option<NearbyLocalY>,
) -> FloorMesh {
    let f = Floor { m, tile, ocean_local_y, water_depth, nearby };
    let n2 = VERTEX_GRID_SIZE;
    let step = TILE_WORLD_SIZE / (n2 - 1) as f64;
    let (mut positions, mut colors, mut uvs, mut indices) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut heights =
        FloorHeights { vertex_local_y: vec![0.0; n2 * n2], floor_quad_water: vec![0; (n2 - 1) * (n2 - 1)] };
    for i in 0..n2 {
        let lz = i as f64 * step;
        for j in 0..n2 {
            let lx = j as f64 * step;
            let s = f.seabed(lx, lz);
            let local_y = s.y.min(ocean_local_y - FLOOR_SURFACE_CLEARANCE);
            let depth = (0.0f64).max(ocean_local_y - local_y);
            positions.extend_from_slice(&[lx, local_y, lz]);
            heights.vertex_local_y[i * n2 + j] = local_y as f32;
            colors.extend_from_slice(&create_vertex_color(depth, s.band, s.distance, 1.0));
            uvs.extend_from_slice(&[lx, lz]);
        }
    }
    for k in 0..n2 - 1 {
        for l in 0..n2 - 1 {
            let wet = is_floor_quad_water(holes, l, k, n2 - 1);
            heights.floor_quad_water[k * (n2 - 1) + l] = wet as u8;
            if wet {
                let (a, b) = ((k * n2 + l) as u32, ((k + 1) * n2 + l) as u32);
                indices.extend_from_slice(&[a, b, b + 1, a, b + 1, a + 1]);
            }
        }
    }
    let floor_grid_index_count = indices.len();
    if let Some(holes) = holes {
        hole_edge_walls(&f, holes, &heights, &mut positions, &mut colors, &mut uvs, &mut indices);
    }
    FloorMesh {
        positions: positions.iter().map(|&x| x as f32).collect(),
        colors: colors.iter().map(|&x| x as f32).collect(),
        uvs: uvs.iter().map(|&x| x as f32).collect(),
        indices,
        floor_grid_index_count,
        heights,
        terrain_height,
    }
}

/// AppendHoleEdgeWalls: the skirts along the pixel's edge where the carve stops at it, both faces.
fn hole_edge_walls<T: FloorTile>(
    f: &Floor<T>,
    holes: &[u8],
    floor: &FloorHeights,
    positions: &mut Vec<f64>,
    colors: &mut Vec<f64>,
    uvs: &mut Vec<f64>,
    indices: &mut Vec<u32>,
) {
    let n = HOLES_RESOLUTION;
    let size = TILE_WORLD_SIZE;
    let cell = size / n as f64;
    let across = |x: usize, z: usize, dx: f64, dz: f64| {
        let (lx, lz) = ((x as f64 + 0.5 + dx) * cell, (z as f64 + 0.5 + dz) * cell);
        f.tile.uses_local_water_fallback() || f.tile.is_carved_water_local(lx, lz)
    };
    let mut list: Vec<[usize; 4]> = Vec::new();
    for i in 0..n {
        for j in 0..n {
            if holes[i * n + j] != 0 {
                continue;
            }
            if j == 0 && !across(j, i, -1.0, 0.0) {
                list.push([j, i, j, i + 1]);
            }
            if j == n - 1 && !across(j, i, 1.0, 0.0) {
                list.push([j + 1, i + 1, j + 1, i]);
            }
            if i == 0 && !across(j, i, 0.0, -1.0) {
                list.push([j + 1, i, j, i]);
            }
            if i == n - 1 && !across(j, i, 0.0, 1.0) {
                list.push([j, i + 1, j + 1, i + 1]);
            }
        }
    }
    if list.is_empty() {
        return;
    }
    let stride = n + 1;
    let mut inward: std::collections::HashMap<usize, [f64; 2]> = std::collections::HashMap::new();
    for &[ax, az, bx, bz] in &list {
        let n4 = (bx as f64 - ax as f64) * cell;
        let n5 = (bz as f64 - az as f64) * cell;
        let n6 = (n4 * n4 + n5 * n5).sqrt();
        if n6 < 0.0001 {
            continue;
        }
        let (vx, vz) = (n5 / n6, -n4 / n6);
        for key in [az * stride + ax, bz * stride + bx] {
            let v = inward.entry(key).or_insert([0.0, 0.0]);
            *v = [v[0] + vx, v[1] + vz];
        }
    }
    let ocean = f.ocean_local_y;
    let skirt_top_y = ocean - SHORE_WALL_SURFACE_INSET;
    let mut top: std::collections::HashMap<usize, u32> = std::collections::HashMap::new();
    let mut bottom: std::collections::HashMap<usize, u32> = std::collections::HashMap::new();
    let mut ensure = |vx: usize, vz: usize, positions: &mut Vec<f64>| {
        let key = vz * stride + vx;
        if top.contains_key(&key) {
            return;
        }
        let x = (vx as f64 / n as f64) * size;
        let z = (vz as f64 / n as f64) * size;
        let mut n3v = f.vanilla_local_y(vx as f64 / n as f64, vz as f64 / n as f64);
        n3v = n3v.max(f.nearby_vanilla_local_y(x, z, n3v));
        let n4 = skirt_top_y.min(n3v);
        let mut value = inward.get(&key).copied().unwrap_or([0.0, 0.0]);
        let sq = value[0] * value[0] + value[1] * value[1];
        value = if sq > 1e-6 { [value[0] / sq.sqrt(), value[1] / sq.sqrt()] } else { [0.0, 0.0] };
        let s1 = f.seabed(x, z);
        let n5 = sample_mesh_local_y(floor, x, z).unwrap_or(s1.y);
        let n6 = (0.0f64).max(n4 - n5);
        let n9 = clamp(n6 / SKIRT_SLOPE_TANGENT, BOUNDARY_SKIRT_MIN_WIDTH, BOUNDARY_SKIRT_MAX_WIDTH);
        let n10 = clamp(x + value[0] * n9, 0.0, size);
        let n11 = clamp(z + value[1] * n9, 0.0, size);
        let s2 = f.seabed(n10, n11);
        let n12 = sample_mesh_local_y(floor, n10, n11).unwrap_or(s2.y);
        let n13 = n12 - SHORE_WALL_BOTTOM_OVERLAP;
        let depth2 = (0.0f64).max(ocean - n13);
        let n14 = (0.0f64).max(ocean - n4);
        let n15 = 1.0 - clamp01(depth2 / 6.0);
        let depth3 = lerp(depth2, n14, n15 * 0.85);
        let band3 = lerp(s2.band, s1.band, n15 * 0.85);
        let dist3 = lerp(s2.distance, s1.distance, n15 * 0.85);
        top.insert(key, (positions.len() / 3) as u32);
        positions.extend_from_slice(&[x, n4, z]);
        colors.extend_from_slice(&create_vertex_color(n14, s1.band, s1.distance, SHORE_WALL_TOP_TEXTURE_STRENGTH));
        uvs.extend_from_slice(&[x, z]);
        bottom.insert(key, (positions.len() / 3) as u32);
        positions.extend_from_slice(&[n10, n13, n11]);
        colors.extend_from_slice(&create_vertex_color(depth3, band3, dist3, 1.0));
        uvs.extend_from_slice(&[n10, n11]);
    };
    for &[ax, az, bx, bz] in &list {
        ensure(ax, az, positions);
        ensure(bx, bz, positions);
    }
    for &[ax, az, bx, bz] in &list {
        let (k3, k4) = (az * stride + ax, bz * stride + bx);
        let (Some(&v2), Some(&v3), Some(&v4), Some(&v5)) =
            (top.get(&k3), top.get(&k4), bottom.get(&k3), bottom.get(&k4))
        else {
            continue;
        };
        let y = |v: u32| positions[v as usize * 3 + 1];
        if (y(v2) - y(v4)).max(y(v3) - y(v5)) < WALL_MINIMUM_DROP {
            continue;
        }
        indices.extend_from_slice(&[v2, v3, v5, v2, v5, v4, v2, v5, v3, v2, v4, v5]);
    }
}

/// The floor's triangle under a pixel-local point: its corner heights and where the point lies on it.
fn floor_triangle(floor: &FloorHeights, lx: f64, lz: f64) -> Option<([f64; 4], f64, f64)> {
    if floor.vertex_local_y.is_empty() {
        return None;
    }
    let (num, num2) = (lx / TILE_WORLD_SIZE, lz / TILE_WORLD_SIZE);
    if !(0.0..=1.0).contains(&num) || !(0.0..=1.0).contains(&num2) {
        return None;
    }
    let n3 = VERTEX_GRID_SIZE;
    let top = (n3 - 1) as f64;
    let (num4, num5) = (num * top, num2 * top);
    let num6 = clamp_int(num4.floor(), 0.0, top - 1.0);
    let num7 = clamp_int(num5.floor(), 0.0, top - 1.0);
    if !floor.floor_quad_water.is_empty() && floor.floor_quad_water[num7 * (n3 - 1) + num6] == 0 {
        return None;
    }
    let v = |i: usize| floor.vertex_local_y[i] as f64;
    let c = [v(num7 * n3 + num6), v(num7 * n3 + num6 + 1), v((num7 + 1) * n3 + num6), v((num7 + 1) * n3 + num6 + 1)];
    Some((c, clamp01(num4 - num6 as f64), clamp01(num5 - num7 as f64)))
}

/// TrySampleMeshLocalY: the floor's height at a pixel-local point, on the triangle the mesh draws there, or None
/// off the floor's water quads.
pub fn sample_mesh_local_y(floor: &FloorHeights, lx: f64, lz: f64) -> Option<f64> {
    let ([a, b, c, d], s, t) = floor_triangle(floor, lx, lz)?;
    Some(if s >= t { a * (1.0 - s) + b * (s - t) + d * t } else { a * (1.0 - t) + c * (t - s) + d * s })
}

/// TrySampleMeshLocalYAndSlope: the height and the triangle's slope in degrees.
pub fn sample_mesh_local_y_and_slope(floor: &FloorHeights, lx: f64, lz: f64) -> Option<(f64, f64)> {
    let ([a, b, c, d], s, t) = floor_triangle(floor, lx, lz)?;
    let (y, n16, n17) = if s >= t {
        (a * (1.0 - s) + b * (s - t) + d * t, b - a, d - b)
    } else {
        (a * (1.0 - t) + c * (t - s) + d * s, d - c, c - a)
    };
    let step = TILE_WORLD_SIZE / (VERTEX_GRID_SIZE - 1) as f64;
    let (n19, n20) = (n16 / step, n17 / step);
    Some((y, libm::atan((n19 * n19 + n20 * n20).sqrt()) * 57.29578))
}

/// carvedFloorLocalY: the seafloor's height in a carved cell, or None where the cell keeps its ground.
pub fn carved_floor_local_y(holes: &[u8], floor: &FloorHeights, lx: f64, lz: f64) -> Option<f64> {
    let n = HOLES_RESOLUTION;
    let cell = TILE_WORLD_SIZE / n as f64;
    let (cx, cz) = ((lx / cell).floor(), (lz / cell).floor());
    if cx < 0.0 || cz < 0.0 || cx >= n as f64 || cz >= n as f64 || holes[cz as usize * n + cx as usize] != 0 {
        return None;
    }
    sample_mesh_local_y(floor, lx, lz)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_to_int_takes_halves_to_even() {
        assert_eq!(round_to_int(2.5), 2.0);
        assert_eq!(round_to_int(3.5), 4.0);
        assert_eq!(round_to_int(-0.5), 0.0);
        assert_eq!(round_to_int(2.4999), 2.0);
    }

    #[test]
    fn the_shelf_stays_inside_the_settings_bounds() {
        for d in [0.0, 50.0, 400.0, 3000.0, 6000.0] {
            let y = sample_depth_meters(1234.0, -5678.0, 165.0, d, Some(60.0));
            assert!((SHELF_MIN_DEPTH..=60.0).contains(&y), "{d}: {y}");
        }
    }
}
