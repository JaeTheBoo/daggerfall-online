//! The Elite Spire's look (`src/render/eliteGates/` and `src/render/superDungeon/sdHalo.js`): the passes that
//! `src/scenes/eliteGates/egLookDraw.js` holds for a breach, each a foreign pass with its own pipeline and buffers.
//!
//! - [`sky`]: THE SKY - the band's realm painted into an octahedral map a quadrant a frame, fetched at the far plane;
//! - [`mist`]: THE MIST - the surges' sheets and the Cairn's sheets under the rims;
//! - [`motes`]: THE AIR - the band's motes about the hall the eye stands in;
//! - [`halo`]: the classic set's bloom on the lamps' fixtures and the beams' feet;
//! - [`lines`]: THE LINES - the edge line, the tracks, the Gust's streamers and the trail;
//! - [`lights`]: THE LIGHTS - beams, pillars, rings and glyphs, added over the lines.
//!
//! Every pass draws into the world pass after the host has set the frame's bind group (group 0, `frame.wgsl`): its
//! projection, view, eye and fog are the frame's. A pass's own uniforms are its group 1. None is wired into
//! [`crate::Renderer`] yet: dfo-hosts' `eg_look_draw` holds them, the app calls their `draw` in the JS's order.
//!
//! Departures, the same in every pass: the fog is the frame's (the JS hands each pass the renderer's own fog, so it is
//! the same numbers); the dither's rows run from the top (wgpu's pixel rows), GL's from the bottom.

pub mod halo;
pub mod lights;
pub mod lines;
pub mod mist;
pub mod motes;
pub mod sky;

use crate::renderer::shader;

/// src/world/eliteGates/egLook.js EG_FOG_FLOOR: the visibility a line or a light keeps within `within` metres, eased out
/// over `ease` more: floor, within, ease.
pub const EG_FOG_FLOOR: [f32; 3] = [0.85, 30.0, 4.0];

/// `blendFuncSeparate(ONE, ONE_MINUS_SRC_ALPHA, ZERO, ONE)`: premultiplied over, the target's alpha kept.
pub(crate) const PREMUL: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
};

/// `blendFunc(ONE, ONE)`: light added onto the frame.
pub(crate) const ADD: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
};

/// A pass's module: frame.wgsl, fog.wgsl, the shared helpers (`eg_common.wgsl`), then its own body.
pub(crate) fn eg_shader(device: &wgpu::Device, label: &str, body: &str) -> wgpu::ShaderModule {
    shader(device, label, &[include_str!("../shaders/eg_common.wgsl"), body].join("\n"))
}

/// A vertex buffer of `bytes` room that is written each frame.
pub(crate) fn dyn_vertices(device: &wgpu::Device, bytes: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: bytes.max(16),
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// A JS number as a WGSL float literal (`1.0`, not `1`).
pub(crate) fn wf(v: f64) -> String {
    let s = format!("{v}");
    if s.contains('.') || s.contains('e') || s.contains("inf") || s.contains("NaN") {
        s
    } else {
        format!("{s}.0")
    }
}

/// `toFixed(4)` vec3 literal, as the JS's painters write their colours.
pub(crate) fn v3(c: [f64; 3]) -> String {
    format!("vec3<f32>({:.4}, {:.4}, {:.4})", c[0], c[1], c[2])
}

#[cfg(test)]
pub(crate) mod harness {
    //! An offscreen frame for the passes' GPU checks: the frame's bind group made from a camera, a target and depth
    //! cleared, one closure that draws.

    use crate::camera::Camera;
    use crate::gpu::{Gpu, OFFSCREEN_FORMAT};
    use crate::renderer::{uniform_group, uniform_layout, DEPTH_FORMAT};

    pub fn gpu() -> Option<Gpu> {
        match Gpu::headless() {
            Ok(g) => Some(g),
            Err(e) if std::env::var_os("DFO_REQUIRE_GPU").is_some() => panic!("{e}"),
            Err(e) => {
                eprintln!("skip: {e}");
                None
            }
        }
    }

    pub struct Frame {
        pub layout: wgpu::BindGroupLayout,
        pub group: wgpu::BindGroup,
    }

    /// frame.wgsl's Frame for `cam`, no fog unless `exp_fog` (density) and its colour: proj, view, then 17 vec4s
    /// (cam_pos first, fog_color + density at 8, the mode at 9), then the 32 light vec4s and the 2 haze vec4s.
    pub fn frame(g: &Gpu, cam: &Camera, exp_fog: Option<(f32, [f32; 3])>) -> Frame {
        let mut f = vec![0f32; 16 + 16 + 17 * 4 + 32 * 4 + 2 * 4];
        f[..16].copy_from_slice(&cam.proj());
        f[16..32].copy_from_slice(&cam.view());
        f[32..35].copy_from_slice(&cam.eye);
        f[35] = 1.0;
        if let Some((d, c)) = exp_fog {
            f[32 + 8 * 4..32 + 8 * 4 + 3].copy_from_slice(&c);
            f[32 + 8 * 4 + 3] = d;
            f[32 + 9 * 4] = 2.0;
        }
        let layout = uniform_layout(&g.device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let (_, group) = uniform_group(&g.device, &layout, bytemuck::cast_slice(&f));
        Frame { layout, group }
    }

    /// Clear to `clear`, run `draw` inside one pass over depth cleared to 1, read back RGBA8 rows top-down.
    pub fn shot(
        g: &Gpu,
        w: u32,
        h: u32,
        clear: [f64; 3],
        frame: &Frame,
        draw: impl FnOnce(&mut wgpu::RenderPass<'_>),
    ) -> Vec<u8> {
        let d = &g.device;
        let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let mk = |format, usage| {
            d.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        let tex = mk(OFFSCREEN_FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        let depth = mk(DEPTH_FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT);
        let (view, dview) = (tex.create_view(&Default::default()), depth.create_view(&Default::default()));
        let mut enc = d.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: clear[0], g: clear[1], b: clear[2], a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &dview,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &frame.group, &[]);
            draw(&mut pass);
        }
        let row = w * 4;
        let padded = row.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buf = d.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (padded * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        enc.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(h) },
            },
            size,
        );
        g.queue.submit([enc.finish()]);
        let slice = buf.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.expect("readback map"));
        d.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).expect("poll");
        let data = slice.get_mapped_range().expect("range");
        let mut out = Vec::with_capacity((row * h) as usize);
        for r in 0..h {
            let at = (r * padded) as usize;
            out.extend_from_slice(&data[at..at + row as usize]);
        }
        out
    }

    /// The pixel at (x, y), rgb.
    pub fn px(img: &[u8], w: u32, x: u32, y: u32) -> [u8; 3] {
        let i = ((y * w + x) * 4) as usize;
        [img[i], img[i + 1], img[i + 2]]
    }

    /// The image's brightest channel sum (anything drawn on black shows here).
    pub fn lit(img: &[u8]) -> u64 {
        img.chunks(4).map(|p| u64::from(p[0]) + u64::from(p[1]) + u64::from(p[2])).sum()
    }

    /// A camera at the origin looking down +z (yaw 0), level.
    pub fn cam() -> Camera {
        let mut c = Camera::new(1.0);
        c.eye = [0.0, 0.0, 0.0];
        c.yaw = 0.0;
        c.pitch = 0.0;
        c
    }
}
