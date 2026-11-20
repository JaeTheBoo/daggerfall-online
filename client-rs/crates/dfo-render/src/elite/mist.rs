//! THE MIST (`src/render/eliteGates/egMistPass.js` EgMistPass): a Mist Stair's and the Sinking Stair's surges as sheets
//! of drifting mist at the surge's line, and the Cairn's sheets held still under the rims. Depth-tested against the
//! platforms standing out of it, never written; the edge lines and the telegraphs draw after it.

use super::{dyn_vertices, eg_shader, PREMUL};
use crate::renderer::{buffer, pipeline, uniform_group, uniform_layout, PipeDesc};
use crate::Gpu;

/// The most sheets one frame draws (a hall's mists).
pub const EG_MIST_MAX: usize = 8;
/// The pixel law's steps the JS's `draw` defaults to.
pub const EG_MIST_STEPS: f32 = 10.0;

/// A sheet (the scene's frame): its box `[x0, z0, x1, z1]`, its height, its share (0 lying low, 1 risen), and whether it
/// fades to the circle inside its box (a rim's mist under a disc) rather than to its box's edges.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MistSheet {
    pub rect: [f32; 4],
    pub y: f32,
    pub alpha: f32,
    pub round: bool,
}

/// The sheets drawn, as instances (eight floats each): the first [`EG_MIST_MAX`], those with any share, the share at
/// most 1.
pub fn mist_instances(sheets: &[MistSheet]) -> Vec<f32> {
    let mut v = Vec::new();
    for s in sheets.iter().take(EG_MIST_MAX) {
        if s.alpha.is_nan() || s.alpha <= 0.0 {
            continue;
        }
        v.extend_from_slice(&s.rect);
        v.extend_from_slice(&[s.y, s.alpha.min(1.0), if s.round { 1.0 } else { 0.0 }, 0.0]);
    }
    v
}

/// What one draw lays: the sheets (as [`mist_instances`]), their colour, the clock and the steps.
struct Layer {
    ibuf: wgpu::Buffer,
    ubuf: wgpu::Buffer,
    group: wgpu::BindGroup,
    count: u32,
}

pub struct MistPass {
    pipeline: wgpu::RenderPipeline,
    quad: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    layers: Vec<Layer>,
    used: usize,
    /// Sheets the last frame's draws laid.
    pub drawn: usize,
}

impl MistPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::FRAGMENT);
        let module = eg_shader(device, "eg mist", include_str!("../shaders/eg_mist.wgsl"));
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "eg mist",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 8,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 32,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4],
                    }),
                ],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::Less,
                blend: Some(PREMUL),
            },
        );
        let q: [f32; 12] = [0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0];
        MistPass {
            pipeline,
            quad: buffer(device, bytemuck::cast_slice(&q), wgpu::BufferUsages::VERTEX),
            layout,
            layers: Vec::new(),
            used: 0,
            drawn: 0,
        }
    }

    /// A new frame: the draws laid before are dropped (their buffers kept for the next).
    pub fn begin(&mut self) {
        self.used = 0;
        self.drawn = 0;
    }

    /// Lay `sheets` in `color` (linear) at `seconds` (the shared clock) for this frame's draw; the frame may lay two (the
    /// surges and the rims), each drawn in order. Answers whether any sheet will draw.
    pub fn add(&mut self, gpu: &Gpu, sheets: &[MistSheet], color: [f32; 3], seconds: f64, steps: f32) -> bool {
        let inst = mist_instances(sheets);
        if inst.is_empty() {
            return false;
        }
        let u: [f32; 8] = [color[0], color[1], color[2], 0.0, (seconds % 600.0) as f32, steps, 0.0, 0.0];
        if self.used == self.layers.len() {
            let (ubuf, group) = uniform_group(&gpu.device, &self.layout, bytemuck::cast_slice(&u));
            let ibuf = dyn_vertices(&gpu.device, (EG_MIST_MAX * 32) as u64);
            self.layers.push(Layer { ibuf, ubuf, group, count: 0 });
        }
        let l = &mut self.layers[self.used];
        gpu.queue.write_buffer(&l.ubuf, 0, bytemuck::cast_slice(&u));
        gpu.queue.write_buffer(&l.ibuf, 0, bytemuck::cast_slice(&inst));
        l.count = (inst.len() / 8) as u32;
        self.drawn += l.count as usize;
        self.used += 1;
        true
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.used == 0 {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.quad.slice(..));
        for l in &self.layers[..self.used] {
            pass.set_bind_group(1, &l.group, &[]);
            pass.set_vertex_buffer(1, l.ibuf.slice(..));
            pass.draw(0..6, 0..l.count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::harness::*;
    use super::*;

    #[test]
    fn only_risen_sheets_are_drawn_their_share_at_most_one() {
        let s = |alpha| MistSheet { rect: [0.0, 1.0, 2.0, 3.0], y: 4.0, alpha, round: true };
        let v = mist_instances(&[s(0.0), s(2.0), s(f32::NAN)]);
        assert_eq!(v, vec![0.0, 1.0, 2.0, 3.0, 4.0, 1.0, 1.0, 0.0]);
        assert_eq!(mist_instances(&vec![s(0.5); 12]).len(), EG_MIST_MAX * 8);
    }

    #[test]
    fn a_sheet_under_the_eye_veils_the_view_below() {
        let Some(g) = gpu() else { return };
        let mut c = cam();
        c.pitch = -1.2;
        let f = frame(&g, &c, None);
        let mut p = MistPass::new(&g.device, crate::OFFSCREEN_FORMAT, &f.layout);
        p.begin();
        let sheet = MistSheet { rect: [-50.0, -50.0, 50.0, 50.0], y: -2.0, alpha: 1.0, round: false };
        assert!(p.add(&g, &[sheet], [0.5, 0.5, 0.58], 3.0, EG_MIST_STEPS));
        let img = shot(&g, 32, 32, [0.0; 3], &f, |pass| p.draw(pass));
        assert!(px(&img, 32, 16, 16)[2] > 40, "the mist covers the view's middle: {:?}", px(&img, 32, 16, 16));
    }
}
