//! The lantern at the waist swings as the body moves (src/systems/lanternSwing.js): two damped pendulums on a moving
//! pivot, one fore and aft and one to the side, fed by the hip's lagged velocity, its stride sway and its turn. One law
//! for both bodies that hang it (the Morrowind body's mesh and Eye of the Beholder's sprite). Semi-implicit Euler on
//! fixed sub-steps, so the swing is the same at any frame rate.

// `!(x > y)`: a NaN reads as the JS's own test reads it.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::makers::trig;

/// The swing's constants (LANTERN_SWING).
pub const LENGTH: f64 = 0.25;
pub const GRAVITY: f64 = 9.81;
pub const DAMPING: f64 = 2.0;
pub const DRIVE: f64 = 0.3;
pub const FOLLOW: f64 = 0.3;
pub const STRIDE_SIDE: f64 = 0.6;
pub const STRIDE_FORE: f64 = 0.4;
pub const STRIDE_SPEED: f64 = 5.0;
pub const TURN_RADIUS: f64 = 0.2;
pub const MAX_YAW_RATE: f64 = 8.0;
pub const MAX_ANGLE: f64 = (35.0 * std::f64::consts::PI) / 180.0;
pub const MAX_STEP: f64 = 1.0 / 120.0;
pub const MAX_DT: f64 = 0.25;
/// A lantern at the waist stands this tall (metres, ring to foot) on either body.
pub const HIP_LANTERN_HEIGHT: f64 = 0.3;

/// The swing's state: its two angles, their rates, and the hip's lagged velocity.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LanternSwing {
    pub fore: f64,
    pub side: f64,
    pub fore_vel: f64,
    pub side_vel: f64,
    pub v_fore: f64,
    pub v_side: f64,
}

/// What the body does this frame: its velocity in its own frame (side + to the right), its turn (rad/s), and the
/// walk cycle's phase (0..1) while it walks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    pub forward: f64,
    pub side: f64,
    pub yaw_rate: f64,
    pub stride: Option<f64>,
}

fn finite_or_0(v: f64) -> f64 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

fn stop(a: &mut f64, v: &mut f64) {
    if *a > MAX_ANGLE {
        *a = MAX_ANGLE;
        if *v > 0.0 {
            *v = 0.0;
        }
    } else if *a < -MAX_ANGLE {
        *a = -MAX_ANGLE;
        if *v < 0.0 {
            *v = 0.0;
        }
    }
}

/// stepLanternSwing: one frame, in place.
pub fn step_lantern_swing(s: &mut LanternSwing, dt: f64, m: Motion) {
    if !(dt > 0.0) {
        return;
    }
    let h = dt.min(MAX_DT);
    let n = (h / MAX_STEP).ceil().max(1.0);
    let step = h / n;
    let k = 1.0 - libm::exp(-step / FOLLOW);
    let w2 = GRAVITY / LENGTH;
    let fw = finite_or_0(m.forward);
    let sd = finite_or_0(m.side);
    let yr = finite_or_0(m.yaw_rate).clamp(-MAX_YAW_RATE, MAX_YAW_RATE);
    let stride = m.stride.filter(|v| v.is_finite());
    let strength = if stride.is_some() { (crate::mesh::js_hypot(&[fw, sd]) / STRIDE_SPEED).min(1.0) } else { 0.0 };
    let phase = stride.map_or(0.0, |st| st * 2.0 * std::f64::consts::PI);
    let sway_s = strength * STRIDE_SIDE * trig::sin(phase);
    let sway_f = strength * STRIDE_FORE * trig::sin(2.0 * phase);
    for _ in 0..n as usize {
        let (pf, ps) = (s.v_fore, s.v_side);
        s.v_fore += (fw - s.v_fore) * k;
        s.v_side += (sd - s.v_side) * k;
        let a_f = (DRIVE * (s.v_fore - pf)) / step + sway_f;
        let a_s = DRIVE * ((s.v_side - ps) / step - yr * yr * TURN_RADIUS) + sway_s;
        s.fore_vel += (-w2 * trig::sin(s.fore) - (a_f / LENGTH) * trig::cos(s.fore) - DAMPING * s.fore_vel) * step;
        s.side_vel += (-w2 * trig::sin(s.side) - (a_s / LENGTH) * trig::cos(s.side) - DAMPING * s.side_vel) * step;
        s.fore += s.fore_vel * step;
        s.side += s.side_vel * step;
        stop(&mut s.fore, &mut s.fore_vel);
        stop(&mut s.side, &mut s.side_vel);
    }
}

/// lanternSwingDown: the way the lantern hangs, `[right, forward, up]`; plumb is `[0, 0, -1]`.
pub fn lantern_swing_down(s: &LanternSwing) -> [f64; 3] {
    let (cf, sf, cs, ss) = (trig::cos(s.fore), trig::sin(s.fore), trig::cos(s.side), trig::sin(s.side));
    [ss, sf * cs, -cf * cs]
}

/// lanternSwingMatrix: the swing as a row-major 3x3 in a Z-up frame (+X right, +Y forward): Rx(fore) * Ry(-side).
pub fn lantern_swing_matrix(s: &LanternSwing) -> [f32; 9] {
    let (cf, sf, cs, ss) = (trig::cos(s.fore), trig::sin(s.fore), trig::cos(s.side), trig::sin(s.side));
    [cs, 0.0, -ss, -sf * ss, cf, -sf * cs, cf * ss, sf, cf * cs].map(|v| v as f32)
}

/// src/world/mat4.js wrapAngle: into (-pi, pi].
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

/// The motor's movement slot as the hip lantern reads it (`cam.move`): its input axes and its applied speed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Move {
    pub forward: f64,
    pub strafe: f64,
    pub speed: f64,
}

/// createHipLantern: the swing at the Morrowind body's waist and last frame's heading.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HipLantern {
    pub swing: LanternSwing,
    yaw: Option<f64>,
}

impl HipLantern {
    /// Hanging still and plumb again.
    pub fn reset(&mut self) {
        *self = HipLantern::default();
    }

    /// One frame: `mv` the motor's movement (None standing still), `yaw` the heading, `stride` the walking body's
    /// phase, `hip_yaw` the hips' turn off the facing (+ left). Answers the hang's attitude (lanternSwingMatrix's).
    pub fn step(&mut self, mv: Option<Move>, yaw: f64, dt: f64, stride: Option<f64>, hip_yaw: f64) -> [f32; 9] {
        let (f0, s0) = mv.map_or((0.0, 0.0), |m| (m.forward, m.strafe));
        let hy = if hip_yaw.is_nan() { 0.0 } else { hip_yaw };
        let (ch, sh) = (trig::cos(hy), trig::sin(hy));
        let f = f0 * ch - s0 * sh;
        let st = s0 * ch + f0 * sh;
        let len = crate::mesh::js_hypot(&[f, st]);
        let speed = if len > 0.0 { mv.map_or(0.0, |m| m.speed) } else { 0.0 };
        let yaw_rate = match self.yaw {
            Some(was) if dt > 0.0 => wrap_angle(yaw - was) / dt,
            _ => 0.0,
        };
        self.yaw = Some(yaw);
        step_lantern_swing(
            &mut self.swing,
            dt,
            Motion {
                forward: if len > 0.0 { (speed * f) / len } else { 0.0 },
                side: if len > 0.0 { (speed * st) / len } else { 0.0 },
                yaw_rate,
                stride: if speed > 0.0 { stride } else { None },
            },
        );
        lantern_swing_matrix(&self.swing)
    }
}
