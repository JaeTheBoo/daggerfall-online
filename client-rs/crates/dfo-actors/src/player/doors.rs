//! The collider-free rules of `src/player/enterExit.js`: a static door's world centre, normal and trigger box, and
//! the landings picked from doors and markers. The probes that read the collider (floorLanding, levelGroundAt, the
//! void rescues) need `dfo_motor`'s collider and its fixtures; `dfo_scene::interior` holds interiorLanding's
//! probe-free form for the scene.

use crate::shared::jsmath;

/// motor.js `CAPSULE_RADIUS` and `CAPSULE_HEIGHT`.
pub const CAPSULE_RADIUS: f64 = 0.35;
pub const CAPSULE_HEIGHT: f64 = 1.8;
pub const ENTER_DOOR_OFFSET: f64 = CAPSULE_RADIUS + 0.4;
pub const EXIT_DOOR_OFFSET: f64 = CAPSULE_RADIUS * 3.0;
pub const MARKER_UP_OFFSET: f64 = CAPSULE_HEIGHT * 0.6;
pub const DUNGEON_EXIT_OFFSET: f64 = CAPSULE_RADIUS + 0.1;
pub const LADDER_MODEL_ID: f64 = 41409.0;
pub const LADDER_HALF: f64 = 1.6;
pub const NOTHING_OF_VALUE_TEXT: &str = "This house has nothing of value.";
pub const INTERIOR_VOID_TEXT: &str = "There was no floor beneath you. You are back at the door.";
pub const DUNGEON_VOID_TEXT: &str = "There was no floor beneath you. You are back at the entrance.";
pub const INTERIOR_VOID_DROP: f64 = 10.0;

/// A static door: its model matrix (column-major), centre, normal and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Door {
    pub matrix: [f64; 16],
    pub centre: [f64; 3],
    pub normal: [f64; 3],
    pub size: [f64; 3],
}

/// `doorWorldPosition(door)`.
pub fn door_world_position(d: &Door) -> [f64; 3] {
    let (m, [x, y, z]) = (&d.matrix, d.centre);
    [
        m[0] * x + m[4] * y + m[8] * z + m[12],
        m[1] * x + m[5] * y + m[9] * z + m[13],
        m[2] * x + m[6] * y + m[10] * z + m[14],
    ]
}

/// `doorWorldNormal(door)`: the rotated unit normal.
pub fn door_world_normal(d: &Door) -> [f64; 3] {
    let (m, [nx, ny, nz]) = (&d.matrix, d.normal);
    let x = m[0] * nx + m[4] * ny + m[8] * nz;
    let y = m[1] * nx + m[5] * ny + m[9] * nz;
    let z = m[2] * nx + m[6] * ny + m[10] * nz;
    let l = jsmath::hypot3(x, y, z);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [x / l, y / l, z / l]
}

/// `doorWorldAabb(door)`: `(min, max)`, padded square in x and z.
pub fn door_world_aabb(d: &Door) -> ([f64; 3], [f64; 3]) {
    let c = door_world_position(d);
    let h = [d.size[0] / 2.0 + 0.25, d.size[1] / 2.0 + 0.25, d.size[2] / 2.0 + 0.25];
    let e = jsmath::max(h[0], h[2]);
    ([c[0] - e, c[1] - h[1], c[2] - e], [c[0] + e, c[1] + h[1], c[2] + e])
}

fn d2(a: [f64; 3], p: [f64; 3]) -> f64 {
    let (dx, dy, dz) = (a[0] - p[0], a[1] - p[1], a[2] - p[2]);
    dx * dx + dy * dy + dz * dz
}

/// `closest`: the index of the point nearest `p` (strict `<`, the first on a tie).
fn closest(points: &[[f64; 3]], p: [f64; 3]) -> Option<usize> {
    let (mut best, mut best_d) = (None, f64::INFINITY);
    for (i, q) in points.iter().enumerate() {
        let d = d2(*q, p);
        if d < best_d {
            best_d = d;
            best = Some(i);
        }
    }
    best
}

/// `byDistance`: indices nearest first, stable.
fn by_distance(points: &[[f64; 3]], p: [f64; 3]) -> Vec<usize> {
    let mut v: Vec<(usize, f64)> = points.iter().enumerate().map(|(i, q)| (i, d2(*q, p))).collect();
    // a NaN distance compares equal, as the JS comparator's NaN does
    v.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    v.into_iter().map(|e| e.0).collect()
}

fn ahead(p: [f64; 3], n: [f64; 3], k: f64) -> [f64; 3] {
    [p[0] + n[0] * k, p[1] + n[1] * k, p[2] + n[2] * k]
}

/// `interiorLanding(exteriorDoorPos, enterMarkers, interiorDoors, standsAt)`: in front of the interior door nearest
/// the enter marker nearest the door used, or over a marker. With `stands_at`, the first such place it accepts.
pub fn interior_landing(
    exterior_door_pos: [f64; 3],
    enter_markers: &[[f64; 3]],
    interior_doors: &[Door],
    stands_at: Option<&mut dyn FnMut([f64; 3]) -> bool>,
) -> Option<[f64; 3]> {
    let marker = closest(enter_markers, exterior_door_pos);
    let check = marker.map_or(exterior_door_pos, |i| enter_markers[i]);
    let pos: Vec<[f64; 3]> = interior_doors.iter().map(door_world_position).collect();
    let nrm: Vec<[f64; 3]> = interior_doors.iter().map(door_world_normal).collect();
    if let Some(stands) = stands_at {
        for i in by_distance(&pos, check) {
            let at = ahead(pos[i], nrm[i], ENTER_DOOR_OFFSET);
            if stands(at) {
                return Some(at);
            }
        }
        for i in by_distance(enter_markers, exterior_door_pos) {
            let m = enter_markers[i];
            let at = [m[0], m[1] + MARKER_UP_OFFSET, m[2]];
            if stands(at) {
                return Some(at);
            }
        }
        return None;
    }
    if let Some(i) = closest(&pos, check) {
        return Some(ahead(pos[i], nrm[i], ENTER_DOOR_OFFSET));
    }
    marker.map(|i| [enter_markers[i][0], enter_markers[i][1] + MARKER_UP_OFFSET, enter_markers[i][2]])
}

/// A door picked: its world centre, normal and index.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorPick {
    pub pos: [f64; 3],
    pub normal: [f64; 3],
    pub index: usize,
}

/// `closestDoorTo(pos, doors)`: by straight-line distance.
pub fn closest_door_to(pos: [f64; 3], doors: &[Door]) -> Option<DoorPick> {
    let (mut best, mut min_d) = (None, f64::INFINITY);
    for (i, door) in doors.iter().enumerate() {
        let c = door_world_position(door);
        let d = jsmath::hypot3(c[0] - pos[0], c[1] - pos[1], c[2] - pos[2]);
        if d < min_d {
            min_d = d;
            best = Some(DoorPick { pos: c, normal: door_world_normal(door), index: i });
        }
    }
    best
}

/// `findLowestOuterInteriorDoor(doors, interiorOrigin)`: the lowest door, the farthest out among the lowest.
pub fn find_lowest_outer_interior_door(doors: &[Door], origin: [f64; 3]) -> Option<DoorPick> {
    let (mut best, mut lowest, mut farthest) = (None, f64::INFINITY, 0.0);
    for (i, door) in doors.iter().enumerate() {
        let c = door_world_position(door);
        let dist = jsmath::hypot2(c[0] - origin[0], c[2] - origin[2]);
        if c[1] <= lowest && dist > farthest {
            best = Some(DoorPick { pos: c, normal: door_world_normal(door), index: i });
            lowest = c[1];
            farthest = dist;
        }
    }
    best
}

/// `dungeonEntranceLanding(entranceDoors)`: in front of the lowest entrance door, and its normal.
pub fn dungeon_entrance_landing(doors: &[Door]) -> Option<([f64; 3], [f64; 3])> {
    let (mut best, mut best_y) = (None, f64::INFINITY);
    for door in doors {
        let p = door_world_position(door);
        if p[1] < best_y {
            best_y = p[1];
            best = Some((p, door_world_normal(door)));
        }
    }
    best.map(|(p, n)| (ahead(p, n, DUNGEON_EXIT_OFFSET), n))
}

/// `repositionFeetY(terrainY, centreY, height)`: the feet at least 0.15 over the terrain.
pub fn reposition_feet_y(terrain_y: f64, centre_y: f64, height: f64) -> f64 {
    let min_feet = (if terrain_y.is_finite() { terrain_y } else { f64::NEG_INFINITY }) + 0.15;
    jsmath::max(min_feet, centre_y - height / 2.0)
}

/// A ladder marker: its type and position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    pub kind: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// `climbLadder(playerPos, markers, markerTypes, ladder)`: the top marker when below it, else the bottom when above.
pub fn climb_ladder(
    player: [f64; 3],
    markers: &[Marker],
    ladder_top: f64,
    ladder_bottom: f64,
    ladder: Option<&[f64; 16]>,
) -> Option<[f64; 3]> {
    let closest_of = |kind: f64, to: [f64; 3]| {
        let (mut best, mut bd) = (None::<&Marker>, f64::INFINITY);
        for m in markers.iter().filter(|m| m.kind == kind) {
            let d = d2([m.x, m.y, m.z], to);
            if d < bd {
                bd = d;
                best = Some(m);
            }
        }
        best
    };
    let head = ladder.map_or(player, |l| [l[12], l[13] + LADDER_HALF, l[14]]);
    let foot = ladder.map_or(player, |l| [l[12], l[13] - LADDER_HALF, l[14]]);
    if let Some(t) = closest_of(ladder_top, head).filter(|t| player[1] < t.y) {
        return Some([t.x, t.y, t.z]);
    }
    closest_of(ladder_bottom, foot).filter(|b| player[1] > b.y).map(|b| [b.x, b.y, b.z])
}

/// `exteriorLanding(playerPos, buildingDoors)`: in front of the nearest building door.
pub fn exterior_landing(player: [f64; 3], doors: &[Door]) -> Option<[f64; 3]> {
    let pos: Vec<[f64; 3]> = doors.iter().map(door_world_position).collect();
    let i = closest(&pos, player)?;
    Some(ahead(pos[i], door_world_normal(&doors[i]), EXIT_DOOR_OFFSET))
}
