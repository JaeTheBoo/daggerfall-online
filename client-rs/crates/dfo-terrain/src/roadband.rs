//! How much room the roads leave a point (`src/world/road/roadBand.js`): the distance from a point to the nearest
//! painted road band, capped at a reach, in scene metres pixel-local to the pixel named (x east, z north). On the Bay's
//! table a road is the straight arms its compass draws (and a crossing's join); past it, the curve the byte draws.

use crate::arenaroads::LayerKind;
use crate::pathdata::{Paths, MP_WORLD_UNITS};
use crate::roadclearance::{point_near_path, PATH_HALF_WIDTH, UNITS_PER_METRE};
use crate::roadcurves::{curve_distance, CURVE_DIM};
use crate::roads::{dir, MAP_H, MAP_W};
use crate::surface::hypot;

/// Half a path's width, metres.
pub const PATH_HALF_M: f64 = PATH_HALF_WIDTH / UNITS_PER_METRE;
const PIXEL_M: f64 = MP_WORLD_UNITS / UNITS_PER_METRE;
const HALF_M: f64 = PIXEL_M / 2.0;
const TILE_M: f64 = PIXEL_M / CURVE_DIM;

/// Each compass bit's arm, a step from the centre in half-pixels (x east, z north).
pub const ARMS: [(u8, f64, f64); 8] = [
    (dir::N, 0.0, 1.0),
    (dir::NE, 1.0, 1.0),
    (dir::E, 1.0, 0.0),
    (dir::SE, 1.0, -1.0),
    (dir::S, 0.0, -1.0),
    (dir::SW, -1.0, -1.0),
    (dir::W, -1.0, 0.0),
    (dir::NW, -1.0, 1.0),
];

fn on_map(x: i32, y: i32) -> bool {
    // BAY-OWN: Basic Roads' table is the Bay's own
    (0..MAP_W as i32).contains(&x) && (0..MAP_H as i32).contains(&y)
}

/// roadRoom: the room (metres) between (x, z) and the nearest road band, at most `reach`; 0 on a band.
pub fn road_room(net: Option<&Paths>, px: i32, py: i32, x: f64, z: f64, reach: f64) -> f64 {
    let Some(net) = net.filter(|_| reach > 0.0) else {
        return if reach.is_nan() { reach } else { reach.max(0.0) };
    };
    let g = PATH_HALF_M + reach;
    let (ix0, ix1) = (((x - g) / PIXEL_M).floor() as i32, ((x + g) / PIXEL_M).floor() as i32);
    let (iz0, iz1) = (((z - g) / PIXEL_M).floor() as i32, ((z + g) / PIXEL_M).floor() as i32);
    let mut room = reach;
    for iz in iz0..=iz1 {
        for ix in ix0..=ix1 {
            // north (+z) is the row above: py - 1
            let (mx, my) = (px + ix, py - iz);
            let (fx, fz) = (ix as f64, iz as f64);
            if !on_map(mx, my) {
                let byte = |k| net.past.map_or(0, |l| l.byte(k, mx, my));
                let (r, t) = (byte(LayerKind::Roads), byte(LayerKind::Tracks));
                if r == 0 && t == 0 {
                    continue;
                }
                // the point in that pixel's tile frame
                let (tx, tz) = ((x - fx * PIXEL_M) / TILE_M, (z - fz * PIXEL_M) / TILE_M);
                let dist = |b: u8| if b != 0 { curve_distance(b, tx, tz) } else { f64::INFINITY };
                let d = dist(r).min(dist(t)) * TILE_M - PATH_HALF_M;
                if d < room {
                    room = d.max(0.0);
                }
                continue;
            }
            // and a crossing's join on it
            let bits = net.paths_data_point(mx, my) | net.past.map_or(0, |l| l.join_byte(mx, my));
            if bits == 0 {
                continue;
            }
            // the point from that pixel's centre
            let (qx, qz) = (x - (fx * PIXEL_M + HALF_M), z - (fz * PIXEL_M + HALF_M));
            for (bit, sx, sz) in ARMS {
                if bits & bit == 0 {
                    continue;
                }
                let (ex, ez) = (sx * HALF_M, sz * HALF_M);
                let t = ((qx * ex + qz * ez) / (ex * ex + ez * ez)).clamp(0.0, 1.0);
                let d = hypot(&[qx - t * ex, qz - t * ez]) - PATH_HALF_M;
                if d < room {
                    room = d.max(0.0);
                }
            }
        }
    }
    room
}

/// nearRoad: is (x, z), native units pixel-local, within `radius` of a road? The table's own test on the Bay, the
/// band's room past it.
pub fn near_road(net: Option<&Paths>, px: i32, py: i32, x: f64, z: f64, radius: f64) -> bool {
    if net.is_none() {
        return false;
    }
    if on_map(px, py) {
        return point_near_path(net, px, py, x, z, radius);
    }
    let reach = radius / UNITS_PER_METRE;
    road_room(net, px, py, x / UNITS_PER_METRE, z / UNITS_PER_METRE, reach) < reach
}
