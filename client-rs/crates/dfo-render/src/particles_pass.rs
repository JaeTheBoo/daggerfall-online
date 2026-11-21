//! Particles in the world (src/render/renderer.js PARTICLE_VS/PARTICLE_FS, createParticleEffect,
//! drawWorldParticleEffects): effects whose quads are already in world space, [`PARTICLE_FLOATS`] floats a vertex
//! (formats/morrowind/mwParticles.js packParticleQuads: centre, corner, uv, colour, size), six vertices a quad, drawn
//! with the NIF's blend (NiAlphaProperty: the over or the added arm), depth tested, both faces.
//!
//! DEPARTURE: untextured (the effect's picture is not bound) and only the two blend arms Morrowind's effects use
//! (SRC_ALPHA over ONE_MINUS_SRC_ALPHA, and SRC_ALPHA over ONE); no host hands it effects yet.

use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// mwParticles.js PARTICLE_FLOATS: a vertex's floats.
pub const PARTICLE_FLOATS: usize = 12;

/// renderer.js NIF_BLEND_MODES index of the destination factor an effect asks: 1 (ONE) adds, any other is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParticleBlend {
    Over,
    Added,
    /// No blend: the alpha cut only, depth written as the effect asks.
    Cut,
}

/// renderer.js nifBlendMode's arms this pass draws: `blend` off is a cut; dst ONE (1) adds; any other is over.
pub fn blend_of(blend: bool, dst_blend: u32) -> ParticleBlend {
    match (blend, dst_blend) {
        (false, _) => ParticleBlend::Cut,
        (true, 1) => ParticleBlend::Added,
        _ => ParticleBlend::Over,
    }
}

/// One effect's frame: its vertices (6 a quad), its blend, its alpha cut and its depth write.
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleEffect {
    pub verts: Vec<[f32; PARTICLE_FLOATS]>,
    pub blend: ParticleBlend,
    pub alpha_cut: f32,
}

/// osgParticle's quad corners for a centre (packParticleQuads' order): two triangles, uv 0..1.
pub fn quad(center: [f32; 3], color: [f32; 4], size: f32) -> [[f32; PARTICLE_FLOATS]; 6] {
    const C: [[f32; 2]; 6] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    C.map(|c| {
        [
            center[0],
            center[1],
            center[2],
            c[0],
            c[1],
            c[0] * 0.5 + 0.5,
            c[1] * 0.5 + 0.5,
            color[0],
            color[1],
            color[2],
            color[3],
            size,
        ]
    })
}

/// renderer.js _drawParticleEffects over a running effect's streams (vfx_gpu.rs `VfxGpu`, vfxGpu.js): each shown
/// effect with vertices, its blend arm by its draw state. A hidden one, or one with no vertices, draws nothing.
pub fn effects_of(vfx: &crate::vfx_gpu::VfxGpu) -> Vec<ParticleEffect> {
    vfx.effects
        .iter()
        .filter(|e| !e.hidden && e.count > 0)
        .map(|e| {
            let n = e.count.min(e.verts.len() / PARTICLE_FLOATS);
            let verts = e.verts[..n * PARTICLE_FLOATS]
                .chunks_exact(PARTICLE_FLOATS)
                .map(|c| <[f32; PARTICLE_FLOATS]>::try_from(c).unwrap_or([0.0; PARTICLE_FLOATS]))
                .collect();
            ParticleEffect {
                verts,
                blend: blend_of(e.draw.blend, e.draw.dst_blend.max(0) as u32),
                alpha_cut: e.draw.alpha_cut as f32,
            }
        })
        .collect()
}

pub struct ParticlesPass {
    pipes: [wgpu::RenderPipeline; 3],
    layout: wgpu::BindGroupLayout,
    draws: Vec<(usize, wgpu::BindGroup, wgpu::Buffer, u32)>,
}

impl ParticlesPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let module = shader(device, "particles", include_str!("shaders/particles.wgsl"));
        let over = wgpu::BlendState::ALPHA_BLENDING;
        let added = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let make = |label: &str, blend: Option<wgpu::BlendState>| {
            pipeline(
                device,
                format,
                PipeDesc {
                    label,
                    module: &module,
                    layouts: &[frame_layout, &layout],
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: (PARTICLE_FLOATS * 4) as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32x2, 3 => Float32x4, 4 => Float32],
                    })],
                    cull: None,
                    // _drawParticleEffects: the blended arms never write depth; a cut one does
                    depth_write: blend.is_none(),
                    depth_compare: wgpu::CompareFunction::Less,
                    blend,
                },
            )
        };
        ParticlesPass {
            pipes: [
                make("particles over", Some(over)),
                make("particles added", Some(added)),
                make("particles cut", None),
            ],
            layout,
            draws: Vec::new(),
        }
    }

    /// The frame's effects. Answers how many draws it will make.
    pub fn set(&mut self, device: &wgpu::Device, effects: &[ParticleEffect]) -> usize {
        self.draws = effects
            .iter()
            .filter(|e| !e.verts.is_empty())
            .map(|e| {
                let kind = match e.blend {
                    ParticleBlend::Over => 0,
                    ParticleBlend::Added => 1,
                    ParticleBlend::Cut => 2,
                };
                let g = uniform_group(device, &self.layout, bytemuck::cast_slice(&[e.alpha_cut, 0.0, 0.0, 0.0])).1;
                let b = buffer(device, bytemuck::cast_slice(&e.verts), wgpu::BufferUsages::VERTEX);
                (kind, g, b, e.verts.len() as u32)
            })
            .collect();
        self.draws.len()
    }

    /// The effects (after the flats). The frame's bind group 0 must be bound.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        for (kind, g, b, n) in &self.draws {
            pass.set_pipeline(&self.pipes[*kind]);
            pass.set_bind_group(1, g, &[]);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..*n, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_validates() {
        crate::creature_pass::tests::validate("particles", include_str!("shaders/particles.wgsl"));
    }

    #[test]
    fn quads_and_blends() {
        let q = quad([1.0, 2.0, 3.0], [1.0, 0.5, 0.0, 0.8], 0.25);
        assert_eq!(&q[0][..7], &[1.0, 2.0, 3.0, -1.0, -1.0, 0.0, 0.0]);
        assert_eq!(&q[2][3..7], &[1.0, 1.0, 1.0, 1.0]);
        assert_eq!(q[5][11], 0.25);
        assert_eq!(blend_of(true, 1), ParticleBlend::Added);
        assert_eq!(blend_of(true, 7), ParticleBlend::Over);
        assert_eq!(blend_of(false, 1), ParticleBlend::Cut);
    }

    #[test]
    fn a_running_effects_streams_become_effects() {
        use crate::vfx_gpu::{VfxDraw, VfxEffect, VfxGpu};
        let q: Vec<f32> = quad([0.0; 3], [1.0; 4], 1.0).iter().flatten().copied().collect();
        let e = |hidden, count, dst| VfxEffect {
            key: "k".into(),
            quads: 1,
            draw: VfxDraw { blend: true, dst_blend: dst, alpha_cut: 0.1, ..VfxDraw::default() },
            texture: None,
            hidden,
            verts: q.clone(),
            count,
        };
        let vfx = VfxGpu {
            effects: vec![e(false, 6, 1), e(true, 6, 7), e(false, 0, 7), e(false, 3, 7)],
            ..VfxGpu::default()
        };
        let out = effects_of(&vfx);
        assert_eq!(out.len(), 2);
        assert_eq!((out[0].blend, out[0].verts.len()), (ParticleBlend::Added, 6));
        assert_eq!((out[1].blend, out[1].verts.len()), (ParticleBlend::Over, 3));
    }
}
