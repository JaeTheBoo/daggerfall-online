//! src/world/superDungeon/sdHall.js's rules: whether a point stands before an Ending-stone's face, the stones' handles' and
//! the plaques' press boxes (the dungeon's frame), and the floors the Concord adds to the edge's. And
//! src/world/superDungeon/sdOrreryModel.js's `SD_ORRERY_MODE_B`.
//!
//! Left out: the hall's meshes and frames (dfo-scene's `sd::hall`), and the orrery's ring poses (`ringPoseInto`,
//! dfo-scene's `sd::orrery::ring_pose`).

use dfo_motor::jsmath;

use super::steps::Floor;

/// src/net/superDungeon/sdBrain.js: the realm's origin in the dungeon's frame, the Orrery's centre and radius, and the
/// stones' ring.
pub const SD_REALM_ORIGIN: [f64; 3] = [25.6, 0.0, 25.6];
pub const SD_ORRERY: (f64, f64, f64) = (0.0, 42.0, 18.0);
pub const SD_STONE_RING_R: f64 = 11.0;
/// The six stones' bearings from +z, degrees.
pub const SD_STONE_BEARINGS_DEG: [f64; 6] = [30.0, 90.0, 150.0, 210.0, 270.0, 330.0];
/// A stone's slab: across its face, through it, and tall (m).
pub const SD_STONE_W: f64 = 1.6;
pub const SD_STONE_D: f64 = 0.7;
pub const SD_STONE_H: f64 = 2.6;
/// The handles: their height, how far they stand out, how far in from the face's edges, and their box's half-size.
pub const SD_HANDLE_Y: f64 = 1.2;
pub const SD_HANDLE_OUT: f64 = 0.14;
pub const SD_HANDLE_INSET: f64 = 0.14;
pub const SD_HANDLE_REACH: f64 = 0.25;
/// The plaques: their ring, size, post, and bearings from +z (degrees).
pub const SD_PLAQUE_R: f64 = 16.4;
pub const SD_PLAQUE_W: f64 = 1.0;
pub const SD_PLAQUE_H: f64 = 0.7;
pub const SD_PLAQUE_POST: f64 = 0.95;
pub const SD_PLAQUE_BEARINGS: [f64; 6] = [200.0, 240.0, 300.0, 60.0, 120.0, 160.0];
/// The first step and the bridge the Concord lays to it from the hall's rim.
pub const SD_FIRST_STEP: (f64, f64, f64) = (0.0, 72.0, 3.0);
pub const SD_BRIDGE_X: f64 = 0.0;
pub const SD_BRIDGE_Z0: f64 = SD_ORRERY.1 + SD_ORRERY.2 - 0.5;
pub const SD_BRIDGE_Z1: f64 = SD_FIRST_STEP.1 - SD_FIRST_STEP.2 + 0.5;
pub const SD_BRIDGE_HALF_W: f64 = 1.5;
/// `SD_HALL_FLOORS`: the floors the Concord adds to the edge's - the bridge's band and the first step's disc.
pub const SD_HALL_FLOORS: [Floor; 2] = [
    Floor::Band { x: SD_BRIDGE_X, z0: SD_BRIDGE_Z0, z1: SD_BRIDGE_Z1, half_w: SD_BRIDGE_HALF_W },
    Floor::Disc { x: SD_FIRST_STEP.0, z: SD_FIRST_STEP.1, r: SD_FIRST_STEP.2 },
];
/// src/world/superDungeon/sdOrreryModel.js: whether the rings follow their stones (mode B) - false, mode A ships.
pub const SD_ORRERY_MODE_B: bool = false;

/// An activation box, the dungeon's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

type V3 = [f64; 3];
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn deg(d: f64) -> f64 {
    (d * std::f64::consts::PI) / 180.0
}
/// src/net/superDungeon/sdBrain.js `realmToDungeon`.
fn realm_to_dungeon(p: V3) -> V3 {
    [SD_REALM_ORIGIN[0] + p[0], SD_REALM_ORIGIN[1] + p[1], SD_REALM_ORIGIN[2] + p[2]]
}

/// `stoneFrame`: stone `i`'s foot, the way its face looks, and the right of one who faces it.
fn stone_frame(i: usize) -> Option<(V3, V3, V3)> {
    let b = deg(*SD_STONE_BEARINGS_DEG.get(i)?);
    let (px, pz) = (SD_ORRERY.0 + SD_STONE_RING_R * jsmath::sin(b), SD_ORRERY.1 + SD_STONE_RING_R * jsmath::cos(b));
    let n = [-jsmath::sin(b), 0.0, -jsmath::cos(b)];
    Some(([px, 0.0, pz], n, [-n[2], 0.0, n[0]]))
}
/// `stonePoint`: the point on a stone's face `right` across, `up` high, `out` before it.
fn stone_point(i: usize, right: f64, up: f64, out: f64) -> Option<V3> {
    let (at, n, r) = stone_frame(i)?;
    Some(add(add(add(at, mul(n, SD_STONE_D / 2.0 + out)), mul(r, right)), [0.0, up, 0.0]))
}

/// `beforeStone`: whether a point of the realm's floor (x, z) stands before stone `i`'s face. None: no such stone.
pub fn before_stone(i: usize, x: f64, z: f64) -> Option<bool> {
    let (at, n, _) = stone_frame(i)?;
    Some((x - at[0]) * n[0] + (z - at[2]) * n[2] > SD_STONE_D / 2.0)
}

/// `handleFoot`: a handle's foot (the realm's frame), `side` 1 the forward handle and -1 the back.
pub fn handle_foot(i: usize, side: f64) -> Option<V3> {
    stone_point(i, side * (SD_STONE_W / 2.0 - SD_HANDLE_INSET), SD_HANDLE_Y - 0.11, SD_HANDLE_OUT / 2.0)
}

/// `handleBox`: a handle's activation box. None: no such stone.
pub fn handle_box(i: usize, side: f64) -> Option<Aabb> {
    let c = realm_to_dungeon(add(handle_foot(i, side)?, [0.0, 0.11, 0.0]));
    let r = SD_HANDLE_REACH;
    Some(Aabb { min: [c[0] - r, c[1] - r, c[2] - r], max: [c[0] + r, c[1] + r, c[2] + r] })
}

/// `plaqueBox`: plaque `k`'s activation box (NaN across for no such plaque, as the JS reads it).
pub fn plaque_box(k: usize) -> Aabb {
    let b = deg(SD_PLAQUE_BEARINGS.get(k).copied().unwrap_or(f64::NAN));
    let n = [-jsmath::sin(b), 0.0, -jsmath::cos(b)];
    let at = [SD_ORRERY.0 + SD_PLAQUE_R * jsmath::sin(b), 0.0, SD_ORRERY.1 + SD_PLAQUE_R * jsmath::cos(b)];
    let c = realm_to_dungeon(add(at, add(mul(n, 0.09), [0.0, SD_PLAQUE_POST + SD_PLAQUE_H / 2.0, 0.0])));
    let r = SD_PLAQUE_W / 2.0;
    Aabb { min: [c[0] - r, c[1] - SD_PLAQUE_H / 2.0, c[2] - r], max: [c[0] + r, c[1] + SD_PLAQUE_H / 2.0, c[2] + r] }
}
