//! Row-major 3x3 and affine helpers shared by the flattener, the skin and the particles (src/formats/morrowind/mwAffine.js and the matrix
//! helpers of src/formats/morrowind/mwNifMesh.js). The JS keeps rotations in Float32Array and translations as doubles: products are taken
//! in f64 and rotations rounded to f32 where the JS stores them, so results match bit for bit.
use crate::nif::Xform;

pub type Mat3 = [f32; 9];
pub const IDENTITY3: Mat3 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// Row-major 3x3 multiply: a*b, rounded to f32 like a Float32Array.
pub fn mat33_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut o = [0.0f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = (a[r * 3] as f64 * b[c] as f64
                + a[r * 3 + 1] as f64 * b[3 + c] as f64
                + a[r * 3 + 2] as f64 * b[6 + c] as f64) as f32;
        }
    }
    o
}

/// Row-major 3x3 applied to (x, y, z).
pub fn mat33_apply(m: &Mat3, x: f64, y: f64, z: f64) -> [f64; 3] {
    let m = m.map(|v| v as f64);
    [m[0] * x + m[1] * y + m[2] * z, m[3] * x + m[4] * y + m[5] * z, m[6] * x + m[7] * y + m[8] * z]
}

/// A world transform as the flattener composes it: f32 rotation, f64 translation and scale.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct World {
    pub rotation: Mat3,
    pub translation: [f64; 3],
    pub scale: f64,
}

pub const WORLD_IDENTITY: World = World { rotation: IDENTITY3, translation: [0.0; 3], scale: 1.0 };

/// Compose a parent world transform with a node's local one: Rw = Rp*Rl, Sw = Sp*Sl, Tw = Rp*(Sp*Tl) + Tp.
pub fn compose(p: &World, local: &Xform) -> World {
    let t = mat33_apply(
        &p.rotation,
        local.translation[0] as f64 * p.scale,
        local.translation[1] as f64 * p.scale,
        local.translation[2] as f64 * p.scale,
    );
    World {
        rotation: mat33_mul(&p.rotation, &local.rotation),
        translation: [p.translation[0] + t[0], p.translation[1] + t[1], p.translation[2] + t[2]],
        scale: p.scale * local.scale as f64,
    }
}

/// {a: rotation*scale (f32), t: translation (f64)}.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct Affine {
    pub a: Mat3,
    pub t: [f64; 3],
}

pub const AFFINE_IDENTITY: Affine = Affine { a: IDENTITY3, t: [0.0; 3] };

/// A NIF transform as an affine. `rotation`, `translation` and `scale` may be f32 file values or f64 pose values.
pub fn affine_of(rotation: &Mat3, translation: [f64; 3], scale: f64) -> Affine {
    Affine { a: rotation.map(|v| (v as f64 * scale) as f32), t: translation }
}

pub fn affine_of_xform(x: &Xform) -> Affine {
    affine_of(&x.rotation, x.translation.map(|v| v as f64), x.scale as f64)
}

/// p ∘ q: apply q first, then p.
pub fn affine_mul(p: &Affine, q: &Affine) -> Affine {
    let t = mat33_apply(&p.a, q.t[0], q.t[1], q.t[2]);
    Affine { a: mat33_mul(&p.a, &q.a), t: [p.t[0] + t[0], p.t[1] + t[1], p.t[2] + t[2]] }
}

pub fn affine_apply(m: &Affine, x: f64, y: f64, z: f64) -> [f64; 3] {
    let p = mat33_apply(&m.a, x, y, z);
    [p[0] + m.t[0], p[1] + m.t[1], p[2] + m.t[2]]
}
