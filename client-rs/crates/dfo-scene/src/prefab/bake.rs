//! A skinned mesh, baked (`src/world/skinnedBake.js`): Unity's SkinnedMeshRenderer.BakeMesh and Mesh.RecalculateNormals,
//! the two calls Come Sail Away's FixDeformations makes every tenth of a second on each sail. Every sail vertex rides one
//! bone (no weights: a weight of one); the bake is that position in the renderer's frame with its world place and turn
//! undone and its scale kept (Unity 2019.4's BakeMesh). Bit for bit with the JS.

use crate::mat::{multiply, Mat4};
use crate::poi::js::hypot;
use crate::prefab::node::{mat4_from_quat_pos, Quat, V3};

/// FixDeformations.interval - 0.1f.
pub const FIX_DEFORMATIONS_INTERVAL: f32 = 0.1;

/// FixDeformations.LateUpdate's timer (`fixDeformationsTick`): true when this frame bakes (the timer back at zero),
/// false when it only counts. Unity's floats throughout.
pub fn fix_deformations_tick(timer: &mut f32, interval: Option<f64>, dt: f64) -> bool {
    let interval = interval.map(|v| v as f32).unwrap_or(FIX_DEFORMATIONS_INTERVAL);
    if *timer > interval {
        *timer = 0.0;
        return true;
    }
    *timer += dt as f32;
    false
}

/// The inverse of a rotation-and-translation matrix (`invertRigid`): R^T and -R^T t, stored as f32.
fn invert_rigid(m: &Mat4) -> Mat4 {
    let mut o = [0f32; 16];
    o[0] = m[0];
    o[1] = m[4];
    o[2] = m[8];
    o[4] = m[1];
    o[5] = m[5];
    o[6] = m[9];
    o[8] = m[2];
    o[9] = m[6];
    o[10] = m[10];
    let f = |v: f32| v as f64;
    o[12] = -(f(o[0]) * f(m[12]) + f(o[4]) * f(m[13]) + f(o[8]) * f(m[14])) as f32;
    o[13] = -(f(o[1]) * f(m[12]) + f(o[5]) * f(m[13]) + f(o[9]) * f(m[14])) as f32;
    o[14] = -(f(o[2]) * f(m[12]) + f(o[6]) * f(m[13]) + f(o[10]) * f(m[14])) as f32;
    o[15] = 1.0;
    o
}

/// SkinnedMeshRenderer.BakeMesh (`bakeSkinnedMesh`): each vertex through its bone and bind pose into the world, then
/// into the renderer's frame (`renderer_rotation`, `renderer_position`, its scale kept). A bone the rig has not got
/// (`None`, or an index past the list) collapses its vertices to the origin.
pub fn bake_skinned_mesh(
    positions: &[f32],
    blend_indices: Option<&[u16]>,
    bone_world: &[Option<Mat4>],
    bind_poses: &[Mat4],
    renderer_rotation: Quat,
    renderer_position: V3,
    out: &mut [f32],
) {
    let to_local = invert_rigid(&mat4_from_quat_pos(renderer_rotation, renderer_position));
    let skin: Vec<Option<Mat4>> = bone_world
        .iter()
        .enumerate()
        .map(|(i, b)| Some(multiply(&to_local, &multiply(b.as_ref()?, bind_poses.get(i)?))))
        .collect();
    let vertex_count = out.len() / 3;
    for v in 0..vertex_count {
        let bone = blend_indices.map_or(0, |b| b[v] as usize);
        let Some(Some(m)) = skin.get(bone) else {
            out[v * 3..v * 3 + 3].fill(0.0);
            continue;
        };
        let m = m.map(|e| e as f64);
        let (x, y, z) = (positions[v * 3] as f64, positions[v * 3 + 1] as f64, positions[v * 3 + 2] as f64);
        out[v * 3] = (m[0] * x + m[4] * y + m[8] * z + m[12]) as f32;
        out[v * 3 + 1] = (m[1] * x + m[5] * y + m[9] * z + m[13]) as f32;
        out[v * 3 + 2] = (m[2] * x + m[6] * y + m[10] * z + m[14]) as f32;
    }
}

/// Mesh.RecalculateNormals over every sub-mesh's triangles (`recalculateNormals`): each triangle's cross(b - a, c - a)
/// summed at its three indices unnormalised, each sum normalised; a vertex with no area keeps a zero normal.
pub fn recalculate_normals(positions: &[f32], indices: &[u32], sub_meshes: &[(u32, u32)], out: &mut [f32]) {
    let mut acc = vec![0f64; positions.len()];
    let p = |i: usize| positions[i] as f64;
    for &(start, count) in sub_meshes {
        for t in 0..count as usize {
            let at = start as usize + t * 3;
            let (i0, i1, i2) = (indices[at] as usize, indices[at + 1] as usize, indices[at + 2] as usize);
            let (ax, ay, az) = (p(i0 * 3), p(i0 * 3 + 1), p(i0 * 3 + 2));
            let (ux, uy, uz) = (p(i1 * 3) - ax, p(i1 * 3 + 1) - ay, p(i1 * 3 + 2) - az);
            let (vx, vy, vz) = (p(i2 * 3) - ax, p(i2 * 3 + 1) - ay, p(i2 * 3 + 2) - az);
            let (nx, ny, nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
            for i in [i0, i1, i2] {
                acc[i * 3] += nx;
                acc[i * 3 + 1] += ny;
                acc[i * 3 + 2] += nz;
            }
        }
    }
    for v in (0..positions.len()).step_by(3) {
        let l = hypot(&acc[v..v + 3]);
        for d in 0..3 {
            out[v + d] = if l > 0.0 { (acc[v + d] / l) as f32 } else { 0.0 };
        }
    }
}
