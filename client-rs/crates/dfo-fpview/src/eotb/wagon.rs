//! Eye Of The Beholder's cart (src/player/eyeOfTheBeholder/eotbWagon.js): `Graphics.ShowCart`'s model 41239 that
//! follows the body under the cart transport mode - spawned ten metres behind, following from 2.5 m to 2.49 m, laid on
//! the ground by a probe, turned to look at the body and rolled by the wobble while it moves. The mesh, its draw and
//! the activation's ray are the host's.

use dfo_mw::jsmath::{hypot, v8math};

pub const WAGON_MODEL: i32 = 41239;
pub const WAGON_REACH: f64 = 3.2;
pub const OFFSET_LAST_SEED: [f64; 3] = [0.0, 0.0, -2.5];
pub const SPAWN_BEHIND: f64 = 10.0;
pub const FOLLOW_TRIGGER: f64 = 2.5;
pub const TELEPORT_TRIGGER: f64 = 10.0;
pub const FOLLOW_DISTANCE: f64 = 2.49;
pub const PROBE_BACK: f64 = 0.6;
pub const PROBE_UP: f64 = 2.0;
pub const PROBE_DOWN: f64 = 10.0;
pub const GROUND_LIFT: f64 = 1.0;
pub const WOBBLE_SPEED: f64 = 10.0;
pub const WAGON_INFO_TEXT: &str = "You see your wagon";
pub const WAGON_HOVER_TEXT: &str = "Wagon";
/// The pick's key for the cart.
pub const WAGON_KEY: &str = "eotbWagon";

/// The plaque's title for a picked key (World Tooltips' extension), or None.
pub fn wagon_hover_name(key: &str) -> Option<&'static str> {
    (key == WAGON_KEY).then_some(WAGON_HOVER_TEXT)
}

/// The roll while the cart moves: `time` Unity's Time.time.
pub fn wobble_roll(time: f64, on_exterior_path: bool) -> f64 {
    let amp = if on_exterior_path { 1.0 + (v8math::sin(time) + 1.0) * 0.5 } else { 2.0 + (v8math::sin(time) + 1.0) };
    v8math::sin(time * WOBBLE_SPEED) * amp
}

/// Transform.LookAt: (yaw, pitch) in Unity Euler degrees pointing +Z from `from` at `to`.
pub fn look_at_euler(from: [f64; 3], to: [f64; 3]) -> (f64, f64) {
    let (dx, dy, dz) = (to[0] - from[0], to[1] - from[1], to[2] - from[2]);
    let len = hypot(&[dx, dy, dz]);
    if len == 0.0 {
        return (0.0, 0.0);
    }
    let yaw = (v8math::atan2(dx, dz) * 180.0) / std::f64::consts::PI;
    let pitch = (-v8math::asin((dy / len).clamp(-1.0, 1.0)) * 180.0) / std::f64::consts::PI;
    (yaw, pitch)
}

fn norm(v: [f64; 3]) -> [f64; 3] {
    let l = hypot(&v);
    if l > 0.0 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 0.0, 0.0]
    }
}

/// The cart's state.
#[derive(Clone, Debug, PartialEq)]
pub struct Wagon {
    pub active: bool,
    pub pos: Option<[f64; 3]>,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
    pub offset_last: [f64; 3],
    pub time: f64,
}

impl Default for Wagon {
    /// SpawnWagon's state: inactive, no position yet, the seed offset.
    fn default() -> Self {
        Wagon { active: false, pos: None, yaw: 0.0, pitch: 0.0, roll: 0.0, offset_last: OFFSET_LAST_SEED, time: 0.0 }
    }
}

/// The ground probe: (origin, direction, max) -> the hit's distance, or None.
pub type Raycast<'a> = &'a dyn Fn([f64; 3], [f64; 3], f64) -> Option<f64>;

/// One frame's inputs. `raycast(origin, dir, max)` answers the hit distance, or None.
pub struct WagonFrame<'a> {
    pub dt: f64,
    pub show_cart: bool,
    pub cart: bool,
    pub body_pos: [f64; 3],
    pub body_forward: [f64; 3],
    pub on_exterior_path: bool,
    pub raycast: Option<Raycast<'a>>,
}

/// UpdateWagon, one frame: the next state.
pub fn update_wagon(w: &Wagon, f: &WagonFrame) -> Wagon {
    let mut next = Wagon { time: w.time + f.dt, ..w.clone() };
    if !f.show_cart || !f.cart {
        next.active = false;
        return next;
    }
    let (body, fwd) = (f.body_pos, f.body_forward);
    let at = |d: [f64; 3], k: f64| [body[0] - d[0] * k, body[1] - d[1] * k, body[2] - d[2] * k];
    if !next.active || next.pos.is_none() {
        next.active = true;
        next.pos = Some(at(fwd, SPAWN_BEHIND));
    }
    let pos = next.pos.unwrap();
    let delta = [body[0] - pos[0], body[1] - pos[1], body[2] - pos[2]];
    let mag = hypot(&delta);
    let far = mag > FOLLOW_TRIGGER;
    let very_far = far && mag > TELEPORT_TRIGGER;
    if far {
        let dir = norm(if very_far { w.offset_last } else { delta });
        let mut target = at(dir, FOLLOW_DISTANCE);
        let r = (w.yaw * std::f64::consts::PI) / 180.0;
        let wf = [v8math::sin(r), 0.0, v8math::cos(r)];
        let origin =
            [target[0] - wf[0] * PROBE_BACK, target[1] - wf[1] * PROBE_BACK + PROBE_UP, target[2] - wf[2] * PROBE_BACK];
        let hit = f.raycast.and_then(|rc| rc(origin, [0.0, -1.0, 0.0], PROBE_DOWN));
        if let Some(hit) = hit.filter(|h| *h < PROBE_DOWN) {
            let grounded = [target[0], origin[1] - hit + GROUND_LIFT, target[2]];
            let d2 = norm([body[0] - grounded[0], body[1] - grounded[1], body[2] - grounded[2]]);
            target = at(d2, FOLLOW_DISTANCE);
        }
        next.pos = Some(target);
    }
    let p = next.pos.unwrap();
    (next.yaw, next.pitch) = look_at_euler(p, body);
    next.roll = if far { wobble_roll(next.time, f.on_exterior_path) } else { 0.0 };
    next.offset_last = if very_far { [body[0] - p[0], body[1] - p[1], body[2] - p[2]] } else { delta };
    next
}

/// The cart's pose for its model matrix (trs(pos, pitch, yaw, roll)), or None while it is not shown.
pub fn wagon_pose(w: &Wagon) -> Option<([f64; 3], f64, f64, f64)> {
    w.pos.filter(|_| w.active).map(|p| (p, w.pitch, w.yaw, w.roll))
}

/// CheckWagon: Info mode says a line, any other opens the inventory with the wagon.
pub fn check_wagon(mode: &str) -> &'static str {
    if mode == "info" {
        "info"
    } else {
        "inventory"
    }
}
