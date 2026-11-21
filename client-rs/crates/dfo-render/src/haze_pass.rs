//! The jungle's haze (src/render/hazeGlsl.js, BANTHA1): its sky half, drawn over the sky at the far plane so the
//! horizon is the haze's whole colour and the zenith keeps its own blue. The uniforms are the jungle host's
//! (dfo-hosts `land::jungle::HazeOut`: `sky_haze` is uHazeSky, `haze` uJungleHaze). [`haze_at`] and
//! [`haze_sky_mix`] are the shader's law on the CPU, term for term (world/jungle/jungleHaze.js hazeTransmittance).
//!
//! The world half is fog.wgsl's: every world program's fog_factor_at multiplies in hazeAt over the frame's
//! `jungle_haze` (fogGlsl.js fogFactorAt), which the host hands the renderer through `Renderer::set_haze`.

use crate::creature_pass::OVER_KEEP_ALPHA;
use crate::renderer::{pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// hazeGlsl.js hazeMean: the mean density over a ray from height `a` to `b` (in falloffs over the floor).
pub fn haze_mean(a: f64, b: f64) -> f64 {
    let (lo, hi) = (a.min(b), a.max(b));
    if hi <= 0.0 {
        return 1.0;
    }
    let span = hi - lo;
    if span < 1e-4 {
        return (-lo.max(0.0)).exp();
    }
    let lo0 = lo.max(0.0);
    ((lo0 - lo) + ((-lo0).exp() - (-hi).exp())) / span
}

/// hazeGlsl.js hazeAt: 1 clear, 0 all haze.
pub fn haze_at(law: &[f32; 8], world: [f64; 3], origin: [f64; 3]) -> f64 {
    if law[4] < 0.5 {
        return 1.0;
    }
    let d = ((world[0] - origin[0]).powi(2) + (world[1] - origin[1]).powi(2) + (world[2] - origin[2]).powi(2)).sqrt();
    let run = d - f64::from(law[3]);
    if run <= 0.0 {
        return 1.0;
    }
    let (floor, k) = (f64::from(law[1]), f64::from(law[2]));
    (-f64::from(law[0]) * run * haze_mean((origin[1] - floor) * k, (world[1] - floor) * k)).exp()
}

/// hazeGlsl.js hazeSkyMix: how much of the haze's colour a sky ray of height-per-metre `y` shows.
pub fn haze_sky_mix(sky_w: f64, y: f64) -> f64 {
    if sky_w <= 0.0 {
        return 0.0;
    }
    1.0 - (-sky_w / y.max(0.004)).exp()
}

pub struct HazePass {
    pipe: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    group: Option<wgpu::BindGroup>,
}

impl HazePass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let module = shader(device, "haze", include_str!("shaders/haze.wgsl"));
        let pipe = pipeline(
            device,
            format,
            PipeDesc {
                label: "haze sky",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::LessEqual,
                blend: Some(OVER_KEEP_ALPHA),
            },
        );
        HazePass { pipe, layout, group: None }
    }

    /// The frame's haze: the sky's uniform (None or a depth of 0: nothing drawn) and the law's. Answers whether it
    /// will draw.
    pub fn set(&mut self, device: &wgpu::Device, sky: Option<[f32; 4]>, law: Option<[f32; 8]>) -> bool {
        let Some(sky) = sky.filter(|s| s[3] > 0.0) else {
            self.group = None;
            return false;
        };
        let mut block = [0f32; 12];
        block[..4].copy_from_slice(&sky);
        block[4..].copy_from_slice(&law.unwrap_or([0.0; 8]));
        self.group = Some(uniform_group(device, &self.layout, bytemuck::cast_slice(&block)).1);
        true
    }

    /// Over the sky (the sky stage, after the sky's own passes). The frame's bind group 0 must be bound.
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
        crate::creature_pass::tests::validate("haze", include_str!("shaders/haze.wgsl"));
    }

    #[test]
    fn the_law_matches_the_js() {
        // under the floor the layer is whole: exp(-ext * run)
        let law = [0.01, 50.0, 0.1, 10.0, 1.0, 0.0, 0.0, 0.0];
        let t = haze_at(&law, [110.0, 0.0, 0.0], [0.0, 0.0, 0.0]);
        assert!((t - (-0.01f64 * 100.0).exp()).abs() < 1e-6);
        // off: clear; within the clear start: clear
        assert_eq!(haze_at(&[0.0; 8], [1e4, 0.0, 0.0], [0.0; 3]), 1.0);
        assert_eq!(haze_at(&law, [5.0, 0.0, 0.0], [0.0; 3]), 1.0);
        // a ray from 1 to 3 falloffs over the floor: (e^-1 - e^-3) / 2
        assert!((haze_mean(1.0, 3.0) - ((-1f64).exp() - (-3f64).exp()) / 2.0).abs() < 1e-12);
        assert_eq!(haze_sky_mix(0.0, 0.5), 0.0);
        assert!((haze_sky_mix(0.2, 0.0) - (1.0 - (-50f64).exp())).abs() < 1e-12);
    }
}
