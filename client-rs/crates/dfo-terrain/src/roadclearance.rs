//! Is a footprint clear of the painted road network (`src/world/road/roadClearance.js`)? Every path in a map pixel is a
//! straight band from the pixel's centre out to the edge or corner its compass bit names, a path's width wide; a box is
//! on a road when it comes within half that width of one of those segments, in its own pixel or any pixel it reaches.
//! Native world units (32768 a pixel), pixel-local to the pixel the caller names: x east, z north, (0, 0) its
//! south-west corner.

use crate::pathdata::{Paths, HALF_MP_WORLD_UNITS, MP_WORLD_UNITS, P_SIZE};
use crate::roads::{dir, MAP_H, MAP_W};

/// Half a path's painted width.
pub const PATH_HALF_WIDTH: f64 = P_SIZE / 2.0;
/// Scene metres to native units (819.2 m a pixel).
pub const UNITS_PER_METRE: f64 = MP_WORLD_UNITS / 819.2;
/// A WoD piece stands at least this far (2 m) past a road's band.
pub const WOD_PIECE_ROAD_CLEAR: f64 = 2.0 * UNITS_PER_METRE;
/// A camp's clearance past a road's band, metres.
pub const CAMP_ROAD_CLEAR_M: f64 = 4.0;
/// A WoD site's own objects stand within this of their position, metres.
pub const WOD_SITE_OBJECT_RADIUS_M: f64 = 8.0;

/// Each compass bit's segment end, a step from the centre in half-pixels (x east, z north).
const SEGMENT_ENDS: [(u8, f64, f64); 8] = [
    (dir::N, 0.0, 1.0),
    (dir::NE, 1.0, 1.0),
    (dir::E, 1.0, 0.0),
    (dir::SE, 1.0, -1.0),
    (dir::S, 0.0, -1.0),
    (dir::SW, -1.0, -1.0),
    (dir::W, -1.0, 0.0),
    (dir::NW, -1.0, 1.0),
];

/// Does the segment (ax,az)-(bx,bz) cross the rectangle [x0,x1] x [z0,z1]? Liang-Barsky clipping.
#[allow(clippy::too_many_arguments)]
pub fn segment_hits_rect(ax: f64, az: f64, bx: f64, bz: f64, x0: f64, z0: f64, x1: f64, z1: f64) -> bool {
    let (dx, dz) = (bx - ax, bz - az);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    // one clip plane: p the segment's rate across it, q the start's distance inside it
    let mut clip = |p: f64, q: f64| {
        if p == 0.0 {
            return q >= 0.0;
        }
        let r = q / p;
        if p < 0.0 {
            if r > t1 {
                return false;
            }
            if r > t0 {
                t0 = r;
            }
        } else {
            if r < t0 {
                return false;
            }
            if r < t1 {
                t1 = r;
            }
        }
        true
    };
    clip(-dx, ax - x0) && clip(dx, x1 - ax) && clip(-dz, az - z0) && clip(dz, z1 - az)
}

/// Is the box [x0,x1] x [z0,z1], pixel-local to (px, py), within `clearance` of a road or track? Only the map's
/// pixels are asked, as the JS: a mountain's huge rock box would otherwise walk thousands of empty pixels.
#[allow(clippy::too_many_arguments)]
pub fn box_near_path(
    net: Option<&Paths>,
    px: i32,
    py: i32,
    x0: f64,
    z0: f64,
    x1: f64,
    z1: f64,
    clearance: f64,
) -> bool {
    let Some(net) = net else { return false };
    let g = PATH_HALF_WIDTH + clearance;
    let (gx0, gz0, gx1, gz1) = (x0 - g, z0 - g, x1 + g, z1 + g);
    let ix0 = (-px as f64).max((gx0 / MP_WORLD_UNITS).floor());
    let ix1 = ((MAP_W as i32 - 1 - px) as f64).min((gx1 / MP_WORLD_UNITS).floor());
    let iz0 = ((py - (MAP_H as i32 - 1)) as f64).max((gz0 / MP_WORLD_UNITS).floor());
    let iz1 = (py as f64).min((gz1 / MP_WORLD_UNITS).floor());
    let mut iz = iz0;
    while iz <= iz1 {
        let mut ix = ix0;
        while ix <= ix1 {
            // north (+z) is the row above: py - 1
            let bits = net.paths_data_point(px + ix as i32, py - iz as i32);
            if bits != 0 {
                let (cx, cz) = (ix * MP_WORLD_UNITS + HALF_MP_WORLD_UNITS, iz * MP_WORLD_UNITS + HALF_MP_WORLD_UNITS);
                for (bit, sx, sz) in SEGMENT_ENDS {
                    if bits & bit != 0
                        && segment_hits_rect(
                            cx,
                            cz,
                            cx + sx * HALF_MP_WORLD_UNITS,
                            cz + sz * HALF_MP_WORLD_UNITS,
                            gx0,
                            gz0,
                            gx1,
                            gz1,
                        )
                    {
                        return true;
                    }
                }
            }
            ix += 1.0;
        }
        iz += 1.0;
    }
    false
}

/// A point with a radius, pixel-local: boxNearPath over its square.
pub fn point_near_path(net: Option<&Paths>, px: i32, py: i32, x: f64, z: f64, radius: f64) -> bool {
    box_near_path(net, px, py, x, z, x, z, radius)
}

/// World of Daggerfall's terrain layouts (rock fields bar the cave, and mountains) filter piece by piece; every other
/// site goes whole or not at all. The JS's `^WOD_(?:Rocks_(?!Cave)|Mountain_)`.
pub fn wod_piecewise(prefab_name: &str) -> bool {
    match prefab_name.strip_prefix("WOD_") {
        Some(r) => r.strip_prefix("Rocks_").is_some_and(|t| !t.starts_with("Cave")) || r.starts_with("Mountain_"),
        None => false,
    }
}

/// A site's rect in terrain tiles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// A site's footprint in tiles, max-exclusive: [x_min, x_max, y_min, y_max].
pub type Footprint = [f64; 4];

/// wodSiteFootprint: the rect and every object at the placement's own position (`objs` its offsets [x east, z north],
/// metres), each grown by the site margin.
pub fn wod_site_footprint(objs: &[[f64; 2]], rect: &TileRect, tile_metres: f64) -> Footprint {
    let (mut x_min, mut x_max, mut y_min, mut y_max) = (rect.x, rect.x + rect.width, rect.y, rect.y + rect.height);
    let m = WOD_SITE_OBJECT_RADIUS_M / tile_metres;
    for o in objs {
        let (x, y) = (rect.x + o[0] / tile_metres, rect.y + o[1] / tile_metres);
        x_min = x_min.min((x - m).floor());
        x_max = x_max.max((x + m).ceil());
        y_min = y_min.min((y - m).floor());
        y_max = y_max.max((y + m).ceil());
    }
    [x_min, x_max, y_min, y_max]
}

/// wodSiteClear: is a whole-site WoD layout clear of the roads? The piecewise kinds answer true here.
pub fn wod_site_clear(
    net: Option<&Paths>,
    px: i32,
    py: i32,
    prefab_name: &str,
    objs: &[[f64; 2]],
    rect: &TileRect,
    tile_metres: f64,
) -> bool {
    if net.is_none() || wod_piecewise(prefab_name) {
        return true;
    }
    let r = WOD_SITE_OBJECT_RADIUS_M * UNITS_PER_METRE;
    objs.iter().all(|o| {
        let x = (rect.x * tile_metres + o[0]) * UNITS_PER_METRE;
        let z = (rect.y * tile_metres + o[1]) * UNITS_PER_METRE;
        !point_near_path(net, px, py, x, z, r)
    })
}
