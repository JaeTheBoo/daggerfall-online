//! pkg-worldhosts-passes: the scene hosts' own draws in dfo-render's new passes. The exterior hosts' frame
//! (hosts/exterior `HostOut`) hands its draws here ([`HostedPasses::feed`]); the world frame sets the passes on the
//! GPU ([`HostedPasses::frame`]) and draws each in its stage ([`HostedPasses::draw`]), where src/scenes/world.js and
//! its hosts draw them:
//!
//! - the creatures (src/scenes/ambientLifeHost.js draw: the bodies with the opaque world, the fireflies' lights last);
//! - the aurora (src/scenes/auroraHost.js draw through scenes/shared.js createSkyController: over the sky);
//! - the jungle's haze (src/scenes/jungleHost.js: the sky's half, over the sky after the aurora);
//! - the New Era (src/scenes/newEraHost.js draw: after the world, the Rocket's place);
//! - the snow's surface (src/scenes/snowfallHost.js draw: with the opaque world, after the ground);
//! - world particles (renderer.js drawWorldParticleEffects): the running effects' streams, none run yet.

use dfo_hosts::ambient::{Kind, AL_INSTANCE_FLOATS};
use dfo_hosts::land::aurora::AuroraDraw;
use dfo_render::aurora_pass::AuroraPass;
use dfo_render::creature_pass::{pixel_span, CreaturePass, KindTables};
use dfo_render::haze_pass::HazePass;
use dfo_render::new_era_pass::{show_lum, NewEraPass, NewEraShow};
use dfo_render::particles_pass::{ParticleEffect, ParticlesPass};
use dfo_render::snow_surface::{SnowSurfacePass, SnowTier};
use dfo_render::{wgpu, Camera, Gpu, Lighting, Stage};

use crate::hosts::exterior::HostOut;

/// src/systems/ambientLife/ambientCast.js AL_KIND_LIST, by id.
const KINDS: [Kind; 15] = [
    Kind::Sparrow,
    Kind::Starling,
    Kind::Crow,
    Kind::Pigeon,
    Kind::Gull,
    Kind::Parrot,
    Kind::Hawk,
    Kind::Vulture,
    Kind::Bat,
    Kind::Butterfly,
    Kind::Rat,
    Kind::Lizard,
    Kind::Squirrel,
    Kind::Crab,
    Kind::Firefly,
];

/// ambientLifePass.js kindTables over dfo-hosts' kinds.
pub fn kind_tables() -> KindTables {
    let mut t = KindTables::default();
    for k in KINDS {
        let (i, look) = (k.id() as usize, k.look());
        t.a[i] = look.a;
        t.b[i] = look.b;
        t.shape[i] = look.shape as u8 as f32;
    }
    t
}

/// What the hosts handed this frame.
#[derive(Default)]
pub struct HostedDraws {
    pub creatures: (Vec<[f32; AL_INSTANCE_FLOATS]>, usize),
    pub aurora: Option<AuroraDraw>,
    pub haze_sky: Option<[f32; 4]>,
    pub haze_law: Option<[f32; 8]>,
    pub new_era: Option<NewEraShow>,
    pub aurora_light: Option<[f64; 3]>,
    pub snow: Vec<SnowTier>,
    /// The New Era's white canvas over the picture (newEraHost.js paint).
    pub canvas: Option<dfo_render::new_era_canvas::CanvasState>,
    pub particles: Vec<ParticleEffect>,
    /// The running Morrowind effects' streams (vfxGpu.js; mwMagicFx.js drawWorldParticleEffects), fed to the
    /// particles pass each frame. shortcut: no app host runs dfo-hosts `events::mw_magic_fx` yet, so none is set.
    pub vfx: Vec<dfo_render::vfx_gpu::VfxGpu>,
}

#[derive(Default)]
pub struct HostedPasses {
    pub draws: HostedDraws,
    creature: Option<CreaturePass>,
    aurora: Option<AuroraPass>,
    haze: Option<HazePass>,
    new_era: Option<NewEraPass>,
    snow: Option<SnowSurfacePass>,
    particles: Option<ParticlesPass>,
    canvas: Option<dfo_render::new_era_canvas::NewEraCanvasPass>,
    drawn: [usize; 7],
}

fn pass_for<T>(slot: &mut Option<T>, want: bool, make: impl FnOnce() -> T) -> Option<&mut T> {
    if want && slot.is_none() {
        *slot = Some(make());
    }
    slot.as_mut()
}

impl HostedPasses {
    /// The exterior hosts' draws, taken out of their frame.
    pub fn feed(&mut self, out: &mut HostOut) {
        let d = &mut self.draws;
        d.creatures = std::mem::take(&mut out.creatures);
        d.aurora = out.aurora.take();
        let haze = out.haze.as_ref();
        d.haze_sky = haze.and_then(|h| h.sky_haze);
        d.haze_law = haze.and_then(|h| h.haze);
        d.new_era = out.new_era.take();
        d.aurora_light = out.aurora_light.take();
        d.snow = std::mem::take(&mut out.snow);
        d.canvas = out.new_era_canvas.take();
    }

    /// auroraHost.js withAuroraLight: the aurora's light added to the night's ambient (the moon's term's, which every
    /// reader of the moonlight takes; here the one ambient the frame lights with).
    pub fn light(&self, lighting: &mut Lighting) {
        if let Some(l) = self.draws.aurora_light {
            (0..3).for_each(|i| lighting.ambient[i] += l[i] as f32);
        }
    }

    /// The passes set for the frame: made the first frame each has something to draw. Answers the draws made.
    pub fn frame(
        &mut self,
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        frame_layout: &wgpu::BindGroupLayout,
        lighting: &Lighting,
        cam: &Camera,
        (width_px, height_px): (u32, u32),
    ) -> usize {
        let dev = &gpu.device;
        let proj_11 = 1.0 / (cam.fov_y_rad * 0.5).tan();
        let d = &mut self.draws;
        let (inst, solid) = (&d.creatures.0, d.creatures.1);
        self.drawn[0] =
            match pass_for(&mut self.creature, !inst.is_empty(), || CreaturePass::new(dev, format, frame_layout)) {
                Some(p) => {
                    // renderer.flatLightAt: the flats' light at the player
                    let l = lighting.flat_tint;
                    let s = lighting.flat_sun;
                    let light = [(l[0] + s[0]).min(1.0), (l[1] + s[1]).min(1.0), (l[2] + s[2]).min(1.0)];
                    p.set(dev, &kind_tables(), inst, solid, light, pixel_span(proj_11, height_px as f32))
                }
                None => 0,
            };
        self.drawn[1] =
            match pass_for(&mut self.aurora, d.aurora.is_some(), || AuroraPass::new(dev, format, frame_layout)) {
                Some(p) => {
                    let a = d.aurora.unwrap_or(AuroraDraw { weight: 0.0, hang: 0.0, seconds: 0.0, fresh: false });
                    usize::from(p.set(dev, a.weight, a.hang, a.seconds, proj_11, height_px as f32))
                }
                None => 0,
            };
        let haze_on = d.haze_sky.is_some_and(|s| s[3] > 0.0);
        self.drawn[2] = match pass_for(&mut self.haze, haze_on, || HazePass::new(dev, format, frame_layout)) {
            Some(p) => usize::from(p.set(dev, d.haze_sky, d.haze_law)),
            None => 0,
        };
        if let Some(show) = &mut d.new_era {
            show.lum = show_lum(Some(lighting.ambient), lighting.sun_scale);
        }
        self.drawn[3] =
            match pass_for(&mut self.new_era, d.new_era.is_some(), || NewEraPass::new(dev, format, frame_layout)) {
                Some(p) => p.set(dev, d.new_era.as_ref(), cam.eye),
                None => 0,
            };
        self.drawn[4] =
            match pass_for(&mut self.snow, !d.snow.is_empty(), || SnowSurfacePass::new(dev, format, frame_layout)) {
                Some(p) => p.set(dev, &d.snow),
                None => 0,
            };
        d.particles = d.vfx.iter().flat_map(dfo_render::particles_pass::effects_of).collect();
        self.drawn[5] = match pass_for(&mut self.particles, !d.particles.is_empty(), || {
            ParticlesPass::new(dev, format, frame_layout)
        }) {
            Some(p) => p.set(dev, &d.particles),
            None => 0,
        };
        self.drawn[6] = match pass_for(&mut self.canvas, d.canvas.is_some(), || {
            dfo_render::new_era_canvas::NewEraCanvasPass::new(dev, format)
        }) {
            Some(p) => p.set(dev, d.canvas.as_ref(), width_px.max(1) as f32, height_px.max(1) as f32),
            None => 0,
        };
        self.drawn.iter().sum()
    }

    /// Each pass in its stage. The frame's bind group 0 must be bound.
    pub fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>) {
        let on = |i: usize| self.drawn[i] > 0;
        match stage {
            Stage::Opaque => {
                if on(4) {
                    self.snow.iter().for_each(|p| p.draw(pass));
                }
                if on(0) {
                    self.creature.iter().for_each(|p| p.draw_bodies(pass));
                }
            }
            Stage::Sky => {
                if on(1) {
                    self.aurora.iter().for_each(|p| p.draw(pass));
                }
                if on(2) {
                    self.haze.iter().for_each(|p| p.draw(pass));
                }
            }
            Stage::Water => {}
            Stage::Flats => {
                if on(3) {
                    self.new_era.iter().for_each(|p| p.draw(pass));
                }
                if on(5) {
                    self.particles.iter().for_each(|p| p.draw(pass));
                }
            }
            Stage::Last => {
                if on(0) {
                    self.creature.iter().for_each(|p| p.draw_lights(pass));
                }
                if on(6) {
                    self.canvas.iter().for_each(|p| p.draw(pass));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tables_are_the_kinds_measures() {
        let t = kind_tables();
        assert_eq!(t.a[Kind::Crow.id() as usize], Kind::Crow.look().a);
        assert_eq!(t.shape[Kind::Rat.id() as usize], 1.0);
        assert_eq!(t.shape[Kind::Firefly.id() as usize], 2.0);
        assert_eq!(t.shape[Kind::Sparrow.id() as usize], 0.0);
        assert_eq!(t.a[15], [0.0; 4]);
    }

    #[test]
    fn the_new_eras_colours_are_the_scenes() {
        use dfo_scene::events::newera as ne;
        let f = |c: [f64; 3]| c.map(|v| v as f32);
        assert_eq!(dfo_render::new_era_pass::NEWERA_BURN, f(ne::NEWERA_BURN));
        assert_eq!(dfo_render::new_era_pass::NEWERA_SMOKE, f(ne::NEWERA_SMOKE));
        assert_eq!(dfo_render::new_era_pass::NEWERA_FIRE, ne::NEWERA_FIRE.map(f));
        assert_eq!(dfo_render::new_era_pass::NEWERA_GLOWS_MAX, ne::NEWERA_DROPS.len());
        assert_eq!(dfo_render::new_era_pass::NEWERA_SKY_CRACKS, ne::NEWERA_SKY_CRACKS as usize);
    }

    #[test]
    fn a_feed_takes_the_hosts_draws() {
        let mut out = HostOut {
            aurora: Some(AuroraDraw { weight: 0.5, hang: 0.4, seconds: 1.0, fresh: true }),
            ..Default::default()
        };
        out.creatures = (vec![[0.0; AL_INSTANCE_FLOATS]; 3], 2);
        let mut h = HostedPasses::default();
        h.feed(&mut out);
        assert!(out.aurora.is_none() && out.creatures.0.is_empty());
        assert_eq!(h.draws.creatures.1, 2);
        assert_eq!(h.draws.aurora.map(|a| a.weight), Some(0.5));
    }
}
