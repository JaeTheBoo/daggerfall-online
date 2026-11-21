//! src/world/card/cardHand.js: the player's own two cards held up before the eye in seat view - fanned, lifted clear of the panel,
//! peeked at, squeezed - and the table-top hit tests a dragged chip pile uses.

// The negated comparisons are the JS's own: each is false for NaN, as the JS's is.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::makers::js::{cos, hypot, sin, PI};
use crate::mat::{multiply, Mat4};

use super::motion::{CARD_W, V3};
use super::scene::SeatPlace;
use super::tables::Frame;

pub const HELD_AT: V3 = [-0.03, -0.115, -0.27];
pub const HELD_FAN_DEG: f64 = 9.0;
pub const HELD_LEAN_DEG: f64 = 58.0;
pub const PEEK_LEAN_DEG: f64 = 14.0;
pub const HELD_GAP: f64 = CARD_W * 0.42;
pub const PEEK_GAP: f64 = CARD_W * 0.62;
pub const PEEK_RISE: f64 = 0.035;
pub const PEEK_RATE: f64 = 10.0;
pub const DRAG_LIFT: f64 = 0.015;
pub const HELD_LIFT_MAX: f64 = 0.08;
pub const HELD_PANEL_GAP_PX: f64 = 10.0;
pub const HELD_FIT_ASPECT: f64 = 0.8;
pub const HELD_EASE_S: f64 = 0.25;
pub const STACK_GRAB_M: f64 = 0.07;
pub const CLICK_SLOP: f64 = 0.012;
pub const CLICK_MS: f64 = 300.0;
pub const PUSH_FOLD: f64 = 0.1;
pub const SQUEEZE_PULL: f64 = 0.12;
pub const SQUEEZE_RISE: f64 = CARD_W * 0.55;
pub const SQUEEZE_TURN_DEG: f64 = 12.0;

/// src/world/mat4.js trs with V8's own cos and sin (crate::mat's uses the platform's): a held card's matrix is the JS's bit for bit.
fn trs(t: V3, rx_deg: f64, ry_deg: f64, rz_deg: f64) -> Mat4 {
    let d = PI / 180.0;
    let (rx, ry, rz) = (rx_deg * d, ry_deg * d, rz_deg * d);
    let (cx, sxn, cy, syn, cz, szn) = (cos(rx), sin(rx), cos(ry), sin(ry), cos(rz), sin(rz));
    #[rustfmt::skip]
    let m = [
        cy * cz + syn * sxn * szn, cx * szn, -syn * cz + cy * sxn * szn, 0.0,
        -cy * szn + syn * sxn * cz, cx * cz, syn * szn + cy * sxn * cz, 0.0,
        syn * cx, -sxn, cy * cx, 0.0,
        t[0], t[1], t[2], 1.0,
    ];
    m.map(|v| v as f32)
}

/// FACE_THE_EYE: a card's face turned to the eye.
pub fn face_the_eye() -> Mat4 {
    trs([0.0; 3], -90.0, 180.0, 0.0)
}

/// heldFit: how much nearer a narrow screen holds the cards.
pub fn held_fit(aspect: f64) -> f64 {
    if aspect > 0.0 && aspect < HELD_FIT_ASPECT {
        HELD_FIT_ASPECT / aspect
    } else {
        1.0
    }
}

/// src/player/tapRay.js invert4: the inverse of `m`, or None when it has none.
pub fn invert4(m: &Mat4) -> Option<Mat4> {
    let a = m.map(|v| v as f64);
    let (a00, a01, a02, a03, a10, a11, a12, a13) = (a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
    let (a20, a21, a22, a23, a30, a31, a32, a33) = (a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15]);
    let (b00, b01, b02) = (a00 * a11 - a01 * a10, a00 * a12 - a02 * a10, a00 * a13 - a03 * a10);
    let (b03, b04, b05) = (a01 * a12 - a02 * a11, a01 * a13 - a03 * a11, a02 * a13 - a03 * a12);
    let (b06, b07, b08) = (a20 * a31 - a21 * a30, a20 * a32 - a22 * a30, a20 * a33 - a23 * a30);
    let (b09, b10, b11) = (a21 * a32 - a22 * a31, a21 * a33 - a23 * a31, a22 * a33 - a23 * a32);
    let det = b00 * b11 - b01 * b10 + b02 * b09 + b03 * b08 - b04 * b07 + b05 * b06;
    if det == 0.0 || det.is_nan() {
        return None;
    }
    let det = 1.0 / det;
    #[rustfmt::skip]
    let out = [
        (a11 * b11 - a12 * b10 + a13 * b09) * det,
        (a02 * b10 - a01 * b11 - a03 * b09) * det,
        (a31 * b05 - a32 * b04 + a33 * b03) * det,
        (a22 * b04 - a21 * b05 - a23 * b03) * det,
        (a12 * b08 - a10 * b11 - a13 * b07) * det,
        (a00 * b11 - a02 * b08 + a03 * b07) * det,
        (a32 * b02 - a30 * b05 - a33 * b01) * det,
        (a20 * b05 - a22 * b02 + a23 * b01) * det,
        (a10 * b10 - a11 * b08 + a13 * b06) * det,
        (a01 * b08 - a00 * b10 - a03 * b06) * det,
        (a30 * b04 - a31 * b02 + a33 * b00) * det,
        (a21 * b02 - a20 * b04 - a23 * b00) * det,
        (a11 * b07 - a10 * b09 - a12 * b06) * det,
        (a00 * b09 - a01 * b07 + a02 * b06) * det,
        (a31 * b01 - a30 * b03 - a32 * b00) * det,
        (a20 * b03 - a21 * b01 + a22 * b00) * det,
    ];
    Some(out.map(|v| v as f32))
}

/// heldMatrices: the world matrices of `n` held cards for the camera's `view`, `peek` 0..1 raised to be read, lifted
/// `lift` clear of the panel, `fit` nearer on a narrow screen. None when the view has no inverse.
pub fn held_matrices(view: &Mat4, n: usize, peek: f64, lift: f64, fit: f64) -> Option<Vec<Mat4>> {
    let p = peek.clamp(0.0, 1.0);
    let f = fit.max(1.0);
    let camera = invert4(view)?;
    let lean = HELD_LEAN_DEG + (PEEK_LEAN_DEG - HELD_LEAN_DEG) * p;
    let gap = HELD_GAP + (PEEK_GAP - HELD_GAP) * p;
    let face = face_the_eye();
    Some(
        (0..n)
            .map(|i| {
                let k = i as f64 - (n as f64 - 1.0) / 2.0;
                let up = HELD_AT[1] + PEEK_RISE * p + lift.min(HELD_LIFT_MAX * f).max(0.0);
                let local =
                    trs([HELD_AT[0] + k * gap, f * up, f * HELD_AT[2] - k * 0.002], -lean, 0.0, -k * HELD_FAN_DEG);
                multiply(&camera, &multiply(&local, &face))
            })
            .collect(),
    )
}

fn quat_of(m: &Mat4) -> [f64; 4] {
    let m = m.map(|v| v as f64);
    let tr = m[0] + m[5] + m[10];
    if tr > 0.0 {
        let k = (tr + 1.0).sqrt() * 2.0;
        [(m[6] - m[9]) / k, (m[8] - m[2]) / k, (m[1] - m[4]) / k, k / 4.0]
    } else if m[0] > m[5] && m[0] > m[10] {
        let k = (1.0 + m[0] - m[5] - m[10]).sqrt() * 2.0;
        [k / 4.0, (m[4] + m[1]) / k, (m[8] + m[2]) / k, (m[6] - m[9]) / k]
    } else if m[5] > m[10] {
        let k = (1.0 + m[5] - m[0] - m[10]).sqrt() * 2.0;
        [(m[4] + m[1]) / k, k / 4.0, (m[9] + m[6]) / k, (m[8] - m[2]) / k]
    } else {
        let k = (1.0 + m[10] - m[0] - m[5]).sqrt() * 2.0;
        [(m[8] + m[2]) / k, (m[9] + m[6]) / k, k / 4.0, (m[1] - m[4]) / k]
    }
}

/// src/world/mat4.js quatToMat4.
fn quat_to_mat4([x, y, z, w]: [f64; 4]) -> Mat4 {
    let (xx, yy, zz, xy, xz, yz, wx, wy, wz) = (x * x, y * y, z * z, x * y, x * z, y * z, w * x, w * y, w * z);
    #[rustfmt::skip]
    let m = [
        1.0 - 2.0 * (yy + zz), 2.0 * (xy + wz), 2.0 * (xz - wy), 0.0,
        2.0 * (xy - wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz + wx), 0.0,
        2.0 * (xz + wy), 2.0 * (yz - wx), 1.0 - 2.0 * (xx + yy), 0.0,
        0.0, 0.0, 0.0, 1.0,
    ];
    m.map(|v| v as f32)
}

/// blendMatrix: `a` eased toward `b` by `u` - the turn by quaternion (the short way), the place straight.
pub fn blend_matrix(a: &Mat4, b: &Mat4, u: f64) -> Mat4 {
    let k = u.clamp(0.0, 1.0);
    let (qa, qb) = (quat_of(a), quat_of(b));
    let dot = qa[0] * qb[0] + qa[1] * qb[1] + qa[2] * qb[2] + qa[3] * qb[3];
    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
    let q: [f64; 4] = std::array::from_fn(|i| qa[i] + (qb[i] * sign - qa[i]) * k);
    let h = hypot(&q);
    let n = if h == 0.0 || h.is_nan() { 1.0 } else { h };
    let mut m = quat_to_mat4(q.map(|v| v / n));
    for i in 0..3 {
        let (x, y) = (a[12 + i] as f64, b[12 + i] as f64);
        m[12 + i] = (x + (y - x) * k) as f32;
    }
    m
}

/// heldLift: how far to lift the held cards (metres before the eye) so their bottom, `bottom_px` down an `h`-pixel
/// view, clears the panel's top by HELD_PANEL_GAP_PX.
pub fn held_lift(bottom_px: f64, panel_top_px: f64, h: f64, proj: &Mat4, fit: f64) -> f64 {
    let over = bottom_px - (panel_top_px - HELD_PANEL_GAP_PX);
    let p5 = proj[5] as f64;
    if !(over > 0.0) || !(h > 0.0) || !(p5 > 0.0) {
        return 0.0;
    }
    (HELD_LIFT_MAX * fit.max(1.0)).min((over * 2.0 * -HELD_AT[2]) / (p5 * h))
}

/// tablePoint: where the ray from `eye` along `dir` meets the plane y = `top`, if ahead and downward.
pub fn table_point(eye: V3, dir: Option<V3>, top: f64) -> Option<V3> {
    let dir = dir?;
    if !(dir[1] < -1e-6) {
        return None;
    }
    let s = (top - eye[1]) / dir[1];
    if !(s > 0.0) {
        return None;
    }
    Some([eye[0] + dir[0] * s, top, eye[2] + dir[2] * s])
}

/// onStack: a table point on a seat's chip stack.
pub fn on_stack(p: Option<V3>, place: &SeatPlace) -> bool {
    p.is_some_and(|p| hypot(&[p[0] - place.stack[0], p[2] - place.stack[2]]) <= STACK_GRAB_M)
}

/// onTable: a table point within the top's frame, `inset` in from its edges.
pub fn on_table(p: Option<V3>, frame: Option<&Frame>, inset: f64) -> bool {
    let (Some(p), Some(frame)) = (p, frame) else {
        return false;
    };
    let (dx, dz) = (p[0] - frame.centre[0], p[2] - frame.centre[2]);
    let a = [sin(frame.axis_yaw), cos(frame.axis_yaw)];
    (dx * a[0] + dz * a[1]).abs() <= frame.half_long - inset
        && (dx * a[1] - dz * a[0]).abs() <= frame.half_short - inset
}

/// inBetZone: a table point past the seat's hole cards (and, given the frame, on the top) - a pile let go there bets.
pub fn in_bet_zone(p: Option<V3>, place: &SeatPlace, frame: Option<&Frame>) -> bool {
    let Some(q) = p else {
        return false;
    };
    if frame.is_some() && !on_table(p, frame, 0.0) {
        return false;
    }
    let f = [sin(place.yaw), cos(place.yaw)];
    let depth = |q: V3| q[0] * f[0] + q[2] * f[1];
    depth(q) > depth(place.holes[0]) + 0.02
}

/// A gesture on the held cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Click,
    Push,
}

/// handGesture: a press from `from` to `to` (pixels, `ms` long, on an `h`-pixel view) - a click, a push up, or none.
pub fn hand_gesture(from: Option<[f64; 2]>, to: Option<[f64; 2]>, ms: f64, h: f64) -> Option<Gesture> {
    let (from, to) = (from?, to?);
    if !(h > 0.0) {
        return None;
    }
    let (dx, dy) = ((to[0] - from[0]) / h, (to[1] - from[1]) / h);
    if hypot(&[dx, dy]) <= CLICK_SLOP && ms <= CLICK_MS {
        return Some(Gesture::Click);
    }
    if -dy >= PUSH_FOLD && -dy > dx.abs() {
        return Some(Gesture::Push);
    }
    None
}

/// squeezeOf: how far a pull down squeezes the held cards open, 0..1, or None for no squeeze.
pub fn squeeze_of(from: Option<[f64; 2]>, to: Option<[f64; 2]>, h: f64) -> Option<f64> {
    let (from, to) = (from?, to?);
    if !(h > 0.0) {
        return None;
    }
    let pull = (to[1] - from[1]) / h;
    (pull > CLICK_SLOP).then(|| ((pull - CLICK_SLOP) / SQUEEZE_PULL).min(1.0))
}

/// squeezeMatrix: a held card's matrix with the front card slid up and turned by squeeze `s`.
pub fn squeeze_matrix(m: &Mat4, s: f64) -> Mat4 {
    let k = s.clamp(0.0, 1.0);
    multiply(m, &trs([0.0, 0.0, -SQUEEZE_RISE * k], 0.0, SQUEEZE_TURN_DEG * k, 0.0))
}
