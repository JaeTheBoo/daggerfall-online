//! The world frame hook: once a frame, after the place's own frame (client.rs), the scene hosts that stand beside the
//! renderer's passes are stepped and their passes drawn at their place in the world frame. The order is the JS
//! hosts' (src/scenes/world.js and exterior.js): the opaque world, the sky (the Spire's own sky over it), the water,
//! then the Spire's mist, the Starfall and the Rocket over the water, the flats, the Spire's air with them, and last
//! the Spire's lines and lights. The lights the hosts throw (the star's glow and flash, the storm's flash) join the
//! place's own each frame.
//!
//! What stands here past [`dfo_intent::WorldView`] is a [`WorldScene`]: the relay's event rows once the feed carries
//! them (net-feed-fields.md lists the missing ones), the offline viewer's sample until then.

use dfo_hosts::events::eg_look_draw::{EgLookDraw, Lamp, LookGpu};
use dfo_hosts::events::rocket::{placed_mounds, rocket_look, rocket_show};
use dfo_hosts::events::starfall::{sky_of, star_flash, star_glow, SkyPhase, StarInSky};
use dfo_hosts::lightning::{StormFrame, StormLights, StormPlayer};
use dfo_render::lights::nearest_lights;
use dfo_render::renderer::MAX_POINT_LIGHTS;
use dfo_render::rocket::RocketPass;
use dfo_render::starfall::{StarSky, StarfallPass, STAR_FALL_COLOR};
use dfo_render::{wgpu, Camera, Fog, Gpu, Lighting, PointLight, Stage, WorldPasses};
use dfo_scene::build::EYE_HEIGHT;
use dfo_scene::elite::atmos::eg_atmos_of;
use dfo_scene::events::rocket::{
    rocket_flights, rocket_jet_scale, rocket_mounds, rocket_phase, ROCKET_JET_CHUNKS, ROCKET_RAIN_N, ROCKET_RAIN_SPEED,
};
use serde_json::Value;

/// The Rocket's stage: the moment it was staged (ms, the relay's clock) and the point of the world's grid its mounds
/// stand round (scene metres, x and z).
#[derive(Clone, Debug, PartialEq)]
pub struct Rocket {
    pub at_ms: f64,
    pub anchor: [f64; 2],
}

/// The Elite Gate circle the eye stands in: its seed, number and span decree, its five halls' specs and their lamps.
#[derive(Clone, Debug, PartialEq)]
pub struct EliteCircle {
    pub seed: u32,
    pub c: f64,
    pub geo: i32,
    pub specs: Vec<Value>,
    pub lamps: Vec<Lamp>,
}

/// What stands in the world beside the place, the mobiles and the weather.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldScene {
    pub stars: Vec<StarInSky>,
    pub rocket: Option<Rocket>,
    pub elite: Option<EliteCircle>,
    /// A ground strike this many metres east, held at its first peak (lightning.js's `?bolttest` door); 0 is none.
    pub bolt_test: f64,
}

/// The hosts' passes and the frame's lights.
pub struct WorldFrame {
    format: wgpu::TextureFormat,
    pub scene: WorldScene,
    /// The place's lighting with the hosts' lights joined: the frame draws with this.
    pub lighting: Lighting,
    starfall: Option<StarfallPass>,
    stars_drawn: usize,
    rocket: Option<RocketPass>,
    rocket_anchor: Option<[f64; 2]>,
    rocket_drawn: usize,
    elite: EgLookDraw,
    elite_on: bool,
    storm: StormLights,
}

impl WorldFrame {
    pub fn new(format: wgpu::TextureFormat) -> WorldFrame {
        WorldFrame {
            format,
            scene: WorldScene::default(),
            lighting: Lighting::default(),
            starfall: None,
            stars_drawn: 0,
            rocket: None,
            rocket_anchor: None,
            rocket_drawn: 0,
            elite: EgLookDraw::new(false),
            elite_on: false,
            storm: StormLights::default(),
        }
    }

    /// Step the hosts for this frame: `base` the place's lighting, `now_ms` the clock, `weather` the world's word,
    /// `size` the world image in pixels. Answers how many host things will draw.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        gpu: &Gpu,
        frame_layout: &wgpu::BindGroupLayout,
        base: &Lighting,
        cam: &Camera,
        now_ms: f64,
        weather: &str,
        size: (u32, u32),
    ) -> usize {
        let eye = cam.eye.map(|v| v as f64);
        let feet = [eye[0], eye[1] - EYE_HEIGHT, eye[2]];
        // shortcut: no ground height query on the place yet, so a ring and a mound stand at the feet's height.
        let ground = |_: f64, _: f64| None;
        let mut lighting = base.clone();
        let mut lights: Vec<PointLight> = Vec::new();
        let point = |at: [f64; 3], range: f64, color: [f32; 3]| PointLight {
            pos: at.map(|v| v as f32),
            range: range as f32,
            color,
        };

        // The Starfall: the sky's list and the stone's glow and the landing's flash (starfallHost.js frame).
        let mut sky = StarSky::default();
        for s in &self.scene.stars {
            sky_of(s, now_ms, eye, &ground, &mut sky);
            if matches!(s.phase, SkyPhase::Fallen | SkyPhase::After) {
                if let Some((at, r)) = star_flash(s.heart, feet, now_ms - s.fall_at) {
                    lights.push(point(at, r, STAR_FALL_COLOR));
                }
                if let Some((at, r)) = star_glow(s.heart, feet, s.fade <= 0.0) {
                    lights.push(point(at, r, STAR_FALL_COLOR));
                }
            }
        }
        self.stars_drawn = if self.scene.stars.is_empty() && self.starfall.is_none() {
            0
        } else {
            let pass = self.starfall.get_or_insert_with(|| StarfallPass::new(&gpu.device, self.format, frame_layout));
            pass.set(&gpu.device, &sky, now_ms / 1000.0)
        };

        // The Rocket: its mounds round the anchor, its show by the cycle (rocketHost.js frame and draw).
        self.rocket_drawn = 0;
        if let Some(r) = self.scene.rocket.clone() {
            let format = self.format;
            let pass = self.rocket.get_or_insert_with(|| {
                let mut p = RocketPass::new(&gpu.device, format, frame_layout, &rocket_look());
                let mut seed = 0x2545_f491u32;
                let mut rng = move || {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    seed as f64 / u32::MAX as f64
                };
                p.set_rain(&gpu.device, ROCKET_RAIN_N, ROCKET_RAIN_SPEED, &mut rng);
                p
            });
            if self.rocket_anchor != Some(r.anchor) {
                let mounds = placed_mounds(&rocket_mounds(r.anchor[0], r.anchor[1]), [0.0, 0.0], feet[1], &ground);
                pass.set_mounds(&gpu.device, &mounds, ROCKET_JET_CHUNKS);
                self.rocket_anchor = Some(r.anchor);
            }
            let since = (now_ms - r.at_ms) / 1000.0;
            let ph = rocket_phase(since);
            let flights = rocket_flights(r.at_ms, ph.cycle);
            let jet = rocket_jet_scale(ph.jet, ph.frenzy);
            let light = (lighting.ambient, lighting.sun_scale);
            let show = rocket_show(&flights, ph.t, ph.rise, jet, ph.frenzy, since, eye, light);
            self.rocket_drawn = pass.set(&gpu.device, &show);
        }

        // The Elite Spire's look (egLookDraw.js): the band's sky, the mist, the air, the lines; its fog over the frame.
        self.elite_on = false;
        if let Some(e) = &self.scene.elite {
            let g = LookGpu { gpu, format: self.format, frame_layout };
            self.elite.set_circle(&g, e.seed, e.c, e.geo, e.specs.clone(), &|_, _| 1, e.lamps.clone());
            let band = self.elite.state().band as i32;
            let atmos = eg_atmos_of(band);
            let fog = atmos.fog_color.map(|v| v as f32);
            lighting.fog = Fog::Exp { density: atmos.fog_density as f32 };
            lighting.fog_color = fog;
            let s = now_ms / 1000.0;
            let (w, h) = (size.0 as f32, size.1 as f32);
            // The paint first: a new band's whole map is painted at once, so its first frame already has a sky.
            self.elite.paint_sky(&g, true, s);
            self.elite.prep_sky(&g, s, Some(fog), 1.0);
            let mut on = self.elite.prep_under(&g, eye, s);
            on |= self.elite.prep_air(&g, eye, s, Some(fog), true, false, &[], cam.proj()[5], w, h);
            on |= self.elite.prep_over(&g, s, None, w, h, &[]);
            self.elite_on = on || self.elite.state().sky;
            lights.extend(e.lamps.iter().map(|l| point(l.at, 8.0, l.color.map(|c| c as f32))));
        }

        // The storm overhead (lightning.js createStormLights): its flash lights the frame.
        let storm = matches!(weather, "thunder" | "storm") || self.scene.bolt_test > 0.0;
        if storm {
            let f = StormFrame {
                seconds: now_ms / 1000.0,
                eye,
                eye_height: EYE_HEIGHT,
                distant: &[],
                // shortcut: no lightning player strikes reach the app (the sound side owns it); only the test door.
                player: Some(StormPlayer { strikes: 0, last_roll: false }),
                shown: true,
                test: self.scene.bolt_test,
            };
            if let (_, Some(flash)) = self.storm.frame(&f) {
                lights.push(point(flash.at, flash.range, flash.color.map(|c| c as f32)));
            }
        }

        // The place's lights first (the hand's torch rides first), then the hosts' nearest the eye.
        let room = MAX_POINT_LIGHTS.saturating_sub(lighting.points.len());
        lighting.points.extend(nearest_lights(&lights, cam.eye, room, 0.0));
        self.lighting = lighting;
        self.stars_drawn + self.rocket_drawn + self.elite_on as usize
    }
}

impl WorldPasses for WorldFrame {
    fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>) {
        match stage {
            Stage::Opaque => {}
            Stage::Sky if self.elite_on => self.elite.draw_sky(pass),
            Stage::Water => {
                if self.elite_on {
                    self.elite.draw_under(pass);
                }
                if self.stars_drawn > 0 {
                    if let Some(p) = &self.starfall {
                        p.draw(pass);
                    }
                }
                if self.rocket_drawn > 0 {
                    if let Some(p) = &self.rocket {
                        p.draw(pass);
                    }
                }
            }
            Stage::Flats if self.elite_on => self.elite.draw_air(pass),
            Stage::Last if self.elite_on => {
                self.elite.draw_over(pass);
                self.elite.draw_lights(pass);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_world_draws_nothing_and_keeps_the_place_lights() {
        let Ok(gpu) = Gpu::headless() else { return };
        let r = dfo_render::Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
        let mut w = WorldFrame::new(dfo_render::OFFSCREEN_FORMAT);
        let base =
            Lighting { points: vec![PointLight { pos: [0.0; 3], range: 5.0, color: [1.0; 3] }], ..Lighting::default() };
        let cam = Camera::new(1.0);
        assert_eq!(w.frame(&gpu, r.frame_layout(), &base, &cam, 0.0, "", (64, 64)), 0);
        assert_eq!(w.lighting, base);
    }

    #[test]
    fn a_fallen_star_lights_the_frame_and_draws_its_beacon() {
        let Ok(gpu) = Gpu::headless() else { return };
        let r = dfo_render::Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
        let mut w = WorldFrame::new(dfo_render::OFFSCREEN_FORMAT);
        w.scene.stars.push(StarInSky {
            phase: SkyPhase::Fallen,
            heart: [0.0, 0.0, 20.0],
            omen_at: 0.0,
            streak_at: 1000.0,
            fall_at: 2000.0,
            bearing: 0.0,
            known: true,
            fade: 1.0,
            held: false,
        });
        let mut cam = Camera::new(1.0);
        cam.eye = [0.0, EYE_HEIGHT as f32, 0.0];
        let n = w.frame(&gpu, r.frame_layout(), &Lighting::default(), &cam, 2500.0, "", (64, 64));
        assert!(n > 0, "the beacon, the flash and the ring draw");
        assert_eq!(w.lighting.points.len(), 2, "the landing's flash and the stone's glow");
    }

    #[test]
    fn the_rocket_and_the_spire_draw_when_staged() {
        let Ok(gpu) = Gpu::headless() else { return };
        let r = dfo_render::Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
        let mut w = WorldFrame::new(dfo_render::OFFSCREEN_FORMAT);
        w.scene.rocket = Some(Rocket { at_ms: 0.0, anchor: [0.0, 0.0] });
        let cam = Camera::new(1.0);
        assert!(w.frame(&gpu, r.frame_layout(), &Lighting::default(), &cam, 30_000.0, "", (64, 64)) > 0);
        w.scene.rocket = None;
        w.scene.elite = Some(crate::world::scenes::sample_circle());
        w.frame(&gpu, r.frame_layout(), &Lighting::default(), &cam, 1000.0, "", (64, 64));
        assert!(matches!(w.lighting.fog, Fog::Exp { .. }), "the Spire's fog");
    }
}
