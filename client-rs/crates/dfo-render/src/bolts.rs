//! The storm's channels, drawn (src/render/lightningBolts.js LightningBoltsRenderer): each ground strike's segments
//! (dfo-hosts lightning.rs `Bolt`) as ribbons facing the eye, a hot core and a soft halo added onto the frame (ONE,
//! ONE), depth-tested against the world and writing none. A far strike keeps a pixel-wide line and fades with the
//! air between; past the far plane it is drawn just inside it along its own sight line. One draw a colour.

use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// The channel's hot core, metres across (its halo is BOLT_HALO times it).
pub const BOLT_CORE_M: f32 = 2.5;
pub const BOLT_HALO: f32 = 4.0;
/// The narrowest a channel's core is drawn, in pixels.
pub const BOLT_MIN_PX: f32 = 1.4;
/// The distance over which clear air thins a strike's light to 1/e.
pub const BOLT_SEEN_M: f32 = 45000.0;
/// The channel's colour, linear: a hot blue-white.
pub const BOLT_COLOR: [f32; 3] = [0.85, 0.9, 1.0];
/// The most segments a frame draws (every burning strike's together).
pub const BOLT_MAX_SEGS: usize = 2048;
/// Floats a vertex: A xyz, B xyz, corner xy, glow.
pub const BOLT_STRIDE: usize = 9;

/// Two triangles a segment: (along, across) at each corner.
const CORNERS: [[f32; 2]; 6] = [[0.0, -1.0], [1.0, -1.0], [1.0, 1.0], [0.0, -1.0], [1.0, 1.0], [0.0, 1.0]];

/// A burning channel: its segments (seven floats each: A xyz, B xyz, weight), its brightness now and its colour
/// (None: [`BOLT_COLOR`]).
#[derive(Clone, Copy, Debug)]
pub struct BoltDraw<'a> {
    pub segs: &'a [f32],
    pub bright: f32,
    pub color: Option<[f32; 3]>,
}

/// boltVertices: six vertices a segment into `out`, glow the strike's brightness times the segment's weight, at most
/// `room` segments in all (BOLT_MAX_SEGS for a frame). Answers the vertex count.
pub fn bolt_vertices(bolts: &[BoltDraw], room: usize, out: &mut Vec<f32>) -> usize {
    let mut v = 0;
    for b in bolts {
        for s in b.segs.chunks_exact(7) {
            if v + 6 > room * 6 {
                return v;
            }
            let glow = b.bright * s[6];
            for [al, ac] in CORNERS {
                out.extend_from_slice(&s[..6]);
                out.extend([al, ac, glow]);
                v += 1;
            }
        }
    }
    v
}

/// boltGroups: the channels by colour, in first-seen order.
pub fn bolt_groups<'a>(bolts: &[BoltDraw<'a>]) -> Vec<([f32; 3], Vec<BoltDraw<'a>>)> {
    let mut groups: Vec<([f32; 3], Vec<BoltDraw>)> = Vec::new();
    for b in bolts {
        let c = b.color.unwrap_or(BOLT_COLOR);
        match groups.iter_mut().find(|g| g.0 == c) {
            Some(g) => g.1.push(*b),
            None => groups.push((c, vec![*b])),
        }
    }
    groups
}

/// The frame's view as the channels take it: `proj5` the projection's y scale (1 / tan(fov / 2)), the far plane,
/// the world image's height in pixels and the air's reach (the weather's visibility; [`BOLT_SEEN_M`] clear).
#[derive(Clone, Copy, Debug)]
pub struct BoltView {
    pub proj5: f32,
    pub far: f32,
    pub view_h: f32,
    pub seen: f32,
}

struct Draw {
    group: wgpu::BindGroup,
    first: u32,
    count: u32,
}

/// The pass: [`BoltsPass::set`] each frame, [`BoltsPass::draw`] in the world pass with the frame's group 0 bound.
pub struct BoltsPass {
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    vbuf: Option<wgpu::Buffer>,
    draws: Vec<Draw>,
    /// The segments the last set put up.
    pub drawn: usize,
}

impl BoltsPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let add = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let module = shader(device, "bolts", include_str!("shaders/bolts.wgsl"));
        let f =
            |offset: u64, location: u32, format| wgpu::VertexAttribute { format, offset, shader_location: location };
        let attrs = [
            f(0, 0, wgpu::VertexFormat::Float32x3),
            f(12, 1, wgpu::VertexFormat::Float32x3),
            f(24, 2, wgpu::VertexFormat::Float32x2),
            f(32, 3, wgpu::VertexFormat::Float32),
        ];
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "bolts",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: (BOLT_STRIDE * 4) as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &attrs,
                })],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::LessEqual,
                blend: Some(wgpu::BlendState { color: add, alpha: add }),
            },
        );
        BoltsPass { layout, pipeline, vbuf: None, draws: Vec::new(), drawn: 0 }
    }

    /// The frame's channels. Answers the segments that will draw (at most [`BOLT_MAX_SEGS`] in all).
    pub fn set(&mut self, device: &wgpu::Device, bolts: &[BoltDraw], v: BoltView) -> usize {
        self.draws.clear();
        self.drawn = 0;
        let mut data = Vec::new();
        let mut first = 0u32;
        for (color, group) in bolt_groups(bolts) {
            let n = bolt_vertices(&group, BOLT_MAX_SEGS - self.drawn, &mut data) as u32;
            if n == 0 {
                continue;
            }
            #[rustfmt::skip]
            let block: [f32; 12] = [
                2.0 / (v.proj5 * v.view_h.max(1.0)), BOLT_CORE_M, BOLT_HALO, BOLT_MIN_PX,
                v.far, v.seen.max(1000.0), 0.0, 0.0,
                color[0], color[1], color[2], 0.0,
            ];
            let (_, group) = uniform_group(device, &self.layout, bytemuck::cast_slice(&block));
            self.draws.push(Draw { group, first, count: n });
            first += n;
            self.drawn += n as usize / 6;
        }
        self.vbuf = (!data.is_empty()).then(|| buffer(device, bytemuck::cast_slice(&data), wgpu::BufferUsages::VERTEX));
        self.drawn
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        let Some(vbuf) = &self.vbuf else { return };
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, vbuf.slice(..));
        for d in &self.draws {
            pass.set_bind_group(1, &d.group, &[]);
            pass.draw(d.first..d.first + d.count, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_segment_is_six_vertices_and_the_colours_draw_apart() {
        let segs = [0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.5, 0.0, 10.0, 0.0, 1.0, 20.0, 0.0, 1.0];
        let red = [1.0, 0.0, 0.0];
        let bolts = [
            BoltDraw { segs: &segs, bright: 0.8, color: None },
            BoltDraw { segs: &segs[..7], bright: 1.0, color: Some(red) },
            BoltDraw { segs: &segs[7..], bright: 1.0, color: None },
        ];
        let mut out = Vec::new();
        assert_eq!(bolt_vertices(&bolts[..1], BOLT_MAX_SEGS, &mut out), 12);
        assert_eq!(out.len(), 12 * BOLT_STRIDE);
        assert_eq!(&out[..9], &[0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, -1.0, 0.4]);
        assert_eq!(out[9 * 2 + 6..9 * 2 + 8], [1.0, 1.0]);
        let g = bolt_groups(&bolts);
        assert_eq!((g.len(), g[0].0, g[0].1.len(), g[1].0), (2, BOLT_COLOR, 2, red));
        let mut out = Vec::new();
        assert_eq!(bolt_vertices(&bolts[..1], 1, &mut out), 6, "the frame's room");
    }
}
