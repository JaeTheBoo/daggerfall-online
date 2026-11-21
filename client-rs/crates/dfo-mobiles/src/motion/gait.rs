//! The gait (src/characters/bodyMotion/gait.js): the Morrowind body's walk, run and sneak in third person, made from
//! the body's own measurements and the ground it crosses. Feet stand in the world and move back under the body by its
//! own travel; the stride follows Alexander's Froude relation; the duty factor falls with the Froude number; the hips
//! ride a plan the legs can reach. One state, stepped each frame (`step_gait`), then read as a pose (`gait_pose`).
//!
//! Pure display: the server decides where a body is; this only shapes how its legs and trunk move there.
//!
//! Math.pow and Math.tan use the platform libm, which may round a rare result one ulp away from V8 (fdlibm); the
//! rest is V8's own (dfo-mw jsmath).

// The JS's negated comparisons are kept: they read NaN as the JS does. A side loop indexes several [L, R] arrays.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::needless_range_loop)]

use super::body_kit::{
    add, clamp, clamp01, ease, frac, js_max, js_min, lerp, norm, scale, smooth, wrap_angle, BodyKind, FOOT_BALL,
    FOOT_HEEL, RAD, V3,
};
use dfo_mw::jsmath::{hypot, js_round, v8math};

const G: f64 = 9.81;
const PI: f64 = std::f64::consts::PI;

fn sin(x: f64) -> f64 {
    v8math::sin(x)
}
fn cos(x: f64) -> f64 {
    v8math::cos(x)
}
fn exp(x: f64) -> f64 {
    v8math::exp(x)
}
fn atan(x: f64) -> f64 {
    // fdlibm's atan2 answers atan(y) itself when x is 1
    v8math::atan2(x, 1.0)
}
fn hyp2(a: f64, b: f64) -> f64 {
    hypot(&[a, b])
}
fn finite(x: f64) -> bool {
    x.is_finite()
}
/// JS's `x || 1` for a number.
fn or1(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        1.0
    } else {
        x
    }
}

/// One style row (src/characters/bodyMotion/gait.js GAIT_STYLES): lengths in the body's legs, angles in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub stride_max: f64,
    pub duty: [f64; 2],
    pub fr_full: f64,
    pub height: f64,
    pub height_fast: f64,
    pub bob: f64,
    pub sway: f64,
    pub lift: f64,
    pub lift_fast: f64,
    pub land: f64,
    pub heel: f64,
    pub toe_off: f64,
    pub swing_toe: f64,
    pub flat: [f64; 2],
    pub width: f64,
    pub hip_yaw: f64,
    pub hip_list: f64,
    pub hip_tilt: f64,
    pub hip_tilt_wave: f64,
    pub chest_yaw: f64,
    pub chest_roll: f64,
    pub lean: f64,
    pub arm_swing: f64,
    pub arm_bias: f64,
    pub arm_elbow: [f64; 2],
    pub arm_abduct: f64,
}

pub const WALK: Style = Style {
    stride_max: 2.0,
    duty: [0.62, 0.53],
    fr_full: 2.2,
    height: 0.975,
    height_fast: 0.93,
    bob: 0.024,
    sway: 0.028,
    lift: 0.085,
    lift_fast: 0.12,
    land: 0.15,
    heel: 16.0,
    toe_off: 34.0,
    swing_toe: 10.0,
    flat: [0.16, 0.56],
    width: 0.82,
    hip_yaw: 8.0,
    hip_list: 5.0,
    hip_tilt: 4.0,
    hip_tilt_wave: 1.5,
    chest_yaw: 9.0,
    chest_roll: 2.5,
    lean: 5.0,
    arm_swing: 27.0,
    arm_bias: 4.0,
    arm_elbow: [12.0, 36.0],
    arm_abduct: 8.0,
};
pub const RUN: Style = Style {
    stride_max: 4.1,
    duty: [0.42, 0.3],
    fr_full: 7.0,
    height: 0.925,
    height_fast: 0.9,
    bob: 0.035,
    sway: 0.012,
    lift: 0.18,
    lift_fast: 0.29,
    land: 0.35,
    heel: 4.0,
    toe_off: 50.0,
    swing_toe: 14.0,
    flat: [0.1, 0.32],
    width: 0.42,
    hip_yaw: 9.5,
    hip_list: 5.0,
    hip_tilt: 9.0,
    hip_tilt_wave: 2.5,
    chest_yaw: 14.0,
    chest_roll: 3.0,
    lean: 11.0,
    arm_swing: 42.0,
    arm_bias: 7.0,
    arm_elbow: [74.0, 96.0],
    arm_abduct: 18.0,
};
pub const SNEAK: Style = Style {
    stride_max: 1.3,
    duty: [0.72, 0.64],
    fr_full: 0.6,
    height: 0.8,
    height_fast: 0.78,
    bob: 0.012,
    sway: 0.04,
    lift: 0.09,
    lift_fast: 0.1,
    land: 0.1,
    heel: 8.0,
    toe_off: 20.0,
    swing_toe: 6.0,
    flat: [0.22, 0.6],
    width: 1.05,
    hip_yaw: 5.0,
    hip_list: 3.0,
    hip_tilt: 12.0,
    hip_tilt_wave: 1.0,
    chest_yaw: 5.0,
    chest_roll: 1.5,
    lean: 26.0,
    arm_swing: 12.0,
    arm_bias: 14.0,
    arm_elbow: [40.0, 58.0],
    arm_abduct: 16.0,
};

/// src/characters/bodyMotion/gait.js STAND: the standing body.
pub mod stand {
    pub const HEIGHT: f64 = 0.982;
    pub const WIDTH: f64 = 1.0;
    pub const LEAD: f64 = 0.03;
    pub const LEAN: f64 = 2.0;
    pub const HIP_TILT: f64 = 4.0;
    pub const BREATH: f64 = 4.2;
    pub const BREATH_PITCH: f64 = 0.9;
    pub const SHIFT: f64 = 7.5;
    pub const SHIFT_SWAY: f64 = 0.012;
    pub const SHIFT_LIST: f64 = 1.4;
    pub const SNEAK_HEIGHT: f64 = 0.84;
    pub const SNEAK_LEAN: f64 = 20.0;
    pub const SNEAK_HIP_TILT: f64 = 10.0;
}

/// src/characters/bodyMotion/gait.js BODY_STYLES: a family's multipliers (1 where unnamed) and its foot bias (degrees).
#[derive(Clone, Copy, Debug)]
struct Family {
    width: f64,
    hip_yaw: f64,
    hip_list: f64,
    sway: f64,
    abduct: f64,
    swing: f64,
    chest_yaw: f64,
    lean: f64,
    bob: f64,
    lift: f64,
    height: f64,
    hip_tilt: f64,
    foot_bias: f64,
}
const MALE: Family = Family {
    width: 1.0,
    hip_yaw: 1.0,
    hip_list: 1.0,
    sway: 1.0,
    abduct: 1.0,
    swing: 1.0,
    chest_yaw: 1.0,
    lean: 1.0,
    bob: 1.0,
    lift: 1.0,
    height: 1.0,
    hip_tilt: 1.0,
    foot_bias: 0.0,
};
fn family(kind: Option<BodyKind>) -> Family {
    match kind {
        Some(BodyKind::Female) => Family {
            width: 0.72,
            hip_yaw: 1.3,
            hip_list: 1.35,
            sway: 1.2,
            abduct: 0.8,
            swing: 0.92,
            chest_yaw: 0.85,
            lean: 0.9,
            ..MALE
        },
        Some(BodyKind::Beast) => {
            Family { bob: 1.25, lift: 1.15, lean: 1.2, height: 0.985, hip_tilt: 1.25, foot_bias: -6.0, ..MALE }
        }
        _ => MALE,
    }
}

/// src/characters/bodyMotion/gait.js STEER (degrees).
pub mod steer {
    pub const FORWARD: f64 = 0.68;
    pub const MAX: f64 = 60.0;
    pub const BACK: f64 = 105.0;
    pub const HYST: f64 = 12.0;
    pub const BACK_SHARE: f64 = 0.55;
    pub const BACK_MAX: f64 = 40.0;
}
/// src/characters/bodyMotion/gait.js GAIT_EASE (seconds; `PHASE` in strides).
pub mod gait_ease {
    pub const MOVE_IN: f64 = 0.09;
    pub const MOVE_OUT: f64 = 0.16;
    pub const STYLE: f64 = 0.22;
    pub const SPEED: f64 = 0.08;
    pub const STEER: f64 = 0.14;
    pub const LEAN: f64 = 0.25;
    pub const DIR: f64 = 0.06;
    pub const BACK: f64 = 0.12;
    pub const SLOPE: f64 = 0.25;
    pub const PHASE: f64 = 0.25;
}
/// src/characters/bodyMotion/gait.js TURN: turning and settling in place.
pub mod turn {
    pub const STEP: f64 = 26.0;
    pub const DIST: f64 = 0.09;
    pub const TIME: f64 = 0.26;
    pub const MIN_TIME: f64 = 0.12;
    pub const LIFT: f64 = 0.07;
    pub const MAX: f64 = 70.0;
    pub const SNAP: f64 = 90.0;
    pub const RATE: f64 = 9.0;
    pub const QUICK: f64 = 0.16;
}
/// src/characters/bodyMotion/gait.js GAIT_LIMITS.
pub mod limits {
    pub const ON: f64 = 0.2;
    pub const OFF: f64 = 0.1;
    pub const PLACED: f64 = 60.0;
    pub const SLOPE: f64 = 1.2;
    pub const REVERSE: f64 = 150.0;
}
/// src/characters/bodyMotion/gait.js SLOPE.
pub mod slope {
    pub const SHORTEN: f64 = 0.5;
    pub const SHIFT: f64 = 0.5;
    pub const SHIFT_MAX: f64 = 0.75;
}
const LEAP: f64 = 0.12;
const FLIGHT_MAX: f64 = 0.45;
const HIP_FLOOR: f64 = 0.62;

/// THE STRIDE (metres) at `v` m/s for a leg `h` metres long: Alexander's relation, capped at the style's longest.
pub fn stride_length(v: f64, h: f64, stride_max: f64) -> f64 {
    if v.is_nan() || v <= 0.0 || h.is_nan() || h <= 0.0 {
        return 0.0;
    }
    js_min(2.3 * h * ((v * v) / (G * h)).powf(0.3), stride_max * h)
}
/// THE DUTY FACTOR at `v` for a leg `h` metres long.
pub fn duty_factor(v: f64, h: f64, duty: [f64; 2], fr_full: f64) -> f64 {
    let fr = if h > 0.0 { (v * v) / (G * h) } else { 0.0 };
    lerp(duty[0], duty[1], clamp01(fr / fr_full))
}
const LIFT_A: f64 = 1.0;
const LIFT_B: f64 = 1.7;
fn lift_max() -> f64 {
    (LIFT_A / (LIFT_A + LIFT_B)).powf(LIFT_A) * (LIFT_B / (LIFT_A + LIFT_B)).powf(LIFT_B)
}
/// The swing's lift profile: 0 at both ends, 1 at its top.
pub fn lift_profile(s: f64) -> f64 {
    if s <= 0.0 || s >= 1.0 {
        0.0
    } else {
        (s.powf(LIFT_A) * (1.0 - s).powf(LIFT_B)) / lift_max()
    }
}
/// The minimum-jerk path's share at `s`.
pub fn min_jerk(s: f64) -> f64 {
    let x = clamp01(s);
    x * x * x * (10.0 + x * (-15.0 + 6.0 * x))
}
/// A stride's flight path's share at `s`.
pub fn flight_path(s: f64, m: f64) -> f64 {
    let x = clamp01(s);
    x * x * (3.0 - m + (m - 2.0) * x)
}
/// How far past its foothold (strides) a flight takes the foot ahead of the hips before it lands.
pub fn flight_overshoot(o: f64, land: f64) -> f64 {
    0.09 * o * o * js_max(0.0, 1.0 - land).powf(1.6)
}

/// The style row blended by the frame's shares, the family's multipliers laid on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blend {
    pub row: Style,
    pub foot_bias: f64,
    pub stand_height: f64,
    pub stand_lean: f64,
    pub stand_tilt: f64,
    pub run: f64,
    pub sneak: f64,
}

pub fn blend_style(run: f64, sneak: f64, kind: Option<BodyKind>) -> Blend {
    let (w, r, k) = (&WALK, &RUN, &SNEAK);
    let ws = clamp01(sneak);
    let wr = clamp01(run) * (1.0 - ws);
    let ww = 1.0 - wr - ws;
    let mix = |f: fn(&Style) -> f64| f(w) * ww + f(r) * wr + f(k) * ws;
    let fam = family(kind);
    let row = Style {
        stride_max: mix(|s| s.stride_max),
        duty: [mix(|s| s.duty[0]), mix(|s| s.duty[1])],
        fr_full: mix(|s| s.fr_full),
        height: mix(|s| s.height) * fam.height,
        height_fast: mix(|s| s.height_fast) * fam.height,
        bob: mix(|s| s.bob) * fam.bob,
        sway: mix(|s| s.sway) * fam.sway,
        lift: mix(|s| s.lift) * fam.lift,
        lift_fast: mix(|s| s.lift_fast) * fam.lift,
        land: mix(|s| s.land),
        heel: mix(|s| s.heel),
        toe_off: mix(|s| s.toe_off),
        swing_toe: mix(|s| s.swing_toe),
        flat: [mix(|s| s.flat[0]), mix(|s| s.flat[1])],
        width: mix(|s| s.width) * fam.width,
        hip_yaw: mix(|s| s.hip_yaw) * fam.hip_yaw,
        hip_list: mix(|s| s.hip_list) * fam.hip_list,
        hip_tilt: mix(|s| s.hip_tilt) * fam.hip_tilt,
        hip_tilt_wave: mix(|s| s.hip_tilt_wave),
        chest_yaw: mix(|s| s.chest_yaw) * fam.chest_yaw,
        chest_roll: mix(|s| s.chest_roll),
        lean: mix(|s| s.lean) * fam.lean,
        arm_swing: mix(|s| s.arm_swing) * fam.swing,
        arm_bias: mix(|s| s.arm_bias),
        arm_elbow: [mix(|s| s.arm_elbow[0]), mix(|s| s.arm_elbow[1])],
        arm_abduct: mix(|s| s.arm_abduct) * fam.abduct,
    };
    Blend {
        row,
        foot_bias: fam.foot_bias,
        stand_height: fam.height,
        stand_lean: fam.lean,
        stand_tilt: fam.hip_tilt,
        run: wr,
        sneak: ws,
    }
}

/// The foot's pitch (degrees, toes up) through a stance, `q` its share (0 the strike, 1 the push).
pub fn stance_pitch(q: f64, p: &Style) -> f64 {
    if q < p.flat[0] {
        return p.heel * (1.0 - smooth(q / p.flat[0]));
    }
    if q < p.flat[1] {
        return 0.0;
    }
    -p.toe_off * smooth((q - p.flat[1]) / (1.0 - p.flat[1]))
}
/// ... and through a swing, `s` its share (0 the push, 1 the next strike).
pub fn swing_pitch(s: f64, p: &Style) -> f64 {
    if s < 0.45 {
        return lerp(-p.toe_off, p.swing_toe, smooth(s / 0.45));
    }
    lerp(p.swing_toe, p.heel, smooth((s - 0.45) / 0.55))
}

/// What the gait knows of a body (src/characters/bodyMotion/bodyKit.js bodyOf's fields it reads), in rig units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaitBody {
    /// The mean leg, hip to ankle.
    pub leg: f64,
    /// Each leg's own, [L, R]; None reads `leg` for both.
    pub legs: Option<[f64; 2]>,
    pub hip_width: f64,
    /// The hips' middle at rest, [x, y] (its z is not read).
    pub rest_hip: [f64; 2],
    /// The ankle's height over the sole at rest.
    pub ankle: f64,
}
impl GaitBody {
    fn leg_of(&self, i: usize) -> f64 {
        self.legs.map_or(self.leg, |l| l[i])
    }
}

/// A foot's place: the ankle, the toes' way and the foot's up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub at: V3,
    pub toe: V3,
    pub up: V3,
}

/// THE FOOT'S PLACE for a flat footprint at `flat` pitched `pitch` radians (toes up) along `fwd`.
pub fn foot_place(flat: [f64; 2], pitch: f64, fwd: [f64; 2], body: &GaitBody) -> Placed {
    let ankle = [flat[0], flat[1], body.ankle];
    let (c, s) = (cos(pitch), sin(pitch));
    let toe = [fwd[0] * c, fwd[1] * c, s];
    let up = [-fwd[0] * s, -fwd[1] * s, c];
    if pitch == 0.0 {
        return Placed { at: ankle, toe, up };
    }
    let pivot_len = if pitch > 0.0 { -FOOT_HEEL * body.leg } else { FOOT_BALL * body.leg };
    let pivot = [flat[0] + fwd[0] * pivot_len, flat[1] + fwd[1] * pivot_len, 0.0];
    let along = -pivot_len;
    Placed { at: add(pivot, add(scale(toe, along), scale(up, body.ankle))), toe, up }
}

/// THE FOOT ON A SLOPE: the sole along ground rising `grade` along `fwd`, the rocker turned about the touching end.
pub fn foot_place_on(flat: V3, rocker: f64, grade: f64, fwd: [f64; 2], body: &GaitBody) -> Placed {
    let p = rocker + atan(grade);
    let (c, s) = (cos(p), sin(p));
    let toe = [fwd[0] * c, fwd[1] * c, s];
    let up = [-fwd[0] * s, -fwd[1] * s, c];
    let pivot_len = if rocker > 0.0 {
        -FOOT_HEEL * body.leg
    } else if rocker < 0.0 {
        FOOT_BALL * body.leg
    } else {
        0.0
    };
    let cg = 1.0 / (1.0 + grade * grade).sqrt();
    let sg = grade * cg;
    let pivot = [flat[0] + fwd[0] * cg * pivot_len, flat[1] + fwd[1] * cg * pivot_len, flat[2] + sg * pivot_len];
    Placed { at: add(pivot, add(scale(toe, -pivot_len), scale(up, body.ankle))), toe, up }
}

fn rot_xy(p: [f64; 2], a: f64) -> [f64; 2] {
    let (c, s) = (cos(a), sin(a));
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}
fn lerp_v(a: V3, b: V3, t: f64) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn lerp_angle(a: f64, b: f64, t: f64) -> f64 {
    a + wrap_angle(b - a) * t
}
fn wrap_half(x: f64) -> f64 {
    x - js_round(x)
}
const OFFSET: [f64; 2] = [0.0, 0.5];
const LANE: [f64; 2] = [-1.0, 1.0];

/// A carry's stance (src/characters/bodyMotion/carry.js CARRY's `stand`, a blow's step laid on): feet offsets (legs), toe turns (degrees),
/// the hips' turn and the trunk's lean (degrees), the hips' shift (legs). [L, R] where paired.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stance {
    pub feet: [Option<[f64; 2]>; 2],
    pub toe: [Option<f64>; 2],
    pub hip_yaw: Option<f64>,
    pub lean: Option<f64>,
    pub hip_shift: Option<[f64; 2]>,
}

/// The standing foot's place under the body: answers ([x, y], yaw).
pub fn standing_spot(side: usize, body: &GaitBody, stance: Option<&Stance>) -> ([f64; 2], f64) {
    let sign = LANE[side];
    let w = body.hip_width * 0.5 * stand::WIDTH;
    let mut p = [body.rest_hip[0] + sign * w, body.rest_hip[1] + if side == 0 { stand::LEAD * body.leg } else { 0.0 }];
    if let Some(off) = stance.and_then(|s| s.feet[side]) {
        p = [p[0] + off[0] * body.leg, p[1] + off[1] * body.leg];
    }
    (p, stance.and_then(|s| s.toe[side]).unwrap_or(0.0) * RAD)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightKind {
    Gait,
    Step,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carry {
    pub pitch: f64,
    pub lift: Option<f64>,
    pub s: f64,
}
/// A flight: a stride's (its progress `s`, re-based at `s0`) or a step in place (`t` of `dur`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swing {
    pub kind: FlightKind,
    pub from: V3,
    pub from_yaw: f64,
    pub to: V3,
    pub to_yaw: f64,
    pub s0: f64,
    pub s: f64,
    pub t: f64,
    pub dur: f64,
    pub carry: Option<Carry>,
    pub held: Option<[f64; 2]>,
    pub m: f64,
    pub bow: f64,
    pub rate: f64,
}
/// What the pose reads of a foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cur {
    pub p: V3,
    pub yaw: f64,
    pub planted: bool,
    pub sp: f64,
    pub kind: Option<FlightKind>,
    pub pitch: f64,
    pub grade: f64,
    pub lift: f64,
    pub held: Option<[f64; 2]>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    pub p: V3,
    pub yaw: f64,
    pub swing: Option<Swing>,
    pub cur: Option<Cur>,
    pub u: Option<f64>,
    pub last_u: Option<f64>,
    pub armed: bool,
}

/// The gait's state (src/characters/bodyMotion/gait.js createGaitState).
#[derive(Clone, Debug, PartialEq)]
pub struct GaitState {
    pub phase: f64,
    pub move_: f64,
    pub run: f64,
    pub sneak: f64,
    pub speed: f64,
    pub dir: [f64; 2],
    pub th: f64,
    pub psi: f64,
    pub back: bool,
    pub back_share: f64,
    pub along: f64,
    pub lean: f64,
    pub bank: f64,
    pub last_speed: f64,
    pub yaw: Option<f64>,
    pub yaw_rate: f64,
    pub t: f64,
    pub walking: bool,
    pub air: bool,
    pub lag: f64,
    pub shown: f64,
    pub travel: Option<V3>,
    pub carried: Option<f64>,
    pub slope: [f64; 2],
    pub stance: Option<Stance>,
    pub step_time: Option<f64>,
    pub feet: [Option<Foot>; 2],
    pub d_phase: f64,
    pub last_stepped: Option<usize>,
}
impl Default for GaitState {
    fn default() -> Self {
        GaitState {
            phase: 0.0,
            move_: 0.0,
            run: 0.0,
            sneak: 0.0,
            speed: 0.0,
            dir: [0.0, 1.0],
            th: 0.0,
            psi: 0.0,
            back: false,
            back_share: 0.0,
            along: 1.0,
            lean: 0.0,
            bank: 0.0,
            last_speed: 0.0,
            yaw: None,
            yaw_rate: 0.0,
            t: 0.0,
            walking: false,
            air: false,
            lag: 0.0,
            shown: 0.0,
            travel: None,
            carried: None,
            slope: [0.0, 0.0],
            stance: None,
            step_time: None,
            feet: [None, None],
            d_phase: 0.0,
            last_stepped: None,
        }
    }
}

/// The frame's word to the gait. Numbers the JS reads with a finite test are NaN when absent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaitInput {
    /// The body's own ground, world metres, cumulative; None: the pace along the keys stands in.
    pub travel: Option<V3>,
    pub forward: f64,
    pub strafe: f64,
    pub speed: f64,
    pub running: bool,
    pub sneaking: bool,
    pub yaw: f64,
    pub carried_yaw: f64,
    pub grounded: bool,
    pub leg_m: f64,
    pub units_per_m: f64,
    pub units_per_mz: f64,
    pub kind: Option<BodyKind>,
    pub stance: Option<Stance>,
    pub step_time: f64,
}
impl Default for GaitInput {
    fn default() -> Self {
        GaitInput {
            travel: None,
            forward: 0.0,
            strafe: 0.0,
            speed: 0.0,
            running: false,
            sneaking: false,
            yaw: f64::NAN,
            carried_yaw: f64::NAN,
            grounded: true,
            leg_m: f64::NAN,
            units_per_m: f64::NAN,
            units_per_mz: f64::NAN,
            kind: None,
            stance: None,
            step_time: f64::NAN,
        }
    }
}

/// The stride's shape at the pace now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub stride: f64,
    pub beta: f64,
    pub a: f64,
    pub fr_share: f64,
    pub carriage: f64,
    pub reach: f64,
    pub sweep: f64,
    pub m: f64,
    pub grade: f64,
    pub shift: f64,
}

pub fn stride_shape(s: &GaitState, input: &GaitInput, body: &GaitBody, b: &Blend) -> Shape {
    let p = &b.row;
    let l = body.leg;
    let h = input.leg_m;
    let u = or1(input.units_per_m);
    let grade = s.slope[0] * s.dir[0] + s.slope[1] * s.dir[1];
    let stride =
        js_min(stride_length(s.speed, h, p.stride_max) * u, p.stride_max * l) / (1.0 + slope::SHORTEN * grade.abs());
    let fr = if h > 0.0 { (s.speed * s.speed) / (G * h) } else { 0.0 };
    let fr_share = clamp01(fr / p.fr_full);
    let carriage = lerp(p.height, p.height_fast, fr_share);
    let reach = js_min(body.leg_of(0), body.leg_of(1)) * 0.992;
    let sweep = js_max(0.0, reach * reach - carriage * carriage * l * l).sqrt();
    let mut beta = duty_factor(s.speed, h, p.duty, p.fr_full);
    if stride > 1e-6 {
        let overshoot = flight_overshoot(1.0 - beta, p.land) * stride;
        beta = lerp(beta, clamp((2.0 * js_max(0.0, sweep - overshoot)) / stride, 0.12, beta), b.run);
    }
    let a = (stride * beta) / 2.0;
    let shift = clamp(slope::SHIFT * grade * l, -slope::SHIFT_MAX * a, slope::SHIFT_MAX * a);
    Shape { stride, beta, a, fr_share, carriage, reach, sweep, m: p.land * (1.0 - beta), grade, shift }
}

fn ground_at(slope: [f64; 2], x: f64, y: f64) -> f64 {
    slope[0] * x + slope[1] * y
}
fn plant_at(slope: [f64; 2], p: [f64; 2], yaw: f64) -> Foot {
    Foot {
        p: [p[0], p[1], ground_at(slope, p[0], p[1])],
        yaw,
        swing: None,
        cur: None,
        u: None,
        last_u: None,
        armed: false,
    }
}
fn flight_progress(sw: &Swing) -> f64 {
    match sw.kind {
        FlightKind::Gait => clamp01((sw.s - sw.s0) / js_max(1e-3, 1.0 - sw.s0)),
        FlightKind::Step => clamp01(sw.t / js_max(1e-3, sw.dur)),
    }
}
fn flight_at(sw: &Swing, sp: f64) -> (V3, f64) {
    let k = match sw.kind {
        FlightKind::Gait => flight_path(sp, sw.m),
        FlightKind::Step => min_jerk(sp),
    };
    let mut p = lerp_v(sw.from, sw.to, k);
    if sw.bow != 0.0 && !sw.bow.is_nan() {
        let b = 2.0 * (sw.bow / 4.0).tan() * k * (1.0 - k);
        p[0] -= (sw.to[1] - sw.from[1]) * b;
        p[1] += (sw.to[0] - sw.from[0]) * b;
    }
    (p, lerp_angle(sw.from_yaw, sw.to_yaw, k))
}
fn flight_now(sw: &Swing) -> (V3, f64) {
    flight_at(sw, flight_progress(sw))
}
fn rebase(sw: &mut Swing, to: Option<V3>, stride: f64) {
    let (p, yaw) = flight_now(sw);
    sw.from = p;
    sw.from_yaw = yaw;
    if sw.kind == FlightKind::Gait {
        if let Some(to) = to {
            if stride > 1e-6 {
                sw.s = js_min(sw.s, js_max(0.0, 1.0 - hyp2(to[0] - p[0], to[1] - p[1]) / stride));
            }
        }
        sw.s0 = sw.s;
    } else {
        sw.dur = js_max(turn::MIN_TIME, sw.dur - sw.t);
        sw.t = 0.0;
    }
}
/// Begin a flight for `f` from where it is now, carrying its pitch and lift into the new one.
fn fly(f: &mut Foot, kind: FlightKind, s0: f64, dur: f64, step_time: f64) {
    let prior = f.swing;
    let (hp, hyaw) = prior.as_ref().map_or((f.p, f.yaw), flight_now);
    let carry = f.cur.map(|c| Carry {
        pitch: c.pitch,
        lift: if prior.is_some() || kind == FlightKind::Step { Some(c.lift) } else { None },
        s: s0,
    });
    let held = if kind == FlightKind::Gait { Some(prior.and_then(|p| p.held).unwrap_or([hp[0], hp[1]])) } else { None };
    f.swing = Some(Swing {
        kind,
        from: hp,
        from_yaw: hyaw,
        to: hp,
        to_yaw: hyaw,
        s0,
        s: s0,
        t: 0.0,
        dur: if dur == 0.0 || dur.is_nan() { step_time } else { dur },
        carry,
        held,
        m: 0.0,
        bow: 0.0,
        rate: 1.0,
    });
}

/// ONE FRAME OF THE GAIT: steps `s` in place.
pub fn step_gait(s: &mut GaitState, input: &GaitInput, body: &GaitBody, dt: f64) {
    let dt = if !finite(dt) || dt < 0.0 { 0.0 } else { dt };
    let u_h = if finite(input.units_per_m) && input.units_per_m > 0.0 { input.units_per_m } else { 1.0 };
    let u_v = if finite(input.units_per_mz) && input.units_per_mz > 0.0 { input.units_per_mz } else { u_h };
    let grounded = input.grounded;
    s.stance = input.stance;
    s.step_time = if finite(input.step_time) { Some(input.step_time) } else { None };
    // the heading: the body's own turn - a deck's turn is the ground's, so the feet ride it
    let yaw = if finite(input.yaw) { input.yaw } else { s.yaw.unwrap_or(0.0) };
    let carried = if finite(input.carried_yaw) { input.carried_yaw } else { 0.0 };
    let fresh = s.yaw.is_none();
    let d_yaw = match s.yaw {
        None => 0.0,
        Some(sy) => wrap_angle(wrap_angle(yaw - sy) - s.carried.map_or(0.0, |c| carried - c)),
    };
    let snap = fresh || d_yaw.abs() > turn::SNAP * RAD || (dt > 0.0 && d_yaw.abs() / dt > turn::RATE);
    // the ground crossed this frame, in the body's frame (rig units)
    let (mut dx, mut dy, mut dz, mut dist, mut placed) = (0.0, 0.0, 0.0, 0.0, false);
    match input.travel {
        Some(tr) if finite(tr[0]) && finite(tr[1]) && finite(tr[2]) => {
            if let Some(prev) = s.travel {
                let (wx, wy, wz) = (tr[0] - prev[0], tr[1] - prev[1], tr[2] - prev[2]);
                let h = hyp2(wx, wz);
                if !(h <= limits::PLACED * js_max(dt, 1.0 / 240.0) + 0.05) {
                    placed = true;
                } else {
                    let y0 = s.yaw.unwrap_or(yaw);
                    let (c, sn) = (cos(y0), sin(y0));
                    dx = (wx * c - wz * sn) * u_h;
                    dy = (wx * sn + wz * c) * u_h;
                    dz = wy * u_v;
                    dist = h;
                }
            }
            s.travel = Some(tr);
        }
        _ => {
            s.travel = None;
            let z = |x: f64| if x.is_nan() { 0.0 } else { x };
            let (fwd, side, v) = (z(input.forward), z(input.strafe), z(input.speed));
            if hyp2(fwd, side) > 1e-3 && v > 0.05 && grounded && finite(v) {
                let d = norm([side, fwd, 0.0]);
                dist = js_min(v, limits::PLACED) * dt;
                dx = d[0] * dist * u_h;
                dy = d[1] * dist * u_h;
            }
        }
    }
    // the pace, and the gait's coming on and going off (with hysteresis)
    s.speed = ease(s.speed, if dt > 0.0 { dist / dt } else { s.speed }, gait_ease::SPEED, dt);
    if !finite(s.speed) {
        s.speed = 0.0;
    }
    let was = s.walking;
    s.walking = grounded && if s.walking { s.speed > limits::OFF } else { s.speed > limits::ON };
    if dist > 1e-6 && (dx != 0.0 || dy != 0.0) {
        let th_t = v8math::atan2(dx, dy);
        let off = wrap_angle(th_t - s.th);
        s.th = if !was || off.abs() > limits::REVERSE * RAD {
            th_t
        } else {
            wrap_angle(s.th + off * (1.0 - exp(-dt / gait_ease::DIR)))
        };
    }
    s.dir = [sin(s.th), cos(s.th)];
    s.move_ = ease(
        s.move_,
        if s.walking { 1.0 } else { 0.0 },
        if s.walking { gait_ease::MOVE_IN } else { gait_ease::MOVE_OUT },
        dt,
    );
    if !s.walking && s.move_ < 1e-3 {
        s.move_ = 0.0;
    }
    s.run = ease(s.run, if s.walking && input.running && !input.sneaking { 1.0 } else { 0.0 }, gait_ease::STYLE, dt);
    s.sneak = ease(s.sneak, if input.sneaking { 1.0 } else { 0.0 }, gait_ease::STYLE, dt);
    // the stride and its clock: by the ground crossed, never by a clock of its own
    let b = blend_style(s.run, s.sneak, input.kind);
    let shape = stride_shape(s, input, body, &b);
    let stride = shape.stride;
    s.d_phase = if s.walking && stride > 1e-6 { (dist * u_h) / stride } else { 0.0 };
    s.phase = frac(s.phase + s.d_phase);
    // the steer: the hips toward the travel, the backpedal past its angle
    let off_deg = s.th.abs() / RAD;
    if s.back {
        if off_deg < steer::BACK - steer::HYST {
            s.back = false;
        }
    } else if off_deg > steer::BACK + steer::HYST {
        s.back = true;
    }
    let psi_want = if !s.walking {
        0.0
    } else if s.back {
        -clamp(wrap_angle(s.th - PI) * steer::BACK_SHARE, -steer::BACK_MAX * RAD, steer::BACK_MAX * RAD)
    } else {
        -clamp(s.th * steer::FORWARD, -steer::MAX * RAD, steer::MAX * RAD)
    };
    s.psi = ease(s.psi, psi_want, gait_ease::STEER, dt);
    s.back_share = ease(s.back_share, if s.walking && s.back { 1.0 } else { 0.0 }, gait_ease::BACK, dt);
    s.along = ease(s.along, cos(s.th + s.psi), gait_ease::BACK, dt);
    // the lean into a quickening, and the bank into a turn
    let accel = if dt > 0.0 { (s.speed - s.last_speed) / dt } else { 0.0 };
    s.last_speed = s.speed;
    if snap {
        s.yaw_rate = 0.0;
    } else if dt > 0.0 {
        s.yaw_rate = ease(s.yaw_rate, d_yaw / dt, 0.1, dt);
    }
    s.lean = ease(s.lean, clamp(accel * 0.012, -0.12, 0.16) * s.move_, gait_ease::LEAN, dt);
    s.bank = ease(s.bank, clamp(s.yaw_rate * s.speed * 0.022, -0.2, 0.2) * s.move_, gait_ease::LEAN, dt);
    s.t += dt;
    // the ground's slope: the rise the body's own travel made over its run
    if placed || snap {
        s.slope = [0.0, 0.0];
    } else {
        if d_yaw != 0.0 {
            s.slope = rot_xy(s.slope, d_yaw);
        }
        let run = hyp2(dx, dy);
        if grounded && run > 1e-4 {
            let along = clamp(dz / run, -limits::SLOPE, limits::SLOPE);
            let (ux, uy) = (dx / run, dy / run);
            let g = s.slope[0] * ux + s.slope[1] * uy;
            let k = 1.0 - exp(-dt / gait_ease::SLOPE);
            let ng = g + (along - g) * k;
            s.slope = [s.slope[0] + ux * (ng - g), s.slope[1] + uy * (ng - g)];
        }
    }
    s.yaw = Some(yaw);
    s.carried = Some(carried);
    let fr = Frame { dt, dx, dy, dz, d_yaw, snap: snap || placed || s.air, was };
    step_feet(s, input, body, &b, &shape, fr);
    s.air = !grounded;
    // the body's own clock catches the feet's up when they set it
    let catch_up = s.lag * (1.0 - exp(-s.d_phase / gait_ease::PHASE));
    s.lag -= clamp(catch_up, -0.5 * s.d_phase, 0.5 * s.d_phase);
    if !s.walking && s.move_ == 0.0 {
        s.lag = 0.0;
    }
    s.shown = frac(s.phase + s.lag);
}

struct Frame {
    dt: f64,
    dx: f64,
    dy: f64,
    dz: f64,
    d_yaw: f64,
    snap: bool,
    was: bool,
}

fn step_feet(s: &mut GaitState, input: &GaitInput, body: &GaitBody, b: &Blend, shape: &Shape, fr: Frame) {
    let p = &b.row;
    let l = body.leg;
    let Shape { beta, stride, shift, m, fr_share, .. } = *shape;
    let Frame { dt, dx, dy, dz, d_yaw, snap, was } = fr;
    let spots = [standing_spot(0, body, s.stance.as_ref()), standing_spot(1, body, s.stance.as_ref())];
    let slope = s.slope;
    if snap || s.feet[0].is_none() || s.feet[1].is_none() {
        for side in 0..2 {
            s.feet[side] = Some(plant_at(slope, spots[side].0, spots[side].1));
        }
    } else {
        let carry = |q: V3| {
            let r = rot_xy([q[0] - dx, q[1] - dy], d_yaw);
            [r[0], r[1], q[2] - dz]
        };
        for f in s.feet.iter_mut().flatten() {
            match f.swing.as_mut() {
                None => {
                    f.p = carry(f.p);
                    f.yaw += d_yaw;
                }
                Some(sw) => {
                    sw.from = carry(sw.from);
                    sw.from_yaw += d_yaw;
                    if sw.kind == FlightKind::Gait {
                        sw.to = carry(sw.to);
                        sw.to_yaw += d_yaw;
                    }
                }
            }
        }
    }
    let a = (stride * beta) / 2.0;
    let hr = [cos(s.psi), sin(s.psi)];
    let d = s.dir;
    let hd = hr[0] * d[0] + hr[1] * d[1];
    let across = 1.0 / js_max(0.5, js_max(0.0, 1.0 - hd * hd).sqrt());
    let perp = [(hr[0] - hd * d[0]) * across, (hr[1] - hd * d[1]) * across];
    let lane_w = body.hip_width * 0.5 * js_max(p.width, 0.24);
    let (speed, yaw_rate, psi) = (s.speed, s.yaw_rate, s.psi);
    let upm = or1(input.units_per_m);
    let gait_target = |side: usize, sw: f64, rate: f64| -> (V3, f64) {
        let n = [body.rest_hip[0] + perp[0] * LANE[side] * lane_w, body.rest_hip[1] + perp[1] * LANE[side] * lane_w];
        let ahead = ((1.0 - sw) * (1.0 - beta) * stride) / rate;
        let tn = if speed > 0.05 { -yaw_rate * (ahead / (or1(speed) * upm)) } else { 0.0 };
        let (mut ox, mut oy) = (0.0, 0.0);
        let nn = if tn.abs() > 1e-3 { 6 } else { 1 };
        for k in 0..nn {
            let r = rot_xy(d, (tn * (k as f64 + 0.5)) / nn as f64);
            ox += (r[0] * ahead) / nn as f64;
            oy += (r[1] * ahead) / nn as f64;
        }
        let land =
            rot_xy([n[0] + d[0] * (a + shift) - body.rest_hip[0], n[1] + d[1] * (a + shift) - body.rest_hip[1]], tn);
        let (x, y) = (body.rest_hip[0] + ox + land[0], body.rest_hip[1] + oy + land[1]);
        ([x, y, ground_at(slope, x, y)], psi + tn)
    };
    let along_of = |side: usize, q: V3| {
        let nx = body.rest_hip[0] + perp[0] * LANE[side] * lane_w;
        let ny = body.rest_hip[1] + perp[1] * LANE[side] * lane_w;
        (q[0] - nx) * d[0] + (q[1] - ny) * d[1]
    };
    let hold_z = hip_plan(s, body, b, shape).low - 0.06 * l - body.ankle;
    let out_of_plan = |side: usize, q: V3| {
        let r = body.leg_of(side) * 0.992;
        let h = hold_z - q[2];
        let jx = body.rest_hip[0] + hr[0] * LANE[side] * body.hip_width * 0.5;
        let jy = body.rest_hip[1] + hr[1] * LANE[side] * body.hip_width * 0.5;
        hyp2(q[0] - jx, q[1] - jy) > js_max(0.0, r * r - h * h).sqrt()
    };
    let reach_min = js_min(body.leg_of(0), body.leg_of(1)) * 0.992;
    let far_reach = js_max(0.0, reach_min * reach_min - (HIP_FLOOR * l).powi(2)).sqrt();
    let stand_target = |side: usize| {
        let q = spots[side].0;
        ([q[0], q[1], ground_at(slope, q[0], q[1])], spots[side].1)
    };
    let step_time =
        s.step_time.unwrap_or_else(|| clamp(turn::TIME / (1.0 + yaw_rate.abs() / 3.0), turn::MIN_TIME, turn::TIME));
    // the walk begins from where the feet stand
    if s.walking && !was {
        let back = |f: &Foot| {
            let q = f.swing.as_ref().map_or(f.p, |sw| flight_now(sw).0);
            (q[0] - body.rest_hip[0]) * d[0] + (q[1] - body.rest_hip[1]) * d[1]
        };
        let lead = if back(s.feet[0].as_ref().unwrap()) <= back(s.feet[1].as_ref().unwrap()) { 0 } else { 1 };
        s.phase = frac(0.5 * beta + OFFSET[1 - lead]);
        s.lag = 0.0;
    }
    let swing_time = if speed > 0.05 && stride > 0.0 { ((1.0 - beta) * stride) / (speed * upm) } else { turn::TIME };
    for side in 0..2 {
        let mut f = s.feet[side].take().unwrap();
        let clock = frac(s.phase - OFFSET[side]);
        if f.swing.is_none() {
            f.u = Some(match f.u {
                Some(u) if s.walking && was => frac(u + s.d_phase),
                _ => clock,
            });
        }
        let u = if f.swing.is_some() { clock } else { f.u.unwrap() };
        let prev_u = f.last_u.unwrap_or(u);
        f.last_u = Some(u);
        if s.walking {
            if f.swing.is_none() && u < beta {
                f.armed = true;
            }
            if !was {
                f.armed = true;
            }
            let along = if f.swing.is_none() && s.walking { along_of(side, f.p) } else { 0.0 };
            let behind = f.swing.is_none()
                && s.walking
                && (along < shift - (a + 0.1 * l)
                    || (along < 0.0 && out_of_plan(side, f.p))
                    || hyp2(f.p[0] - body.rest_hip[0], f.p[1] - body.rest_hip[1]) > far_reach);
            if behind {
                let other_flying = s.feet[1 - side].as_ref().is_some_and(|o| o.swing.is_some());
                if !other_flying {
                    let to = frac(beta + OFFSET[side] + 1e-4);
                    s.lag = wrap_half(s.lag + s.phase - to);
                    s.phase = to;
                }
                f.armed = true;
            }
            let lifts = f.swing.is_none() && f.armed && (u >= beta || behind);
            let mut lifted = false;
            if lifts || (f.swing.as_ref().is_some_and(|sw| sw.kind == FlightKind::Step) && u >= beta) {
                let late = u >= beta && !(prev_u < beta);
                fly(
                    &mut f,
                    FlightKind::Gait,
                    if late { clamp01((u - beta) / js_max(1e-3, 1.0 - beta)) } else { 0.0 },
                    0.0,
                    step_time,
                );
                if !late {
                    f.swing.as_mut().unwrap().s =
                        if u >= beta { clamp01((u - beta) / js_max(1e-3, 1.0 - beta)) } else { 0.0 };
                }
                f.armed = false;
                lifted = true;
            }
            if f.swing.as_ref().is_some_and(|sw| sw.kind == FlightKind::Gait) {
                let cur = f.cur;
                let sw = f.swing.as_mut().unwrap();
                let by_ground = s.d_phase / js_max(1e-3, 1.0 - beta);
                let by_clock = dt / FLIGHT_MAX;
                let gap = wrap_half(u - (beta + (sw.s + if lifted { 0.0 } else { by_ground }) * (1.0 - beta)));
                sw.rate = if by_ground > by_clock { 1.0 + clamp(4.0 * gap, -0.25, 0.25) } else { 1.0 };
                let inc = if lifted { 0.0 } else { js_max(by_ground * sw.rate, by_clock) };
                let mut t = gait_target(side, js_min(1.0, sw.s + inc), sw.rate);
                let here = flight_now(sw).0;
                let leap = js_max(LEAP * l, 0.3 * hyp2(t.0[0] - here[0], t.0[1] - here[1]));
                let leapt = hyp2(t.0[0] - sw.to[0], t.0[1] - sw.to[1]) > leap && sw.s + inc > sw.s0;
                if leapt {
                    rebase(sw, Some(t.0), stride);
                    if let Some(c) = cur {
                        sw.carry = Some(Carry { pitch: c.pitch, lift: Some(c.lift), s: sw.s });
                    }
                }
                let s_raw = sw.s + inc;
                sw.s = js_min(1.0, s_raw);
                if leapt {
                    t = gait_target(side, sw.s, sw.rate);
                    sw.to = t.0;
                    sw.to_yaw = t.1;
                }
                if sw.s >= 1.0 {
                    let past = if inc > 0.0 { clamp01((s_raw - 1.0) / inc) * s.d_phase } else { 0.0 };
                    let mut n = plant_at(slope, [sw.to[0], sw.to[1]], sw.to_yaw);
                    n.p = sw.to;
                    n.last_u = Some(past);
                    n.u = Some(past);
                    s.feet[side] = Some(n);
                    continue;
                }
                sw.to = t.0;
                sw.to_yaw = t.1;
                sw.m = m;
                sw.bow = clamp(yaw_rate * js_min(swing_time, FLIGHT_MAX) * (1.0 - sw.s0), -2.4, 2.4);
            }
        } else if let Some(sw) = f.swing.filter(|sw| sw.kind == FlightKind::Gait) {
            let dur = clamp((1.0 - flight_progress(&sw)) * swing_time, 0.08, turn::TIME);
            fly(&mut f, FlightKind::Step, 0.0, dur, step_time);
        }
        s.feet[side] = Some(f);
    }
    if !s.walking {
        settle(s, body, &spots, step_time);
    }
    // each step in place on its own clock, toward its place now
    for side in 0..2 {
        let f = s.feet[side].as_mut().unwrap();
        let Some(sw) = f.swing.as_mut().filter(|sw| sw.kind == FlightKind::Step) else { continue };
        let t = stand_target(side);
        if hyp2(t.0[0] - sw.to[0], t.0[1] - sw.to[1]) > LEAP * l && sw.t > 0.0 {
            rebase(sw, None, 0.0);
        }
        sw.to = t.0;
        sw.to_yaw = t.1;
        sw.t += dt;
        if sw.t >= sw.dur {
            let mut n = plant_at(slope, [t.0[0], t.0[1]], t.1);
            n.p = t.0;
            *f = n;
        }
    }
    // what gait_pose reads: each foot's print and turn, its pitch and its lift
    let c = clamp(s.along, -1.0, 1.0);
    let bias = b.foot_bias * RAD;
    let gait_lift =
        |sg: f64| lerp(p.lift, p.lift_fast, fr_share) * l * js_min(1.0, stride / (l * 0.6)) * lift_profile(sg);
    let grade_along = |yaw: f64| -slope[0] * sin(yaw) + slope[1] * cos(yaw);
    let level = |g: f64, push: f64, strike: f64| -atan(g) * c.abs() * if c * g > 0.0 { push } else { strike };
    let back = c < 0.0;
    let ac = c.abs();
    let toe_end = |qe: f64| if qe > p.flat[1] { smooth((qe - p.flat[1]) / (1.0 - p.flat[1])) } else { 0.0 };
    let heel_end = |qe: f64| if qe < p.flat[0] { 1.0 - smooth(qe / p.flat[0]) } else { 0.0 };
    let leave_end = |se: f64| if se < 0.45 { 1.0 - smooth(se / 0.45) } else { 0.0 };
    let land_end = |se: f64| if se >= 0.45 { smooth((se - 0.45) / 0.55) } else { 0.0 };
    let (phase, walking, move_) = (s.phase, s.walking, s.move_);
    for side in 0..2 {
        let f = s.feet[side].as_mut().unwrap();
        let Some(sw) = f.swing else {
            let u = f.u.unwrap_or_else(|| frac(phase - OFFSET[side]));
            let q = if walking { Some(js_min(1.0, u / js_max(1e-3, beta))) } else { None };
            let g = grade_along(f.yaw);
            let qe = q.map_or(0.0, |q| if back { 1.0 - q } else { q });
            let ends = match q {
                None => 0.0,
                Some(_) if back => level(g, heel_end(qe), toe_end(qe)),
                Some(_) => level(g, toe_end(qe), heel_end(qe)),
            };
            let pitch = (if q.is_some() { stance_pitch(qe, p) * ac * RAD + ends } else { 0.0 }) * move_ + bias;
            f.cur = Some(Cur {
                p: f.p,
                yaw: f.yaw,
                planted: true,
                sp: 0.0,
                kind: None,
                pitch,
                grade: g,
                lift: 0.0,
                held: None,
            });
            continue;
        };
        let sp = flight_progress(&sw);
        let (at, at_yaw) = flight_at(&sw, sp);
        let g = grade_along(at_yaw);
        let (pitch, lift);
        if sw.kind == FlightKind::Gait {
            let se = if back { 1.0 - sw.s } else { sw.s };
            let ends = if back { level(g, land_end(se), leave_end(se)) } else { level(g, leave_end(se), land_end(se)) };
            let mut pt = swing_pitch(se, p) * ac * RAD + ends + bias;
            let mut lf = gait_lift(sw.s);
            if let Some(cr) = sw.carry {
                let k = smooth(clamp01(((sw.s - cr.s) / js_max(1e-3, 1.0 - cr.s)) * 2.0));
                pt = lerp(cr.pitch, pt, k);
                if let Some(cl) = cr.lift {
                    lf = lerp(cl, lf, k);
                }
            }
            pitch = pt;
            lift = lf;
        } else {
            let k = min_jerk(sp);
            let own = turn::LIFT * l * sin(PI * sp);
            pitch = sw.carry.map_or(bias, |cr| lerp(cr.pitch, bias, k));
            lift = match sw.carry.and_then(|cr| cr.lift) {
                Some(cl) => js_max(cl * (1.0 - k), own),
                None => own,
            };
        }
        f.cur = Some(Cur {
            p: at,
            yaw: at_yaw,
            planted: false,
            sp,
            kind: Some(sw.kind),
            pitch,
            grade: g,
            lift,
            held: sw.held,
        });
    }
}

/// STANDING: the feet that stand off their place step to it one at a time.
fn settle(s: &mut GaitState, body: &GaitBody, spots: &[([f64; 2], f64); 2], step_time: f64) {
    let l = body.leg;
    let off = |f: &Foot, side: usize| -> (f64, f64) {
        if f.swing.is_some() {
            return (0.0, 0.0);
        }
        let t = spots[side];
        (hyp2(f.p[0] - t.0[0], f.p[1] - t.0[1]) / l, wrap_angle(f.yaw - t.1).abs() / RAD)
    };
    let need = |o: (f64, f64), k: f64| o.0 > turn::DIST * k || o.1 > turn::STEP * k;
    let o = [off(s.feet[0].as_ref().unwrap(), 0), off(s.feet[1].as_ref().unwrap(), 1)];
    let flying = s.feet.iter().any(|f| f.as_ref().unwrap().swing.is_some());
    if flying {
        for side in 0..2 {
            let f = s.feet[side].as_mut().unwrap();
            if f.swing.is_none() && o[side].1 > turn::MAX {
                fly(f, FlightKind::Step, 0.0, 0.0, step_time);
            }
        }
        return;
    }
    let score = |side: usize| o[side].0 / turn::DIST + o[side].1 / turn::STEP;
    let turn_side = if s.yaw_rate > 0.05 {
        Some(1)
    } else if s.yaw_rate < -0.05 {
        Some(0)
    } else {
        None
    };
    let mut pick = None;
    if need(o[0], 1.0) || need(o[1], 1.0) {
        pick = Some(match turn_side {
            Some(ts) if need(o[ts], 1.0) => ts,
            _ => {
                if score(0) >= score(1) {
                    0
                } else {
                    1
                }
            }
        });
    } else if let Some(last) = s.last_stepped {
        let other = 1 - last;
        if need(o[other], 0.5) {
            pick = Some(other);
        }
    }
    if let Some(pk) = pick {
        fly(s.feet[pk].as_mut().unwrap(), FlightKind::Step, 0.0, 0.0, step_time);
        s.last_stepped = Some(pk);
    } else if !need(o[0], 0.5) && !need(o[1], 0.5) {
        s.last_stepped = None;
    }
}

/// THE HIPS' PLANNED HEIGHT for the stride's shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HipPlan {
    pub hip_h0: f64,
    pub dip: f64,
    pub sink: f64,
    pub run_h: f64,
    pub low: f64,
}
pub fn hip_plan(s: &GaitState, body: &GaitBody, b: &Blend, shape: &Shape) -> HipPlan {
    let p = &b.row;
    let l = body.leg;
    let Shape { stride, beta, fr_share, carriage, reach, sweep, grade, shift, .. } = *shape;
    let stand_h = lerp(stand::HEIGHT, stand::SNEAK_HEIGHT, s.sneak) * b.stand_height;
    let hip_h0 = body.ankle + lerp(stand_h, carriage, s.move_) * l;
    let half_stance = (stride * beta) / 2.0 + flight_overshoot(1.0 - beta, p.land) * stride;
    let ac = js_min(1.0, s.along.abs()) * s.move_;
    let way = if s.along < 0.0 { -1.0 } else { 1.0 };
    let strike_p = (if way > 0.0 { p.heel } else { -p.toe_off }) * ac * RAD;
    let push_p = (if way > 0.0 { -p.toe_off } else { p.heel }) * ac * RAD;
    let top = |x: f64, z: f64, pitch: f64| {
        let pl = foot_place([0.0, x * way], pitch, [0.0, 1.0], body);
        z + pl.at[2] + js_max(0.0, reach * reach - js_min(reach * 0.98, pl.at[1].abs()).powi(2)).sqrt()
    };
    let ends = |half: f64| {
        js_min(top(half + shift, grade * (half + shift), strike_p), top(shift - half, grade * (shift - half), push_p))
    };
    let need = js_max(0.0, hip_h0 - ends(half_stance));
    let sink = p.bob * l * js_min(1.0, fr_share * 2.0 + 0.3);
    let dip = js_max(sink, need * 1.04);
    let run_h = js_min(hip_h0, ends(js_min(sweep, (stride * beta) / 2.0)));
    let low = lerp(hip_h0 - s.move_ * dip, lerp(hip_h0, run_h, s.move_) - s.move_ * sink, b.run);
    HipPlan { hip_h0, dip, sink, run_h, low }
}

fn smin(a: f64, b: f64, k: f64) -> f64 {
    let hh = js_max(k - (a - b).abs(), 0.0) / k;
    js_min(a, b) - hh * hh * k * 0.25
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootPose {
    pub at: V3,
    pub toe: V3,
    pub up: V3,
    pub stance: bool,
    pub lift: f64,
    pub sp: f64,
    pub kind: Option<FlightKind>,
    pub held: Option<[f64; 2]>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HipPose {
    pub at: V3,
    pub yaw: f64,
    pub roll: f64,
    pub pitch: f64,
    /// The plan's height, and each leg's hold on the hips ([L, R]; infinity where it holds none).
    pub planned: f64,
    pub limits: [f64; 2],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChestPose {
    pub yaw: f64,
    pub roll: f64,
    pub pitch: f64,
    pub breath: f64,
    pub wave_yaw: f64,
    pub wave_roll: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmPose {
    pub swing: f64,
    pub bias: f64,
    pub elbow: [f64; 2],
    pub abduct: f64,
    pub phase: f64,
}
/// THE GAIT'S POSE this frame, in the rig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaitPose {
    pub move_: f64,
    pub phase: f64,
    pub duty: f64,
    pub stride: f64,
    pub fr_share: f64,
    pub run: f64,
    pub sneak: f64,
    pub back: bool,
    pub speed: f64,
    pub hip: HipPose,
    pub chest: ChestPose,
    pub feet: [Option<FootPose>; 2],
    pub arm: ArmPose,
}

pub fn gait_pose(s: &GaitState, input: &GaitInput, body: &GaitBody) -> GaitPose {
    let b = blend_style(s.run, s.sneak, input.kind);
    let p = &b.row;
    let l = body.leg;
    let shape = stride_shape(s, input, body, &b);
    let Shape { stride, beta, fr_share, .. } = shape;
    let mv = s.move_;
    let phi = s.shown;
    let psi = s.psi;
    let hr = [cos(psi), sin(psi)];
    let c = clamp(s.along, -1.0, 1.0);
    let stance = s.stance.as_ref();
    let mut feet = [None, None];
    let mut twist = 0.0;
    for side in 0..2 {
        let Some(cur) = s.feet[side].as_ref().and_then(|f| f.cur) else { continue };
        let pl = foot_place_on(cur.p, cur.pitch, cur.grade, [-sin(cur.yaw), cos(cur.yaw)], body);
        feet[side] = Some(FootPose {
            at: [pl.at[0], pl.at[1], pl.at[2] + cur.lift],
            toe: pl.toe,
            up: pl.up,
            stance: cur.planted,
            lift: cur.lift,
            sp: cur.sp,
            kind: cur.kind,
            held: cur.held,
        });
        twist += cur.yaw - stance.and_then(|st| st.toe[side]).unwrap_or(0.0) * RAD;
    }
    // the hips
    let idle = 1.0 - mv;
    let sway = p.sway * l * mv;
    let mid_l = beta / 2.0;
    let sway_wave = -cos(2.0 * PI * (phi - mid_l));
    let list_wave = cos(2.0 * PI * (phi - mid_l));
    let walk_bob = (1.0 - cos(4.0 * PI * (phi - mid_l))) / 2.0;
    let HipPlan { hip_h0, dip, sink, run_h, .. } = hip_plan(s, body, &b, &shape);
    let walk_dip = dip * walk_bob;
    let run_z = if beta < 0.5 {
        let u = |side: usize| frac(phi - OFFSET[side]);
        match (0..2).find(|&side| u(side) < beta) {
            Some(standing) => -sink * sin((PI * u(standing)) / beta),
            None => {
                let flight = 0.5 - beta;
                let tau = clamp01((frac(phi - beta) % 0.5) / flight);
                ((PI * sink * flight) / (4.0 * beta)) * 4.0 * tau * (1.0 - tau)
            }
        }
    } else {
        (-sink * (1.0 + cos(4.0 * PI * (phi - mid_l)))) / 2.0
    };
    let hip_h = lerp(hip_h0 - mv * walk_dip, lerp(hip_h0, run_h, mv) + mv * run_z, b.run);
    let breath_t = (2.0 * PI * s.t) / stand::BREATH;
    let shift_t = (2.0 * PI * s.t) / stand::SHIFT;
    let hip_shift = stance.and_then(|st| st.hip_shift).map_or([0.0, 0.0], |h| [h[0] * l, h[1] * l]);
    let hip_xy = [
        body.rest_hip[0] + hr[0] * sway * sway_wave + idle * stand::SHIFT_SWAY * l * sin(shift_t) + hip_shift[0] * idle,
        body.rest_hip[1] + hr[1] * sway * sway_wave + hip_shift[1] * idle,
    ];
    let hip_yaw = psi * mv + (twist * 0.25 + stance.and_then(|st| st.hip_yaw).unwrap_or(0.0) * RAD) * idle
        - p.hip_yaw * RAD * cos(2.0 * PI * phi) * mv * c;
    let hip_roll = p.hip_list * RAD * list_wave * mv + idle * stand::SHIFT_LIST * RAD * sin(shift_t);
    let stand_tilt = lerp(stand::HIP_TILT, stand::SNEAK_HIP_TILT, s.sneak) * b.stand_tilt;
    let hip_pitch = lerp(stand_tilt, p.hip_tilt, mv) * RAD + p.hip_tilt_wave * RAD * cos(4.0 * PI * (phi - mid_l)) * mv;
    let mut hip_z = hip_h;
    let mut lims = [f64::INFINITY; 2];
    for side in 0..2 {
        let Some(f) = feet[side] else { continue };
        let sign = LANE[side];
        let jx = hip_xy[0] + cos(hip_yaw) * sign * body.hip_width * 0.5;
        let jy = hip_xy[1] + sin(hip_yaw) * sign * body.hip_width * 0.5;
        let dz = -sign * sin(hip_roll) * body.hip_width * 0.5;
        let reach = body.leg_of(side) * 0.992;
        let leaving = !f.stance && f.kind == Some(FlightKind::Gait) && f.sp < 0.35;
        let dxy = js_min(
            hyp2(f.at[0] - jx, f.at[1] - jy),
            match (leaving, f.held) {
                (true, Some(h)) => hyp2(h[0] - jx, h[1] - jy),
                _ => f64::INFINITY,
            },
        );
        let in_reach = if f.stance || leaving {
            1.0
        } else {
            smooth(clamp01((js_max(0.0, reach * reach - (HIP_FLOOR * l).powi(2)).sqrt() - dxy) / (0.2 * l)))
        };
        let top = js_max(
            f.at[2] - if leaving { 0.0 } else { f.lift } + js_max(0.0, reach * reach - dxy * dxy).sqrt() - dz,
            body.ankle + HIP_FLOOR * l,
        );
        let holds = in_reach
            * if f.stance || f.kind != Some(FlightKind::Gait) {
                1.0
            } else {
                js_max(1.0 - smooth(clamp01(f.sp / 0.25)), smooth(clamp01((f.sp - 0.45) / 0.45)))
            };
        if holds.is_nan() || holds <= 0.0 {
            continue;
        }
        lims[side] = top;
        hip_z = lerp(hip_z, smin(hip_z, top, l * 0.04), holds);
    }
    // the chest
    let breath = sin(breath_t) * stand::BREATH_PITCH * RAD * idle;
    let chest_yaw = p.chest_yaw * RAD * cos(2.0 * PI * phi) * mv * c;
    let counter_drop = -p.chest_roll * RAD * list_wave * mv;
    let chest_roll = counter_drop + s.bank;
    let stand_lean = lerp(stand::LEAN, stand::SNEAK_LEAN, s.sneak) * b.stand_lean;
    let chest_pitch = lerp(stand_lean, p.lean, mv) * RAD + s.lean - breath
        + stance.and_then(|st| st.lean).unwrap_or(0.0) * RAD * idle;
    // the free arms: a backpedal swings them the other way
    let swing = p.arm_swing * RAD * cos(2.0 * PI * phi) * mv * (1.0 - 2.0 * s.back_share);
    GaitPose {
        move_: mv,
        phase: phi,
        duty: beta,
        stride,
        fr_share,
        run: b.run,
        sneak: b.sneak,
        back: s.back,
        speed: s.speed,
        hip: HipPose {
            at: [hip_xy[0], hip_xy[1], hip_z],
            yaw: hip_yaw,
            roll: hip_roll,
            pitch: hip_pitch,
            planned: hip_h,
            limits: lims,
        },
        chest: ChestPose {
            yaw: chest_yaw,
            roll: chest_roll,
            pitch: chest_pitch,
            breath: sin(breath_t) * idle,
            wave_yaw: chest_yaw,
            wave_roll: counter_drop,
        },
        feet,
        arm: ArmPose { swing, bias: p.arm_bias * RAD * mv, elbow: p.arm_elbow, abduct: p.arm_abduct * RAD, phase: phi },
    }
}
