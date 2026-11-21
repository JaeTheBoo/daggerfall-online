//! The party ping's dotted floor route (src/render/partyPingDraw.js): each route's ribbon triangles over the opaque
//! world, depth-tested, no depth written, added (one, one), and faded out from 70 to 120 m off the eye. The mark's
//! pin and words stay screen quads (partyPingLabels.js).

use crate::renderer::{buffer, shader, uniform_group, uniform_layout, DEPTH_FORMAT};

/// The route's WGSL; the frame's group 0 (frame.wgsl) is joined in front of it.
pub const PING_ROUTE_WGSL: &str = r#"
struct Route {
  col: vec4<f32>,   // rgb uColor, a uAlpha
  fade: vec4<f32>,  // xy uFade
};
@group(1) @binding(0) var<uniform> route: Route;

struct VOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) dist: f32,
};

@vertex
fn vs_main(@location(0) p: vec3<f32>) -> VOut {
  var o: VOut;
  o.dist = distance(p, frame.cam_pos.xyz);
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

@fragment
fn fs_main(v: VOut) -> @location(0) vec4<f32> {
  let fade = 1.0 - smoothstep(route.fade.x, route.fade.y, v.dist);
  let a = route.col.a * fade;
  return vec4<f32>(route.col.rgb * a, a);
}
"#;

/// partyPingDraw.js: the route's fade (m) and its strength.
pub const ROUTE_FADE: [f32; 2] = [70.0, 120.0];
pub const ROUTE_ALPHA: f32 = 0.85;

/// One route to draw: its ribbon's triangles (xyz, scene metres), its colour and alpha.
pub struct Ribbon {
    pub verts: Vec<f32>,
    pub color: [f32; 3],
    pub alpha: f32,
}

pub struct PingRoutePass {
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    routes: Vec<(wgpu::Buffer, u32, wgpu::BindGroup)>,
}

impl PingRoutePass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let module = shader(device, "ping route", PING_ROUTE_WGSL);
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ping route"),
            bind_group_layouts: &[Some(frame_layout), Some(&layout)],
            immediate_size: 0,
        });
        let add = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ping route"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 12,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x3,
                        offset: 0,
                        shader_location: 0,
                    }],
                })],
            },
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            // gl.polygonOffset(-3, -6): slope -3, units -6
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: wgpu::DepthBiasState { constant: -6, slope_scale: -3.0, clamp: 0.0 },
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState { color: add, alpha: add }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        PingRoutePass { layout, pipeline, routes: Vec::new() }
    }

    /// The frame's routes. Answers how many will draw.
    pub fn set(&mut self, device: &wgpu::Device, ribbons: &[Ribbon]) -> usize {
        self.routes = ribbons
            .iter()
            .filter(|r| r.verts.len() >= 9)
            .map(|r| {
                let block = route_block(r);
                let g = uniform_group(device, &self.layout, bytemuck::cast_slice(&block)).1;
                let b = buffer(device, bytemuck::cast_slice(&r.verts), wgpu::BufferUsages::VERTEX);
                (b, (r.verts.len() / 3) as u32, g)
            })
            .collect();
        self.routes.len()
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.routes.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        for (b, n, g) in &self.routes {
            pass.set_bind_group(1, g, &[]);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..*n, 0..1);
        }
    }
}

/// The route's uniform block: colour and 0.85 of its alpha, then the fade.
pub fn route_block(r: &Ribbon) -> [f32; 8] {
    let c = r.color;
    [c[0], c[1], c[2], ROUTE_ALPHA * r.alpha, ROUTE_FADE[0], ROUTE_FADE[1], 0.0, 0.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_block_carries_the_routes_colour_its_strength_and_the_fade() {
        let r = Ribbon { verts: vec![], color: [0.2, 0.4, 0.6], alpha: 0.5 };
        assert_eq!(route_block(&r), [0.2, 0.4, 0.6, 0.425, 70.0, 120.0, 0.0, 0.0]);
    }

    #[test]
    fn the_wgsl_validates() {
        let src = [include_str!("shaders/frame.wgsl"), include_str!("shaders/fog.wgsl"), PING_ROUTE_WGSL].join("\n");
        let module = wgpu::naga::front::wgsl::parse_str(&src).expect("ping route parses");
        wgpu::naga::valid::Validator::new(Default::default(), Default::default())
            .validate(&module)
            .expect("ping route validates");
    }
}
