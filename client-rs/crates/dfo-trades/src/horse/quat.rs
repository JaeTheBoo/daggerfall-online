//! The quaternion as Unity spells it, [x, y, z, w] (src/world/quat.js): the operations the team's pose reads.

use dfo_motor::jsmath::{hypot, sin, sqrt};
use dfo_travel::js::JsMath;
use dfo_travel::v8math::acos;

use super::law::V3;

pub type Quat = [f64; 4];
pub const IDENTITY: Quat = [0.0, 0.0, 0.0, 1.0];

fn norm3(v: V3) -> V3 {
    let l = hypot(&[v[0], v[1], v[2]]);
    if l > 0.0 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0; 3]
    }
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// quatRotate: a vector turned by a unit quaternion.
pub fn rotate(q: Quat, v: V3) -> V3 {
    let u = [q[0], q[1], q[2]];
    let w = q[3];
    let uv = cross(u, v);
    let uuv = cross(u, uv);
    [v[0] + 2.0 * (w * uv[0] + uuv[0]), v[1] + 2.0 * (w * uv[1] + uuv[1]), v[2] + 2.0 * (w * uv[2] + uuv[2])]
}
/// quatForward: the rotation's +Z.
pub fn forward(q: Quat) -> V3 {
    rotate(q, [0.0, 0.0, 1.0])
}
/// quatFromBasis: a rotation from an orthonormal basis (columns right, up, forward), the trace test first.
pub fn from_basis(right: V3, up: V3, fwd: V3) -> Quat {
    let (m00, m01, m02) = (right[0], up[0], fwd[0]);
    let (m10, m11, m12) = (right[1], up[1], fwd[1]);
    let (m20, m21, m22) = (right[2], up[2], fwd[2]);
    let trace = m00 + m11 + m22;
    let (x, y, z, w);
    if trace > 0.0 {
        let s = sqrt(trace + 1.0) * 2.0;
        w = 0.25 * s;
        x = (m21 - m12) / s;
        y = (m02 - m20) / s;
        z = (m10 - m01) / s;
    } else if m00 > m11 && m00 > m22 {
        let s = sqrt(1.0 + m00 - m11 - m22) * 2.0;
        w = (m21 - m12) / s;
        x = 0.25 * s;
        y = (m01 + m10) / s;
        z = (m02 + m20) / s;
    } else if m11 > m22 {
        let s = sqrt(1.0 + m11 - m00 - m22) * 2.0;
        w = (m02 - m20) / s;
        x = (m01 + m10) / s;
        y = 0.25 * s;
        z = (m12 + m21) / s;
    } else {
        let s = sqrt(1.0 + m22 - m00 - m11) * 2.0;
        w = (m10 - m01) / s;
        x = (m02 + m20) / s;
        y = (m12 + m21) / s;
        z = 0.25 * s;
    }
    let len = sqrt(x * x + y * y + z * z + w * w);
    if !(len > 0.0) {
        return IDENTITY;
    }
    [x / len, y / len, z / len, w / len]
}
/// quatLookRotation: +Z along `forward`, +Y as near `up` as the forward allows.
pub fn look_rotation(fwd: V3, up: V3) -> Quat {
    let f = norm3(fwd);
    if !(hypot(&[f[0], f[1], f[2]]) > 0.0) {
        return IDENTITY;
    }
    let mut r = cross(up, f);
    if !(hypot(&[r[0], r[1], r[2]]) > 1e-12) {
        r = cross([0.0, 0.0, 1.0], f);
    }
    r = norm3(r);
    let u = cross(f, r);
    from_basis(r, u, f)
}
/// quatSlerp: t clamped, the shorter arc.
pub fn slerp(a: Quat, b: Quat, t: f64) -> Quat {
    let k = 0.0_f64.js_max(1.0_f64.js_min(t));
    let mut d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let mut bb = b;
    if d < 0.0 {
        d = -d;
        bb = [-b[0], -b[1], -b[2], -b[3]];
    }
    let (s0, s1) = if d > 0.9995 {
        (1.0 - k, k)
    } else {
        let th = acos(1.0_f64.js_min(d));
        let sn = sin(th);
        (sin((1.0 - k) * th) / sn, sin(k * th) / sn)
    };
    let out = [a[0] * s0 + bb[0] * s1, a[1] * s0 + bb[1] * s1, a[2] * s0 + bb[2] * s1, a[3] * s0 + bb[3] * s1];
    let l = hypot(&out);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [out[0] / l, out[1] / l, out[2] / l, out[3] / l]
}
