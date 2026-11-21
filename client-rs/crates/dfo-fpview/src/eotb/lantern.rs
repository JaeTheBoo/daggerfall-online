//! The lantern at the sprite body's waist (src/player/eyeOfTheBeholder/eotbLantern.js): when it shows, how the
//! sprite's walk drives its swing, and where its quad hangs. The picture upload and the billboard batch are the host's.

use super::billboard::{wheel_index, RECORD_OFFSETS};
use dfo_mw::jsmath::{hypot, v8math};
use dfo_scene::lantern_swing::{lantern_swing_down, step_lantern_swing, wrap_angle, LanternSwing, Motion};

pub const BACK_RECORD: i32 = 4;
pub const LANTERN_ART_KEY: &str = "htwaist-lantern";

/// The lantern shows only on the back view.
pub fn is_rear_view(orientation: i32) -> bool {
    RECORD_OFFSETS[wheel_index(orientation)] == BACK_RECORD
}

pub mod hip {
    pub const HEIGHT_FRACTION: f64 = 0.5;
    pub const SIDE: f64 = 0.2;
    pub const TOWARD_EYE: f64 = 0.06;
    pub const HEIGHT: f64 = dfo_scene::lantern_swing::HIP_LANTERN_HEIGHT;
    pub const MIN_LENGTH: f64 = 0.6;
}

/// One sprite's lantern: its swing, last facing, and this frame's quad.
#[derive(Clone, Debug, PartialEq)]
pub struct SpriteLantern {
    pub swing: LanternSwing,
    pub yaw: Option<f64>,
    pub motion: Motion,
    pub d: [f64; 3],
    pub hook: [f64; 3],
    pub right: [f64; 3],
    pub up: [f64; 3],
    pub origin: [f64; 3],
    pub mid: [f64; 3],
    pub w: f64,
    pub h: f64,
    pub full_h: f64,
}

impl Default for SpriteLantern {
    fn default() -> Self {
        SpriteLantern {
            swing: LanternSwing::default(),
            yaw: None,
            motion: Motion::default(),
            d: [0.0, 0.0, -1.0],
            hook: [0.0; 3],
            right: [0.0; 3],
            up: [0.0; 3],
            origin: [0.0; 3],
            mid: [0.0; 3],
            w: 0.0,
            h: 0.0,
            full_h: 0.0,
        }
    }
}

impl SpriteLantern {
    pub fn rest(&mut self) {
        self.swing = LanternSwing::default();
        self.yaw = None;
    }
}

/// The walk clip's phase (0..1) while a walk plays; `None` standing, on a one-frame table, or with no speed.
pub fn sprite_stride(moving: bool, speed: f64, frame: f64, timer: f64, tick: f64, frames: f64) -> Option<f64> {
    if !moving || !(frames > 1.0) || !(speed > 0.0) {
        return None;
    }
    Some((frame + 1f64.min(if tick > 0.0 { timer / tick } else { 0.0 })) / frames)
}

/// One frame of the swing off the sprite's walk: speed along its facing `(fx, fz)`, its turn, and its stride.
pub fn step_sprite_lantern(l: &mut SpriteLantern, dt: f64, fx: f64, fz: f64, speed: f64, stride: Option<f64>) {
    let yaw = v8math::atan2(fx, fz);
    l.motion.yaw_rate = match l.yaw {
        Some(last) if dt > 0.0 => wrap_angle(yaw - last) / dt,
        _ => 0.0,
    };
    l.yaw = Some(yaw);
    l.motion.forward = if speed.is_nan() { 0.0 } else { speed };
    l.motion.side = 0.0;
    l.motion.stride = stride;
    step_lantern_swing(&mut l.swing, dt, l.motion);
}

/// Where the quad hangs: from a hook at the hip, tilted in the view plane by the swing and shortened as it swings
/// along the line of sight. `art` is the picture's (width, height).
#[allow(clippy::too_many_arguments)]
pub fn hang_sprite_lantern(
    l: &mut SpriteLantern,
    base: [f64; 3],
    sprite_h: f64,
    fx: f64,
    fz: f64,
    eye: [f64; 3],
    feet: [f64; 3],
    cam_yaw: f64,
    scale: f64,
    art: (f64, f64),
) {
    let h = hip::HEIGHT * scale;
    let w = (h * art.0) / art.1;
    let (rx, rz) = (fz, -fx);
    let (ex, ez) = (eye[0] - feet[0], eye[2] - feet[2]);
    let el = hypot(&[ex, ez]);
    let el = if el == 0.0 || el.is_nan() { 1.0 } else { el };
    let side = hip::SIDE * scale;
    l.hook = [
        base[0] + rx * side + (ex / el) * hip::TOWARD_EYE,
        base[1] + sprite_h * hip::HEIGHT_FRACTION,
        base[2] + rz * side + (ez / el) * hip::TOWARD_EYE,
    ];
    let d = lantern_swing_down(&l.swing);
    l.d = d;
    let (wx, wy, wz) = (rx * d[0] + fx * d[1], d[2], rz * d[0] + fz * d[1]);
    let (crx, crz) = (v8math::cos(cam_yaw), -v8math::sin(cam_yaw));
    let dx = wx * crx + wz * crz;
    let len = hypot(&[dx, wy]);
    let (sin, cos) = if len > 1e-6 { (dx / len, -wy / len) } else { (0.0, 1.0) };
    l.right = [crx * cos, sin, crz * cos];
    l.up = [-crx * sin, cos, -crz * sin];
    let drawn = h * hip::MIN_LENGTH.max(1f64.min(len));
    l.w = w;
    l.h = drawn;
    l.full_h = h;
    for i in 0..3 {
        l.origin[i] = l.hook[i] - l.up[i] * drawn;
        l.mid[i] = l.hook[i] - l.up[i] * drawn * 0.5;
    }
}
