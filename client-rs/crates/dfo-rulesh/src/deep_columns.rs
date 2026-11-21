//! src/scenes/deepWater/deepWatersHost.js's water-column queries (`waterColumn`, `swimmableSeafloorY`,
//! `rawWaterColumn`): the sea over a carved point of a built pixel and the seafloor under it, as the swim, the spawns
//! and the fog read them. The pixel's tile data, the carve, the bathymetry and the floor mesh are dfo-terrain's
//! (`deepwaters::tile`, `seafloor`); the host's own wiring (the pixels' builds, the bake, the walls) is the drawing
//! host's (dfo-hosts `sea::deep_host`). The rest of deepWatersHost.js's rules are ported in dfo-scenerules
//! `scenes::deep_water` (`standsTheDeep` as `stands_the_deep`, `DEEP_SHARE_RADIUS`, `DEEP_SHARE_HYSTERESIS`,
//! `deepWatersEnemySettingsNear` as `deep_max_live_near`).

use dfo_terrain::seafloor::{dw_ocean_local_y, is_local_point_water, sample_depth_meters, sample_mesh_local_y};
pub use dfo_terrain::seafloor::{FloorHeights, MapData, TILE_WORLD_SIZE};

/// What the queries read off a pixel's DeepWaterTileData.
pub trait ColumnTile {
    fn is_ocean_connected(&self) -> bool;
    fn has_distance_field(&self) -> bool;
    /// isCarvedWaterLocal.
    fn is_carved_water_local(&self, lx: f64, lz: f64) -> bool;
    /// getNoiseWorldCoords.
    fn noise_world_coords(&self, lx: f64, lz: f64) -> (f64, f64);
    /// getBlendedClimateBaseDepth.
    fn blended_climate_base_depth(&self, lx: f64, lz: f64) -> f64;
    /// getDistanceToEdgeMeters.
    fn distance_to_edge_meters(&self, lx: f64, lz: f64) -> f64;
}

impl<G: dfo_terrain::HeightSource> ColumnTile for dfo_terrain::deepwaters::tile::DeepWaterTileData<'_, '_, G> {
    fn is_ocean_connected(&self) -> bool {
        self.is_ocean_connected
    }
    fn has_distance_field(&self) -> bool {
        dfo_terrain::deepwaters::tile::DeepWaterTileData::has_distance_field(self)
    }
    fn is_carved_water_local(&self, lx: f64, lz: f64) -> bool {
        dfo_terrain::seafloor::FloorTile::is_carved_water_local(self, lx, lz)
    }
    fn noise_world_coords(&self, lx: f64, lz: f64) -> (f64, f64) {
        dfo_terrain::seafloor::FloorTile::noise_world_coords(self, lx, lz)
    }
    fn blended_climate_base_depth(&self, lx: f64, lz: f64) -> f64 {
        dfo_terrain::deepwaters::tile::DeepWaterTileData::blended_climate_base_depth(self, lx, lz)
    }
    fn distance_to_edge_meters(&self, lx: f64, lz: f64) -> f64 {
        dfo_terrain::seafloor::FloorTile::distance_to_edge_meters(self, lx, lz)
    }
}

/// A built pixel as the queries read it: its deep-water state (None: the pixel has none), its tile data (None: no
/// bake yet), its heightmap and tilemap, and its floor mesh (None: no floor built).
pub struct ColumnPixel<'a, T: ColumnTile> {
    pub has_state: bool,
    pub tile: Option<&'a T>,
    pub map: MapData<'a>,
    pub floor: Option<&'a FloorHeights>,
}

/// The sea over a point and the floor under it (world heights).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterColumn {
    pub ocean_y: f64,
    pub seafloor_y: f64,
    /// The rendered floor (the mesh where it has a quad, else the bathymetry); `seafloor_y` for [`water_column`].
    pub rendered_seafloor_y: f64,
    pub depth: f64,
}

/// TryGetWaterColumn's gates: the tile ocean-connected with a distance field, the point on the pixel, local water and
/// carved.
fn carved<'a, T: ColumnTile>(p: &ColumnPixel<'a, T>, lx: f64, lz: f64) -> Option<&'a T> {
    let tile = p.tile.filter(|t| p.has_state && t.is_ocean_connected() && t.has_distance_field())?;
    let (fx, fz) = (lx / TILE_WORLD_SIZE, lz / TILE_WORLD_SIZE);
    // a NaN passes, as the JS's comparisons let it
    #[allow(clippy::manual_range_contains)]
    if fx < 0.0 || fx > 1.0 || fz < 0.0 || fz > 1.0 {
        return None;
    }
    if !is_local_point_water(&p.map, fx, fz) || !tile.is_carved_water_local(lx, lz) {
        return None;
    }
    Some(tile)
}

/// ResolveSeafloorLocalY's world height: the column's own bathymetry under a local point.
fn bathymetry_y<T: ColumnTile>(tile: &T, lx: f64, lz: f64, base_y: f64, water_depth: f64) -> f64 {
    let (nx, nz) = tile.noise_world_coords(lx, lz);
    base_y + dw_ocean_local_y()
        - sample_depth_meters(
            nx,
            nz,
            tile.blended_climate_base_depth(lx, lz),
            tile.distance_to_edge_meters(lx, lz),
            Some(water_depth),
        )
}

/// OutdoorSwimDriver.TryGetSwimmableSeafloorWorldY: over carved water, the floor mesh where it has a quad (a built
/// floor with no quad there is no swimmable seafloor at all); with no floor built, the bathymetry. `water_depth` is
/// the mod's WaterDepth setting.
pub fn swimmable_seafloor_y<T: ColumnTile>(
    p: &ColumnPixel<T>,
    lx: f64,
    lz: f64,
    base_y: f64,
    water_depth: f64,
) -> Option<f64> {
    let tile = carved(p, lx, lz)?;
    match p.floor {
        Some(f) => sample_mesh_local_y(f, lx, lz).map(|y| base_y + y),
        None => Some(bathymetry_y(tile, lx, lz, base_y, water_depth)),
    }
}

/// DeepWaterWorld.TryGetWaterColumn + OutdoorSwimDriver.TryGetAuthoritativeWaterColumn: the sea over a carved point
/// and the swimmable seafloor under it, where the sea is deeper than nothing.
pub fn water_column<T: ColumnTile>(
    p: &ColumnPixel<T>,
    lx: f64,
    lz: f64,
    base_y: f64,
    water_depth: f64,
) -> Option<WaterColumn> {
    let seafloor_y = swimmable_seafloor_y(p, lx, lz, base_y, water_depth)?;
    let ocean_y = base_y + dw_ocean_local_y();
    let depth = ocean_y - seafloor_y;
    (depth > 0.0).then_some(WaterColumn { ocean_y, seafloor_y, rendered_seafloor_y: seafloor_y, depth })
}

/// DeepWaterWorld.TryGetWaterColumn itself: the same gates, the seafloor the column's bathymetry whatever the mesh
/// says, and beside it the rendered floor (the mesh where it has a quad, else the bathymetry).
pub fn raw_water_column<T: ColumnTile>(
    p: &ColumnPixel<T>,
    lx: f64,
    lz: f64,
    base_y: f64,
    water_depth: f64,
) -> Option<WaterColumn> {
    let tile = carved(p, lx, lz)?;
    let ocean_y = base_y + dw_ocean_local_y();
    let seafloor_y = bathymetry_y(tile, lx, lz, base_y, water_depth);
    let mesh = p.floor.and_then(|f| sample_mesh_local_y(f, lx, lz));
    Some(WaterColumn {
        ocean_y,
        seafloor_y,
        rendered_seafloor_y: mesh.map_or(seafloor_y, |m| base_y + m),
        depth: ocean_y - seafloor_y,
    })
}
