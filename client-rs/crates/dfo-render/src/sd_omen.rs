//! Port of src/render/superDungeon/sdOmenPass.js: the Hollow's omen drawn, a column of brass-gold light straight up
//! over a Super dungeon's pixel. It is the gate's beacon (src/render/gate/gatePass.js BEACON_VS/FS) in its own colour:
//! the same program as the Starfall's beacon (`shaders/starfall_beacon.wgsl`) with the gate's own column (its foot
//! BEACON_BELOW_M under the ground, BEACON_HEIGHT_M high, its light from (BELOW + START) / HEIGHT). Added onto the
//! frame (ONE, ONE), both faces, depth tested, no depth written; fogged by the frame's fog but never under the beacon's
//! floor. Each omen's light comes from dfo-events `super_dungeon::omen::sd_omen_light`.

use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};
use crate::starfall::{
    beacon_vertices, gate_clock, BEACON_CLIMB_HZ, BEACON_FOG_FLOOR, BEACON_RADIUS_M, BEACON_SEGMENTS, BEACON_WIDEN,
};

/// SD_OMEN_COLOR: brass, gold at its heart (display-encoded as the gate's beacon's), never the gate's red.
pub const SD_OMEN_COLOR: [f32; 3] = [1.0, 0.7, 0.26];
/// gatePass.js BEACON_BELOW_M, BEACON_HEIGHT_M, BEACON_START_M: the gate's column.
pub const BEACON_BELOW_M: f64 = 400.0;
pub const BEACON_HEIGHT_M: f64 = 1200.0;
pub const BEACON_START_M: f64 = 15.0;

/// The column's foot share as BEACON_FS bakes it (`toFixed(4)`).
pub fn omen_foot() -> f32 {
    let f = (BEACON_BELOW_M + BEACON_START_M) / BEACON_HEIGHT_M;
    (f * 1e4).round() as f32 / 1e4
}

/// One omen: the Hollow's ground in the scene and its fade 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SdOmen {
    pub origin: [f32; 3],
    pub fade: f32,
}

/// The omens drawn: the finite ones not dark (fade over 0.001), as the JS filters them.
pub fn omens_drawn(omens: &[SdOmen]) -> impl Iterator<Item = &SdOmen> {
    omens.iter().filter(|o| o.origin.iter().all(|v| v.is_finite()) && o.fade > 0.001)
}

/// The Hollow's columns, one pass after the world's, the frame's group 0 bound.
pub struct SdOmenPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    column: (wgpu::Buffer, u32),
    draws: Vec<wgpu::BindGroup>,
}

impl SdOmenPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let one = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let body = include_str!("shaders/starfall_beacon.wgsl")
            .replace("BEACON_WIDEN", &format!("{BEACON_WIDEN:.4}"))
            .replace("BEACON_CLIMB_HZ", &format!("{BEACON_CLIMB_HZ:.2}"))
            .replace("BEACON_FOG_FLOOR", &format!("{BEACON_FOG_FLOOR:.2}"));
        let module = shader(device, "sd omen", &body);
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "sd omen",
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
                blend: Some(wgpu::BlendState { color: one, alpha: one }),
            },
        );
        let col = beacon_vertices(BEACON_SEGMENTS);
        SdOmenPass {
            pipeline,
            layout,
            column: (buffer(device, bytemuck::cast_slice(&col), wgpu::BufferUsages::VERTEX), col.len() as u32 / 2),
            draws: Vec::new(),
        }
    }

    /// This frame's omens; `seconds` any clock (wrapped to the gate's). Answers how many columns it will draw.
    pub fn set(&mut self, device: &wgpu::Device, omens: &[SdOmen], seconds: f64) -> usize {
        let t = gate_clock(seconds) as f32;
        let (below, height, foot) = (BEACON_BELOW_M as f32, BEACON_HEIGHT_M as f32, omen_foot());
        let c = SD_OMEN_COLOR;
        self.draws = omens_drawn(omens)
            .map(|o| {
                #[rustfmt::skip]
                let block = [
                    o.origin[0], o.origin[1], o.origin[2], BEACON_RADIUS_M as f32,
                    t, o.fade.min(1.0), below, height,
                    c[0], c[1], c[2], foot,
                ];
                uniform_group(device, &self.layout, bytemuck::cast_slice(&block)).1
            })
            .collect();
        self.draws.len()
    }

    /// Draw what [`SdOmenPass::set`] was last handed.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.draws.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.column.0.slice(..));
        for g in &self.draws {
            pass.set_bind_group(1, g, &[]);
            pass.draw(0..self.column.1, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sky_pass_test::{gpu, lit, offscreen, px};

    #[test]
    fn a_column_adds_brass_light() {
        let Some(g) = gpu() else { return };
        let shot = |omens: &[SdOmen]| {
            offscreen(
                &g,
                |dev, fmt, frame| {
                    let mut p = SdOmenPass::new(dev, fmt, frame);
                    p.set(dev, omens, 3.0);
                    p
                },
                |p, pass| p.draw(pass),
            )
        };
        assert_eq!(lit(&shot(&[])), 0, "nothing handed, nothing drawn");
        // the camera at the origin looking down +z: a column 30 m ahead, its foot under the eye
        let img = shot(&[SdOmen { origin: [0.0, -200.0, 30.0], fade: 1.0 }]);
        assert!(lit(&img) > 50, "the column lights the frame ({} pixels)", lit(&img));
        let c = px(&img, 32, 32);
        assert!(c[0] > c[2], "brass, not the gate's red nor blue: {c:?}");
    }

    #[test]
    fn the_gates_column_and_the_dark_skipped() {
        // node: ((BEACON_BELOW_M + BEACON_START_M) / BEACON_HEIGHT_M).toFixed(4) -> '0.3458'
        assert_eq!(omen_foot(), 0.3458);
        let o = |fade: f32, x: f32| SdOmen { origin: [x, 0.0, 0.0], fade };
        let list = [o(1.0, 0.0), o(0.0005, 1.0), o(0.5, f32::NAN), o(2.0, 3.0)];
        assert_eq!(omens_drawn(&list).count(), 2);
    }
}
