//! The world frame hook: once a frame, after the place's own frame (client.rs), the scene hosts that stand beside the
//! renderer's passes are stepped and their passes drawn at their place in the world frame. The order is the JS
//! hosts' (src/scenes/world.js and src/scenes/exterior.js): the opaque world, the sky (the Spire's own sky over it), the water,
//! then the Spire's mist, the flats, the Spire's air with them, the Starfall and the Rocket after every flat, and
//! last the Spire's lines and lights. The lights the hosts throw (the star's glow and flash, the storm's flash) join the
//! place's own each frame.
//!
//! What stands here past [`dfo_intent::WorldView`] is a [`WorldScene`]: the relay's event rows once the feed carries
//! them (net-feed-fields.md lists the missing ones), the offline viewer's sample until then.

use dfo_events::elite::foes::elite_glow;
use dfo_hosts::events::eg_look_draw::{EgLookDraw, Lamp, LookGpu};
use dfo_hosts::events::rocket::{mound_key, placed_mounds, rocket_look, rocket_show};
use dfo_hosts::events::starfall::{sky_of, star_flash, star_glow, SkyPhase, StarInSky};
use dfo_hosts::hit_flash::{batch_glint, batch_hit_flash, HitWatch};
use dfo_hosts::lightning::{StormFrame, StormLights, StormPlayer};
use dfo_render::bolts::{BoltDraw, BoltView, BoltsPass, BOLT_SEEN_M};
use dfo_render::grass_art::GrassArt;
use dfo_render::lab_grass::{AtFn, FieldOptions, GrassAsk, GrassField, GrassFog, GrassFrame, GrassStyle, LabGrassPass};
use dfo_render::lights::nearest_lights;
use dfo_render::renderer::MAX_POINT_LIGHTS;
use dfo_render::rocket::RocketPass;
use dfo_render::starfall::{StarSky, StarfallPass, STAR_FALL_COLOR};
use dfo_render::{wgpu, Camera, FlatFx, Fog, Gpu, Lighting, PointLight, Stage, WorldPasses};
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

/// A foe's tells as the relay would row them (net-feed-fields.md): its health as last sent, whether it is an elite
/// (and a staff event's boss) with its pulse's phase, and a wind-up's glint (rgb, strength).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FoeTells {
    /// The client that owns it: two owners can share a number, so a foe is `(owner, id)`.
    pub owner: String,
    pub id: u64,
    pub health: Option<f64>,
    pub elite: bool,
    pub staff_boss: bool,
    pub phase: f64,
    pub glint: Option<[f64; 4]>,
    /// pkg-dungeon: the body's fate the runner told (`bg`), 0 while it lies.
    pub bg: u8,
    /// pkg-winrows-relayfeeds: the World of Daggerfall site its owner said it stood for (the frame's `st`).
    pub site: Option<String>,
}

/// What stands in the world beside the place, the mobiles and the weather.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldScene {
    pub stars: Vec<StarInSky>,
    pub rocket: Option<Rocket>,
    pub elite: Option<EliteCircle>,
    /// A ground strike this many metres east, held at its first peak (src/systems/lightning.js's `?bolttest` door); 0 is none.
    pub bolt_test: f64,
    pub foes: Vec<FoeTells>,
    /// The place and clock WindMod (Windfall's wind) reads.
    pub wind: Option<super::wind::WindDay>,
    /// The Gate's court floors and the telegraphs on them.
    pub gate: Option<super::telegraph::GateFloor>,
    /// The foes' wound-up blows (src/render/foeTelegraph.js draws their marks).
    pub blows: Vec<super::telegraph::SceneBlow>,
    /// The dungeon's Delve sites near the eye and the marks on their floors (delvePieces.js).
    pub delve: Vec<super::telegraph::DelveFloor>,
    /// The player's running technique, for its ground marks (combat/techniques.js techniqueMarks): a Volley falling.
    pub tech_act: Option<super::telegraph::TechAct>,
    /// The technique key's runner (dfo-rulesn, techniques.js stepTechnique's aim and stepAct's swing): its held aim
    /// and its swing draw their marks.
    pub tech: dfo_rulesn::technique_run::TechRunner<dfo_combat::technique::aim::AimTarget>,
    /// The foes' feet as the aim's target indexes them.
    pub tech_foes: Vec<Option<[f64; 3]>>,
    /// The siege, the dragon, the camps, the lighthouses and the deck fires (sections.rs).
    pub sections: super::sections::SectionRows,
    /// Come Sail Away's boats standing in the world (the relay's boat rows once the feed carries them).
    pub boats: Vec<super::boats::SeaBoat>,
}

/// The place's ground at a scene point (x, z), for what stands on it: the drawn height and normal, and the grass's
/// keep and root colour (src/scenes/world.js frameGrass).
pub trait GroundQuery {
    fn height(&self, x: f64, z: f64) -> Option<f64>;
    fn normal(&self, x: f64, z: f64) -> Option<[f64; 3]>;
    fn grass(&self, x: f64, z: f64) -> Option<f64>;
    fn colour(&self, x: f64, z: f64) -> Option<[f64; 3]>;
    /// The jungle floor's keep (src/scenes/world.js `keep(x, z, true)`: its records, grass and dirt); a ground with no
    /// floor set answers the meadow's.
    fn floor(&self, x: f64, z: f64) -> Option<f64> {
        self.grass(x, z)
    }
    /// Deep Waters' baked pixels (none where the place has no sea).
    fn deep(&self) -> Vec<super::deep::DeepEntry<'_>> {
        Vec::new()
    }
}

impl GroundQuery for crate::exterior::Ground {
    fn height(&self, x: f64, z: f64) -> Option<f64> {
        self.height_at(x, z)
    }
    fn normal(&self, x: f64, z: f64) -> Option<[f64; 3]> {
        self.normal_at(x, z)
    }
    fn grass(&self, x: f64, z: f64) -> Option<f64> {
        self.grass_at(x, z)
    }
    fn floor(&self, x: f64, z: f64) -> Option<f64> {
        self.floor_at(x, z)
    }
    fn colour(&self, x: f64, z: f64) -> Option<[f64; 3]> {
        self.grass_colour(x, z)
    }
    fn deep(&self) -> Vec<super::deep::DeepEntry<'_>> {
        self.deep_pixels()
    }
}

/// The lab's grass: its pass and the field that fills it.
struct Grass {
    pass: LabGrassPass,
    field: GrassField,
}

/// The jungle floor's feed (hosts::exterior2::jungle_floor, src/scenes/jungleFloorHost.js): its art, taken when its
/// pass is made, its field's options, and which scene points it claims (the meadow keeps out of those).
pub struct FloorFeed {
    pub art: Option<GrassArt>,
    pub options: FieldOptions,
    pub claims: Box<dyn FnMut(f64, f64) -> bool>,
}

/// The grass field's clock: ms since it was made.
fn grass_clock() -> Box<dyn Fn() -> f64> {
    let start = std::time::Instant::now();
    Box::new(move || start.elapsed().as_secs_f64() * 1000.0)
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
    /// The mounds' key (`mound_key`): the traveller's cell and the scene's origin in the world.
    rocket_anchor: Option<String>,
    rocket_drawn: usize,
    elite: EgLookDraw,
    elite_on: bool,
    storm: StormLights,
    bolts: Option<BoltsPass>,
    bolts_drawn: usize,
    grass: Option<Grass>,
    grass_on: bool,
    /// The jungle floor's feed, and its second field beside the meadow's (made once the feed's art arrives).
    pub floor: Option<FloorFeed>,
    floor_grass: Option<Grass>,
    watches: std::collections::HashMap<(String, u64), HitWatch>,
    /// Each foe's tells on its flat batch this frame (src/systems/hitFlash.js): the client writes them to its batch.
    pub foe_fx: std::collections::HashMap<u64, FlatFx>,
    wind: Option<super::wind::Wind>,
    last_ms: Option<f64>,
    telegraph: Option<dfo_render::gate_telegraph::TelegraphPass>,
    telegraphs: usize,
    delve_telegraph: Option<dfo_render::gate_telegraph::TelegraphPass>,
    delve_marks: usize,
    foe_telegraph: Option<dfo_render::foe_telegraph::FoeTelegraphPass>,
    foe_marks: usize,
    /// The player's telegraph contrast (systems/uiPrefs.js `telegraphContrast`): the bolder foe marks.
    pub telegraph_contrast: bool,
    /// The party ping's routes this frame (partyPingDraw.js): each ribbon's triangles, colour and alpha.
    pub ping_ribbons: Vec<dfo_render::ping_route::Ribbon>,
    ping_route: Option<dfo_render::ping_route::PingRoutePass>,
    ping_routes: usize,
    deep: Option<super::deep::Deep>,
    /// The sea's top where the place has one (the client's water sheets): Deep Waters reads it.
    pub sea: Option<f32>,
    pub sections: super::sections::Sections,
    pub(crate) boats: Option<super::boats::Boats>,
    /// pkg-worldhosts: the yards' and fissures' meshes (yard_draw.rs) and this frame's views, joined to the towers'.
    pub yard_draws: super::yard_draw::YardDraws,
    pub yard_views: Vec<dfo_render::movers::MeshView>,
    boats_ms: Option<f64>,
    /// Views of the lighthouses' towers were set with no boats (so the list is cleared when they go).
    towers_shown: bool,
    // pkg-worldhosts-passes
    /// The scene hosts' draws in dfo-render's creature, aurora, haze, New Era, snow and particle passes.
    pub hosted: super::hosted::HostedPasses,
    // pkg-winrows-wtworld: the Rocket's voice and what it owes the client this frame
    rocket_voice: super::rocket_voice::RocketVoice,
    rocket_out: super::rocket_voice::VoiceOut,
    // pkg-worldhosts-passes end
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
            bolts: None,
            bolts_drawn: 0,
            grass: None,
            grass_on: false,
            floor: None,
            floor_grass: None,
            watches: Default::default(),
            foe_fx: Default::default(),
            wind: None,
            last_ms: None,
            telegraph: None,
            telegraphs: 0,
            delve_telegraph: None,
            delve_marks: 0,
            foe_telegraph: None,
            foe_marks: 0,
            telegraph_contrast: false,
            ping_ribbons: Vec::new(),
            ping_route: None,
            ping_routes: 0,
            deep: None,
            sea: None,
            sections: Default::default(),
            boats: None,
            boats_ms: None,
            yard_draws: Default::default(),
            yard_views: Vec::new(),
            towers_shown: false,
            hosted: Default::default(),
            rocket_voice: Default::default(), // pkg-winrows-wtworld
            rocket_out: Default::default(),   // pkg-winrows-wtworld
        }
    }

    /// The hosts that run every client frame, drawn or not (src/scenes/windfallHost.js frame on the game's seconds): `eye` the
    /// camera, `weather` the world's word, `outside` whether the eye stands on open ground.
    pub fn step_world(&mut self, now_ms: f64, eye: [f32; 3], weather: &str, outside: bool) {
        let dt = self.last_ms.map_or(0.0, |t| ((now_ms - t) / 1000.0).clamp(0.0, 0.25));
        self.last_ms = Some(now_ms);
        if let Some(day) = &self.scene.wind {
            let w = self.wind.get_or_insert_with(super::wind::Wind::default);
            w.step(day, outside, weather, eye.map(|v| v as f64), dt);
        }
        // pkg-winrows-wtworld: rocketHost.js frame, every client frame drawn or not
        let o = self.rocket_voice.step(self.scene.rocket.as_ref(), now_ms, eye.map(|v| v as f64), dt);
        self.rocket_out.cues.extend(o.cues);
        self.rocket_out.says.extend(o.says);
        self.rocket_out.made.extend(o.made);
    }

    /// The hosts' sounds since the last call, for the audio bus.
    pub fn take_cues(&mut self) -> Vec<dfo_audio::cues::Cue> {
        let mut cues = self.wind.as_mut().map_or_else(Vec::new, |w| std::mem::take(&mut w.cues));
        cues.append(&mut self.rocket_out.cues); // pkg-winrows-wtworld
        cues
    }

    // pkg-winrows-wtworld
    /// The Rocket's owed lines and its made samples, handed to the host frame's `says` and `made`.
    pub fn take_rocket_words(&mut self, says: &mut Vec<String>, made: &mut Vec<(String, Vec<f32>, f64)>) {
        says.append(&mut self.rocket_out.says);
        made.append(&mut self.rocket_out.made);
    }

    /// A new place: the grass field grown on the last one's ground is dropped.
    pub fn new_place(&mut self) {
        self.grass = None;
        // the floor's pass is kept; its field is made again with the meadow's (jungleFloorHost.js pair)
        if let (Some(f), Some(feed)) = (self.floor_grass.as_mut(), self.floor.as_ref()) {
            f.field = GrassField::new(&mut f.pass, feed.options, grass_clock());
        }
    }

    /// The foes' tells for `now_ms` (src/systems/hitFlash.js, src/systems/eliteFoes.js): a hit flash off the health's drop, an
    /// elite's pulse, a wind-up's glint. Stepped every client frame, drawn or not, so no drop is missed.
    pub fn step_tells(&mut self, now_ms: f64) {
        let secs = now_ms / 1000.0;
        self.watches.retain(|(o, id), _| self.scene.foes.iter().any(|f| f.id == *id && f.owner == *o));
        self.foe_fx.clear();
        for f in &self.scene.foes {
            let hit = batch_hit_flash(self.watches.entry((f.owner.clone(), f.id)).or_default().step(f.health, secs));
            let glow = elite_glow(f.elite, f.staff_boss, secs, f.phase) as f32;
            let fx = FlatFx {
                hit_flash: hit as f32,
                elite_glow: glow,
                // setBatchEliteGlow: the embers' clock runs only while it glows
                elite_time: if glow > 0.0 { (secs % 3600.0) as f32 } else { 0.0 },
                glint: batch_glint(f.glint).map_or([0.0; 4], |g| g.map(|v| v as f32)),
            };
            if fx != FlatFx::default() {
                self.foe_fx.insert(f.id, fx);
            }
        }
    }

    /// Step the hosts for this frame: `base` the place's lighting, `now_ms` the clock, `weather` the world's word,
    /// `size` the world image in pixels, `land` the place's ground (None indoors or on a place with none). Answers
    /// how many host things will draw.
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
        land: Option<&dyn GroundQuery>,
    ) -> usize {
        let eye = cam.eye.map(|v| v as f64);
        let feet = [eye[0], eye[1] - EYE_HEIGHT, eye[2]];
        // The ring and the mounds stand on the drawn ground; with none (a hall, a dungeon) at the feet's height.
        let ground = |x: f64, z: f64| land.and_then(|g| g.height(x, z));
        let mut lighting = base.clone();
        let mut lights: Vec<PointLight> = Vec::new();
        let point = |at: [f64; 3], range: f64, color: [f32; 3]| PointLight {
            pos: at.map(|v| v as f32),
            range: range as f32,
            color,
        };

        // The Starfall: the sky's list and the stone's glow and the landing's flash (src/scenes/starfall/starfallHost.js frame).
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

        // The Rocket: its mounds round the anchor, its show by the cycle (src/scenes/rocketHost.js frame and draw).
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
            // the traveller's place in the world (rocketHost.js placeMounds: the feet plus the origin's anchor)
            let (o, a) = (r.anchor, [feet[0] + r.anchor[0], feet[2] + r.anchor[1]]);
            let key = mound_key(a, o);
            if self.rocket_anchor.as_ref() != Some(&key) {
                let mounds = placed_mounds(&rocket_mounds(a[0], a[1]), o, feet[1], &ground);
                pass.set_mounds(&gpu.device, &mounds, ROCKET_JET_CHUNKS);
                self.rocket_anchor = Some(key);
            }
            let since = (now_ms - r.at_ms) / 1000.0;
            let ph = rocket_phase(since);
            let flights = rocket_flights(r.at_ms, ph.cycle);
            let jet = rocket_jet_scale(ph.jet, ph.frenzy);
            let light = (lighting.ambient, lighting.sun_scale);
            let show = rocket_show(&flights, ph.t, ph.rise, jet, ph.frenzy, since, eye, light);
            self.rocket_drawn = pass.set(&gpu.device, &show);
        }

        // The Elite Spire's look (src/scenes/eliteGates/egLookDraw.js): the band's sky, the mist, the air, the lines; its fog over the frame.
        self.elite_on = false;
        if let Some(e) = &self.scene.elite {
            let g = LookGpu { gpu, format: self.format, frame_layout };
            self.elite.set_circle(&g, e.seed, e.c, e.geo, e.specs.clone(), &|_, _| 1, e.lamps.clone());
            // The lamps here are the halos' only: they light the hall as the place's own lights (load_models).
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
        }

        // The storm overhead (src/systems/lightning.js createStormLights): its flash lights the frame.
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
            let (bolts, flash) = self.storm.frame(&f);
            if let Some(flash) = flash {
                lights.push(point(flash.at, flash.range, flash.color.map(|c| c as f32)));
            }
            // The channels themselves (src/render/lightningBolts.js), from the eye the view was built from.
            let draws: Vec<BoltDraw> = (bolts.iter())
                .map(|b| BoltDraw {
                    segs: &b.segs,
                    bright: b.bright as f32,
                    color: b.color.map(|c| c.map(|v| v as f32)),
                })
                .collect();
            let pass = self.bolts.get_or_insert_with(|| BoltsPass::new(&gpu.device, self.format, frame_layout));
            let view = BoltView { proj5: cam.proj()[5].abs(), far: cam.far, view_h: size.1 as f32, seen: BOLT_SEEN_M };
            self.bolts_drawn = pass.set(&gpu.device, &draws, view);
        } else {
            self.bolts_drawn = 0;
        }

        let rows = &self.scene.sections;
        lights.extend(self.sections.frame(gpu, self.format, frame_layout, rows, eye, feet, now_ms));
        // pkg-worldhosts-passes
        self.hosted.light(&mut lighting);
        self.hosted.frame(gpu, self.format, frame_layout, &lighting, cam, size);
        // The place's lights first (the hand's torch rides first), then the hosts' nearest the eye.
        let room = MAX_POINT_LIGHTS.saturating_sub(lighting.points.len());
        lighting.points.extend(nearest_lights(&lights, cam.eye, room, 0.0));
        self.lighting = lighting;
        self.grass_on = land.is_some_and(|g| self.grow_grass(gpu, g, cam, now_ms, size.1));
        if let Some(w) = self.wind.as_mut().filter(|_| self.scene.wind.is_some()) {
            w.set(gpu, self.format, frame_layout, cam, &self.lighting);
        }
        let wind = self.wind.as_ref().filter(|_| self.scene.wind.is_some()).map_or(0, |w| w.drawn);
        self.telegraphs = match &self.scene.gate {
            Some(g) => super::telegraph::set(&mut self.telegraph, gpu, self.format, frame_layout, g, size.1 as f32),
            None => 0,
        };
        self.delve_marks = if self.scene.delve.is_empty() {
            0
        } else {
            let (fmt, floors) = (self.format, &self.scene.delve);
            super::telegraph::set_delve(&mut self.delve_telegraph, gpu, fmt, frame_layout, floors, size.1 as f32)
        };
        let mut marks = super::telegraph::foe_marks(&self.scene.blows, now_ms / 1000.0, feet);
        // the player's own marks right after the foes' (renderer.drawFoeTelegraphs' second call)
        marks.extend(super::telegraph::runner_marks(
            now_ms / 1000.0,
            &self.scene.tech,
            &self.scene.tech_foes,
            self.scene.tech_act,
        ));
        self.foe_marks = if marks.is_empty() {
            0
        } else {
            let fmt = self.format;
            let pass = self.foe_telegraph.get_or_insert_with(|| {
                dfo_render::foe_telegraph::FoeTelegraphPass::new(&gpu.device, fmt, frame_layout)
            });
            // shortcut: no snow rise reaches the frame (render/snowfallGlsl.js snowSurfaceRise); a dungeon has none
            pass.set(&gpu.device, &marks, self.telegraph_contrast, 0.0)
        };
        self.ping_routes = if self.ping_ribbons.is_empty() {
            0
        } else {
            let fmt = self.format;
            let pass = self
                .ping_route
                .get_or_insert_with(|| dfo_render::ping_route::PingRoutePass::new(&gpu.device, fmt, frame_layout));
            pass.set(&gpu.device, &self.ping_ribbons)
        };
        // Deep Waters outdoors (src/scenes/deepWater/deepWatersHost.js: the exterior hosts build it, not the interiors or dungeons).
        if let Some(land) = land {
            let deep = self.deep.get_or_insert_with(|| super::deep::Deep::new(gpu, self.format));
            deep.stand(&land.deep());
            deep.step(gpu, cam, &self.lighting, self.sea, now_ms);
        }
        let hosts = self.stars_drawn + self.rocket_drawn + self.elite_on as usize + self.grass_on as usize;
        hosts + self.bolts_drawn + wind + self.telegraphs + self.delve_marks + self.foe_marks + self.ping_routes
    }

    /// The boats after [`WorldFrame::frame`] (they put meshes, views and flats on the renderer, and their lanterns join
    /// the frame's lights): `arena2` where their classic models and pictures are read. Answers how many parts drew.
    pub fn step_boats(
        &mut self,
        gpu: &Gpu,
        renderer: &mut dfo_render::Renderer,
        arena2: Option<&std::path::Path>,
        cam: &Camera,
        now_ms: f64,
        height: u32,
    ) -> Result<usize, String> {
        let Some(arena2) = arena2 else { return Ok(0) };
        // the lighthouses' towers share the renderer's view list with the boats
        let mut towers = self.sections.towers(gpu, renderer, &self.scene.sections.lighthouses)?;
        // pkg-worldhosts: the yards' timber and the fissures share the list
        towers.extend(self.yard_views.iter().cloned());
        towers.extend(self.sections.broker_cage.views(gpu, renderer, self.scene.sections.broker.as_ref())?); // pkg-panels-trade
        if self.scene.boats.is_empty() && self.boats.is_none() {
            if !towers.is_empty() || std::mem::take(&mut self.towers_shown) {
                renderer.set_views(gpu, &towers);
            }
            self.towers_shown = !towers.is_empty();
            return Ok(towers.len());
        }
        let dt = self.boats_ms.map_or(0.0, |t| ((now_ms - t) / 1000.0).clamp(0.0, 0.25));
        self.boats_ms = Some(now_ms);
        let boats = self.boats.get_or_insert_with(|| super::boats::Boats::new(arena2.to_path_buf()));
        // shortcut: the city lights' switch reads the sun's absence, not the clock's lamp hours (worldTick's).
        let night = self.lighting.sun_scale <= 0.0;
        boats.step(gpu, renderer, &self.scene.boats, &towers, cam, height, dt, night, &mut self.lighting)
    }

    /// src/scenes/world.js frameGrass: the field filled round the eye a few cells a frame, rooted on `land`'s grass tiles, then
    /// the frame's view and light (this frame's, the hosts' lights joined). Answers whether a blade draws.
    fn grow_grass(&mut self, gpu: &Gpu, land: &dyn GroundQuery, cam: &Camera, now_ms: f64, height: u32) -> bool {
        let format = self.format;
        // the jungle floor's pass, made once its art is fed; the meadow's field placed again, keeping out of it
        if let Some(feed) = self.floor.as_mut() {
            if let Some(art) = feed.art.take() {
                let mut pass = LabGrassPass::with_art(&gpu.device, &gpu.queue, format, &art);
                let field = GrassField::new(&mut pass, feed.options, grass_clock());
                self.floor_grass = Some(Grass { pass, field });
                self.grass = None;
            }
        }
        let g = self.grass.get_or_insert_with(|| {
            let mut pass = LabGrassPass::new(&gpu.device, &gpu.queue, format);
            let field = GrassField::new(&mut pass, FieldOptions::default(), grass_clock());
            Grass { pass, field }
        });
        let mut claims = self.floor.as_mut().filter(|_| self.floor_grass.is_some()).map(|f| &mut f.claims);
        let mut colour = |x: f64, z: f64| land.colour(x, z);
        let mut slope = |x: f64, z: f64| land.normal(x, z);
        let (ex, ez) = (cam.eye[0] as f64, cam.eye[2] as f64);
        {
            let mut keep = |x: f64, z: f64| {
                if claims.as_mut().is_some_and(|c| c(x, z)) {
                    return None;
                }
                land.grass(x, z)
            };
            let mut ask = GrassAsk {
                keep: &mut keep,
                ground: Some(&mut colour as AtFn),
                slope: Some(&mut slope as AtFn),
                height: FieldOptions::default().height,
            };
            g.field.update(ex, ez, &mut ask, &mut g.pass);
        }
        if let (Some(f), Some(c)) = (self.floor_grass.as_mut(), claims.as_mut()) {
            let mut keep = |x: f64, z: f64| if c(x, z) { land.floor(x, z) } else { None };
            let mut ask = GrassAsk {
                keep: &mut keep,
                ground: Some(&mut colour as AtFn),
                slope: Some(&mut slope as AtFn),
                height: FieldOptions::default().height,
            };
            f.field.update(ex, ez, &mut ask, &mut f.pass);
        }
        let l = &self.lighting;
        let fog = match l.fog {
            Fog::Off => None,
            Fog::Linear { start, end } => Some((1, 0.0, [start, end])),
            Fog::Exp { density } => Some((2, density, [0.0; 2])),
            Fog::Exp2 { density } => Some((3, density, [0.0; 2])),
        };
        let frame = GrassFrame {
            vp: dfo_render::camera::multiply(&cam.proj(), &cam.view()),
            eye: cam.eye,
            time: (now_ms / 1000.0) as f32,
            sun_dir: l.light_dir,
            sun_col: l.sun_color,
            sun_scale: l.sun_scale,
            amb: l.ambient,
            moon_dir: l.moon_dir,
            moon_col: l.moon_color,
            moon_scale: l.moon_scale,
            fog: fog.map(|(mode, density, range)| GrassFog {
                mode,
                density,
                range,
                color: l.fog_color,
                cam_pos: cam.eye,
            }),
            indirect: (l.indirect_range > 0.0).then(|| {
                let p = l.indirect_pos;
                ([p[0], p[1], p[2], l.indirect_range], l.indirect_color)
            }),
            points: l.points.iter().map(|p| ([p.pos[0], p.pos[1], p.pos[2], p.range], p.color)).collect(),
            target_height: height as f32,
            ..GrassFrame::default()
        };
        g.pass.set(&gpu.device, &gpu.queue, &frame);
        // the floor under the meadow's view, light and wind, always in the meadow's program (jungleFloorHost.js drawBeside)
        if let Some(f) = self.floor_grass.as_mut() {
            f.pass.set(&gpu.device, &gpu.queue, &GrassFrame { style: GrassStyle::Meadow, ..frame });
        }
        g.pass.drawn.blades > 0 || self.floor_grass.as_ref().is_some_and(|f| f.pass.drawn.blades > 0)
    }
}

impl WorldPasses for WorldFrame {
    fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>) {
        // pkg-worldhosts-passes: each in its stage, before the stage's own (some of which rebind group 0)
        self.hosted.draw(stage, pass);
        match stage {
            Stage::Opaque => {
                if let Some(g) = self.grass.as_ref().filter(|_| self.grass_on) {
                    g.pass.draw(pass);
                }
                if let Some(f) = self.floor_grass.as_ref().filter(|_| self.grass_on) {
                    f.pass.draw(pass);
                }
                // src/scenes/world.js draws Windfall's leaves right after the grass.
                if let Some(w) = &self.wind {
                    w.draw(pass);
                }
                // the seafloor under the ground's holes (its own group 0: last in the stage)
                if let Some(d) = &self.deep {
                    d.draw_floors(pass);
                }
            }
            Stage::Sky => {
                if self.elite_on {
                    self.elite.draw_sky(pass);
                }
                // its own group 0: last in the stage
                if let Some(d) = &self.deep {
                    d.draw_sky(pass);
                }
            }
            Stage::Water => {
                // the gate's telegraphs lie on its floors, under the hosts' blended shows
                if let Some(t) = self.telegraph.as_ref().filter(|_| self.telegraphs > 0) {
                    t.draw(pass);
                }
                // the Delve sites' marks on their floors (delveHost.js drawPass)
                if let Some(t) = self.delve_telegraph.as_ref().filter(|_| self.delve_marks > 0) {
                    t.draw(pass);
                }
                // a foe's blow lies on its ground beside them (foeTelegraph.js)
                if let Some(t) = self.foe_telegraph.as_ref().filter(|_| self.foe_marks > 0) {
                    t.draw(pass);
                }
                // the party ping's route over the floors, after the opaque world (partyPingDraw.js)
                if let Some(r) = self.ping_route.as_ref().filter(|_| self.ping_routes > 0) {
                    r.draw(pass);
                }
                if self.elite_on {
                    self.elite.draw_under(pass);
                }
            }
            Stage::Flats => {
                if self.elite_on {
                    self.elite.draw_air(pass);
                }
                // src/scenes/world.js draws the Starfall's sky and the Rocket after every flat (the trees, the folk, the grass),
                // so a flat drawn later never cuts a beacon that stands in front of it.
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
                // the sea's underside while the eye is under it (its own group 0: last in the stage)
                if let Some(d) = &self.deep {
                    d.draw_surfaces(pass);
                }
                self.sections.draw(pass);
            }
            Stage::Last => {
                if self.elite_on {
                    self.elite.draw_over(pass);
                    self.elite.draw_lights(pass);
                }
                // src/scenes/world.js draws the channels over what the world drew, after the weather's own effects.
                if self.bolts_drawn > 0 {
                    if let Some(p) = &self.bolts {
                        p.draw(pass);
                    }
                }
                if let Some(d) = &self.deep {
                    d.draw_last(pass);
                }
            }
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
        assert_eq!(w.frame(&gpu, r.frame_layout(), &base, &cam, 0.0, "", (64, 64), None), 0);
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
        let n = w.frame(&gpu, r.frame_layout(), &Lighting::default(), &cam, 2500.0, "", (64, 64), None);
        assert!(n > 0, "the beacon, the flash and the ring draw");
        assert_eq!(w.lighting.points.len(), 2, "the landing's flash and the stone's glow");
    }

    #[test]
    fn a_foes_health_drop_flashes_and_an_elite_pulses() {
        let mut w = WorldFrame::new(dfo_render::OFFSCREEN_FORMAT);
        let mut s = crate::world::scenes::stage("sea", [0.0; 3], 0.0);
        w.scene = s.clone();
        w.step_tells(1000.0);
        assert!(!w.foe_fx.contains_key(&1), "no drop yet");
        assert!(w.foe_fx[&2].elite_glow >= 0.55 && w.foe_fx[&3].glint[3] == 0.8);
        crate::world::scenes::strike(&mut s);
        w.scene = s;
        w.step_tells(1016.0);
        assert!((w.foe_fx[&1].hit_flash - 0.85).abs() < 1e-6, "the flash's peak");
        w.step_tells(1500.0);
        assert!(!w.foe_fx.contains_key(&1), "spent after 0.3 s");
        w.scene.foes.clear();
        w.step_tells(1600.0);
        assert!(w.foe_fx.is_empty() && w.watches.is_empty());
    }

    #[test]
    fn the_rocket_and_the_spire_draw_when_staged() {
        let Ok(gpu) = Gpu::headless() else { return };
        let r = dfo_render::Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
        let mut w = WorldFrame::new(dfo_render::OFFSCREEN_FORMAT);
        w.scene.rocket = Some(Rocket { at_ms: 0.0, anchor: [0.0, 0.0] });
        let cam = Camera::new(1.0);
        assert!(w.frame(&gpu, r.frame_layout(), &Lighting::default(), &cam, 30_000.0, "", (64, 64), None) > 0);
        w.scene.rocket = None;
        w.scene.elite = Some(crate::world::scenes::sample_circle());
        w.frame(&gpu, r.frame_layout(), &Lighting::default(), &cam, 1000.0, "", (64, 64), None);
        assert!(matches!(w.lighting.fog, Fog::Exp { .. }), "the Spire's fog");
    }
}
