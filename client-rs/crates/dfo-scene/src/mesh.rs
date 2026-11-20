//! An ARCH3D mesh as the scene uploads it: `src/world/meshReader.js` `dfMeshToModel` (DFU's MeshReader LoadVertices /
//! LoadIndices). Positions go through `GLOBAL_SCALE` with y negated, normals are normalised with y negated, UVs are
//! divided by the texture's size with v negated, and each plane is a triangle fan. The door list it also builds is
//! left out: it feeds the door and collider logic, not the picture.

use dfo_assets::arch3d::Mesh;

use crate::GLOBAL_SCALE;

/// One submesh's index range and texture (before any climate or dungeon remap).
#[derive(Clone, Debug, PartialEq)]
pub struct SubMeshDraw {
    pub archive: u32,
    pub record: u32,
    pub start_index: u32,
    pub index_count: u32,
}

/// The arrays the JS builds (`Float32Array` positions/normals/UVs, `Uint32Array` indices).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelMesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub draws: Vec<SubMeshDraw>,
}

/// V8's `Math.hypot`: scale by the largest term, a compensated sum of squares, then the root. Matched so a normal
/// rounds to the same f32 as in the JS.
pub(crate) fn js_hypot(v: &[f64]) -> f64 {
    let max = v.iter().fold(0f64, |m, x| m.max(x.abs()));
    if max == 0.0 {
        return 0.0;
    }
    let (mut sum, mut compensation) = (0f64, 0f64);
    for x in v {
        let n = x.abs() / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    sum.sqrt() * max
}

/// dfMeshToModel. `texture_size` answers a submesh texture's width and height (the JS's `getTextureSize`).
pub fn model_mesh(mesh: &Mesh, mut texture_size: impl FnMut(u32, u32) -> (f64, f64)) -> ModelMesh {
    let mut m = ModelMesh::default();
    for sm in &mesh.sub_meshes {
        let (w, h) = texture_size(sm.texture_archive, sm.texture_record);
        for plane in &sm.planes {
            for p in &plane.points {
                m.positions.extend_from_slice(&[
                    (p.x as f64 * GLOBAL_SCALE) as f32,
                    (-(p.y as f64) * GLOBAL_SCALE) as f32,
                    (p.z as f64 * GLOBAL_SCALE) as f32,
                ]);
                let n = [p.nx as f64, -(p.ny as f64), p.nz as f64];
                let l = match js_hypot(&n) {
                    0.0 => 1.0,
                    l => l,
                };
                m.normals.extend(n.map(|c| (c / l) as f32));
                m.uvs.extend_from_slice(&[(p.u as f64 / w) as f32, (-(p.v as f64 / h)) as f32]);
            }
        }
    }
    let mut vc = 0u32;
    for sm in &mesh.sub_meshes {
        let start = m.indices.len() as u32;
        for plane in &sm.planes {
            // Every plane is a triangle fan radiating from point 0.
            let shared = vc;
            vc += 1;
            for _ in 0..plane.points.len().saturating_sub(2) {
                m.indices.extend_from_slice(&[shared, vc + 1, vc]);
                vc += 1;
            }
            vc += 1;
        }
        m.draws.push(SubMeshDraw {
            archive: sm.texture_archive,
            record: sm.texture_record,
            start_index: start,
            index_count: m.indices.len() as u32 - start,
        });
    }
    m
}
