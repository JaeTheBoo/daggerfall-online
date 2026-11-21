//! The film's sky pass (`src/ui/intro/introShaders.js` SKY and the parts of COMMON it reads), ported to WGSL (`intro_sky.wgsl`)
//! with its own wgpu pipeline: one full-screen triangle, tone-mapped as the JS's sky pass writes it. The film's other
//! passes (continent, ocean, ground, landmarks, houses, trees, birds, cloud deck, post) are not ported; nor is the
//! bloom and grade the post pass lays over this one.

use dfo_render::{wgpu, Gpu};

use crate::intro_cue::{intro_atmosphere_at, Camera};

/// The WGSL source.
pub const SKY_WGSL: &str = include_str!("intro_sky.wgsl");

/// The view's rotation as the JS's `basis` holds it (`lookAt` from the origin toward `aim - eye`, up +y): right, up,
/// forward.
pub fn sky_basis(eye: [f64; 3], aim: [f64; 3]) -> [[f64; 3]; 3] {
    let norm = |v: [f64; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if l == 0.0 {
            [0.0; 3]
        } else {
            [v[0] / l, v[1] / l, v[2] / l]
        }
    };
    let cross =
        |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let fwd = norm([aim[0] - eye[0], aim[1] - eye[1], aim[2] - eye[2]]);
    let z = [-fwd[0], -fwd[1], -fwd[2]];
    let x = norm(cross([0.0, 1.0, 0.0], z));
    let y = cross(z, x);
    [x, y, fwd]
}

/// The sky's uniforms at a film time, packed as `intro_sky.wgsl`'s `Sky` (seven vec4s).
pub fn sky_uniforms(cam: &Camera, time: f64, width: f64, height: f64, reduced_motion: bool) -> [f32; 28] {
    let a = intro_atmosphere_at(time);
    let clock = if reduced_motion { 0.0 } else { time };
    let aspect = width / height;
    let half = (cam.fov / 2.0).tan();
    let b = sky_basis(cam.eye, cam.aim);
    let v = [
        a.sun[0],
        a.sun[1],
        a.sun[2],
        a.night,
        a.sun_col[0],
        a.sun_col[1],
        a.sun_col[2],
        clock,
        a.sky_amb[0],
        a.sky_amb[1],
        a.sky_amb[2],
        a.cirrus,
        width,
        height,
        half * aspect,
        half,
        b[0][0],
        b[0][1],
        b[0][2],
        0.0,
        b[1][0],
        b[1][1],
        b[1][2],
        0.0,
        b[2][0],
        b[2][1],
        b[2][2],
        0.0,
    ];
    v.map(|x| x as f32)
}

/// The sky pass's pipeline.
pub struct IntroSky {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}

impl IntroSky {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> IntroSky {
        let device = &gpu.device;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("intro sky"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("intro sky"),
            source: wgpu::ShaderSource::Wgsl(SKY_WGSL.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("intro sky"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("intro sky"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        IntroSky { pipeline, layout }
    }

    /// Draws the sky over the whole of `target` with `uniforms` (`sky_uniforms`).
    pub fn draw(&self, gpu: &Gpu, target: &wgpu::TextureView, uniforms: &[f32; 28]) {
        let bytes: Vec<u8> = uniforms.iter().flat_map(|f| f.to_le_bytes()).collect();
        let buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("intro sky"),
            size: bytes.len() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        gpu.queue.write_buffer(&buf, 0, &bytes);
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("intro sky"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() }],
        });
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("intro sky"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basis_looks_down_the_aim() {
        let b = sky_basis([0.0, 0.0, 0.0], [0.0, 0.0, -10.0]);
        assert_eq!(b[2], [0.0, 0.0, -1.0]);
        assert_eq!(b[0], [1.0, 0.0, 0.0]);
        assert_eq!(b[1], [0.0, 1.0, 0.0]);
    }

    #[test]
    fn uniforms_pack_the_atmosphere() {
        let cam = Camera { eye: [0.0, 100.0, 0.0], aim: [0.0, 100.0, -1.0], fov: std::f64::consts::FRAC_PI_2 };
        let u = sky_uniforms(&cam, 12.0, 960.0, 600.0, false);
        let a = intro_atmosphere_at(12.0);
        assert_eq!(u[1], a.sun[1] as f32);
        assert_eq!(u[7], 12.0);
        assert_eq!(&u[12..14], &[960.0, 600.0]);
        assert!((u[15] - 1.0).abs() < 1e-6 && (u[14] - 1.6).abs() < 1e-6);
        assert_eq!(sky_uniforms(&cam, 12.0, 960.0, 600.0, true)[7], 0.0);
    }
}
