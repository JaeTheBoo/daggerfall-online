//! The Elite Gates' baked hero fragments: `src/world/eliteGates/egHeroFragModel.js` egHeroFragInto, egHeroFragModel
//! and egHeroFragCollider. Each fragment's mesh half is a JSON bake in the repo (`src/assets/egfrags/*.mesh.json`,
//! made from the repo's own FBX sources, not game data): its drawn buffers, its sub-meshes by dress record and its
//! collider proxy. The registry's check against the law half (src/net/eliteGates/egHeroFrags.js) is the rules thread's.
//!
//! The bakes it reads: src/assets/egfrags/egRefFrag.mesh.json, src/assets/egfrags/egheroCaverns.mesh.json,
//! src/assets/egfrags/egheroClanPit.mesh.json, src/assets/egfrags/egheroColonnade.mesh.json,
//! src/assets/egfrags/egheroDeepCaverns.mesh.json, src/assets/egfrags/egheroEclipse.mesh.json,
//! src/assets/egfrags/egheroForgeGut.mesh.json, src/assets/egfrags/egheroGloam.mesh.json,
//! src/assets/egfrags/egheroMistStair.mesh.json, src/assets/egfrags/egheroOssuary.mesh.json,
//! src/assets/egfrags/egheroStacks.mesh.json.

use std::path::Path;

use serde::Deserialize;

use super::band_archive;
use super::kit::{BakedMesh, MeshKit};
use crate::mesh::ModelMesh;

/// A sub-mesh of a fragment: its dress record and its run of triangles.
#[derive(Clone, Debug, Deserialize)]
pub struct FragSub {
    pub record: u32,
    #[serde(rename = "startIndex")]
    pub start_index: usize,
    #[serde(rename = "primitiveCount")]
    pub primitive_count: usize,
}

/// A fragment's mesh half.
#[derive(Clone, Debug, Deserialize)]
pub struct HeroFragMesh {
    pub id: String,
    pub band: i32,
    pub positions: Vec<f64>,
    pub normals: Vec<f64>,
    pub uvs: Vec<f64>,
    pub indices: Vec<u32>,
    #[serde(rename = "subMeshes")]
    pub sub_meshes: Vec<FragSub>,
    pub collider: Vec<f64>,
}

impl HeroFragMesh {
    /// Reads `<dir>/<name>.mesh.json` (dir: the repo's src/assets/egfrags).
    pub fn load(dir: &Path, name: &str) -> std::io::Result<Self> {
        let text = std::fs::read_to_string(dir.join(format!("{name}.mesh.json")))?;
        serde_json::from_str(&text).map_err(std::io::Error::other)
    }
}

/// egHeroFragInto: the fragment's drawn mesh into `kit`, its origin at `at`, a bucket a dress record.
pub fn hero_frag_into(kit: &mut MeshKit, mesh: &HeroFragMesh, at: [f64; 3]) {
    let src = BakedMesh { positions: &mesh.positions, normals: &mesh.normals, uvs: &mesh.uvs, indices: &mesh.indices };
    for s in &mesh.sub_meshes {
        kit.mesh(s.record, &src, s.start_index, s.primitive_count, at);
    }
}

/// egHeroFragModel: the fragment alone, packed under its band's archive.
pub fn hero_frag_model(mesh: &HeroFragMesh) -> ModelMesh {
    let mut kit = MeshKit::new();
    hero_frag_into(&mut kit, mesh, [0.0; 3]);
    kit.pack(band_archive(mesh.band))
}

/// egHeroFragCollider: the fragment's collider proxy as a triangle soup, its origin at `at`.
pub fn hero_frag_collider(mesh: &HeroFragMesh, at: [f64; 3]) -> Vec<f32> {
    mesh.collider.iter().enumerate().map(|(i, &c)| (c + at[i % 3]) as f32).collect()
}
