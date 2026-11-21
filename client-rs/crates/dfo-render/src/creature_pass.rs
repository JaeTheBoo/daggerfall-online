//! The creatures' pass (src/render/ambientLifePass.js AmbientLifePass): every bird, bat, butterfly and runner in one
//! instanced draw of [`AL_BODY_VERTS`] vertices each, the body built in the vertex stage from its kind's measures
//! (`shaders/creature.wgsl`), opaque and depth written, both faces (drawBodies); the fireflies a second, added draw of
//! glowing points that writes no depth (drawLights). The host (dfo-hosts `ambient_motion`) writes the instances, 16
//! floats each (ambientBody.js AL_INSTANCE_FLOATS), the solid ones first; the kinds' tables are its (kindTables).
//!
//! DEPARTURE: the flats' light at the player (renderer.flatLightAt) is handed in by the caller; the Deep Waters fog
//! and the jungle's haze inside the fog are not applied (fog.wgsl has neither).

use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// ambientLifePass.js AL_BODY_VERTS: thirteen triangles a body.
pub const AL_BODY_VERTS: u32 = 39;
/// ambientLifePass.js KINDS: the kinds the tables hold.
pub const AL_KINDS: usize = 16;
/// ambientBody.js AL_INSTANCE_FLOATS.
pub const AL_FLOATS: usize = 16;

/// ambientLifePass.js kindTables: each kind's `a` and `b` measures and its shape (0 winged, 1 a runner), by id.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KindTables {
    pub a: [[f32; 4]; AL_KINDS],
    pub b: [[f32; 4]; AL_KINDS],
    pub shape: [f32; AL_KINDS],
}

impl Default for KindTables {
    fn default() -> Self {
        KindTables { a: [[0.0; 4]; AL_KINDS], b: [[0.0; 4]; AL_KINDS], shape: [0.0; AL_KINDS] }
    }
}

/// ambientLifePass.js drawLights uPixel: the radians-ish span of a pixel, `2 / (|proj[5]| * max(1, heightPx))`.
pub fn pixel_span(proj_11: f32, height_px: f32) -> f32 {
    2.0 / (proj_11.abs() * height_px.max(1.0))
}

/// The uniform block: the tables, the light and the pixel.
pub fn creature_block(t: &KindTables, light: [f32; 3], pixel: f32) -> Vec<f32> {
    let mut v = Vec::with_capacity(AL_KINDS * 8 + AL_KINDS + 4);
    t.a.iter().for_each(|a| v.extend_from_slice(a));
    t.b.iter().for_each(|b| v.extend_from_slice(b));
    v.extend_from_slice(&t.shape);
    v.extend_from_slice(&[light[0], light[1], light[2], pixel]);
    v
}

pub struct CreaturePass {
    bodies: wgpu::RenderPipeline,
    glows: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    group: Option<wgpu::BindGroup>,
    instances: Option<wgpu::Buffer>,
    solid: u32,
    glow: u32,
}

/// Light added onto the frame, the buffer's alpha untouched (blendFuncSeparate(ONE, ONE, ZERO, ONE)).
pub(crate) const ADDED_KEEP_ALPHA: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
};

/// Over, the buffer's alpha untouched (blendFuncSeparate(SRC_ALPHA, ONE_MINUS_SRC_ALPHA, ZERO, ONE)).
pub(crate) const OVER_KEEP_ALPHA: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::SrcAlpha,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
};

pub(crate) fn creature_source(glow: bool) -> String {
    format!("const GLOW_PASS: i32 = {};\n{}", i32::from(glow), include_str!("shaders/creature.wgsl"))
}

impl CreaturePass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let make = |glow: bool| {
            let module = shader(device, "creature", &creature_source(glow));
            pipeline(
                device,
                format,
                PipeDesc {
                    label: if glow { "creature glow" } else { "creature" },
                    module: &module,
                    layouts: &[frame_layout, &layout],
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: (AL_FLOATS * 4) as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4],
                    })],
                    cull: None,
                    depth_write: !glow,
                    depth_compare: wgpu::CompareFunction::Less,
                    blend: glow.then_some(ADDED_KEEP_ALPHA),
                },
            )
        };
        CreaturePass {
            bodies: make(false),
            glows: make(true),
            layout,
            group: None,
            instances: None,
            solid: 0,
            glow: 0,
        }
    }

    /// The frame's creatures: `instances` (the solid ones first, `solid` of them, the glowing after), the tables,
    /// the flats' light and the image's height. Answers how many draws it will make.
    pub fn set(
        &mut self,
        device: &wgpu::Device,
        tables: &KindTables,
        instances: &[[f32; AL_FLOATS]],
        solid: usize,
        light: [f32; 3],
        pixel: f32,
    ) -> usize {
        let solid = solid.min(instances.len());
        self.solid = solid as u32;
        self.glow = (instances.len() - solid) as u32;
        if instances.is_empty() {
            self.instances = None;
            return 0;
        }
        self.instances = Some(buffer(device, bytemuck::cast_slice(instances), wgpu::BufferUsages::VERTEX));
        let block = creature_block(tables, light, pixel);
        self.group = Some(uniform_group(device, &self.layout, bytemuck::cast_slice(&block)).1);
        usize::from(self.solid > 0) + usize::from(self.glow > 0)
    }

    /// The bodies (the opaque stage). The frame's bind group 0 must be bound.
    pub fn draw_bodies(&self, pass: &mut wgpu::RenderPass<'_>) {
        let (Some(g), Some(b)) = (&self.group, &self.instances) else { return };
        if self.solid == 0 {
            return;
        }
        pass.set_pipeline(&self.bodies);
        pass.set_bind_group(1, g, &[]);
        pass.set_vertex_buffer(0, b.slice(..));
        pass.draw(0..AL_BODY_VERTS, 0..self.solid);
    }

    /// The fireflies' lights, after the blended passes (ambientLifeHost.js draws them last).
    pub fn draw_lights(&self, pass: &mut wgpu::RenderPass<'_>) {
        let (Some(g), Some(b)) = (&self.group, &self.instances) else { return };
        if self.glow == 0 {
            return;
        }
        pass.set_pipeline(&self.glows);
        pass.set_bind_group(1, g, &[]);
        pass.set_vertex_buffer(0, b.slice(..));
        pass.draw(0..6, self.solid..self.solid + self.glow);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The pass's WGSL as wgpu would take it: frame.wgsl and fog.wgsl before it.
    pub(crate) fn validate(label: &str, body: &str) {
        let src = [include_str!("shaders/frame.wgsl"), include_str!("shaders/fog.wgsl"), body].join("\n");
        let module = naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{label}: {}", e.emit_to_string(&src)));
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{label}: {e:?}"));
    }

    #[test]
    fn both_programs_validate() {
        validate("creature", &creature_source(false));
        validate("creature glow", &creature_source(true));
    }

    #[test]
    fn the_block_is_the_tables_then_the_light() {
        let mut t = KindTables::default();
        t.a[1] = [1.0, 2.0, 3.0, 4.0];
        t.shape[15] = 1.0;
        let b = creature_block(&t, [0.5, 0.6, 0.7], 0.01);
        assert_eq!(b.len(), 16 * 4 * 2 + 16 + 4);
        assert_eq!(&b[4..8], &[1.0, 2.0, 3.0, 4.0]);
        assert_eq!(b[128 + 15], 1.0);
        assert_eq!(&b[144..], &[0.5, 0.6, 0.7, 0.01]);
        assert!((pixel_span(-2.0, 500.0) - 0.002).abs() < 1e-9);
    }
}
