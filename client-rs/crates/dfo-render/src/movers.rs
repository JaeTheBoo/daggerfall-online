//! What the hosts move each frame without reloading the scene (src/render/renderer.js createMesh, updateMeshVertices, meshView and
//! setDissolve): meshes uploaded by key and drawn at a matrix the host hands each frame (Come Sail Away's boats and
//! their baked sails, the Spire's piece batches), and views of a mesh's own index ranges drawn apart from the rest at
//! a share of their fragments (the Spire's occluders dithered out, a ship sailing in or out). A view of a scene mesh
//! hides that mesh's whole draw for the frame, as src/scenes/eliteGates/egOcclude.js takes the circle's draw while pieces dither.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

use crate::camera::Mat4;
use crate::gpu::Gpu;
use crate::renderer::{buffer, uniform_group, GpuMesh};
use crate::scene::{MeshData, MeshDraw};
use crate::textures::TexKey;

/// The mesh a view draws: one of the scene's (its index in `SceneData::meshes`, counting only the non-empty ones) or
/// one put by key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ViewOf {
    Scene(usize),
    Keyed(u64),
}

/// One draw of a mesh this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshView {
    pub mesh: ViewOf,
    /// Where it stands; None: the mesh's own placement.
    pub model: Option<Mat4>,
    /// Its own runs of the mesh's indices; None: every draw the mesh was made with.
    pub ranges: Option<Vec<MeshDraw>>,
    /// The share of its fragments kept (1 whole, 0 gone), cut through the 4x4 ordered dither.
    pub keep: f32,
}

/// A mesh's vertices interleaved as the world program reads them (position, normal, uv), or None for an empty mesh.
pub(crate) fn interleave(mesh: &MeshData) -> Result<Option<Vec<f32>>, String> {
    let n = mesh.check()?;
    if n == 0 || mesh.indices.is_empty() {
        return Ok(None);
    }
    let mut verts = Vec::with_capacity(n * 8);
    for i in 0..n {
        verts.extend_from_slice(&mesh.positions[i * 3..i * 3 + 3]);
        verts.extend_from_slice(&mesh.normals[i * 3..i * 3 + 3]);
        verts.extend_from_slice(&mesh.uvs[i * 2..i * 2 + 2]);
    }
    Ok(Some(verts))
}

/// world.wgsl's Draw block: the model matrix, then the share cut.
fn draw_block(model: &Mat4, keep: f32) -> [f32; 20] {
    let mut b = [0f32; 20];
    b[..16].copy_from_slice(model);
    b[16] = 1.0 - keep.clamp(0.0, 1.0);
    b
}

impl GpuMesh {
    /// `extra` usage on the vertex buffer (COPY_DST for a mesh whose vertices move).
    pub(crate) fn new(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        mesh: &MeshData,
        verts: &[f32],
        extra: wgpu::BufferUsages,
    ) -> GpuMesh {
        let device = &gpu.device;
        let (_, model) = uniform_group(device, layout, bytemuck::cast_slice(&draw_block(&mesh.model, 1.0)));
        GpuMesh {
            vbuf: buffer(device, bytemuck::cast_slice(verts), wgpu::BufferUsages::VERTEX | extra),
            ibuf: buffer(device, bytemuck::cast_slice(&mesh.indices), wgpu::BufferUsages::INDEX),
            model,
            matrix: mesh.model,
            draws: mesh.draws.iter().map(|d| (d.first_index..d.first_index + d.index_count, d.texture)).collect(),
        }
    }
}

/// A view's mesh, its Draw block and its ranges with their pictures.
pub(crate) type ViewDraw<'a> = (&'a GpuMesh, &'a wgpu::BindGroup, Cow<'a, [(Range<u32>, TexKey)]>);

/// The keyed meshes, the frame's views and their Draw blocks (kept and rewritten, grown as the views grow).
#[derive(Default)]
pub(crate) struct Movers {
    /// Each put mesh with its uvs, kept to interleave moved vertices again.
    keyed: HashMap<u64, (GpuMesh, Vec<f32>)>,
    views: Vec<MeshView>,
    blocks: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    pub(crate) hidden: HashSet<usize>,
}

impl Movers {
    pub(crate) fn put(
        &mut self,
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        key: u64,
        mesh: &MeshData,
    ) -> Result<(), String> {
        match interleave(mesh)? {
            Some(v) => {
                let m = GpuMesh::new(gpu, layout, mesh, &v, wgpu::BufferUsages::COPY_DST);
                self.keyed.insert(key, (m, mesh.uvs.clone()));
            }
            None => {
                self.keyed.remove(&key);
            }
        }
        Ok(())
    }

    /// New positions and normals over a put mesh (the vertex count never changes); a wrong count is refused.
    pub(crate) fn move_vertices(
        &mut self,
        gpu: &Gpu,
        key: u64,
        positions: &[f32],
        normals: &[f32],
    ) -> Result<(), String> {
        let Some((m, uvs)) = self.keyed.get(&key) else { return Err(format!("no mesh {key}")) };
        let n = uvs.len() / 2;
        if positions.len() != n * 3 || normals.len() != n * 3 {
            return Err(format!("mesh {key}: {} positions over {n} vertices", positions.len() / 3));
        }
        let mut verts = Vec::with_capacity(n * 8);
        for i in 0..n {
            verts.extend_from_slice(&positions[i * 3..i * 3 + 3]);
            verts.extend_from_slice(&normals[i * 3..i * 3 + 3]);
            verts.extend_from_slice(&uvs[i * 2..i * 2 + 2]);
        }
        gpu.queue.write_buffer(&m.vbuf, 0, bytemuck::cast_slice(&verts));
        Ok(())
    }

    pub(crate) fn drop_mesh(&mut self, key: u64) {
        self.keyed.remove(&key);
    }

    pub(crate) fn has(&self, key: u64) -> bool {
        self.keyed.contains_key(&key)
    }

    pub(crate) fn clear_views(&mut self) {
        self.views.clear();
        self.hidden.clear();
    }

    /// This frame's views; `scene` the renderer's scene meshes (a view of a missing mesh is dropped).
    pub(crate) fn set_views(
        &mut self,
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        scene: &[GpuMesh],
        views: &[MeshView],
    ) {
        self.clear_views();
        for v in views {
            let matrix = match v.mesh {
                ViewOf::Scene(i) => match scene.get(i) {
                    Some(m) => {
                        self.hidden.insert(i);
                        m.matrix
                    }
                    None => continue,
                },
                ViewOf::Keyed(k) => match self.keyed.get(&k) {
                    Some((m, _)) => m.matrix,
                    None => continue,
                },
            };
            let block = draw_block(&v.model.unwrap_or(matrix), v.keep);
            let at = self.views.len();
            if at == self.blocks.len() {
                self.blocks.push(uniform_group(&gpu.device, layout, bytemuck::cast_slice(&block)));
            } else {
                gpu.queue.write_buffer(&self.blocks[at].0, 0, bytemuck::cast_slice(&block));
            }
            self.views.push(v.clone());
        }
    }

    /// Each view's draws: its vertex and index buffers, its Draw block, its ranges with their textures.
    pub(crate) fn draws<'a>(&'a self, scene: &'a [GpuMesh]) -> impl Iterator<Item = ViewDraw<'a>> + 'a {
        self.views.iter().zip(&self.blocks).filter_map(move |(v, (_, bg))| {
            let m = match v.mesh {
                ViewOf::Scene(i) => scene.get(i)?,
                ViewOf::Keyed(k) => &self.keyed.get(&k)?.0,
            };
            if v.keep <= 0.0 {
                return None;
            }
            let ranges = match &v.ranges {
                Some(r) => {
                    Cow::Owned(r.iter().map(|d| (d.first_index..d.first_index + d.index_count, d.texture)).collect())
                }
                None => Cow::Borrowed(&m.draws[..]),
            };
            Some((m, bg, ranges))
        })
    }
}
