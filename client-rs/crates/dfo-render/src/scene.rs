//! The seam: plain scene data the renderer takes, with no ARENA2 types in it. dfo-assets' ARCH3D and BLOCKS output
//! becomes this (positions in metres, already through `GLOBAL_SCALE`); the network's world state will too.

use crate::camera::Mat4;
use crate::textures::TexKey;

/// One textured range of a mesh's index buffer (a submesh, as the JS draws one per texture).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshDraw {
    pub first_index: u32,
    pub index_count: u32,
    pub texture: TexKey,
}

/// A static mesh: flat per-vertex arrays, as the JS's buffers are (positions xyz, normals xyz, UVs uv).
#[derive(Clone, Debug, PartialEq)]
pub struct MeshData {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub draws: Vec<MeshDraw>,
    /// Its placement (VS's uModel), column-major.
    pub model: Mat4,
}

/// A batch of flats that share a texture and a size, as the JS's createBillboardBatch makes them. Each base is where
/// a flat stands, in world metres; its quad rises `size[1]` above it and is `size[0]` wide.
#[derive(Clone, Debug, PartialEq)]
pub struct BillboardBatch {
    pub texture: TexKey,
    pub size: [f32; 2],
    pub bases: Vec<[f32; 3]>,
}

/// What one load hands the renderer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneData {
    pub meshes: Vec<MeshData>,
    pub billboards: Vec<BillboardBatch>,
}

pub const IDENTITY: Mat4 = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

impl MeshData {
    /// The vertex count, or why the arrays disagree.
    pub fn check(&self) -> Result<usize, String> {
        let n = self.positions.len() / 3;
        if !self.positions.len().is_multiple_of(3)
            || self.normals.len() != n * 3
            || self.uvs.len() != n * 2
        {
            return Err(format!(
                "mesh arrays disagree: {} positions, {} normals, {} uvs",
                self.positions.len(),
                self.normals.len(),
                self.uvs.len()
            ));
        }
        if let Some(i) = self.indices.iter().find(|&&i| i as usize >= n) {
            return Err(format!("index {i} past {n} vertices"));
        }
        for d in &self.draws {
            if d.first_index as usize + d.index_count as usize > self.indices.len() {
                return Err(format!("draw {d:?} past {} indices", self.indices.len()));
            }
        }
        Ok(n)
    }
}
