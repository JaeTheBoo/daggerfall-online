//! What Deep Waters knows about one streamed pixel (src/world/deepWater/deepWaterTileData.js, the mod's
//! DeepWaterTileData.cs): its 3 x 3 climates blended into the floor's base depth and band, whether it is
//! ocean-connected, whether the fine bake missed its water (the local fallback), and its distance to the sea's edge.
//! It is the [`FloorTile`] the seafloor reads. Also the cell tests src/world/deepWater/deepWaterClassification.js keeps for the surface
//! and the cap (mapDataHasWater, mapDataFullySubmerged, the cell tests).
//!
//! Coordinates are pixel-local metres: lx east, lz north from the pixel's south-west corner.

use super::bake::{is_valid_map_pixel, DeepWatersBake, MAP_H, MAP_W};
use crate::sampler::{HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, SCALED_BEACH_ELEVATION};
use crate::seafloor::{
    clamp01, climate_band_signal, climate_base_depth, dw_water_threshold, f32r, is_local_point_water,
    tile_value_contains_water, FloorTile, MapData, TILE_WORLD_SIZE,
};
use crate::tiles::WORLD_MAP_TILE_DIM;
use crate::HeightSource;

const OCEAN_CLIMATE: i32 = 223;
const H_LEN: usize = HEIGHTMAP_DIMENSION;
const T_LEN: usize = WORLD_MAP_TILE_DIM;

/// LocalWaterFallbackDistanceMeters: a local-fallback pixel's distance to the edge, everywhere.
pub fn local_water_fallback_distance_meters() -> f64 {
    f32r(810.00006)
}

/// TryGetVisualWaterThreshold: BeachElevation / MaxTerrainHeight, float.
pub fn dw_visual_threshold() -> f64 {
    f32r(SCALED_BEACH_ELEVATION / MAX_TERRAIN_HEIGHT)
}

pub(super) fn clamp_usize(v: f64, hi: usize) -> usize {
    if v < 0.0 {
        0
    } else if v > hi as f64 {
        hi
    } else {
        v as usize
    }
}

/// HeightmapCellBelowThreshold.
pub fn heightmap_cell_below_threshold(m: &MapData, cell_x: usize, cell_y: usize, res: usize, threshold: f64) -> bool {
    if m.samples.is_none() || res == 0 {
        return false;
    }
    let top = (H_LEN - 1) as f64;
    let r = res as f64;
    let num = clamp_usize(f32r(f32r(cell_x as f64 * top) / r).floor(), H_LEN - 1);
    let num2 = clamp_usize(f32r(f32r((cell_x + 1) as f64 * top) / r).ceil(), H_LEN - 1);
    let num3 = clamp_usize(f32r(f32r(cell_y as f64 * top) / r).floor(), H_LEN - 1);
    let num4 = clamp_usize(f32r(f32r((cell_y + 1) as f64 * top) / r).ceil(), H_LEN - 1);
    (num3..=num4).any(|i| (num..=num2).any(|j| m.height(i, j) <= threshold))
}

/// IsCellVisuallyWet.
pub fn is_cell_visually_wet(m: &MapData, cell_x: usize, cell_y: usize, res: usize) -> bool {
    heightmap_cell_below_threshold(m, cell_x, cell_y, res, dw_visual_threshold())
}

/// CellContainsWaterTile.
pub fn cell_contains_water_tile(m: &MapData, cell_x: usize, cell_y: usize, res: usize) -> bool {
    if m.tilemap.is_none() || res == 0 {
        return false;
    }
    let t = T_LEN;
    let num = (cell_x * t / res).min(t - 1);
    let num2 = (((cell_x + 1) * t - 1) / res).min(t - 1);
    let num3 = (cell_y * t / res).min(t - 1);
    let num4 = (((cell_y + 1) * t - 1) / res).min(t - 1);
    (num3..=num4).any(|i| (num..=num2).any(|j| tile_value_contains_water(m.tile(i, j))))
}

/// MapDataHasWater: a water tile whose cell dips to the beach line, or any height on the sea.
pub fn map_data_has_water(m: &MapData) -> bool {
    if m.tilemap.is_some() {
        let with_heights = m.samples.is_some();
        for i in 0..T_LEN {
            for j in 0..T_LEN {
                if tile_value_contains_water(m.tile(i, j))
                    && (!with_heights || heightmap_cell_below_threshold(m, j, i, T_LEN, dw_visual_threshold()))
                {
                    return true;
                }
            }
        }
    }
    m.samples.is_some_and(|s| s.iter().any(|&h| h as f64 <= dw_water_threshold()))
}

/// MapDataFullySubmerged.
pub fn map_data_fully_submerged(m: &MapData) -> bool {
    m.samples.is_some_and(|s| !s.is_empty() && s.iter().all(|&h| h as f64 <= dw_water_threshold()))
}

/// GetGlobalMapFractions: a pixel and its fractions, the walk clamped to the Bay's map.
#[derive(Clone, Copy, Debug)]
struct Global {
    px: i32,
    py: i32,
    fx: f64,
    fz: f64,
}

/// DeepWaterTileData.
pub struct DeepWaterTileData<'b, 'a, G: HeightSource> {
    pub map_pixel: (i32, i32),
    samples: &'b [f32],
    tilemap: &'b [u8],
    pub climate_index: i32,
    climate_at: Option<&'b dyn Fn(i32, i32) -> i32>,
    bake: Option<&'b DeepWatersBake<'a, G>>,
    pub uses_local_water_fallback: bool,
    pub biome_climate_index: i32,
    base_depth: [f64; 9],
    band: [f64; 9],
    pub is_ocean_connected: bool,
}

impl<'b, 'a, G: HeightSource> DeepWaterTileData<'b, 'a, G> {
    /// DeepWaterTileData.Initialize. `samples` and `tilemap` are the streamed pixel's (129 x 129, raw 128 x 128).
    pub fn new(
        map_pixel: (i32, i32),
        samples: &'b [f32],
        tilemap: &'b [u8],
        climate_index: i32,
        climate_at: Option<&'b dyn Fn(i32, i32) -> i32>,
        bake: Option<&'b DeepWatersBake<'a, G>>,
    ) -> Self {
        let mut t = DeepWaterTileData {
            map_pixel,
            samples,
            tilemap,
            climate_index,
            climate_at,
            bake,
            uses_local_water_fallback: false,
            biome_climate_index: climate_index,
            base_depth: [0.0; 9],
            band: [0.0; 9],
            is_ocean_connected: false,
        };
        t.biome_climate_index = t.resolve_biome_climate_index(climate_index, map_pixel.0, map_pixel.1);
        for i in -1..=1 {
            for j in -1..=1 {
                let c = t.climate_at_pixel(map_pixel.0 + j, map_pixel.1 + i);
                let k = ((i + 1) * 3 + (j + 1)) as usize;
                t.base_depth[k] = climate_base_depth(c);
                t.band[k] = climate_band_signal(c);
            }
        }
        // ComputeOceanConnectivity: the pixel has water and the bake is in; the fallback when its fine cells are none
        if let Some(b) = t.bake {
            if map_data_has_water(&t.map_data()) {
                t.uses_local_water_fallback = !b.map_pixel_has_fine_water_cells(map_pixel.0, map_pixel.1);
                t.is_ocean_connected = true;
            }
        }
        t
    }

    pub fn map_data(&self) -> MapData<'b> {
        MapData { samples: Some(self.samples), tilemap: Some(self.tilemap) }
    }

    /// HasDistanceField.
    pub fn has_distance_field(&self) -> bool {
        self.bake.is_some()
    }

    fn global(&self, lx: f64, lz: f64) -> Global {
        let (fx2, fz2) = (lx / TILE_WORLD_SIZE, lz / TILE_WORLD_SIZE);
        let num = self.map_pixel.0 as f64 + fx2;
        let num2 = self.map_pixel.1 as f64 + (1.0 - fz2);
        let (mut px, mut py) = (num.floor(), num2.floor());
        let mut fx = num - px;
        let mut fz = 1.0 - (num2 - py);
        // BAY-OWN: the bake's frame is the Bay's map
        if px < 0.0 {
            px = 0.0;
            fx = 0.0;
        } else if px >= MAP_W as f64 {
            px = (MAP_W - 1) as f64;
            fx = 1.0;
        } else {
            fx = clamp01(fx);
        }
        if py < 0.0 {
            py = 0.0;
            fz = 1.0;
        } else if py >= MAP_H as f64 {
            py = (MAP_H - 1) as f64;
            fz = 0.0;
        } else {
            fz = clamp01(fz);
        }
        Global { px: px as i32, py: py as i32, fx, fz }
    }

    /// IsBakedWater.
    pub fn is_baked_water(&self, lx: f64, lz: f64) -> bool {
        let g = self.global(lx, lz);
        self.bake.is_some_and(|b| b.is_water_at(g.px, g.py, g.fx, g.fz))
    }

    fn is_local_water_missed_by_fine_bake(
        &self,
        b: &DeepWatersBake<'a, G>,
        px: i32,
        py: i32,
        fx: f64,
        fz: f64,
    ) -> bool {
        (px, py) == self.map_pixel
            && !b.is_carved_water(px, py, fx, fz)
            && is_local_point_water(&self.map_data(), fx, fz)
    }

    /// GetBlendedClimateBaseDepth.
    pub fn blended_climate_base_depth(&self, lx: f64, lz: f64) -> f64 {
        self.blended_climate(lx, lz).0
    }

    fn climate_at_pixel(&self, x: i32, y: i32) -> i32 {
        match self.climate_at {
            None => self.climate_index,
            // BAY-OWN: clamped to the bake's frame, the Bay's map
            Some(f) => f(x.clamp(0, MAP_W - 1), y.clamp(0, MAP_H - 1)),
        }
    }

    fn climate_safe(&self, x: i32, y: i32, fallback: i32) -> i32 {
        match self.climate_at {
            Some(f) if is_valid_map_pixel(x, y) => f(x, y),
            _ => fallback,
        }
    }

    /// ResolveBiomeClimateIndex: an ocean pixel near land wears its neighbours' commonest climate.
    fn resolve_biome_climate_index(&self, climate: i32, x: i32, y: i32) -> i32 {
        if climate != OCEAN_CLIMATE {
            return climate;
        }
        if !self.bake.is_some_and(|b| b.map_pixel_has_land_cells(x, y)) && self.is_fully_offshore(x, y) {
            return climate;
        }
        if self.climate_at.is_none() {
            return climate;
        }
        let (mut result, mut best) = (climate, 0);
        for i in -1..=1 {
            for j in -1..=1 {
                if i == 0 && j == 0 {
                    continue;
                }
                let c = self.climate_safe(x + j, y + i, climate);
                if c == OCEAN_CLIMATE {
                    continue;
                }
                let mut n = 0;
                for a in -1..=1 {
                    for b in -1..=1 {
                        if (a != 0 || b != 0) && self.climate_safe(x + b, y + a, climate) == c {
                            n += 1;
                        }
                    }
                }
                if n > best {
                    result = c;
                    best = n;
                }
            }
        }
        result
    }

    /// IsFullyOffshore: nine points of the pixel all more than 360 m from the coast.
    fn is_fully_offshore(&self, x: i32, y: i32) -> bool {
        let Some(b) = self.bake else { return true };
        for i in 0..3 {
            for j in 0..3 {
                let fx = f32r(0.125 + j as f64 * 0.375);
                let fz = f32r(0.125 + i as f64 * 0.375);
                if b.sample_distance_meters(x, y, fx, fz) <= 360.0 {
                    return false;
                }
            }
        }
        true
    }
}

/// Mathf.Lerp.
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * clamp01(t)
}

impl<G: HeightSource> FloorTile for DeepWaterTileData<'_, '_, G> {
    fn map_pixel(&self) -> (i32, i32) {
        self.map_pixel
    }
    fn uses_local_water_fallback(&self) -> bool {
        self.uses_local_water_fallback
    }
    fn distance_to_edge_meters(&self, lx: f64, lz: f64) -> f64 {
        if self.uses_local_water_fallback {
            return local_water_fallback_distance_meters();
        }
        let Some(b) = self.bake else { return f64::MAX };
        let g = self.global(lx, lz);
        // ShouldUseLocalEdgeDistance picks the file's local plane, which is the edge plane's bytes (always finite):
        // either way the answer is the edge plane's
        b.sample_edge_distance_meters(g.px, g.py, g.fx, g.fz)
    }
    fn blended_climate(&self, lx: f64, lz: f64) -> (f64, f64) {
        let g = self.global(lx, lz);
        let num = g.px as f64 + g.fx - 0.5;
        let num2 = g.py as f64 + (1.0 - g.fz) - 0.5;
        let (num3, num4) = (num.floor(), num2.floor());
        let (num5, num6) = (num - num3, num2 - num4);
        let num7 = (num3 as i32 - (self.map_pixel.0 - 1)).clamp(0, 2) as usize;
        let num8 = (num4 as i32 - (self.map_pixel.1 - 1)).clamp(0, 2) as usize;
        let num9 = (num7 + 1).min(2);
        let num10 = (num8 + 1).min(2);
        let (d, b) = (&self.base_depth, &self.band);
        let num11 = lerp(d[num8 * 3 + num7], d[num8 * 3 + num9], num5);
        let num12 = lerp(d[num10 * 3 + num7], d[num10 * 3 + num9], num5);
        let num13 = lerp(b[num8 * 3 + num7], b[num8 * 3 + num9], num5);
        let num14 = lerp(b[num10 * 3 + num7], b[num10 * 3 + num9], num5);
        (lerp(num11, num12, num6), lerp(num13, num14, num6))
    }
    fn noise_world_coords(&self, lx: f64, lz: f64) -> (f64, f64) {
        let g = self.global(lx, lz);
        ((g.px as f64 + g.fx) * TILE_WORLD_SIZE, (g.py as f64 + (1.0 - g.fz)) * TILE_WORLD_SIZE)
    }
    fn is_carved_water(&self, px: i32, py: i32, fx: f64, fz: f64) -> bool {
        if self.uses_local_water_fallback {
            return (px, py) == self.map_pixel && is_local_point_water(&self.map_data(), fx, fz);
        }
        let Some(b) = self.bake else { return false };
        b.is_carved_water(px, py, fx, fz) || self.is_local_water_missed_by_fine_bake(b, px, py, fx, fz)
    }
    fn is_carved_water_local(&self, lx: f64, lz: f64) -> bool {
        let g = self.global(lx, lz);
        self.is_carved_water(g.px, g.py, g.fx, g.fz)
    }
    fn bake_is_water_at(&self, px: i32, py: i32, fx: f64, fz: f64) -> bool {
        self.bake.is_some_and(|b| b.is_water_at(px, py, fx, fz))
    }
}
