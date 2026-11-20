//! A place aboard a boat (the display half of src/scenes/comeSailAway/comeSailAwayAboard.js): a passenger's feet said
//! in her root's own frame and stood where her deck's bob carries them, so a player on another's ship is drawn on the
//! deck that rolls under them. Who is aboard, the words and the carry of my own body are the motor's and the wire's.

use super::V3;
use dfo_scene::poi::edit::{quat_multiply, quat_rotate, Quat};

/// A root's pose: its position and rotation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub position: V3,
    pub rotation: Quat,
}

/// src/world/mat4.js quatToMat4 with src/world/quat.js mat4FromQuatPosScale's unit scale: a root's pose as its (single-float) matrix.
pub fn pose_matrix(p: &Pose) -> [f32; 16] {
    let [x, y, z, w] = p.rotation;
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz, wx, wy, wz) = (x * y, x * z, y * z, w * x, w * y, w * z);
    let m = [
        1.0 - 2.0 * (yy + zz),
        2.0 * (xy + wz),
        2.0 * (xz - wy),
        0.0,
        2.0 * (xy - wz),
        1.0 - 2.0 * (xx + zz),
        2.0 * (yz + wx),
        0.0,
        2.0 * (xz + wy),
        2.0 * (yz - wx),
        1.0 - 2.0 * (xx + yy),
        0.0,
        p.position[0],
        p.position[1],
        p.position[2],
        1.0,
    ];
    m.map(|v| v as f32)
}

/// src/world/prefabColliders.js invertAffine, in doubles over the matrix's floats; None for a singular one.
pub fn invert_affine(m: &[f32; 16]) -> Option<[f64; 16]> {
    let g = |i: usize| f64::from(m[i]);
    let (a00, a10, a20, a01, a11, a21, a02, a12, a22) = (g(0), g(1), g(2), g(4), g(5), g(6), g(8), g(9), g(10));
    let c00 = a11 * a22 - a12 * a21;
    let c01 = a12 * a20 - a10 * a22;
    let c02 = a10 * a21 - a11 * a20;
    let det = a00 * c00 + a01 * c01 + a02 * c02;
    if det == 0.0 || det.is_nan() {
        return None;
    }
    let k = 1.0 / det;
    let (i00, i01, i02) = (c00 * k, (a02 * a21 - a01 * a22) * k, (a01 * a12 - a02 * a11) * k);
    let (i10, i11, i12) = (c01 * k, (a00 * a22 - a02 * a20) * k, (a02 * a10 - a00 * a12) * k);
    let (i20, i21, i22) = (c02 * k, (a01 * a20 - a00 * a21) * k, (a00 * a11 - a01 * a10) * k);
    let (tx, ty, tz) = (g(12), g(13), g(14));
    Some([
        i00,
        i10,
        i20,
        0.0,
        i01,
        i11,
        i21,
        0.0,
        i02,
        i12,
        i22,
        0.0,
        -(i00 * tx + i01 * ty + i02 * tz),
        -(i10 * tx + i11 * ty + i12 * tz),
        -(i20 * tx + i21 * ty + i22 * tz),
        1.0,
    ])
}

/// A point in a root's own frame.
pub fn local_of(pose: &Pose, p: V3) -> Option<V3> {
    let i = invert_affine(&pose_matrix(pose))?;
    Some([
        i[0] * p[0] + i[4] * p[1] + i[8] * p[2] + i[12],
        i[1] * p[0] + i[5] * p[1] + i[9] * p[2] + i[13],
        i[2] * p[0] + i[6] * p[1] + i[10] * p[2] + i[14],
    ])
}

/// A point of a root's own frame in the world.
pub fn world_of(pose: &Pose, l: V3) -> V3 {
    let m = pose_matrix(pose).map(f64::from);
    [
        m[0] * l[0] + m[4] * l[1] + m[8] * l[2] + m[12],
        m[1] * l[0] + m[5] * l[1] + m[9] * l[2] + m[13],
        m[2] * l[0] + m[6] * l[1] + m[10] * l[2] + m[14],
    ]
}

/// A node's local place and turn under its parent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Link {
    pub position: V3,
    pub rotation: Quat,
}

/// The frame a place aboard is stood in: her root's, carried by her deck's bob. `links` the nodes between her root
/// and her MeshObject, root side first; `mesh` her MeshObject's own link (its rotation the bob). A boat at rest (no
/// bob) answers her root's own pose.
pub fn deck_pose(root: Pose, links: &[Link], mesh: Option<Link>) -> Pose {
    let Some(mo) = mesh else { return root };
    let bob = mo.rotation;
    if bob[0] == 0.0 && bob[1] == 0.0 && bob[2] == 0.0 {
        return root;
    }
    let mut t = [0.0; 3];
    let mut q: Quat = [0.0, 0.0, 0.0, 1.0];
    for l in links {
        let o = quat_rotate(q, l.position);
        t = [t[0] + o[0], t[1] + o[1], t[2] + o[2]];
        q = quat_multiply(q, l.rotation);
    }
    let lm = quat_rotate(q, mo.position);
    let m = [t[0] + lm[0], t[1] + lm[1], t[2] + lm[2]];
    let big_q = quat_multiply(quat_multiply(q, bob), [-q[0], -q[1], -q[2], q[3]]);
    let qm = quat_rotate(big_q, m);
    let o = quat_rotate(root.rotation, [m[0] - qm[0], m[1] - qm[1], m[2] - qm[2]]);
    Pose {
        position: [root.position[0] + o[0], root.position[1] + o[1], root.position[2] + o[2]],
        rotation: quat_multiply(root.rotation, big_q),
    }
}
