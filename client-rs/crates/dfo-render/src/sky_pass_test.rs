//! Test frame for the foreign passes drawn after the world (`starfall`, `rocket`): a 64x64 offscreen target cleared
//! black, depth cleared to 1, the frame's group 0 filled from `Camera::new(1.0)` (eye at the origin, looking down +z),
//! no fog, plain light.

use crate::camera::Camera;
use crate::gpu::{Gpu, OFFSCREEN_FORMAT};
use crate::renderer::{uniform_group, uniform_layout, DEPTH_FORMAT};

pub(crate) const W: u32 = 64;

pub(crate) fn gpu() -> Option<Gpu> {
    match Gpu::headless() {
        Ok(g) => Some(g),
        Err(e) if std::env::var_os("DFO_REQUIRE_GPU").is_some() => panic!("{e}"),
        Err(e) => {
            eprintln!("skip: {e}");
            None
        }
    }
}

pub(crate) fn px(img: &[u8], x: u32, y: u32) -> [u8; 3] {
    let i = ((y * W + x) * 4) as usize;
    [img[i], img[i + 1], img[i + 2]]
}

/// Pixels that are not the black clear.
pub(crate) fn lit(img: &[u8]) -> usize {
    img.chunks(4).filter(|p| p[0] > 8 || p[1] > 8 || p[2] > 8).count()
}

/// frame.wgsl's Frame from a camera: proj, view, cam_pos, light_dir (sun 1), white ambient, fog off.
fn frame_block(cam: &Camera) -> Vec<f32> {
    let mut f = Vec::with_capacity(236);
    f.extend_from_slice(&cam.proj());
    f.extend_from_slice(&cam.view());
    let mut v = [[0.0f32; 4]; 17];
    v[0] = [cam.eye[0], cam.eye[1], cam.eye[2], 1.0];
    v[1] = [0.0, 1.0, 0.0, 1.0];
    v[5] = [0.5, 0.5, 0.5, 0.0];
    for row in v {
        f.extend_from_slice(&row);
    }
    f.resize(236, 0.0); // through the jungle haze (frame.wgsl), 944 bytes
    f
}

/// Build a pass against a frame layout, draw it once with `draw`, and read the frame back (RGBA8, top-down).
pub(crate) fn offscreen<P>(
    g: &Gpu,
    build: impl FnOnce(&wgpu::Device, wgpu::TextureFormat, &wgpu::BindGroupLayout) -> P,
    draw: impl FnOnce(&P, &mut wgpu::RenderPass<'_>),
) -> Vec<u8> {
    let device = &g.device;
    let frame_layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
    let p = build(device, OFFSCREEN_FORMAT, &frame_layout);
    let (_buf, frame_bg) = uniform_group(device, &frame_layout, bytemuck::cast_slice(&frame_block(&Camera::new(1.0))));
    let size = wgpu::Extent3d { width: W, height: W, depth_or_array_layers: 1 };
    let target = |format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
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
    let color = target(OFFSCREEN_FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
    let depth = target(DEPTH_FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT);
    let (cv, dv) = (color.create_view(&Default::default()), depth.create_view(&Default::default()));
    let mut enc = device.create_command_encoder(&Default::default());
    {
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &cv,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &dv,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &frame_bg, &[]);
        draw(&p, &mut pass);
    }
    let row = W * 4;
    let padded = row.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (padded * W) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    enc.copy_texture_to_buffer(
        color.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(W) },
        },
        size,
    );
    g.queue.submit([enc.finish()]);
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |r| r.expect("readback map"));
    device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).expect("device poll");
    let data = slice.get_mapped_range().expect("readback range");
    (0..W).flat_map(|r| data[(r * padded) as usize..(r * padded + row) as usize].to_vec()).collect()
}
