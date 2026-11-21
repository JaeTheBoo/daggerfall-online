//! src/systems/travel/travelPaths.js: Travel Options' path following (TravelOptionsMod.cs) - the compass point a yaw falls in,
//! the pixel a direction steps to, which of a pixel's path edges the player stands on, and the junction's turn.
//!
//! The path data's bytes and its reads (`pathsDataPoint`, `roadsDataPoint`) are the host's (src/world/road/pathData.js).

use crate::js::to_int32;

/// The compass bits a pixel's path byte carries.
pub const N: i32 = 128;
pub const NE: i32 = 64;
pub const E: i32 = 32;
pub const SE: i32 = 16;
pub const S: i32 = 8;
pub const SW: i32 = 4;
pub const W: i32 = 2;
pub const NW: i32 = 1;
/// A map pixel's world units, half of it, a terrain tile, a path's width.
pub const MP_WORLD_UNITS: f64 = 32768.0;
pub const HALF_MP_WORLD_UNITS: f64 = MP_WORLD_UNITS / 2.0;
pub const T_SIZE: f64 = MP_WORLD_UNITS / 128.0;
pub const P_SIZE: f64 = T_SIZE * 2.0;
/// The band across a pixel's middle.
pub const MID_LO: f64 = HALF_MP_WORLD_UNITS - T_SIZE;
pub const MID_HI: f64 = HALF_MP_WORLD_UNITS + T_SIZE;
/// Half of 45 degrees: the half-width of a compass point.
pub const ANG_UNIT: f64 = 22.5;
/// The LocationPause setting's modes.
pub const LOC_PAUSE_OFF: i32 = 0;
pub const LOC_PAUSE_NEAR: i32 = 1;
pub const LOC_PAUSE_ENTER: i32 = 2;
/// The circumnavigation speed ceiling.
pub const MAX_CIRCUMNAVIGATION_ACCEL: f64 = 15.0;
/// The Bay's map height in pixels (MapsFile's rows).
const MAP_H: f64 = 500.0;

/// `sameCompass()`: the road network's eight values are these (src/world/road/roadNetwork.js DIR) - always.
pub fn same_compass() -> bool {
    true
}

/// `mapPixelWorldOrigin(x, y)`: the pixel's south-west corner in world units. BAY-OWN: MapsFile's 499 - y, the
/// mod's own mapping.
pub fn map_pixel_world_origin(x: f64, y: f64) -> (f64, f64) {
    (x * MP_WORLD_UNITS, (MAP_H - 1.0 - y) * MP_WORLD_UNITS)
}

/// `normalisedYaw(yawDegrees, invert)`: degrees clockwise from north in [0, 360); `invert` the way the player came.
pub fn normalised_yaw(yaw_degrees: f64, invert: bool) -> f64 {
    let mut yaw = (yaw_degrees + if invert { 180.0 } else { 0.0 }) % 360.0;
    if yaw < 0.0 {
        yaw += 360.0;
    }
    yaw
}

/// `directionOfYaw(yaw)`: the compass point, with the mod's own inclusive cardinals and exclusive diagonals; 0 none.
pub fn direction_of_yaw(yaw: f64) -> i32 {
    let a = ANG_UNIT;
    let within = |c: f64| yaw >= c - a && yaw <= c + a;
    let inside = |c: f64| yaw > c - a && yaw < c + a;
    if (yaw >= 360.0 - a && yaw <= 360.0) || (yaw >= 0.0 && yaw <= a) {
        N
    } else if within(90.0) {
        E
    } else if within(180.0) {
        S
    } else if within(270.0) {
        W
    } else if inside(45.0) {
        NE
    } else if inside(135.0) {
        SE
    } else if inside(225.0) {
        SW
    } else if inside(315.0) {
        NW
    } else {
        0
    }
}

/// `targetPixel(direction, x, y)`: the pixel a direction steps to (map y counts south); any other value the pixel.
pub fn target_pixel(direction: f64, x: f64, y: f64) -> (f64, f64) {
    let d = if direction.fract() == 0.0 && direction.abs() <= 255.0 { direction as i32 } else { 0 };
    match d {
        N => (x, y - 1.0),
        NE => (x + 1.0, y - 1.0),
        E => (x + 1.0, y),
        SE => (x + 1.0, y + 1.0),
        S => (x, y + 1.0),
        SW => (x - 1.0, y + 1.0),
        W => (x - 1.0, y),
        NW => (x - 1.0, y - 1.0),
        _ => (x, y),
    }
}

/// `countSetBits(n)`: the bits set in the low byte.
pub fn count_set_bits(n: f64) -> i32 {
    (to_int32(n) & 0xff).count_ones() as i32
}

/// `playerOnPath(pathsDataPt, x, z)`: which of the pixel's path edges the player (pixel-local world units) stands
/// on, as a mask - the mod's asymmetries carried.
pub fn player_on_path(paths_data_pt: f64, x: f64, z: f64) -> i32 {
    let data = to_int32(paths_data_pt) & 0xff;
    if data == 0 {
        return 0;
    }
    let mut on = 0;
    let has = |b: i32| data & b != 0;
    if has(N) && x > MID_LO && x < MID_HI && z > MID_LO {
        on |= N;
    }
    if has(E) && z > MID_LO && z < MID_HI && x > MID_LO {
        on |= E;
    }
    if has(S) && x > MID_LO && x < MID_HI && z < MID_HI {
        on |= S;
    }
    if has(W) && z > MID_LO && z < MID_HI && x < MID_HI {
        on |= W;
    }
    if has(NE) && (x - z).abs() < P_SIZE && x > MID_LO {
        on |= NE;
    }
    if has(SW) && (x - z).abs() < P_SIZE && x < MID_HI {
        on |= SW;
    }
    if has(NW) && (x - (MP_WORLD_UNITS - z)).abs() < P_SIZE && x < MID_HI {
        on |= NW;
    }
    if has(SE) && (x - (MP_WORLD_UNITS - z)).abs() < P_SIZE && x > MID_LO {
        on |= SE;
    }
    on
}

/// `playerOnPathAt(pathsDataPt, worldX, worldZ, mapPixelX, mapPixelY)`: the same from a world position.
pub fn player_on_path_at(paths_data_pt: f64, world_x: f64, world_z: f64, px: f64, py: f64) -> i32 {
    let (ox, oz) = map_pixel_world_origin(px, py);
    player_on_path(paths_data_pt, world_x - ox, world_z - oz)
}

/// `nextPathDirection(pathsDataPt, playerDirection, fromDirection)`: the junction's turn, the mod's search with its
/// quirks (a shift by the search counter, the wrap, nine tries), answered raw.
pub fn next_path_direction(paths_data_pt: f64, player_direction: f64, from_direction: f64) -> i32 {
    let data = to_int32(paths_data_pt) & 0xff;
    let dir = data & to_int32(player_direction);
    if dir != 0 {
        return dir;
    }
    let mut from = to_int32(from_direction) & 0xff;
    let mut sc = 1;
    let mut clockwise = sc % 2 == 0;
    let mut dir = (data ^ from) & 0xff;
    while (dir & 0xff).count_ones() != 1 && sc < 9 {
        from = (if clockwise { from >> sc } else { from << sc }) & 0xff;
        if from == 0 {
            from = if clockwise { 128 } else { 1 };
        }
        sc += 1;
        clockwise = sc % 2 == 0;
        dir = (data ^ from) & 0xff;
    }
    dir
}
