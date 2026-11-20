//! Rigid-part placement at a bone, ported from src/formats/morrowind/mwFirstPerson.js (placeAtBone,
//! placeNormalsAtBone, hangAffine). Shared by the first-person rig, the cloak fit and the GPU skin palette.
use crate::affine::Affine;
use crate::jsmath::hypot3;

/// Rule 13 and 14: mirror x for a left-side part, add the BoneOffset, then place by the bone's affine (one
/// PositionAttitudeTransform: T * R * S, so the offset is added after the mirror).
pub fn place_at_bone(positions: &[f32], at: &Affine, mirror: bool, offset: Option<[f32; 3]>) -> Vec<f32> {
    let [ox, oy, oz] = offset.unwrap_or([0.0; 3]).map(|v| v as f64);
    let a = at.a.map(|v| v as f64);
    let mut out = vec![0.0f32; positions.len()];
    for v in (0..positions.len() / 3).map(|i| i * 3) {
        let x = (if mirror { -positions[v] } else { positions[v] }) as f64 + ox;
        let y = positions[v + 1] as f64 + oy;
        let z = positions[v + 2] as f64 + oz;
        out[v] = (a[0] * x + a[1] * y + a[2] * z + at.t[0]) as f32;
        out[v + 1] = (a[3] * x + a[4] * y + a[5] * z + at.t[1]) as f32;
        out[v + 2] = (a[6] * x + a[7] * y + a[8] * z + at.t[2]) as f32;
    }
    out
}

/// A rigid part's normals placed as its vertices are: mirrored, turned by the bone, renormalised.
pub fn place_normals_at_bone(normals: &[f32], at: &Affine, mirror: bool) -> Vec<f32> {
    let a = at.a.map(|v| v as f64);
    let mut out = vec![0.0f32; normals.len()];
    for v in (0..normals.len() / 3).map(|i| i * 3) {
        let x = (if mirror { -normals[v] } else { normals[v] }) as f64;
        let (y, z) = (normals[v + 1] as f64, normals[v + 2] as f64);
        let nx = a[0] * x + a[1] * y + a[2] * z;
        let ny = a[3] * x + a[4] * y + a[5] * z;
        let nz = a[6] * x + a[7] * y + a[8] * z;
        let h = hypot3(nx, ny, nz);
        let len = if h == 0.0 || h.is_nan() { 1.0 } else { h };
        out[v] = (nx / len) as f32;
        out[v + 1] = (ny / len) as f32;
        out[v + 2] = (nz / len) as f32;
    }
    out
}

/// A part that hangs plumb from a hook on a bone (a belt lantern) instead of riding the bone's rotation.
#[derive(Clone, Debug, PartialEq)]
pub struct Hang {
    /// The hook, in the bone's own frame.
    pub hook_local: [f64; 3],
    /// The part's point that hangs from the hook, in its placed coordinates.
    pub anchor: [f64; 3],
    /// The rig-space attitude the owner writes each frame.
    pub rot: [f32; 9],
    /// Uniform scale about the anchor; 0 or less means 1.
    pub size: f64,
}

/// The affine a hanging part is placed by: v -> rot * size * (v - anchor) + hook.
pub fn hang_affine(at: &Affine, hang: &Hang) -> Affine {
    let s = if hang.size > 0.0 { hang.size } else { 1.0 };
    let big_a = hang.rot.map(|r| (r as f64 * s) as f32);
    let am = big_a.map(|v| v as f64);
    let a = at.a.map(|v| v as f64);
    let (k, n) = (hang.hook_local, hang.anchor);
    let hx = a[0] * k[0] + a[1] * k[1] + a[2] * k[2] + at.t[0];
    let hy = a[3] * k[0] + a[4] * k[1] + a[5] * k[2] + at.t[1];
    let hz = a[6] * k[0] + a[7] * k[1] + a[8] * k[2] + at.t[2];
    Affine {
        a: big_a,
        t: [
            hx - (am[0] * n[0] + am[1] * n[1] + am[2] * n[2]),
            hy - (am[3] * n[0] + am[4] * n[1] + am[5] * n[2]),
            hz - (am[6] * n[0] + am[7] * n[1] + am[8] * n[2]),
        ],
    }
}
