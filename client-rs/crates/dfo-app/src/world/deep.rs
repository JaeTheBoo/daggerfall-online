//! Deep Waters on this screen (scenes/deepWatersHost.js frame and draws): the pass's frame from the camera, the
//! world's fog and the sea, the distance fog over the sky, and the look under the sea while the eye is under it. The
//! pass binds its own group 0, so each of its draws comes last in its stage (the renderer binds the frame's after).

use dfo_render::deep_waters::{DeepFrame, DeepWatersPass, UnderLook};
use dfo_render::{wgpu, Camera, Fog, Gpu, Lighting};
use dfo_terrain::underwater::look::{underwater_look_uniforms, LookFrame};

pub struct Deep {
    pass: DeepWatersPass,
    under: bool,
    fog: bool,
}

impl Deep {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Deep {
        Deep { pass: DeepWatersPass::new(gpu, format), under: false, fog: false }
    }

    /// One frame: the eye `cam`, the frame's lighting, the sea's top `sea_y` (None: no sea here), the clock.
    pub fn step(&mut self, gpu: &Gpu, cam: &Camera, l: &Lighting, sea_y: Option<f32>, now_ms: f64) {
        let (fog_mode, fog_density, fog_range) = match l.fog {
            Fog::Off => (0, 0.0, [0.0; 2]),
            Fog::Linear { start, end } => (1, 0.0, [start, end]),
            Fog::Exp { density } => (2, density, [0.0; 2]),
            Fog::Exp2 { density } => (3, density, [0.0; 2]),
        };
        // shortcut: under the sea is the eye under its plane, not fogPresentation's column test; no floors or
        // surfaces are built yet (DeepHost's bake), so only the sky's fog and the look under the sea draw.
        let depth = sea_y.map_or(0.0, |y| (y - cam.eye[1]) as f64);
        self.under = depth > 0.0;
        self.fog = fog_mode != 0;
        let look = self.under.then(|| {
            let to_sun = l.light_dir.map(|v| v as f64);
            let sun_color = l.sun_color.map(|v| v as f64);
            let daylight = (l.sun_scale as f64).clamp(0.0, 1.0);
            let u = underwater_look_uniforms(&LookFrame {
                depth,
                daylight,
                to_sun,
                sun_color: &sun_color,
                sun_scale: l.sun_scale as f64,
            });
            let f = |v: [f64; 3]| v.map(|c| c as f32);
            UnderLook {
                keep: f(u.keep),
                body: f(u.body),
                sun_w: f(u.sun_w),
                shaft: f(u.shaft),
                sea_y: sea_y.unwrap_or(0.0),
                reach: dfo_terrain::underwater::look::SHAFT_REACH_M as f32,
                seconds: (now_ms / 1000.0) as f32,
            }
        });
        let frame = DeepFrame {
            view: cam.view(),
            proj: cam.proj(),
            cam_pos: cam.eye,
            fog_color: l.fog_color,
            fog_mode,
            fog_density,
            fog_range,
            sea_y: sea_y.unwrap_or(0.0),
            underwater: self.under,
            look,
            ..DeepFrame::default()
        };
        self.pass.set_frame(gpu, &frame, None);
    }

    /// drawSkyFog, after the sky.
    pub fn draw_sky(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.fog {
            self.pass.draw_sky_fog(pass);
        }
    }

    /// drawUnderwaterLook, after the last world pass.
    pub fn draw_last(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.under {
            self.pass.draw_underwater_look(pass);
        }
    }
}
