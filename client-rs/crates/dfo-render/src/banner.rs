//! The banner pass (src/render/bannerPass.js): a guild's or a seat's banners, cloth quads hung from their top edge
//! that sway on the weather's wind. The hosts find where a banner hangs (dfo-hosts `banners`); the picture is the
//! holder's heraldry, uploaded as any texture under its own [`TexKey`].

use crate::renderer::{buffer, pipeline, shader, uniform_group, PipeDesc};
use crate::textures::{TexKey, TextureStore};

/// The cloth, metres: a man's height and a half, a third of it wide.
pub const BANNER_W_M: f32 = 0.9;
pub const BANNER_H_M: f32 = 2.7;
/// The quads down the cloth: enough that its swing bends rather than hinges.
pub const BANNER_ROWS: u32 = 8;
/// The most banners a frame draws.
pub const BANNERS_MAX: usize = 16;
/// Every rate is a whole number of cycles over this many seconds, so the sway never stutters as an f32 clock grows.
pub const BANNER_CLOCK_PERIOD: f64 = 120.0;
/// The swing's and the ripple's cycles a second.
pub const BANNER_SWING_HZ: f32 = 0.25;
pub const BANNER_RIPPLE_HZ: f32 = 0.75;

/// One banner to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Banner {
    /// The heraldry's picture (rows bottom-up, as every texture; its alpha under 0.5 is the swallowtail's cut).
    pub texture: TexKey,
    /// The top edge's middle, in the scene.
    pub top: [f32; 3],
    /// Along the cloth's width.
    pub right: [f32; 3],
    /// Its face, out from the wall it hangs on.
    pub out: [f32; 3],
    /// Its own sway phase, so two side by side do not swing as one.
    pub phase: f32,
}

/// bannerClock: any clock wrapped to the period (negative seconds too).
pub fn banner_clock(seconds: f64) -> f32 {
    (((seconds % BANNER_CLOCK_PERIOD) + BANNER_CLOCK_PERIOD) % BANNER_CLOCK_PERIOD) as f32
}

/// clothVertices: (across, down) pairs, two triangles a row.
pub fn cloth_vertices(rows: u32) -> Vec<f32> {
    let mut out = Vec::with_capacity(rows as usize * 12);
    for i in 0..rows {
        let (a, b) = (i as f32 / rows as f32, (i + 1) as f32 / rows as f32);
        for [u, v] in [[0.0, a], [1.0, a], [1.0, b], [0.0, a], [1.0, b], [0.0, b]] {
            out.extend_from_slice(&[u, v]);
        }
    }
    out
}

/// BANNER_VS on the CPU (keep it in step with banner.wgsl's vs_main): where the cloth's point (`u` across 0..1, `d` down 0..1) stands at `clock` (banner_clock's
/// seconds) in a `wind` of 0..1.
pub fn cloth_point(b: &Banner, u: f32, d: f32, clock: f32, wind: f32) -> [f32; 3] {
    use std::f32::consts::TAU;
    let wind = wind.clamp(0.0, 1.0);
    let swing = 0.5 + 0.5 * (clock * TAU * BANNER_SWING_HZ + b.phase + d * 1.6).sin();
    let ripple = 0.5 + 0.5 * (clock * TAU * BANNER_RIPPLE_HZ + b.phase * 2.0 + u * 5.0 + d * 3.0).sin();
    let out = d * d * BANNER_H_M * (0.04 + 0.16 * wind) * swing + d * (0.015 + 0.05 * wind) * ripple;
    let down = [0.0, d * BANNER_H_M, 0.0];
    [0, 1, 2].map(|k| b.top[k] + b.right[k] * (u - 0.5) * BANNER_W_M - down[k] + b.out[k] * out)
}

/// A finite banner: the JS skips one whose top is not a number.
fn usable(b: &Banner) -> bool {
    b.top.iter().chain(&b.right).chain(&b.out).all(|v| v.is_finite()) && b.phase.is_finite()
}

pub(crate) struct BannerPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    vbuf: wgpu::Buffer,
    count: u32,
    drawn: Vec<(wgpu::BindGroup, TexKey)>,
}

impl BannerPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        frame_layout: &wgpu::BindGroupLayout,
        textures: &TextureStore,
    ) -> Self {
        let layout = crate::renderer::uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let body = include_str!("shaders/banner.wgsl")
            .replace("BANNER_SWING_HZ", &format!("{BANNER_SWING_HZ:.2}"))
            .replace("BANNER_RIPPLE_HZ", &format!("{BANNER_RIPPLE_HZ:.2}"));
        let module = shader(device, "banner", &body);
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "banner",
                module: &module,
                layouts: &[frame_layout, &textures.layout, &layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 8,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                })],
                cull: None, // a banner is seen from either side
                depth_write: true,
                depth_compare: wgpu::CompareFunction::Less,
                blend: None,
            },
        );
        let verts = cloth_vertices(BANNER_ROWS);
        BannerPass {
            pipeline,
            layout,
            vbuf: buffer(device, bytemuck::cast_slice(&verts), wgpu::BufferUsages::VERTEX),
            count: verts.len() as u32 / 2,
            drawn: Vec::new(),
        }
    }

    pub(crate) fn set(&mut self, device: &wgpu::Device, banners: &[Banner], seconds: f64, wind: f32) {
        let clock = banner_clock(seconds);
        let wind = if wind.is_finite() { wind.clamp(0.0, 1.0) } else { 0.0 };
        // shortcut: a bind group per banner per call; at sixteen banners a frame it is cheap, pool it if a profile
        // says otherwise.
        self.drawn = banners
            .iter()
            .filter(|b| usable(b))
            .take(BANNERS_MAX)
            .map(|b| {
                #[rustfmt::skip]
                let block: [f32; 16] = [
                    b.top[0], b.top[1], b.top[2], b.phase,
                    b.right[0], b.right[1], b.right[2], 0.0,
                    b.out[0], b.out[1], b.out[2], 0.0,
                    clock, wind, BANNER_W_M, BANNER_H_M,
                ];
                (uniform_group(device, &self.layout, bytemuck::cast_slice(&block)).1, b.texture)
            })
            .collect();
    }

    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, textures: &TextureStore) {
        if self.drawn.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vbuf.slice(..));
        for (group, key) in &self.drawn {
            // A picture not uploaded yet is not drawn (the JS asks its painter again next frame).
            if !textures.contains(*key) {
                continue;
            }
            pass.set_bind_group(1, textures.get(*key), &[]);
            pass.set_bind_group(2, group, &[]);
            pass.draw(0..self.count, 0..1);
        }
    }

    pub(crate) fn clear(&mut self) {
        self.drawn.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_wraps_both_ways() {
        assert_eq!(banner_clock(125.5), 5.5);
        assert_eq!(banner_clock(-1.0), 119.0);
        assert_eq!(banner_clock(0.0), 0.0);
    }

    #[test]
    fn the_cloth_is_two_triangles_a_row_from_top_to_foot() {
        let v = cloth_vertices(BANNER_ROWS);
        assert_eq!(v.len(), BANNER_ROWS as usize * 12);
        assert_eq!(&v[..12], &[0.0, 0.0, 1.0, 0.0, 1.0, 0.125, 0.0, 0.0, 1.0, 0.125, 0.0, 0.125]);
        assert_eq!(v[v.len() - 1], 1.0);
    }

    #[test]
    fn the_top_stays_nailed_and_the_foot_swings_out_further_in_wind() {
        let b = Banner {
            texture: TexKey::new(0, 0, 0),
            top: [1.0, 5.0, 2.0],
            right: [1.0, 0.0, 0.0],
            out: [0.0, 0.0, 1.0],
            phase: 0.3,
        };
        assert_eq!(cloth_point(&b, 0.5, 0.0, 7.0, 1.0), [1.0, 5.0, 2.0]);
        assert_eq!(cloth_point(&b, 0.0, 0.0, 7.0, 0.0), [0.55, 5.0, 2.0]);
        let calm = cloth_point(&b, 0.5, 1.0, 1.0, 0.0);
        let gale = cloth_point(&b, 0.5, 1.0, 1.0, 1.0);
        assert!((calm[1] - (5.0 - BANNER_H_M)).abs() < 1e-6);
        assert!(calm[2] >= 2.0 && gale[2] > calm[2], "out along its face only, further in wind");
    }
}
