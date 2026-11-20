//! Port of src/render/ghostfenceGlow.js, its draw: the Ghostfence's curtain shimmering between the pylons and a halo
//! about each orb, light added (ONE, ONE), no depth written, LEQUAL, no culling. The meshes and the ground they stand
//! on are dfo-hosts `land::ghostfence_glow`'s (glowMeshes, fenceGround); this pass takes them as vertex data.
//! Each lens (the world's near and the far ring's own past the world's far plane) is one [`GlowLens`]; the caller
//! draws the far one with its viewport's depth range at 1..1, as the JS's depthRange(1, 1).
// shortcut: the far ring and the volcano's fire (src/render/farRing.js, redMountainFire.js) are not ported, so the
// cone's profile and crown come in as data and no host draws this yet; wire it with the far ring.

use crate::renderer::{buffer, shader, uniform_group, uniform_layout, DEPTH_FORMAT};

/// GLOW: its colour, how bright the curtain and a halo burn at night, the share a full day leaves, a halo's radius,
/// the least it is drawn at (px), the least share it keeps drawn wider, the fades (m), the motion's period (s), how far
/// it is drawn at all and the depth under the cone a point may lie unhidden.
pub const GLOW_GHOST: [f32; 3] = [0.5, 1.0, 0.82];
pub const GLOW_CURTAIN: f32 = 0.55;
pub const GLOW_HALO: f32 = 1.4;
pub const GLOW_DAY: f32 = 0.3;
pub const GLOW_HALO_R: f32 = 3.2;
pub const GLOW_HALO_PX: f32 = 2.5;
pub const GLOW_HALO_FLOOR: f32 = 0.3;
pub const GLOW_FADE: [f64; 3] = [4000.0, 12000.0, 45000.0];
pub const GLOW_PERIOD: f64 = 40.0;
pub const GLOW_REACH: f64 = 60000.0;
pub const GLOW_MARGIN: f64 = 250.0;
/// redMountainFire.js FIRE.profile and FIRE.crown: the cone's tables' lengths.
pub const FIRE_PROFILE: usize = 128;
pub const FIRE_CROWN: usize = 64;
/// redMountainFire.js NO_DEPTH: an empty box (the far draw's).
pub const NO_DEPTH: [f32; 4] = [1.0, 1.0, -1.0, -1.0];

/// `?fenceglow=off`: the fence's glow not drawn (its pylons stand).
pub fn fence_glow_disabled(search: &str) -> bool {
    ["?fenceglow=off", "&fenceglow=off"].iter().any(|k| {
        search
            .match_indices(k)
            .any(|(i, _)| search[i + k.len()..].chars().next().is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_')))
    })
}

/// The glow's phase 0..1 at `seconds` (GLOW_PERIOD's wrap, negative times too).
pub fn glow_phase(seconds: f64) -> f64 {
    ((seconds % GLOW_PERIOD) + GLOW_PERIOD) % GLOW_PERIOD / GLOW_PERIOD
}

/// A pixel's angle (radians) at the vertical field `fov_y` over a buffer `height` px tall.
pub fn glow_pixel_angle(fov_y: f64, height: f64) -> f64 {
    2.0 * (fov_y / 2.0).tan() / height.max(1.0)
}

/// What one lens draws with (setFireCommon's and the glow's own uniforms). Column-major `vp`.
#[derive(Clone, Debug)]
pub struct GlowLens {
    pub vp: [f32; 16],
    pub origin: [f32; 3],
    /// The middle ring's ease: its band's start and end (m) and whether to ease, and where from.
    pub morph: [f32; 3],
    pub morph_from: [f32; 3],
    pub eye: [f32; 3],
    /// The view's right and up (view[0], view[4], view[8] and view[1], view[5], view[9]).
    pub right: [f32; 3],
    pub up: [f32; 3],
    /// The cone in the scene (x, z, the land's level), None where nothing hides.
    pub cone: Option<[f32; 3]>,
    pub depth: [f32; 4],
    pub fog_color: [f32; 3],
    /// The world fog's start and end, the ring's rim ramp's start and end.
    pub haze: [f32; 4],
    /// The ring's haze hold, its origin's height, the streamed grid's edge (m out).
    pub hold: [f32; 3],
    pub fog_law: [f32; 2],
    pub haze_from: [f32; 3],
    pub phase: f32,
    pub light: f32,
    pub px: f32,
    /// The far draw's split (the world's far plane), 0 in the near draw.
    pub split: f32,
    pub profile: [f32; FIRE_PROFILE],
    pub crown: [f32; FIRE_CROWN],
}

/// The lens's uniform block, as `shaders/ghostfence_glow.wgsl` Glow lays it.
pub fn glow_block(l: &GlowLens) -> Vec<f32> {
    let mut b = Vec::with_capacity(66 * 4);
    b.extend_from_slice(&l.vp);
    let v4 = |b: &mut Vec<f32>, v: &[f32], w: f32| {
        b.extend_from_slice(v);
        b.extend(std::iter::repeat_n(0.0, 3 - v.len().min(3)));
        b.push(w);
    };
    v4(&mut b, &l.origin, 0.0);
    v4(&mut b, &l.morph, 0.0);
    v4(&mut b, &l.morph_from, 0.0);
    v4(&mut b, &l.eye, 0.0);
    v4(&mut b, &l.right, 0.0);
    v4(&mut b, &l.up, 0.0);
    v4(&mut b, &l.cone.unwrap_or([0.0; 3]), if l.cone.is_some() { 1.0 } else { 0.0 });
    b.extend_from_slice(&l.depth);
    v4(&mut b, &l.fog_color, 0.0);
    b.extend_from_slice(&l.haze);
    v4(&mut b, &l.hold, 0.0);
    b.extend_from_slice(&[l.fog_law[0], l.fog_law[1], 0.0, 0.0]);
    v4(&mut b, &l.haze_from, 0.0);
    b.extend_from_slice(&[l.phase, l.light.clamp(0.0, 1.0), l.px, l.split]);
    b.extend_from_slice(&l.profile);
    b.extend_from_slice(&l.crown);
    b
}

/// A mesh handed to [`GhostfenceGlowPass::set_mesh`]: [curtain, halo] and their feet [curtain, halo].
pub type GlowMesh<'a> = ([&'a [f32]; 2], [&'a [f32]; 2]);

/// The glow's two programs and its meshes on the GPU.
pub struct GhostfenceGlowPass {
    layout: wgpu::BindGroupLayout,
    curtain: wgpu::RenderPipeline,
    halo: wgpu::RenderPipeline,
    mesh: Option<[(wgpu::Buffer, wgpu::Buffer, u32); 2]>,
    lenses: Vec<wgpu::BindGroup>,
    /// The lenses drawn this frame.
    pub drawn: std::cell::Cell<usize>,
}

impl GhostfenceGlowPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let module = shader(device, "ghostfence glow", include_str!("shaders/ghostfence_glow.wgsl"));
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ghostfence glow"),
            bind_group_layouts: &[Some(frame_layout), Some(&layout)],
            immediate_size: 0,
        });
        let one = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let foot = wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 };
        let make = |vs: &str, fs: &str, corner: &[wgpu::VertexAttribute], stride: u64, foot_at: u32| {
            let foot = [wgpu::VertexAttribute { shader_location: foot_at, ..foot }];
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(vs),
                layout: Some(&pl),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: &[
                        Some(wgpu::VertexBufferLayout {
                            array_stride: stride,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: corner,
                        }),
                        Some(wgpu::VertexBufferLayout {
                            array_stride: 12,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: &foot,
                        }),
                    ],
                },
                primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState { color: one, alpha: one }),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let corner = [wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 0 }];
        let curtain = make("vs_curtain", "fs_curtain", &corner, 16, 1);
        let halo_corner =
            [corner[0], wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32, offset: 16, shader_location: 1 }];
        let halo = make("vs_halo", "fs_halo", &halo_corner, 20, 2);
        GhostfenceGlowPass { layout, curtain, halo, mesh: None, lenses: Vec::new(), drawn: Default::default() }
    }

    /// The meshes (glowMeshes' curtain and halo, 4 and 5 floats a vertex) and their feet (3 floats a vertex,
    /// fenceGround's fine, coarse and kind laid by `glow_feet`); None takes the glow down.
    pub fn set_mesh(&mut self, device: &wgpu::Device, mesh: Option<GlowMesh>) {
        self.mesh = mesh.map(|([curtain, halo], [curtain_foot, halo_foot])| {
            let vb = |v: &[f32]| buffer(device, bytemuck::cast_slice(v), wgpu::BufferUsages::VERTEX);
            [
                (vb(curtain), vb(curtain_foot), (curtain_foot.len() / 3) as u32),
                (vb(halo), vb(halo_foot), (halo_foot.len() / 3) as u32),
            ]
        });
    }

    /// This frame's lenses (the far one first, as the JS draws it); none draws nothing.
    pub fn set_lenses(&mut self, device: &wgpu::Device, lenses: &[GlowLens]) {
        self.drawn.set(0);
        self.lenses = lenses
            .iter()
            .map(|l| uniform_group(device, &self.layout, bytemuck::cast_slice(&glow_block(l))).1)
            .collect();
    }

    /// Draws lens `k` (the caller sets the far lens's viewport depth range first).
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, k: usize) {
        let (Some(mesh), Some(group)) = (&self.mesh, self.lenses.get(k)) else { return };
        for (pipe, (corner, foot, n)) in [&self.curtain, &self.halo].into_iter().zip(mesh) {
            if *n == 0 {
                continue;
            }
            pass.set_pipeline(pipe);
            pass.set_bind_group(1, group, &[]);
            pass.set_vertex_buffer(0, corner.slice(..));
            pass.set_vertex_buffer(1, foot.slice(..));
            pass.draw(0..*n, 0..1);
        }
        self.drawn.set(self.drawn.get() + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dials_match_js() {
        // node: [0, 39.5, 40, -1, 125].map(s => ((((s % 40) + 40) % 40) / 40))
        let want = [0.0, 0.9875, 0.0, 0.975, 0.125];
        for (s, w) in [0.0, 39.5, 40.0, -1.0, 125.0].iter().zip(want) {
            assert_eq!(glow_phase(*s), w);
        }
        assert!(fence_glow_disabled("?a=1&fenceglow=off"));
        assert!(fence_glow_disabled("?fenceglow=off&x"));
        assert!(!fence_glow_disabled("?fenceglow=offx"));
        assert!(!fence_glow_disabled("?xfenceglow=off"));
        assert_eq!(glow_block(&lens()).len(), 66 * 4);
    }

    pub(crate) fn lens() -> GlowLens {
        GlowLens {
            vp: [0.0; 16],
            origin: [0.0; 3],
            morph: [0.0; 3],
            morph_from: [0.0; 3],
            eye: [0.0; 3],
            right: [1.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            cone: None,
            depth: NO_DEPTH,
            fog_color: [0.0; 3],
            haze: [1e6, 2e6, 1e6, 2e6],
            hold: [1.0, 0.0, 0.0],
            fog_law: [0.0; 2],
            haze_from: [0.0; 3],
            phase: 0.0,
            light: 0.0,
            px: 0.001,
            split: 0.0,
            profile: [0.0; FIRE_PROFILE],
            crown: [1.0; FIRE_CROWN],
        }
    }
}
