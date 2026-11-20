//! THE LINES (`src/render/eliteGates/egLinePass.js` EgLinePass): THE EDGE LINE along every edge a member could fall
//! from, the Rail's and the Drum's dashed track, the Gust's streamers and THE TRAIL, in one pass after every
//! transparent volume. The circle's edges and tracks are one static buffer made once a circle; the streamers and the
//! trail are written a frame.

use super::{dyn_vertices, eg_shader, wf, EG_FOG_FLOOR, PREMUL};
use crate::renderer::{buffer, pipeline, uniform_group, uniform_layout, PipeDesc};
use crate::Gpu;

/// Floats a vertex: A xyz, B xyz, (side, end, kind, alpha).
pub const EG_LINE_FLOATS: usize = 10;
/// The streamers' room (segments) a frame.
pub const EG_STREAMERS_MAX: usize = 64;

/// src/world/eliteGates/egLook.js EG_LINE_KIND.
pub mod kind {
    pub const EDGE: f32 = 0.0;
    pub const TRACK: f32 = 1.0;
    pub const STREAMER: f32 = 2.0;
    pub const TRAIL: f32 = 3.0;
}

/// EG_EDGE_LINE: 2 px on a desktop, 3 on a phone (a screen `PHONE_H` tall or less); its gold's luminance and colour.
pub const EG_EDGE_LINE_PX: f32 = 2.0;
pub const EG_EDGE_LINE_PHONE_PX: f32 = 3.0;
pub const EG_EDGE_LINE_PHONE_H: f32 = 720.0;
pub const EG_EDGE_LINE_LUMA: f32 = 0.38;
pub const EG_EDGE_LINE_COLOR: [f32; 3] = [1.0, 0.78, 0.4];
/// EG_TRACK.dash: a track's dash and its gap (m).
pub const EG_TRACK_DASH: f32 = 0.5;
/// EG_TRAIL: the most segments, its alpha and its width (in edge lines).
pub const EG_TRAIL_MAX: usize = 240;
pub const EG_TRAIL_ALPHA: f32 = 0.4;
pub const EG_TRAIL_WIDTH: f32 = 2.0;
/// The place's white under the Standard (the tracks' and streamers' hazard).
pub const EG_LINE_WHITE: [f32; 3] = [0.95, 0.95, 1.0];

/// egEdgeLinePx: the line's width (px) on a drawing buffer `h` tall.
pub fn eg_edge_line_px(h: f32) -> f32 {
    if h > 0.0 && h <= EG_EDGE_LINE_PHONE_H {
        EG_EDGE_LINE_PHONE_PX
    } else {
        EG_EDGE_LINE_PX
    }
}

/// egEdgeLineColor: the gold (or a palette's `safety`, any palette but the Standard) scaled to the line's luminance.
pub fn eg_edge_line_color(safety: Option<[f32; 3]>) -> [f32; 3] {
    let g = safety.unwrap_or(EG_EDGE_LINE_COLOR);
    let k = EG_EDGE_LINE_LUMA / (0.2126 * g[0] + 0.7152 * g[1] + 0.0722 * g[2]);
    [g[0] * k, g[1] * k, g[2] * k]
}

/// The six corners of a segment's quad: (side, end).
const CORNERS: [[f32; 2]; 6] = [[-1.0, 0.0], [1.0, 0.0], [1.0, 1.0], [-1.0, 0.0], [1.0, 1.0], [-1.0, 1.0]];

/// egLineVertices: segments (six floats each, two ends) as the pass's vertices appended to `out`, six a segment,
/// `kind` and an alpha each (`alphas[i]`, 1 when none).
pub fn eg_line_vertices(segs: &[f32], kind: f32, alphas: Option<&[f32]>, out: &mut Vec<f32>) {
    for (i, s) in segs.chunks_exact(6).enumerate() {
        let a = alphas.map_or(1.0, |a| a[i]);
        for [side, end] in CORNERS {
            out.extend_from_slice(s);
            out.extend_from_slice(&[side, end, kind, a]);
        }
    }
}

pub struct LinePass {
    pipeline: wgpu::RenderPipeline,
    stat: Option<(wgpu::Buffer, u32)>,
    dynv: wgpu::Buffer,
    dyn_count: u32,
    ubuf: wgpu::Buffer,
    group: wgpu::BindGroup,
    gold: [f32; 3],
    white: [f32; 3],
    /// How many draws the last frame laid (the static, the streamers', the trail's).
    pub drawn: usize,
}

impl LinePass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let body = include_str!("../shaders/eg_lines.wgsl")
            .replace("EG_TRACK_PERIOD", &wf(f64::from(2.0 * EG_TRACK_DASH)))
            .replace("EG_TRAIL_WIDTH", &wf(f64::from(EG_TRAIL_WIDTH)))
            .replace("EG_TRAIL_ALPHA", &wf(f64::from(EG_TRAIL_ALPHA)));
        let module = eg_shader(device, "eg lines", &body);
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "eg lines",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: (EG_LINE_FLOATS * 4) as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x4],
                })],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::Less,
                blend: Some(PREMUL),
            },
        );
        let (ubuf, group) = uniform_group(device, &layout, &[0u8; 64]);
        LinePass {
            pipeline,
            stat: None,
            dynv: dyn_vertices(device, ((EG_STREAMERS_MAX + EG_TRAIL_MAX) * 6 * EG_LINE_FLOATS * 4) as u64),
            dyn_count: 0,
            ubuf,
            group,
            gold: eg_edge_line_color(None),
            white: EG_LINE_WHITE,
            drawn: 0,
        }
    }

    /// The danger palette the lines are drawn in: THE EDGE LINE in its `safety` (None: the Standard's gold), the tracks
    /// and streamers in its `hazard` (None: the place's white).
    pub fn palette(&mut self, safety: Option<[f32; 3]>, hazard: Option<[f32; 3]>) {
        self.gold = eg_edge_line_color(safety);
        self.white = hazard.unwrap_or(EG_LINE_WHITE);
    }

    /// The circle's edges and tracks (six floats a segment each, the scene's frame), the static buffer - once a circle.
    pub fn set_circle(&mut self, device: &wgpu::Device, edge: &[f32], track: &[f32]) {
        let mut v = Vec::with_capacity((edge.len() + track.len()) * EG_LINE_FLOATS);
        eg_line_vertices(edge, kind::EDGE, None, &mut v);
        eg_line_vertices(track, kind::TRACK, None, &mut v);
        self.stat = (!v.is_empty()).then(|| {
            (buffer(device, bytemuck::cast_slice(&v), wgpu::BufferUsages::VERTEX), (v.len() / EG_LINE_FLOATS) as u32)
        });
    }

    /// This frame's `streamers` (six floats a segment, an alpha each in `alphas`) and `trail` (six floats a segment),
    /// at `seconds` (any clock), on a world image `vw` x `vh` px. Answers whether anything will draw.
    #[allow(clippy::too_many_arguments)]
    pub fn set(
        &mut self,
        gpu: &Gpu,
        streamers: &[f32],
        alphas: &[f32],
        trail: &[f32],
        seconds: f64,
        vw: f32,
        vh: f32,
    ) -> bool {
        let mut v = Vec::new();
        let ns = (streamers.len() / 6).min(EG_STREAMERS_MAX).min(alphas.len());
        eg_line_vertices(&streamers[..ns * 6], kind::STREAMER, Some(alphas), &mut v);
        let nt = (trail.len() / 6).min(EG_TRAIL_MAX);
        eg_line_vertices(&trail[..nt * 6], kind::TRAIL, None, &mut v);
        self.dyn_count = (v.len() / EG_LINE_FLOATS) as u32;
        if !v.is_empty() {
            gpu.queue.write_buffer(&self.dynv, 0, bytemuck::cast_slice(&v));
        }
        let (g, w, ff) = (self.gold, self.white, EG_FOG_FLOOR);
        #[rustfmt::skip]
        let u: [f32; 16] = [
            vw, vh, eg_edge_line_px(vh), (seconds % 60.0) as f32,
            g[0], g[1], g[2], 0.0,
            w[0], w[1], w[2], 0.0,
            ff[0], ff[1], ff[2], 0.0,
        ];
        gpu.queue.write_buffer(&self.ubuf, 0, bytemuck::cast_slice(&u));
        self.drawn = usize::from(self.stat.is_some()) + usize::from(ns > 0) + usize::from(nt > 0);
        self.drawn > 0
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.stat.is_none() && self.dyn_count == 0 {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(1, &self.group, &[]);
        if let Some((b, n)) = &self.stat {
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..*n, 0..1);
        }
        if self.dyn_count > 0 {
            pass.set_vertex_buffer(0, self.dynv.slice(..));
            pass.draw(0..self.dyn_count, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::harness::*;
    use super::*;

    #[test]
    fn the_gold_sits_at_the_lines_luminance_whatever_the_palette() {
        for g in [eg_edge_line_color(None), eg_edge_line_color(Some([0.2, 0.9, 0.3]))] {
            let l = 0.2126 * g[0] + 0.7152 * g[1] + 0.0722 * g[2];
            assert!((l - EG_EDGE_LINE_LUMA).abs() < 1e-6);
        }
        assert_eq!(eg_edge_line_px(720.0), 3.0);
        assert_eq!(eg_edge_line_px(1080.0), 2.0);
        assert_eq!(eg_edge_line_px(0.0), 2.0);
    }

    #[test]
    fn a_segment_is_six_corners_with_its_kind_and_alpha() {
        let mut v = Vec::new();
        eg_line_vertices(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], kind::STREAMER, Some(&[0.5]), &mut v);
        assert_eq!(v.len(), 6 * EG_LINE_FLOATS);
        assert_eq!(&v[..10], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, -1.0, 0.0, 2.0, 0.5]);
        assert_eq!(&v[50..60], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, -1.0, 1.0, 2.0, 0.5]);
    }

    #[test]
    fn an_edge_across_the_view_draws_a_gold_line() {
        let Some(g) = gpu() else { return };
        let c = cam();
        let f = frame(&g, &c, None);
        let mut p = LinePass::new(&g.device, crate::OFFSCREEN_FORMAT, &f.layout);
        p.set_circle(&g.device, &[-5.0, 0.0, 5.0, 5.0, 0.0, 5.0], &[]);
        assert!(p.set(&g, &[], &[], &[], 0.0, 64.0, 64.0));
        let img = shot(&g, 64, 64, [0.0; 3], &f, |pass| p.draw(pass));
        let col = (0..64).map(|y| px(&img, 64, 32, y)).find(|p| p[0] > 0).expect("a lit row");
        assert!(col[0] > col[2], "gold, not white: {col:?}");
        let rows = (0..64).filter(|&y| px(&img, 64, 32, y)[0] > 0).count();
        assert!((2..=4).contains(&rows), "a line two pixels wide, not {rows}");
    }
}
