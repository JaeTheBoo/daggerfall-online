//! The client's frame, the shape of the JS scene hosts' frame (src/scenes/dungeon.js and exterior.js `frame`):
//!
//! - every frame, with `dt` capped at 0.1 s: the held look keys, the place (a new one is loaded), the camera, the
//!   HUD's message stack and compass, the sound engine's ear, and the draw;
//! - every tick of 50 ms (the game server's input batch): the intents gathered since the last tick go to the
//!   [`WorldSource`], which moves the world; the camera glides between the last two ticks' eyes;
//! - at their own rates (src/systems/frameRates.js): the HUD's values, the mobiles' billboards, a dungeon's lights.
//!
//! The client decides nothing: it shows what the source says and hands it requests.

use std::path::PathBuf;

use dfo_intent::{Event, Place, Pose, WorldSource};
use dfo_render::{wgpu, BlendedBatch, Camera, FlatBlend, Gpu, Lighting, Renderer, SceneData, ScenePasses, SkyPanorama};

use crate::audio::Audio;
use crate::hud::HudLayer;
use crate::input::Input;
use crate::places::{self, Kind, Loaded};
use crate::rate::{Rate, HUD_STATUS_HZ, LIGHTS_HZ, MOBILES_HZ};
use crate::sprites::Sprites;
use crate::world::{self, TextureData};

/// The game server's input batch (gsWire.js: inputs go every 50 ms), the tick intents are handed over at.
pub const TICK: f64 = 0.05;
/// The scene hosts' cap on a frame's step (dungeon.js `Math.min(0.1, ...)`): a stall is not a leap.
pub const MAX_DT: f64 = 0.1;

pub struct Client {
    pub source: Box<dyn WorldSource>,
    arena2: Option<PathBuf>,
    /// An exterior stands on its map pixel's ground (`--place`), or alone (`--town`).
    ground: bool,
    pub renderer: Renderer,
    pub hud: Option<HudLayer>,
    sprites: Sprites,
    pub audio: Audio,
    pub input: Input,
    /// The place drawn now; `Some(None)` is the demo scene.
    shown: Option<Option<Place>>,
    loaded: Option<Loaded>,
    /// The place's static scene: the mobiles' batches ride on it for a rebuild.
    scene: SceneData,
    mobiles_drawn: bool,
    /// Opaque mobiles ride on the static scene; with none now and none last turn it need not go up again.
    opaque_drawn: bool,
    /// The sky shown: the climate's sky base and the day frame.
    sky_shown: Option<(Option<i32>, Option<i32>)>,
    /// A new place: rebuild its mobiles at once, not at the rate's next turn.
    mobiles_fresh: bool,
    lighting: Lighting,
    pub cam: Camera,
    /// Time since the last tick, and the eye at it.
    acc: f64,
    prev_eye: [f32; 3],
    /// Real time, ms, for the rates.
    clock_ms: f64,
    /// Time the mobiles' clocks are owed since their last rebuild.
    sprite_dt: f64,
    hud_rate: Rate,
    mobiles_rate: Rate,
    lights_rate: Rate,
}

impl Client {
    pub fn new(
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        source: Box<dyn WorldSource>,
        arena2: Option<PathBuf>,
        ground: bool,
        aspect: f32,
    ) -> Client {
        let hud = arena2
            .as_deref()
            .and_then(|a| HudLayer::load(gpu, format, a).map_err(|e| eprintln!("dfo-app: no HUD ({e})")).ok());
        Client {
            source,
            ground,
            renderer: Renderer::new(gpu, format),
            hud,
            sprites: Sprites::new(arena2.clone()),
            audio: Audio::open(arena2.as_deref()),
            arena2,
            input: Input::new(0.0, 0.0),
            shown: None,
            loaded: None,
            scene: SceneData::default(),
            mobiles_drawn: false,
            opaque_drawn: false,
            sky_shown: None,
            mobiles_fresh: false,
            lighting: Lighting::default(),
            cam: Camera::new(aspect),
            acc: 0.0,
            prev_eye: [0.0; 3],
            clock_ms: 0.0,
            sprite_dt: 0.0,
            hud_rate: Rate::new(HUD_STATUS_HZ),
            mobiles_rate: Rate::new(MOBILES_HZ),
            lights_rate: Rate::new(LIGHTS_HZ),
        }
    }

    /// Load the source's place when it is not the one drawn. The first place must load; a later one that will not
    /// is reported and the demo shows in its stead (never the last place, whose ground and lights would follow on).
    fn arrive(&mut self, gpu: &Gpu) -> Result<(), String> {
        let want = self.source.view().place.clone();
        if self.shown.as_ref() == Some(&want) {
            return Ok(());
        }
        let (mut loaded, demo) = match self.load(&want) {
            Ok(l) => (l, want.is_none()),
            Err(e) if self.shown.is_some() => {
                eprintln!("dfo-app: {want:?} did not load ({e}); the demo shows");
                (world::demo(), true)
            }
            Err(e) => return Err(e),
        };
        upload(&mut self.renderer, gpu, std::mem::take(&mut loaded.textures));
        self.renderer.set_inside(loaded.inside());
        self.sky_shown = None;
        self.scene = std::mem::take(&mut loaded.scene);
        self.renderer.load_scene(gpu, &self.scene)?;
        self.mobiles_fresh = true;
        self.opaque_drawn = false;
        // A place shown as the demo was not loaded: the source is not told it was.
        if let Some(p) = want.as_ref().filter(|_| !demo) {
            self.source.arrived(p, loaded.entry);
        }
        let Pose { eye, yaw, pitch } = self.source.view().pose;
        self.input.yaw = yaw;
        self.input.pitch = pitch;
        self.prev_eye = eye;
        self.acc = 0.0;
        self.lighting = if demo { world::demo_lighting() } else { loaded.lighting(eye, yaw, self.source.view().torch) };
        self.loaded = Some(loaded);
        self.shown = Some(want);
        self.update_sky(gpu);
        self.sprites.observe(&self.source.view().mobiles);
        self.place_camera();
        Ok(())
    }

    /// The classic sky for the world's minute over an exterior, loaded when its day frame changes; the fallback sky
    /// where there is no classic one (the demo, a lone block, the night).
    fn update_sky(&mut self, gpu: &Gpu) {
        let Some(l) = self.loaded.as_ref().filter(|l| l.kind == Kind::Exterior) else { return };
        let minute = self.source.view().minute;
        let want = (l.sky_base, places::sky_frame(minute));
        if self.sky_shown == Some(want) {
            return;
        }
        let sky = match (self.arena2.as_deref(), want) {
            (Some(a), (Some(base), Some(_))) => places::classic_sky(a, base, minute),
            _ => None,
        };
        self.renderer.set_sky(gpu, &sky.unwrap_or_else(SkyPanorama::fallback));
        self.sky_shown = Some(want);
    }

    /// An exterior on the world's ground: the pixels about the eye, rebuilt when it crosses into another. One that will
    /// not build is reported and the ground shown stays.
    fn follow_ground(&mut self, gpu: &Gpu) {
        let eye = self.source.view().pose.eye;
        let Some(g) = self.loaded.as_mut().and_then(|l| l.ground.as_mut()) else { return };
        match g.follow(eye) {
            Ok(Some((scene, textures))) => {
                upload(&mut self.renderer, gpu, textures);
                if let Err(e) = self.renderer.load_scene(gpu, &scene) {
                    eprintln!("dfo-app: the ground about {eye:?} did not go up ({e})");
                    return;
                }
                self.scene = scene;
                // The mobiles rode on the old scene: draw them again at once.
                self.mobiles_fresh = true;
                self.opaque_drawn = false;
            }
            Ok(None) => {}
            Err(e) => eprintln!("dfo-app: the ground about {eye:?} did not build ({e})"),
        }
    }

    fn load(&self, place: &Option<Place>) -> Result<Loaded, String> {
        match place {
            None => Ok(world::demo()),
            Some(p) => {
                let arena2 =
                    self.arena2.as_deref().ok_or("no ARENA2: set ARENA2_PATH or run sh tools/fetch-data.sh")?;
                places::load(arena2, p, self.ground)
            }
        }
    }

    /// The eye between the last two ticks, the look the player's own.
    fn place_camera(&mut self) {
        let a = (self.acc / TICK).clamp(0.0, 1.0) as f32;
        let now = self.source.view().pose.eye;
        let prev = self.prev_eye;
        self.cam.eye = std::array::from_fn(|i| prev[i] + (now[i] - prev[i]) * a);
        self.cam.yaw = self.input.yaw;
        self.cam.pitch = self.input.pitch;
    }

    /// One frame of `dt` seconds of real time.
    pub fn frame(&mut self, gpu: &Gpu, dt: f64) -> Result<(), String> {
        let dt = if dt.is_finite() { dt.clamp(0.0, MAX_DT) } else { 0.0 };
        self.clock_ms += dt * 1000.0;
        self.arrive(gpu)?;
        self.input.frame(dt as f32);
        self.acc += dt;
        while self.acc >= TICK {
            self.acc -= TICK;
            self.prev_eye = self.source.view().pose.eye;
            let intents = self.input.take_tick();
            self.source.tick(TICK, &intents);
            self.sprites.observe(&self.source.view().mobiles);
            self.arrive(gpu)?;
            self.follow_ground(gpu);
            self.update_sky(gpu);
        }
        self.place_camera();

        let mut sounds = Vec::new();
        for e in self.source.drain_events() {
            match e {
                Event::Notice(text) => {
                    if let Some(h) = &mut self.hud {
                        h.text.say(&text);
                    }
                }
                Event::Sound { id, at } => sounds.push((id, at)),
            }
        }

        self.sprite_dt += dt;
        let now = self.clock_ms;
        let mobiles = &self.source.view().mobiles;
        if mobiles.is_empty() && !self.mobiles_drawn {
            // Nothing to draw: the clocks owe nothing, so a mobile that comes later starts from its first frame.
            self.sprite_dt = 0.0;
        } else if self.mobiles_rate.due(now, self.mobiles_fresh) {
            let mut up = Vec::new();
            let drawn = self.sprites.update(mobiles, self.sprite_dt, self.cam.eye, &mut up);
            upload(&mut self.renderer, gpu, up);
            self.mobiles_drawn = !drawn.opaque.is_empty() || !drawn.spectral.is_empty();
            if self.opaque_drawn || !drawn.opaque.is_empty() {
                // dfo-render replaces its whole scene: the static part goes up again with this turn's mobiles.
                let n = self.scene.billboards.len();
                self.opaque_drawn = !drawn.opaque.is_empty();
                self.scene.billboards.extend(drawn.opaque);
                let r = self.renderer.load_scene(gpu, &self.scene);
                self.scene.billboards.truncate(n);
                r?;
            }
            let blended = drawn.spectral.into_iter().map(|batch| BlendedBatch { batch, blend: FlatBlend::Spectral });
            self.renderer.load_passes(gpu, &ScenePasses { blended: blended.collect(), water: vec![] })?;
            self.sprite_dt = 0.0;
            self.mobiles_fresh = false;
        }
        if let Some(l) = self.loaded.as_ref().filter(|l| l.kind != Kind::Exterior) {
            // A lit torch moves with the player each frame, as dungeon.js lights it.
            if self.lights_rate.due(now, self.source.view().torch > 0.0) {
                self.lighting = l.lighting(self.cam.eye, self.cam.yaw, self.source.view().torch);
            }
        }
        if let Some(h) = &mut self.hud {
            if self.hud_rate.due(now, false) {
                h.values.hud = self.source.view().hud;
            }
            h.values.yaw = self.cam.yaw;
            h.text.tick(dt);
        }
        let music = self.source.view().music.clone();
        self.audio.frame(self.cam.eye, self.cam.forward(), music.as_deref(), &sounds);
        Ok(())
    }

    /// Draw the frame into `target` (`width` x `height`): the world, then the HUD over it.
    pub fn draw(&mut self, gpu: &Gpu, target: &wgpu::TextureView, width: u32, height: u32) {
        self.cam.aspect = width as f32 / height.max(1) as f32;
        self.renderer.render(gpu, target, width, height, &self.cam, &self.lighting);
        if let Some(h) = &self.hud {
            h.draw(gpu, target, width, height);
        }
    }
}

fn upload(renderer: &mut Renderer, gpu: &Gpu, textures: Vec<TextureData>) {
    for t in textures {
        renderer.add_texture(gpu, t.key, t.width, t.height, &t.rgba, t.emission.as_deref());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::{Intent, WorldView};
    use std::sync::{Arc, Mutex};

    /// A source that keeps every tick's intents and walks its eye a metre a tick.
    struct Recorder {
        view: WorldView,
        ticks: Arc<Mutex<Vec<Vec<Intent>>>>,
        /// The place it names on the third tick.
        then: Option<Place>,
    }

    impl WorldSource for Recorder {
        fn tick(&mut self, _dt: f64, intents: &[Intent]) {
            self.ticks.lock().unwrap().push(intents.to_vec());
            self.view.pose.eye[2] += 1.0;
            if self.ticks.lock().unwrap().len() == 3 {
                self.view.place = self.then.clone();
            }
        }
        fn view(&self) -> &WorldView {
            &self.view
        }
    }

    type Ticks = Arc<Mutex<Vec<Vec<Intent>>>>;

    /// A client over a [`Recorder`] that starts at `start` and names `then` on its third tick.
    fn client_at(arena2: Option<PathBuf>, start: Option<Place>, then: Option<Place>) -> Option<(Gpu, Client, Ticks)> {
        let gpu = Gpu::headless().map_err(|e| eprintln!("skipped: no GPU ({e:?})")).ok()?;
        let ticks = Arc::new(Mutex::new(Vec::new()));
        let view = WorldView { place: start, ..WorldView::default() };
        let source = Recorder { view, ticks: Arc::clone(&ticks), then };
        let c = Client::new(&gpu, dfo_render::OFFSCREEN_FORMAT, Box::new(source), arena2, false, 1.0);
        Some((gpu, c, ticks))
    }

    /// The demo, then a place this client cannot load (it has no ARENA2).
    fn client() -> Option<(Gpu, Client, Ticks)> {
        client_at(None, None, Some(Place::Block { name: "NOPE.RDB".into() }))
    }

    #[test]
    fn a_place_that_will_not_load_is_asked_once() {
        let Some((gpu, mut c, ticks)) = client() else { return };
        for _ in 0..10 {
            c.frame(&gpu, TICK).expect("the loop carries on");
        }
        assert_eq!(ticks.lock().unwrap().len(), 10, "the world still ticks");
        assert_eq!(c.shown, Some(Some(Place::Block { name: "NOPE.RDB".into() })), "asked once, not every frame");
    }

    #[test]
    fn a_place_that_will_not_load_shows_the_demo_not_the_last_place() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let start = Place::Block { name: "N0000008.RDB".into() };
        let nope = Some(Place::Block { name: "NOPE.RDB".into() });
        let Some((gpu, mut c, _)) = client_at(Some(a), Some(start), nope) else { return };
        c.frame(&gpu, 0.0).unwrap();
        assert_eq!(c.loaded.as_ref().unwrap().kind, Kind::Dungeon, "the block shows first");
        for _ in 0..3 {
            c.frame(&gpu, TICK).unwrap();
        }
        let demo = world::demo();
        let l = c.loaded.as_ref().unwrap();
        assert_eq!((l.kind, l.lights.len()), (demo.kind, demo.lights.len()), "the demo, not the dungeon's lights");
        assert_eq!(c.scene.meshes.len(), demo.scene.meshes.len());
        assert_eq!(c.lighting, world::demo_lighting());
    }

    #[test]
    fn a_lair_past_the_bay_loads_through_the_client() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        if !dfo_terrain::continent::default_path().exists() {
            eprintln!("skipped: no continent bake (node conformance/run-all.mjs)");
            return;
        }
        let (px, py) = dfo_scene::dungeon::lair_site(dfo_scene::dungeon::lair_cell_of(-300, 250).unwrap());
        assert!(!dfo_terrain::in_bay(px, py));
        let lair = Place::Dungeon { px, py, kind: 7, region: "Skyrim".into(), location: "a lair".into() };
        let Some((gpu, mut c, _)) = client_at(Some(a), Some(lair.clone()), Some(lair.clone())) else { return };
        c.frame(&gpu, 0.0).expect("the first place loads");
        assert_eq!(c.shown, Some(Some(lair)));
        let l = c.loaded.as_ref().unwrap();
        assert!(l.kind == Kind::Dungeon && !c.scene.meshes.is_empty() && l.inside().is_some());
    }

    #[test]
    fn intents_go_once_a_tick_and_a_press_goes_once() {
        let Some((gpu, mut c, ticks)) = client() else { return };
        c.input.button(crate::input::Button::Key(winit::keyboard::KeyCode::Space), true);
        for _ in 0..8 {
            c.frame(&gpu, 1.0 / 60.0).unwrap();
        }
        let t = ticks.lock().unwrap();
        assert_eq!(t.len(), 2, "8 frames at 60 a second are two 50 ms ticks");
        assert!(t[0].contains(&Intent::Jump) && !t[1].contains(&Intent::Jump));
        assert!(t.iter().all(|i| i.iter().any(|x| matches!(x, Intent::Move(_)))));
    }

    #[test]
    fn a_stall_is_capped_and_the_camera_glides_between_ticks() {
        let Some((gpu, mut c, ticks)) = client_at(None, None, None) else { return };
        c.frame(&gpu, 5.0).unwrap();
        assert_eq!(ticks.lock().unwrap().len(), 2, "a 5 s stall counts as 0.1 s");
        // The camera runs a tick behind the world, so it can glide: at a tick it shows the one before.
        assert_eq!(c.cam.eye[2], 1.0);
        c.frame(&gpu, TICK / 2.0).unwrap();
        assert!((c.cam.eye[2] - 1.5).abs() < 1e-5, "half way between the last two ticks: {}", c.cam.eye[2]);
        c.frame(&gpu, TICK * 0.75).unwrap();
        assert!((c.cam.eye[2] - 2.25).abs() < 1e-5, "a quarter of the way to the next tick: {}", c.cam.eye[2]);
    }
}
