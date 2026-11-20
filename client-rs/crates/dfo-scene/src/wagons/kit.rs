//! `src/world/shipKit.js`'s geometry: a yaw as a quaternion, a baked part's points and their box, and a rigid
//! matrix's inverse. Its prefab half (nodeOf, clone, findNode, the clips' curves, partOf, inArchive and prefabBench)
//! builds Come Sail Away's node trees and Unity components, which client-rs has no layer for yet.

use crate::makers::js::{cos, sin, PI};
use crate::ships::bench::V3;

/// A turn about y (Unity's: +z toward +x), as a quaternion [x, y, z, w].
pub fn yaw(deg: f64) -> [f64; 4] {
    let a = (deg * PI) / 360.0;
    [0.0, sin(a), 0.0, cos(a)]
}

/// The positions of a baked part as points.
pub fn points_of(positions: &[f64]) -> Vec<V3> {
    positions.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect()
}

/// A box `(min, max)` over points.
pub fn box_of_points(pts: &[V3]) -> (V3, V3) {
    let (mut min, mut max) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in pts {
        for k in 0..3 {
            if p[k] < min[k] {
                min[k] = p[k];
            }
            if p[k] > max[k] {
                max[k] = p[k];
            }
        }
    }
    (min, max)
}

/// The inverse of a rotation-translation column-major 4x4: R^T, -R^T t (kept f32, as the JS's Float32Array).
pub fn invert_rigid(m: &[f32; 16]) -> [f32; 16] {
    let mut o = [0f32; 16];
    for (i, j) in [(0, 0), (1, 4), (2, 8), (4, 1), (5, 5), (6, 9), (8, 2), (9, 6), (10, 10)] {
        o[i] = m[j];
    }
    let r = o;
    let t = |a: usize, b: usize, c: usize| {
        -(r[a] as f64 * m[12] as f64 + r[b] as f64 * m[13] as f64 + r[c] as f64 * m[14] as f64) as f32
    };
    o[12] = t(0, 4, 8);
    o[13] = t(1, 5, 9);
    o[14] = t(2, 6, 10);
    o[15] = 1.0;
    o
}
