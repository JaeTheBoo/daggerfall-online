//! Port of src/render/npcMarkPass.js NpcMarkRenderer: the bobbing icons over the people who do something (dfo-hosts
//! `npc_marks` places them, nearest first, the bob already in each point). Draw it at [`crate::Stage::Flats`], after
//! the billboards: it tests the world's depth and never writes it, so a wall hides a mark.

use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// The icon's least half-size (m) and its least angular half-size (npcMarkPass.js MARK_HALF_M, MARK_MIN_RAD).
pub const MARK_HALF_M: f32 = 0.16;
pub const MARK_MIN_RAD: f32 = 0.017;
/// The most marks a frame draws (NPC_MARKS_MAX).
pub const MARK_DRAW_MAX: usize = 12;

/// One mark to draw: the point its icon's bottom stands on, its kind (0 quest, 1 merchant, 2 service) and alpha.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkDraw {
    pub at: [f32; 3],
    pub kind: u8,
    pub alpha: f32,
}

const QUAD: [f32; 12] = [-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0];

pub struct NpcMarkPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    quad: wgpu::Buffer,
    drawn: Vec<wgpu::BindGroup>,
}

/// The uniform block of one mark: `right` the camera's right in the scene.
pub fn mark_block(m: &MarkDraw, right: [f32; 3]) -> [f32; 12] {
    #[rustfmt::skip]
    let b = [
        m.at[0], m.at[1], m.at[2], MARK_HALF_M,
        right[0], right[1], right[2], MARK_MIN_RAD,
        f32::from(m.kind.min(2)), m.alpha.clamp(0.0, 1.0), 0.0, 0.0,
    ];
    b
}

impl NpcMarkPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let module = shader(device, "npc marks", include_str!("shaders/npc_mark.wgsl"));
        let premul = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        };
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "npc marks",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 8,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                })],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::Less,
                blend: Some(wgpu::BlendState { color: premul, alpha: premul }),
            },
        );
        NpcMarkPass {
            pipeline,
            layout,
            quad: buffer(device, bytemuck::cast_slice(&QUAD), wgpu::BufferUsages::VERTEX),
            drawn: Vec::new(),
        }
    }

    /// This frame's marks (at most [`MARK_DRAW_MAX`], a non-finite point or a clear one skipped), with the camera's
    /// right in the scene.
    pub fn set(&mut self, device: &wgpu::Device, marks: &[MarkDraw], right: [f32; 3]) {
        self.drawn = (marks.iter())
            .filter(|m| m.at.iter().all(|v| v.is_finite()) && m.alpha > 0.0)
            .take(MARK_DRAW_MAX)
            .map(|m| uniform_group(device, &self.layout, bytemuck::cast_slice(&mark_block(m, right))).1)
            .collect();
    }

    pub fn drawn(&self) -> usize {
        self.drawn.len()
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.drawn.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.quad.slice(..));
        for g in &self.drawn {
            pass.set_bind_group(1, g, &[]);
            pass.draw(0..6, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wgsl_validates() {
        let src = [
            include_str!("shaders/frame.wgsl"),
            include_str!("shaders/fog.wgsl"),
            include_str!("shaders/npc_mark.wgsl"),
        ]
        .join("\n");
        let module = wgpu::naga::front::wgsl::parse_str(&src).expect("npc_mark.wgsl parses");
        wgpu::naga::valid::Validator::new(Default::default(), Default::default())
            .validate(&module)
            .expect("npc_mark.wgsl validates");
    }

    #[test]
    fn a_marks_block_holds_its_kind_and_alpha_in_range() {
        let m = MarkDraw { at: [1.0, 2.0, 3.0], kind: 7, alpha: 1.5 };
        let b = mark_block(&m, [1.0, 0.0, 0.0]);
        assert_eq!(&b[..4], &[1.0, 2.0, 3.0, MARK_HALF_M]);
        assert_eq!((b[7], b[8], b[9]), (MARK_MIN_RAD, 2.0, 1.0));
    }
}
