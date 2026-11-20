//! Windfall's leaves and snow on the wind (scenes/windfallHost.js frame and draw): the presentation picks the flows
//! (dfo-hosts windfall_effects), the particle systems step them, and the pass draws them once the opaque world stands.

use std::path::Path;

use dfo_hosts::windfall_effects::{WindfallEffects, WindfallFrame as EffectsFrame};
use dfo_hosts::windfall_particles::{WindfallInstance, WindfallParticles};
use dfo_render::windfall_pass::{WindfallFrame, WindfallParticle, WindfallPass, WindfallSheet};
use dfo_render::{wgpu, Camera, Gpu, Lighting};

/// The day's wind as WindMod would hold it: the climate (MapsFile 223..232) and season (DFU's: Fall 0, Spring 1,
/// Summer 2, Winter 3) the leaves read, the place's nature archive, whether the day is windy, the gust (0..1) and the
/// wind's heading (x, z).
#[derive(Clone, Debug, PartialEq)]
pub struct WindDay {
    pub climate: i32,
    pub season: i32,
    pub nature_archive: i32,
    pub windy_day: bool,
    pub gust: f64,
    pub direction: [f64; 2],
}

/// The mod's runtime on this screen.
pub struct Wind {
    effects: WindfallEffects,
    sim: WindfallParticles,
    pass: WindfallPass,
    seed: u32,
    pub drawn: usize,
}

fn sheet_png(name: &str) -> Option<dfo_ui::image::UiImage> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/windfall/Textures");
    crate::panels::decode_png(&dir.join(format!("{name}.png"))).ok()
}

impl Wind {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Wind {
        let mut pass = WindfallPass::new(&gpu.device, format, frame_layout);
        for (sheet, name) in [
            (WindfallSheet::SpringSummer, "spring_summer_leaves"),
            (WindfallSheet::Fall, "fall_leaves"),
            (WindfallSheet::Snow, "snowflake"),
        ] {
            if let Some(img) = sheet_png(name) {
                pass.set_image(&gpu.device, &gpu.queue, sheet, img.width, img.height, &img.rgba);
            }
        }
        Wind {
            effects: WindfallEffects::default(),
            sim: WindfallParticles::default(),
            pass,
            seed: 0x9e37_79b9,
            drawn: 0,
        }
    }

    /// One frame: `day` the wind, `outside` whether the eye is out under the sky, `weather` the world's word.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        gpu: &Gpu,
        day: &WindDay,
        outside: bool,
        weather: &str,
        cam: &Camera,
        light: &Lighting,
        dt: f64,
    ) {
        let mut seed = self.seed;
        let mut rand = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f64 / u32::MAX as f64
        };
        let f = EffectsFrame {
            has_player: true,
            outside,
            // windfall.js windfallWeather: DFU's WeatherType, snow 6 the one the presentation reads
            weather: if weather == "snow" { 6 } else { 0 },
            nature_archive: day.nature_archive,
            season: day.season,
            climate: day.climate,
            windy_day: day.windy_day,
            storm: matches!(weather, "thunder" | "storm"),
            gust: day.gust,
            wind_direction: day.direction,
            dt,
            player_pos: cam.eye.map(|v| v as f64),
        };
        // shortcut: the wind's sounds (the cues) are the sound side's; they are dropped here.
        let _cues = self.effects.update(&f, &mut rand);
        self.sim.step(&mut self.effects.flows, dt, &mut rand);
        self.seed = (rand() * u32::MAX as f64) as u32 | 1;
        let (leaves, snow) = self.sim.instances();
        let to = |v: Vec<WindfallInstance>| -> Vec<WindfallParticle> {
            v.into_iter().map(|p| WindfallParticle { at: p.at, size: p.size, rot: p.rot, tile: p.tile }).collect()
        };
        let (leaves, snow) = (to(leaves), to(snow));
        let v = cam.view();
        // shortcut: the flats' light at the eye is the place's ambient plus its sun, not renderer.flatLightAt's sum.
        let lit = |i: usize| (light.ambient[i] + light.sun_color[i] * light.sun_scale).min(1.0);
        let frame = WindfallFrame {
            sheet: if self.effects.leaf_fall_sheet { WindfallSheet::Fall } else { WindfallSheet::SpringSummer },
            leaves: &leaves,
            snow: &snow,
            right: [v[0], v[4], v[8]],
            up: [v[1], v[5], v[9]],
            light: [lit(0), lit(1), lit(2)],
        };
        self.drawn = self.pass.set(&gpu.device, &frame);
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.drawn > 0 {
            self.pass.draw(pass);
        }
    }
}
