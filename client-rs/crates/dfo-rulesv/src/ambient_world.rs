//! The worlds the ambient creatures read (`src/scenes/ambientLifeHost.js`: `streamedWorld`, `benchWorld`,
//! `colliderRoof`, `builtBoxes`): the ground they stand on (the sea's top over carved sea), whether a point is wet (under
//! the sea, unbuilt, or a water tile), the roof a ray down meets, and the buildings' boxes in the scene. The host's
//! services (its walk ground, sea, tile sample, collider ray and pixel origins) come in as plain values; the creatures'
//! own law is dfo-hosts `ambient`.

use dfo_motor::exterior::{player_tile_map_index, WATER_TILE_INDEX};

/// `colliderRoof`'s reach down.
pub const ROOF_REACH: f64 = 160.0;

/// `isOutdoorWaterTile(rawTile)` (src/world/terrain/terrainSurface.js).
pub fn is_outdoor_water_tile(raw: Option<u8>) -> bool {
    player_tile_map_index(raw) == WATER_TILE_INDEX
}

/// `streamedWorld`'s `ground`: the walk ground `g`, or the sea's top where the ground lies under it.
pub fn streamed_ground(g: f64, sea_y: f64) -> f64 {
    if g.is_finite() {
        dfo_motor::jsmath::max(g, sea_y)
    } else {
        g
    }
}

/// `streamedWorld`'s `wet`: unbuilt ground, ground under the sea, or a water tile (`tile` the sample's, None for none).
pub fn streamed_wet(g: f64, sea_y: f64, tile: Option<Option<u8>>) -> bool {
    if !g.is_finite() || g < sea_y {
        return true;
    }
    tile.is_some_and(is_outdoor_water_tile)
}

/// `benchWorld`'s `wet`: the raw tile under the point is water (None off the town).
pub fn bench_wet(tile: Option<u8>) -> bool {
    tile.is_some() && is_outdoor_water_tile(tile)
}

/// `colliderRoof`: the roof a ray down from `top` meets, `dist` the collider's hit distance within [`ROOF_REACH`]
/// (infinite for none); -Infinity for no roof.
pub fn collider_roof(dist: f64, top: f64) -> f64 {
    if dist.is_finite() {
        top - dist
    } else {
        f64::NEG_INFINITY
    }
}

/// A box in the scene: its two corners.
pub type SceneBox = ([f64; 3], [f64; 3]);

/// `builtBoxes`: each built pixel's buildings (pixel-local boxes) moved to the pixel's scene origin `t`.
pub fn built_boxes<'a>(pixels: impl IntoIterator<Item = ([f64; 3], &'a [SceneBox])>) -> Vec<SceneBox> {
    let mut out = Vec::new();
    for (t, buildings) in pixels {
        for (min, max) in buildings {
            out.push(([min[0] + t[0], min[1] + t[1], min[2] + t[2]], [max[0] + t[0], max[1] + t[1], max[2] + t[2]]));
        }
    }
    out
}
