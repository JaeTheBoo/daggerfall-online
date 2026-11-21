//! Port of src/render/farRing.js FarRingRenderer's landmarks (FarLandmark, `_landmarksNow`, `_drawLandmark`): the
//! skyline's cities drawn on the horizon where the stream has not built their pixel, farthest first, at the far
//! plane. The host (dfo-hosts `skyline::Skyline::sweep`) says which landmarks stand and where each pixel's corner is in
//! the scene; this pass uploads each mesh once by its key and draws it.
//! Draw it at [`crate::Stage::Sky`]: after the sky, before anything nearer is drawn over it.
//!
//! Not ported: the ring's own relief (buildFarRingGrid and its hole), its sea, the middle ring, the canopy and the far
//! trees' band, the cloud shadow and the rim's close into the sky.

use std::collections::HashMap;

use wgpu::util::DeviceExt;

use crate::far_landmarks::LandmarkMesh;
use crate::renderer::{pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// farRing.js RING_HAZE_HOLD: the haze a silhouette never passes, so it reads through the fog.
pub const RING_HAZE_HOLD: f32 = 0.85;

/// One landmark to draw this frame.
pub struct FarLandmark<'a> {
    pub mesh: &'a LandmarkMesh,
    /// Its pixel's corner in the scene (the ring's origin moved by the pixels between).
    pub origin: [f32; 3],
    /// Its distance from the traveller (`landmark_distance`), for the painter's order.
    pub distance: f64,
}

struct Uploaded {
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    count: u32,
    order: Vec<u32>,
}

pub struct FarRingPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    meshes: HashMap<String, Uploaded>,
    drawn: Vec<(String, wgpu::BindGroup)>,
}

/// A landmark's vertices: position, normal and colour (0..1), nine floats each.
fn interleave(m: &LandmarkMesh) -> Vec<f32> {
    let n = m.positions.len() / 3;
    let mut out = Vec::with_capacity(n * 9);
    for i in 0..n {
        out.extend_from_slice(&m.positions[i * 3..i * 3 + 3]);
        out.extend_from_slice(&m.normals[i * 3..i * 3 + 3]);
        out.extend((0..3).map(|k| f32::from(m.colors.get(i * 3 + k).copied().unwrap_or(0)) / 255.0));
    }
    out
}

impl FarRingPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let module = shader(device, "far ring", include_str!("shaders/far_ring.wgsl"));
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "far ring",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 36,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3],
                })],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::LessEqual,
                blend: None,
            },
        );
        FarRingPass { pipeline, layout, meshes: HashMap::new(), drawn: Vec::new() }
    }

    /// This frame's landmarks: drawn farthest first, each in its mesh's `order` (call `LandmarkMesh::reorder` for the
    /// traveller first). A mesh is uploaded the first time its key is seen and its order rewritten when it changed;
    /// one not handed this frame is let go.
    pub fn set(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, landmarks: &[FarLandmark]) {
        let mut list: Vec<&FarLandmark> =
            landmarks.iter().filter(|l| l.origin.iter().all(|v| v.is_finite()) && !l.mesh.order.is_empty()).collect();
        list.sort_by(|a, b| b.distance.total_cmp(&a.distance));
        self.meshes.retain(|k, _| list.iter().any(|l| &l.mesh.key == k));
        self.drawn.clear();
        for l in list {
            let m = l.mesh;
            match self.meshes.get_mut(&m.key) {
                Some(u) if u.order != m.order => {
                    queue.write_buffer(&u.ibuf, 0, bytemuck::cast_slice(&m.order));
                    u.order.clone_from(&m.order);
                }
                Some(_) => {}
                None => {
                    let make = |data: &[u8], usage| {
                        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                            label: Some("far landmark"),
                            contents: data,
                            usage: usage | wgpu::BufferUsages::COPY_DST,
                        })
                    };
                    let up = Uploaded {
                        vbuf: make(bytemuck::cast_slice(&interleave(m)), wgpu::BufferUsages::VERTEX),
                        ibuf: make(bytemuck::cast_slice(&m.order), wgpu::BufferUsages::INDEX),
                        count: m.order.len() as u32,
                        order: m.order.clone(),
                    };
                    self.meshes.insert(m.key.clone(), up);
                }
            }
            let block = [l.origin[0], l.origin[1], l.origin[2], RING_HAZE_HOLD];
            self.drawn.push((m.key.clone(), uniform_group(device, &self.layout, bytemuck::cast_slice(&block)).1));
        }
    }

    /// The landmarks drawn this frame.
    pub fn drawn(&self) -> usize {
        self.drawn.len()
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.drawn.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        for (key, group) in &self.drawn {
            let Some(u) = self.meshes.get(key) else { continue };
            pass.set_bind_group(1, group, &[]);
            pass.set_vertex_buffer(0, u.vbuf.slice(..));
            pass.set_index_buffer(u.ibuf.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..u.count, 0, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::far_landmarks::{landmark_box, LandmarkBox};

    #[test]
    fn a_landmark_interleaves_its_position_normal_and_colour() {
        let b = LandmarkBox { x: 0.0, z: 0.0, w: 2.0, d: 2.0, y: 0.0, h: 4.0, color: [255, 0, 51] };
        let m = LandmarkMesh::new(3, 4, landmark_box(b), None);
        let v = interleave(&m);
        assert_eq!(v.len(), 8 * 9);
        assert_eq!(&v[..3], &[-1.0, 0.0, -1.0]);
        assert_eq!(&v[6..9], &[1.0, 0.0, 0.2]);
    }
}
