//! The halos (`src/render/superDungeon/sdHalo.js` SdHaloRenderer): the classic set's bloom and the lane's soft core,
//! up to [`SD_HALO_MAX`] camera-facing quads added onto the frame in one draw, depth-tested and never written.

use super::{dyn_vertices, eg_shader, ADD};
use crate::renderer::{pipeline, uniform_group, uniform_layout, PipeDesc};
use crate::Gpu;

pub const SD_HALO_MAX: usize = 64;
/// SD_HALO_GAIN: the halo's gain on the classic set and on the lane.
pub const SD_HALO_GAIN_CLASSIC: f32 = 1.0;
pub const SD_HALO_GAIN_LANE: f32 = 0.5;
/// Floats a vertex: centre xyz, corner xy, size, colour rgb.
const FLOATS: usize = 9;
/// A halo's quad as two triangles' corners.
const CORNERS: [[f32; 2]; 6] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

/// One halo: where (the scene's frame, metres), how big, its colour (linear light).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Halo {
    pub at: [f32; 3],
    pub size: f32,
    pub color: [f32; 3],
}

/// The draw's vertices for `halos` (at most [`SD_HALO_MAX`]): six corners a halo.
pub fn halo_vertices(halos: &[Halo]) -> Vec<f32> {
    let mut v = Vec::with_capacity(halos.len().min(SD_HALO_MAX) * 6 * FLOATS);
    for h in halos.iter().take(SD_HALO_MAX) {
        for c in CORNERS {
            v.extend_from_slice(&[h.at[0], h.at[1], h.at[2], c[0], c[1], h.size, h.color[0], h.color[1], h.color[2]]);
        }
    }
    v
}

pub struct HaloPass {
    pipeline: wgpu::RenderPipeline,
    vbuf: wgpu::Buffer,
    ubuf: wgpu::Buffer,
    group: wgpu::BindGroup,
    /// How many halos the last `set` laid (the JS's `drawn`).
    pub drawn: usize,
}

impl HaloPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::FRAGMENT);
        let module = eg_shader(device, "sd halo", include_str!("../shaders/eg_halo.wgsl"));
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "sd halo",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: (FLOATS * 4) as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32, 3 => Float32x3],
                })],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::Less,
                blend: Some(ADD),
            },
        );
        let (ubuf, group) =
            uniform_group(device, &layout, bytemuck::cast_slice(&[SD_HALO_GAIN_CLASSIC, 0.0, 0.0, 0.0]));
        HaloPass { pipeline, vbuf: dyn_vertices(device, (SD_HALO_MAX * 6 * FLOATS * 4) as u64), ubuf, group, drawn: 0 }
    }

    /// `halos` for the next draw at `gain` (SD_HALO_GAIN_*). Answers whether any will draw.
    pub fn set(&mut self, gpu: &Gpu, halos: &[Halo], gain: f32) -> bool {
        let v = halo_vertices(halos);
        self.drawn = v.len() / (6 * FLOATS);
        if self.drawn > 0 {
            gpu.queue.write_buffer(&self.vbuf, 0, bytemuck::cast_slice(&v));
            gpu.queue.write_buffer(&self.ubuf, 0, bytemuck::cast_slice(&[gain, 0.0, 0.0, 0.0]));
        }
        self.drawn > 0
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.drawn == 0 {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(1, &self.group, &[]);
        pass.set_vertex_buffer(0, self.vbuf.slice(..));
        pass.draw(0..(self.drawn * 6) as u32, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::super::harness::*;
    use super::*;

    #[test]
    fn six_corners_a_halo_and_never_past_the_room() {
        let h = Halo { at: [1.0, 2.0, 3.0], size: 0.5, color: [1.0, 0.5, 0.25] };
        let v = halo_vertices(&[h]);
        assert_eq!(v.len(), 6 * FLOATS);
        assert_eq!(&v[..FLOATS], &[1.0, 2.0, 3.0, -1.0, -1.0, 0.5, 1.0, 0.5, 0.25]);
        assert_eq!(halo_vertices(&vec![h; 70]).len(), SD_HALO_MAX * 6 * FLOATS);
    }

    #[test]
    fn a_halo_ahead_lights_its_centre_and_not_the_corner() {
        let Some(g) = gpu() else { return };
        let cam = cam();
        let f = frame(&g, &cam, None);
        let mut p = HaloPass::new(&g.device, crate::OFFSCREEN_FORMAT, &f.layout);
        assert!(p.set(&g, &[Halo { at: [0.0, 0.0, 5.0], size: 1.0, color: [1.0, 1.0, 1.0] }], 1.0));
        let img = shot(&g, 64, 64, [0.0; 3], &f, |pass| p.draw(pass));
        assert!(px(&img, 64, 32, 32)[0] > 150, "the core is lit");
        assert_eq!(px(&img, 64, 2, 2), [0, 0, 0], "the corner is not");
    }
}
