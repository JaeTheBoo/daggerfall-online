//! THE LIGHTS (`src/render/eliteGates/egLightPass.js` EgLightPass): what src/world/eliteGates/egLights.js egSpireLights says
//! stands - the door's beam and the Redoubt's beacon, the pings' and recalls' pillars, the closing's ring and the
//! witness's marks, the glyphs over them - every vertex written on the CPU a frame, light added over the lines.

use super::{dyn_vertices, eg_shader, EG_FOG_FLOOR, PREMUL};
use crate::camera::Mat4;
use crate::renderer::{pipeline, uniform_group, uniform_layout, PipeDesc};
use crate::Gpu;

/// Floats a vertex: position xyz, (across, along), (kind, glyph or ring's lit arc), colour at its strength.
pub const EG_LIGHT_FLOATS: usize = 10;
/// The sides of a ring.
pub const EG_RING_SIDES: usize = 32;
/// src/world/eliteGates/egLights.js EG_LIGHTS_MAX.
pub const EG_LIGHTS_MAX: usize = 48;
/// The kept buffer's room (vertices): every light a ring's worth.
pub const EG_LIGHT_VERTS_MAX: usize = EG_LIGHTS_MAX * EG_RING_SIDES * 6;
/// EG_DOOR_BEAM.fog: the fog a beam keeps at any range.
pub const EG_DOOR_BEAM_FOG: f32 = 0.6;
/// EG_CLOSING_RING.spent: how lit a ring's spent arc stays.
pub const EG_CLOSING_RING_SPENT: f32 = 0.25;

/// EG_LIGHT_KIND.
pub mod kind {
    pub const BEAM: u8 = 0;
    pub const PILLAR: u8 = 1;
    pub const RING: u8 = 2;
    pub const GLYPH: u8 = 3;
}

/// One light of egSpireLights' answer: its kind, where it stands (the scene's frame), its width, height, a ring's
/// radius, its glyph or lit arc (`f`), its colour and its strength.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EgLight {
    pub k: u8,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
    pub h: f32,
    pub r: f32,
    pub f: f32,
    pub c: [f32; 3],
    pub a: f32,
}

const QUAD: [[f32; 2]; 6] = [[-1.0, 0.0], [1.0, 0.0], [1.0, 1.0], [-1.0, 0.0], [1.0, 1.0], [-1.0, 1.0]];

/// egLightVertices: the lights as the pass's vertices, never past [`EG_LIGHT_VERTS_MAX`] - `eye` the camera, `right`
/// and `up` the view's own axes (a glyph faces the screen by them). A beam or a pillar faces the eye about its upright
/// axis; a ring lies flat.
pub fn eg_light_vertices(lights: &[EgLight], eye: [f32; 3], right: [f32; 3], up: [f32; 3]) -> Vec<f32> {
    let room = EG_LIGHT_VERTS_MAX;
    let mut out: Vec<f32> = Vec::new();
    let n = |out: &Vec<f32>| out.len() / EG_LIGHT_FLOATS;
    let put = |out: &mut Vec<f32>, p: [f32; 3], u: f32, v: f32, l: &EgLight, x2: f32| {
        out.extend_from_slice(&[p[0], p[1], p[2], u, v, f32::from(l.k), x2, l.c[0] * l.a, l.c[1] * l.a, l.c[2] * l.a]);
    };
    for l in lights {
        if l.a.is_nan() || l.a <= 0.0 {
            continue;
        }
        if l.k == kind::RING {
            if n(&out) + EG_RING_SIDES * 6 > room {
                break;
            }
            let (r0, r1) = ((l.r - l.w / 2.0).max(0.0), l.r + l.w / 2.0);
            for i in 0..EG_RING_SIDES {
                let tau = std::f64::consts::TAU;
                let a0 = (i as f64 / EG_RING_SIDES as f64) * tau;
                let a1 = ((i + 1) as f64 / EG_RING_SIDES as f64) * tau;
                for [s, e] in QUAD {
                    let ang = if e > 0.0 { a1 } else { a0 };
                    let r = f64::from(if s < 0.0 { r0 } else { r1 });
                    let p = [(f64::from(l.x) + ang.cos() * r) as f32, l.y, (f64::from(l.z) + ang.sin() * r) as f32];
                    put(&mut out, p, s, (i as f32 + e) / EG_RING_SIDES as f32, l, l.f);
                }
            }
            continue;
        }
        if n(&out) + 6 > room {
            break;
        }
        if l.k == kind::GLYPH {
            let h = l.w / 2.0;
            for [s, e] in QUAD {
                let v = e * 2.0 - 1.0;
                let p = [0, 1, 2].map(|k| [l.x, l.y, l.z][k] + (right[k] * s + up[k] * v) * h);
                put(&mut out, p, s, v, l, l.f);
            }
            continue;
        }
        if l.h.is_nan() || l.h <= 0.0 {
            continue;
        }
        // a column: faces the eye about its upright axis (its side square to the line from the eye in the ground's plane)
        let (mut dx, mut dz) = (eye[0] - l.x, eye[2] - l.z);
        let d = dx.hypot(dz);
        if d > 1e-4 {
            dx /= d;
            dz /= d;
        } else {
            (dx, dz) = (0.0, 1.0);
        }
        let (sx, sz) = (-dz * (l.w / 2.0), dx * (l.w / 2.0));
        for [s, e] in QUAD {
            put(&mut out, [l.x + sx * s, l.y + l.h * e, l.z + sz * s], s, e, l, 0.0);
        }
    }
    out
}

pub struct LightPass {
    pipeline: wgpu::RenderPipeline,
    vbuf: wgpu::Buffer,
    ubuf: wgpu::Buffer,
    group: wgpu::BindGroup,
    /// Vertices the last `set` laid.
    pub drawn: usize,
}

impl LightPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::FRAGMENT);
        let module = eg_shader(device, "eg lights", include_str!("../shaders/eg_lights.wgsl"));
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "eg lights",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: (EG_LIGHT_FLOATS * 4) as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32x2, 3 => Float32x3],
                })],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::Less,
                blend: Some(PREMUL),
            },
        );
        let (ubuf, group) = uniform_group(device, &layout, &[0u8; 32]);
        LightPass {
            pipeline,
            vbuf: dyn_vertices(device, (EG_LIGHT_VERTS_MAX * EG_LIGHT_FLOATS * 4) as u64),
            ubuf,
            group,
            drawn: 0,
        }
    }

    /// This frame's `lights`, `eye` the camera, `view` the frame's view (a glyph faces the screen by its rotation's
    /// rows), `seconds` any clock, `still` reduced motion. Answers whether anything will draw.
    pub fn set(
        &mut self,
        gpu: &Gpu,
        lights: &[EgLight],
        eye: [f32; 3],
        view: &Mat4,
        seconds: f64,
        still: bool,
    ) -> bool {
        let right = [view[0], view[4], view[8]];
        let up = [view[1], view[5], view[9]];
        let v = eg_light_vertices(lights, eye, right, up);
        self.drawn = v.len() / EG_LIGHT_FLOATS;
        if self.drawn == 0 {
            return false;
        }
        gpu.queue.write_buffer(&self.vbuf, 0, bytemuck::cast_slice(&v));
        let ff = EG_FOG_FLOOR;
        #[rustfmt::skip]
        let u: [f32; 8] = [
            (seconds % 60.0) as f32, if still { 1.0 } else { 0.0 }, EG_DOOR_BEAM_FOG, EG_CLOSING_RING_SPENT,
            ff[0], ff[1], ff[2], 0.0,
        ];
        gpu.queue.write_buffer(&self.ubuf, 0, bytemuck::cast_slice(&u));
        true
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.drawn == 0 {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(1, &self.group, &[]);
        pass.set_vertex_buffer(0, self.vbuf.slice(..));
        pass.draw(0..self.drawn as u32, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::super::harness::*;
    use super::*;

    fn beam() -> EgLight {
        EgLight {
            k: kind::BEAM,
            x: 0.0,
            y: -2.0,
            z: 6.0,
            w: 1.4,
            h: 48.0,
            c: [1.0, 0.8, 0.4],
            a: 1.0,
            ..Default::default()
        }
    }

    #[test]
    fn a_column_faces_the_eye_and_a_ring_is_its_sides_worth() {
        let v = eg_light_vertices(&[beam()], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert_eq!(v.len(), 6 * EG_LIGHT_FLOATS);
        // the eye straight down -z of it: its side runs along x, half its width each way
        assert!((v[0] + 0.7).abs() < 1e-6 && v[2] == 6.0, "{:?}", &v[..3]);
        let ring = EgLight { k: kind::RING, r: 2.0, w: 0.2, f: 0.5, a: 1.0, c: [1.0; 3], ..Default::default() };
        assert_eq!(
            eg_light_vertices(&[ring], [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]).len(),
            EG_RING_SIDES * 6 * 10
        );
        let dark = EgLight { a: 0.0, ..beam() };
        assert!(eg_light_vertices(&[dark], [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]).is_empty());
        let rings = vec![ring; EG_LIGHTS_MAX + 3];
        assert_eq!(
            eg_light_vertices(&rings, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]).len(),
            EG_LIGHT_VERTS_MAX * EG_LIGHT_FLOATS
        );
    }

    #[test]
    fn a_beam_ahead_lights_the_view() {
        let Some(g) = gpu() else { return };
        let c = cam();
        let f = frame(&g, &c, None);
        let mut p = LightPass::new(&g.device, crate::OFFSCREEN_FORMAT, &f.layout);
        assert!(p.set(&g, &[beam()], c.eye, &c.view(), 1.0, true));
        let img = shot(&g, 64, 64, [0.0; 3], &f, |pass| p.draw(pass));
        let mid = px(&img, 64, 32, 40);
        assert!(mid[0] > 100 && mid[0] > mid[2], "a warm core: {mid:?}");
        assert_eq!(px(&img, 64, 4, 40), [0, 0, 0], "nothing beside it");
    }
}
