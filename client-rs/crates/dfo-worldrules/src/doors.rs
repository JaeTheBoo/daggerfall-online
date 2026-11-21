//! src/world/interior/doorsToNowhere.js: an interior's action door that opens onto nothing (a floor on one side, none on
//! the other) is sealed, and the player reads a line at it. The collider's ray is handed in as a closure.

/// The player's line at a sealed door, in English (the text table's `player.sealedDoor` translates it).
pub const SEALED_DOOR_TEXT: &str = "This door will not open.";
/// How far below the doorway a floor still counts.
pub const DOOR_FLOOR_REACH: f64 = 10.0;
/// How far out from the closed leaf each side is sampled, metres.
pub const DOOR_SIDE_STEP: f64 = 1.0;
/// Where across the doorway each side is sampled, as fractions of the leaf's width.
const ACROSS: [f64; 3] = [0.25, 0.5, 0.75];
/// How far above the leaf's foot the rays start.
const RAY_LIFT: f64 = 0.5;

/// A door as the action system registers it: its collider key, its local positions (x, y, z triples) and its closed
/// matrix (column-major 4 x 4).
#[derive(Clone, Debug, PartialEq)]
pub struct DoorLeaf {
    pub key: String,
    pub positions: Vec<f64>,
    pub base: [f64; 16],
}

/// The collider's ray down: `(origin, dir, max, skip_key)` to a hit distance, non-finite for no hit.
pub type RayDown<'a> = &'a mut dyn FnMut([f64; 3], [f64; 3], f64, &str) -> f64;

/// Whether each side of a closed door has a floor: `[near, far]` along the leaf's thin axis.
pub fn door_sides_floored(ray: RayDown, door: &DoorLeaf) -> [bool; 2] {
    let p = &door.positions;
    let m = &door.base;
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for v in p.chunks(3) {
        for k in 0..3 {
            let x = v.get(k).copied().unwrap_or(f64::NAN);
            if x < lo[k] {
                lo[k] = x;
            }
            if x > hi[k] {
                hi[k] = x;
            }
        }
    }
    let through = if hi[0] - lo[0] < hi[2] - lo[2] { 0 } else { 2 };
    let across = 2 - through;
    let at = |l: [f64; 3]| -> [f64; 3] {
        std::array::from_fn(|r| m[r] * l[0] + m[4 + r] * l[1] + m[8 + r] * l[2] + m[12 + r])
    };
    let axis = |k: usize| -> [f64; 3] {
        let v = [m[4 * k], 0.0, m[4 * k + 2]];
        let h = dfo_motor::jsmath::hypot2(v[0], v[2]);
        let len = if h == 0.0 || h.is_nan() { 1.0 } else { h };
        [v[0] / len, 0.0, v[2] / len]
    };
    let out = axis(through);
    let mut floored = |side: f64| {
        ACROSS.iter().any(|&f| {
            let mut local = [0.0, lo[1], 0.0];
            local[through] = (lo[through] + hi[through]) / 2.0;
            local[across] = lo[across] + f * (hi[across] - lo[across]);
            let base = at(local);
            let origin = [
                base[0] + side * DOOR_SIDE_STEP * out[0],
                base[1] + RAY_LIFT,
                base[2] + side * DOOR_SIDE_STEP * out[2],
            ];
            ray(origin, [0.0, -1.0, 0.0], DOOR_FLOOR_REACH + RAY_LIFT, &door.key).is_finite()
        })
    };
    [floored(-1.0), floored(1.0)]
}

/// The keys of the doors to seal, in the room's door order: a floor on one side and none on the other. The caller
/// hands in only the action doors that are not special and carry positions, as the JS skips the rest.
pub fn doors_to_nowhere(ray: RayDown, doors: &[DoorLeaf]) -> Vec<String> {
    let mut sealed = Vec::new();
    for d in doors {
        let [near, far] = door_sides_floored(&mut *ray, d);
        if near != far {
            sealed.push(d.key.clone());
        }
    }
    sealed
}
