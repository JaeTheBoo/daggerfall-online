//! travelCamera.js: the travel view's render eye, raised over the traveller's feet, orbited, tilted and zoomed,
//! eased onto the feet and lifted clear of the ground. `heightAt(x, z)` is the host's terrain: -Infinity (or any
//! non-finite answer) where nothing is built.

use super::{asin, pow, round, sign, Look};
use crate::jsmath::{cos, exp, hypot2, hypot3, max, min, sin, tan};
use crate::jsmath::{atan2, ceil};
use std::f64::consts::PI;

pub const TV_HEIGHT_MIN: f64 = 150.0;
pub const TV_HEIGHT_MAX: f64 = 450.0;
pub const TV_HEIGHT_DEFAULT: f64 = 260.0;
pub const TV_TILT_MIN: f64 = (15.0 * PI) / 180.0;
pub const TV_TILT_MAX: f64 = (75.0 * PI) / 180.0;
pub const TV_TILT_DEFAULT: f64 = (52.0 * PI) / 180.0;
pub const TV_CLOUD_MARGIN: f64 = 60.0;
pub const TV_HEIGHT_FLOOR: f64 = 40.0;
pub const TV_GROUND_CLEAR: f64 = 25.0;
pub const TV_OWN_GROW_M: f64 = 32.0;
pub const TV_OWN_GROW_MAX: f64 = 12.0;
pub const TV_RISE_S: f64 = 1.2;
pub const TV_FALL_S: f64 = 0.8;
pub const TV_ZOOM_STEP: f64 = 1.18;
pub const TV_ORBIT_PER_PX: f64 = 0.005;
pub const TV_TILT_PER_PX: f64 = 0.004;
pub const TV_HEIGHT_RATE: f64 = 6.0;
pub const TV_FOCUS_RATE: f64 = 10.0;
pub const TV_FOCUS_SNAP: f64 = 60.0;
pub const TV_BILLBOARD_LEAN: f64 = 0.5;
pub const TV_TURN_RATE: f64 = 6.0;
pub const TV_CLEAR_PASSES: usize = 8;
pub const TV_CLEAR_TILT_STEP: f64 = (5.0 * PI) / 180.0;
pub const TV_CLEAR_SPAN: f64 = 100.0;

/// The host's terrain under the view.
pub type HeightAt<'a> = Option<&'a mut dyn FnMut(f64, f64) -> f64>;

/// The JS clamp: a NaN passes through.
fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// The traveller's sprite scale under the view at `dist` metres from the eye.
pub fn tv_own_grow(dist: f64) -> f64 {
    let d = if dist.is_finite() { dist } else { 0.0 };
    max(1.0, min(TV_OWN_GROW_MAX, round(d / TV_OWN_GROW_M)))
}

/// How many steps the far half of a line of sight `len` long is asked in.
pub fn clear_steps(len: f64) -> f64 {
    let l = if len.is_finite() { len } else { 0.0 };
    max(1.0, ceil(l / (2.0 * TV_CLEAR_SPAN)))
}

/// The shortest signed turn from `a` to `b`, in (-PI, PI].
pub fn angle_delta(a: f64, b: f64) -> f64 {
    let mut d = (b - a) % (2.0 * PI);
    if d > PI {
        d -= 2.0 * PI;
    } else if d <= -PI {
        d += 2.0 * PI;
    }
    d
}

/// Exponential easing's share for a step of `dt` at `rate`.
pub fn ease_share(dt: f64, rate: f64) -> f64 {
    1.0 - exp(-max(0.0, dt) * rate)
}

/// Smoothstep on [0, 1].
pub fn smooth01(t: f64) -> f64 {
    let x = clamp(t, 0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The ceiling over the traveller under a cloud deck's base (None or non-finite: no deck).
pub fn ceiling_for(cloud_base: Option<f64>) -> f64 {
    match cloud_base {
        Some(b) if b.is_finite() => clamp(b - TV_CLOUD_MARGIN, TV_HEIGHT_FLOOR, TV_HEIGHT_MAX),
        _ => TV_HEIGHT_MAX,
    }
}

/// The band a height may take under a ceiling.
pub fn height_band(ceiling: f64) -> [f64; 2] {
    let hi = clamp(ceiling, TV_HEIGHT_FLOOR, TV_HEIGHT_MAX);
    [min(TV_HEIGHT_MIN, hi), hi]
}

/// A look direction for a yaw and a pitch (pitch positive up).
pub fn forward_of(yaw: f64, pitch: f64) -> [f64; 3] {
    let cp = cos(pitch);
    [sin(yaw) * cp, sin(pitch), cos(yaw) * cp]
}

/// The screen's right for a yaw.
pub fn right_of(yaw: f64) -> [f64; 3] {
    [cos(yaw), 0.0, -sin(yaw)]
}

/// eyeFor's answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyeFor {
    pub eye: [f64; 3],
    pub fwd: [f64; 3],
    pub back: f64,
}

/// The eye `height` over the focus and back along the heading so that, looking down at `tilt`, it sees the focus.
pub fn eye_for(focus: [f64; 3], yaw: f64, tilt: f64, height: f64) -> EyeFor {
    let back = height / tan(tilt);
    EyeFor {
        eye: [
            focus[0] - sin(yaw) * back,
            focus[1] + height,
            focus[2] - cos(yaw) * back,
        ],
        fwd: forward_of(yaw, -tilt),
        back,
    }
}

/// The height the eye must take to keep TV_GROUND_CLEAR over the ground under it and the far half of its line of
/// sight: never less than the one asked for.
pub fn clear_height(focus: [f64; 3], yaw: f64, tilt: f64, height: f64, height_at: HeightAt) -> f64 {
    clearing(focus, yaw, tilt, height, height_at).0
}

fn clearing(
    focus: [f64; 3],
    yaw: f64,
    tilt: f64,
    height: f64,
    height_at: HeightAt,
) -> (f64, bool) {
    let Some(height_at) = height_at else {
        return (height, true);
    };
    let mut h = height;
    for _ in 0..TV_CLEAR_PASSES {
        let eye = eye_for(focus, yaw, tilt, h).eye;
        let mut need = |x: f64, z: f64, y: f64, share: f64| {
            let g = height_at(x, z);
            if !g.is_finite() {
                return 0.0;
            }
            if share > 0.0 {
                (g + TV_GROUND_CLEAR - y) / share
            } else {
                0.0
            }
        };
        let mut lift = 0.0;
        let n = clear_steps(hypot3(
            eye[0] - focus[0],
            eye[1] - focus[1],
            eye[2] - focus[2],
        ));
        let mut k = 0.0;
        while k <= n {
            let s = 0.5 + k / (2.0 * n);
            lift = max(
                lift,
                need(
                    focus[0] + (eye[0] - focus[0]) * s,
                    focus[2] + (eye[2] - focus[2]) * s,
                    focus[1] + (eye[1] - focus[1]) * s,
                    s,
                ),
            );
            k += 1.0;
        }
        if !(lift > 0.0) {
            return (h, true);
        }
        h += lift;
    }
    (h, false)
}

/// clearView's answer: the height and tilt the view is shown at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClearView {
    pub height: f64,
    pub tilt: f64,
}

/// The view that clears: lifted at the player's tilt, else steepened step by step up to TV_TILT_MAX.
pub fn clear_view(
    focus: [f64; 3],
    yaw: f64,
    tilt: f64,
    height: f64,
    mut height_at: HeightAt,
) -> ClearView {
    let mut t = tilt;
    loop {
        let (h, clear) = match height_at {
            Some(ref mut f) => clearing(focus, yaw, t, height, Some(&mut **f)),
            None => clearing(focus, yaw, t, height, None),
        };
        // `!(t < MAX)` where the JS has `t >= MAX`: the same for every number, and a NaN tilt ends here where the
        // JS would loop for ever.
        if clear || !(t < TV_TILT_MAX) {
            return ClearView { height: h, tilt: t };
        }
        t = min(TV_TILT_MAX, t + TV_CLEAR_TILT_STEP);
    }
}

/// The billboards' up under the raised eye: the vertical leaned back along the heading by `lean` of the tilt.
pub fn leaned_up(yaw: f64, tilt: f64, lean: f64) -> [f64; 3] {
    let a = clamp(tilt, 0.0, PI / 2.0) * lean;
    let s = sin(a);
    [sin(yaw) * s, cos(a), cos(yaw) * s]
}

/// The traveller's heading turned toward `target` at most TV_TURN_RATE a second.
pub fn turn_heading(yaw: f64, target: f64, dt: f64) -> f64 {
    let d = angle_delta(yaw, target);
    let step = TV_TURN_RATE * max(0.0, dt);
    if d.abs() <= step {
        target
    } else {
        yaw + sign(d) * step
    }
}

/// The heading the movement keys point under the view, or None when no key moves (0 and NaN are no key).
pub fn keys_heading(camera_yaw: f64, forward: f64, strafe: f64) -> Option<f64> {
    let truthy = |v: f64| v != 0.0 && !v.is_nan();
    if truthy(forward) || truthy(strafe) {
        Some(camera_yaw + atan2(strafe, forward))
    } else {
        None
    }
}

/// The motor's axes that carry a body facing `yaw` along `way`: [forward, strafe].
pub fn axes_toward(yaw: f64, way: f64, forward: f64, strafe: f64) -> [f64; 2] {
    let m = hypot2(forward, strafe);
    let d = way - yaw;
    [m * cos(d), m * sin(d)]
}

/// The travel camera's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TravelCamera {
    pub focus: [f64; 3],
    pub yaw: f64,
    pub tilt: f64,
    pub height: f64,
    pub height_target: f64,
    /// Last frame's feet (None: read the focus instead).
    pub feet: Option<[f64; 3]>,
}

/// A fresh camera over a traveller facing `yaw`.
pub fn initial_camera(focus: [f64; 3], yaw: f64) -> TravelCamera {
    TravelCamera {
        focus,
        yaw,
        tilt: TV_TILT_DEFAULT,
        height: TV_HEIGHT_DEFAULT,
        height_target: TV_HEIGHT_DEFAULT,
        feet: Some(focus),
    }
}

/// A wheel's notches (positive in) into the height target, inside the band.
pub fn zoom_target(target: f64, notches: f64, ceiling: f64) -> f64 {
    let [lo, hi] = height_band(ceiling);
    clamp(target * pow(TV_ZOOM_STEP, -notches), lo, hi)
}

/// Turn the camera: the heading by `d_yaw`, the tilt by `d_tilt` (positive steeper), clamped.
pub fn turn_camera(c: &TravelCamera, d_yaw: f64, d_tilt: f64) -> TravelCamera {
    TravelCamera {
        yaw: c.yaw + d_yaw,
        tilt: clamp(c.tilt + d_tilt, TV_TILT_MIN, TV_TILT_MAX),
        ..*c
    }
}

/// A drag of (dx, dy) pixels.
pub fn orbit_by(c: &TravelCamera, dx: f64, dy: f64) -> TravelCamera {
    turn_camera(c, dx * TV_ORBIT_PER_PX, dy * TV_TILT_PER_PX)
}

/// stepCamera's answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TravelStep {
    pub camera: TravelCamera,
    pub eye: [f64; 3],
    pub fwd: [f64; 3],
    pub shown_height: f64,
    pub shown_tilt: f64,
}

/// One frame: the focus eased onto the feet (a jump of the feet taken whole), the height eased toward its target
/// under the ceiling, and the view cleared of the ground.
pub fn step_camera(
    c: &TravelCamera,
    feet: [f64; 3],
    dt: f64,
    ceiling: f64,
    height_at: HeightAt,
) -> TravelStep {
    let (dx, dy, dz) = (
        feet[0] - c.focus[0],
        feet[1] - c.focus[1],
        feet[2] - c.focus[2],
    );
    let pf = c.feet.unwrap_or(c.focus);
    let jump = hypot3(feet[0] - pf[0], feet[1] - pf[1], feet[2] - pf[2]) > TV_FOCUS_SNAP;
    let k = if jump {
        1.0
    } else {
        ease_share(dt, TV_FOCUS_RATE)
    };
    let mut focus = [c.focus[0] + dx * k, c.focus[1] + dy * k, c.focus[2] + dz * k];
    let lag = hypot3(
        feet[0] - focus[0],
        feet[1] - focus[1],
        feet[2] - focus[2],
    );
    if lag > TV_FOCUS_SNAP {
        let s = 1.0 - TV_FOCUS_SNAP / lag;
        for i in 0..3 {
            focus[i] += (feet[i] - focus[i]) * s;
        }
    }
    let [lo, hi] = height_band(ceiling);
    let height_target = c.height_target;
    let want = clamp(height_target, lo, hi);
    let mut height = if jump {
        want
    } else {
        c.height + (want - c.height) * ease_share(dt, TV_HEIGHT_RATE)
    };
    height = clamp(height, lo, hi);
    let v = clear_view(focus, c.yaw, c.tilt, height, height_at);
    let next = TravelCamera {
        focus,
        yaw: c.yaw,
        tilt: c.tilt,
        height,
        height_target,
        feet: Some(feet),
    };
    let e = eye_for(focus, c.yaw, v.tilt, v.height);
    TravelStep {
        camera: next,
        eye: e.eye,
        fwd: e.fwd,
        shown_height: v.height,
        shown_tilt: v.tilt,
    }
}

/// An eye and a look direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub eye: [f64; 3],
    pub fwd: [f64; 3],
}

/// The rise and the fall: between the head's view and the sky's at blend `t`, smoothstepped, the look turned by
/// its angles.
pub fn blend_view(from: &View, to: &View, t: f64) -> View {
    let s = smooth01(t);
    let eye = [0, 1, 2].map(|i| from.eye[i] + (to.eye[i] - from.eye[i]) * s);
    let a = angles_of(from.fwd);
    let b = angles_of(to.fwd);
    View {
        eye,
        fwd: forward_of(
            a.yaw + angle_delta(a.yaw, b.yaw) * s,
            a.pitch + (b.pitch - a.pitch) * s,
        ),
    }
}

/// The yaw and pitch of a look direction.
pub fn angles_of(fwd: [f64; 3]) -> Look {
    Look {
        yaw: atan2(fwd[0], fwd[2]),
        pitch: asin(clamp(fwd[1], -1.0, 1.0)),
    }
}
