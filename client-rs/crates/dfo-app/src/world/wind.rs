//! Windfall's leaves and snow on the wind (src/scenes/windfallHost.js frame and draw): WindMod (dfo-hosts
//! windfall_model, src/systems/windfall.js) is the wind's source, the presentation picks the flows and the wind's sounds
//! (dfo-hosts windfall_effects), the particle systems step them, and the pass draws them once the opaque world stands.
//! The sounds go out as cues for the audio bus.

use std::path::Path;

use dfo_audio::cues::{Clip, Cue};
use dfo_hosts::weather::Weather;
use dfo_hosts::windfall_effects::{
    windfall_clip_key, Presentation, SrcCue, WindfallEffects, WindfallFrame as EffectsFrame,
};
use dfo_hosts::windfall_model::{windfall_weather, DebugMode, Frame, Windfall};
use dfo_hosts::windfall_particles::{WindfallInstance, WindfallParticles};
use dfo_render::windfall_pass::{WindfallFrame, WindfallParticle, WindfallPass, WindfallSheet};
use dfo_render::{wgpu, Camera, Gpu, Lighting};
use dfo_travel::clock::{date_from_classic_minutes, season_value};

/// The place and the clock WindMod reads: the climate (MapsFile 223..232), the place's nature archive (its season's),
/// the map pixel, the classic clock in minutes, the console's test mode (`windfall windy`; Auto is the mod's own day)
/// and whether the console's `windfall gust` is asked once the eye is out.
#[derive(Clone, Debug, PartialEq)]
pub struct WindDay {
    pub climate: i32,
    pub nature_archive: i32,
    pub map_pixel: (i32, i32),
    pub minutes: f64,
    pub mode: DebugMode,
    pub gust_test: bool,
    /// The outdoors' wind's unit direction (windDrive.js `dir`) while the enhanced sky's wind is known, else None: the
    /// mod keeps its own daily heading.
    pub heading: Option<[f64; 2]>,
}

/// The mod's runtime on this screen: the model, the presentation and the particles step every client frame (drawn
/// or not); the pass is made at the first draw.
pub struct Wind {
    model: Windfall,
    effects: WindfallEffects,
    sim: WindfallParticles,
    pass: Option<WindfallPass>,
    seed: u32,
    pub drawn: usize,
    /// The wind's sounds since the bus last took them (the gust, the ambient bed's shots, the leaves' ruffle).
    pub cues: Vec<Cue>,
    gust_asked: bool,
}

/// A source's one-shot as the bus plays it (windfallAudio's playOneShot under the clip's key).
// shortcut: a source's Stop is not sent (a one-shot on the bus has no voice to hush); the clips are a few seconds
// long, so a stopped source only plays its last shot out. Key the shots once the bus can hush a one-shot.
fn bus_cues(cues: Vec<SrcCue>) -> impl Iterator<Item = Cue> {
    cues.into_iter().filter_map(|c| match c {
        SrcCue::Play { clip, volume, pitch, .. } => {
            Some(Cue::OneShot { clip: Clip::Key(windfall_clip_key(clip)), volume, pitch })
        }
        SrcCue::Stop(_) => None,
    })
}

fn sheet_png(name: &str) -> Option<dfo_ui::image::UiImage> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/windfall/Textures");
    crate::panels::decode_png(&dir.join(format!("{name}.png"))).ok()
}

impl Default for Wind {
    fn default() -> Self {
        let model = Windfall::default();
        let mut effects = WindfallEffects::default();
        let p = model_presentation(&dfo_hosts::windfall_model::WINDFALL_BUILT_IN.presentation);
        let cues = bus_cues(effects.configure(p)).collect();
        Wind {
            model,
            effects,
            sim: WindfallParticles::default(),
            pass: None,
            seed: 0x9e37_79b9,
            drawn: 0,
            cues,
            gust_asked: false,
        }
    }
}

impl Wind {
    /// One frame (src/scenes/windfallHost.js tick): `day` the place and clock, `outside` whether the eye is out under the sky,
    /// `weather` the world's word, `eye` the camera, `dt` the game's seconds.
    pub fn step(&mut self, day: &WindDay, outside: bool, weather: &str, eye: [f64; 3], dt: f64) {
        let mut seed = self.seed;
        let mut rand = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f64 / u32::MAX as f64
        };
        if self.model.debug_mode() != day.mode {
            self.model.set_debug_mode(day.mode);
        }
        let minutes = day.minutes.floor();
        let date = date_from_classic_minutes(minutes);
        let season = season_value(&date) as i32;
        let w = Weather::from_word(weather).unwrap_or_default();
        let wf = self.model.tick(&Frame {
            dt,
            outside,
            weather: w,
            date: (date.year as i64, date.month as i64, date.day as i64),
            minute_of_day: (date.hour * 60.0 + date.minute) as i64,
            absolute_day: (minutes / 1440.0).floor() as i64,
            season,
            climate: day.climate,
            map_pixel: (day.map_pixel.0 as i64, day.map_pixel.1 as i64),
            heading: day.heading,
            settings: None,
        });
        if !wf.on {
            self.effects.suppress(dt, true);
        } else {
            let mut events = wf.events.clone();
            // src/scenes/windfallHost.js command 'gust': a gust now, outside only, its sound off the console's events
            if day.gust_test && outside && !self.gust_asked {
                self.gust_asked = true;
                self.model.trigger_gust();
                events.extend(self.model.take_events());
            }
            for e in &events {
                let c = self.effects.play_wind_event(e.peak, e.windy, e.storm, &mut rand);
                self.cues.extend(bus_cues(c));
            }
            // DFU's PlayerObject: the controller's centre, half the body over the feet
            let centre = [eye[0], eye[1] - dfo_scene::build::EYE_HEIGHT + 0.9, eye[2]];
            let f = EffectsFrame {
                has_player: true,
                outside,
                weather: windfall_weather(w),
                nature_archive: day.nature_archive,
                season,
                climate: day.climate,
                windy_day: wf.windy_day,
                storm: wf.storm,
                gust: wf.current_gust,
                wind_direction: wf.direction,
                dt,
                player_pos: centre,
            };
            let c = self.effects.update(&f, &mut rand);
            self.cues.extend(bus_cues(c));
        }
        self.sim.step(&mut self.effects.flows, dt, &mut rand);
        self.seed = (rand() * u32::MAX as f64) as u32 | 1;
    }

    /// The draw's particles from the camera, in the frame's light (the pass made at the first call).
    pub fn set(
        &mut self,
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        frame_layout: &wgpu::BindGroupLayout,
        cam: &Camera,
        light: &Lighting,
    ) {
        let pass = self.pass.get_or_insert_with(|| {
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
            pass
        });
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
        self.drawn = pass.set(&gpu.device, &frame);
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(p) = self.pass.as_ref().filter(|_| self.drawn > 0) {
            p.draw(pass);
        }
    }
}

/// The model's presentation settings as the effects read them.
fn model_presentation(p: &dfo_hosts::windfall_model::PresentationSettings) -> Presentation {
    Presentation {
        audio_enabled: p.audio_enabled,
        audio_volume: p.audio_volume,
        regular_wind_volume: p.regular_wind_volume,
        gust_volume: p.gust_volume,
        ruffle_volume: p.ruffle_volume,
        leaves_enabled: p.leaves_enabled,
        leaf_amount: p.leaf_amount,
        ambient_leaf_amount: p.ambient_leaf_amount,
        snow_flurries_enabled: p.snow_flurries_enabled,
        snow_flurry_amount: p.snow_flurry_amount,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_hosts::windfall_effects::Src;

    #[test]
    fn a_source_shot_goes_to_the_bus_under_its_clip_key() {
        let play = SrcCue::Play { src: Src::Gust, clip: "gust_01", volume: 0.4, pitch: 1.1 };
        let cues: Vec<Cue> = bus_cues(vec![play, SrcCue::Stop(Src::Ruffle)]).collect();
        assert_eq!(cues, vec![Cue::OneShot { clip: Clip::Key(windfall_clip_key("gust_01")), volume: 0.4, pitch: 1.1 }]);
    }
}
