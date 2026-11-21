//! `src/systems/decor/decorPlacer.js`'s pure helpers: the steps, the nudge, the wall offset, the turn's wrap, which
//! catalogue entries take a size or hang on a yard's wall, and a hung picture's ground. The placing tool itself
//! (`createDecorPlacer`, over the host's matrices and boxes) is the host's.

use dfo_motor::jsmath::{cos, hypot2, min, sin};
use serde_json::Value;

use super::law::{decor_is_figure, decor_mount_frame, is_nature_archive};
use super::val::{at, get, is_str, js_sign, nullish, spread, truthy};

pub const DECOR_TURN_STEP: f64 = 15.0;
pub const DECOR_TURN_FINE: f64 = 1.0;
pub const DECOR_RAISE_STEP: f64 = 0.05;
pub const DECOR_RAISE_FINE: f64 = 0.01;
pub const DECOR_RAISE_MAX: f64 = 3.0;
pub const DECOR_RAISE_MIN: f64 = -1.0;
pub const DECOR_SCALE_STEP: f64 = 1.1;
pub const DECOR_GRID: f64 = 0.25;
pub const DECOR_HANG_NY: f64 = 0.5;
pub const DECOR_WALL_GAP: f64 = 0.02;
pub const DECOR_WALL_CLIP: f64 = 0.05;
pub const DECOR_NUDGE_STEP: f64 = 0.05;
pub const DECOR_NUDGE_FINE: f64 = 0.01;
pub const DECOR_NUDGE_MAX: f64 = 1.0;

/// `decorNudgeStep(yaw, dir, step)`: one step ('left', 'right', 'forward', 'back') along the level world axis nearest
/// that way as the eye at `yaw` sees it, as [dx, dz]. A non-finite yaw is 0.
pub fn decor_nudge_step(yaw: f64, dir: &str, step: f64) -> [f64; 2] {
    let y = if yaw.is_finite() { yaw } else { 0.0 };
    let side = dir == "left" || dir == "right";
    let sign = if dir == "left" || dir == "back" { -1.0 } else { 1.0 };
    let v = if side { [cos(y), -sin(y)] } else { [sin(y), cos(y)] };
    if v[0].abs() >= v[1].abs() {
        [js_sign(v[0]) * sign * step, 0.0]
    } else {
        [0.0, js_sign(v[1]) * sign * step]
    }
}
/// `decorWallOffset(reach, { door })`: a door and an unmeasured piece stand clear; any other may clip a little.
pub fn decor_wall_offset(reach: f64, door: bool) -> f64 {
    if door || !(reach > 0.0) {
        return reach + DECOR_WALL_GAP;
    }
    reach - min(DECOR_WALL_CLIP, reach * 0.5)
}
/// `wrapTurn(deg)`: a turn wrapped into (-180, 180].
pub fn wrap_turn(deg: f64) -> f64 {
    let d = ((((deg + 180.0) % 360.0) + 360.0) % 360.0) - 180.0;
    if d == -180.0 {
        180.0
    } else {
        d
    }
}
/// `decorEntrySized(entry)`: a catalogue entry takes a size step - never one of Daggerfall's people.
pub fn decor_entry_sized(entry: Option<&Value>) -> bool {
    !decor_is_figure(entry)
}
/// `decorHangs(entry)`: a picture that hangs flat on a yard's wall.
pub fn decor_hangs(entry: Option<&Value>) -> bool {
    nullish(get(entry, "model"))
        && get(entry, "flat").is_some_and(Value::is_array)
        && !truthy(get(entry, "item"))
        && !truthy(get(entry, "mount"))
        && !is_str(get(entry, "kind"), "own")
        && !decor_is_figure(entry)
        && !is_nature_archive(at(get(entry, "flat"), 0))
}
/// `decorYardEntry(entry)`: a catalogue entry as a yard places it.
pub fn decor_yard_entry(entry: Option<&Value>) -> Value {
    let mut m = spread(entry);
    m.insert("storage".into(), Value::Bool(false));
    m.insert("light".into(), Value::Null);
    m.insert("station".into(), Value::Null);
    if decor_hangs(entry) {
        m.insert("hangs".into(), Value::Bool(true));
    }
    Value::Object(m)
}
/// `decorHungFoot(piece, size, radius, k)`: the ground a hung picture covers, as [dx, dz] offsets (its corners, a
/// corner seen twice once). `size_w`/`size_h` its picture's at scale 1 where known, else the radius's diagonal.
pub fn decor_hung_foot(
    rot: Option<&Value>,
    size_w: Option<f64>,
    size_h: Option<f64>,
    radius: f64,
    k: f64,
) -> Vec<[f64; 2]> {
    let f = decor_mount_frame(rot);
    let (right, up) = (f.right, f.up);
    let hw = (size_w.unwrap_or(radius * std::f64::consts::SQRT_2) * k) / 2.0;
    let hh = (size_h.unwrap_or(radius * std::f64::consts::SQRT_2) * k) / 2.0;
    let mut out: Vec<[f64; 2]> = Vec::new();
    for [a, b] in [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [1.0, -1.0]] {
        let q = [right[0] * a * hw + up[0] * b * hh, right[2] * a * hw + up[2] * b * hh];
        if !out.iter().any(|o| hypot2(o[0] - q[0], o[1] - q[1]) < 1e-3) {
            out.push(q);
        }
    }
    out
}
