//! The deep's fog column: src/scenes/world.js `dwLocate` (a world point to the built pixel under it, its local point
//! and its ground's height) and src/scenes/deepWater/deepWatersPlayer.js `rawColumnAt` (DeepWaterWorld.TryGetWaterColumn
//! at that point), the column `fogPresentation` tests under the camera and the player. fogPresentation itself is ported
//! in dfo-hosts `sea::deep::fog_presentation` (it takes the column as a closure, `fog_column_at` here); the column's
//! own query in dfo-rulesh `deep_columns::raw_water_column`; the swimmer's hysteresis in dfo-terrain `deep::SwimState`.

use dfo_hosts::sea::deep::Column;
use dfo_rulesh::deep_columns::WaterColumn;
use dfo_terrain::sampler::TERRAIN_SIZE;

/// A world point on a built pixel: the pixel, the point local to it, and the pixel's height offset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Located {
    pub px: i32,
    pub py: i32,
    pub lx: f64,
    pub lz: f64,
    pub base_y: f64,
}

/// `dwLocate`: the pixel under (x, z) by the world's compensation and map origin, if it is built (`built`), and the
/// point local to it by its translation (`translation`, state.pixelTranslation); None off its footprint.
pub fn dw_locate(
    x: f64,
    z: f64,
    compensation: [f64; 3],
    map_origin: [i32; 2],
    built: impl Fn(i32, i32) -> bool,
    translation: impl Fn(i32, i32) -> [f64; 3],
) -> Option<Located> {
    let fx = ((x - compensation[0]) / TERRAIN_SIZE).floor();
    let fz = ((z - compensation[2]) / TERRAIN_SIZE).floor();
    if !fx.is_finite() || !fz.is_finite() {
        return None; // the JS's key reads "NaN": never built
    }
    let (px, py) = (map_origin[0] + fx as i32, map_origin[1] - fz as i32);
    if !built(px, py) {
        return None;
    }
    let t = translation(px, py);
    let (lx, lz) = (x - t[0], z - t[2]);
    if lx < 0.0 || lz < 0.0 || lx >= TERRAIN_SIZE || lz >= TERRAIN_SIZE {
        return None;
    }
    Some(Located { px, py, lx, lz, base_y: t[1] })
}

/// A raw water column as the fog reads it: its depth, its sea and its rendered floor.
pub fn fog_column(c: &WaterColumn) -> Column {
    Column { depth: c.depth, ocean_y: c.ocean_y, floor_y: c.rendered_seafloor_y }
}

/// `rawColumnAt`: the column at a world point - located, then the host's rawWaterColumn there (`raw`) - for
/// fog_presentation's `column_at`.
pub fn fog_column_at(
    x: f64,
    z: f64,
    locate: impl Fn(f64, f64) -> Option<Located>,
    raw: impl Fn(&Located) -> Option<WaterColumn>,
) -> Option<Column> {
    locate(x, z).and_then(|at| raw(&at)).map(|c| fog_column(&c))
}
