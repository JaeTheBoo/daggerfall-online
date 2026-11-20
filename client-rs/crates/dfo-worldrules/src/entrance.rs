//! src/world/locationEntrance.js: where a player lands on arriving at a place (StreamingWorld.PositionPlayerToLocation):
//! the side picked, the point just outside it facing in, or the nearest start marker for a town or a ship.

use dfo_motor::jsmath::{floor, hypot3, min};

/// RMBLayout.RMBSide: a block's side in the scene's metres (4096 * GlobalScale).
pub const RMB_SIDE: f64 = 4096.0 * 0.025;
/// RMBLayout.RMBTileSide: a ground tile's side.
pub const RMB_TILE_SIDE: f64 = RMB_SIDE / 16.0;
/// The landing stands this far outside the location's area.
pub const EXTRA_DISTANCE: f64 = RMB_SIDE * 0.1;
/// The editor flats' archive; record 10 is a start marker.
pub const EDITOR_FLATS_ARCHIVE: u32 = 199;
pub const START_MARKER_RECORD: u32 = 10;
/// DFRegion.LocationTypes the landing reads.
pub const LOCATION_TYPE_TOWN_CITY: i64 = 0;
pub const LOCATION_TYPE_HOME_YOUR_SHIPS: i64 = 14;

/// One side of a location: its name, the way out from the centre, and the facing (degrees) back into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocationSide {
    pub name: &'static str,
    pub dx: f64,
    pub dz: f64,
    pub facing: f64,
}

/// The four sides in DFU's Random.Range(0, 4) order: north, south, east, west.
pub const LOCATION_SIDES: [LocationSide; 4] = [
    LocationSide { name: "north", dx: 0.0, dz: 1.0, facing: 180.0 },
    LocationSide { name: "south", dx: 0.0, dz: -1.0, facing: 0.0 },
    LocationSide { name: "east", dx: 1.0, dz: 0.0, facing: 270.0 },
    LocationSide { name: "west", dx: -1.0, dz: 0.0, facing: 90.0 },
];

/// A flat of a block, in the block's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockFlat {
    pub archive: u32,
    pub record: u32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// A block's origin in the location and its flats.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockFlats {
    pub origin_x: f64,
    pub origin_z: f64,
    pub flats: Vec<BlockFlat>,
}

/// Every start marker of the location's blocks, location-local.
pub fn location_start_markers(blocks: &[BlockFlats]) -> Vec<[f64; 3]> {
    blocks
        .iter()
        .flat_map(|b| {
            b.flats
                .iter()
                .filter(|f| f.archive == EDITOR_FLATS_ARCHIVE && f.record == START_MARKER_RECORD)
                .map(move |f| [f.x + b.origin_x, f.y, f.z + b.origin_z])
        })
        .collect()
}

/// The side pick: an index into `LOCATION_SIDES`. With where the player left (`travel_start`) and where the
/// destination puts them (`world_pos`), a side facing the way they came is likelier; otherwise any of the four.
pub fn pick_location_side(
    travel_start: Option<(f64, f64)>,
    world_pos: Option<(f64, f64)>,
    roll: &mut dyn FnMut() -> f64,
) -> usize {
    let mut rnd = |n: f64| min(n - 1.0, floor(roll() * n));
    let (Some(s), Some(w)) = (travel_start, world_pos) else { return rnd(4.0) as usize };
    let dx = w.0.trunc() - s.0.trunc();
    let dz = w.1.trunc() - s.1.trunc();
    if dx == 0.0 && dz == 0.0 {
        return rnd(4.0) as usize;
    }
    let (px, pz) = (dx.abs(), dz.abs());
    let random = rnd(px + pz);
    let side_x = if dx > 0.0 { 3 } else { 2 };
    let side_z = if dz > 0.0 { 1 } else { 0 };
    if px > pz {
        if random < px {
            side_x
        } else {
            side_z
        }
    } else if random < pz {
        side_z
    } else {
        side_x
    }
}

/// Where the player lands: the position, the yaw in radians, the side's name, whether a start marker was taken,
/// and the outside point of the same side.
#[derive(Clone, Debug, PartialEq)]
pub struct Landing {
    pub pos: [f64; 3],
    pub yaw: f64,
    pub side: &'static str,
    pub used_start_marker: bool,
    pub edge: [f64; 3],
}

/// What the landing needs besides the roll.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LandingAsk {
    pub map_width: f64,
    pub map_height: f64,
    pub origin: [f64; 3],
    pub start_markers: Vec<[f64; 3]>,
    pub use_nearest_start_marker: bool,
    pub travel_start: Option<(f64, f64)>,
    pub world_pos: Option<(f64, f64)>,
}

/// PositionPlayerToLocation: just outside the picked side facing in, or the start marker nearest that point.
pub fn position_player_to_location(ask: &LandingAsk, roll: &mut dyn FnMut() -> f64) -> Landing {
    let side = LOCATION_SIDES[pick_location_side(ask.travel_start, ask.world_pos, roll)];
    let half_w = ask.map_width * 0.5 * RMB_SIDE;
    let half_h = ask.map_height * 0.5 * RMB_SIDE;
    let o = ask.origin;
    let centre = [o[0] + half_w, o[1], o[2] + half_h];
    let out =
        [centre[0] + side.dx * (half_w + EXTRA_DISTANCE), centre[1], centre[2] + side.dz * (half_h + EXTRA_DISTANCE)];
    let yaw = (side.facing * std::f64::consts::PI) / 180.0;
    if ask.use_nearest_start_marker {
        let mut best: Option<[f64; 3]> = None;
        let mut best_dist = f64::INFINITY;
        for m in &ask.start_markers {
            let world = [m[0] + o[0], m[1] + o[1], m[2] + o[2]];
            let d = hypot3(world[0] - out[0], world[1] - out[1], world[2] - out[2]);
            if d < best_dist {
                best_dist = d;
                best = Some(world);
            }
        }
        if let Some(pos) = best {
            return Landing { pos, yaw, side: side.name, used_start_marker: true, edge: out };
        }
    }
    Landing { pos: out, yaw, side: side.name, used_start_marker: false, edge: out }
}

/// The two booleans a location's type sets: land on the nearest start marker (a town or a ship), and stand on
/// the ground (all but a ship).
pub fn entrance_options_for_location_type(location_type: i64) -> (bool, bool) {
    (
        location_type == LOCATION_TYPE_TOWN_CITY || location_type == LOCATION_TYPE_HOME_YOUR_SHIPS,
        location_type != LOCATION_TYPE_HOME_YOUR_SHIPS,
    )
}

/// The outer PositionPlayerToLocation: a location's block size and type to a landing and its `grounded` flag.
/// `exterior` is the location's `(width, height)` in blocks, `None` when no location stands there.
#[allow(clippy::too_many_arguments)]
pub fn location_arrival_landing(
    exterior: Option<(f64, f64)>,
    location_type: i64,
    origin: [f64; 3],
    start_markers: Vec<[f64; 3]>,
    travel_start: Option<(f64, f64)>,
    world_pos: Option<(f64, f64)>,
    roll: &mut dyn FnMut() -> f64,
) -> Option<(Landing, bool)> {
    let (w, h) = exterior?;
    let (use_nearest, grounded) = entrance_options_for_location_type(location_type);
    let ask = LandingAsk {
        map_width: w,
        map_height: h,
        origin,
        start_markers,
        use_nearest_start_marker: use_nearest,
        travel_start,
        world_pos,
    };
    Some((position_player_to_location(&ask, roll), grounded))
}
