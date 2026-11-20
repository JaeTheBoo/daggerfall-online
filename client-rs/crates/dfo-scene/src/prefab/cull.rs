//! The world meshes' cull (`src/render/bounds.js` boundsOf, spherePlanes, sphereInPlanes, transformSphere and
//! `src/render/frustum.js` frustumPlanes): a mesh's bounding sphere, carried through its matrix and asked of the
//! frame's six planes. Bit for bit with the JS (f64 arithmetic, `Float32Array` storage as f32).

use crate::mat::Mat4;
use crate::poi::js::hypot;

/// `boundsOf` over a whole position array: the box's centre and the farthest vertex from it. Empty: a zero sphere.
pub fn bounds_of(positions: &[f32]) -> [f32; 4] {
    let n = positions.len() / 3;
    if n == 0 {
        return [0.0; 4];
    }
    let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
    for v in positions.chunks_exact(3) {
        for d in 0..3 {
            lo[d] = lo[d].min(v[d]);
            hi[d] = hi[d].max(v[d]);
        }
    }
    let c = [0, 1, 2].map(|d| ((lo[d] as f64 + hi[d] as f64) / 2.0) as f32);
    let mut r2 = 0f64;
    for v in positions.chunks_exact(3) {
        let (dx, dy, dz) = (v[0] as f64 - c[0] as f64, v[1] as f64 - c[1] as f64, v[2] as f64 - c[2] as f64);
        r2 = r2.max(dx * dx + dy * dy + dz * dz);
    }
    [c[0], c[1], c[2], r2.sqrt() as f32]
}

/// `frustumPlanes` then each plane normalised (`spherePlanes`) of a projection-times-view matrix.
pub fn sphere_planes(m: &Mat4) -> [f32; 24] {
    let mut out = [0f32; 24];
    let f = |i: usize| m[i] as f64;
    for i in 0..3 {
        let o = i * 8;
        out[o] = (f(3) + f(i)) as f32;
        out[o + 1] = (f(7) + f(4 + i)) as f32;
        out[o + 2] = (f(11) + f(8 + i)) as f32;
        out[o + 3] = (f(15) + f(12 + i)) as f32;
        out[o + 4] = (f(3) - f(i)) as f32;
        out[o + 5] = (f(7) - f(4 + i)) as f32;
        out[o + 6] = (f(11) - f(8 + i)) as f32;
        out[o + 7] = (f(15) - f(12 + i)) as f32;
    }
    for k in 0..6 {
        let p = &mut out[k * 4..k * 4 + 4];
        let l = hypot(&[p[0] as f64, p[1] as f64, p[2] as f64]);
        let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
        for v in p.iter_mut() {
            *v = (*v as f64 / l) as f32;
        }
    }
    out
}

/// `sphereInPlanes`: is the sphere at least touching the volume?
pub fn sphere_in_planes(planes: &[f32; 24], x: f64, y: f64, z: f64, r: f64) -> bool {
    (0..6).all(|k| {
        let p = |i: usize| planes[k * 4 + i] as f64;
        p(0) * x + p(1) * y + p(2) * z + p(3) >= -r
    })
}

/// `transformSphere`: a sphere through an affine matrix, its radius by the largest axis scale.
pub fn transform_sphere(m: &Mat4, s: &[f32; 4]) -> [f32; 4] {
    let f = |i: usize| m[i] as f64;
    let sc = hypot(&[f(0), f(1), f(2)]).max(hypot(&[f(4), f(5), f(6)])).max(hypot(&[f(8), f(9), f(10)]));
    let (x, y, z) = (s[0] as f64, s[1] as f64, s[2] as f64);
    [
        (f(0) * x + f(4) * y + f(8) * z + f(12)) as f32,
        (f(1) * x + f(5) * y + f(9) * z + f(13)) as f32,
        (f(2) * x + f(6) * y + f(10) * z + f(14)) as f32,
        (s[3] as f64 * sc) as f32,
    ]
}
