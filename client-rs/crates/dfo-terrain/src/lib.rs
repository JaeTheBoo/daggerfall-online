//! The exterior ground of one world map pixel, ported from src/world/terrain: the height samples off WOODS.WLD, the
//! ground tiles, the height grid (near and far strides) and a textured mesh for dfo-render's scene.
//!
//! Past the Bay the ground is the continent's ([`continent::GroundWoods`], tamrielGround.js groundWoods); a location is
//! flattened in DFU's way ([`location`]); the nature flats are DFU's scatter ([`nature`]); each tile's water corners
//! feed the water pass ([`water`]); [`stream::StreamState`] holds the grid of pixels about the player and their rings.
//!
//! Not here yet: roads, the landforms, town outlines, World of Daggerfall's smoothing, the forests and the zones'
//! lands, the ecotone and the water bed.

pub mod continent;
pub mod location;
pub mod mesh;
pub mod nature;
pub mod sampler;
pub mod stream;
pub mod surface;
pub mod tiles;
pub mod water;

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
    /// getHeightMapValue: the pixel's own small byte (the nature scatter's elevation scale reads it).
    fn height(&self, x: i32, y: i32) -> u8 {
        self.small_window(x, y, 1)[0]
    }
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

/// tamrielFrame.js inBay.
pub fn in_bay(px: i32, py: i32) -> bool {
    // BAY-OWN: the Bay's own rectangle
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
    Ok(finish_pixel(samples, vec![0; tiles::WORLD_MAP_TILE_DIM * tiles::WORLD_MAP_TILE_DIM], px, py))
}

/// generatePixelTerrain with a location in DFU's way: `stamp` is set_location_tiles' tilemap and `rect` its answer.
/// The samples' mean is the level the rect is flattened to, the land eased to it, then the tiles run round the stamp.
pub fn build_location_pixel(
    ground: &impl HeightSource,
    px: i32,
    py: i32,
    stamp: Vec<u8>,
    rect: &location::LocationRect,
) -> Result<PixelTerrain, String> {
    if !in_world_grid(px, py) {
        return Err(format!("pixel ({px}, {py}) is off the world's grid"));
    }
    let mut samples = generate_samples(ground, px, py);
    let (avg, _) = location::calc_avg_max_height(&samples);
    location::blend_location_terrain(&mut samples, avg, rect);
    Ok(finish_pixel(samples, stamp, px, py))
}

/// The tiles over the samples (a location's stamp kept), and their converted bytes.
fn finish_pixel(samples: Vec<f32>, mut tilemap: Vec<u8>, px: i32, py: i32) -> PixelTerrain {
    let tile_data = tiles::generate_tile_data(&samples, px, py);
    tiles::assign_tiles(&tile_data, &mut tilemap);
    let tilemap_bytes = tilemap.iter().map(|&t| tiles::convert_tile(t)).collect();
    PixelTerrain {
        samples,
        tilemap,
        tilemap_bytes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_and_bay_bounds() {
        assert!(!in_world_grid(8192, 0) && in_world_grid(-8191, 1200));
        assert!(in_bay(999, 499) && !in_bay(1000, 0) && !in_bay(0, -1));
    }
}
