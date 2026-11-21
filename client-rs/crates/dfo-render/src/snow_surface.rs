//! The snow's surface (src/render/snowfallSurface.js SnowfallSurface: `sync` and `draw`): the tiers the snowpack
//! stands (the local window, the middle ring, the blanket's tiles), each a mesh already risen by the runtime
//! (dfo-terrain `snow::runtime`), drawn nearest first, opaque, depth written, lit by the ground's light.
//!
//! DEPARTURE (named, flag-back): snowfallGlsl.js's masks are not ported: the tracks (the dynamic mask and its
//! erosion), the static mask's slope taper, the context's depth resolve, the ring's morph to the blanket, the edge
//! fades and CompressionDarkening; nor the albedo picture (snow_albedo.png, its mean stands in) and the pass's
//! polygon offset (SNOW_LAYER). The runtime is not stood by the app yet (hosts/exterior/snowfall.rs), so no tier is
//! handed in.

use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// The mean of the mod's snow_albedo.png, standing in for the picture.
pub const SNOW_ALBEDO_MEAN: [f32; 3] = [0.93, 0.95, 0.98];
/// snowfallGlsl.js SNOW_FS: a fragment under this coverage is discarded.
pub const SNOW_COVER_CUT: f32 = 0.005;

/// A tier's mesh: positions and normals (xyz), each vertex's coverage and its path's share, and the triangles.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnowTier {
    pub pos: Vec<f32>,
    pub nrm: Vec<f32>,
    pub cover: Vec<[f32; 2]>,
    pub index: Vec<u32>,
}

impl SnowTier {
    /// The interleaved stream: pos, nrm, cover (8 floats a vertex). None when the channels disagree.
    pub fn interleave(&self) -> Option<Vec<f32>> {
        let n = self.cover.len();
        if self.pos.len() != n * 3 || self.nrm.len() != n * 3 || n == 0 {
            return None;
        }
        let mut out = Vec::with_capacity(n * 8);
        for i in 0..n {
            out.extend_from_slice(&self.pos[i * 3..i * 3 + 3]);
            out.extend_from_slice(&self.nrm[i * 3..i * 3 + 3]);
            out.extend_from_slice(&self.cover[i]);
        }
        Some(out)
    }
}

pub struct SnowSurfacePass {
    pipe: wgpu::RenderPipeline,
    group: wgpu::BindGroup,
    tiers: Vec<(wgpu::Buffer, wgpu::Buffer, u32)>,
}

impl SnowSurfacePass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let module = shader(device, "snow surface", include_str!("shaders/snow_surface.wgsl"));
        let pipe = pipeline(
            device,
            format,
            PipeDesc {
                label: "snow surface",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 32,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2],
                })],
                cull: None,
                depth_write: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                blend: None,
            },
        );
        let a = SNOW_ALBEDO_MEAN;
        let group = uniform_group(device, &layout, bytemuck::cast_slice(&[a[0], a[1], a[2], 0.0])).1;
        SnowSurfacePass { pipe, group, tiers: Vec::new() }
    }

    /// The tiers the runtime stands this frame, nearest first. Answers how many it will draw.
    pub fn set(&mut self, device: &wgpu::Device, tiers: &[SnowTier]) -> usize {
        self.tiers = tiers
            .iter()
            .filter_map(|t| {
                let v = t.interleave()?;
                let n = (v.len() / 8) as u32;
                if t.index.is_empty() || t.index.iter().any(|&i| i >= n) {
                    return None;
                }
                Some((
                    buffer(device, bytemuck::cast_slice(&v), wgpu::BufferUsages::VERTEX),
                    buffer(device, bytemuck::cast_slice(&t.index), wgpu::BufferUsages::INDEX),
                    t.index.len() as u32,
                ))
            })
            .collect();
        self.tiers.len()
    }

    /// The tiers (the opaque stage, after the ground). The frame's bind group 0 must be bound.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.tiers.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipe);
        pass.set_bind_group(1, &self.group, &[]);
        for (v, i, n) in &self.tiers {
            pass.set_vertex_buffer(0, v.slice(..));
            pass.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..*n, 0, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_validates() {
        crate::creature_pass::tests::validate("snow surface", include_str!("shaders/snow_surface.wgsl"));
    }

    #[test]
    fn a_tier_interleaves_or_is_refused() {
        let t = SnowTier {
            pos: vec![1.0, 2.0, 3.0],
            nrm: vec![0.0, 1.0, 0.0],
            cover: vec![[0.5, 1.0]],
            index: vec![0, 0, 0],
        };
        assert_eq!(t.interleave().unwrap(), vec![1.0, 2.0, 3.0, 0.0, 1.0, 0.0, 0.5, 1.0]);
        assert!(SnowTier { cover: vec![], ..t.clone() }.interleave().is_none());
        assert!(SnowTier { nrm: vec![0.0], ..t }.interleave().is_none());
    }
}
