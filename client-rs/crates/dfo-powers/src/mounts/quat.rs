//! The quaternion arithmetic the wagon's pose runs on (src/world/quat.js), bit for bit with the JS: `[x, y, z, w]`,
//! Unity's frame (+Z forward, +Y up).

use dfo_motor::jsmath::hypot;

use super::law::V3;

/// A rotation `[x, y, z, w]`.
pub type Quat = [f64; 4];

/// src/world/quat.js UNITY_QUAT_IDENTITY.
pub const IDENTITY: Quat = [0.0, 0.0, 0.0, 1.0];

fn norm3(v: V3) -> V3 {
    let l = hypot(&v);
    if l > 0.0 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0; 3]
    }
}

/// src/world/quat.js cross.
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// quatRotate: `v` turned by `q`.
pub fn quat_rotate(q: Quat, v: V3) -> V3 {
    let u = [q[0], q[1], q[2]];
    let uv = cross(u, v);
    let uuv = cross(u, uv);
    [v[0] + 2.0 * (q[3] * uv[0] + uuv[0]), v[1] + 2.0 * (q[3] * uv[1] + uuv[1]), v[2] + 2.0 * (q[3] * uv[2] + uuv[2])]
}

/// quatForward: the rotation's +Z.
pub fn quat_forward(q: Quat) -> V3 {
    quat_rotate(q, [0.0, 0.0, 1.0])
}

/// quatFromBasis: the rotation whose columns are `right`, `up`, `forward`.
pub fn quat_from_basis(right: V3, up: V3, forward: V3) -> Quat {
    let (m00, m01, m02) = (right[0], up[0], forward[0]);
    let (m10, m11, m12) = (right[1], up[1], forward[1]);
    let (m20, m21, m22) = (right[2], up[2], forward[2]);
    let trace = m00 + m11 + m22;
    let (x, y, z, w);
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        w = 0.25 * s;
        x = (m21 - m12) / s;
        y = (m02 - m20) / s;
        z = (m10 - m01) / s;
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        w = (m21 - m12) / s;
        x = 0.25 * s;
        y = (m01 + m10) / s;
        z = (m02 + m20) / s;
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        w = (m02 - m20) / s;
        x = (m01 + m10) / s;
        y = 0.25 * s;
        z = (m12 + m21) / s;
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        w = (m10 - m01) / s;
        x = (m02 + m20) / s;
        y = (m12 + m21) / s;
        z = 0.25 * s;
    }
    let len = (x * x + y * y + z * z + w * w).sqrt();
    if !(len > 0.0) {
        return IDENTITY;
    }
    [x / len, y / len, z / len, w / len]
}

/// quatLookRotation: Quaternion.LookRotation(forward, up); a forward with no length is the identity.
pub fn quat_look_rotation(forward: V3, up: V3) -> Quat {
    let f = norm3(forward);
    if !(hypot(&f) > 0.0) {
        return IDENTITY;
    }
    let mut r = cross(up, f);
    if !(hypot(&r) > 1e-12) {
        r = cross([0.0, 0.0, 1.0], f);
    }
    let r = norm3(r);
    let u = cross(f, r);
    quat_from_basis(r, u, f)
}
