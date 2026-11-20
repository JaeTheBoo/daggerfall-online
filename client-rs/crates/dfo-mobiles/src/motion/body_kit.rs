//! The body motion layer's small kit (src/characters/bodyMotion/bodyKit.js): the vector algebra, the eases and
//! clamps, the body-frame turns and the skeleton family read off a skeleton's path. Rig space throughout: Morrowind
//! units, Z up, the actor facing +Y, its right +X. JS math is matched as V8 computes it (dfo-mw's jsmath).
//!
//! shortcut: bodyOf (the body measured off a skeleton's rest pose) is not here: it reads combat/climbRig.js's
//! climbBones and restAxes on a Morrowind skeleton. Port it with climbRig; until then the gait takes a `GaitBody`
//! the caller fills (leg, hip width, rest hip, ankle).

use dfo_mw::jsmath::{hypot3, v8math};

pub type V3 = [f64; 3];

/// Math.max as JS has it: NaN wins.
pub fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_positive() {
            a
        } else {
            b
        }
    } else if a > b {
        a
    } else {
        b
    }
}
/// Math.min as JS has it: NaN wins.
pub fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_negative() {
            a
        } else {
            b
        }
    } else if a < b {
        a
    } else {
        b
    }
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn len(a: V3) -> f64 {
    hypot3(a[0], a[1], a[2])
}
pub fn norm(a: V3) -> V3 {
    let l = len(a);
    if l > 1e-12 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0, 0.0, 0.0]
    }
}
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
pub fn lerp3(a: V3, b: V3, t: f64) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
pub fn clamp01(t: f64) -> f64 {
    js_min(1.0, js_max(0.0, t))
}
pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    js_min(hi, js_max(lo, v))
}
/// Hermite's smoothstep: 0 at 0, 1 at 1, flat at both ends.
pub fn smooth(t: f64) -> f64 {
    let x = clamp01(t);
    x * x * (3.0 - 2.0 * x)
}
pub const RAD: f64 = std::f64::consts::PI / 180.0;
/// An angle wrapped into (-pi, pi] (world/mat4.js wrapAngle).
pub fn wrap_angle(a: f64) -> f64 {
    let tau = 2.0 * std::f64::consts::PI;
    let mut r = a % tau;
    if r > std::f64::consts::PI {
        r -= tau;
    }
    if r <= -std::f64::consts::PI {
        r += tau;
    }
    r
}
/// The fractional part, always in [0, 1).
pub fn frac(x: f64) -> f64 {
    x - x.floor()
}
/// Exponential ease of `v` toward `goal` with time constant `tau` over `dt`: frame-rate free.
pub fn ease(v: f64, goal: f64, tau: f64, dt: f64) -> f64 {
    goal + (v - goal) * v8math::exp(-js_max(0.0, dt) / js_max(1e-4, tau))
}
/// Mirror a body-frame vector across the body's middle (right becomes left).
pub fn mirror_x(v: V3) -> V3 {
    [-v[0], v[1], v[2]]
}
/// Reflect `v` across the plane through the origin with unit normal `n`.
pub fn reflect(v: V3, n: V3) -> V3 {
    sub(v, scale(n, 2.0 * dot(v, n)))
}

/// A row-major 3x3 rotation held in single precision, as the rig's Float32Arrays hold it.
pub type M3 = [f32; 9];

/// combat/climbRig.js rotAxisAngle: the right-hand turn of `ang` about the unit `axis`, rounded to f32.
pub fn rot_axis_angle(axis: V3, ang: f64) -> M3 {
    let [x, y, z] = axis;
    let (c, s) = (v8math::cos(ang), v8math::sin(ang));
    let k = 1.0 - c;
    [
        c + x * x * k,
        x * y * k - z * s,
        x * z * k + y * s,
        y * x * k + z * s,
        c + y * y * k,
        y * z * k - x * s,
        z * x * k - y * s,
        z * y * k + x * s,
        c + z * z * k,
    ]
    .map(|v| v as f32)
}
/// formats/morrowind/mwNifMesh.js mat33Mul: the product in double, stored in f32.
pub fn mul(a: &M3, b: &M3) -> M3 {
    let mut o = [0f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = (a[r * 3] as f64 * b[c] as f64
                + a[r * 3 + 1] as f64 * b[3 + c] as f64
                + a[r * 3 + 2] as f64 * b[6 + c] as f64) as f32;
        }
    }
    o
}
pub fn transpose(m: &M3) -> M3 {
    [m[0], m[3], m[6], m[1], m[4], m[7], m[2], m[5], m[8]]
}
/// A row-major 3x3 applied to a column vector.
pub fn apply(m: &M3, v: V3) -> V3 {
    let m = m.map(|x| x as f64);
    [
        m[0] * v[0] + m[1] * v[1] + m[2] * v[2],
        m[3] * v[0] + m[4] * v[1] + m[5] * v[2],
        m[6] * v[0] + m[7] * v[1] + m[8] * v[2],
    ]
}
/// The rotation whose columns are `x`, `y`, `z`.
pub fn from_columns(x: V3, y: V3, z: V3) -> [f64; 9] {
    [x[0], y[0], z[0], x[1], y[1], z[1], x[2], y[2], z[2]]
}
/// A body-frame turn: `yaw` about up (+ the left), `roll` about forward (+ the right side down), `pitch` about right
/// (+ the front down), applied pitch first, then roll, then yaw.
pub fn body_turn(yaw: f64, roll: f64, pitch: f64) -> M3 {
    let rx = rot_axis_angle([1.0, 0.0, 0.0], -pitch);
    let ry = rot_axis_angle([0.0, 1.0, 0.0], roll);
    let rz = rot_axis_angle([0.0, 0.0, 1.0], yaw);
    mul(&rz, &mul(&ry, &rx))
}

/// The sole, as shares of the leg's length: the ball of the foot ahead of the ankle and the heel behind it.
pub const FOOT_BALL: f64 = 0.14;
pub const FOOT_HEEL: f64 = 0.055;

/// The skeleton families the gait walks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyKind {
    Male,
    Female,
    Beast,
}

/// bodyKindOf: the family a body is drawn on, read off its skeleton's path; None for anything the layer does not
/// walk (a werewolf's body, a creature's own model).
pub fn body_kind_of(path: &str) -> Option<BodyKind> {
    let s = path.to_lowercase();
    if !s.contains("base_anim") || s.contains("wolf") {
        return None;
    }
    Some(if s.contains("kna") {
        BodyKind::Beast
    } else if s.contains("female") {
        BodyKind::Female
    } else {
        BodyKind::Male
    })
}
