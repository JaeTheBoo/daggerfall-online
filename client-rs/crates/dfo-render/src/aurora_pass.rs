//! The aurora's pass (src/render/auroraPass.js AuroraPass): Skyrim's curtains, vertical sheets running east-west hung
//! north of the eye, each pixel's ray marched up through them from their lower hem and the light ADDED to the sky at
//! the far plane, the land standing over it. The weight, the hang and the clock are the aurora host's
//! (dfo-hosts `land::aurora::AuroraView::draw`); the phases are [`aurora_phases`].
//!
//! DEPARTURE (named): the march is drawn at the frame's size straight onto it (the JS's map at the quality tier's
//! share is a cost saving, the look the same); the dome map the water reflects is not drawn.

use crate::creature_pass::ADDED_KEEP_ALPHA;
use crate::renderer::{pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// auroraPass.js AURORA_QUALITY.default.steps, and AURORA_MAX_STEPS.
pub const AURORA_STEPS: u32 = 10;
pub const AURORA_MAX_STEPS: u32 = 16;
pub const AURORA_DEPTH: f64 = 1.5;
pub const AURORA_ARC_GAP: f64 = 1.3;
/// [amplitude, radians a hem height, radians a second].
pub const AURORA_WAVES: [[f64; 3]; 3] = [[0.55, 0.62, 0.035], [0.3, 1.37, -0.05], [0.35, 2.9, 0.07]];
/// AURORA_RATES: swell, hem, rays.
pub const AURORA_RATES: [f64; 3] = [-0.06, 0.02, 0.16];
pub const AURORA_RAY_ROWS: f64 = 256.0;
pub const AURORA_ARC_ROW: f64 = 5.3;
pub const AURORA_SHEET_VAR: f64 = 1.0 / 24.0;
pub const AURORA_GLOW_VAR: f64 = 1.0 / 5.0;
pub const AURORA_REACH: f64 = 0.55 + 0.3 + 0.35 + 1.4;
pub const AURORA_HEM: [f64; 3] = [0.25, 1.0, 0.55];
pub const AURORA_CROWN: [f64; 3] = [0.1, 0.6, 0.9];
pub const AURORA_GLOW: [f64; 3] = [0.08, 0.25, 0.85];
pub const AURORA_GAIN: f64 = 0.42;
pub const AURORA_PEAK: f64 = 0.95;
pub const AURORA_HORIZON_LIFT: f64 = 1.5;

/// The clock's phases (auroraPhases): the waves', [swell, hem], and each arc's rays' rows and share.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuroraPhases {
    pub wave: [f64; 3],
    pub drift: [f64; 2],
    pub lo: [f64; 3],
    pub hi: [f64; 3],
    pub share: [f64; 3],
}

/// src/world/mat4.js wrapAngle: an angle into (-PI, PI].
fn wrap_angle(a: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    let mut r = a % TAU;
    if r > PI {
        r -= TAU;
    }
    if r <= -PI {
        r += TAU;
    }
    r
}

/// auroraPass.js auroraPhases.
pub fn aurora_phases(seconds: f64) -> AuroraPhases {
    let t = if seconds.is_finite() { seconds } else { 0.0 };
    let wrap = |r: f64| wrap_angle(t * r);
    let mut p = AuroraPhases {
        wave: AURORA_WAVES.map(|w| wrap(w[2])),
        drift: [wrap(AURORA_RATES[0]), wrap(AURORA_RATES[1])],
        lo: [0.0; 3],
        hi: [0.0; 3],
        share: [0.0; 3],
    };
    for k in 0..3 {
        let row =
            ((t * AURORA_RATES[2] + k as f64 * AURORA_ARC_ROW) % AURORA_RAY_ROWS + AURORA_RAY_ROWS) % AURORA_RAY_ROWS;
        let r0 = row.floor();
        let u = row - r0;
        p.lo[k] = r0;
        p.hi[k] = (r0 + 1.0) % AURORA_RAY_ROWS;
        p.share[k] = u * u * (3.0 - 2.0 * u);
    }
    p
}

fn lit(v: f64) -> String {
    format!("{v:.6}")
}
fn lit3(c: [f64; 3]) -> String {
    format!("vec3<f32>({}, {}, {})", lit(c[0]), lit(c[1]), lit(c[2]))
}

/// The shader with the JS's constants written in.
pub(crate) fn aurora_source() -> String {
    let consts = [
        ("W0A", lit(AURORA_WAVES[0][0])),
        ("W0F", lit(AURORA_WAVES[0][1])),
        ("W1A", lit(AURORA_WAVES[1][0])),
        ("W1F", lit(AURORA_WAVES[1][1])),
        ("W2A", lit(AURORA_WAVES[2][0])),
        ("W2F", lit(AURORA_WAVES[2][1])),
        ("ARC_GAP", lit(AURORA_ARC_GAP)),
        ("REACH", lit(AURORA_REACH)),
        ("DEPTH", lit(AURORA_DEPTH)),
        ("SHEET_VAR", lit(AURORA_SHEET_VAR)),
        ("GLOW_VAR", lit(AURORA_GLOW_VAR)),
        ("GAIN", lit(AURORA_GAIN)),
        ("PEAK", lit(AURORA_PEAK)),
        ("HORIZON_LIFT", lit(AURORA_HORIZON_LIFT)),
    ];
    let mut head: String = consts.iter().map(|(k, v)| format!("const {k}: f32 = {v};\n")).collect();
    head += &format!("const MAX_STEPS: i32 = {AURORA_MAX_STEPS};\n");
    head += &format!("const HEM: vec3<f32> = {};\n", lit3(AURORA_HEM));
    head += &format!("const CROWN: vec3<f32> = {};\n", lit3(AURORA_CROWN));
    head += &format!("const GLOW: vec3<f32> = {};\n", lit3(AURORA_GLOW));
    head + include_str!("shaders/aurora.wgsl")
}

/// The uniform block: the weight (at most 1), the hang, a pixel's span, the steps, then the phases.
pub fn aurora_block(weight: f64, hang: f64, seconds: f64, proj_11: f32, height_px: f32) -> [f32; 24] {
    let ph = aurora_phases(seconds);
    // auroraPass.js draw: (2 * tanHalf) / map.height, tanHalf = 1 / proj[5]
    let pixel = 2.0 / (proj_11.abs().max(1e-6) * height_px.max(1.0));
    let f = |v: f64| v as f32;
    #[rustfmt::skip]
    let b = [
        f(weight.min(1.0)), f(hang), pixel, AURORA_STEPS as f32,
        f(ph.wave[0]), f(ph.wave[1]), f(ph.wave[2]), 0.0,
        f(ph.drift[0]), f(ph.drift[1]), 0.0, 0.0,
        f(ph.lo[0]), f(ph.lo[1]), f(ph.lo[2]), 0.0,
        f(ph.hi[0]), f(ph.hi[1]), f(ph.hi[2]), 0.0,
        f(ph.share[0]), f(ph.share[1]), f(ph.share[2]), 0.0,
    ];
    b
}

pub struct AuroraPass {
    pipe: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    group: Option<wgpu::BindGroup>,
}

impl AuroraPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let module = shader(device, "aurora", &aurora_source());
        let pipe = pipeline(
            device,
            format,
            PipeDesc {
                label: "aurora",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::LessEqual,
                blend: Some(ADDED_KEEP_ALPHA),
            },
        );
        AuroraPass { pipe, layout, group: None }
    }

    /// The frame's aurora: `weight` (0 or less: nothing drawn), `hang` hem heights north, `seconds` on the sky's
    /// walk clock. Answers whether it will draw.
    pub fn set(
        &mut self,
        device: &wgpu::Device,
        weight: f64,
        hang: f64,
        seconds: f64,
        proj_11: f32,
        height_px: f32,
    ) -> bool {
        if weight.is_nan() || weight <= 0.0 {
            self.group = None;
            return false;
        }
        let b = aurora_block(weight, hang, seconds, proj_11, height_px);
        self.group = Some(uniform_group(device, &self.layout, bytemuck::cast_slice(&b)).1);
        true
    }

    /// Over the sky (the sky stage). The frame's bind group 0 must be bound.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(g) = &self.group {
            pass.set_pipeline(&self.pipe);
            pass.set_bind_group(1, g, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_validates() {
        crate::creature_pass::tests::validate("aurora", &aurora_source());
    }

    #[test]
    fn phases_match_the_js() {
        // auroraPhases(100): row = 100 * 0.16 = 16 -> lo 16, hi 17, share 0; arc 1: 21.3 -> 21, u 0.3
        let p = aurora_phases(100.0);
        assert_eq!(p.lo, [16.0, 21.0, 26.0]);
        assert_eq!(p.hi, [17.0, 22.0, 27.0]);
        assert!(p.share[0].abs() < 1e-9);
        assert!((p.share[1] - 0.3 * 0.3 * (3.0 - 0.6)).abs() < 1e-9);
        assert!((p.wave[0] - (3.5 - std::f64::consts::TAU)).abs() < 1e-12);
        assert!((p.drift[0] - (-6.0 + std::f64::consts::TAU)).abs() < 1e-12);
        // the rows wrap on the noise's period without a seam
        let w = aurora_phases(255.5 / 0.16);
        assert_eq!((w.lo[0], w.hi[0]), (255.0, 0.0));
        assert_eq!(aurora_phases(f64::NAN), aurora_phases(0.0));
    }

    #[test]
    fn the_block_caps_the_weight() {
        let b = aurora_block(3.0, 0.4, 0.0, 2.0, 100.0);
        assert_eq!(&b[..4], &[1.0, 0.4, 0.01, 10.0]);
    }
}
