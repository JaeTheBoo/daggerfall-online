//! Port of src/render/auraRing.js AuraRingRenderer for Dagon's Fire (AURA_LOOK look 0): a ring of fire on the ground
//! about a wearer's feet and a low cylinder of flame at it, added onto the frame. The host (auraHost, dfo-hosts
//! `auras`) picks who is drawn, nearest first, with each one's seed and kindle; this pass only draws them.
//! Draw it at [`crate::Stage::Flats`]: it tests the world's depth and never writes it.
//!
//! Not ported (each its own program in the JS): the other twenty looks, the cloak, cape and wings meshes, the floating
//! cards, the Daggerfall-pixel cut and the ground's polygon offset (the ground is lifted by [`AURA_LIFT_M`] alone).
//! A wearer whose look is not 0 is skipped.

use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};

pub const AURA_RING_R: f32 = 0.85;
pub const AURA_GROUND_R: f32 = 1.35;
pub const AURA_FLAME_H: f32 = 0.62;
pub const AURA_LIFT_M: f32 = 0.05;
/// The flames' steps round the ring.
pub const AURA_STEPS: u32 = 48;
/// The most wearers a frame draws.
pub const AURA_DRAW_MAX: usize = 32;
/// The clock's period (s): every rate is whole over it.
pub const AURA_CLOCK_PERIOD: f64 = 120.0;

/// One wearer to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuraDraw {
    /// The feet, in the scene.
    pub at: [f32; 3],
    /// The wearer's seed 0..1 (dfo-hosts `aura_seed_of`).
    pub seed: f32,
    /// How far it has kindled, 0..1 (dfo-hosts `kindle`).
    pub kindle: f32,
    /// The look number (dfo-hosts `aura_look`); only 0 is drawn here.
    pub look: u8,
}

/// auraClock: the clock wrapped to its period.
pub fn aura_clock(seconds: f64) -> f32 {
    (((seconds % AURA_CLOCK_PERIOD) + AURA_CLOCK_PERIOD) % AURA_CLOCK_PERIOD) as f32
}

/// auraFlameStrip: the flames' cylinder as (step round 0..1, up 0..1), two triangles a step.
pub fn aura_flame_strip() -> Vec<f32> {
    let mut out = Vec::with_capacity((AURA_STEPS * 12) as usize);
    for i in 0..AURA_STEPS {
        let (a, b) = (i as f32 / AURA_STEPS as f32, (i + 1) as f32 / AURA_STEPS as f32);
        out.extend_from_slice(&[a, 0.0, b, 0.0, b, 1.0, a, 0.0, b, 1.0, a, 1.0]);
    }
    out
}

const QUAD: [f32; 12] = [-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0];

pub struct AuraRingPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    quad: wgpu::Buffer,
    strip: wgpu::Buffer,
    strip_count: u32,
    /// This frame's wearers: the ground's group and the flames'.
    drawn: Vec<(wgpu::BindGroup, wgpu::BindGroup)>,
}

impl AuraRingPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let module = shader(device, "aura ring", include_str!("shaders/aura_ring.wgsl"));
        let add = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "aura ring",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 8,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                })],
                cull: None, // both faces: the far side burns behind the wearer
                depth_write: false,
                depth_compare: wgpu::CompareFunction::Less,
                blend: Some(wgpu::BlendState { color: add, alpha: add }),
            },
        );
        let strip = aura_flame_strip();
        AuraRingPass {
            pipeline,
            layout,
            quad: buffer(device, bytemuck::cast_slice(&QUAD), wgpu::BufferUsages::VERTEX),
            strip: buffer(device, bytemuck::cast_slice(&strip), wgpu::BufferUsages::VERTEX),
            strip_count: strip.len() as u32 / 2,
            drawn: Vec::new(),
        }
    }

    /// This frame's wearers (the host's list, nearest first; at most [`AURA_DRAW_MAX`], a non-finite foot or another
    /// look skipped) at `seconds` (any clock).
    pub fn set(&mut self, device: &wgpu::Device, wearers: &[AuraDraw], seconds: f64) {
        let t = aura_clock(seconds);
        let fin = |v: f32, or: f32| if v.is_finite() { v } else { or };
        self.drawn = (wearers.iter())
            .filter(|w| w.look == 0 && w.at.iter().all(|v| v.is_finite()))
            .take(AURA_DRAW_MAX)
            .map(|w| {
                let kindle = fin(w.kindle, 1.0).clamp(0.0, 1.0);
                let group = |kind: f32| {
                    #[rustfmt::skip]
                    let block: [f32; 12] = [
                        w.at[0], w.at[1], w.at[2], fin(w.seed, 0.0),
                        kindle, AURA_RING_R, AURA_FLAME_H, AURA_GROUND_R,
                        t, AURA_LIFT_M, kind, 0.0,
                    ];
                    uniform_group(device, &self.layout, bytemuck::cast_slice(&block)).1
                };
                (group(0.0), group(1.0))
            })
            .collect();
    }

    /// The wearers drawn this frame.
    pub fn drawn(&self) -> usize {
        self.drawn.len()
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.drawn.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        for (ground, flames) in &self.drawn {
            pass.set_vertex_buffer(0, self.quad.slice(..));
            pass.set_bind_group(1, ground, &[]);
            pass.draw(0..6, 0..1);
            pass.set_vertex_buffer(0, self.strip.slice(..));
            pass.set_bind_group(1, flames, &[]);
            pass.draw(0..self.strip_count, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_wraps_whole_and_the_strip_closes_the_ring() {
        assert_eq!(aura_clock(-1.0), 119.0);
        assert_eq!(aura_clock(250.0), 10.0);
        let s = aura_flame_strip();
        assert_eq!(s.len(), (AURA_STEPS * 12) as usize);
        assert_eq!(s[s.len() - 8], 1.0, "the last step ends at a full turn");
    }
}
