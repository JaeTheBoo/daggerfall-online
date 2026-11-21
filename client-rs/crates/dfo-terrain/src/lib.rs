//! The exterior ground of one world map pixel, ported from src/world/terrain: the height samples off WOODS.WLD, the
//! ground tiles, the height grid (near and far strides) and a textured mesh for dfo-render's scene.
//!
//! Past the Bay the ground is the continent's ([`continent::GroundWoods`], src/world/tamriel/tamrielGround.js groundWoods); a location is
//! flattened in DFU's way ([`location`]); the nature flats are DFU's scatter ([`nature`]); each tile's water corners
//! feed the water pass ([`water`]); [`stream::StreamState`] holds the grid of pixels about the player and their rings.
//!
//! Roads on the Bay are Basic Roads' network painted into the tiles ([`roads`]); the world host's repairs to the Bay's
//! data are [`bay`]; a town stands on its own outline ([`town`]); the Eltheric Ocean's ground is [`ether`]; the water
//! pass's puddle masks are [`water::puddle_masks`]; [`pixel_mesh`] textures the far ring's strided grid too. The bed
//! carved under the water and each pixel's water sheet for the water pass are [`bed`]; the swimmer's underwater state
//! and the underwater fog's laws are [`deep`]. A zone past the Bay dresses its ground set in its own colours with
//! [`dress`]. A range's own relief, not wired into the kernel yet (as in the JS), is [`massif`]; the
//! perennial snowline and the cap over it are [`snowcap`].
//!
//! The roads past the Bay come in with [`RoadJob::past`]: drawn as curves ([`roadcurves::paint_curved_paths`]), and
//! their join byte OR'ed into the Bay's own edge pixels. Not here yet: the A* fallback, the landforms (so no bridges
//! past the Bay), a walled round past the Bay, World of Daggerfall's smoothing, the forests and the zones' lands, the ecotone, and the fixed town's
//! flat bed (src/world/water/waterBed.js flatGrid).

pub mod arena_roads;
pub mod bay;
pub mod bed;
pub mod continent;
pub mod cyrodiil_roads;
pub mod deep;
pub mod deepwaters;
pub mod dress;
pub mod edge_wgsl;
pub mod ether;
pub mod far_field;
pub mod farflora;
pub mod floracover;
pub mod gateroads;
pub mod groundedge;
pub mod jungle;
pub mod land;
pub mod location;
pub mod lpt;
pub mod massif;
pub mod mesh;
pub mod midring;
pub mod midring_mesh;
pub mod mod_ground;
pub mod nature;
pub mod ocean_holes;
pub mod pathdata;
pub mod pixel_fade;
pub mod puddle_marks;
pub mod ripples;
pub mod road_verge;
pub mod roadband;
pub mod roadclearance;
pub mod roadcurves;
pub mod roadedge;
pub mod roadgaps;
pub mod roadland;
pub mod roads;
pub mod sampler;
pub mod seafloor;
pub mod snow;
pub mod snowcap;
pub mod stream;
pub mod surface;
pub mod tamriel_land;
pub mod tamriel_lines;
pub mod tamriel_ranges;
pub mod tamriel_relief;
pub mod tamriel_waters;
pub mod tiles;
pub mod town;
pub mod town_before;
pub mod underwater;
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

/// A map pixel the world holds lies within this of the Bay's corner on both axes (src/world/worldWide/worldGrid.js WORLD_PIXEL_SPAN).
pub const WORLD_PIXEL_SPAN: i32 = 8192;

/// inWorldGrid: is (px, py) a pixel of the world's grid.
pub fn in_world_grid(px: i32, py: i32) -> bool {
    px.abs() < WORLD_PIXEL_SPAN && py.abs() < WORLD_PIXEL_SPAN
}

/// src/world/tamriel/tamrielFrame.js inBay.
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
    /// The tiles a road painter wrote or marked (128 x 128, 1 a path); empty when no network was given.
    pub paths: Vec<u8>,
    /// A town's outline, its ground and its road ring, when the location had one.
    pub town: Option<town::TownShape>,
}

/// generatePixelTerrain's ground with no location, roads, landforms or nature: samples, then tiles.
pub fn build_pixel(ground: &impl HeightSource, px: i32, py: i32) -> Result<PixelTerrain, String> {
    build_pixel_with(ground, px, py, None, None)
}

/// generatePixelTerrain with a location in DFU's way: `stamp` is set_location_tiles' tilemap and `rect` its answer.
/// The samples' mean is the level the rect is flattened to (`level` instead, when given: a capital's every slice takes
/// its centre's, src/world/terrain/terrainGen.js flattenAt), the land eased to it, then the tiles run round the stamp.
pub fn build_location_pixel(
    ground: &impl HeightSource,
    px: i32,
    py: i32,
    stamp: Vec<u8>,
    rect: &location::LocationRect,
    level: Option<f64>,
) -> Result<PixelTerrain, String> {
    build_pixel_with(ground, px, py, Some(PixelLocation { stamp, rect, shape: None, level }), None)
}

/// The road network a pixel is painted with and the mod's two switches (Basic Roads' RiversAndStreams, SmoothRoads).
#[derive(Clone, Copy)]
pub struct RoadJob<'a> {
    pub net: &'a roads::RoadNet,
    pub water: bool,
    pub smooth: bool,
    /// The roads laid past the Bay (src/world/arenaRoads.js's layer), and the crossings' runs onto it; None paints the
    /// Bay's table alone.
    pub past: Option<&'a arena_roads::ArenaLayer>,
}

/// A pixel's location as the kernel takes it: the stamped tilemap and rect (set_location_tiles' DFU stamp, or
/// town::set_town_tiles' outline stamp) and the town's outline, when it has one.
pub struct PixelLocation<'a> {
    pub stamp: Vec<u8>,
    pub rect: &'a location::LocationRect,
    pub shape: Option<Vec<u8>>,
    /// The level the rect is flattened to; None for the samples' own mean.
    pub level: Option<f64>,
}

/// generatePixelTerrain without landforms: samples; a location's flattening (DFU's rect, or a town's outline with its
/// ground mask and road ring); the tile classes; the roads painted over them and the heights under the paving smoothed
/// and kept dry (`roads`); then the marching squares and the converted bytes.
pub fn build_pixel_with(
    ground: &impl HeightSource,
    px: i32,
    py: i32,
    location: Option<PixelLocation<'_>>,
    roads: Option<RoadJob<'_>>,
) -> Result<PixelTerrain, String> {
    if !in_world_grid(px, py) {
        return Err(format!("pixel ({px}, {py}) is off the world's grid"));
    }
    let mut samples = generate_samples(ground, px, py);
    let t = tiles::WORLD_MAP_TILE_DIM;
    let (mut tilemap, mut rect, mut town) = (vec![0; t * t], None, None);
    if let Some(loc) = location {
        tilemap = loc.stamp;
        rect = Some(loc.rect);
        let avg = loc.level.unwrap_or_else(|| location::calc_avg_max_height(&samples).0);
        match loc.shape {
            Some(shape) => {
                let before = samples.clone();
                if town::blend_shaped_terrain(&mut samples, &shape, &before).is_none() {
                    location::blend_location_terrain(&mut samples, avg, loc.rect);
                }
                town = Some(town::finish_town(shape, &before, &mut tilemap));
            }
            None => location::blend_location_terrain(&mut samples, avg, loc.rect),
        }
    }
    let mut tile_data = tiles::generate_tile_data(&samples, px, py);
    let mut paths = Vec::new();
    if let Some(job) = roads {
        paths = vec![0u8; t * t];
        let ring = town.as_ref().map(|s: &town::TownShape| s.ring.as_slice());
        let place = rect.map(|rect| roads::Place { rect, ring });
        let mut bytes = job.net.pixel(px, py);
        match job.past {
            // past the Bay the layer's roads and tracks are drawn as curves, then the rivers and streams as on the Bay
            Some(layer) if !in_bay(px, py) => {
                use arena_roads::PathKind::{Roads, Tracks};
                let (road, track) = (bytes.road | layer.byte(Roads, px, py), bytes.track | layer.byte(Tracks, px, py));
                let at = |is_road: bool, x: i32, y: i32| layer.byte(if is_road { Roads } else { Tracks }, x, y);
                roadcurves::paint_curved_paths(
                    &mut tile_data,
                    &mut tilemap,
                    (px, py),
                    road,
                    track,
                    at,
                    place,
                    &mut paths,
                );
                (bytes.road, bytes.track, bytes.corners[0], bytes.corners[1]) = (0, 0, 0, 0);
            }
            // on the Bay, a crossing's join alone: the Bay's road carried out to its edge
            Some(layer) => bytes.road |= layer.join_byte(px, py),
            None => {}
        }
        roads::paint_roads(&tile_data, &mut tilemap, &bytes, place, job.water, &mut paths);
        if job.smooth {
            roads::smooth_road_heights(&mut samples, &tilemap, place);
        }
        if in_bay(px, py) {
            let join = |x: i32, y: i32| job.past.map_or(0, |l| l.join_byte(x, y));
            roads::dry_road_heights(&mut samples, &tilemap, &paths, place, job.net.crossings_joined(px, py, join));
        }
    }
    tiles::assign_tiles(&tile_data, &mut tilemap);
    let tilemap_bytes = tilemap.iter().map(|&t| tiles::convert_tile(t)).collect();
    Ok(PixelTerrain { samples, tilemap, tilemap_bytes, paths, town })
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
