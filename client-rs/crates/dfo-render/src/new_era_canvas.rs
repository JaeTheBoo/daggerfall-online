//! The New Era's white canvas (src/ui/newEraCanvas.js createNewEraCanvas draw), over the picture: the screen's cracks,
//! the shards peeling (newEraPeelShape), the white held and the dawn coming back through it, and the blasts' flash.
//! The JS paints a 2D canvas; here the same shapes are triangles (x, y in pixels, top-left origin, then RGBA), drawn
//! last with no depth.
//!
//! DEPARTURES: the flap's three-stop gradient and the dawn's radial hole are carried by vertex colours (the flap's
//! stops at its corners, the hole as rings); the flap's drop shadow is not drawn. The voice's words are not painted:
//! the host says them as the caption's lines (dfo-app hosts/exterior/new_era.rs).

use crate::creature_pass::OVER_KEEP_ALPHA;
use crate::renderer::{buffer, pipeline, shader, PipeDesc};

/// newEraCanvas.js NEWERA_FLAP, NEWERA_EDGE_S
pub const NEWERA_FLAP: f32 = 0.55;
pub const NEWERA_EDGE_S: f32 = 0.4;
/// src/world/newEraEvent.js NEWERA_PAPER, NEWERA_PAPER_FOLD
pub const NEWERA_PAPER: [f32; 3] = [0.93, 0.92, 0.9];
pub const NEWERA_PAPER_FOLD: [f32; 3] = [0.62, 0.6, 0.58];

/// One shard as the host hands it: its polygon over the unit square (x right, y down), its way, how far it has
/// peeled (newEraPeelOf) and its crack's delay.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CanvasShard {
    pub poly: Vec<[f32; 2]>,
    pub way: [f32; 2],
    pub k: f32,
    pub delay: f32,
}

/// newEraCanvas.js draw's `state`, less the caption.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CanvasState {
    pub weight: f32,
    pub flash: f32,
    pub screen_crack: f32,
    pub peel: f32,
    pub white: f32,
    pub shards: Vec<CanvasShard>,
}

type V2 = [f32; 2];

/// keepSide: the part of a convex polygon below `cut` along `way` (above it, `above`).
pub fn keep_side(poly: &[V2], way: V2, cut: f32, above: bool) -> Vec<V2> {
    let side = |p: V2| (p[0] * way[0] + p[1] * way[1] - cut) * if above { -1.0 } else { 1.0 };
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (h, n) = (poly[i], poly[(i + 1) % poly.len()]);
        let (sh, sn) = (side(h), side(n));
        if sh <= 0.0 {
            out.push(h);
        }
        if (sh <= 0.0) != (sn <= 0.0) {
            let k = sh / (sh - sn);
            out.push([h[0] + (n[0] - h[0]) * k, h[1] + (n[1] - h[1]) * k]);
        }
    }
    out
}

/// newEraPeelShape: (revealed, flap, fold).
pub fn peel_shape(poly: &[V2], way: V2, k: f32) -> (Vec<V2>, Vec<V2>, f32) {
    let along: Vec<f32> = poly.iter().map(|p| p[0] * way[0] + p[1] * way[1]).collect();
    let low = along.iter().copied().fold(f32::INFINITY, f32::min);
    let high = along.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let fold = low + (high - low) * k.clamp(0.0, 1.0);
    let revealed = keep_side(poly, way, fold, false);
    let flap = revealed
        .iter()
        .map(|p| {
            let back = (fold - (p[0] * way[0] + p[1] * way[1])) * (1.0 + NEWERA_FLAP);
            [p[0] + way[0] * back, p[1] + way[1] * back]
        })
        .collect();
    (revealed, flap, fold)
}

struct Paint {
    out: Vec<f32>,
    alpha: f32,
}

impl Paint {
    fn tri(&mut self, p: [V2; 3], c: [[f32; 4]; 3]) {
        for i in 0..3 {
            let a = c[i][3] * self.alpha;
            self.out.extend_from_slice(&[p[i][0], p[i][1], c[i][0], c[i][1], c[i][2], a]);
        }
    }
    /// A convex polygon filled, each vertex its colour.
    fn fan(&mut self, poly: &[V2], colour: impl Fn(V2) -> [f32; 4]) {
        for i in 1..poly.len().saturating_sub(1) {
            let p = [poly[0], poly[i], poly[i + 1]];
            self.tri(p, p.map(&colour));
        }
    }
    fn line(&mut self, a: V2, b: V2, width: f32, c: [f32; 4]) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy);
        if l <= 0.0 {
            return;
        }
        let (nx, ny) = (-dy / l * width / 2.0, dx / l * width / 2.0);
        let q = [[a[0] + nx, a[1] + ny], [b[0] + nx, b[1] + ny], [b[0] - nx, b[1] - ny], [a[0] - nx, a[1] - ny]];
        self.tri([q[0], q[1], q[2]], [c; 3]);
        self.tri([q[0], q[2], q[3]], [c; 3]);
    }
    fn rect(&mut self, w: f32, h: f32, c: [f32; 4]) {
        self.fan(&[[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]], |_| c);
    }
}

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

fn paper_at(t: f32) -> [f32; 4] {
    // addColorStop(0, fold), (0.35, paper), (1, paper * 0.96)
    let dim = NEWERA_PAPER.map(|p| p * 0.96);
    let mix = |a: [f32; 3], b: [f32; 3], k: f32| {
        [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
    };
    let t = t.clamp(0.0, 1.0);
    let c = if t < 0.35 {
        mix(NEWERA_PAPER_FOLD, NEWERA_PAPER, t / 0.35)
    } else {
        mix(NEWERA_PAPER, dim, (t - 0.35) / 0.65)
    };
    [c[0], c[1], c[2], 1.0]
}

/// drawShards
fn shards(p: &mut Paint, s: &CanvasState, w: f32, h: f32) {
    let mut cracks = Vec::new();
    for sh in &s.shards {
        let poly: Vec<V2> = sh.poly.iter().map(|q| [q[0] * w, q[1] * h]).collect();
        if sh.k >= 1.0 {
            p.fan(&poly, |_| WHITE);
            continue;
        }
        if s.screen_crack > 0.0 {
            cracks.push((poly.clone(), ((s.screen_crack - sh.delay) / NEWERA_EDGE_S).min(1.0)));
        }
        if sh.k <= 0.0 {
            continue;
        }
        let (wx, wy) = (sh.way[0] * w, sh.way[1] * h);
        let len = wx.hypot(wy);
        let len = if len == 0.0 { 1.0 } else { len };
        let way = [wx / len, wy / len];
        let (revealed, flap, fold) = peel_shape(&poly, way, sh.k);
        if revealed.len() >= 3 {
            p.fan(&revealed, |_| WHITE);
            let reach = flap.iter().map(|q| q[0] * way[0] + q[1] * way[1] - fold).fold(1.0f32, f32::max);
            p.fan(&flap, |q| paper_at((q[0] * way[0] + q[1] * way[1] - fold) / reach));
        }
    }
    let on_border = |a: V2, b: V2| {
        let near = |axis: usize, e: f32| (a[axis] - e).abs() < 0.5 && (b[axis] - e).abs() < 0.5;
        near(0, 0.0) || near(0, w) || near(1, 0.0) || near(1, h)
    };
    let mut edges = Vec::new();
    for (poly, open) in &cracks {
        if *open <= 0.0 {
            continue;
        }
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if !on_border(a, b) {
                edges.push((a, [a[0] + (b[0] - a[0]) * open, a[1] + (b[1] - a[1]) * open]));
            }
        }
    }
    for (style, width) in [([10.0 / 255.0, 8.0 / 255.0, 6.0 / 255.0, 0.6], 3.2), ([1.0, 1.0, 1.0, 0.95], 1.2)] {
        for (a, b) in &edges {
            p.line(*a, *b, width, style);
        }
    }
}

/// drawWhite: the white held, and the dawn's hole from the middle out (rings carry the radial gradient).
fn white(p: &mut Paint, white: f32, w: f32, h: f32) {
    if white >= 1.0 {
        p.rect(w, h, WHITE);
        return;
    }
    let diag = w.hypot(h);
    let (hole, edge) = ((1.0 - white) * diag * 0.8, diag * 0.25);
    let outer = hole + edge;
    // what is left of the white at a distance from the middle (destination-out of the gradient)
    let left = |d: f32| {
        if d <= hole {
            0.0
        } else {
            let t = ((d - hole) / edge).min(1.0);
            t * white
        }
    };
    let (cx, cy) = (w / 2.0, h / 2.0);
    let far = diag; // past every corner
    let radii = [hole, hole + edge * 0.25, hole + edge * 0.5, hole + edge * 0.75, outer, far.max(outer) + 1.0];
    let segs = 48;
    for r in 0..radii.len() - 1 {
        let (r0, r1) = (radii[r], radii[r + 1]);
        let (a0, a1) = (left(r0), if r + 1 == radii.len() - 1 { white } else { left(r1) });
        for i in 0..segs {
            let t0 = i as f32 / segs as f32 * std::f32::consts::TAU;
            let t1 = (i + 1) as f32 / segs as f32 * std::f32::consts::TAU;
            let at = |rad: f32, t: f32| [cx + rad * t.cos(), cy + rad * t.sin()];
            let (c0, c1) = ([1.0, 1.0, 1.0, a0], [1.0, 1.0, 1.0, a1]);
            p.tri([at(r0, t0), at(r1, t0), at(r1, t1)], [c0, c1, c1]);
            p.tri([at(r0, t0), at(r1, t1), at(r0, t1)], [c0, c1, c0]);
        }
    }
}

/// newEraCanvas.js draw: the triangles to paint over a `w` x `h` picture (x, y in pixels, then RGBA). Empty: hidden.
pub fn canvas_paint(s: &CanvasState, w: f32, h: f32) -> Vec<f32> {
    let weight = s.weight.clamp(0.0, 1.0);
    let any = s.flash > 0.002 || s.screen_crack > 0.0 || s.peel > 0.0 || s.white > 0.002;
    // NaN weight is no canvas, as the JS's `!(weight > 0.001)`
    if weight.is_nan() || weight <= 0.001 || !any {
        return Vec::new();
    }
    let mut p = Paint { out: Vec::new(), alpha: weight };
    if s.white > 0.002 {
        white(&mut p, s.white, w, h);
    } else if s.peel > 0.0 || s.screen_crack > 0.0 {
        shards(&mut p, s, w, h);
    }
    if s.flash > 0.002 {
        p.alpha = weight * s.flash.min(1.0);
        p.rect(w, h, WHITE);
    }
    p.out
}

/// The canvas pass: the triangles of a frame, in clip space.
pub struct NewEraCanvasPass {
    pipe: wgpu::RenderPipeline,
    tris: Option<(wgpu::Buffer, u32)>,
}

impl NewEraCanvasPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let module = shader(device, "new era canvas", include_str!("shaders/new_era_canvas.wgsl"));
        let pipe = pipeline(
            device,
            format,
            PipeDesc {
                label: "new era canvas",
                module: &module,
                layouts: &[],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 24,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4],
                })],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::Always,
                blend: Some(OVER_KEEP_ALPHA),
            },
        );
        NewEraCanvasPass { pipe, tris: None }
    }

    /// The frame's canvas over a `w` x `h` picture. Answers the triangles it holds.
    pub fn set(&mut self, device: &wgpu::Device, state: Option<&CanvasState>, w: f32, h: f32) -> usize {
        let mut v = state.map_or(Vec::new(), |s| canvas_paint(s, w, h));
        self.tris = None;
        if v.is_empty() {
            return 0;
        }
        for q in v.chunks_mut(6) {
            q[0] = q[0] / w * 2.0 - 1.0;
            q[1] = 1.0 - q[1] / h * 2.0;
        }
        let n = (v.len() / 6) as u32;
        self.tris = Some((buffer(device, bytemuck::cast_slice(&v), wgpu::BufferUsages::VERTEX), n));
        (n / 3) as usize
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some((b, n)) = &self.tris {
            pass.set_pipeline(&self.pipe);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..*n, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_validates() {
        crate::creature_pass::tests::validate("new era canvas", include_str!("shaders/new_era_canvas.wgsl"));
    }

    #[test]
    fn peel_shape_is_the_js() {
        let sq = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let (rev, flap, fold) = peel_shape(&sq, [0.0, 1.0], 0.5);
        assert_eq!(fold, 5.0);
        assert_eq!(rev, vec![[0.0, 0.0], [10.0, 0.0], [10.0, 5.0], [0.0, 5.0]]);
        // a point at 0 folds back past the fold by 5 x 1.55
        assert!((flap[0][1] - 7.75).abs() < 1e-5);
        assert_eq!(keep_side(&sq, [1.0, 0.0], 4.0, true).len(), 4);
    }

    #[test]
    fn what_the_canvas_paints() {
        let none = CanvasState { weight: 1.0, ..Default::default() };
        assert!(canvas_paint(&none, 100.0, 50.0).is_empty());
        let full = CanvasState { weight: 0.5, white: 1.0, ..Default::default() };
        let v = canvas_paint(&full, 100.0, 50.0);
        assert_eq!(v.len(), 6 * 6);
        assert_eq!(v[5], 0.5);
        let flash = CanvasState { weight: 1.0, flash: 0.25, ..Default::default() };
        assert_eq!(canvas_paint(&flash, 100.0, 50.0)[5], 0.25);
        let peeled = CanvasState {
            weight: 1.0,
            peel: 0.5,
            shards: vec![CanvasShard {
                poly: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                way: [0.0, 1.0],
                k: 0.5,
                delay: 0.0,
            }],
            ..Default::default()
        };
        // the revealed half and its flap, two triangles each
        assert_eq!(canvas_paint(&peeled, 100.0, 50.0).len(), 4 * 3 * 6);
    }
}
