//! The exterior ground of one world map pixel, ported from src/world/terrain: the height samples off WOODS.WLD, the
//! ground tiles, the height grid (near and far strides) and a textured mesh for dfo-render's scene.
//!
//! What the JS's generatePixelTerrain adds on top is not here yet: a location's tiles and flattening, roads, the
//! landforms, World of Daggerfall's smoothing, the nature flats and the water bed. Pixels past the Bay read the Bay's
//! WOODS.WLD clamped at its edge (WoodsFile's own clamp); the continent's authored ground
//! (src/world/tamriel/tamrielGround.js groundWoods) is a [`HeightSource`] still to port.

pub mod mesh;
pub mod sampler;
pub mod surface;
pub mod tiles;

use dfo_assets::woods::WoodsFile;

pub use mesh::{pixel_mesh, tile_uv};
pub use sampler::{generate_samples, TERRAIN_SIZE};
pub use surface::{build_grid, build_indices, Grid};

/// The two window reads the sampler makes of a map pixel's neighbourhood, as WoodsFile answers them. A source for
/// the ground past the Bay implements these the same way.
pub trait HeightSource {
    /// GetHeightMapValuesRange1Dim: `dim * dim` small heightmap bytes from (x, y), row-major.
    fn small_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8>;
    /// GetLargeHeightMapValuesRange: `(dim * 3)^2` large heightmap bytes, row-major.
    fn large_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8>;
}

impl HeightSource for WoodsFile<'_> {
    fn small_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        self.height_map_values_range_1dim(x, y, dim)
    }
    fn large_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        self.large_height_map_values_range(x, y, dim)
    }
}

/// A map pixel the world holds lies within this of the Bay's corner on both axes (worldGrid.js WORLD_PIXEL_SPAN).
pub const WORLD_PIXEL_SPAN: i32 = 8192;

/// inWorldGrid: is (px, py) a pixel of the world's grid.
pub fn in_world_grid(px: i32, py: i32) -> bool {
    px.abs() < WORLD_PIXEL_SPAN && py.abs() < WORLD_PIXEL_SPAN
}

/// worldPixelKey: one key for every pixel of the world's grid (not MapsFile's Bay-only `y * 1000 + x`).
pub fn world_pixel_key(px: i32, py: i32) -> u32 {
    ((py + WORLD_PIXEL_SPAN) * 2 * WORLD_PIXEL_SPAN + (px + WORLD_PIXEL_SPAN)) as u32
}

/// tamrielFrame.js inBay.
pub fn in_bay(px: i32, py: i32) -> bool {
    (0..1000).contains(&px) && (0..500).contains(&py)
}

/// One pixel's ground before its grid: the samples, the raw tile bytes and the bytes the shader decodes.
pub struct PixelTerrain {
    /// 129 x 129 normalized heights, sample(x, y) at `[x * 129 + y]`.
    pub samples: Vec<f32>,
    /// 128 x 128 RMB tile bytes, `y * 128 + x` (y runs with the grid's z).
    pub tilemap: Vec<u8>,
    /// convertTile of each: `record << 2 | turn`.
    pub tilemap_bytes: Vec<u8>,
}

/// generatePixelTerrain's ground with no location, roads, landforms or nature: samples, then tiles.
pub fn build_pixel(ground: &impl HeightSource, px: i32, py: i32) -> Result<PixelTerrain, String> {
    if !in_world_grid(px, py) {
        return Err(format!("pixel ({px}, {py}) is off the world's grid"));
    }
    let samples = generate_samples(ground, px, py);
    let tile_data = tiles::generate_tile_data(&samples, px, py);
    let mut tilemap = vec![0; tiles::WORLD_MAP_TILE_DIM * tiles::WORLD_MAP_TILE_DIM];
    tiles::assign_tiles(&tile_data, &mut tilemap);
    let tilemap_bytes = tilemap.iter().map(|&t| tiles::convert_tile(t)).collect();
    Ok(PixelTerrain {
        samples,
        tilemap,
        tilemap_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_distinct_past_the_bay() {
        assert_ne!(world_pixel_key(-1, 0), world_pixel_key(999, -1));
        assert_ne!(world_pixel_key(1000, 0), world_pixel_key(0, 1));
        assert_eq!(world_pixel_key(-8191, -8191), 16384 + 1);
        assert!(!in_world_grid(8192, 0) && in_world_grid(-8191, 1200));
        assert!(in_bay(999, 499) && !in_bay(1000, 0) && !in_bay(0, -1));
    }
}
