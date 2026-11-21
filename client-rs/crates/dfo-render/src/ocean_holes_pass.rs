//! The Ocean Holes' look (src/render/oceanHolesRender.js): the pits' discs on Unity's Unlit/Color (their flat colour
//! under the frame's fog, opaque, both faces) and the Abyss Miasma's puffs (camera-facing quads turned by their own
//! rotation, no larger than MAX_PARTICLE_SIZE of the view's height, the tint lit by the ambient and the sun's Lambert
//! term on a normal toward the camera plus the emission, faded by the puff's alpha, SRC_ALPHA over
//! ONE_MINUS_SRC_ALPHA, never depth-written). The pit's black and the surface's underside draw with the opaque world;
//! the surface's core and the miasma after the sea's top, as the mod's render queues order them.
//!
//! DEPARTURES: the puff's alpha is CreateMiasmaTexture's formula read in the fragment, not its 32 x 32 picture
//! sampled; the Deep Waters fog and water column (dwWaterFog, dwColumn) are not in these programs.

use crate::renderer::{buffer, shader, DEPTH_FORMAT};

/// ParticleSystemRenderer.maxParticleSize.
pub const MAX_PARTICLE_SIZE: f32 = 0.08;
/// Floats a disc vertex (position, colour) and a puff (centre, size, rotation).
pub const DISC_STRIDE: usize = 6;
pub const PUFF_STRIDE: usize = 5;

/// CreateMaterials' miasma tint and glow (src/world/oceanHoles.js MIASMA_COLOR, MIASMA_EMISSION).
pub const MIASMA_COLOR: [f32; 4] = [0.04, 0.005, 0.08, 0.72];
pub const MIASMA_EMISSION: [f32; 3] = [0.25, 0.02, 0.38];

/// One puff of the miasma, in the scene: its centre, its size now and its turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff {
    pub centre: [f32; 3],
    pub size: f32,
    pub rot: f32,
}

/// The frame's pits: the discs drawn with the opaque world and those drawn after the sea's top (DISC_STRIDE floats a
/// vertex, triangles), and the puffs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HolesFrame {
    pub early: Vec<f32>,
    pub late: Vec<f32>,
    pub puffs: Vec<Puff>,
}

pub const OCEAN_HOLES_WGSL: &str = r#"
struct DiscOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) color: vec3<f32>,
  @location(1) world: vec3<f32>,
};

@vertex
fn vs_disc(@location(0) p: vec3<f32>, @location(1) c: vec3<f32>) -> DiscOut {
  var o: DiscOut;
  o.color = c; o.world = p;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

@fragment
fn fs_disc(v: DiscOut) -> @location(0) vec4<f32> {
  return vec4<f32>(mix(frame.fog_color.rgb, v.color, fog_factor_at(v.world)), 1.0);
}

struct PuffOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) world: vec3<f32>,
  @location(2) normal: vec3<f32>,
};

const MIASMA_COLOR: vec4<f32> = vec4<f32>(0.04, 0.005, 0.08, 0.72);
const MIASMA_EMISSION: vec3<f32> = vec3<f32>(0.25, 0.02, 0.38);

@vertex
fn vs_puff(@builtin(vertex_index) vi: u32, @location(0) centre: vec3<f32>, @location(1) size_rot: vec2<f32>) -> PuffOut {
  var corners = array<vec2<f32>, 6>(
    vec2<f32>(-0.5, -0.5), vec2<f32>(0.5, -0.5), vec2<f32>(0.5, 0.5),
    vec2<f32>(-0.5, -0.5), vec2<f32>(0.5, 0.5), vec2<f32>(-0.5, 0.5));
  let corner = corners[vi];
  let d = max(length(centre - frame.cam_pos.xyz), 1e-3);
  // maxParticleSize x 2 / cot(fov/2): the largest world size per unit of distance
  let size = min(size_rot.x, 0.08 * 2.0 / frame.proj[1][1] * d);
  let c = cos(size_rot.y);
  let s = sin(size_rot.y);
  let k = vec2<f32>(c * corner.x - s * corner.y, s * corner.x + c * corner.y) * size;
  let w = centre + frame.bb_right.xyz * k.x + frame.bb_up.xyz * k.y;
  var o: PuffOut;
  o.world = w;
  o.normal = normalize(frame.cam_pos.xyz - centre);
  o.uv = corner + 0.5;
  o.pos = frame.proj * frame.view * vec4<f32>(w, 1.0);
  return o;
}

@fragment
fn fs_puff(v: PuffOut) -> @location(0) vec4<f32> {
  // CreateMiasmaTexture: a squared radial falloff rippled by 0.85 + 0.15 sin(9x + 7y)
  let q = v.uv * 2.0 - 1.0;
  let fall = clamp(1.0 - length(q), 0.0, 1.0);
  let puff = clamp(fall * fall * (0.85 + 0.15 * sin(q.x * 9.0 + q.y * 7.0)), 0.0, 1.0);
  let a = puff * MIASMA_COLOR.a;
  let sun = frame.sun_color.rgb * frame.light_dir.w * max(dot(normalize(v.normal), frame.light_dir.xyz), 0.0);
  let lit = MIASMA_COLOR.rgb * (frame.ambient.rgb + sun) + MIASMA_EMISSION;
  return vec4<f32>(mix(frame.fog_color.rgb, lit, fog_factor_at(v.world)), a);
}
"#;

pub struct OceanHolesPass {
    disc: wgpu::RenderPipeline,
    puff: wgpu::RenderPipeline,
    early: Option<(wgpu::Buffer, u32)>,
    late: Option<(wgpu::Buffer, u32)>,
    puffs: Option<(wgpu::Buffer, u32)>,
}

impl OceanHolesPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let module = shader(device, "ocean holes", OCEAN_HOLES_WGSL);
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ocean holes"),
            bind_group_layouts: &[Some(frame_layout)],
            immediate_size: 0,
        });
        let at = |format, offset, loc| wgpu::VertexAttribute { format, offset, shader_location: loc };
        let disc_attrs = [at(wgpu::VertexFormat::Float32x3, 0, 0), at(wgpu::VertexFormat::Float32x3, 12, 1)];
        let puff_attrs = [at(wgpu::VertexFormat::Float32x3, 0, 0), at(wgpu::VertexFormat::Float32x2, 12, 1)];
        let make =
            |vs: &str, fs: &str, layout: wgpu::VertexBufferLayout, blend: Option<wgpu::BlendState>, write: bool| {
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("ocean holes"),
                    layout: Some(&pl),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some(vs),
                        compilation_options: Default::default(),
                        buffers: &[Some(layout)],
                    },
                    primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
                    depth_stencil: Some(wgpu::DepthStencilState {
                        format: DEPTH_FORMAT,
                        depth_write_enabled: Some(write),
                        depth_compare: Some(wgpu::CompareFunction::LessEqual),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: Default::default(),
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some(fs),
                        compilation_options: Default::default(),
                        targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
            };
        let disc = make(
            "vs_disc",
            "fs_disc",
            wgpu::VertexBufferLayout {
                array_stride: (DISC_STRIDE * 4) as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &disc_attrs,
            },
            None,
            true,
        );
        let puff = make(
            "vs_puff",
            "fs_puff",
            wgpu::VertexBufferLayout {
                array_stride: (PUFF_STRIDE * 4) as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &puff_attrs,
            },
            Some(wgpu::BlendState::ALPHA_BLENDING),
            false,
        );
        OceanHolesPass { disc, puff, early: None, late: None, puffs: None }
    }

    /// The frame's pits. Answers the puffs drawn.
    pub fn set(&mut self, device: &wgpu::Device, f: &HolesFrame) -> usize {
        let up = |v: &[f32], stride: usize| {
            (!v.is_empty()).then(|| {
                (buffer(device, bytemuck::cast_slice(v), wgpu::BufferUsages::VERTEX), (v.len() / stride) as u32)
            })
        };
        let puffs: Vec<f32> =
            f.puffs.iter().flat_map(|p| [p.centre[0], p.centre[1], p.centre[2], p.size, p.rot]).collect();
        (self.early, self.late, self.puffs) =
            (up(&f.early, DISC_STRIDE), up(&f.late, DISC_STRIDE), up(&puffs, PUFF_STRIDE));
        f.puffs.len()
    }

    /// The pit's black and the surface's underside, with the opaque world.
    pub fn draw_early(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some((b, n)) = &self.early {
            pass.set_pipeline(&self.disc);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..*n, 0..1);
        }
    }

    /// The surface's core and then the miasma, after the sea's top.
    pub fn draw_late(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some((b, n)) = &self.late {
            pass.set_pipeline(&self.disc);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..*n, 0..1);
        }
        if let Some((b, n)) = &self.puffs {
            pass.set_pipeline(&self.puff);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..6, 0..*n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wgsl_validates() {
        let src = [include_str!("shaders/frame.wgsl"), include_str!("shaders/fog.wgsl"), OCEAN_HOLES_WGSL].join("\n");
        let module = wgpu::naga::front::wgsl::parse_str(&src).expect("ocean holes parses");
        wgpu::naga::valid::Validator::new(Default::default(), Default::default())
            .validate(&module)
            .expect("ocean holes validates");
    }
}
