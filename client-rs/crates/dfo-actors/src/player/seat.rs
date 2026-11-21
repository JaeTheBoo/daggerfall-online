//! The pure rules of `src/player/seatPose.js`: the table's top on the wire, the seated motion bag's stillness, and
//! the seated and saddled bodies' world requests (hands, feet, hips) the climb rig solves. The rig's own mapping
//! (`seatRequestFor`/`saddleRequestFor` through src/combat/climbRig.js) is drawing.

use crate::shared::{js_round, jsmath};

pub const SEAT_TOP_STEP: f64 = 0.05;
pub const SEAT_TOP_DEFAULT: f64 = 0.8;
pub const SEAT_HIP_DROP: f64 = 0.48;
pub const SEAT_PELVIS_HEIGHT: f64 = 1.09;
pub const SEATED_HIP_HEIGHT: f64 = SEAT_PELVIS_HEIGHT - SEAT_HIP_DROP;
/// src/player/motor.js `EYE_HEIGHT`, lowered by the hips' drop.
pub const SEATED_EYE_HEIGHT: f64 = 1.7 - SEAT_HIP_DROP;
pub const SEAT_OUT: f64 = 0.35;
pub const SEAT_HAND_ON: f64 = 0.1;
pub const SEAT_FOOT_AHEAD: f64 = 0.45;
pub const SEAT_FOOT_SIDE: f64 = 0.12;
pub const SEAT_ANKLE: f64 = 0.08;
pub const SEAT_HAND_SIDE: f64 = 0.2;
pub const SEAT_HAND_OVER: f64 = 0.04;
pub const STIRRUP_SIDE: f64 = 0.32;
pub const STIRRUP_DROP: f64 = 0.8;
pub const STIRRUP_AHEAD: f64 = 0.08;
pub const REIN_AHEAD: f64 = 0.36;
pub const REIN_UP: f64 = 0.18;
pub const REIN_SIDE: f64 = 0.12;
pub const SADDLE_LEAN_GALLOP: f64 = 0.28;
/// src/net/wire.js `POSE_SEAT_TOP_MAX`.
pub const POSE_SEAT_TOP_MAX: f64 = 40.0;

/// `seatTopByte(top)`: the table's top above the feet as the wire's byte (NaN reads 0).
pub fn seat_top_byte(top: f64) -> f64 {
    let t = if top.is_nan() { 0.0 } else { top };
    jsmath::min(POSE_SEAT_TOP_MAX, jsmath::max(1.0, js_round(t / SEAT_TOP_STEP)))
}

/// `seatTopOf(st)`: the byte back to metres, the default for none or a bad one.
pub fn seat_top_of(st: f64) -> f64 {
    if st.fract() == 0.0 && (1.0..=POSE_SEAT_TOP_MAX).contains(&st) {
        st * SEAT_TOP_STEP
    } else {
        SEAT_TOP_DEFAULT
    }
}

/// A hand's target: where it lies, its fingers and palm, the elbow's pole, weight and curl.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandReq {
    pub at: [f64; 3],
    pub fingers: [f64; 3],
    pub palm: [f64; 3],
    pub pole: [f64; 3],
    pub w: f64,
    pub curl: f64,
}

/// A foot's target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootReq {
    pub at: [f64; 3],
    pub toe: [f64; 3],
    pub pole: [f64; 3],
    pub w: f64,
}

/// The rig's world request (`{ origin, yaw, req }`), left hand and foot first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeatRequest {
    pub origin: [f64; 3],
    pub yaw: f64,
    pub offset: [f64; 3],
    /// The spine's lean (pitch), astride only.
    pub lean_pitch: Option<f64>,
    pub hands: [HandReq; 2],
    pub feet: [FootReq; 2],
}

/// `seatRigInput(feet, yaw, top, race)`: the body on a chair before a table's edge.
pub fn seat_rig_input(feet: [f64; 3], yaw: f64, top: f64, weight: f64, height: f64) -> SeatRequest {
    let (h, w) = (height, weight);
    let f = [jsmath::sin(yaw), 0.0, jsmath::cos(yaw)];
    let r = [jsmath::cos(yaw), 0.0, 0.0 - jsmath::sin(yaw)];
    let at = |ahead: f64, side: f64, up: f64| {
        [feet[0] + f[0] * ahead + r[0] * side, feet[1] + up, feet[2] + f[2] * ahead + r[2] * side]
    };
    let elbow = |side: f64| {
        let v = [r[0] * side + 0.0, -1.0, r[2] * side + 0.0];
        let l = jsmath::hypot3(v[0], v[1], v[2]);
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let hand = |side: f64| HandReq {
        at: at(SEAT_OUT + SEAT_HAND_ON, side * SEAT_HAND_SIDE * w, top + SEAT_HAND_OVER),
        fingers: f,
        palm: [0.0, -1.0, 0.0],
        pole: elbow(side),
        w: 1.0,
        curl: 0.3,
    };
    let foot = |side: f64| FootReq {
        at: at(SEAT_FOOT_AHEAD * w, side * SEAT_FOOT_SIDE * w, SEAT_ANKLE * h),
        toe: f,
        pole: f,
        w: 1.0,
    };
    SeatRequest {
        origin: feet,
        yaw,
        offset: [0.0, -SEAT_HIP_DROP * h, 0.0],
        lean_pitch: None,
        hands: [hand(-1.0), hand(1.0)],
        feet: [foot(-1.0), foot(1.0)],
    }
}

/// `saddleRigInput(feet, saddle, race)`: the body astride; `seat` is the hips' world point, `lean` the gait 0..1.
pub fn saddle_rig_input(
    feet: [f64; 3],
    seat: [f64; 3],
    yaw: f64,
    lean: Option<f64>,
    weight: f64,
    height: f64,
) -> SeatRequest {
    let (h, w) = (height, weight);
    let f = [jsmath::sin(yaw), 0.0, jsmath::cos(yaw)];
    let right = [jsmath::cos(yaw), 0.0, 0.0 - jsmath::sin(yaw)];
    let at = |ahead: f64, side: f64, up: f64| {
        [seat[0] + f[0] * ahead + right[0] * side, seat[1] + up, seat[2] + f[2] * ahead + right[2] * side]
    };
    let unit = |v: [f64; 3]| {
        let l = jsmath::hypot3(v[0], v[1], v[2]);
        let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
        [v[0] / l + 0.0, v[1] / l + 0.0, v[2] / l + 0.0]
    };
    let stirrup = |side: f64| FootReq {
        at: at(STIRRUP_AHEAD * h, side * STIRRUP_SIDE, -STIRRUP_DROP * h),
        toe: unit([f[0] + right[0] * side * 0.3, 0.0, f[2] + right[2] * side * 0.3]),
        pole: unit([f[0] * 0.85 + right[0] * side * 0.5, 0.0, f[2] * 0.85 + right[2] * side * 0.5]),
        w: 1.0,
    };
    let rein = |side: f64| HandReq {
        at: at(REIN_AHEAD * h, side * REIN_SIDE * w, REIN_UP * h),
        fingers: f,
        palm: unit([0.0, -1.0, 0.0]),
        pole: unit([right[0] * side * 0.6 - f[0] * 0.3, -0.75, right[2] * side * 0.6 - f[2] * 0.3]),
        w: 1.0,
        curl: 1.2,
    };
    SeatRequest {
        origin: feet,
        yaw,
        offset: [seat[0] - feet[0], seat[1] - feet[1] - SEAT_PELVIS_HEIGHT * h, seat[2] - feet[2]],
        lean_pitch: Some(SADDLE_LEAN_GALLOP * jsmath::min(1.0, jsmath::max(0.0, lean.unwrap_or(0.0)))),
        hands: [rein(-1.0), rein(1.0)],
        feet: [stirrup(-1.0), stirrup(1.0)],
    }
}
