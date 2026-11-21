//! The client's frame, the shape of the JS scene hosts' frame (src/scenes/dungeon.js and src/scenes/exterior.js `frame`):
//!
//! - every frame, with `dt` capped at 0.1 s: the held look keys, the place (a new one is loaded), the camera, the
//!   HUD's message stack and compass, the sound engine's ear, and the draw;
//! - every tick of 50 ms (the game server's input batch): the intents gathered since the last tick go to the
//!   [`WorldSource`], which moves the world; the camera glides between the last two ticks' eyes;
//! - at their own rates (src/systems/frameRates.js): the HUD's values, the mobiles' billboards, a dungeon's lights.
//!
//! The client decides nothing: it shows what the source says and hands it requests.

use std::path::PathBuf;

use dfo_intent::{Event, Place, Pose};
use dfo_render::{
    wgpu, BlendedBatch, Camera, FlatBlend, FxFrame, Gpu, Lighting, Renderer, SceneData, SkyPanorama, WaterSheet,
};

use dfo_hosts::clock::WindowStyle;

use crate::audio::Audio;
use crate::hud::HudLayer;
use crate::input::Input;
use crate::outdoor::{sea_y, sky_pick, Outdoor};
use crate::panels::enh::EnhPanel;
use crate::panels::{PEv, PanelId, Panels, Skin};
use crate::places::{self, Kind, Loaded};
use crate::rate::{Rate, HUD_STATUS_HZ, LIGHTS_HZ, MOBILES_HZ};
use crate::screenart::ScreenArt;
use crate::screens::{Ctx, Screen, Screens};
use crate::sprites::Sprites;
use crate::world::{self, TextureData};
use dfo_ui_social::loot_banner::BannerSound;

/// The game server's input batch (src/net/gsWire.js: inputs go every 50 ms), the tick intents are handed over at.
pub const TICK: f64 = 0.05;
/// The scene hosts' cap on a frame's step (src/scenes/dungeon.js `Math.min(0.1, ...)`): a stall is not a leap.
pub const MAX_DT: f64 = 0.1;

/// src/systems/soundClips.js `ArenaFanfareLevelUp` and `LevelUp`: the loot banners' fanfare and the codex's chime.
const SOUND_ARENA_FANFARE_LEVEL_UP: u32 = 32;
const SOUND_LEVEL_UP: u32 = 96;

pub struct Client {
    pub source: Box<dyn crate::online::AppSource>,
    arena2: Option<PathBuf>,
    /// An exterior stands on its map pixel's ground (`--place`), or alone (`--town`).
    ground: bool,
    pub renderer: Renderer,
    pub hud: Option<HudLayer>,
    pub(crate) sprites: Sprites,
    pub audio: Audio,
    pub input: Input,
    /// The classic screens over the world: while one is up it takes the keys and clicks.
    pub screens: Screens,
    // pkg-dungeon: the place's room identity for the party ping (worldModes.js roomIdentity), read once a place
    room_ident: Option<(Option<Place>, Option<serde_json::Value>)>,
    // pkg-dungeon: the town's row for the safe streets (pvpGuardsHost's settledAt), read once a place
    street_zone: Option<(Option<Place>, Option<crate::hosts::combat::pvp::Street>)>,
    // pkg-dungeon end
    // pkg-screens
    pub mounted: crate::screens::mounted::Mounted,
    /// pkg-screens: the seat at the relay's Hold'em table (hosts/card_table.rs).
    pub cards: crate::hosts::card_table::CardTable,
    /// The DFO windows and the HUD's layers over the world, and the pad and touch layers.
    pub panels: Panels,
    /// `--skin`: the skin for this run, over the stored one.
    pub skin_override: Option<String>,
    /// `--dress`: the Plus dress for this run (`grimoire` or `none`), over the stored `plusDress`.
    pub dress_override: Option<String>,
    /// The pointer's last window point (the wheel turns what is under it).
    pointer_at: (f64, f64),
    /// A screen was up at the last look.
    screen_up: bool,
    /// The place drawn now; `Some(None)` is the demo scene.
    shown: Option<Option<Place>>,
    loaded: Option<Loaded>,
    /// The place's static scene: the mobiles' batches ride on it for a rebuild.
    scene: SceneData,
    mobiles_drawn: bool,
    /// Opaque mobiles ride on the static scene; with none now and none last turn it need not go up again.
    opaque_drawn: bool,
    /// The sky shown: its SKY##.DAT index and the day frame (None, None: the fallback).
    sky_shown: Option<(Option<i32>, Option<i32>)>,
    /// DaggerfallSky's one System.Random(0) for the stars: a second night continues the same sequence.
    stars: dfo_render::NetRandom,
    /// The ground's water sheets (the sea's height reads them).
    water: Vec<WaterSheet>,
    /// The sea's height under the water sheets, if any.
    sea: Option<f32>,
    outdoor: Outdoor,
    /// A new place: rebuild its mobiles at once, not at the rate's next turn.
    mobiles_fresh: bool,
    lighting: Lighting,
    pub cam: Camera,
    /// Time since the last tick, and the eye at it.
    acc: f64,
    prev_eye: [f32; 3],
    /// Real time, ms, for the rates.
    clock_ms: f64,
    /// The host's served doors, walk mode and play clock (host/).
    pub doors: crate::host::doors::Doors,
    walk: crate::host::walk::WalkMode,
    play_clock: crate::host::clock::PlayClock,
    /// The screenshot gallery, and a PrintScreen asked since the last frame drawn.
    pub shots: crate::host::shots::Shots,
    pub shot_asked: bool,
    /// Time the mobiles' clocks are owed since their last rebuild.
    sprite_dt: f64,
    hud_rate: Rate,
    mobiles_rate: Rate,
    lights_rate: Rate,
    /// The scene hosts' passes and lights beside the renderer's (world/frame.rs).
    pub world: world::frame::WorldFrame,
    /// A place no place of the world names (the offline Elite Gate hall), shown while the source names none.
    pub staged: Option<Loaded>,
    /// The Travel Options follow journey and its junction map (junction.rs), over Basic Roads' net.
    pub junction: crate::junction::JunctionHost,
    roads: Option<std::rc::Rc<crate::junction::NetRoads>>,
    /// The opaque flat batches a mobile with tells holds alone: (the renderer's batch index, the mobile).
    fx_batches: Vec<(usize, u64)>,
    /// This frame's effects as the step gathers them (the street's fall, the spell flats); the draw adds the bursts
    /// and hands it to the renderer once.
    fx_frame: FxFrame,
    /// The exterior's scene hosts (hosts/exterior), stepped after the world frame's.
    pub hosts: crate::hosts::exterior::ExteriorHosts,
    /// The combat list's scene hosts (hosts/combat): the fight, the magic, the open zone, the staff, the sea, the party.
    pub combat: crate::hosts::combat::CombatHosts,
    // naval
    /// The naval host (hosts/naval): the sea's ships stood about the captain, the storm's strikes.
    pub naval: crate::hosts::naval::NavalHost,
    /// The dungeon's scene hosts (hosts/dungeon), stepped after the exterior's.
    pub dungeon: crate::hosts::dungeon::DungeonHosts,
    /// The doors walked through into a building or a dungeon and back out (hosts/interior), and its two hosts.
    pub interior: crate::hosts::interior::InteriorHosts,
    // hosts3-sd
    /// The Abyss Dungeon's hosts in the Shattered Hour (hosts/sd), stepped after the dungeon's.
    pub sd: crate::hosts::sd::SdHosts,
    /// The Sky-Ketch's deck drawn (hosts/ketch), posed by the combat list's fight host.
    pub ketch: crate::hosts::ketch::deck_host::KetchDeckHost,
    // hosts3-sd2
    /// The Ghostfence stood on the streamed ground (hosts/exterior2).
    pub ghostfence: crate::hosts::exterior2::ghostfence::GhostfenceHost,
    /// The game server's rows on the display side (hosts/gs), read after the combat list's session routed them.
    pub gs: crate::hosts::gs::GsDisplay,
    // hosts3-peers
    /// The other players of my relay room, drawn with the mobiles and named (hosts/peers).
    pub peers: crate::hosts::peers::Peers,
    /// pkg-dungeon-arena: the bout joined in the hall, mirrored from its floor's words.
    pub arena: crate::hosts::arena::ArenaHost,
    /// The magic list's hosts (hosts/magic): a cast's flight and landing, the server's cast door, the auras worn.
    pub magic: crate::hosts::magic::MagicHosts,
    /// The online driver's game server seat is lent to the combat list's hosts for this frame.
    seat_lent: bool,
    /// The client-run quest machine (hosts/quest).
    pub quest: crate::hosts::quest::QuestHost,
    /// The living world's towns (hosts/living), fed by the streamed world's pixel builds, and this frame's people.
    pub living: crate::hosts::living::LivingWorld,
    pub living_people: Vec<dfo_intent::Mobile>,
    /// The window and town hosts (hosts/windows), stepped after the living world, fed what [`hosts::windows::feed`]
    /// reads (nothing yet: the online driver's seam).
    pub windows: crate::hosts::windows::WindowHosts,
    pub open_doors: crate::panels::open_doors::Doors, // pkg-panels-open
    /// The gathering and professions hosts (hosts/gather), stepped after the window hosts, fed what
    /// [`hosts::gather::feed`] reads (online, the profession book and the streamed nodes; offline nothing: shut).
    pub gather: crate::hosts::gather::GatherHosts,
    /// The streamed ground's frame: its slice's clock and its per-pixel hosts.
    stream: world::stream::Hosts,
    /// The online build's sign-in form and character pick (src/online), over everything while it is up.
    pub front: Option<crate::online::front::Front>,
    // hosts3-scenes
    pub scenes3: crate::hosts::scenes3::Scenes3Hosts,
    // hosts3-feeds
    pub staff3: crate::hosts::staff3::Staff3Hosts,
    // pkg-worldhosts
    pub dragon_sky: crate::world::dragon_sky::DragonSky,
    /// The place stood in and its seat (the seat hall's `seatHere(mapId)`, before dressing), found once a place.
    pub seat_map: Option<(Option<Place>, Option<serde_json::Value>)>,
    /// The season's fissures over the Bay's scan (world/season_sites.rs).
    pub season_sites: crate::world::season_sites::SeasonSites,
    /// The town's merchant yards standing (world/yards_host.rs).
    pub yards: crate::world::yards_host::YardsHost,
    /// The camera's shaker (world/view_shake.rs): the tremor's kicks.
    pub view_shake: crate::world::view_shake::ViewShake,
    /// The standing POIs' parts in the motor's collider (world/poi_solids.rs).
    pub poi_solids: crate::world::poi_solids::PoiSolids,
    /// The theatres past the Bay's gate scans (world/theatres.rs), for the dragon's site and the season's lanes.
    pub theatres: crate::world::theatres::Theatres,
    // pkg-winrows-poistars: the Starfall's province stars (world/theatre_stars.rs)
    pub theatre_stars: crate::world::theatre_stars::TheatreStars,
    // hosts3-jungle
    /// The jungle's floor (hosts/exterior2/jungle_floor.rs), fed to the world frame's second grass field.
    pub jungle_floor: crate::hosts::exterior2::jungle_floor::JungleFloorHost,
    // pkg-staff draw
    pub staff_paint: crate::hosts::staff3::staff_draw::StaffPainter,
    // pkg-worldhosts: the frame's format, for the interior's own passes
    format: wgpu::TextureFormat,
}

impl Client {
    pub fn new(
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        source: Box<dyn crate::online::AppSource>,
        arena2: Option<PathBuf>,
        ground: bool,
        aspect: f32,
    ) -> Client {
        let hud = arena2
            .as_deref()
            .and_then(|a| HudLayer::load(gpu, format, a).map_err(|e| eprintln!("dfo-app: no HUD ({e})")).ok());
        let art = arena2
            .as_deref()
            .and_then(|a| ScreenArt::load(gpu, format, a).map_err(|e| eprintln!("dfo-app: no screens ({e})")).ok());
        let roads = crate::junction::load_roads(&crate::junction::default_bag(), arena2.as_deref());
        Client {
            front: None,
            source,
            ground,
            renderer: {
                // the sun map (shadowPass.js): a sun with height casts, offline and online alike
                let mut r = Renderer::new(gpu, format);
                r.set_sun_shadows(true);
                r
            },
            hud,
            sprites: Sprites::new(arena2.clone()),
            audio: Audio::open(arena2.as_deref()),
            arena2: arena2.clone(),
            input: Input::new(0.0, 0.0),
            screens: Screens::new(art, crate::store::config_dir().as_deref()),
            // pkg-dungeon
            room_ident: None,
            street_zone: None,
            // pkg-dungeon end
            // pkg-screens
            mounted: crate::screens::mounted::Mounted::new(),
            cards: Default::default(),
            panels: Panels::default(),
            skin_override: None,
            dress_override: None,
            screen_up: false,
            pointer_at: (0.0, 0.0),
            shown: None,
            loaded: None,
            scene: SceneData::default(),
            mobiles_drawn: false,
            opaque_drawn: false,
            sky_shown: None,
            stars: dfo_render::NetRandom::new(0),
            water: Vec::new(),
            sea: None,
            outdoor: Outdoor::default(),
            mobiles_fresh: false,
            lighting: Lighting::default(),
            cam: Camera::new(aspect),
            acc: 0.0,
            prev_eye: [0.0; 3],
            clock_ms: 0.0,
            doors: Default::default(),
            walk: Default::default(),
            play_clock: crate::host::clock::PlayClock::new(),
            shots: crate::host::shots::Shots::open(crate::store::config_dir().map(|d| d.join("shots"))),
            shot_asked: false,
            sprite_dt: 0.0,
            hud_rate: Rate::new(HUD_STATUS_HZ),
            mobiles_rate: Rate::new(MOBILES_HZ),
            lights_rate: Rate::new(LIGHTS_HZ),
            world: world::frame::WorldFrame::new(format),
            staged: None,
            junction: crate::junction::JunctionHost::new(&crate::junction::default_bag()),
            roads,
            fx_batches: Vec::new(),
            fx_frame: FxFrame::default(),
            hosts: crate::hosts::exterior::ExteriorHosts::new(),
            combat: Default::default(),
            naval: Default::default(),
            dungeon: Default::default(),
            interior: crate::hosts::interior::InteriorHosts::new(arena2.clone()),
            // hosts3-sd
            sd: crate::hosts::sd::SdHosts::new(),
            ketch: Default::default(),
            // hosts3-sd2
            ghostfence: Default::default(),
            gs: Default::default(),
            // hosts3-peers
            peers: Default::default(),
            arena: Default::default(),
            magic: Default::default(),
            seat_lent: false,
            quest: crate::hosts::quest::QuestHost::new(),
            living: crate::hosts::living::LivingWorld::new(),
            living_people: Vec::new(),
            windows: crate::hosts::windows::WindowHosts::new(),
            open_doors: crate::panels::open_doors::Doors::new(), // pkg-panels-open
            gather: crate::hosts::gather::GatherHosts::new(),
            stream: world::stream::Hosts::new(arena2.clone()),
            // hosts3-scenes
            // outhosts: the arena2 the stars' scan reads
            scenes3: crate::hosts::scenes3::Scenes3Hosts::new(format, arena2),
            // hosts3-feeds
            staff3: Default::default(),
            // pkg-worldhosts
            dragon_sky: Default::default(),
            seat_map: None,
            season_sites: Default::default(),
            yards: Default::default(),
            view_shake: Default::default(),
            theatres: Default::default(),
            // pkg-winrows-poistars
            theatre_stars: Default::default(),
            poi_solids: Default::default(),
            // hosts3-jungle
            jungle_floor: Default::default(),
            // pkg-staff draw
            staff_paint: Default::default(),
            format,
        }
    }

    /// Load the source's place when it is not the one drawn. The first place must load; a later one that will not
    /// is reported and the demo shows in its stead (never the last place, whose ground and lights would follow on).
    fn arrive(&mut self, gpu: &Gpu) -> Result<(), String> {
        let want = self.interior.want(self.source.view().place.clone());
        let want = self.arena.want(want); // pkg-dungeon-arena: the floor's level while a bout stands
        if self.shown.as_ref() == Some(&want) {
            return Ok(());
        }
        let staged = want.as_ref().map_or_else(|| self.staged.take(), |_| None);
        let was_staged = staged.is_some();
        let (mut loaded, demo) = match staged.map_or_else(|| self.load(&want), Ok) {
            Ok(l) => (l, want.is_none() && !was_staged),
            Err(e) if self.shown.is_some() => {
                eprintln!("dfo-app: {want:?} did not load ({e}); the demo shows");
                (world::demo(), true)
            }
            Err(e) => return Err(e),
        };
        self.interior.stand_tables(want.as_ref().filter(|_| !demo), &mut loaded); // pkg-screens: a tavern's card tables
        self.cards.stand(); // pkg-screens: a new place stands the player from the table
        if let Some(a) = self.arena2.as_deref() {
            world::add_window_masks(a, &mut loaded.textures, &loaded.scene);
        }
        upload(&mut self.renderer, gpu, std::mem::take(&mut loaded.textures));
        self.renderer.set_inside(loaded.inside());
        // A building's glass is laid out dark (the Disabled style); elsewhere it starts at the Day style, and a town's
        // street takes the clock's each frame.
        let glass = if loaded.kind == Kind::Interior { WindowStyle::Disabled } else { WindowStyle::Day };
        self.renderer.set_window_emission(glass.emission().map(|c| c as f32));
        // The hand's torch, when lit, is the first light of an inside place (places.rs lighting).
        let inside = loaded.kind != Kind::Exterior;
        self.renderer.set_carried((inside && self.source.view().torch > 0.0) as u16);
        self.sky_shown = None;
        // A new place starts above water: the last place's swim state must not tint it.
        self.outdoor.leave_water();
        self.screens.set_town(loaded.town.clone());
        self.panels.feed.town_map = loaded.town.clone();
        self.scene = std::mem::take(&mut loaded.scene);
        self.panels.feed.automap = (loaded.kind == Kind::Dungeon).then(|| crate::panels::automap::feed_of(&self.scene));
        // pkg-dungeon: the reveal's door buckets (automap.js scanRay isDoorBucket)
        if let Some(a) = self.panels.feed.automap.as_mut() {
            a.reveal.set_doors(&loaded.door_meshes);
        }
        // pkg-dungeon end
        // a new place's meshes are others: the last ground's no-cast marks do not name them
        self.renderer.set_no_cast([]);
        self.renderer.load_scene(gpu, &self.scene)?;
        self.dungeon.arrive(&mut self.renderer, want.as_ref().filter(|_| !demo), &self.scene, self.arena2.as_deref());
        // hosts3-gaps6: the dungeon's own foes
        self.dungeon.stand_own(&mut self.combat.gs.game.own);
        // load_scene keeps the last place's water: the new place's goes up in its stead.
        self.show_water(gpu, loaded.ground.as_ref().map_or_else(Vec::new, |g| g.water()))?;
        self.renderer.set_fx(gpu, &FxFrame::default());
        self.mobiles_fresh = true;
        self.opaque_drawn = false;
        // A step through a door lands where its door puts the player: the entry the source is handed.
        self.interior.arrive(want.as_ref().filter(|_| !demo), &mut loaded);
        // pkg-worldhosts: the room's walls and its swinging doors, off the scene the client now keeps
        self.interior.lay_scene(&self.scene.meshes, &loaded.door_meshes);
        // pkg-worldhosts end
        // A place shown as the demo was not loaded: the source is not told it was.
        if let Some(p) = want.as_ref().filter(|_| !demo) {
            self.source.arrived(p, loaded.entry);
        }
        // pkg-winrows-reach2: the door's token asked before the step joins its room (hosts/windows/door_token.rs
        // `moved`, src/scenes/world.js onPreTransition/onInteriorLeave/onDungeonLeave/dwTeleported)
        if let Some(m) = crate::hosts::windows::door_token::DoorMove::of(
            self.shown.as_ref().and_then(Option::as_ref),
            want.as_ref().filter(|_| !demo),
        ) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0.0, |d| d.as_millis() as f64);
            let s = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().and_then(|o| {
                o.driver.relay.as_ref().map(|r| crate::hosts::windows::feed::RoomSession {
                    url: r.url().to_string(),
                    room: r.room.clone().unwrap_or_default(),
                    terminal: r.terminal,
                    superseded: r.superseded,
                })
            });
            let out = self.windows.door_token.moved(m, s, now);
            out.intents.into_iter().for_each(|i| self.input.push(i));
        }
        // pkg-winrows-reach2 end
        // online, the door's step joins the new place's relay room (hosts/interior Walked)
        let walked = self.interior.take_walked();
        // pkg-winrows-decor: the room stepped into asks its placed pieces (worldModes.js loadHomeDecor)
        if let Some(w) = walked.as_ref().filter(|_| self.source.as_any_mut().is::<crate::online::OnlineWorld>()) {
            use crate::hosts::interior::Walked;
            let room = match w {
                Walked::Into { room, .. } => room.as_deref().and_then(crate::hosts::windows::home_decor::room_of_key),
                _ => None,
            };
            // pkg-winrows-streetpress: the homes book says which rooms are homes (onlineHomes.js homeAt)
            let home = room.and_then(|(m, k)| self.interior.homes.home_at(m, u64::from(k)));
            if let Some(ask) = self.windows.home_decor.arrive(room, home.as_ref()) {
                self.input.push(ask);
            }
        }
        // pkg-winrows-decor end
        if let (Some(w), Some(o)) = (walked, self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>()) {
            o.walked(w);
        }
        let Pose { eye, yaw, pitch } = self.source.view().pose;
        self.input.yaw = yaw;
        self.input.pitch = pitch;
        self.prev_eye = eye;
        self.acc = 0.0;
        self.lighting = if demo { world::demo_lighting() } else { loaded.lighting(eye, yaw, self.source.view().torch) };
        self.world.new_place();
        self.stream.new_place();
        self.loaded = Some(loaded);
        self.online_floor();
        self.shown = Some(want);
        self.update_sky(gpu);
        self.sprites.observe(&self.source.view().mobiles);
        self.place_camera();
        Ok(())
    }

    /// The classic sky for the world's minute, weather and season over an exterior, loaded when its pick changes; the
    /// night sky when the clock gives no day frame; the fallback where there is no classic one (the demo, a lone block).
    fn update_sky(&mut self, gpu: &Gpu) {
        let Some(l) = self.loaded.as_ref().filter(|l| l.kind == Kind::Exterior) else { return };
        let want = match l.sky_base {
            Some(base) => {
                let (index, frame) = sky_pick(self.source.view(), base);
                (Some(index), frame)
            }
            None => (None, None),
        };
        if self.sky_shown == Some(want) {
            return;
        }
        let sky = match (self.arena2.as_deref(), want) {
            (Some(a), (Some(index), Some(frame))) => places::classic_sky(a, index, frame),
            (Some(a), (Some(index), None)) => places::night_sky(a, index, &mut self.stars),
            _ => None,
        };
        let sky = sky.unwrap_or_else(SkyPanorama::fallback);
        self.outdoor.sky_clear = sky.clear_color.map(|c| c as f64);
        self.renderer.set_sky(gpu, &sky);
        self.sky_shown = Some(want);
    }

    /// Put `water` up. A sheet the renderer refuses leaves no water at all, never the last place's under the new.
    fn show_water(&mut self, gpu: &Gpu, water: Vec<WaterSheet>) -> Result<(), String> {
        let r = self.renderer.set_water(gpu, &water);
        self.water = if r.is_ok() { water } else { Vec::new() };
        if r.is_err() {
            self.renderer.set_water(gpu, &[])?;
        }
        self.sea = sea_y(&self.water);
        r
    }

    /// An exterior on the world's ground: the pixels about the eye, rebuilt when it crosses into another, and the
    /// neighbours' towns as they land. One that will not build is reported and the ground shown stays.
    fn follow_ground(&mut self, gpu: &Gpu) {
        self.ground_step(gpu, false);
    }

    /// Wait for the neighbours' towns still building and put them up (a snapshot's still picture).
    pub fn settle_ground(&mut self, gpu: &Gpu) {
        self.ground_step(gpu, true);
    }

    fn ground_step(&mut self, gpu: &Gpu, settle: bool) {
        let eye = self.source.view().pose.eye;
        // A source that hears the service hands the stream its POI set and the profession book's ground.
        let wall_ms =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
        if let Some(r) = self.source.poi_rows().and_then(|b| b.downcast::<dfo_net::poi_feed::PoiRows>().ok()) {
            self.stream.poi.feed = *r;
        }
        let gather = self.source.gather_ground(wall_ms);
        if let Some(g) = gather.and_then(|b| b.downcast::<dfo_net::prof_ground::GatherGround>().ok()) {
            self.stream.gather.ground = Some(*g);
        }
        // online, the book asks the witnesses' word on every built pixel the stream stands
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            o.world.prof.stand_pixels(self.stream.gather.stood());
        }
        let Some(g) = self.loaded.as_mut().and_then(|l| l.ground.as_mut()) else { return };
        // outhosts: the land hosts' frame; what they ask built again is owed before this step builds
        self.scenes3.land(g, &mut self.stream.land, eye);
        // pkg-winrows-jungleprops: the landmarks' reach is the frame's fog (grahtHost.js fogReach)
        // shortcut: no wind; the app has no sky deck, so windDrive is off (world.js setFlatWind null). Hand
        // wind_drive's [wind_v, clock, gust] once the sky's cloud wind is read.
        self.stream.landmarks.sky(&self.lighting.fog, None);
        // pkg-winrows-jflats: the road layer past the Bay as it lands (Paths.past), for the roadside pairs
        let landed = self.scenes3.roads.queue.len() + self.scenes3.roads.pending;
        self.stream.landmarks.past(&self.scenes3.roads.layer, landed);
        // shortcut: Windfall's law is handed off (all zero, windfallUniforms with no frame), as the app runs no
        // Windfall frame; hand windfall_uniforms of its WindFrame and the view's right once it does.
        self.stream.landmarks.windfall([0.0; 8], [1.0, 0.0, 0.0]);
        match self.stream.step(g, eye, settle) {
            Ok(Some((mut scene, mut textures))) => {
                // hosts3-sd2: the Ghostfence's pylons and Ghostgate on the built pixels
                textures.extend(self.ghostfence.dress(g, &mut scene));
                let water = g.water();
                // A neighbour's town brings pictures already up (a capital's slices share them): sent once.
                let fresh = textures.into_iter().filter(|t| !self.renderer.has_texture(t.key)).collect();
                upload(&mut self.renderer, gpu, fresh);
                if let Err(e) = self.renderer.load_scene(gpu, &scene) {
                    eprintln!("dfo-app: the ground about {eye:?} did not go up ({e})");
                    return;
                }
                // the POI parts whose `shadow` is off
                self.renderer.set_no_cast(self.stream.no_cast.iter().copied());
                // pkg-winrows-jflats: the landmarks' casters, drawn into the sun's maps alone
                self.renderer.set_cast_only(self.stream.cast_only.iter().copied());
                if let Err(e) = self.show_water(gpu, water) {
                    eprintln!("dfo-app: the water about {eye:?} did not go up ({e})");
                }
                self.scene = scene;
                self.online_floor();
                // The mobiles rode on the old scene: draw them again at once.
                self.mobiles_fresh = true;
                self.opaque_drawn = false;
            }
            Ok(None) => {}
            Err(e) => eprintln!("dfo-app: the ground about {eye:?} did not build ({e})"),
        }
    }

    // pkg-worldhosts-passes
    /// rumorMill.js getNewsOrRumorsForBulletinBoard for the town stood in (townPanelHost.js `host.news`): the rumour
    /// mill's first valid rumour at the town's region, on the wall clock's day; None off a Bay town or with no rumour.
    fn town_news(&mut self) -> Option<Vec<String>> {
        let place = self.source.view().place.clone()?;
        let region = crate::places::bay_row(self.arena2.as_deref()?, &place).ok().flatten()?.region_index as i64;
        let arena2 = self.arena2.clone();
        let mill = self.open_doors.rumours.get_or_insert_with(|| {
            arena2.as_deref().map(crate::panels::rumour_open::TownRumours::load).and_then(Result::ok)
        });
        let m = mill.as_mut()?;
        let now =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
        m.step((now / 86_400_000.0).floor() as i64);
        Some(m.board(region)).filter(|r| !r.is_empty())
    }
    // pkg-worldhosts-passes end

    /// The online motor's collider over the place shown (online/ground.rs): after an arrival and each ground rebuild.
    fn online_floor(&mut self) {
        let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() else { return };
        let Some(l) = self.loaded.as_ref() else { return };
        if let Some(c) = crate::online::ground::collider(l.ground.as_ref(), &self.scene, l.kind == Kind::Exterior) {
            o.stand_on(c);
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
        // verbs: the death screen's sink or fall (deathScreen.js `drop`, `tiltView`)
        let (drop, pitch) = self.mounted.death_view(f64::from(self.cam.pitch));
        self.cam.eye[1] -= drop as f32;
        if let Some(p) = pitch {
            self.cam.pitch = p as f32;
        }
        // pkg-worldhosts: the shake folded into the view (betterAmbience.js view)
        self.view_shake.apply(&mut self.cam);
        // pkg-screens: seated at a card table, the eye is the seat's
        if let Some(v) = self.cards.view {
            (self.cam.eye, self.cam.yaw, self.cam.pitch) = (v.eye, self.input.yaw, self.input.pitch);
        }
    }

    /// The follow key (Travel Options' FollowPathsKey): the journey down the path ahead, or the junction map flipped
    /// off a path.
    pub fn follow_key(&mut self) {
        self.junction_step(true);
    }

    // naval
    /// The weather on screen (world.js `shownWeather`): the Aether storm's thunder over me at sea, else the world's.
    fn shown_weather(&self) -> String {
        self.combat.sea.storm_word.map_or_else(|| self.source.view().weather.clone(), str::to_owned)
    }

    /// The follow journey's frame on the world's ground (`key`: the follow key pressed): the junction map turned with
    /// the heading, its words said, and the feed's junction filled while the map is up. Off a ground it is empty.
    fn junction_step(&mut self, key: bool) {
        use crate::junction::{SharedRoads, WorldFollow};
        use dfo_travel::follow::FollowEvent;
        // hosts3-roads: the map's paths past the Bay are the roads laid so far (the feed's old junction let go first)
        self.panels.feed.junction = None;
        if let Some(n) = self.roads.as_mut().and_then(std::rc::Rc::get_mut) {
            self.scenes3.roads.hand_past(&mut n.past);
        }
        let Some(origin) = self.loaded.as_ref().and_then(|l| l.ground.as_ref()).map(|g| g.origin()) else {
            self.panels.feed.junction = None;
            return;
        };
        let (world, pixel, yaw_deg) = WorldFollow::at(self.cam.eye, self.cam.yaw, origin);
        let location = match &self.source.view().place {
            Some(Place::Exterior { location, .. }) if !location.is_empty() => Some(location.clone()),
            _ => None,
        };
        let host = WorldFollow { world, pixel, yaw_deg, roads: self.roads.as_deref(), location };
        let events = if key { self.junction.follow_key(&host) } else { self.junction.frame(&host) };
        for e in events {
            if let (FollowEvent::Say(text), Some(h)) = (e, &mut self.hud) {
                h.text.say(text);
            }
        }
        // shortcut: no place is marked on the junction map until the world's travel map marks one.
        self.panels.feed.junction = self.roads.clone().and_then(|r| self.junction.feed(0, Box::new(SharedRoads(r))));
    }

    /// One frame of `dt` seconds of real time.
    pub fn frame(&mut self, gpu: &Gpu, dt: f64) -> Result<(), String> {
        let dt = if dt.is_finite() { dt.clamp(0.0, MAX_DT) } else { 0.0 };
        self.clock_ms += dt * 1000.0;
        self.stream.frame(dt);
        self.seat_back();
        let mut heir_open = false; // pkg-panels-acct
        let mut transfer_open = false; // pkg-panels-acct
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            heir_open = std::mem::take(&mut o.world.acct.open_succession); // pkg-panels-acct
            if let Some((m, k)) = o.world.acct.transfer_asked.take() {
                // pkg-panels-acct: the T press's door, with its home as the town last answered (onlineHomes.js homeAt)
                let home = self.interior.homes.home_at(m as u32, k as u64).unwrap_or_default(); // pkg-panels-acct
                o.world.acct.transfer_home = Some((m, k, home)); // pkg-panels-acct
                transfer_open = true; // pkg-panels-acct
            } // pkg-panels-acct
            let journal = self.quest.looked.iter().map(|l| l.lines.clone()).collect();
            o.world.acct.shown(self.panels.shown().map(PanelId::name), o.world.books.social.character.as_deref()); // pkg-panels-acct
            o.world.acct.ql_pending = self.quest.questlines().map(|l| l.pending.clone()).unwrap_or_default(); // pkg-panels-acct
            let pose = self.interior.room().map(|_| {
                crate::panels::decor_tool_acct::Pose::of(
                    self.cam.eye.map(f64::from),
                    self.cam.forward().map(f64::from),
                    self.interior.room_frame(),
                    1.6,
                )
            }); // pkg-panels-acct
            crate::panels::decor_tool_acct::step(&mut o.world.acct, pose); // pkg-panels-acct
            let (care, wagon) = self.scenes3.upkeep_rules.unwrap_or((None, None)); // pkg-panels-acct
            let now = self.scenes3.sky.map_or(0.0, |(ms, _)| dfo_travel::clock::shared_classic_minutes(ms)); // pkg-panels-acct
            let hcc = crate::panels::stable_acct::hcc_on(&self.screens.store, true); // pkg-panels-acct
            let inside = self.interior.room().is_some(); // pkg-panels-acct
            crate::panels::stable_acct::step(
                o,
                dfo_net::ui::inbound_acct_stable::StableIn { hcc, inside, care, wagon, now },
            ); // pkg-panels-acct
            o.frame_hooks(&mut self.doors, &mut self.panels.feed, &mut self.stream, journal);
            // hosts3-social: the chat's book and the hub's picture into their windows (offline keeps the samples)
            let p = &mut self.panels;
            crate::panels::social::feed_chat(&mut p.feed, &mut o.world, &p.layers.chat, &p.intents);
            let wall = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0.0, |d| d.as_millis() as f64);
            crate::panels::social::feed_social(&mut p.feed, &mut o.world, wall);
        }
        if heir_open && self.panels.feed.succession.is_some() {
            // pkg-panels-acct: the Succession stands over the Family window that passed the mantle
            let skin = self.skin(); // pkg-panels-acct
            let player = Ctx::of(&*self.source).player; // pkg-panels-acct
            self.panels.open(PanelId::Succession, skin, player); // pkg-panels-acct
        }
        if transfer_open && self.panels.feed.home_door.is_some() {
            let (skin, player) = (self.skin(), Ctx::of(&*self.source).player); // pkg-panels-acct
            self.panels.open(PanelId::HomeTransfer, skin, player); // pkg-panels-acct
        }
        let knocks = [self.play_clock.frame(self.clock_ms, true), self.doors.frame(self.clock_ms)];
        knocks.into_iter().flatten().for_each(|i| self.input.push(i));
        let picked: Vec<String> = self
            .panels
            .intents
            .iter()
            .filter_map(|i| match i {
                // pkg-screens: the Enhanced list picker's pick goes back to its owner, the travel map
                dfo_intent::Intent::Ui(u) if u.screen == crate::panels::enh::LIST_PICKER => u.args.first().cloned(),
                _ => None,
            })
            .collect();
        self.panels
            .intents
            .retain(|i| !matches!(i, dfo_intent::Intent::Ui(u) if u.screen == crate::panels::enh::LIST_PICKER));
        picked.iter().for_each(|name| self.screens.find_place(name));
        // pkg-screens: the Screenshots pane's asks on the gallery, and its reads (shotsPane.js)
        let enhanced = self.skin().is_enhanced();
        let sb = &mut self.screens;
        crate::host::shots::heard_asks(
            &mut self.shots,
            &mut self.panels.intents,
            &mut self.panels.feed.shots,
            &mut self.panels.feed.shot_pictures,
            &mut sb.store,
            &sb.bindings,
            enhanced,
        );
        // the card table strip's presses go to the table's host
        self.panels.intents.retain(|i| match i {
            dfo_intent::Intent::Ui(u) if u.screen == "cardTable" => {
                self.cards.press(&u.verb, u.args.first().and_then(|a| a.parse().ok()));
                false
            }
            _ => true,
        });
        // pkg-screens end
        for i in self.screens.intents.drain(..).chain(self.panels.intents.drain(..)) {
            // hosts3-gaps4: the transport window's pick sets the view's ride (mountRig.js onMode; the mode is ours)
            if let dfo_intent::Intent::Ui(a) = &i {
                if (a.screen.as_str(), a.verb.as_str()) == ("transport", "Mode") {
                    let dragon = self.panels.feed.transport.is_some_and(|o| o.dragon);
                    self.scenes3.ride.pick(a.args.first().map_or("", String::as_str), dragon);
                }
                // the harbourmaster's tab shown has the sea's boards read (seaSeasonHost.js, seaBountyHost.js office)
                if (a.screen.as_str(), a.verb.as_str()) == ("yard", "Tab") {
                    self.combat.feed.sea.office = a.args.first().is_some_and(|t| t == "Office");
                }
            }
            self.input.push(i);
        }
        let overlay = self.screens.is_open() || self.panels.is_open();
        let (plus, targets) = (self.skin().is_plus(), self.panels.targets());
        self.panels.pads.poll();
        let asks = self.panels.pads.tick(dt, &self.screens.bindings, overlay, self.panel_size(), plus, targets);
        self.pad_requests(asks);
        if std::mem::take(&mut self.screens.settings_changed) {
            use dfo_ui::menu::PauseState;
            let s = &self.screens.store;
            let mut engine = self.audio.engine.lock().unwrap_or_else(|e| e.into_inner());
            engine.set_sound_volume(s.sound_volume());
            engine.set_music_volume(s.music_volume(), false);
        }
        self.arrive(gpu)?;
        self.input.frame(dt as f32);
        self.acc += dt;
        let mut frame_intents = Vec::new();
        // hosts3-sd2: offline a window over the dungeon holds its world (DFU's pause); online only over the dead
        let shared = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().is_some();
        let v = self.source.view();
        let dungeon = matches!(v.place, Some(Place::Dungeon { .. }));
        let held = dungeon
            && crate::hosts::exterior2::window_world::window_holds_dungeon(overlay, v.hud.health.0 > 0.0, shared);
        // pkg-worldhosts: what the street doors' gates read (the clock, the player's level and Lockpicking, online)
        let (level, lockpick) = self.source.player().map_or((1.0, 0.0), |p| {
            let pick = p.skills.iter().find(|k| k.name == "Lockpicking").map_or(0, |k| k.value);
            (f64::from(p.level), f64::from(pick))
        });
        let steal = self.input.mode == crate::input::Mode::Steal;
        let served = self.combat.gs.session.is_some();
        let presentation = self.screens.store.get("GUI/ShopQualityPresentation", "0").parse().unwrap_or(0);
        self.interior.world = crate::hosts::interior::DoorWorld {
            minute: v.minute,
            level,
            lockpick,
            online: shared,
            steal,
            served,
            presentation,
            info: self.input.mode == crate::input::Mode::Info,
            now_ms: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0.0, |d| d.as_secs_f64() * 1000.0),
        };
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            let now_ms = self.interior.world.now_ms;
            self.interior.homes.character = o.driver.character_id();
            // the player's standing for a greeting's reaction (the save the driver holds)
            if let Some(e) = o.driver.entity.as_ref() {
                self.interior.standing = crate::hosts::interior::people::Standing::of(e);
            }
            let social = &o.world.social.picture;
            let members = social
                .party
                .as_ref()
                .map_or_else(Vec::new, |p| p.members.iter().filter_map(|m| serde_json::to_value(m).ok()).collect());
            self.interior.instance.feed = crate::hosts::interior::instance::Feed {
                online: shared,
                instance_ok: o.driver.relay.as_ref().is_some_and(|r| r.ok("inst")),
                account: social.acct.clone(),
                character: o.driver.character_id(),
                members,
                quests: std::mem::take(&mut self.interior.instance.feed.quests),
                guild: self.interior.instance.feed.guild.take(),
                guild_ok: o.driver.relay.as_ref().is_some_and(|r| r.ok("guildInst")),
            };
            if let Some(room) = o.driver.room.as_deref() {
                self.interior.instance.joined(room);
            }
            o.driver.home_asks.append(&mut self.interior.homes.asks);
            for (ask, v) in std::mem::take(&mut o.driver.home_heard) {
                // my guild (guildBook.js _refresh): its castles, for the instance door
                if ask.route == "accountGuilds.mine" && v["ok"] == true {
                    self.interior.instance.feed.guild = v["data"]["guild"].as_object().map(|g| g.clone().into());
                }
                self.interior.homes.heard(&ask, &v, now_ms);
            }
        }
        if let Some(h) = &mut self.hud {
            self.interior.homes.says.drain(..).for_each(|t| h.text.say(&t));
        }
        // the marks' quest pool: the Individuals a live quest holds (not ended, broken or set aside)
        let quest_factions = self.quest.machine.as_ref().map_or_else(Vec::new, |m| {
            let live = m.quests().iter().filter(|q| !q.complete && !q.tombstoned && q.shelved_at.is_none());
            let persons = live.flat_map(|q| q.resources.iter().filter_map(|r| r.person()));
            persons.filter_map(|p| p.faction_id).map(i64::from).collect()
        });
        self.interior.set_pools(crate::hosts::interior::npc_marks::Pools { quest_factions });
        // the quest machine's people at the building stood in (sceneMount.js standNPC)
        if let Some(m) = self.quest.machine.as_ref() {
            self.interior.mount_quests(m.quests());
        }
        // the instance door's quests (instancePlaces.js's read of the machine), and the epochs it minted kept on them
        if let Some(m) = self.quest.machine.as_mut() {
            for (uid, e) in self.interior.instance.minted.drain(..) {
                if let Some(q) = m.quest_mut(uid) {
                    q.instance_epoch = serde_json::json!(e);
                }
            }
            let live = m.quests().iter().filter(|q| !q.complete && !q.tombstoned && q.shelved_at.is_none());
            self.interior.instance.feed.quests = live
                .map(|q| {
                    let places = q.resources.iter().filter_map(|r| r.place()?.site.as_ref());
                    let resources: Vec<serde_json::Value> = places
                        .map(|s| {
                            serde_json::json!({ "isPlace": true, "siteDetails": {
                            "siteType": s.site_type, "mapId": s.map_id, "buildingKey": s.building_key } })
                        })
                        .collect();
                    serde_json::json!({ "uid": q.uid, "instanceEpoch": q.instance_epoch, "resources": resources })
                })
                .collect();
        }
        // pkg-worldhosts end
        while self.acc >= TICK {
            self.acc -= TICK;
            self.prev_eye = self.source.view().pose.eye;
            let (place, eye, fwd) = (self.source.view().place.clone(), self.cam.eye, self.cam.forward());
            // pkg-screens: the Hall of Records' shelves act where the seats keep one in this town
            self.interior.records_here =
                self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().is_some_and(|o| o.records_here());
            self.interior.rolls_here = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().is_some();
            // pkg-screens end
            // pkg-winrows-streetpress: a street walker before the door takes the press first (the nearest hit wins);
            // the place's walls stop it (OnlineWorld::floor's collider)
            let street_here = matches!(place, None | Some(dfo_intent::Place::Exterior { .. }));
            let (intents, street_met) = match street_here {
                true => {
                    let door = self.interior.door_ahead(eye, fwd);
                    let o = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
                    let world = crate::hosts::living::PressWorld { walls: o.map(|o| o.floor().0), door, climate: None };
                    self.living.take_press(self.input.take_tick(), eye, fwd, &world)
                }
                false => (self.input.take_tick(), None),
            };
            // pkg-winrows-streetpress end
            let intents = self.interior.take_door(intents, place.as_ref(), eye, fwd);
            // pkg-worldhosts: a press on a merchant yard asks its trade
            let intents = self.yards.take_press(intents, eye, fwd);
            // pkg-dungeon: a press on a graveyard's headstone searches it (worldModes.js's `grave:` arm)
            let intents = {
                let own = match (place.as_ref(), self.loaded.as_ref()) {
                    (Some(Place::Exterior { px, py, .. }), Some(l)) => Some(((*px, *py), &l.graves[..])),
                    _ => None,
                };
                let ring =
                    self.loaded.as_ref().and_then(|l| l.ground.as_ref()).into_iter().flat_map(|g| g.ring_graves());
                let yards: Vec<_> = own.into_iter().chain(ring).collect();
                let (e, d) = (eye.map(f64::from), fwd.map(f64::from));
                let feet = [e[0], e[1] - dfo_motor::motor::EYE_HEIGHT, e[2]];
                let info = self.input.mode == crate::input::Mode::Info;
                // the epitaph's pick: flavour only, off the clock
                let roll = (self.clock_ms * 0.618_033_988_7).fract();
                self.combat.social.presses.take(intents, place.as_ref(), &yards, e, d, feet, info, roll)
            };
            // pkg-dungeon end
            // online, a press on a room's person opens their window (hosts/interior people)
            self.world.scene.sections.sisters = self.interior.wyrd_sisters(); // pkg-panels-open
            if self.interior.take_wyrd() {
                self.input.push(crate::panels::ask_named("wyrd", "Open", vec![]));
                // pkg-panels-open: witchesHost.js shop -> noteAct('wyrd-met') (qlActs.js), heard by the quest machine
                if let Some(m) = self.quest.machine.as_mut() {
                    m.questlines_act("wyrd-met", 1.0); // pkg-panels-open
                }
            }
            // pkg-screens: the guild logo's file, read, to the guild window
            if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
                if let Some((id, bytes)) = o.driver.logo.take() {
                    self.screens.set_logo(id, bytes);
                }
                // pkg-screens: the card table's frames in, its words out, its panel's model
                crate::hosts::card_table::tick(&mut self.cards, &mut o.world, &mut o.driver, self.clock_ms);
            }
            self.panels.feed.card_hud = self.cards.model(self.clock_ms);
            // pkg-screens: a press on a tavern's card table seats the player; a body that moves stands him up
            if let Some(i) = self.interior.take_table() {
                let body = self.source.view().pose.eye;
                let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
                crate::hosts::card_table::sit_at(
                    &mut self.cards,
                    &self.interior.tables,
                    i,
                    body,
                    self.interior.quality(),
                    online,
                    self.clock_ms,
                );
                if let Some(v) = self.cards.view {
                    (self.input.yaw, self.input.pitch) = (v.yaw, v.pitch);
                }
            }
            let moved = self.cards.view.is_some_and(|v| {
                let e = self.source.view().pose.eye;
                (0..3).any(|k| (e[k] - v.body[k]).abs() > 0.05)
            });
            if moved {
                self.cards.stand();
            }
            // pkg-screens: a press on a palace's Hall of Records shelf reads the seat's Chronicle
            let shelf = self.interior.take_shelf();
            if let (true, Some(o)) = (shelf, self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>()) {
                o.read_records();
            }
            let roll = self.interior.take_roll();
            if let (Some((t, g)), Some(o)) =
                (roll, self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>())
            {
                o.read_roll(t, g);
            }
            // pkg-screens end
            let met = self.interior.take_met();
            // pkg-winrows-residents
            let met = met.or(street_met);
            // pkg-winrows-talk: a resident's legacy topic rows laid on the talk they open
            let met = met.map(|m| crate::hosts::windows::talk_topics::lay(m, &self.windows.legacy));
            // pkg-winrows-towntalk3: the legacy rows laid again with the resident's real regard
            let met = match (met, self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>()) {
                (Some(m), Some(o)) => {
                    let regard = m.resident.as_ref().and_then(|r| o.resident_regard(r));
                    Some(crate::hosts::windows::talk_topics::lay_regard(m, &self.windows.legacy, regard))
                }
                (m, _) => m,
            };
            // pkg-winrows-towntalk3 end
            if let (Some(m), Some(o)) = (met, self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>()) {
                o.met(m);
            }
            // pkg-staff input: typed staff lines and the staff draw's presses become the staff hosts' requests
            let mut staff_out = crate::hosts::combat::Out::default();
            let (st, feed) = (&mut self.combat.staff, &self.combat.feed.staff);
            let intents = crate::hosts::staff3::input::claim(st, feed, intents, self.clock_ms, false, &mut staff_out);
            self.staff_said(staff_out);
            let (s3, stand) = (&mut self.staff3, &self.stream.poi);
            let intents = crate::hosts::staff3::input::claim_editor(&mut s3.poi, &mut s3.uv, stand, intents);
            // pkg-winrows-reach2: a Portal Stone used and the map's pick while one is armed are the stone host's
            // (src/scenes/world.js openPortal -> portalStoneHost.js openPortalStone, the map's onTeleport -> standPortal)
            let intents = {
                let player = self.source.player();
                crate::hosts::windows::portal_stone::route(intents, player, self.windows.portal_stone.armed())
            };
            // pkg-winrows-reach2 end
            // pkg-winrows-econday: portalStoneHost.js lockRefused reads pvpFlagHost.js pvpFightLeft
            self.windows.portal_stone.fight_left_ms = self.combat.pvp.flag.fight_left(self.clock_ms);
            // pkg-winrows-wtwin: a typed `/town` line is the town economy's (world.js onSend -> townEcon.command)
            let intents = self.windows.town_econ.claim(intents);
            // pkg-winrows-towntalk2: the talk's Where is, tone and legacy rows answered by dfo_rulestalk
            let intents = match self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
                Some(o) => {
                    let w = &mut self.windows;
                    o.town_talk(
                        intents,
                        &mut w.town_talk,
                        &mut w.town_talk_host,
                        &mut w.town_talk_dir,
                        &mut self.interior.work,
                    )
                }
                None => intents,
            };
            // pkg-winrows-towntalk2 end
            // pkg-winrows-talk: a legacy topic's row picked in the talk is the legacy host's Topic press
            let intents = {
                // pkg-winrows-talkctx: the resident's regard and the town's name ride the press's ctx
                let talk = self.source.player().and_then(|p| p.talk.clone());
                let (regard, town) = match self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
                    Some(o) => o.talk_ctx_of(talk.as_ref(), &self.windows.town_talk_dir),
                    None => (0.0, String::new()),
                };
                let player = self.source.player();
                let talk = player.and_then(|p| p.talk.as_ref());
                // pkg-winrows-towntalk: the talk's tone and the sheet ride the legacy press
                let tt = &self.windows.town_talk;
                crate::hosts::windows::talk_topics::route_ctx(intents, talk, tt, player, regard, &town)
            };
            // pkg-winrows-talk end
            // pkg-winrows-popup: a map pick (not a stone's) waits on the travel popup; its Begin sends the journey
            let intents = {
                let from = self.source.view().place.as_ref().and_then(dfo_intent::Place::pixel);
                let from = from.filter(|&(x, y)| dfo_terrain::in_bay(x, y));
                let w = &mut self.windows;
                crate::hosts::windows::trip_popup::route(intents, &mut w.trip, from, w.fare.as_ref())
            };
            // pkg-winrows-popup end
            if !held {
                self.source.tick(TICK, &self.combat.fight.swing_of(&intents));
            }
            frame_intents.extend(intents);
            self.sprites.observe(&self.source.view().mobiles);
            self.arrive(gpu)?;
            self.follow_ground(gpu);
            self.update_sky(gpu);
        }
        self.place_camera();
        // pkg-staff input: the POI editor's door, then its eye flown and made the frame's (poiEditorMount.js enter,
        // world.js `poiEditor.cameraFrame` and the frame's eye)
        self.staff_editor_frame(dt);
        crate::world::seams::read(self.source.view());
        self.online_rows();
        self.junction_step(false);
        self.world.step_tells(self.clock_ms);
        let outside = self.loaded.as_ref().is_some_and(|l| l.ground.is_some());
        let weather = self.shown_weather();
        // hosts3-gaps7: Windfall leans by the sky's own wind (world.js `heading: wd.on ? wd.dir : null`)
        let heading = self.scenes3.passes.wind_heading(self.clock_ms / 1000.0);
        if let Some(day) = self.world.scene.wind.as_mut() {
            day.heading = heading;
        }
        self.world.step_world(self.clock_ms, self.cam.eye, &weather, outside);
        let (enhanced, store) = (self.skin().is_enhanced(), &self.screens.store);
        let own_sounds = enhanced && store.get("pref:soundEnhancements", "true").eq_ignore_ascii_case("true");
        let wall_ms =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
        // hosts3-dungeon: the court's state while its floor is shown (his host's words), and the breach's circle
        let court = self.world.scene.gate.is_some().then(|| self.source.as_any_mut());
        self.dungeon.court = court
            .and_then(|o| o.downcast_mut::<crate::online::OnlineWorld>())
            .map(|o| (o.world.gate.state().clone(), o.world.relay_now(wall_ms)));
        // hosts3-gaps2: the breach's door words, and the relay's words the scene hosts hear (Delve, Hollow, realm, party)
        let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
        let open = |h| online.as_ref().is_some_and(|o| o.world.scene.eg_gate_open(h));
        self.dungeon.step_eg(self.world.scene.elite.as_ref(), open);
        if let Some(o) = online {
            let (words, party) = (std::mem::take(&mut o.world.host_words), &o.world.social.picture);
            let h = crate::hosts::dungeon::heard::Hearers {
                dungeon: &mut self.dungeon,
                sd: &mut self.sd,
                quest: &mut self.quest,
            };
            crate::hosts::dungeon::heard::route(words, h, &|a| party.in_my_party(a), wall_ms);
        }
        // hosts3-feeds: the online sky's clock (none offline), and the game's data for the snow lane and the gate's scan
        let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
        self.scenes3.gate_falls = online.as_ref().map_or_else(Default::default, |o| o.world.gate.falls().collect());
        self.scenes3.defenders_allowed =
            crate::hosts::scenes3::raid::defenders_allowed(online.as_ref().and_then(|o| o.driver.entity.as_ref()));
        self.scenes3.sky = online.map(|o| o.world.sky_clock());
        self.scenes3.arena2.clone_from(&self.arena2);
        // pkg-worldhosts: the theatres past the Bay scanned once, outdoors online
        if outside && self.scenes3.sky.is_some() {
            self.theatres.ask(self.arena2.as_deref());
        }
        self.theatres.take();
        // pkg-worldhosts: the standing POIs' parts in the online motor's collider
        let feet = self.cam.eye.map(f64::from);
        let feet = [feet[0], feet[1] - dfo_scene::build::EYE_HEIGHT, feet[2]];
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            self.poi_solids.file(&mut o.collider, self.stream.poi.colliders(), feet);
        }
        // pkg-worldhosts: the bounty host's character level and the map its pack's ground is read off
        self.hosts.bounty.level = self.source.player().map_or(1.0, |p| f64::from(p.level.max(1)));
        if self.hosts.bounty.arena2.is_none() {
            self.hosts.bounty.arena2.clone_from(&self.arena2);
        }
        // the soundscape's wind: windDrive over the sky's model (shared.js windModel), the default air without one
        let tsec = self.clock_ms / 1000.0;
        self.hosts.soundscape.wind = self.scenes3.passes.wind.as_ref().map(|m| {
            let wd = dfo_hosts::wind_drive::wind_drive(Some(m.vector()), Some(m.gust(tsec)), tsec, 0.0);
            (wd.strength01, wd.gust)
        });
        // hosts3-gaps1: the outdoor hosts' relay words, my wild self (wildSelf: the hub's account) and the live session
        let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
        let (words3, me3, session3) = online.map_or((Vec::new(), None, false), |o| {
            let me = dfo_arena::pvp::remains::wild_self(o.world.social.picture.acct.as_deref(), None);
            (o.world.take_scene3_words(), me, o.world.signed_in)
        });
        self.scenes3.wild_session = session3;
        // hosts3-close: festivalClient.js festivalLive: signed in and inside the festival's days
        // shortcut: a guest's session and the service's own shut word (festivalShut's `_rest`) are not told apart here
        self.scenes3.witches.live = session3 && dfo_trades::festival::festival_open(wall_ms);
        // hosts3-gaps7: the owed seizures' rooms whose relay signs the collect (online.js wildCollectAt)
        let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
        let relay = online.and_then(|o| o.driver.relay.as_ref());
        let rooms = self.scenes3.wild_seize.rooms().filter(|r| relay.is_some_and(|s| s.wild_collect_at(r)));
        self.scenes3.collect_rooms = rooms.map(str::to_owned).collect();
        // hosts3-gaps7: the save's pack the saddle's upkeep reads, copied when it changes
        let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
        let items = online.and_then(|o| o.driver.entity.as_ref()).and_then(|e| e["items"].as_array());
        if items != self.scenes3.pack.as_ref() {
            self.scenes3.pack = items.cloned();
        }
        let (eye, fwd) = (self.cam.eye.map(f64::from), self.cam.forward().map(f64::from));
        let (view, loaded, sea) = (self.source.view(), self.loaded.as_ref(), self.sea);
        // pworld: the soundscape's made beds are registered with this engine
        self.hosts.soundscape.engine.get_or_insert_with(|| self.audio.engine.clone());
        let hf = crate::hosts::exterior::HostFrame {
            dt,
            wall_ms,
            view,
            eye,
            fwd,
            outside,
            loaded,
            sea,
            enhanced,
            own_sounds,
            paused: overlay,
            fog: self.world.lighting.fog_color.map(f64::from),
            store,
        };
        // hooks: the land trace past the Bay for the aurora's place rule, asked on the first Enhanced outdoor frame
        if enhanced && outside {
            self.hosts.aurora.ask_trace(self.arena2.as_deref());
        }
        // pkg-worldhosts-passes: the land's weather map for the aurora's cover
        // loaded when the aurora needs it (the Enhanced sky outdoors), not only for the forecast or the snow
        if enhanced && outside && self.hosts.aurora.weather.is_none() {
            self.hosts.aurora.weather = self.scenes3.land_weather();
            self.hosts.ambient.weather = self.hosts.aurora.weather;
        }
        // pkg-worldhosts-passes end
        let mut host_out = self.hosts.step(&hf);
        // pkg-worldhosts: the bounty's reward notice opens the Payday window when the screen is free
        if !self.panels.is_open() {
            if let Some(n) = self.hosts.bounty.notice.take() {
                self.panels.feed.payday = Some(crate::hosts::exterior::bounty::payday_of(&n));
                let player = self.source.player().cloned().unwrap_or_default();
                self.panels.open(crate::panels::PanelId::Payday, self.skin(), &player);
            }
        }
        // hosts3-jungle
        self.jungle_floor.step(&hf, self.arena2.as_deref(), &mut self.world.floor);
        // pkg-winrows-wtworld: the Rocket's lines and made farts (rocketHost.js frame)
        self.world.take_rocket_words(&mut host_out.says, &mut host_out.made);
        // pkg-worldhosts-passes
        self.world.hosted.feed(&mut host_out);
        if !host_out.made.is_empty() {
            if let Ok(mut e) = self.audio.engine.lock() {
                if let Some(bank) = e.bank.as_mut() {
                    for (key, samples, rate) in host_out.made.drain(..) {
                        bank.register(&key, samples, rate);
                    }
                }
            }
        }
        // hooks: Morrowind's spell effects' streams for the particles pass (mwMagicFx.js update)
        let cam_view = self.cam.view().map(f64::from);
        self.world.hosted.draws.vfx = self.magic.mw_fx.update(if overlay { 0.0 } else { dt }, &cam_view, eye);
        // pkg-worldhosts-passes end
        self.dungeon.served = self.doors.server_holds_foes_here();
        // hosts3-dungeon2: a game server that runs the room's foes holds them too (gsFoesHost.js setDungeonAuthority)
        self.dungeon.served |= self.combat.gs.hosts.foes.live();
        let pool = &mut self.combat.gs.game.pool;
        // hosts3-gaps6: the server's layout foes join the pool beside the told ones (dungeonContext.js applyFoesFrame)
        let layout = &self.dungeon.layout;
        let tells = [self.world.scene.foes.as_slice(), &layout.tells()].concat();
        let mobiles = [self.source.view().mobiles.as_slice(), &layout.mobiles(self.clock_ms, false)].concat();
        pool.step(&tells, &mobiles);
        self.dungeon.lying = pool.lying();
        self.audio.bus.post_all(pool.cues.drain(..));
        self.dungeon.step(&hf, self.cam.yaw as f64, &mut host_out);
        // pkg-worldhosts: the town's merchant yards (src/scenes/merchantYardsHost.js frame), outdoors on the town's own
        let town = loaded.and_then(|l| l.town.as_ref()).filter(|_| outside);
        let sites: Vec<_> = town
            .map(|t| {
                let o = t.origin.map(f64::from);
                let at = |s: &dfo_worldrules::yards::YardSite| dfo_worldrules::yards::YardSite {
                    x: o[0] + s.x,
                    z: o[1] + s.z,
                    ..s.clone()
                };
                t.yards.iter().map(|y| (at(y), t.folk)).collect::<Vec<_>>()
            })
            .unwrap_or_default()
            .into_iter()
            .chain(
                loaded
                    .and_then(|l| l.ground.as_ref())
                    .filter(|_| outside)
                    .into_iter()
                    .flat_map(|g| g.ring_yards().cloned()),
            )
            .collect();
        self.yards.frame(&sites, &|x, z| hf.ground_at(x, z), Some(eye), self.clock_ms);
        // portHost.js sites and lit: the drawn town's lighthouse and the ring towns', lit in the lanterns' hours (the
        // offline sea sample keeps its own)
        let lights = &mut self.world.scene.sections.lighthouses;
        if !lights.first().is_some_and(|h| h.key == "sample-light") {
            let own = town.map(|t| {
                let o = t.origin.map(f64::from);
                let at = |s: &dfo_worldrules::yards::YardSite| dfo_worldrules::yards::YardSite {
                    x: o[0] + s.x,
                    z: o[1] + s.z,
                    ..s.clone()
                };
                t.ports.iter().map(|(k, s)| (k.clone(), at(s))).collect::<Vec<_>>()
            });
            let ring = loaded.and_then(|l| l.ground.as_ref()).filter(|_| outside);
            let ports: Vec<_> = own
                .unwrap_or_default()
                .into_iter()
                .chain(ring.into_iter().flat_map(|g| g.ring_ports().cloned()))
                .collect();
            let lit = dfo_hosts::clock::is_city_lights_on(f64::from(self.source.view().minute));
            *lights = crate::world::sections::port_lighthouses(ports.iter(), &|x, z| hf.ground_at(x, z), lit);
        }
        // hosts3-gaps1
        words3.iter().for_each(|(on, args)| self.scenes3.heard(on, args, me3.as_deref(), wall_ms, &mut host_out));
        // hosts3-scenes
        self.scenes3.step(&hf, &mut host_out);
        // pkg-panels-trade: the broker's eye, row and feet
        let (broker_eye, broker_fwd) = (hf.eye, hf.fwd);
        self.world.scene.sections.broker = self.scenes3.broker.row(wall_ms);
        let broker_feet = [hf.eye[0], hf.eye[1] - dfo_scene::build::EYE_HEIGHT, hf.eye[2]];
        // hosts3-gaps4: the ride's frame (the saddle's pace and panel, my dragon's view)
        let gallop = self.input.action_down(&self.screens.bindings, "Run");
        let (staff_dragon, pref) = (self.combat.staff.dragon.riding(), store.get("pref:saddlePanel", "auto"));
        // hosts3-gaps7: the upkeep's tiers (upkeepSwitch.js horseCareRules, wagonUpkeepRules) the saddle's rows read
        let tier = |k: &str| match store.get(k, "") {
            "false" => serde_json::Value::Bool(false),
            t => serde_json::Value::String(t.to_owned()),
        };
        let (care, wagon) = (tier(dfo_trades::upkeep::HORSE_CARE_PREF), tier(dfo_trades::upkeep::WAGON_UPKEEP_PREF));
        self.scenes3.upkeep_rules = Some((
            dfo_trades::upkeep::horse_care_rules(enhanced, Some(&care)),
            dfo_trades::upkeep::wagon_upkeep_rules(enhanced, Some(&wagon)),
        ));
        // The panel's key (inputActions.js SaddlePanel, F2 by default).
        self.scenes3.saddle.key(self.input.action_down(&self.screens.bindings, "SaddlePanel"));
        // saddleHost.js onRequest: the panel's presses since the last frame
        for r in std::mem::take(&mut self.panels.saddle_presses) {
            self.scenes3.saddle.press(r, &mut host_out);
        }
        self.panels.feed.saddle =
            self.scenes3.ride_frame(&hf, plus, staff_dragon, f64::from(self.cam.yaw), gallop, pref);
        // hosts3-feeds: the dev test room's ask, offline
        self.staff3.step(self.scenes3.sky.is_some(), self.source.player().is_some(), &mut host_out.intents);
        self.interior.step(&hf, &mut host_out);
        // hosts3-sd
        // shortcut: the Hour stands slot 1 (hour_hosts' own); take the Hollow's slot once the feed names the realm.
        self.sd.step(self.dungeon.hours.as_ref(), 1.0, &hf, &mut host_out);
        // hosts3-sends: the service's answers to the scene hosts' asks, each to the host that asked; online, the Delve's
        // plan word and the questlines' claims due are sent
        let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
        let (answers, signed) =
            online.map_or((Vec::new(), None), |o| (o.world.take_host_answers(), Some(o.world.signed_in)));
        for (route, body, a) in answers {
            if route == "accountGuilds.arms" {
                // pkg-dungeon
                let now = self.clock_ms / 1000.0;
                host_out.intents.extend(self.magic.aura.arms_answered(&body, &a, now));
            } else if route == "accountQuestlines.claim" {
                host_out.says.extend(self.quest.claim_answered(&body, &a, wall_ms, self.source.player()));
            } else {
                self.scenes3.answered(route, &body, &a, wall_ms, &mut host_out);
            }
        }
        if let Some(signed) = signed {
            if let Some(w) = self.dungeon.delve.as_mut().and_then(|d| d.plan_word(wall_ms)) {
                host_out.intents.push(crate::hosts::combat::ask("delve", "word", vec![w.to_string()]));
            }
            // hosts3-gaps6: my words and acts at the Delve's sites, once the room keeps my plan
            let lv = self.source.player().map_or(1.0, |p| f64::from(p.level));
            let feet = [eye[0], eye[1] - dfo_scene::build::EYE_HEIGHT, eye[2]];
            if let Some(d) = self.dungeon.delve.as_mut().filter(|d| d.plan_heard) {
                for w in d.words(feet, lv) {
                    host_out.intents.push(crate::hosts::combat::ask("delve", "word", vec![w.to_string()]));
                }
            }
            self.quest.ask_claims(crate::hosts::quest::questline::ready(true, signed), wall_ms);
        }
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            let broker_wall = |e, d, m| crate::hosts::broker_trade::wall_along(&o.collider, e, d, m); // pkg-panels-trade
            let b = &self.scenes3.broker; // pkg-panels-trade
            b.press(&frame_intents, broker_eye, broker_fwd, wall_ms, &broker_wall, &mut host_out); // pkg-panels-trade
            self.scenes3.broker.stand(&mut o.collider, Some(broker_feet)); // pkg-panels-trade
        } // pkg-panels-trade
        self.audio.bus.post_all(host_out.cues);
        host_out.intents.into_iter().for_each(|i| self.input.push(i));
        if let Some(h) = &mut self.hud {
            host_out.says.iter().for_each(|t| h.text.say(t));
        }
        // the online driver's game server word (NetWorld::heard_gs), oldest first, routed by the combat list's hosts
        if let Some(rows) = self.source.gs_rows().and_then(|b| b.downcast::<dfo_net::gs_feed::GsRows>().ok()) {
            self.combat.feed.gs.events.extend(rows.events);
        }
        // pkg-worldhosts: a street door's bash asked of the seat, and the seat's answer (gsBashLaw.js readGsBashAnswer)
        if let Some(f) = self.interior.bash_ask.take() {
            if let Some(gs) = self.combat.gs.session.as_mut() {
                gs.send_frame(&f);
            }
        }
        for e in &self.combat.feed.gs.events {
            let dfo_net::gs::GsEvent::Frame(f) = e else { continue };
            if f["t"] == "deed" && f["k"] == "bs" {
                if let Some(q) = f["q"].as_u64() {
                    let place = self.source.view().place.clone();
                    self.interior.bash_answered(q as u32, f["ok"] == 1, place.as_ref(), self.cam.eye);
                }
            }
        }
        // pkg-worldhosts end
        // online, the combat list's hosts speak on the driver's seat: one socket, as the JS page has one
        if self.combat.gs.session.is_none() {
            let seat = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
            self.combat.gs.session = seat.and_then(|o| o.driver.gs.take());
            self.seat_lent = self.combat.gs.session.is_some();
        }
        // gsout: the PvP hosts' online rows: my relay id, the referee's words, my feet, facing and life, the place
        // shortcut: the street's watch has no client host (cityGuards.js), so the watch is not read yet.
        // pkg-dungeon: Cyrodiil's mask asked once online; my effects are the server's markers the fx rounds left
        let pixel = self.combat.feed.sea.pixel;
        self.combat.feed.pvp.effects = self.magic.worn_effects();
        if self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().is_some() {
            self.combat.pvp.wild.ask(self.arena2.as_deref());
        }
        self.combat.pvp.wild.take();
        // pkg-dungeon end
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            let (me, wref) = o.pvp_rows();
            let v = dfo_intent::WorldSource::view(&o.world);
            let e = v.pose.eye.map(f64::from);
            let p = &mut self.combat.feed.pvp;
            (p.me, p.wref) = (me, wref);
            p.outdoors = matches!(v.place, Some(Place::Exterior { .. }));
            p.alive = v.hud.health.0 > 0.0;
            p.feet = Some([e[0], e[1] - dfo_scene::build::EYE_HEIGHT, e[2]]);
            p.yaw = v.pose.yaw.into();
            // pkg-dungeon
            // world.js wildFrame: the relay referees the zone, and Cyrodiil's mask holds my map pixel
            let ring = pixel.map_or(0, |(x, y)| self.combat.pvp.wild.ring_at(x, y));
            p.zone = o.wild_ok() && ring > 0;
            p.motor = o.motor_state();
            // PVP-GUARDS (world.js): the watch stands in a town's streets, and settledAt reads the town's own row, the
            // Bay's or the one made up past it
            let place = v.place.clone();
            if self.street_zone.as_ref().is_none_or(|(at, _)| *at != place) {
                let z = match (&place, self.arena2.as_deref()) {
                    (Some(pl @ Place::Exterior { px, py, .. }), Some(a)) => crate::places::town_row(a, pl)
                        .ok()
                        .flatten()
                        .map(|loc| ((*px, *py), crate::hosts::combat::pvp::street_zone(*px, *py, &loc))),
                    _ => None,
                };
                self.street_zone = Some((place, z));
            }
            let town = self.loaded.as_ref().is_some_and(|l| l.town.is_some());
            p.watch = p.outdoors && town;
            let origin = self.loaded.as_ref().and_then(|l| l.ground.as_ref()).map(|g| g.origin());
            let wire = p.feet.zip(origin).map(|(f, o)| crate::online::scene_to_native(f, o));
            let street = self.street_zone.as_ref().and_then(|(_, z)| z.as_ref());
            p.settled = wire.is_some_and(|w| crate::hosts::combat::pvp::settled_in(w, street));
            // pkg-dungeon end
        }
        // pkg-worldhosts: the social hosts' grant and season rows (src/scenes/grantHost.js session(), seasonHost.js
        // maulProof): my cell's room while its grant law is on, the grants the relay signed, the Colossus proofs heard,
        // the relay's version word, my feet and the scene's origin.
        let origin = self.loaded.as_ref().and_then(|l| l.ground.as_ref()).map(|g| g.origin());
        let e = self.cam.eye.map(f64::from);
        let s = &mut self.combat.feed.social;
        (s.origin, s.feet) = (origin, Some([e[0], e[1] - dfo_scene::build::EYE_HEIGHT, e[2]]));
        // hosts3-social: the party hosts' inputs online; nothing pings under a window or with no body
        self.combat.feed.social.blocked = overlay || self.source.player().is_none();
        let (place, at) = (self.source.view().place.clone(), self.source.view().pose.eye);
        let me = self.source.player().map(|p| p.name.clone());
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            let origin = match o.cast_frame() {
                Some(crate::online::CastFrame::Cell(c)) => Some(c),
                _ => None,
            };
            let feet = [f64::from(at[0]), f64::from(at[1]) - dfo_motor::motor::EYE_HEIGHT, f64::from(at[2])];
            let wall = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0.0, |d| d.as_millis() as f64);
            let f = &mut self.combat.feed.social;
            crate::hosts::combat::social::fill_online(
                f,
                &mut o.world,
                place.as_ref(),
                feet,
                origin,
                me.as_deref(),
                wall,
            );
            // pkg-dungeon: a dungeon's pings stand in its room (party_ping.js pingPlace's `d:` key)
            if self.room_ident.as_ref().is_none_or(|(p, _)| *p != place) {
                let id = place
                    .as_ref()
                    .zip(self.arena2.as_deref())
                    .and_then(|(p, a)| crate::hosts::interior::doors::dungeon_identity(a, p));
                self.room_ident = Some((place.clone(), id));
            }
            let f = &mut self.combat.feed.social;
            f.room_id = self.room_ident.as_ref().and_then(|(_, id)| id.clone());
            // pkg-dungeon end
            // the relay keeps the graves (net/online.js owGraveOk)
            f.grave_ok = o.driver.relay.as_ref().is_some_and(|r| r.ok("owGrave"));
            f.online = true;
            f.grants_signed = std::mem::take(&mut o.world.grants_signed);
            f.maul_proofs = std::mem::take(&mut o.world.maul_proofs);
            f.relay.clone_from(&o.world.relay_v);
            // hosts3-peers: the players drawn here, which a ping's look can name (world.js pingCrowd's peers)
            // hosts3-peers2: those a pick may land on (openPeers): a concealed one only when a party mate
            f.peers = self.peers.open_peers(&o.world.social.picture.party_peers());
            // hosts3-peers2: the place's foes and the street's walkers, for the ping's subject
            let foe = |m: &dfo_intent::Mobile| match m.kind {
                dfo_intent::MobileKind::Monster { mobile_type, .. } => {
                    Some((i64::from(mobile_type), m.feet.map(f64::from)))
                }
                _ => None,
            };
            f.foes = dfo_intent::WorldSource::view(&o.world).mobiles.iter().filter_map(foe).collect();
            f.persons = self.living.street_people();
            let r = o.driver.relay.as_ref();
            let law_on = r.and_then(|r| r.grant_mode.as_deref()).is_some_and(|m| m != "off");
            f.grant_room = r.and_then(|r| r.room.clone()).filter(|_| law_on);
            // src/scenes/seatHallHost.js deps: the seat on the map id I stand in, and my guild
            let place = dfo_intent::WorldSource::view(&o.world).place.clone();
            if self.seat_map.as_ref().is_none_or(|m| m.0 != place) {
                let row = match (&self.arena2, &place) {
                    (Some(a), Some(p)) => places::bay_row(a, p).ok().flatten(),
                    _ => None,
                };
                // townSeats' seatAtMapId: the seat of the place stood in (seatOfLocation over its row)
                // shortcut: isHub reads false (pickRegionHubs needs every Bay row); the hall reads tier, key and holder.
                let seat = row.and_then(|l| {
                    let v = serde_json::to_value(&l).ok()?;
                    let name = l.region_name.clone();
                    dfo_rulesd::systems::town::seats::seat_of_location(&v, &|_| name.clone(), &|_| false)
                });
                self.seat_map = Some((place, seat));
            }
            let seat = self.seat_map.as_ref().and_then(|m| m.1.as_ref());
            f.seat = seat.and_then(|seat| o.world.seats.dressed(seat));
            f.guild.clone_from(&o.world.seats.guild);
            // src/scenes/seasonHost.js stageSites: the Bay's fissures on the relay's clock, outdoors on the ground
            let bay = self.scenes3.bay_gate.as_ref().and_then(Option::as_ref).and_then(|g| g.scan());
            let now = o.world.sky_clock().0;
            f.fissures = match origin {
                Some(og) => self.season_sites.frame(now, bay, Some(&self.theatres), Some(&self.scenes3.roads), og),
                None => Vec::new(),
            };
        }
        // pkg-staff feed: the hub's staff words, my glyphs, the hub's search answer and where I stand, for the staff
        // hosts (src/scenes/world.js's staff wiring). The relay and the hub decide who is staff; this only carries words.
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            // the follow's own links (src/net/staffHook.js `tick`): the token each hello needs is asked as an intent;
            // the panel mints it for staff alone, so the server's check stands
            let h = &self.combat.staff.hook;
            let (target, ly) = (h.target().map(str::to_owned), h.layer());
            let asks = o.driver.staff_follow(target.as_deref(), self.combat.staff.eye.as_ref(), ly, self.clock_ms);
            for (sub, room) in asks {
                self.input.push(crate::hosts::combat::ask("staff", "token", vec![sub, room]));
            }
            let (words, glyphs, found) = o.staff_rows();
            let st = &mut self.combat.feed.staff;
            (st.frozen, st.nudged) = (words.frozen, words.nudged);
            st.follow_words = words.follow;
            (st.teleports, st.entered) = (words.teleports, words.entered);
            (st.glyphs, st.hub_found) = (glyphs, found);
            let outdoors = matches!(dfo_intent::WorldSource::view(&o.world).place, Some(Place::Exterior { .. }));
            let origin = self.loaded.as_ref().and_then(|l| l.ground.as_ref()).map(|g| g.origin()).filter(|_| outdoors);
            st.tagged = o.staff_tagged(origin);
            st.hidden = words.hidden;
            let h = &self.combat.staff.hook;
            let seen = o.staff_seen(h.target(), h.pid());
            st.eye_room = o.driver.staff_links.as_ref().and_then(|l| l.eye_room().map(str::to_owned));
            (st.seen, st.seen_rides) = (seen.map(|s| s.0), seen.is_some_and(|s| s.1));
        }
        // naval: the sea's ventures read online, the pixel I stand on and the storm overhead's strikes
        {
            let o = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
            let online = o.is_some();
            let wall =
                || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
            self.combat.feed.sea.clock = Some(o.as_ref().map_or_else(|| wall() * 1000.0, |o| o.world.sky_clock().0));
            self.combat.feed.sea.hub = o.map(|o| o.sea_words()).unwrap_or_default();
            let weather = self.shown_weather();
            // seawireC: the boards are read while the yard window is up (seaBountyHost.js `office`, the tab's read)
            // shortcut: read on any of its tabs, not only the harbourmaster's (the window's tab is its own).
            let office = self.panels.shown() == Some(crate::panels::PanelId::Yard);
            let sea = &mut self.combat.feed.sea;
            // online, `live` is the session's (online/mod.rs sea_feed: the relay's `wildOk`)
            if !online {
                sea.live = false;
            }
            // the boards are read only while the harbourmaster's tab stands open
            if !office {
                sea.office = false;
            }
            let origin = self.loaded.as_ref().and_then(|l| l.ground.as_ref()).map(|g| g.origin());
            sea.pixel = origin.map(|o| crate::junction::WorldFollow::at(self.cam.eye, self.cam.yaw, o).1);
            sea.origin = origin;
            sea.strikes = self.naval.strikes.frame(&weather, dt);
        }
        // pkg-dungeon: the save's blade in the weapon hand, for a held foe's `hit` (gsWire.js hitHand)
        let blade = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
        let blade = blade.and_then(|o| o.driver.entity.as_ref()).and_then(crate::hosts::gs::blade_of);
        // psea: the sea's hosts read the pixel I stand on and, online, the realm session's rows and answers
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            for a in o.sea_feed(&mut self.combat.feed.sea) {
                self.combat.sea.heard(self.clock_ms, &a.verb, &a.args, &a.reply);
            }
        }
        // pkg-worldhosts-passes: the window draws the book's source (its boards as the host held them last frame)
        if let (Some(src), Some(season)) = (&self.combat.social.book_source, self.panels.feed.season.as_mut()) {
            crate::hosts::combat::social::book_into_window(src, season);
        }
        // pkg-worldhosts-passes end
        // pkg-worldhosts-passes: the season book (seasonBookHost.js) reads while its window is up
        crate::hosts::combat::social::feed_book(
            &mut self.combat.feed.social,
            &mut self.combat.social,
            self.panels.season_book_open(),
            self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().map(|o| &o.world.season_boards),
        );
        // pkg-worldhosts-passes end
        let (view, player) = (self.source.view(), self.source.player());
        self.combat.feed.gs.mode.get_or_insert(match view.place {
            Some(Place::Dungeon { .. }) => dfo_net::gs_hosts::Mode::Dungeon,
            Some(Place::Interior { .. }) => dfo_net::gs_hosts::Mode::Interior,
            Some(Place::Exterior { .. }) => dfo_net::gs_hosts::Mode::Exterior,
            _ => dfo_net::gs_hosts::Mode::Other,
        });
        // pkg-staff feed: the page's mode and my map pixel, and the place key of the two (src/scenes/staffFollowHost.js
        // staffFollowOnPage `where`: `${mode()}|${pixel().x},${pixel().y}`)
        {
            let v = self.source.view();
            let mode = match v.place {
                Some(Place::Exterior { .. }) => "exterior",
                Some(Place::Dungeon { .. }) => "dungeon",
                Some(_) => "interior",
                None => "",
            };
            let pixel = self.loaded.as_ref().and_then(|l| l.ground.as_ref()).map(|g| g.pixel_at(v.pose.eye));
            let st = &mut self.combat.feed.staff;
            st.pixel = pixel.or(st.pixel);
            let (x, y) = st.pixel.unwrap_or((0, 0));
            st.where_key = format!("{mode}|{x},{y}");
            st.mode = mode.into();
        }
        self.combat.feed.fight.held = overlay;
        // pkg-dungeon: the silence the server's `fx` rounds left on me gates the cast (combat steps before magic)
        self.combat.feed.fight.silenced = self.magic.silenced();
        // pkg-dungeon end
        self.combat.feed.sea.flag_boats = self.world.boats.as_ref().map(|b| b.flag_boats()).unwrap_or_default();
        self.combat.feed.sea.flags_shown = outside;
        // pkg-dungeon: the press on a foe the game server holds goes up for its roll (gsLedHost.js struck)
        let pressed =
            !self.combat.fight.holds_swing() && frame_intents.iter().any(|i| matches!(i, dfo_intent::Intent::Attack));
        // the swing's pace, read while the player row is borrowed
        let speed = player.map_or(50.0, |p| f64::from(p.stats[6].0));
        let ctx = player.map(crate::hosts::gs::wielder_ctx);
        let in_dungeon = matches!(view.place, Some(Place::Dungeon { .. }));
        let combat = self.combat.step(self.clock_ms, dt, view, player, self.loaded.as_ref(), &self.cam, &frame_intents);
        if let Some(h) = &mut self.hud {
            combat.mid.iter().for_each(|l| h.text.say(l));
        }
        combat.intents.iter().cloned().for_each(|i| self.input.push(i));
        self.audio.bus.post_all(combat.cues.iter().cloned());
        // pkg-dungeon: own foes roll their loot as they stand, and a body falls with it (enemyLoot.js spawnEnemyLoot)
        self.combat.gs.game.own.roller = Some(crate::hosts::gs::own_loot::Roller {
            level: player.map_or(1.0, |p| f64::from(p.level)),
            female: player.is_some_and(|p| p.female),
            luck: player.map_or(50.0, |p| f64::from(p.stats[7].0)),
        });
        // gsMaulHost.js ask: my held foe's blow at another held foe goes up as a `swing` for the server to roll
        for (gs, at) in std::mem::take(&mut self.combat.gs.own_mauls) {
            let f = self.gs.mauls.ask(gs, crate::hosts::gs::maul::Struck::Held(at), false, self.clock_ms);
            if let Some(s) = self.combat.gs.session.as_mut() {
                s.send_frame(&f);
            }
        }
        for (n, at, items) in self.combat.gs.own_fell.drain(..) {
            self.dungeon.own_bodies.mint(n as i64, at, &crate::hosts::gs::own_loot::pieces(&items));
        }
        // pkg-dungeon end
        // naval: the naval host's sea on open ground: the fleet fed by the ventures, the ships sailed and drawn
        if let Some(g) = self.loaded.as_ref().and_then(|l| l.ground.as_ref()) {
            let sea_y = self.sea.map_or(0.0, f64::from);
            // shortcut: a hull floats where the ground lies under the sea's level (or past the streamed ground); her
            // draught and the shallows' grid (navalHost.js isWater) are not read.
            let water = |x: f64, z: f64, _hull: i64| g.height_at(x, z).is_none_or(|h| h < sea_y);
            let e = self.cam.eye.map(f64::from);
            let at = crate::hosts::naval::sea::SeaAt {
                feet: [e[0], e[1] - dfo_scene::build::EYE_HEIGHT, e[2]],
                sea_y,
                water: &water,
                launches: true,
            };
            let out = self.naval.step(dt, self.combat.sea.fleet.as_ref(), &at);
            let mut said = crate::hosts::combat::Out::default();
            for (n, act) in &out.ended {
                self.combat.sea.fleet_ended(*n, act, &mut said);
            }
            said.intents.into_iter().for_each(|i| self.input.push(i));
            if let Some(h) = &mut self.hud {
                said.mid.iter().chain(&out.said).for_each(|l| h.text.say(l));
            }
        } else {
            self.naval.stand_down();
        }
        if let Some(boats) = self.naval.boats() {
            self.world.scene.boats = boats;
        }
        // naval: a sailing's flagship down by my hand told to the hub until it says so
        if let Some(n) = self.combat.sea.tell {
            let o = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
            if o.is_some_and(|o| o.tell_fleet_down(n)) {
                self.combat.sea.told(self.combat.feed.sea.clock.unwrap_or(self.clock_ms));
            }
        }
        // pkg-worldhosts: the season's tremor kicks the camera (seasonHost.js shake(tr.kick))
        if let Some(k) = self.combat.social.kick {
            self.view_shake.kick(k);
        }
        self.view_shake.step(dt, overlay);
        self.gs.bodies.self_id.clone_from(&self.combat.feed.gs.self_id);
        // the Fleet page's Deck opens the plan of her deck (deckPlanDoor.js openDeck)
        for i in &frame_intents {
            let dfo_intent::Intent::Ui(a) = i else { continue };
            let [uid, verb] = a.args.as_slice() else { continue };
            if a.screen != crate::panels::PanelId::Fleet.name() || a.verb != "Act" || verb != "deckPlan" {
                continue;
            }
            let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
            let rec = online.and_then(|o| crate::online::sea::fleet_ship_deck(o.driver.entity.as_ref()?, uid));
            let plan = rec.and_then(|(hull, name, fittings)| {
                let a2 = self.arena2.clone()?;
                let boats = self.world.boats.get_or_insert_with(|| crate::world::boats::Boats::new(a2));
                let (deck, foot) = boats.deck_plan(hull).map_err(|e| eprintln!("deck plan: {e}")).ok()?;
                let uid = uid.clone();
                (deck.count > 0).then_some(crate::panels::deckplan::DeckPlanFeed { uid, name, deck, fittings, foot })
            });
            self.panels.feed.deck_plan = plan;
            let player = self.source.player().cloned().unwrap_or_default();
            let skin = self.skin();
            let opened = self.panels.feed.deck_plan.is_some()
                && self.panels.open(crate::panels::PanelId::DeckPlan, skin, &player);
            if let Some(h) = self.hud.as_mut().filter(|_| !opened) {
                h.text.say("The deck isn't loaded yet. Place the ship in the world first.");
            }
        }
        // hosts3-sends: the corpse window's presses over a dungeon layout body (`corpse:N`) go to the room's claims
        let free = self.windows.corpse.window.open.is_none();
        let mut claims = Vec::new();
        for i in &frame_intents {
            if let dfo_intent::Intent::Ui(a) = i {
                if a.screen == crate::hosts::windows::corpse::SCREEN {
                    // hosts3-gaps6: on the wall clock the room's claims run on, named by my relay id
                    self.dungeon.room.self_id.clone_from(&self.combat.feed.gs.self_id);
                    let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
                    let wall = wall.map_or(0.0, |d| d.as_millis() as f64);
                    self.dungeon.room.door(a, free, wall, &mut claims);
                }
            }
        }
        claims.into_iter().for_each(|i| self.input.push(i));
        // pkg-dungeon: the corpse window's Activate and presses, as intents for the held bodies' claims and peeks
        {
            let e = self.source.view().pose.eye.map(f64::from);
            let feet = [e[0], e[1] - dfo_scene::build::EYE_HEIGHT, e[2]];
            let bodies = &self.gs.bodies;
            let shut = |k: u64| bodies.of(k).is_some_and(|b| b.shut);
            // a peer's foe's body is read through its owner (bodyLootHost.js); a held foe's is the server's
            let pool = &self.combat.gs.game.pool;
            let targets: Vec<String> = pool
                .loot_targets(feet, &shut)
                .into_iter()
                .map(|t| {
                    let k = t.strip_prefix("foeCorpse:").and_then(|k| k.parse().ok());
                    match k.and_then(|k| pool.get(k)) {
                        Some(f) if f.owner != dfo_wire::gs::GS_FOE_OWNER => format!("peerCorpse:{}:{}", f.owner, f.id),
                        _ => t,
                    }
                })
                .collect();
            let pool = &self.combat.gs.game.pool;
            let fates: Vec<(u64, bool, u16, u8, [f64; 3])> = pool
                .keys()
                .into_iter()
                .filter_map(|k| pool.get(k).map(|f| (k, f.dead, f.mobile, f.bg, f.feet)))
                .collect();
            // dexInstall.js installEnemyExpansion: the troll's prefab only while the mod is on, read as the JS reads it
            // (modSetting(DEX_VENDOR, 'Enabled') === true: the room's value online, else the stored, else the default)
            if !self.windows.corpse.installed {
                self.windows.corpse.installed = true;
                let raw = self.screens.store.get(dfo_realm::settings::mods::STORE_KEY, "").to_string();
                let (store, _) = dfo_realm::settings::mods::ModStore::load(Some(&raw));
                let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().is_some();
                let page = dfo_realm::settings::mods::Page { online, room_roll: 0 };
                let on = store.get("daggerfall-enemy-expansion", "Enabled", page) == Ok(serde_json::Value::Bool(true));
                if on {
                    self.windows.corpse.install_dex_troll();
                }
            }
            self.windows.corpse.pool_frame(&fates, dt);
            // a spell's missile meets a body's prefab trigger (corpseMarker.js corpsePrefabStruck) and is spent on it
            let flying: Vec<([f64; 3], u8)> = self.magic.flights.missiles.iter().map(|m| (m.pos, m.element)).collect();
            let reach = crate::hosts::magic::flight::MISSILE_COLLIDER_RADIUS;
            let hits = self.windows.corpse.missiles(&flying, reach);
            let spells: Vec<(Option<&serde_json::Value>, f64)> =
                self.magic.flights.missiles.iter().map(|m| (m.spell.as_ref(), m.level)).collect();
            // a body the server holds is its copy here: the bundle goes up as the held foe's hit (corpsePrefabHost.js
            // send, `{ i, xs: 1, ... }` for a shared encounter's foe)
            let sends = crate::hosts::windows::corpse::CorpsePrefabs::sends(&hits, &spells);
            for (k, mut hit) in sends {
                if let Some(f) = self.combat.gs.game.pool.get(k) {
                    hit["i"] = serde_json::json!(f.id);
                    hit["xs"] = serde_json::json!(1);
                    if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
                        o.driver.body_peeks.push(hit);
                    }
                }
            }
            let spent: Vec<usize> = hits.into_iter().map(|h| h.0).collect();
            let mut i = 0;
            self.magic.flights.missiles.retain(|_| {
                i += 1;
                !spent.contains(&(i - 1))
            });
            self.windows.corpse.window.hear(&frame_intents, &targets);
            self.gs.asks.extend(self.windows.corpse.window.drain());
            if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
                for (from, d) in o.driver.body_answers.drain(..) {
                    if d.get("br").is_some() {
                        self.dungeon.bodies.answer_frame(&from, &d);
                        continue;
                    }
                    let asker = o.world.near.iter().find(|(id, _)| *id == from).map(|p| p.1);
                    let back = self.dungeon.own_bodies.heard(&from, &d, asker, None, self.clock_ms);
                    // a verdict frame is handed to the hit lane now: its flight is settled as sent
                    if back.as_ref().is_some_and(|f| f.get("bv").is_some()) {
                        self.dungeon.own_bodies.frame_settled();
                    }
                    o.driver.body_peeks.extend(back);
                }
                o.driver.body_peeks.append(&mut self.dungeon.last.peeks);
                // pkg-dungeon: an equip pressed online lays the piece on the save and the pack; a refused wear lays
                // the server's set back
                let laid = self.combat.gs.game.laid.take();
                if let (Some(save), Some(p)) = (o.driver.entity.as_mut(), o.world.player_mut()) {
                    for i in &frame_intents {
                        match i {
                            dfo_intent::Intent::Equip { item } => crate::hosts::gs::wear::equip(save, p, *item, true),
                            dfo_intent::Intent::Unequip { item } => {
                                crate::hosts::gs::wear::equip(save, p, *item, false)
                            }
                            _ => {}
                        }
                    }
                    if let Some(w) = laid {
                        crate::hosts::gs::wear::lay_back(save, p, &w);
                    }
                }
                // pkg-dungeon: the worn set live off the pack; a change tells the wear host (equip listener)
                if let (Some(save), Some(p)) = (o.driver.entity.as_ref(), dfo_intent::WorldSource::player(&o.world)) {
                    let pack: Vec<(u64, Option<u8>)> = p.items.iter().map(|i| (i.id, i.worn)).collect();
                    let now = crate::hosts::gs::pump::worn_of_save(&crate::hosts::gs::wear::worn_now(save, &pack));
                    if o.driver.worn.as_ref() != Some(&now) {
                        o.driver.worn = Some(now);
                        self.combat.gs.hosts.wear.equip_changed();
                    }
                }
                // pkg-dungeon: the peers' looks, dressed with the server's kits (gsWearHost.js dressedLook)
                if let Some(r) = o.driver.relay.as_ref() {
                    let peers = r.peers.values().map(|p| (p.id.as_str(), &p.look));
                    self.gs.dress(peers, self.combat.gs.hosts.wear.kits());
                }
            }
        }
        // hosts3-peers: the room's other players where the relay's play-out shows them, dressed by the server's kits
        {
            let rows = match self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
                Some(o) => o.driver.relay.as_ref().map_or_else(Vec::new, |r| {
                    crate::hosts::peers::peer_rows(r.peers.values(), &self.gs.dressed, o.peer_origin())
                }),
                None => Vec::new(),
            };
            self.peers.set_rows(rows);
            // hosts3-peers2: the concealed peers' look (combatVisualsOn) and their shimmer's clock
            let store = &self.screens.store;
            let on = self.skin().is_enhanced() && store.get("pref:enhancedCombatVisuals", "true") == "true";
            self.peers.step_veils(dt, on);
            // hosts3-peers2: their steps and swings heard at them, and a dragon's riders on their dragons
            let eye = self.cam.eye.map(f64::from);
            let (steps, swings) = (store.get("pref:peerFootsteps", "true"), store.get("pref:peerAttackSounds", "true"));
            let cues = self.peers.sounds(eye, steps != "false", swings != "false");
            self.audio.bus.post_all(cues);
            self.world.scene.sections.riders = self.peers.riders();
        }
        // pkg-dungeon
        let bow = crate::hosts::gs::is_bow(blade.as_ref());
        // the shot door is the game server's while it runs this dungeon's foes (gsFoesHost.js setShotDoor)
        let shoots = self.combat.gs.hosts.foes.live() && in_dungeon;
        if let Some(dr) = bow.then(|| self.gs.bow_step(dt, pressed, speed, self.clock_ms)).flatten() {
            if shoots {
                let f = |v: [f32; 3]| v.map(f64::from);
                self.gs.loose(f(self.cam.eye), f(self.cam.forward()), dr, blade.as_ref());
            }
        }
        if let Some(way) = (!bow).then(|| self.gs.swing_step(dt, pressed, speed, ctx.as_ref())).flatten() {
            let (eye, fwd) = (self.cam.eye, self.cam.forward());
            let f = |v: [f32; 3]| v.map(f64::from);
            self.gs.press(self.clock_ms, &self.combat.gs.game.pool, f(eye), f(fwd), Some(way), blade.as_ref());
        }
        let gs_hosts = &mut self.combat.gs;
        let lane = gs_hosts.hosts.loot.lane_mut();
        let gs = self.gs.step(self.clock_ms, &gs_hosts.told.events, lane, &mut self.dungeon, &mut gs_hosts.game.pool);
        if let Some(session) = gs_hosts.session.as_mut() {
            gs.up.iter().for_each(|f| _ = session.send_frame(f));
        }
        if let Some(h) = &mut self.hud {
            gs.lines.iter().for_each(|l| h.text.say(l));
        }
        // gsout: the verdicts played (the hits' sounds; the harm as the pain cry's hurt, read next frame), the pieces
        // handed to the pack as the pickup band's cards, and the server's call of this player's death as health at none
        let (died, given) = (gs.died, gs.given.clone());
        let own = &self.combat.gs.game.own;
        let (cues, harm) = self.gs.played(&self.combat.gs.game.pool, &|i| own.scale_of_held(i)); // pkg-dungeon
        self.audio.bus.post_all(cues);
        self.combat.feed.fight.hurt = harm;
        // pkg-dungeon-arena: the bout the book joined, fed its floor room's words; the relay's blow is the pain cry's
        {
            let hud = self.source.view().hud.health;
            let me = Some((f64::from(hud.0), f64::from(hud.1)));
            let o = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
            let (joined, words) = o.map_or((None, Vec::new()), |o| {
                let j = o.world.arena.bout.as_ref().map(|b| (b.o.clone(), b.casual));
                self.arena.floor = o
                    .world
                    .arena
                    .bout
                    .as_ref()
                    .map(|b| crate::hosts::arena::floor_name(b.kind, b.side, &b.banners, b.mine.as_deref()));
                (j, o.world.take_arena_words())
            });
            let a = self.arena.step(self.clock_ms, joined.as_ref().map(|(o, f)| (o.as_str(), *f)), &words, me);
            self.combat.feed.fight.hurt += a.struck;
            let heard = self.arena.heard(&a.cues, &self.audio.engine);
            self.audio.bus.post_all(heard);
            if let Some(h) = &mut self.hud {
                a.lines.iter().for_each(|l| h.text.say(l));
            }
            // arenaBouts.js relayWord `hp` -> myHealth: my shown health is the relay's share of my whole
            if let Some((h, _)) = a.my_health {
                if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
                    let shown = dfo_intent::WorldSource::view(&o.world).hud;
                    let p = |x: (f32, f32)| (f64::from(x.0), f64::from(x.1));
                    let ((_, hm), (f, fm), (m, mm)) = (p(shown.health), p(shown.fatigue), p(shown.magicka));
                    let v = dfo_net::gs_hosts::vitals::Vitals {
                        health: h,
                        max_health: hm,
                        fatigue: f,
                        max_fatigue: fm,
                        magicka: m,
                        max_magicka: mm,
                    };
                    o.world.heard_vitals(&v);
                }
            }
        }
        // pkg-dungeon-arena end
        self.combat.feed.fight.max_health = self.source.view().hud.health.1.into();
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            let moved: Vec<_> = given
                .into_iter()
                .filter_map(|(v, n)| match v {
                    serde_json::Value::Object(m) => Some((dfo_items::Item(m), n)),
                    _ => None,
                })
                .collect();
            if !moved.is_empty() {
                o.world.heard_take(&dfo_loot::rarity::Ladder::new(crate::itemart::rules()), &moved);
            }
            // pkg-dungeon: a foe's blow the server rolled lands on this player's health (gsFoesHost.js servedRoll:
            // foeDamageScaled, then the dungeon's servedFoeBlow), so the reported count falls with the server's
            if harm > 0.0 && !died {
                let v = crate::hosts::gs::harmed(self.combat.gs.vitals(), harm);
                self.combat.gs.set_vitals(v);
                o.world.heard_vitals(&v);
            }
            if died {
                let v = dfo_net::gs_hosts::vitals::Vitals { health: 0.0, ..self.combat.gs.vitals() };
                self.combat.gs.set_vitals(v);
                o.world.heard_vitals(&v);
            }
        }
        self.combat.staff.keep_dismissed(&mut self.screens.store);
        // pkg-screens: classicLootPanel's pile under the crosshair, and the quick door's take of its lit row
        self.mounted.pile =
            crate::screens::mounted::loot_pick::pile_frame(&self.gs.bodies, &self.combat.gs.game.pool, &self.cam); // pkg-screens
        if let Some((key, row)) = self.mounted.pile_take.take() {
            let mut out = crate::hosts::gs::GsOut::default(); // pkg-screens
            let lane = self.combat.gs.hosts.loot.lane(); // pkg-screens
            self.gs.bodies.take(key, row, 1.0, self.clock_ms, lane, &mut out); // pkg-screens
            if let Some(session) = self.combat.gs.session.as_mut() {
                out.up.iter().for_each(|f| _ = session.send_frame(f)); // pkg-screens
            } // pkg-screens
        }
        // hosts3-dungeon2: the vitals pump and its held report (gsShadowHost.js pump), and a cut's pools shown
        let gs_mode = self.combat.feed.gs.mode.unwrap_or(dfo_net::gs_hosts::Mode::Other);
        // gsout: the whole pump (vitals, led, wear), in the room's frame the cast door tells in, with the save's set
        {
            let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
            // pkg-dungeon: the frame's item uses the game server hears of (gsItemUses.js itemUsed)
            let used = online.as_ref().and_then(|o| o.driver.entity.as_ref());
            let drunk = used.map(|e| crate::hosts::gs::vitals::potions_drunk(e, &frame_intents)).unwrap_or_default();
            let used = used.map(|e| crate::hosts::gs::vitals::items_used(e, &frame_intents)).unwrap_or_default();
            let (cast, worn) = online.map_or((None, None), |o| (o.cast_frame(), o.driver.worn.clone()));
            let to = |p: [f64; 3]| cast.as_ref().map_or(p, |c| c.tell(p, [0.0; 3]).0);
            let room = dfo_net::gs_hosts::RoomAt::To(&to);
            let e = self.source.view().pose.eye.map(f64::from);
            let at = crate::hosts::gs::pump::PumpAt {
                now: self.clock_ms,
                mode: gs_mode,
                frame: cast.is_some().then_some(&room),
                body: Some([e[0], e[1] - dfo_scene::build::EYE_HEIGHT, e[2]]),
                worn: worn.as_ref(),
            };
            // pkg-dungeon
            let gs = &mut self.combat.gs;
            let ctx = dfo_net::gs_hosts::vitals::VitalsCtx {
                live: gs.hosts.foes.live(),
                mode: gs_mode,
                cast_seen: gs.hosts.magic.seen(),
            };
            used.into_iter().for_each(|t| gs.hosts.vitals.item_used(t, &ctx));
            drunk.into_iter().for_each(|(kinds, key)| gs.hosts.vitals.potion(&kinds, key, &ctx));
            // pkg-dungeon: a building's service used (guildServiceFlow.js onPushEffects, tavernMenu.js tavernRefresh)
            let placed =
                self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().map(|o| o.take_places_used());
            let gs = &mut self.combat.gs;
            placed.into_iter().flatten().for_each(|c| gs.hosts.vitals.place_used(c, &ctx));
            // pkg-dungeon: a drain to nothing is the hour out cold (needs.js markOutCold's listener)
            let hud = self.source.view().hud;
            let (fatigue, health) = (f64::from(hud.fatigue.0), f64::from(hud.health.0));
            crate::hosts::gs::pump::out_cold(&mut self.combat.gs, self.clock_ms, gs_mode, fatigue, health);
            crate::hosts::gs::pump::pump(&mut self.combat.gs, &at);
        }
        if crate::hosts::gs::vitals::cut(&self.combat.gs.told.events) {
            if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
                o.world.heard_vitals(&self.combat.gs.vitals());
            }
        }
        // the online driver's book and room frame, for the cast door; and the pools the server's word set this frame
        // (a cast's verdict) are the shown ones, as the JS page keeps one entity
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            let (v, hud) = (self.combat.gs.vitals(), dfo_intent::WorldSource::view(&o.world).hud);
            if (v.magicka as f32, v.max_magicka as f32) != hud.magicka {
                o.world.heard_vitals(&v);
            }
            if self.magic.feed.book.as_slice() != o.book() {
                self.magic.feed.book = o.book().to_vec();
            }
            self.magic.feed.frame = o.cast_frame();
            // gsout: my own aura and kit at my feet, as the service last stated them
            let (own_aura, own_kit) = o.own_aura();
            // pkg-dungeon: each minted token's aura and kit (world.js adoptIssued), and my own fold on a mount
            for who in std::mem::take(&mut o.driver.issued) {
                self.magic.aura.issued(&who);
            }
            let mounted = o.motor_state().2;
            let outdoors = matches!(dfo_intent::WorldSource::view(&o.world).place, Some(Place::Exterior { .. }));
            let origin = self.loaded.as_ref().and_then(|l| l.ground.as_ref()).map(|g| g.origin()).filter(|_| outdoors);
            let peers = o.aura_peers(origin);
            // pkg-dungeon end
            let pose = dfo_intent::WorldSource::view(&o.world).pose;
            let spawned = dfo_intent::WorldSource::view(&o.world).place.is_some();
            let e = pose.eye.map(f64::from);
            self.magic.feed.aura = crate::hosts::magic::aura::AuraFeed {
                online: true,
                spawned,
                feet: [e[0], e[1] - dfo_scene::build::EYE_HEIGHT, e[2]],
                yaw: pose.yaw.into(),
                own_aura,
                own_kit,
                mounted,
                peers,
                // the travel view up draws none (auraHost.js travelActive: world.js travelView.active)
                // shortcut: the app opens no travel view mode yet, so nothing sets travel_view and this reads false; set
                // it where the view opens.
                travel: self.panels.feed.travel_view.is_some(),
                // pkg-dungeon
                own_arms: dfo_intent::WorldSource::player(&o.world)
                    .and_then(|p| p.guild.as_ref()?.arms.as_ref())
                    .and_then(|a| serde_json::to_value(a).ok()),
                ..Default::default()
            };
            // pkg-dungeon: each peer's doll as drawn, for its kit's pose (auraHost.js peerPose's figureOf)
            let figs = &mut self.magic.aura.figures;
            figs.clear();
            for p in &self.magic.feed.aura.peers {
                if let Some(f) = self.sprites.figure_of(&p.id) {
                    figs.insert(p.id.clone(), f.clone());
                }
            }
        }
        let (view, player) = (self.source.view(), self.source.player());
        let land = self.loaded.as_ref().and_then(|l| l.ground.as_ref());
        let ground = |x: f64, z: f64| land.and_then(|g| g.height_at(x, z));
        let (asked, gs_hosts) = (&self.combat.out.intents, &mut self.combat.gs);
        let magic = self.magic.step(self.clock_ms, dt, asked, view, player, &self.scene, &ground, &self.cam, gs_hosts);
        if let Some(h) = &mut self.hud {
            magic.mid.iter().for_each(|l| h.text.say(l));
        }
        magic.intents.iter().cloned().for_each(|i| self.input.push(i));
        self.audio.bus.post_all(magic.cues.iter().cloned());
        // combatFeelHost.js: the feel's readout, while it measures
        self.panels.feed.combat_feel = self.combat.gs.readout_text.clone();
        // hosts3-scenes: the aura ring's wearers and the armory's kits
        self.scenes3.passes.auras = self.magic.aura.drawn.iter().map(crate::hosts::scenes3::draw::aura_draw).collect();
        self.scenes3.passes.armory = self.magic.aura.armory.clone();
        let minute = view.minute;
        if self.quest.step(dt, minute, view.place.as_ref(), player) && !self.quest.looked.is_empty() {
            let f = &mut self.panels.feed;
            (f.quests, f.tracked_quest, f.find_pixels) = self.quest.feed_rows();
        }
        self.quest.acts.intents.drain(..).for_each(|i| self.input.push(i));
        self.screens.sounds.extend(self.quest.acts.sounds.drain(..).map(|id| id as u32));
        if let Some(h) = &mut self.hud {
            self.quest.acts.says.drain(..).for_each(|t| h.text.say(&t));
        }
        let name = player.map(|p| p.name.as_str());
        for t in self.stream.towns() {
            use crate::hosts::living::PixelBuilds;
            // hosts3-gaps1: the stood towns' map ids and Gothway Garden's monument
            match &t {
                world::stream::living::TownEvent::Built(b) => self.scenes3.town_built(b),
                world::stream::living::TownEvent::Dropped(k) => self.scenes3.town_dropped(*k),
            }
            match t {
                world::stream::living::TownEvent::Built(b) => {
                    // outhosts: the town's map id kept by its pixel (pixelBuild.js homeTown)
                    self.scenes3.towns.insert(b.key, b.town.map_id as i64);
                    // outhosts: Gothway Garden's monument stood on the town's walk grid (pixelBuild.js)
                    let name = b.town_name.as_deref();
                    self.scenes3.monuments.town_built(b.key, b.town.region, name, &*b.grid, b.origin);
                    self.living.town_built(*b)
                }
                world::stream::living::TownEvent::Dropped(k) => {
                    self.scenes3.towns.remove(&k);
                    self.scenes3.monuments.town_dropped(k);
                    self.living.pixel_dropped(k)
                }
            }
        }
        // outhosts: the town under the player, for the witches' offerings
        let ground = self.loaded.as_ref().and_then(|l| l.ground.as_ref());
        let here = ground.map(|g| g.pixel_at(self.cam.eye)).map(|(x, y)| i64::from(dfo_intent::world_pixel_key(x, y)));
        self.scenes3.town_map_id = here.and_then(|k| self.scenes3.towns.get(&k).copied());
        // hosts3-gaps3: blockAhead's worker reads the neighbour towns' outlines about the player's pixel; the roads'
        // worker is pumped, and the pixels a landing sweeps go through the ground's rebuild door
        let at3 = ground.map(|g| g.pixel_at(self.cam.eye));
        self.scenes3.town_meets.step(at3);
        let rebuild3 = self.scenes3.land_step(at3, ground.into_iter().flat_map(|g| g.held_pixels().map(|(p, _)| p)));
        // hosts3-roads2: the ground's pixels paint the roads laid past the Bay so far (the sweep rebuilds those reached)
        crate::exterior::set_past_roads(self.scenes3.roads.past());
        if let Some(g) = self.loaded.as_mut().and_then(|l| l.ground.as_mut()) {
            g.rebuild_pixels(&rebuild3.near.iter().chain(&rebuild3.far).map(|&[x, y]| (x, y)).collect::<Vec<_>>());
        }
        let ground = self.loaded.as_ref().and_then(|l| l.ground.as_ref());
        let trees3 = ground
            .zip(at3)
            .filter(|_| self.scenes3.trees.door)
            .map(|(g, at)| crate::hosts::scenes3::trees::tree_pixels(g, at))
            .unwrap_or_default();
        let _sets3 = self.scenes3.trees.step(&trees3);
        self.living_people = self.living.frame(dt, minute, eye, self.cam.yaw as f64, name);
        self.windows_step(wall_ms, overlay, &frame_intents);
        // pkg-panels-open
        self.open_doors_step(&frame_intents);
        // pkg-worldhosts: the interaction mode taken is said (ChangeInteractionMode's line)
        if std::mem::take(&mut self.input.mode_changed) {
            if let Some(h) = &mut self.hud {
                h.text.say(&self.input.mode.line());
            }
        }
        // pkg-worldhosts end
        // pkg-worldhosts: a building's greeting in its box, and the step on once the box shuts
        if let Some(b) = self.interior.home_box.take() {
            self.screens.stand_box(&b);
        }
        if let Some(lines) = self.interior.popup.take() {
            let b = crate::hosts::windows::HostBox { screen: "greeting", lines, options: Vec::new() };
            if !self.screens.stand_box(&b) {
                self.interior.release();
            }
        } else if self.interior.held() && !self.screens.is_open() {
            self.interior.release();
        }
        // pkg-worldhosts end
        // pkg-worldhosts: a locked street door met in Steal mode opens lockpickHost's front door
        if let Some((lock, key)) = self.interior.pick.take() {
            self.lockpick_front_door(lock, &key);
        }
        // pkg-worldhosts end
        self.gather_step(dt, wall_ms, overlay, &frame_intents);
        self.screens.watch(&Ctx::of(&*self.source));
        self.screens.frame(dt, &Ctx::of(&*self.source));
        self.panels_frame(dt);
        if let Some(h) = &mut self.hud {
            let own = self.quest.tracker();
            h.tracker =
                self.source.player().and_then(|p| p.tracker.as_ref()).or(own.as_ref()).map(crate::hud::tracker_frame);
            if !self.screens.is_open() {
                h.tick(dt);
            }
        }

        let mut sounds: Vec<(u32, Option<[f32; 3]>)> = self.screens.sounds.drain(..).map(|id| (id, None)).collect();
        // pkg-screens: the mounted widgets watch the vitals and doors; a place still loading holds the loading screen.
        {
            let busy = self.source.view().place.is_some() && self.loaded.is_none();
            // verbs: the death screen rises online and falls back under the Enhanced skins
            self.mounted.online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().is_some();
            self.mounted.fall = self.skin().is_enhanced();
            self.mounted.enhanced = self.skin().is_enhanced(); // pkg-screens
            self.mounted.place = self.place_name(); // pkg-screens: the loading screen's place line
            self.mounted.interior_door = matches!(self.source.view().place, Some(Place::Interior { .. })); // pkg-screens
            self.mounted.watch(&self.source.view().hud, self.source.player(), busy);
            sounds.extend(self.mounted.sounds.drain(..).map(|id| (id, None)));
            self.mounted.intents.drain(..).for_each(|i| self.input.push(i));
            // pkg-screens
            self.panels.death = self.mounted.death_data();
            // pkg-screens: the armed travel map's pick opens the teleport popup on TELE00I0 (teleportPopUp.js)
            if let Some(name) = self.screens.teleport_open.take() {
                self.panels.feed.teleport = Some(name); // pkg-screens
                let (skin, player) = (self.skin(), Ctx::of(&*self.source).player); // pkg-screens
                self.panels.open(crate::panels::PanelId::Teleport, skin, player);
                // pkg-screens
            }
            // pkg-screens: the loading screen's picture, once a screen, on the row's Your screenshots (loadingShot)
            if self.mounted.wants_shot() {
                let shots = self.screens.store.get("pref:loadingScreen", "shots") == "shots";
                let roll = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0.0, |d| d.subsec_nanos() as f64 / 1e9);
                self.mounted.offer_shot(shots.then(|| self.shots.gallery.loading_shot(roll)).flatten());
            }
            if let Some(crate::screens::mounted::MountOut::Served(d)) = self.mounted.frame(dt) {
                self.input.push(crate::panels::ask_named("prison", "Served", vec![d.to_string()]));
            }
        }
        for e in self.source.drain_events() {
            self.mounted.event(&e); // pkg-screens
            match e {
                Event::Notice(text) => {
                    if let Some(h) = &mut self.hud {
                        h.text.say(&text);
                    }
                }
                Event::Sound { id, at } => sounds.push((id, at)),
                Event::Herald(lines) => {
                    if let Some(h) = &mut self.hud {
                        h.notice(false, lines);
                    }
                }
                Event::LevelNotice(lines) => {
                    if let Some(h) = &mut self.hud {
                        h.notice(true, lines);
                    }
                }
                Event::Book(name) => {
                    if let Err(e) = self.screens.open_book(&name) {
                        eprintln!("dfo-app: the book {name} did not open ({e})");
                    }
                }
                Event::Pickup(list) => self.panels.layers.pickup(&list, self.clock_ms),
                Event::Loot(list) => self.panels.layers.loot(&list),
                Event::Honour { aura, key } => self.panels.layers.honour(aura, &key),
                Event::Said { id, text } => self.panels.layers.said(&id, &text, self.clock_ms),
            }
        }

        self.sprite_dt += dt;
        let now = self.clock_ms;
        // pkg-worldhosts: a room's people and piles are drawn with the mobiles
        let still = self.interior.still_flats();
        self.mobiles_drawn |= !still.is_empty();
        // pkg-dungeon: each seen peer's dressed look at its feet; a concealed one stands nowhere
        // hosts3-peers: the peers host's rows (the relay's play-out), less those it stands as class sprites
        let peers = self.peers.doll_peers();
        // pkg-worldhosts: the room's people who stand in a body, drawn as the peers' dolls
        let mut peers = peers;
        peers.extend(self.interior.body_dolls());
        // pkg-worldhosts end
        self.mobiles_drawn |= !peers.is_empty();
        // pkg-dungeon end
        let mobiles = &self.source.view().mobiles;
        // pkg-worldhosts: the yards' keepers stand among the mobiles
        let keepers = self.yards.keeper_mobiles();
        let joined: Vec<_>;
        let mobiles = if keepers.is_empty() {
            mobiles
        } else {
            joined = mobiles.iter().cloned().chain(keepers).collect();
            &joined
        };
        // pkg-worldhosts end
        // hosts3-gaps6: the Burning Court's host bodies and the server's layout foes join the mobiles' billboards
        // (gateHost.js draw, dungeonContext.js applyFoesFrame)
        let mut court_host = self.dungeon.gate.mobiles();
        court_host.extend(self.dungeon.layout.mobiles(self.clock_ms, true));
        let joined;
        let mobiles = if court_host.is_empty() {
            mobiles
        } else {
            joined = [mobiles.as_slice(), &court_host].concat();
            &joined
        };
        // hosts3-peers: the sprite peers ride the mobiles' rebuild
        let peers_here = !self.peers.rows.is_empty();
        if mobiles.is_empty() && !peers_here && !self.mobiles_drawn && !self.world.scene.sections.has_flats() {
            // Nothing to draw: the clocks owe nothing, so a mobile that comes later starts from its first frame.
            self.sprite_dt = 0.0;
        } else if self.mobiles_rate.due(now, self.mobiles_fresh) {
            let mut up = Vec::new();
            let tells = &self.world.scene.foes;
            // hosts3-peers2: each peer sprite its own batch (remotePlayers.js), so its height and veil are its own
            let shows = |id: u64| crate::hosts::peers::is_peer_mobile(id) || tells.iter().any(|f| f.id == id);
            // hosts3-peers: the sprite peers as mobiles beside the server's
            let peer_mobiles = self.peers.mobiles();
            let all;
            let mobiles = if peer_mobiles.is_empty() {
                mobiles.as_slice()
            } else {
                all = [mobiles.as_slice(), &peer_mobiles].concat();
                all.as_slice()
            };
            let mut drawn = self.sprites.update(mobiles, self.sprite_dt, self.cam.eye, &mut up, &shows);
            // hosts3-peers2: the peer sprites' drawn heights, for their names
            let owned = drawn.owners.iter().zip(&drawn.opaque).filter_map(|(o, b)| o.map(|id| (id, b.size[1].abs())));
            self.peers.note_heights(owned.map(|(id, h)| (id, f64::from(h))));
            // hosts3-peers2: a concealed peer's picture goes to the blended phase, veiled (INVIS-LOOK)
            let veils = self.peers.veils();
            let mut veiled = Vec::new();
            for i in (0..drawn.owners.len()).rev() {
                if let Some(v) = drawn.owners[i].and_then(|id| veils.iter().find(|v| v.0 == id)) {
                    drawn.owners.remove(i);
                    veiled.push(BlendedBatch { batch: drawn.opaque.remove(i), blend: v.2 });
                }
            }
            // The world's sections' pictures (the siege, the dragon, the fires) ride after the mobiles' batches.
            if let Some(a) = self.arena2.as_deref() {
                let land = self.loaded.as_ref().and_then(|l| l.ground.as_ref());
                let ground = |x: f64, z: f64| land.and_then(|g| g.height_at(x, z));
                let (w, eye) = (&mut self.world, self.cam.eye.map(|v| v as f64));
                drawn.opaque.extend(w.sections.flats(a, &w.scene.sections, eye, now, self.sprite_dt, &ground, &mut up));
            }
            // pkg-worldhosts: the room's still flats
            drawn.opaque.extend(self.sprites.still(&still, &mut up));
            // pkg-worldhosts end
            // pkg-dungeon: the peers drawn from their looks as the server dresses them (remotePlayers.js's dolls)
            // hosts3-peers2: a veiled peer's doll (its own picture, on its feet) is drawn veiled
            for batch in self.sprites.dolls(&peers, &mut up) {
                let feet = |v: &&(u64, [f64; 3], FlatBlend)| batch.bases.first() == Some(&v.1.map(|c| c as f32));
                match veils.iter().find(feet) {
                    Some(v) => veiled.push(BlendedBatch { batch, blend: v.2 }),
                    None => drawn.opaque.push(batch),
                }
            }
            // pkg-dungeon end
            upload(&mut self.renderer, gpu, up);
            // pkg-dungeon: a redrawn or departed peer's old doll let go
            self.sprites.take_dolls_gone().into_iter().for_each(|k| self.renderer.drop_texture(k));
            // pkg-dungeon end
            self.mobiles_drawn = !drawn.opaque.is_empty() || !drawn.spectral.is_empty() || !veiled.is_empty();
            if self.opaque_drawn || !drawn.opaque.is_empty() {
                // dfo-render replaces its whole scene: the static part goes up again with this turn's mobiles.
                let n = self.scene.billboards.len();
                // The renderer's batch index: the scene's non-empty ones come first.
                let first = self.scene.billboards.iter().filter(|b| !b.bases.is_empty()).count();
                self.fx_batches =
                    drawn.owners.iter().enumerate().filter_map(|(i, o)| o.map(|id| (first + i, id))).collect();
                // hosts3-peers2: a peer's own batch carries no foe's tells
                self.fx_batches.retain(|(_, id)| !crate::hosts::peers::is_peer_mobile(*id));
                self.opaque_drawn = !drawn.opaque.is_empty();
                self.scene.billboards.extend(drawn.opaque);
                let r = self.renderer.load_scene(gpu, &self.scene);
                self.scene.billboards.truncate(n);
                r?;
            }
            let blended = drawn.spectral.into_iter().map(|batch| BlendedBatch { batch, blend: FlatBlend::Spectral });
            let blended = blended.chain(veiled); // hosts3-peers2
                                                 // The water stays as it is: only the ghosts move at this rate.
            self.renderer.set_blended(gpu, &blended.collect::<Vec<_>>());
            self.sprite_dt = 0.0;
            self.mobiles_fresh = false;
        }
        if let Some(l) = self.loaded.as_ref().filter(|l| l.kind != Kind::Exterior) {
            // A lit torch moves with the player each frame, as src/scenes/dungeon.js lights it.
            if self.lights_rate.due(now, self.source.view().torch > 0.0) {
                self.lighting = l.lighting(self.cam.eye, self.cam.yaw, self.source.view().torch);
                // The hand's torch sits first when it is lit, and it is carried.
                self.renderer.set_carried((self.source.view().torch > 0.0) as u16);
            }
        }
        self.fx_frame = FxFrame::default();
        if let Some(l) = self.loaded.as_ref().filter(|l| l.kind == Kind::Exterior) {
            // A town's street: the light by the clock and the weather, what falls, the water's clock, the murk under
            // the sea. The demo and bare ground with no climate keep their own light.
            if let Some(base) = l.sky_base {
                let look =
                    self.outdoor.look(self.source.view(), base, &l.lights, now / 1000.0, self.sea, self.cam.eye[1]);
                self.lighting = look.lighting;
                self.renderer.set_window_emission(look.window_emission);
                self.renderer.set_carried(look.carried);
                self.fx_frame = look.fx;
                self.renderer.set_water_frame(gpu, &look.water);
            }
        }
        // the renderer takes the whole frame's effects at once (draw), so the flats go every frame
        let flats = self.magic.flights.draw(gpu, &mut self.renderer, self.arena2.as_deref()).unwrap_or_default();
        self.fx_frame.flats.extend(flats);
        if let Some(h) = &mut self.hud {
            if self.hud_rate.due(now, false) {
                h.values.hud = self.source.view().hud;
            }
            h.values.yaw = self.cam.yaw;
            h.text.tick(dt);
        }
        self.screens_up();
        let music = self.source.view().music.clone();
        let cues = self.panels.cues.drain().into_iter().chain(self.screens.cues.drain());
        self.audio.bus.post_all(cues.chain(self.world.take_cues()));
        self.audio.frame(self.cam.eye, self.cam.forward(), music.as_deref(), &sounds);
        self.seat_back();
        Ok(())
    }

    /// The lent seat back to the online driver, which pumps its socket.
    fn seat_back(&mut self) {
        if !std::mem::take(&mut self.seat_lent) {
            return;
        }
        let seat = self.combat.gs.session.take();
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            o.driver.gs = seat;
        }
    }

    /// Draw the frame into `target` (`width` x `height`): the world, then the HUD over it.
    pub fn draw(&mut self, gpu: &Gpu, target: &wgpu::TextureView, width: u32, height: u32) {
        self.cam.aspect = width as f32 / height.max(1) as f32;
        // pkg-staff draw: the follow's eye stands in for mine (src/scenes/staffFollowHost.js frame).
        if let Some(p) = crate::hosts::staff3::staff_draw::follow_camera(&self.combat.staff.draw) {
            (self.cam.eye, self.cam.yaw, self.cam.pitch) = (p.eye, p.yaw, p.pitch);
        }
        self.combat.screen = [f64::from(width), f64::from(height)];
        // pkg-staff input: the cursor's ray
        self.staff3.screen = (f64::from(width), f64::from(height));
        // The scene hosts step as the frame is drawn: they read the camera and the world image's size.
        let weather = self.shown_weather();
        let layout = self.renderer.frame_layout();
        let land =
            self.loaded.as_ref().and_then(|l| l.ground.as_ref()).map(|g| g as &dyn crate::world::frame::GroundQuery);
        self.world.sea = self.sea;
        let mut lighting = self.lighting.clone();
        self.dungeon.light(&mut lighting, self.source.view().torch > 0.0, self.cam.eye);
        // hosts3-sd
        self.sd.light(&mut lighting, self.source.view().torch > 0.0, self.cam.eye);
        // pkg-worldhosts: the POIs' lights among the scene's, the nearest kept (poiHost.js's light rows)
        let wall =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
        let poi_lights = self.stream.poi.lights(wall);
        if !poi_lights.is_empty() {
            let keep = usize::from(self.source.view().torch > 0.0).min(lighting.points.len());
            let mut rest = lighting.points.split_off(keep);
            rest.extend(poi_lights);
            let room = dfo_render::renderer::MAX_POINT_LIGHTS - keep;
            lighting.points.extend(dfo_render::lights::nearest_lights(&rest, self.cam.eye, room, 0.0));
        }
        // pkg-worldhosts end
        self.ketch.light(&mut lighting, self.source.view().torch > 0.0, self.cam.eye);
        // pkg-dungeon: the party ping's routes go to the floor pass (partyPingDraw.js)
        self.world.ping_ribbons = crate::hosts::combat::social::ping_ribbons(&self.combat.social.ping_draw);
        // pkg-dungeon end
        self.world.frame(gpu, layout, &lighting, &self.cam, self.clock_ms, &weather, (width, height), land);
        // pkg-worldhosts: the yards standing and the fissures built near me, drawn on the boats' view list
        let ground = self.loaded.as_ref().and_then(|l| l.ground.as_ref());
        let height_at = |x: f64, z: f64| ground.and_then(|g| g.height_at(x, z));
        let yards: Vec<_> = (self.yards.yards.iter())
            .filter_map(|y| {
                y.at.map(|at| crate::world::yard_draw::YardDraw { kind: &y.site.kind, at, yaw: y.site.yaw })
            })
            .collect();
        let built = &self.combat.social.built;
        let fissures: Vec<_> = (self.combat.feed.social.fissures.iter())
            .filter(|f| built.contains(&f.key))
            .map(|f| {
                let (x, z) = (f.spot[0], f.spot[1]);
                crate::world::yard_draw::FissureDraw {
                    key: &f.key,
                    id: dfo_scene::fissure_model::FissureId {
                        n: f.n as f64,
                        stage: f.stage as f64,
                        area: f.area as f64,
                        k: f.k as f64,
                    },
                    heart: [x, height_at(x, z).unwrap_or(0.0), z],
                    yaw: f.yaw,
                }
            })
            .collect();
        match self.world.yard_draws.views(gpu, &mut self.renderer, &yards, &fissures, &height_at) {
            Ok(v) => self.world.yard_views = v,
            Err(e) => eprintln!("yards: {e}"),
        }
        // pkg-winrows-yards2: the yards' wagons on show and horses, on the same view list
        let stock: Vec<_> = (self.yards.yards.iter())
            .filter_map(|y| {
                let at = y.at?;
                Some(crate::world::yard_draw::YardStock { kind: &y.site.kind, at, yaw: y.site.yaw, horses: &y.horses })
            })
            .collect();
        let eye = self.cam.eye.map(f64::from);
        match self.world.yard_draws.stock(gpu, &mut self.renderer, &stock, eye) {
            Ok(v) => self.world.yard_views.extend(v),
            Err(e) => eprintln!("yards: {e}"),
        }
        // pkg-winrows-yards2 end
        // hosts3-deck
        if let Some(b) = self.world.boats.as_mut() {
            let offline = !self.source.as_any_mut().is::<crate::online::OnlineWorld>();
            b.fittings = crate::hosts::exterior2::deck_fittings::fittings_of(self.world.scene.boats.len(), offline);
        }
        // pkg-worldhosts-passes: the jungle's haze in every world program's fog (hazeGlsl.js, fogFactorAt)
        self.renderer.set_haze(self.world.hosted.draws.haze_law);
        if let Err(e) =
            self.world.step_boats(gpu, &mut self.renderer, self.arena2.as_deref(), &self.cam, self.clock_ms, height)
        {
            eprintln!("boats: {e}");
        }
        // hosts3-sd
        if let Err(e) = self.sd.draw(gpu, &mut self.renderer, self.dungeon.hours.as_ref().map(|h| &h.fight)) {
            eprintln!("abyss hosts: {e}");
        }
        let (fight, eye) = (&self.combat.fight, self.cam.eye.map(f64::from));
        match self.ketch.views(gpu, &mut self.renderer, fight.deck.as_ref().map(|p| (p, fight.deck_look.as_ref())), eye)
        {
            Ok(views) => crate::hosts::sd::push_views(views),
            Err(e) => eprintln!("ketch deck: {e}"),
        }
        // pkg-worldhosts: a room's doors as they swing, among the dungeon host's views; their buckets on the collider
        crate::hosts::sd::push_views(self.interior.swings.views());
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            self.interior.swings.apply(o.collider_mut(), &self.scene.meshes);
        }
        // pkg-worldhosts end
        if let Err(e) = self.dungeon.draw(gpu, &mut self.renderer) {
            eprintln!("dungeon hosts: {e}");
        }
        for &(i, id) in &self.fx_batches {
            self.renderer.set_batch_fx(gpu, i, self.world.foe_fx.get(&id).copied().unwrap_or_default());
        }
        // hosts3-scenes
        let mut fx = self.fx_frame.clone();
        fx.kill = self.combat.fight.kill_fx.build();
        // hosts3-sd2: the Hour's blow sparks and beams join the kill pass's added layer
        fx.kill.add.extend(self.sd.sparks());
        fx.spell = self.magic.flights.fx.build();
        self.renderer.set_fx(gpu, &fx);
        self.scenes3.passes.holes = self.stream.ocean_holes.frame();
        self.scenes3.passes.set(
            gpu,
            self.renderer.frame_layout(),
            &self.combat.sea.flags,
            self.clock_ms / 1000.0,
            &self.cam,
        );
        let passes = crate::hosts::scenes3::draw::Chain(&self.world, &self.scenes3.passes);
        // pkg-worldhosts: the marks over the people's heads, after the billboards
        let (marks, fwd) = (&self.interior.marks.marks, self.cam.forward());
        self.interior.mark_pass.set(gpu, self.format, self.renderer.frame_layout(), marks, fwd);
        let passes = crate::hosts::interior::draw::Chain(&passes, &self.interior.mark_pass);
        // pkg-worldhosts end
        // The Light effect's candle comes first among the lights and is carried (magicCandle.js withPlayerLights).
        let carried = self.renderer.carried();
        let candle = self.magic.candle_light(&self.cam);
        // A landing spell's light rides with them, carried as the JS's is (spellImpactFx.js light).
        let burst = self.magic.flights.fx.light().map(|l| dfo_render::PointLight {
            pos: l.pos,
            range: l.range,
            color: l.color,
        });
        let lighting = if candle.is_some() || burst.is_some() {
            let mut lit = self.world.lighting.clone();
            let mut bits = carried;
            for l in [burst, candle].into_iter().flatten() {
                bits = bits << 1 | 1;
                lit.points.insert(0, l);
            }
            self.renderer.set_carried(bits);
            std::borrow::Cow::Owned(lit)
        } else {
            std::borrow::Cow::Borrowed(&self.world.lighting)
        };
        self.renderer.render_with(gpu, target, width, height, &self.cam, &lighting, &passes);
        self.renderer.set_carried(carried);
        // The classic windows hide the HUD while they are up; under the Enhanced skins its bars are the enhanced HUD's.
        // The sign-in and pick front hides it too: the JS shows the HUD only once the body is in the world.
        let front_up = self.front.as_ref().is_some_and(|f| f.lock().up());
        let bars = !self.skin().is_enhanced();
        match &self.hud {
            Some(h)
                if !front_up
                    && !self.screens.is_open()
                    && !self.mounted.veiled() // pkg-screens
                    && self.panels.shown().is_none_or(|p| p == PanelId::Chat) =>
            {
                h.draw(gpu, target, width, height, bars)
            }
            _ => {}
        }
        // hosts3-social: the party ping's pins, words and routes, under the windows
        let shut = front_up || self.screens.is_open();
        if let (Some(art), false) = (self.screens.art.as_mut(), shut) {
            let (w, h, cam) = (f64::from(width), f64::from(height), &self.cam);
            let project = |p: [f64; 3]| crate::hosts::combat::project(cam, p);
            let q =
                crate::hosts::combat::social::ping_quads(&self.combat.social.ping_draw, &project, w, h, &art.fonts[3]);
            if !q.is_empty() {
                art.ui.draw(gpu, target, width, height, &q, None);
            }
        }
        // pkg-screens: the mounted widgets over the world and HUD, under the windows.
        if !front_up {
            if let Some(art) = self.screens.art.as_mut() {
                self.mounted.load_art(gpu, &mut art.ui, self.arena2.as_deref());
                // verbs: the blood atlas goes up once its thread has built it
                if let (None, Some(a)) = (self.mounted.blood_tex, dfo_ui_frame::blood_art::blood_atlas_if_built()) {
                    self.mounted.blood_tex = Some(art.ui.upload(gpu, a.width as u32, a.height as u32, &a.colors));
                }
                let mut q = dfo_ui::Quads::new();
                self.mounted.draw(&mut q, &art.fonts[3], Some(&art.boxes), f64::from(width), f64::from(height));
                if !q.is_empty() {
                    art.ui.draw(gpu, target, width, height, &q, None);
                }
            }
        }
        // hosts3-peers: the names over the peers, on this frame's camera
        {
            let (w, h, cam) = (f64::from(width), f64::from(height), &self.cam);
            let project = |p: [f64; 3]| crate::hosts::combat::project(cam, p);
            let (eye, fwd) = (cam.eye.map(f64::from), cam.forward().map(f64::from));
            // hosts3-peers2: the frame's lens, and the place's walls before a head (sightBlockedBy)
            let lens = crate::hosts::peers::name_lens_scale(f64::from(cam.fov_y_rad));
            let walls = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().map(|o| o.collider());
            let ray = |o: [f64; 3], d: [f64; 3], m: f64| walls.map_or(f64::INFINITY, |c| c.raycast(o, d, m, false));
            let blocked = |head: [f64; 3]| crate::hosts::peers::sight_blocked_by(&ray, eye, head);
            self.panels.feed.names = self.peers.name_points(eye, fwd, w, h, lens, &project, &blocked);
        }
        let ctx = Ctx::of(&*self.source);
        // pkg-dungeon: the classic automap (automapDoor.js's classic arm) draws only what the reveal has seen
        self.screens.dungeon_seen = self
            .panels
            .feed
            .automap
            .as_ref()
            .filter(|_| self.screens.is_open())
            .map(|a| a.world.record.revealed.iter().filter_map(|k| k.strip_prefix('m')?.parse().ok()).collect());
        // pkg-dungeon end
        self.screens.draw(gpu, target, (width, height), &ctx, &self.scene);
        // The DFO windows and the HUD's layers stand over the world and its HUD; a classic window covers them.
        if !front_up && !self.screens.is_open() {
            let skin = self.skin();
            if let Some(art) = self.screens.art.as_mut() {
                self.panels.draw(gpu, target, (width, height), ctx.player, art, skin, true, &self.screens.store);
            }
        }
        // hosts3-scenes
        if let Some(art) = self.screens.art.as_mut() {
            self.scenes3.sheet.draw(gpu, target, (width, height), &self.combat.staff.flat, art);
        }
        // pkg-dungeon: the corpse window's plaque over the open body's composed list (classicLootPanel.js): a held
        // body's from the server's list, a peer's from the records its reader holds (bodyLootHost.js stateOf)
        if let Some(art) = self.screens.art.as_mut() {
            use crate::hosts::windows::corpse::{plaque_of, BodyRef};
            let w = &self.windows.corpse.window;
            let shown = match w.open.as_ref() {
                Some(BodyRef::Held(k)) => {
                    self.gs.bodies.of(*k).filter(|b| b.filled).map(|b| plaque_of("Corpse", &b.list, &|_| false))
                }
                Some(BodyRef::Peer { from, seq }) => self.dungeon.bodies.state(from, *seq).map(|st| {
                    let title = if st == dfo_loot::body_loot::BodyState::Born { "Corpse" } else { "Corpse (reading)" };
                    plaque_of(title, &self.dungeon.bodies.rows(from, *seq), &|_| false)
                }),
                // hosts3-gaps6: a layout body's list is the room's state (room_loot `list`)
                Some(BodyRef::Layout(k)) => self.dungeon.room.list(k).map(|(l, _)| plaque_of("Corpse", &l, &|_| false)),
                None => None,
            };
            self.windows.corpse.window.drawn = None;
            if let Some(f) = shown {
                let mut q = dfo_ui::Quads::new();
                let m = dfo_ui::native::native_metrics(f64::from(width), f64::from(height));
                let reticle = Some(dfo_ui::native::NATIVE_H / 2.0);
                let lit = Some(self.windows.corpse.window.lit);
                let n = f.rows.len();
                let l =
                    dfo_ui_cards::loot_panel::draw_loot_panel(&mut q, m, &art.fonts[3], &f, lit, None, reticle, None);
                self.windows.corpse.window.drawn = l.map(|l| (l, m, n));
                art.ui.draw(gpu, target, width, height, &q, None);
            }
        }
        // pkg-staff draw: saddle, tags, pilot bar and freeze over the view (src/scenes/staff*Host.js).
        let covered = self.screens.is_open() || self.panels.shown().is_some_and(|p| p != PanelId::Chat);
        // shortcut: the Rust HUD draws no large bar yet, so its lift is 0; pass its height once it does.
        let lift = crate::hosts::staff3::staff_draw::horse_offset_height(
            None,
            self.screens.store.get("GUI/LargeHUD", "False") == "True",
            self.screens.store.get("GUI/LargeHUDOffsetHorse", "False") == "True",
        );
        if let (false, Some(art)) = (front_up, self.screens.art.as_mut()) {
            let (cam, (w, h)) = (&self.cam, (f64::from(width), f64::from(height)));
            let project = |p: [f64; 3]| crate::hosts::combat::project(cam, p).map(|[x, y]| [x * w, y * h]);
            let scene = crate::hosts::staff3::staff_draw::StaffScene {
                draw: &self.combat.staff.draw,
                feed: &self.combat.feed.staff,
                look: self.combat.staff.dragon.look(),
                lift,
                covered,
                eye: cam.eye.map(f64::from),
                project: &project,
            };
            self.staff_paint.draw_to(gpu, target, (width, height), &mut art.ui, &art.fonts[3], &scene);
        }
        self.staff_draw_gizmo(gpu, target, width, height); // pkg-staff input
                                                           // pkg-dungeon-arena: the bout's HUD (arenaHud.js drawArenaHud), its stands' presses kept for the click
        self.arena.hit = None;
        if let (Some(m), Some(art)) = (self.arena.hud.as_ref(), self.screens.art.as_mut()) {
            let mut q = dfo_ui::Quads::new();
            let hud = dfo_ui_world::gate::Hud::new(f64::from(width), f64::from(height));
            self.arena.hit = crate::hosts::arena::draw::draw_arena_hud(&mut q, &art.fonts[3], hud, m);
            if !q.is_empty() {
                art.ui.draw(gpu, target, width, height, &q, None);
            }
        }
        // pkg-dungeon-arena end
        if let (Some(f), Some(art)) = (self.front.as_ref(), self.screens.art.as_mut()) {
            let f = f.lock();
            if f.up() {
                let mut q = dfo_ui::Quads::new();
                f.draw(&mut q, &art.fonts[3], (f64::from(width), f64::from(height)));
                art.ui.draw(gpu, target, width, height, &q, None);
            }
        }
    }

    /// Once a frame: the world's door, the window's clock, the HUD layers' feed, and a classic screen a window asked
    /// for.
    fn panels_frame(&mut self, dt: f64) {
        let skin = self.skin();
        if let Some(a) = self.panels.feed.automap.as_mut() {
            let pose = &self.source.view().pose;
            a.world.player = Some(crate::panels::automap::player_of(pose));
            let (sy, cy) = (pose.yaw as f64).sin_cos();
            let (sp, cp) = (pose.pitch as f64).sin_cos();
            // hosts3-gaps6: the reveal follows the dungeon's action graph (its moved models, its shut doors)
            if let Some(g) = &self.dungeon.acts {
                g.reveal(&mut a.reveal);
            }
            a.reveal.tick(&mut a.world, dt, pose.eye.map(f64::from), [sy * cp, sp, cy * cp]);
        }
        let player = Ctx::of(&*self.source).player;
        let free = !self.screens.is_open();
        self.panels.watch(player, skin, free);
        self.panels.frame(dt, player, self.screens.art.as_ref(), skin, &self.screens.store);
        let covered = !free || self.panels.is_open();
        // hosts3-gaps5: the forecast line to the travel view's sky slot
        self.panels.layers.forecast.clone_from(&self.scenes3.forecast_line);
        self.panels.layers.frame(dt, &mut self.panels.feed, covered);
        let store = &mut self.screens.store;
        for (key, value) in self.panels.prefs.drain(..) {
            store.set(key, value);
            store.save();
            self.screens.settings_changed = true;
        }
        self.panels.theme = store.get("UI/PlusTheme", "").to_string();
        // pkg-dungeon: the telegraph contrast, the player's own (systems/features.js telegraphContrast, off at first)
        self.world.telegraph_contrast = store.get("pref:telegraphContrast", "false").eq_ignore_ascii_case("true");
        // the solid dungeon map, on unless turned off (ui/map/mapSkin.js dungeonMap3dOn: `!== false`)
        self.panels.feed.dungeon_map_flat = store.get("pref:dungeonMap3d", "true").eq_ignore_ascii_case("false");
        // pkg-dungeon end
        self.panels.grimoire = crate::panels::grimoire::worn(skin, self.dress_override.as_deref(), store);
        self.panels.vitals = self.source.view().hud;
        // pkg-panels-open: enhancedHotbar.js secondOn = pvpSpellMenu.js inForce (my flag up, or the menu open)
        // shortcut: quickslots.js hotbarSetName is taken as 'pvp' whenever the flag is up; upgrade when sets are ported.
        let pvp_up = self.combat.pvp.flag.on() || self.panels.shown() == Some(crate::panels::PanelId::PvpMenu); // pkg-panels-open
        self.panels.hotbar_pvp = pvp_up.then(|| "PvP spells".to_string()); // pkg-panels-open
        self.panels.heading = (self.cam.yaw as f64 / std::f64::consts::TAU).rem_euclid(1.0);
        // src/ui/lootBanner.js `sound`: the top tiers' fanfare while the port's own sounds are on (enhancedSoundsOn), else
        // the codex's chime for a first find; both are DAGGER.SND clips (src/systems/soundClips.js).
        let own_sounds =
            skin.is_enhanced() && self.screens.store.get("pref:soundEnhancements", "true").eq_ignore_ascii_case("true");
        for s in self.panels.layers.sounds.drain(..) {
            match s {
                BannerSound::Fanfare if own_sounds => self.screens.sounds.push(SOUND_ARENA_FANFARE_LEVEL_UP),
                BannerSound::Fanfare => {}
                BannerSound::Chime => self.screens.sounds.push(SOUND_LEVEL_UP),
            }
        }
        if let Some(s) = self.panels.classic.take() {
            self.screens.open(s, &Ctx::of(&*self.source));
        }
    }

    /// Under the Enhanced skins a classic screen with a twin hands over to it (the JS mounts the enhanced window in its
    /// stead); a twin goes when the world ends what it stands for. The Overhauls row opens its pane.
    pub fn twins(&mut self) {
        let skin = self.skin();
        let player = Ctx::of(&*self.source).player;
        let ended = match self.panels.twin_world() {
            Some(Screen::Talk) => player.talk.is_none(),
            Some(Screen::Trade) => player.trade.is_none(),
            Some(_) => player.shop.is_none(),
            None => false,
        };
        if ended {
            self.panels.drop_quiet();
        }
        // pkg-panels-open: the pause window's Save opens the save window when a slot store fed it (offline only)
        if std::mem::take(&mut self.screens.save_row) && self.panels.feed.save.is_some() {
            self.screens.hand_over();
            self.panels.open(crate::panels::PanelId::Save, skin, player);
        }
        // startWindow.js New Game: character creation, where the world fed the chargen panel.
        if std::mem::take(&mut self.screens.chargen_row) && self.panels.feed.chargen.is_some() {
            self.screens.hand_over();
            self.panels.open(crate::panels::PanelId::Chargen, skin, player);
        }
        if std::mem::take(&mut self.screens.overhauls) {
            self.panels.open(crate::panels::PanelId::Overhauls, skin, player);
        }
        if !skin.is_enhanced() {
            return;
        }
        // A classic screen the world opened while a twin was up (a talk over a shop) replaces that twin; the twin's
        // world screen, if it still stands, comes back through `watch` when this one ends.
        let busy = self.panels.shown().is_some_and(|id| id != crate::panels::PanelId::Enhanced);
        if busy {
            return;
        }
        // pkg-screens: listPicker.js draws enhancedPicker.js's window under Enhanced Plus
        if skin == crate::panels::Skin::EnhancedPlus {
            if let Some(items) = self.screens.take_list() {
                self.panels.mount(Box::new(EnhPanel::pick(items)));
                return;
            }
        }
        // pkg-screens: a book read under the Enhanced skins is enhancedBook.js's, from the classic reader's lines
        if let Some(lines) = self.screens.book_lines() {
            self.screens.hand_over();
            self.panels.mount(Box::new(EnhPanel::read(&lines)));
            return;
        }
        // pkg-screens end
        if let Some(twin) = self.screens.shown().filter(|s| crate::panels::enh::twin_of(*s)).and_then(EnhPanel::twin) {
            self.screens.hand_over();
            self.panels.mount(Box::new(twin));
        }
    }

    /// The skin in force this frame.
    pub fn skin(&self) -> Skin {
        crate::panels::skin_of(&self.screens.store, self.skin_override.as_deref())
    }

    // pkg-panels-open: begin
    /// The open package's doors: a press that opens another window, the PvP store's answers, the online wait.
    fn open_doors_step(&mut self, intents: &[dfo_intent::Intent]) {
        // decorTool.js frame: decorHere where the room stood in is mine (worldModes.js decorRoomHere, houseOwnedAt)
        let here = self.interior.building().map(|(street, m, k)| (street.clone(), m, k));
        let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
        let entity = online.and_then(|o| o.driver.entity.clone());
        // foragingWait.js record(): the wait the entity carries // pkg-panels-open
        self.open_doors.forage =
            crate::panels::open_doors::sane_wait(entity.as_ref().and_then(|e| e.get("foragingWait"))); // pkg-panels-open
        self.open_doors.decor_here = match (here, entity) {
            (Some((Place::Exterior { region, .. }, m, k)), Some(e)) => {
                let r = dfo_assets::maps::REGION_NAMES.iter().position(|n| *n == region).map_or(-1, |r| r as i64);
                crate::panels::open_doors::house_owned_at(&e, r, m, k)
            }
            _ => false,
        };
        let room = self.interior.room().filter(|_| self.open_doors.decor_here);
        let (e, f) = (self.cam.eye, self.cam.forward()); // pkg-panels-open
        let aim = ([e[0] as f64, e[1] as f64, e[2] as f64], [f[0] as f64, f[1] as f64, f[2] as f64]); // pkg-panels-open
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            o.world.open.decor_room = room;
            o.world.open.aim = Some(aim); // socialPick.js pickPeerInFront's camPos and fwd
        }
        if self.open_doors.decor_here && self.panels.feed.decor.is_none() {
            self.panels.feed.decor = Some(Box::new(crate::panels::open_doors::NetDecor));
        }
        self.panels.decor_button = self.open_doors.decor_here;
        let player = Ctx::of(&*self.source).player;
        let (open, send) = self.open_doors.step(intents, &mut self.panels.feed, player);
        // noticeWindow.js Help wanted: the board's questline offers, and a card's Take
        let player = Ctx::of(&*self.source).player.clone();
        if let Some(id) = self.open_doors.take_line.take() {
            let said = self.quest.take_board_line(&id, Some(&player));
            if let Some(h) = self.hud.as_mut() {
                h.text.say(&said);
            }
        }
        let lines = self.quest.board_cards(Some(&player)); // pkg-panels-open
        let lines = lines.into_iter().map(|c| (c.id, c.title, c.giver, c.text)).collect(); // pkg-panels-open
        let gate_card = self.scenes3.gate_card.clone();
        let sd_card = crate::panels::open_doors::sd_card(self.sd.hub.record(0)); // pkg-panels-open
        let (arena2, sky) = (self.scenes3.arena2.clone(), self.scenes3.sky);
        let rumours = &mut self.open_doors.rumours;
        if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            o.world.open.lines = lines;
            o.world.open.gate_card = gate_card;
            o.world.open.sd_card = sd_card; // pkg-panels-open
                                            // rumorMill.js getNewsOrRumorsForBulletinBoard: the town's rumour, once a board's town is known
            let region = o.world.open.town.as_ref().and_then(|t| t.region);
            if let (Some(region), Some((now, _))) = (region, sky) {
                let mill = rumours.get_or_insert_with(|| {
                    arena2
                        .as_deref()
                        .map(crate::panels::rumour_open::TownRumours::load)
                        .and_then(|r| r.map_err(|e| eprintln!("town rumours: {e}")).ok())
                });
                if let Some(m) = mill.as_mut() {
                    m.step((now / 86_400_000.0).floor() as i64);
                    o.world.open.rumour = m.board(region);
                }
            }
        }
        send.into_iter().for_each(|i| self.input.push(i));
        let skin = self.skin();
        // a door over a window: the first of the step's that opens stands
        let mut over = false;
        for id in open {
            let may = !self.panels.is_open() || (crate::panels::open_doors::opens_over(id) && !over);
            if may && self.panels.open(id, skin, Ctx::of(&*self.source).player) {
                over |= crate::panels::open_doors::opens_over(id);
            }
        }
        // noticeWindow.js load (and the Work tab's writs), seatTab.js load: each window reads when it opens
        let shown = self.panels.shown();
        if shown != self.open_doors.shown {
            let ask = |screen: &str, verb: &str, a: &[&str]| {
                crate::panels::ask_named(screen, verb, a.iter().map(|s| s.to_string()).collect())
            };
            match shown {
                Some(crate::panels::PanelId::Notice) => {
                    self.input.push(ask("notice", "Tab", &["Notices"]));
                    self.input.push(ask("notice", "Tab", &["Work"]));
                    self.input.push(ask("notice", "Tab", &["Guilds"]));
                }
                Some(crate::panels::PanelId::Seat) => self.input.push(ask("seat", "Retry", &[])),
                _ => {}
            }
            self.open_doors.shown = shown;
        }
    }
    // pkg-panels-open: end

    // pkg-worldhosts: lockpickHost.js frontDoor over the character's pack, level, Lockpicking and Agility; the pack's
    // picks are read off the item's name (the view's items carry no template), and the server checks the pick spent.
    fn lockpick_front_door(&mut self, lock: f64, key: &str) {
        use dfo_trades::lockpick::{host, item};
        let Some(p) = self.source.player() else { return };
        let picks = p.items.iter().filter(|i| i.name == "Lockpick").map(|i| i.stack.max(1)).sum::<u32>();
        let mut items: Vec<dfo_items::Item> =
            (0..picks).map(|_| dfo_items::Item::new(item::LOCKPICK_GROUP, item::LOCKPICK_TEMPLATE)).collect();
        let skill = f64::from(p.skills.iter().find(|k| k.name == "Lockpicking").map_or(0, |k| k.value));
        let picker =
            host::Picker { items: &mut items, level: f64::from(p.level), skill, agility: f64::from(p.stats[3].0) };
        let ask = host::LockAsk {
            lock,
            chance: host::exterior_lockpicking_chance(lock, skill),
            key: key.into(),
            what: None,
            exterior: true,
            tail: host::Tail::FrontDoor,
        };
        let out = self.windows.lockpick.begin(&picker, ask, false);
        if let Some(h) = &mut self.hud {
            out.says.iter().for_each(|t| h.text.say(t));
        }
        out.intents.into_iter().for_each(|i| self.input.push(i));
        if out.lock.is_some() {
            self.panels.feed.lock = out.lock.map(|l| *l);
        }
        let skin = self.skin();
        for id in out.opens {
            if !self.panels.is_open() {
                self.panels.open(id, skin, Ctx::of(&*self.source).player);
            }
        }
    }
    // pkg-worldhosts end

    /// The window hosts' frame: their lines to the HUD, their requests to the world, their windows opened.
    fn windows_step(&mut self, wall_ms: f64, covered: bool, intents: &[dfo_intent::Intent]) {
        // pworld: online, a used item that is the save's Portal Book (world.js openPortal)
        let books: Vec<_> = match self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            Some(o) => intents
                .iter()
                .filter_map(|i| match i {
                    dfo_intent::Intent::UseItem { item } => {
                        crate::hosts::windows::portal_book::book_of(o.driver.entity.as_ref()?, *item)
                    }
                    _ => None,
                })
                .collect(),
            None => Vec::new(),
        };
        // pkg-winrows-netrows: online the sessions' rows, offline nothing heard
        // pkg-winrows-callers
        let fare_online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().is_some();
        // pkg-winrows-leftovers: the town economy's account asks (seats, the Chapters sheet), sent with the hosts'
        let mut econ_asks = Vec::new();
        let net_rows = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().map(|o| {
            use crate::hosts::windows::net_rows::{NetRows, SessionOf};
            let d = &o.driver;
            let session = d.relay.as_ref().map(|r| SessionOf {
                url: r.url(),
                room: r.room.as_deref(),
                terminal: r.terminal,
                superseded: r.superseded,
            });
            let stands = d.picked.is_some() && d.room.is_some();
            // pkg-winrows-netrows2: the player's map pixel (the view's place) and the town on it
            let place = dfo_intent::WorldSource::view(o).place.clone();
            let me = place.as_ref().and_then(|p| p.pixel()).map(|(x, y)| (f64::from(x), f64::from(y)));
            let town = crate::hosts::windows::net_rows::town_at(
                self.arena2.as_deref(),
                place.as_ref(),
                self.scenes3.ports.bake,
            ); // pkg-worldhosts-passes
               // pkg-winrows-plumb: src/scenes/world.js regionChase's clocks and `online?.id` (bandHear: performance.now(),
               // bandNowMs, raidNowMs). shortcut: the shared clock offset (_sharedOffsetMs) is not heard; add it when it is.
               // shortcut: `online.id` read as my first own peer id (else the account); use the relay's own id when it is kept.
            let sp = &o.world.social.picture;
            let me_id = sp.peers.first().or(sp.acct.as_ref()).cloned().unwrap_or_default();
            let entity = d.entity.clone();
            let rows = NetRows::of(&mut o.world, session, stands, me).with_town(town).with_entity(entity);
            // pkg-winrows-ether: etherHost.js `ledger`: the captain's ledger the doors read, from the save
            self.windows.ether.ledger = crate::hosts::windows::ether::EtherHost::ledger_of(rows.entity.as_ref());
            // pkg-winrows-wsbook: the rows the online world book keeps
            let region = o.region_index();
            let rows = rows.with_book(&mut o.book, region);
            // pkg-winrows-econroute
            let rows = rows.with_econ(&o.world);
            // pkg-winrows-wsscene: the scene stood in, fed from the online source's view
            o.scene.feed(self.arena2.as_deref(), dfo_intent::WorldSource::view(&o.world));
            let dungeon = matches!(place, Some(dfo_intent::Place::Dungeon { .. }));
            let rows = rows.with_scene(&o.scene, &mut o.world, &me_id, dungeon);
            // pkg-winrows-profwords: the professions book's rows, the maker's cauldron and the station's work
            let pl = dfo_intent::WorldSource::player(&o.world);
            let (shop, gold) = (pl.and_then(|p| p.shop.clone()), pl.map_or(0, |p| p.gold));
            let rows = rows.with_prof(&mut o.prof_rows, &o.world.prof.book, shop.as_ref(), intents, gold.max(0) as u64);
            // pkg-winrows-legrows: the legacy host's reads (the store, the save, the place, the view's minute)
            let store = &self.screens.store;
            let get = |k: &str| Some(store.get(k, "").to_string()).filter(|v| !v.is_empty());
            let minute = dfo_intent::WorldSource::view(o).minute;
            let li = crate::online::world_book::LegacyIn {
                entity: o.driver.entity.as_ref(),
                store: &get,
                town: rows.town.as_ref(),
                region,
                place: place.as_ref(),
                minute,
                arena2: self.arena2.as_deref(),
            };
            let legacy = o.book.legacy_rows(&li);
            let rows = rows.with_legacy(legacy);
            // pkg-winrows-wsbook2: the town book's rows
            let rows = rows.with_towns(&mut o.book, self.arena2.as_deref(), wall_ms);
            // pkg-winrows-spawnsrc: the open zone's drive words
            // pkg-winrows-relayfeeds: the halls' day on the hub's clock (world.js wdunDayNow, `_wdunSkew`)
            let skew = o.driver.wdun_skew;
            let rows = rows.with_wild(&mut o.book.wild, self.arena2.as_deref(), me, wall_ms + skew);
            // pkg-winrows-realmrows: the realm's boot line and holds
            let rows = rows.with_realm(&mut o.world);
            // pkg-winrows-rulesx: Arena's ports past the Bay for the port towns
            let rows = rows.with_harbour(self.scenes3.ports.bake);
            // pkg-winrows-timers: the board's source over the Bay's star nights; the board's read never asks the seats
            // shortcut: the Timers window (panels/enh.rs) reads its own source, so `ask` stays off until it reads this.
            let held = crate::hosts::windows::net_rows::TimersHeld {
                stars: Some(&mut self.scenes3.stars),
                region: Some(region as f64).filter(|r| *r >= 0.0),
                ask: false,
                seat_ask: &mut o.timers_seat_ask,
            };
            let rows = rows.with_timers(&mut o.world, wall_ms, me, held);
            // pkg-winrows-chase2: the board's doors on its source (world.js timersSource `doors`, the gate's kills by
            // day, ketchStanding.js the station stood in while the relay keeps them past the Bay)
            let mut rows = rows;
            if let Some(v) = rows.book2.event.as_mut() {
                let now = o.world.relay_now(wall_ms);
                let day = dfo_events::gate::law::gate_at(now, 0.0).day;
                let falls: Vec<(f64, f64)> = [day - 1.0, day, day + 1.0]
                    .into_iter()
                    .filter_map(|d| o.world.gate.fell_at(d).map(|at| (d, at)))
                    .collect();
                let stations = o.driver.relay.as_ref().is_some_and(|r| r.ok("ktTheatres"));
                let ketch = match (stations, me, self.arena2.as_deref()) {
                    (true, Some((x, y)), Some(a)) => crate::hosts::windows::timer_doors::ketch_here_at(a, x, y),
                    _ => None,
                };
                crate::hosts::windows::timer_doors::carry(v, o.driver.relay.is_some(), ketch, &falls);
            }
            // pkg-winrows-chase2 end
            // pkg-winrows-lastrows: where the line's fallen lie in the place shown (world.js legacyRemainsFeet), and
            // the towns standing for the census (world.js residentNow)
            let (collider, origin) = o.floor();
            let ray_down = |p: [f64; 3], d: f64| collider.raycast(p, [0.0, -1.0, 0.0], d, false);
            let ground = self.loaded.as_ref().and_then(|l| l.ground.as_ref());
            let height = |x: f64, z: f64| ground.and_then(|g| g.height_at(x, z));
            let here = crate::online::legacy_feet::Here {
                place: place.as_ref(),
                site_loc: self.dungeon.site.as_ref().map(|s| &s.loc),
                origin,
                ray_down: &ray_down,
                height: &height,
            };
            let rem = self
                .windows
                .legacy
                .family
                .as_ref()
                .and_then(|f| f.get("remains"))
                .and_then(serde_json::Value::as_array);
            let feet = rem
                .into_iter()
                .flatten()
                .filter_map(|r| r.get("place"))
                .filter_map(|p| crate::online::legacy_feet::feet_of(&here, p).map(|f| (p.clone(), f)))
                .collect();
            let rows = rows.with_remains(feet, self.living.towns_standing());
            // pkg-winrows-locksig: an Activate at a locked dungeon door makes LockMet (lockpickHost.js wire -> inside)
            let lm = &mut self.windows.lock_meet;
            // pkg-winrows-lockmode: the dungeon host's own layout, the mode keys' mode and the Gentle acts setting
            lm.arrive(place.as_ref(), self.dungeon.site.as_ref());
            if let Some(e) = o.driver.entity.as_ref().filter(|_| intents.contains(&dfo_intent::Intent::Activate)) {
                let (eye, fwd) = (self.cam.eye, self.cam.forward());
                let gentle = self.screens.store.get("pref:gentleActs", "false").eq_ignore_ascii_case("true");
                lm.activate(eye.map(f64::from), fwd.map(f64::from), e, self.input.mode, gentle);
            }
            let rows = rows.with_words(std::mem::take(&mut lm.words));
            // pkg-winrows-locksig end
            // pkg-winrows-decor: an Activate at a home's trader (worldModes.js activateDecor -> openHomeVendor)
            let hd = &mut self.windows.home_decor;
            hd.heard(&rows.answers);
            // pkg-worldhosts: the interior host's own trader press (openHomeVendor) routed through the decor host
            let routed = self.interior.vendor_words.drain(..).filter_map(|a| match a {
                crate::hosts::interior::decor::Act::Vendor { vendor, own, owner } => {
                    Some(crate::hosts::windows::feed::HostWord::VendorHome { vendor, own, owner })
                }
                _ => None,
            });
            let pressed =
                matches!(place, Some(Place::Interior { .. })) && intents.contains(&dfo_intent::Intent::Activate);
            hd.press(routed.collect(), self.cam.eye.map(f64::from), self.cam.forward().map(f64::from), pressed);
            // pkg-worldhosts end
            let rows = rows.with_words(std::mem::take(&mut hd.words));
            // pkg-winrows-decor end
            // pkg-winrows-wtwin: the `/town` lines typed, with the region stood in (townEconHost.js regionHere)
            let region = Some(o.region_index()).filter(|r| *r >= 0);
            let typed = std::mem::take(&mut self.windows.town_econ.typed);
            let rows = rows.with_words(
                typed
                    .into_iter()
                    .map(|text| crate::hosts::windows::feed::HostWord::TownCommand { text, region })
                    .collect(),
            );
            // pkg-winrows-leftovers
            econ_asks = o.book.towns.econ_asks(wall_ms);
            let rows = rows.with_leftovers().with_start_begin(&mut o.book.towns.begun_for, intents);
            (rows, me_id)
        });
        // pkg-winrows-plumb: the region chase's clocks and my id each frame (CLIENT-DECIDES: the client's own clocks)
        let net_rows = net_rows.map(|(r, me_id)| {
            let rc = &mut self.windows.region_chase;
            rc.me_id = me_id;
            rc.clock = crate::hosts::windows::region_chase::HearClock {
                now: self.clock_ms,
                band_ms: wall_ms,
                raid_ms: wall_ms,
            };
            r
        });
        // pkg-winrows-profwords: ui/potionMakerWindow's grid, cauldron and recipes online
        if let Some(p) = net_rows.as_ref().and_then(|r| r.prof.as_ref()) {
            self.panels.feed.potion = p.potion.clone();
        }
        let rows: Box<dyn crate::hosts::windows::feed::WindowRows> = match net_rows {
            Some(r) => Box::new(r),
            None => Box::new(crate::hosts::windows::feed::NoRows),
        };
        let rows = &*rows;
        let (view, player) = (self.source.view(), self.source.player());
        let f = crate::hosts::windows::WinFrame { now_ms: self.clock_ms, wall_ms, view, player, covered };
        // pkg-winrows-locksig: the lock's ear on the skin's clips, the lock-*.wav clips registered once
        self.windows.lock_plus = self.skin().is_plus();
        if !self.windows.lock_meet.clips_loaded {
            self.windows.lock_meet.clips_loaded = true;
            if let Ok(mut e) = self.audio.engine.lock() {
                let dir = crate::hosts::windows::lock_meet::sfx_dir();
                for (k, pcm, rate) in crate::hosts::windows::lock_meet::lock_clips(&dir) {
                    e.bank.as_mut().map(|b| b.register(k, pcm, rate));
                }
            }
        }
        // pkg-winrows-locksig end
        // harbourHost.js navalHarbourNear: the port towns near the pixel I stand on, asked once a pixel, outdoors
        if let Some(p) = self.loaded.as_ref().and_then(|l| l.ground.as_ref()).map(|g| g.pixel_at(view.pose.eye)) {
            self.windows.harbour.near(p, &|x, y| rows.port_towns(x, y));
        }
        let mut out = self.windows.step(&f, rows, intents).clone();
        // pkg-winrows-locksig
        self.audio.bus.post_all(out.cues.iter().cloned());
        // pkg-winrows-plumb: world.js bandHear's `wildBands.forget(id)` for a chase yielded to a peer is the band
        // book's own (BandBook::hear forgets its notice), so the yielded ids are only drained.
        self.windows.region_chase.yielded.clear();
        // pkg-winrows-chase2: world.js frame's bandFrame(performance.now(), dt) and raidFrame(dt) over the region
        // chase's books, and the peers' chases on the travel view (travelViewMarks.js).
        // shortcut: the Overworld travel view does not run, so `up` is false and the marks reach a view only when one
        // is fed; set `up` from it when it runs.
        {
            let origin = self.loaded.as_ref().and_then(|l| l.ground.as_ref()).map(|g| g.origin());
            let rc = &mut self.windows.region_chase;
            let dt = ((rc.clock.now - rc.last_ms) / 1000.0).clamp(0.0, 0.25);
            rc.last_ms = rc.clock.now;
            let (feet, pixel) = origin.map_or(((0.0, 0.0), (0.0, 0.0)), |o| {
                let (w, p, _) = crate::junction::WorldFollow::at(self.cam.eye, self.cam.yaw, o);
                (w, p)
            });
            let mut w = crate::hosts::windows::region_chase::ChaseWorld {
                up: false,
                holds: covered,
                off: origin.is_none(),
                scale: 1.0,
                feet,
                pixel,
                night: false,
                band_ms: rc.clock.band_ms,
                raid_ms: rc.clock.raid_ms,
                perf_now: rc.clock.now,
                said: Vec::new(),
            };
            rc.frame(&mut w, dt);
            if let (Some(view), Some(o)) = (self.panels.feed.travel_view.as_mut(), origin) {
                let (ox, oz) = dfo_travel::paths::map_pixel_world_origin(f64::from(o.0), f64::from(o.1));
                let k = dfo_travel::paths::MP_WORLD_UNITS / dfo_terrain::TERRAIN_SIZE;
                let cam = &self.cam;
                let at = |x: f64, z: f64| {
                    let p = crate::hosts::combat::project(cam, [(x - ox) / k, f64::from(cam.eye[1]), (z - oz) / k])?;
                    Some((p[0], p[1], true))
                };
                view.marks.retain(|m| !m.key.starts_with("band:") && !m.key.starts_with("raid:"));
                view.marks.extend(rc.tv_marks(&at));
            }
        }
        // pkg-winrows-chase2 end
        // pkg-winrows-callers
        // src/scenes/world.js buildTravelMapWindow: the map's popup reads `...travelFareDeps()` as the map opens.
        // shortcut: no knightly order rank reaches the client (Guild carries no own rank); feed OrderRead when it does.
        if (self.screens.shown() == Some(crate::screens::Screen::Travel)) != self.windows.fare.is_some() {
            let ship = player.is_some_and(|p| p.owned_ship.is_some());
            self.windows.fare = self.windows.fare.is_none().then(|| {
                crate::hosts::windows::travel_fare::TravelFare::deps(
                    player,
                    {
                        // pkg-winrows-popup: the horse and cart off the pack
                        let (horse, cart) = crate::hosts::windows::trip_popup::owned_transport(player);
                        (horse, cart, ship)
                    },
                    fare_online,
                    None,
                    None,
                ) // shortcut: no knight order row online yet (pass OrderRead when it is); the map id slot is unfed
            });
        }
        // pkg-winrows-callers end
        // pkg-winrows-popup: the held pick opens the popup over the shut map; the popup shut lets it go
        if let Some(t) = self.windows.trip.as_mut().filter(|t| t.fresh) {
            t.fresh = false;
            let state = crate::hosts::windows::trip_popup::TripState::new(t.clone());
            self.panels.feed.popup = Some(Box::new(state));
            let skin = self.skin();
            self.panels.open(crate::panels::PanelId::TravelPopup, skin, Ctx::of(&*self.source).player);
        } else if self.windows.trip.is_some() && self.panels.shown() != Some(crate::panels::PanelId::TravelPopup) {
            self.windows.trip = None;
            self.panels.feed.popup = None;
        }
        // pkg-winrows-popup end
        // pkg-winrows-reach2: a stone's teleport map (portalStoneHost.js openPortalStone's buildTravelMapWindow), and a
        // map shut with no pick spends nothing
        if std::mem::take(&mut self.windows.open_map) {
            self.screens.open(crate::screens::Screen::Travel, &Ctx::of(&*self.source));
        } else if self.windows.portal_stone.armed() && self.screens.shown() != Some(crate::screens::Screen::Travel) {
            self.windows.portal_stone.map_shut();
        }
        // the legacy host's waiting fall is the Succession window's feed (legacyHost.js -> world.js openLegacySuccession);
        // offline the feed keeps its samples
        // shipyardHost.js: the shipmaster's counter where a port town stands online (offline the feed keeps its sample)
        if fare_online {
            self.panels.feed.shipyard = self.windows.yard.clone().map(|y| Box::new(y) as Box<_>);
        }
        if fare_online && self.panels.feed.succession != self.windows.legacy.succession {
            self.panels.feed.succession = self.windows.legacy.succession.clone();
        }
        if let Some(o) = self.windows.start_options.take() {
            self.panels.feed.start_choice = Some(o);
        }
        // pkg-winrows-reach2 end
        // notrows: the event board, its switches off the prefs shelf, its plate for the HUD's draw
        let store = &self.screens.store;
        let piece_off = dfo_ui_hud::layout::hidden(&self.panels.arrange.prefs, &self.panels.arrange.layout, "events");
        let get = |k: &str| Some(store.get(k, "").to_string()).filter(|v| !v.is_empty());
        let prefs = crate::hosts::windows::event_board::BoardPrefs::read(&get, self.skin().is_plus(), piece_off);
        let board_says = self.windows.event_board.frame(&f, rows, &prefs).says;
        self.panels.feed.events = self.windows.event_board.board.clone();
        for b in books {
            let o = self.windows.portal_book.open_book(b, &f);
            out.boxes.extend(o.boxes);
        }
        // pworld: the town panel under the compass, and its presses this frame
        self.panels.feed.town_panel = self.windows.town_panel.view.clone();
        for p in std::mem::take(&mut self.panels.layers.town_presses) {
            // pkg-worldhosts-passes: the Notice Board where it is served, else the town's board box
            let news = (p == dfo_ui_hud::town_panel::TownPress::Notice).then(|| self.town_news()).flatten();
            let o = self.windows.town_panel.press(p, self.panels.feed.notice.is_some(), news.as_deref());
            out.opens.extend(o.opens);
            out.boxes.extend(o.boxes);
        }
        // pworld: the Transport key opens the transport window (mountRig.open), indoors the town's refusal
        if intents.contains(&dfo_intent::Intent::Transport) {
            match self.source.view().place {
                Some(dfo_intent::Place::Interior { .. }) => {
                    out.says.push(dfo_ui_cards::transport::CANNOT_CHANGE_INDOORS.into())
                }
                _ => out.opens.push(crate::panels::PanelId::Transport),
            }
        }
        if let Some(h) = &mut self.hud {
            out.says.iter().chain(&board_says).for_each(|t| h.text.say(t));
        }
        out.intents.into_iter().for_each(|i| self.input.push(i));
        econ_asks.into_iter().for_each(|i| self.input.push(i)); // pkg-winrows-leftovers
        if let Some(b) = out.boxes.last() {
            self.screens.stand_box(b);
        }
        if out.lock.is_some() {
            self.panels.feed.lock = out.lock.map(|l| *l);
        }
        let skin = self.skin();
        for id in out.opens {
            if !self.panels.is_open() {
                self.panels.open(id, skin, Ctx::of(&*self.source).player);
            }
        }
    }

    /// The gathering hosts' frame: their toasts, banner, prompt and cards to the HUD, their harvests to the world.
    fn gather_step(&mut self, dt: f64, wall_ms: f64, covered: bool, intents: &[dfo_intent::Intent]) {
        use crate::hosts::gather::{feed::BookRows, feed::NoRows, professions};
        let (eye, fwd) = (self.cam.eye.map(f64::from), self.cam.forward().map(f64::from));
        let f = professions::frame_of(dt, (self.clock_ms, wall_ms), eye, fwd, eye, !covered);
        // ptrades: E kept down holds the act (the steady hand, the net's wind, the knife's trace)
        let input = professions::input_of(intents, self.input.action_down(&self.screens.bindings, "Interact"));
        // online, the profession book the service answered, the streamed ground's nodes and the harvests' answers
        let here = self.source.view().place.as_ref().and_then(Place::pixel);
        let mode = match self.source.view().place {
            Some(Place::Dungeon { .. }) => "dungeon",
            Some(Place::Interior { .. }) => "interior",
            _ => "street",
        };
        let (fatigue, cards) = (self.source.view().hud.fatigue, self.skin().is_enhanced() && !covered);
        let out = match self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
            Some(o) => {
                let mut nodes = self.stream.gather.nodes();
                // the server's word that my blow felled a pool foe stamps its body (huntHost.js's kill listener)
                let pool = &self.combat.gs.game.pool;
                for e in &self.combat.gs.told.events {
                    use dfo_net::gs_hosts::{led::LedEvent, HostEvent};
                    let HostEvent::Led(LedEvent::Sync { key, mine: true, .. }) = e else { continue };
                    let Some(f) = pool.get(*key) else { continue };
                    let id = std::array::from_fn(|_| (crate::online::prof::dice() * 256.0) as u8);
                    o.driver.bodies.stamp(*key, i64::from(f.mobile), wall_ms, id);
                }
                // the bodies of the one pool the place stands (huntHost.js bodiesHere)
                let foes: Vec<_> = (pool.keys().into_iter().filter_map(|k| pool.get(k)))
                    .map(|f| dfo_rulesq::hunt_bodies::PoolFoe {
                        dead: f.dead,
                        corpse: f.dead,
                        entity: Some(f.key),
                        at: Some(f.feet),
                        loot_key: None,
                    })
                    .collect();
                nodes.extend(o.driver.bodies.nodes(mode, &foes, &o.driver.pack, wall_ms));
                if let Some(s) = here.and_then(|p| self.stream.gather.stood().into_iter().find(|s| (s.x, s.y) == p)) {
                    let a = crate::hosts::gather::fish::Angler {
                        pixel: (s.x, s.y),
                        climate: s.climate,
                        region: s.region,
                        in_water: o.swimming(),
                        eye,
                        fwd,
                    };
                    let book = &o.world.prof.book;
                    let gone = |k: &str| book.taken(k, "fish");
                    nodes.extend(o.driver.casts.node(&a, &o.driver.pack, wall_ms, gone, crate::online::prof::dice));
                }
                let rows = BookRows {
                    book: &o.world.prof.book,
                    nodes,
                    pack: o.driver.pack.clone(),
                    harvested: std::mem::take(&mut o.driver.harvested).into(),
                    // pkg-dungeon: the Gentle acts setting (getPref('gentleActs')) as the settings store keeps it
                    gentle: self.screens.store.get("pref:gentleActs", "false").eq_ignore_ascii_case("true"),
                    // ptrades: the net's tired refusal and the haul cards, from the HUD's fatigue and the skin
                    tired: dfo_seats::fish::too_tired_for_the_water(o.swimming(), fatigue.0.into(), fatigue.1.into()),
                    cards,
                    collider: Some(&o.collider),
                    schools: self.stream.gather.schools(),
                    look: (eye, fwd),
                    // pkg-dungeon: the committed tree, not the window's pending edits (firmamentLive.js's in force)
                    firm: o.world.acct.firmament.as_ref().map(|f| f.tree.clone()),
                    rarity: self.screens.store.get("pref:lootRarity", "true").eq_ignore_ascii_case("true"),
                };
                let out = self.gather.step(&f, &rows, &input);
                o.driver.gather_pose = out.pose;
                out
            }
            None => self.gather.step(&f, &NoRows, &input),
        };
        self.panels.feed.prof_toasts.extend(out.toasts);
        self.panels.feed.prof_banner = out.banner.or(self.panels.feed.prof_banner.take());
        self.panels.layers.prof.prompt = out.prompt;
        self.panels.layers.prof.chip = out.chip.unwrap_or_default();
        if !out.cards.is_empty() {
            self.panels.layers.pickups.push(out.cards.into_iter().map(|c| c.entry).collect(), self.clock_ms);
        }
        out.intents.into_iter().for_each(|i| self.input.push(i));
    }

    /// The gathering nodes standing on the streamed ground now (the local play run aims at one).
    #[cfg(test)]
    pub(crate) fn gather_nodes(&self) -> Vec<crate::hosts::gather::feed::Node> {
        self.stream.gather.nodes()
    }

    /// The day's fish schools on the streamed water now (the run's fish step reads them).
    #[cfg(test)]
    pub(crate) fn gather_schools(&self) -> usize {
        self.stream.gather.schools().len()
    }

    /// The felled trees sunk from the streamed ground now (the run's fell step reads them).
    #[cfg(test)]
    pub(crate) fn felled_trees(&self) -> usize {
        self.stream.gather.felled_count()
    }

    /// The streamed pixels the gathering hosts stand on, with their climate and region (the run's cast reads one).
    #[cfg(test)]
    pub(crate) fn gather_stood(&self) -> Vec<dfo_net::prof_ground::StoodPixel> {
        self.stream.gather.stood()
    }

    fn panel_size(&self) -> (u32, u32) {
        (self.panels.size.0 as u32, self.panels.size.1 as u32)
    }

    /// Where the player stands for the map keys: at sea past the Veil, and inside a dungeon.
    fn spot(&self) -> (bool, bool) {
        let place = self.source.view().place.as_ref();
        let veil = place.and_then(Place::pixel).is_some_and(|(x, y)| dfo_terrain::ether::in_ether(x, y));
        (veil, matches!(place, Some(Place::Dungeon { .. })))
    }

    /// The held map that stands for classic map screen `s` under the Enhanced skins (its key's window), if any.
    pub fn held_map(&self, s: Screen) -> Option<crate::panels::PanelId> {
        let action = match s {
            Screen::Automap => "AutoMap",
            Screen::Travel => "TravelMap",
            _ => return None,
        };
        self.panel_opener(&[action]).filter(|_| self.skin().is_enhanced())
    }

    /// The DFO window a set of actions opens while nothing is up.
    fn panel_opener(&self, actions: &[&str]) -> Option<crate::panels::PanelId> {
        let (veil, inside) = self.spot();
        Panels::opener(actions, self.skin(), &self.screens.store, veil, inside)
    }

    /// A key for the DFO windows while no classic screen is up: the window up takes it, or it opens one. A window
    /// that does not open (the world has not said its state) leaves the key to the classic screens.
    fn panel_key(&mut self, code: winit::keyboard::KeyCode, down: bool, repeat: bool) -> bool {
        let name = format!("{code:?}");
        if name.starts_with("Shift") {
            self.panels.shift = down;
        }
        if self.screens.is_open() {
            return false;
        }
        if name.starts_with("Control") {
            self.panels.ctrl = down;
        }
        if self.panels.hud_key(&name, down, repeat) {
            return true;
        }
        let opens = self.panel_opener(&self.screens.bindings.actions(crate::input::Button::Key(code)));
        let skin = self.skin();
        let player = Ctx::of(&*self.source).player;
        if !self.panels.is_open() {
            let opened = down && !repeat && opens.is_some_and(|id| self.panels.open(id, skin, player));
            // DaggerfallUI.cs: no usable magic item opens no picker and says so on the HUD // pkg-panels-open
            if down && !repeat && !opened && opens == Some(crate::panels::PanelId::MagicItem) {
                if let Some(h) = self.hud.as_mut() {
                    h.text.say(dfo_ui_cards::magic_item::NO_ITEM_TO_ACTIVATE_TEXT);
                    // pkg-panels-open
                }
            }
            return opened;
        }
        let Some(art) = self.screens.art.as_ref() else { return true };
        let ev = if down {
            let ch = crate::screens::typed(&name, self.panels.shift);
            // A twin closes on its own screen's key; another sheet's key opens that sheet in its place. Escape is
            // the window's own back, and a talk, trade or shop keeps its sheet until the world ends it.
            let twin = self.panels.twin();
            let key_twin = crate::screens::opener(&self.screens.bindings, code)
                .filter(|s| crate::panels::enh::twin_of(*s) && *s != Screen::Pause);
            if let Some(next) = swap_twin(twin, key_twin).filter(|_| !repeat) {
                if let Some(t) = EnhPanel::twin(next) {
                    self.panels.mount(Box::new(t));
                }
                return true;
            }
            let own = !repeat
                && ((opens.is_some() && opens == self.panels.shown()) || (key_twin.is_some() && key_twin == twin));
            PEv::Key { code: &name, ch, own }
        } else {
            PEv::KeyUp(&name)
        };
        self.panels.input(ev, player, art, skin, &self.screens.store);
        true
    }

    /// A pointer event for the DFO window up (none while a classic screen is up); true when it took it.
    fn panel_pointer(&mut self, ev: impl FnOnce(Option<(f64, f64)>) -> PEv<'static>, x: f64, y: f64) -> bool {
        if self.screens.is_open() {
            return false;
        }
        if !self.panels.is_open() {
            // The HUD editor, or the HUD's own buttons (the Spire's), take a press over the world.
            return self.panels.hud_pointer(ev(None), self.screens.art.as_ref());
        }
        let Some(art) = self.screens.art.as_ref() else { return false };
        let skin = self.skin();
        let ev = ev(self.panels.native(x, y));
        self.panels.input(ev, Ctx::of(&*self.source).player, art, skin, &self.screens.store)
    }

    /// The pointer left the window: a drag in a window ends.
    pub fn pointer_lost(&mut self) {
        let (x, y) = self.pointer_at;
        self.panel_pointer(|_| PEv::Lost, x, y);
    }

    /// A DFO window or a classic screen is up (the mouse is free while one is).
    pub fn covered(&self) -> bool {
        self.screens.is_open() || self.panels.is_open() || self.panels.arrange.prefs.arranging()
    }

    /// The place's name as a screenshot keeps it: its location, or "" before the world says.
    pub fn place_name(&self) -> String {
        match &self.source.view().place {
            Some(Place::Exterior { location, .. } | Place::Dungeon { location, .. }) => location.clone(),
            _ => String::new(),
        }
    }

    /// The relay's world rows this frame (a source that hears the relay answers them) laid on the world's scene.
    fn online_rows(&mut self) {
        let wall_ms =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
        let rows = self.source.scene_rows(wall_ms).and_then(|b| b.downcast::<dfo_net::scene_feed::SceneRows>().ok());
        if let Some(rows) = rows {
            self.hosts.new_era.hear(rows.scene.live());
            // shortcut: no Place names an Elite Gate hall yet, so a dungeon stands for one; the scene's own word
            // (`elite()`) holds the circle only while its hall is live.
            let hall = matches!(self.source.view().place, Some(Place::Dungeon { .. }));
            let origin = self.loaded.as_ref().and_then(|l| l.ground.as_ref()).map(|g| g.origin());
            // outhosts: the Starfall's stars of the night off the relay's words, on the world's ground only
            let ground = self.loaded.as_ref().and_then(|l| l.ground.as_ref());
            self.world.scene.stars = match ground {
                Some(g) if self.scenes3.stars.warm() => {
                    self.scenes3.stars.stars(&rows.scene, wall_ms, g.origin(), &|x, z| g.height_at(x, z))
                }
                _ => Vec::new(),
            };
            // pkg-winrows-poistars: starfallHost.js allSitesOf - each warm theatre's stars join the Bay's
            // pkg-winrows-starclaim: starfallHost.js lanesOk (session ww5Ok) and the player's region and star lane
            let (lanes_ok, region) = self
                .source
                .as_any_mut()
                .downcast_mut::<crate::online::OnlineWorld>()
                .map_or((false, -1), |o| (o.driver.relay.as_ref().is_some_and(|r| r.ok("ww5")), o.region_index()));
            if let Some(g) = ground {
                let more = self.theatre_stars.stars(
                    lanes_ok,
                    &self.theatres.gates,
                    &rows.scene,
                    wall_ms,
                    g.origin(),
                    &|x, z| g.height_at(x, z),
                );
                self.world.scene.stars.extend(more);
            }
            // pkg-winrows-starclaim: the province stars' moments heard and their holds said
            {
                let region = Some(region as f64).filter(|r| *r >= 0.0);
                let feet = Some(self.cam.eye.map(f64::from));
                let lane = crate::online::timers_rows::star_lane(region);
                let said = self.theatre_stars.moments(&rows.scene, wall_ms, feet, region, lane);
                self.audio.bus.post_all(said.cues);
                if let Some(h) = &mut self.hud {
                    said.says.iter().for_each(|t| h.text.say(t));
                }
                // pkg-winrows-starowner: the landing's shake, and starfallHost.js defend's foe half (tend, owner)
                if let Some(k) = said.shake {
                    self.view_shake.kick(k);
                }
                let foes =
                    crate::world::theatre_stars::pool_star_foes(&self.combat.gs.game.pool, &self.world.scene.foes);
                // shortcut: no stand intent is on the wire, so this screen holds no star (`may_stand` false) and asks
                // none; pass the cell's starReady and `holds` once a star-stand intent exists.
                let def = self.theatre_stars.defend(&rows.scene, wall_ms, feet, &foes, false);
                self.audio.bus.post_all(def.cues);
                if let Some(h) = &mut self.hud {
                    def.says.iter().for_each(|t| h.text.say(t));
                }
            }
            // outhosts: the relay's rows are heard, so the session is live (the wild hosts' and the rite's gate)
            self.scenes3.wild_session = true;
            crate::world::online::lay_rows(&mut self.world.scene, *rows, hall, origin);
            // outhosts: Windfall's day off the live place (offline, the `--scene` sample's stays)
            let ground = self.loaded.as_ref().and_then(|l| l.ground.as_ref());
            self.world.scene.wind = ground.and_then(|g| {
                let pixel = g.pixel_at(self.cam.eye);
                let climate =
                    self.source.view().climate.map(i32::from).or_else(|| g.pixel_land(pixel).ok().map(|l| l.0));
                climate.map(|c| crate::hosts::scenes3::online_feed::wind_day(c, pixel, wall_ms))
            });
            // pkg-dungeon: each blow laid on the place's ground (puppetBlows.js applyBlowRecord's fitBlowToGround)
            if let Some(o) = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>() {
                let c = o.collider();
                let down = |p: [f64; 3], max: f64| Some(c.raycast(p, [0.0, -1.0, 0.0], max, false));
                for b in &mut self.world.scene.blows {
                    dfo_actors::ai::foe_blows::fit_blow_to_ground(&mut b.blow, &down);
                }
            }
            // pkg-dungeon end
        }
        // pkg-worldhosts: the dragon row (src/scenes/dragonHost.js frame) off the sections' book, sited on the Bay scan
        let origin = self.loaded.as_ref().and_then(|l| l.ground.as_ref()).map(|g| g.origin());
        let bay = self.scenes3.bay_gate.as_ref().and_then(Option::as_ref).and_then(|g| g.scan());
        let e = self.cam.eye.map(f64::from);
        let feet = [e[0], e[1] - dfo_scene::build::EYE_HEIGHT, e[2]];
        let ground = self.loaded.as_ref().and_then(|l| l.ground.as_ref());
        let height = |x: f64, z: f64| ground.and_then(|g| g.height_at(x, z));
        let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
        if let Some(o) = online {
            let t = o.world.sky_clock().0;
            let row = origin.and_then(|og| {
                self.dragon_sky.frame(&mut o.world.sections, t, bay, Some(&self.theatres), og, feet, &height)
            });
            self.world.scene.sections.dragon = row;
        }
    }

    /// The offline samples in every window's feed (the viewer's stand-in for the world's books).
    pub fn sample_feed(&mut self, gpu: &Gpu) {
        let Some(art) = self.screens.art.as_mut() else { return };
        let ui = &mut art.ui;
        let (town_map, automap) = (self.panels.feed.town_map.take(), self.panels.feed.automap.take());
        self.panels.feed = crate::panels::samples::feed(&mut |i| ui.upload(gpu, i.width, i.height, &i.rgba));
        // The town the player stands in, and the dungeon's sheet, are the place's own, not samples.
        self.panels.feed.town_map = town_map;
        self.panels.feed.automap = automap;
    }

    /// The pad's and touch's requests, answered the way the keyboard's and mouse's are.
    fn pad_requests(&mut self, asks: Vec<dfo_ui_systems::input::InputRequest>) {
        use dfo_ui_systems::input::{InputRequest as R, PointerPhase};
        for r in asks {
            match r {
                R::KeyDown(code) => self.pad_key(&code, true),
                R::KeyUp(code) => self.pad_key(&code, false),
                R::PadAction(action) => self.pad_action(&action),
                R::Look { dx, dy } => self.input.mouse(dx, dy),
                R::Pointer { phase, x, y, button, .. } => match phase {
                    PointerPhase::Down => {
                        self.click(x, y, button == 2);
                    }
                    PointerPhase::Up => self.release(x, y, button == 2),
                    _ => self.pointer(x, y),
                },
                R::Scroll { step, .. } => self.wheel(step as f64),
                // A tap activates what the ray meets; a swing's first stroke attacks (a held swing's repeats do not).
                R::Tap { .. } => self.input.push(dfo_intent::Intent::Activate),
                R::Attack { repeat: false, .. } => self.input.push(dfo_intent::Intent::Attack),
                R::Cursor(at) => self.panels.pad_cursor = at,
                // The pad's cursor jumps to the window's next control that way; the layer answers the new point.
                R::FocusStep(dir) => {
                    let from = self.panels.pad_cursor.unwrap_or(self.pointer_at);
                    if let Some((x, y)) = crate::panels::pads::focus_step(&self.panels.targets(), from, dir) {
                        let mut out = Vec::new();
                        self.panels.pads.gamepad.focus_moved(x, y, &mut out);
                        self.pointer(x, y);
                        self.pad_requests(out);
                    }
                }
                // inventoryQuickAct: X over a pack row is its primary act; elsewhere it is the row's own press.
                R::QuickAct { x, y } => {
                    let skin = self.skin();
                    let taken = !self.screens.is_open()
                        && self.screens.art.as_ref().is_some_and(|art| {
                            let p = Ctx::of(&*self.source).player;
                            self.panels.quick_act((x, y), p, art, skin, &self.screens.store)
                        });
                    if !taken {
                        self.click(x, y, true);
                        self.release(x, y, true);
                    }
                }
                // A crossbar slot is the hotbar's: the world reads its slot (set * 8 + position).
                R::Crossbar(n) => self.input.push(crate::panels::ask_named("hotbar", "Crossbar", vec![n.to_string()])),
                R::CrossbarSet(set) => self.panels.pads.crossbar_set = set,
                R::Haptic(ms) => self.panels.pads.haptic(ms),
                // shortcut: typed text reaches the DFO windows only; a classic screen's field gets none. Upgrade when
                // Screens take typed characters.
                R::Text(t) => {
                    for ch in t.chars() {
                        // The W3C code of the key that types `ch`; the window reads `ch` itself.
                        let code = match ch {
                            ' ' => "Space".to_string(),
                            '0'..='9' => format!("Digit{ch}"),
                            c if c.is_ascii_alphabetic() => format!("Key{}", c.to_ascii_uppercase()),
                            _ => String::new(),
                        };
                        let ev = PEv::Key { code: &code, ch: Some(ch), own: false };
                        if let Some(art) = self.screens.art.as_ref() {
                            let skin = self.skin();
                            self.panels.input(ev, Ctx::of(&*self.source).player, art, skin, &self.screens.store);
                        }
                    }
                }
                // LB/RB turn the DFO window's tab strip; a classic screen's own tabs stay the mouse's.
                R::CycleTab(dir) => {
                    if let (false, Some(art)) = (self.screens.is_open(), self.screens.art.as_ref()) {
                        let (skin, p) = (self.skin(), Ctx::of(&*self.source).player);
                        self.panels.cycle_tab(dir, p, art, skin, &self.screens.store);
                    }
                }
                // shortcut: the app's look has no smoothing filter, so ControllerLook's 0.5 floor holds nothing; upgrade
                // when lookFilter is ported. The touch-only holds are the touch layer's own.
                _ => {}
            }
        }
    }

    /// A pad's synthetic key on a binding code: it opens a window as its key would, else it holds its actions.
    fn pad_key(&mut self, code: &str, down: bool) {
        if down && !self.screens.is_open() && !self.panels.is_open() {
            let actions = self.screens.bindings.code_actions(code);
            let panel = self.panel_opener(&actions);
            let screen = crate::screens::OPENERS.iter().find(|(a, _)| actions.contains(a)).map(|(_, s)| *s);
            let skin = self.skin();
            if panel.is_some_and(|id| self.panels.open(id, skin, Ctx::of(&*self.source).player)) {
                return;
            }
            if let Some(s) = screen {
                self.screens.open(s, &Ctx::of(&*self.source));
                self.screens_up();
                return;
            }
        }
        // While a window is up the pad's presses are its (through the pointer), never the game's; releases go on.
        if !(down && self.covered()) {
            self.input.code(&self.screens.bindings, code, down);
        }
    }

    /// An action the pad presses by its own door (a share, or an action on no key).
    fn pad_action(&mut self, action: &str) {
        let skin = self.skin();
        let player = Ctx::of(&*self.source).player;
        if self.screens.is_open() || self.panels.is_open() {
            return;
        }
        if let Some(id) = self.panel_opener(&[action]) {
            self.panels.open(id, skin, player);
        } else if let Some(i) = crate::input::action_of(action).and_then(|a| match a {
            crate::input::Action::Press(i) => Some(i),
            _ => None,
        }) {
            self.input.push(i);
        }
    }

    /// A finger on a touch screen: `phase` 0 start, 1 move, 2 end, 3 cancel, at window pixels.
    pub fn touch(&mut self, phase: u8, id: u64, x: f64, y: f64) {
        let paused = self.screens.is_open() || self.panels.is_open();
        let size = self.panel_size();
        let asks =
            self.panels.pads.touch(&self.screens.bindings, phase, id as i64, (x, y), self.clock_ms, paused, size);
        self.pad_requests(asks);
    }

    /// A key went down or up: a screen's if one is up or the key opens one, else the game's. True when a screen took
    /// it.
    pub fn key(&mut self, code: winit::keyboard::KeyCode, down: bool, repeat: bool) -> bool {
        // pkg-dungeon-arena: the stands' keys while I watch (arenaHud.js onStandsKey: `=` cheers, `-` boos)
        if down && !repeat && self.arena.hit.is_some() && !self.screens.is_open() {
            use winit::keyboard::KeyCode as K;
            let dir = match code {
                K::Equal => Some(1),
                K::Minus => Some(-1),
                _ => None,
            };
            if let Some(d) = dir {
                self.arena_shout(d);
                return true;
            }
        }
        // pkg-staff input: Shift+N's flat map, then the POI editor's keys while it is open
        if self.staff_key(code, down, repeat) {
            return true;
        }
        // pkg-staff input: the editor open, its keys are the windows' or nothing's, never the body's (frameMotor held)
        if down && self.staff3.poi.on {
            self.panel_key(code, down, repeat);
            return true;
        }
        // pkg-screens: a mounted modal takes the key first; the classic widgets (the U key's window) before it.
        let widget = !repeat && {
            let c = format!("{code:?}");
            let acts = self.screens.bindings.actions(crate::input::Button::Key(code));
            self.mounted.widget_key(&c, crate::screens::typed(&c, false), down, &acts, self.source.player())
        };
        if widget {
            self.mounted.intents.drain(..).for_each(|i| self.input.push(i));
            return true;
        }
        let taken = (down && {
            let c = format!("{code:?}");
            self.mounted.key(&c, crate::screens::typed(&c, false))
        }) || self.panel_key(code, down, repeat)
            || self.screens.key(code, down, repeat, &Ctx::of(&*self.source));
        // A release always reaches the game, so a key held as a screen opened is not left down.
        if !repeat && (!taken || !down) {
            let b = crate::input::Button::Key(code);
            if down {
                let actions = self.screens.bindings.actions(b);
                self.shot_asked |= actions.contains(&"PrintScreen");
                self.input.walk = self.walk.press(&actions);
            }
            self.input.button(&self.screens.bindings, b, down);
            // hosts3-social: the party ping's key
            let ping = down && crate::hosts::combat::social::ping_key(&self.screens.bindings.actions(b), b);
            self.combat.feed.social.ping_pressed |= ping;
        }
        self.screens_up();
        taken
    }

    // pkg-dungeon-arena: my cheer or boo from the stands, asked of the relay down the bout's room
    fn arena_shout(&mut self, dir: i64) {
        let now = self.clock_ms;
        let o = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>();
        let Some(o) = o else { return };
        let Some(cues) = self.arena.shout(dir, now, &mut |c| o.world.arena.cheer(c)) else { return };
        let heard = self.arena.sound.cue(&cues, 1.0);
        self.audio.bus.post_all(heard);
    }

    // pkg-staff draw: the staff layers' press, topmost first; true when they took it
    fn staff_press(&mut self, x: f64, y: f64) -> bool {
        use crate::hosts::staff3::staff_draw::{copy_to_clipboard, StaffPress};
        let Some(art) = self.screens.art.as_ref() else { return false };
        let [w, h] = self.combat.screen;
        let flat = self.combat.staff.flat.view.as_ref();
        let Some(p) = self.staff_paint.press(x, y, flat, &art.fonts[3], (w, h)) else { return false };
        let mut out = crate::hosts::combat::Out::default();
        match p {
            StaffPress::Ask(i) => self.input.push(i),
            StaffPress::Region(by) => self.combat.staff.flat.step_region(by, &mut out),
            StaffPress::CloseFlat => {
                self.combat.staff.toggle_flat_map(&self.combat.feed.staff, &mut out);
            }
            StaffPress::Copy(t) => {
                if !copy_to_clipboard(&t) {
                    out.mid.push(t);
                }
            }
            StaffPress::Taken => {}
        }
        self.staff_said(out);
        true
    }

    // pkg-staff input: the editor's door (offline, outdoors, on foot), its eye flown, and the frame's camera set to it
    fn staff_editor_frame(&mut self, dt: f64) {
        let online = self.source.as_any_mut().downcast_mut::<crate::online::OnlineWorld>().is_some();
        let v = self.source.view();
        let outdoors = matches!(v.place, Some(Place::Exterior { .. }));
        // poiEditorMount.js enter: on foot (isOnFoot), no travel view up; the app's rides are the dragon alone
        let on_foot = !v.overworld && !self.combat.staff.dragon.riding();
        let c = &self.cam;
        let eye =
            dfo_scene::poi::editor_eye::EyeCam { pos: c.eye.map(f64::from), yaw: c.yaw.into(), pitch: c.pitch.into() };
        let was = self.staff3.poi.on;
        if let Some(no) = self.staff3.editor_door(online, outdoors && on_foot, eye) {
            if let Some(h) = &mut self.hud {
                h.text.say(no);
            }
        }
        let poi = &mut self.staff3.poi;
        if poi.on != was {
            // poiEditorMount.js enter/exit worldKeysUp: no key held as the editor opened or closed walks the body
            self.input.release_all();
        }
        if !poi.on {
            if was {
                // the drafts taken off the live set as the editor leaves
                std::sync::Arc::make_mut(&mut self.stream.poi.feed).set_overlay(Vec::new());
                self.staff3.overlay_at = None;
                self.panels.feed.poi = None;
                self.panels.feed.uv = None;
                self.staff3.uv = Default::default();
                if self.panels.shown() == Some(crate::panels::PanelId::PoiEditor) {
                    self.panels.close();
                }
            }
            return;
        }
        // poiEditorHost.js frame: the working set laid over the live POIs when it (or the feed under it) moved
        let at = (poi.edit.generation(), std::sync::Arc::as_ptr(&self.stream.poi.feed) as usize);
        if self.staff3.overlay_at != Some(at) {
            let drafts = poi
                .overlay()
                .into_iter()
                .map(|(id, d)| (id, d.map(|(doc, rev)| dfo_actors::poi::feed::Draft { rev: Some(rev as f64), doc })));
            let feed = std::sync::Arc::make_mut(&mut self.stream.poi.feed);
            feed.set_overlay(drafts.collect());
            let at = (at.0, std::sync::Arc::as_ptr(&self.stream.poi.feed) as usize);
            self.staff3.overlay_at = Some(at);
        }
        let poi = &mut self.staff3.poi;
        // poiEditorMount.js mountPoiEditor `panel.setOn(true)`: the panel reads the editor's snapshot
        let feed = crate::hosts::staff3::poi_panel::PoiPanelFeed::of(poi);
        self.panels.feed.poi = Some(Box::new(feed));
        if !was {
            let (skin, player) = (self.skin(), Ctx::of(&*self.source).player);
            self.panels.open(crate::panels::PanelId::PoiEditor, skin, player);
        }
        // ui/poi/poiUvPanel.js: the dialog's feed, and its window once asked
        self.panels.feed.uv = self.staff3.uv.feed().map(|f| Box::new(f) as Box<dyn dfo_ui_world::poi::uv::UvState>);
        if std::mem::take(&mut self.staff3.uv.open_asked) {
            let (skin, player) = (self.skin(), Ctx::of(&*self.source).player);
            self.panels.open(crate::panels::PanelId::PoiUv, skin, player);
        }
        let poi = &mut self.staff3.poi;
        poi.camera_frame(dt);
        self.cam.eye = poi.cam.pos.map(|v| v as f32);
        self.cam.yaw = poi.cam.yaw as f32;
        self.cam.pitch = poi.cam.pitch as f32;
    }

    // pkg-staff input: a pointer event for the open POI editor (`phase` 0 down, 1 move, 2 up) over the world alone:
    // the cursor's ray (rayAt) and the world's answers (the stood POIs' pick, the drawn ground) handed to it.
    fn staff_pointer(&mut self, phase: u8, x: f64, y: f64, right: bool) -> bool {
        if !self.staff3.poi.on || self.screens.is_open() || self.panels.is_open() {
            return false;
        }
        use crate::hosts::staff3::input;
        let ray = input::ray_at(&self.cam, self.staff3.screen, (x, y));
        let ground = self.loaded.as_ref().and_then(|l| l.ground.as_ref());
        let (cam, screen, panels) = (&self.cam, self.staff3.screen, &self.panels);
        let (shift, ctrl, alt) = (panels.shift, panels.ctrl, self.staff3.alt);
        let button = if right { 2 } else { 0 };
        let button = self.staff3.middle.unwrap_or(button);
        let poi = &mut self.staff3.poi;
        input::with_world(ground, &self.stream.poi, cam, screen, |w, v| match phase {
            0 => poi.pointer_down(button, (x, y), alt, ray, w, v),
            1 => poi.pointer_move((x, y), ctrl, ray, w, v),
            _ => poi.pointer_up(button, shift, ray, w),
        })
    }

    // pkg-staff input: the POI editor is open (main's mouse hands it the free cursor's presses)
    pub fn staff_editor_open(&self) -> bool {
        self.staff3.poi.on && !self.covered()
    }

    // pkg-staff input: a press of the free cursor for the open editor, `button` 0 left, 1 middle, 2 right
    pub fn staff_button(&mut self, button: u8, down: bool) {
        let (x, y) = self.pointer_at;
        self.staff3.middle = Some(button);
        self.staff_pointer(if down { 0 } else { 2 }, x, y, button == 2);
        self.staff3.middle = None;
    }

    // pkg-staff input: the gizmo's lines over the world (world.js drawLines: over everything, the glass too)
    fn staff_draw_gizmo(&mut self, gpu: &Gpu, target: &wgpu::TextureView, width: u32, height: u32) {
        if !self.staff3.poi.on {
            return;
        }
        use crate::hosts::staff3::input;
        let ground = self.loaded.as_ref().and_then(|l| l.ground.as_ref());
        let (cam, screen) = (&self.cam, self.staff3.screen);
        let poi = &self.staff3.poi;
        let lines = input::with_world(ground, &self.stream.poi, cam, screen, |w, v| poi.lines(w, v));
        if lines.is_empty() {
            return;
        }
        let q = input::gizmo_quads(&lines, cam, screen);
        if let Some(art) = self.screens.art.as_mut() {
            art.ui.draw(gpu, target, width, height, &q, None);
        }
    }

    // pkg-staff input
    fn staff_key(&mut self, code: winit::keyboard::KeyCode, down: bool, repeat: bool) -> bool {
        if self.screens.is_open() {
            return false;
        }
        let name = format!("{code:?}");
        if name.starts_with("Alt") {
            self.staff3.alt = down;
        }
        // CLIENT-DECIDES: the panel docks beside the world in the JS; here it is a window, so Tab shows or hides it.
        // While it is up the keys are its own.
        if self.staff3.poi.on && name == "Tab" && down && !repeat {
            let (skin, player) = (self.skin(), Ctx::of(&*self.source).player);
            if self.panels.shown() == Some(crate::panels::PanelId::PoiEditor) {
                self.panels.close();
            } else if !self.panels.is_open() {
                self.panels.open(crate::panels::PanelId::PoiEditor, skin, player);
            }
            return true;
        }
        if self.staff3.poi.on && self.panels.is_open() {
            return false;
        }
        // poiEditorHost.js keyDown KeyF: frame the selection
        if self.staff3.poi.on && name == "KeyF" && down && !self.panels.ctrl {
            use crate::hosts::staff3::input;
            let ground = self.loaded.as_ref().and_then(|l| l.ground.as_ref());
            let (cam, screen, poi) = (&self.cam, self.staff3.screen, &mut self.staff3.poi);
            input::with_world(ground, &self.stream.poi, cam, screen, |w, _| poi.frame_selection(w));
            return true;
        }
        let actions = self.screens.bindings.actions(crate::input::Button::Key(code));
        let mods = (down, repeat, self.panels.shift, self.panels.ctrl);
        let mut out = crate::hosts::combat::Out::default();
        let (st, feed, poi) = (&mut self.combat.staff, &self.combat.feed.staff, &mut self.staff3.poi);
        let taken = crate::hosts::staff3::input::key(st, feed, poi, &name, actions.first().copied(), mods, &mut out);
        self.staff_said(out);
        taken
    }

    // pkg-staff input: the staff input's lines said, its requests queued for the source
    // shortcut: the Staff tab's lines are said on the HUD; upgrade when the chat window shows the Staff tab's feed.
    fn staff_said(&mut self, out: crate::hosts::combat::Out) {
        if let Some(h) = &mut self.hud {
            out.mid.iter().chain(&out.talk).chain(&out.staff).for_each(|l| h.text.say(l));
        }
        out.intents.into_iter().for_each(|i| self.input.push(i));
    }

    /// A screen that opened (by a key, a talk or a book) lets go of every held game key, so the player stops.
    fn screens_up(&mut self) {
        self.twins();
        let open = self.covered();
        // A window pushed over another took the top as well (the stack's clearActions).
        if std::mem::take(&mut self.panels.clear_actions) || (open && !self.screen_up) {
            self.input.release_all();
        }
        self.screen_up = open;
    }

    /// A press at window pixels, for the screen that is up. True when a screen took it.
    pub fn click(&mut self, x: f64, y: f64, right: bool) -> bool {
        // pkg-screens: a mounted modal takes the press first.
        let font = self.screens.art.as_ref().map(|a| &a.fonts[3]);
        if !right && font.is_some_and(|f| self.mounted.widget_click(x, y, f)) {
            self.mounted.intents.drain(..).for_each(|i| self.input.push(i));
            return true;
        }
        if !right && self.mounted.click(x, y) {
            return true;
        }
        // pkg-dungeon-arena: a press on the stands' cheer or boo (arenaHud.js shout)
        let shout = self.arena.hit.as_ref().and_then(|h| crate::hosts::arena::draw::stands_press(h, x, y));
        if let (false, Some(dir)) = (right, shout) {
            self.arena_shout(dir);
            return true;
        }
        // pkg-staff draw: a press on the staff layers (flat map, freeze Copy, tags) becomes the staff hosts' request
        if !right && !self.screens.is_open() && self.staff_press(x, y) {
            return true;
        }
        // pkg-staff input: the open POI editor's press (poiEditorHost.js pointerDown)
        if self.staff_pointer(0, x, y, right) {
            return true;
        }
        if self.panel_pointer(|v| PEv::Down { v, x, y, right }, x, y) {
            return true;
        }
        // pkg-dungeon: a click on the corpse window's plaque takes the row under it
        if !right && !self.screens.is_open() && self.windows.corpse.window.click(x, y) {
            return true;
        }
        let taken = self.screens.click(x, y, right, &Ctx::of(&*self.source));
        self.screens_up();
        taken
    }

    /// A mouse button for the game: its bound action.
    pub fn button(&mut self, b: crate::input::Button, down: bool) {
        // pkg-staff input: the body is held while the POI editor is open (poiEditorMount.js frameMotor); releases go on
        if down && self.staff3.poi.on {
            return;
        }
        self.input.button(&self.screens.bindings, b, down);
        // hosts3-social: the party ping's key
        let ping = down && crate::hosts::combat::social::ping_key(&self.screens.bindings.actions(b), b);
        self.combat.feed.social.ping_pressed |= ping;
    }

    /// A press let go, for the screen that is up.
    pub fn release(&mut self, x: f64, y: f64, right: bool) {
        // pkg-staff input: poiEditorHost.js pointerUp
        if self.staff_pointer(2, x, y, right) {
            return;
        }
        if self.panel_pointer(|v| PEv::Up { v, x, y, right }, x, y) {
            return;
        }
        self.screens.release(x, y, right, &Ctx::of(&*self.source));
    }

    /// The pointer moved, for the screen that is up.
    pub fn pointer(&mut self, x: f64, y: f64) {
        self.pointer_at = (x, y);
        // pkg-dungeon: the pointer over the corpse window's plaque lights its row
        self.windows.corpse.window.hover(x, y);
        // pkg-staff draw: a crowd under the pointer opens its list
        self.staff_paint.hover(x, y);
        // pkg-staff input: poiEditorHost.js pointerMove
        if self.staff_pointer(1, x, y, false) {
            return;
        }
        if self.panel_pointer(|v| PEv::Move { v, x, y }, x, y) {
            return;
        }
        self.screens.pointer(x, y, &Ctx::of(&*self.source));
    }

    /// The wheel turned (positive: down), for the screen that is up.
    pub fn wheel(&mut self, dy: f64) {
        // pkg-staff input: the POI editor's eye takes the wheel while it is open
        if !self.screens.is_open()
            && !self.panels.is_open()
            && crate::hosts::staff3::input::wheel(&mut self.staff3.poi, dy)
        {
            return;
        }
        // pkg-screens: the wheel over the pile under the crosshair moves its lit row (quickLoot.js)
        if !self.screens.is_open() && !self.panels.is_open() && self.mounted.pile_wheel(dy) {
            return; // pkg-screens
        } // pkg-screens
        let (x, y) = self.pointer_at;
        // The page kits scroll by pixels; a notch is the browser's 40.
        if self.panel_pointer(|_| PEv::Wheel { dy: dy * 40.0, x, y }, x, y) {
            return;
        }
        self.screens.wheel(dy, &Ctx::of(&*self.source));
    }
}

fn upload(renderer: &mut Renderer, gpu: &Gpu, textures: Vec<TextureData>) {
    for t in textures {
        let emission = t.window.as_deref().or(t.glow.as_deref());
        renderer.add_texture(gpu, t.key, t.width, t.height, &t.rgba, emission);
        // Unmarked, a window mask would glow white; marked, it wears the window style.
        renderer.set_window_texture(t.key, t.window.is_some());
    }
}

/// The sheet a twin's key swaps to: a key-opened sheet (the menu, the pack, the character sheet, the spellbook) gives
/// way to another such sheet's key.
fn swap_twin(up: Option<Screen>, key: Option<Screen>) -> Option<Screen> {
    let sheet = |s: Screen| matches!(s, Screen::Pause | Screen::Inventory | Screen::Sheet | Screen::Spellbook);
    match (up, key) {
        (Some(u), Some(k)) if u != k && sheet(u) && sheet(k) => Some(k),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Button;
    use dfo_intent::{Intent, WorldSource, WorldView};
    use std::sync::{Arc, Mutex};

    /// A source that keeps every tick's intents and walks its eye a metre a tick.
    struct Recorder {
        view: WorldView,
        ticks: Arc<Mutex<Vec<Vec<Intent>>>>,
        /// The place it names on the third tick.
        then: Option<Place>,
        player: Option<dfo_intent::Player>,
    }

    impl WorldSource for Recorder {
        fn tick(&mut self, _dt: f64, intents: &[dfo_intent::Intent]) {
            self.ticks.lock().unwrap().push(intents.to_vec());
            self.view.pose.eye[2] += 1.0;
            if self.ticks.lock().unwrap().len() == 3 {
                self.view.place = self.then.clone();
            }
        }
        fn view(&self) -> &WorldView {
            &self.view
        }
        fn player(&self) -> Option<&dfo_intent::Player> {
            self.player.as_ref()
        }
    }

    type Ticks = Arc<Mutex<Vec<Vec<Intent>>>>;

    /// A client over a [`Recorder`] that starts at `start` and names `then` on its third tick.
    fn client_at(arena2: Option<PathBuf>, start: Option<Place>, then: Option<Place>) -> Option<(Gpu, Client, Ticks)> {
        let gpu = Gpu::headless().map_err(|e| eprintln!("skipped: no GPU ({e:?})")).ok()?;
        let ticks = Arc::new(Mutex::new(Vec::new()));
        let view = WorldView { place: start, ..WorldView::default() };
        let source = Recorder { view, ticks: Arc::clone(&ticks), then, player: Some(crate::offline::sample_player()) };
        let mut c = Client::new(&gpu, dfo_render::OFFSCREEN_FORMAT, Box::new(source), arena2, false, 1.0);
        // These tests drive the classic screens; the Enhanced twins have their own.
        c.skin_override = Some("classic".into());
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
        c.button(crate::input::Button::Key(winit::keyboard::KeyCode::Space), true);
        for _ in 0..8 {
            c.frame(&gpu, 1.0 / 60.0).unwrap();
        }
        let t = ticks.lock().unwrap();
        assert_eq!(t.len(), 2, "8 frames at 60 a second are two 50 ms ticks");
        assert!(t[0].contains(&Intent::Jump) && !t[1].contains(&Intent::Jump));
        assert!(t.iter().all(|i| i.iter().any(|x| matches!(x, Intent::Move(_)))));
    }

    /// The intents of the ticks since `from`.
    fn since(ticks: &Ticks, from: usize) -> Vec<Intent> {
        ticks.lock().unwrap()[from..].concat()
    }

    fn held_forward(intents: &[Intent]) -> bool {
        intents.iter().any(|i| matches!(i, Intent::Move(k) if k.forward))
    }

    #[test]
    fn a_screen_takes_the_input_and_sends_its_requests() {
        use crate::screens::Screen;
        use winit::keyboard::KeyCode as K;
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Some((gpu, mut c, ticks)) = client_at(Some(a), None, None) else { return };
        assert!(c.screens.art.is_some(), "the screens' art loads");
        let (w, h) = (960, 600);
        let target = dfo_ui::gpu::offscreen_target(&gpu, w, h);
        let view = target.create_view(&Default::default());
        c.key(K::KeyW, true, false);
        c.frame(&gpu, TICK).unwrap();
        assert!(held_forward(&since(&ticks, 0)), "no screen: W walks");
        // F6 opens the inventory; the held W lets go and keys go to the screen, not the game.
        assert!(c.key(K::F6, true, false) && c.screens.shown() == Some(Screen::Inventory));
        assert!(c.key(K::Space, true, false), "the screen takes it");
        let n = ticks.lock().unwrap().len();
        c.frame(&gpu, TICK).unwrap();
        let t = since(&ticks, n);
        assert!(!held_forward(&t) && !t.contains(&Intent::Jump), "{t:?}");
        // A press on the bag's first item (the dagger: the sword is worn) in Equip mode asks to wear it (window
        // pixels at 3x the native frame).
        c.draw(&gpu, &view, w, h);
        assert!(c.click((163.0 + 29.0) * 3.0, (48.0 + 10.0) * 3.0, false));
        let n = ticks.lock().unwrap().len();
        c.frame(&gpu, TICK).unwrap();
        assert!(since(&ticks, n).contains(&Intent::Equip { item: 2 }));
        // F6 again closes it; the game has its keys back.
        assert!(c.key(K::F6, true, false) && !c.screens.is_open());
        assert!(!c.key(K::Space, true, false));
        // Backspace opens the spellbook; Enter readies the selected spell and closes it.
        c.key(K::Backspace, true, false);
        assert_eq!(c.screens.shown(), Some(Screen::Spellbook));
        c.key(K::Enter, true, false);
        let n = ticks.lock().unwrap().len();
        c.frame(&gpu, TICK).unwrap();
        assert!(since(&ticks, n).contains(&Intent::ReadySpell { spell: 0 }) && !c.screens.is_open());
        // Escape opens the pause window; it closes on Escape's next release, as in the JS.
        c.key(K::Escape, true, false);
        c.key(K::Escape, false, false);
        assert_eq!(c.screens.shown(), Some(Screen::Pause), "the opening press's release keeps it");
        c.key(K::Escape, true, false);
        assert!(c.screens.is_open());
        c.key(K::Escape, false, false);
        assert!(!c.screens.is_open());
        // The start menu's Exit quits.
        c.screens.open(Screen::Menu, &Ctx::of(&*c.source));
        c.draw(&gpu, &view, w, h);
        c.click((125.0 + 20.0) * 3.0, (145.0 + 7.0) * 3.0, false);
        assert!(c.screens.quit);
    }

    #[test]
    fn a_talk_opens_when_the_source_says_and_a_book_when_one_is_read() {
        use crate::screens::Screen;
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Some(gpu) = Gpu::headless().ok() else { return };
        let source = crate::offline::OfflineViewer::new(None, None);
        let mut c = Client::new(&gpu, dfo_render::OFFSCREEN_FORMAT, Box::new(source), Some(a), false, 1.0);
        c.skin_override = Some("classic".into());
        c.frame(&gpu, 0.0).unwrap();
        c.key(winit::keyboard::KeyCode::KeyE, true, false);
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(c.screens.shown(), Some(Screen::Talk), "Interact: the viewer opens a talk");
        c.key(winit::keyboard::KeyCode::Digit2, true, false);
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(c.screens.shown(), Some(Screen::Talk), "the answer's reply");
        c.key(winit::keyboard::KeyCode::Escape, true, false);
        c.frame(&gpu, TICK).unwrap();
        assert!(!c.screens.is_open() && c.source.player().unwrap().talk.is_none(), "goodbye");
        c.input.push(Intent::UseItem { item: crate::offline::BOOK_ITEM });
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(c.screens.shown(), Some(Screen::Book));
    }

    #[test]
    fn under_the_enhanced_skins_the_screens_are_their_twins() {
        use crate::panels::PanelId;
        use winit::keyboard::KeyCode as K;
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Some(gpu) = Gpu::headless().ok() else { return };
        let source = crate::offline::OfflineViewer::new(None, None);
        let mut c = Client::new(&gpu, dfo_render::OFFSCREEN_FORMAT, Box::new(source), Some(a), false, 1.0);
        c.skin_override = Some("enhanced".into());
        c.frame(&gpu, 0.0).unwrap();
        // The Inventory key opens the classic pack, which hands over to the enhanced one.
        c.key(K::F6, true, false);
        assert_eq!((c.screens.shown(), c.panels.shown()), (None, Some(PanelId::Enhanced)));
        c.key(K::F6, true, false);
        assert!(!c.covered(), "the pack's own key closes the twin");
        c.key(K::F6, true, false);
        c.key(K::F5, true, false);
        assert_eq!(c.panels.twin(), Some(Screen::Sheet), "the sheet's key opens the sheet in the pack's place");
        c.key(K::Escape, true, false);
        assert!(!c.covered(), "Escape closes the twin");
        // A talk the world opens is the enhanced talk until the world ends it; it does not open twice.
        c.key(K::KeyE, true, false);
        c.frame(&gpu, TICK).unwrap();
        c.frame(&gpu, TICK).unwrap();
        assert_eq!((c.screens.shown(), c.panels.twin_world()), (None, Some(Screen::Talk)));
        c.key(K::Escape, true, false);
        c.frame(&gpu, TICK).unwrap();
        assert!(c.source.player().unwrap().talk.is_none() && !c.covered(), "Escape says goodbye");
        // The classic skin keeps the classic pack.
        c.skin_override = Some("classic".into());
        c.key(K::F6, true, false);
        assert_eq!((c.screens.shown(), c.panels.shown()), (Some(Screen::Inventory), None));
    }

    #[test]
    fn the_worlds_screens_open_as_it_says_and_send_their_requests() {
        use crate::screens::Screen;
        use dfo_intent::{GuildAsk, LevelAsk, ShopAsk, TradeAsk};
        use winit::keyboard::KeyCode as K;
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Some(gpu) = Gpu::headless().ok() else { return };
        let source = crate::offline::OfflineViewer::new(None, None);
        let mut c = Client::new(&gpu, dfo_render::OFFSCREEN_FORMAT, Box::new(source), Some(a), false, 1.0);
        c.skin_override = Some("classic".into());
        let (w, h) = (960, 600);
        let target = dfo_ui::gpu::offscreen_target(&gpu, w, h);
        let view = target.create_view(&Default::default());
        let player = |c: &Client| c.source.player().unwrap().clone();
        c.frame(&gpu, 0.0).unwrap();
        // Activate: the viewer's shopkeeper; the popup opens, its service opens the trade over it.
        c.button(Button::Mouse(winit::event::MouseButton::Left), true);
        c.button(Button::Mouse(winit::event::MouseButton::Left), false);
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(c.screens.shown(), Some(Screen::Merchant));
        c.draw(&gpu, &view, w, h);
        // The service row (MERCHANT_PANEL + MERCHANT_SERVICE), at 3x.
        assert!(c.click((95.0 + 5.0 + 10.0) * 3.0, (79.0 + 14.0 + 3.0) * 3.0, false));
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(c.screens.shown(), Some(Screen::Trade), "{:?}", player(&c).trade);
        c.draw(&gpu, &view, w, h);
        // The pack's first cell stages the dagger; the price is the viewer's; Enter asks, Y confirms.
        c.click((163.0 + 29.0) * 3.0, (48.0 + 10.0) * 3.0, false);
        c.frame(&gpu, TICK).unwrap();
        let t = player(&c).trade.unwrap();
        assert_eq!((t.remote.len(), t.cost), (1, 25), "staged and priced by the world");
        let gold = player(&c).gold;
        c.key(K::Enter, true, false);
        c.key(K::KeyY, true, false);
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(player(&c).gold, gold + 25);
        // Escape leaves the trade (the world ends it) and the popup is back; its Exit ends the shop.
        c.key(K::Escape, true, false);
        c.frame(&gpu, TICK).unwrap();
        c.frame(&gpu, TICK).unwrap();
        assert!(player(&c).trade.is_none());
        assert_eq!(c.screens.shown(), Some(Screen::Merchant));
        c.input.push(Intent::Shop(ShopAsk::Exit));
        c.frame(&gpu, TICK).unwrap();
        assert!(!c.screens.is_open());
        // Rest: the level-30 question comes first, then the rollout; a raise moves the pool and clicks.
        c.key(K::KeyR, true, false);
        c.key(K::KeyR, false, false);
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(c.screens.shown(), Some(Screen::Prompt));
        c.key(K::KeyY, true, false);
        c.frame(&gpu, TICK).unwrap();
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(c.screens.shown(), Some(Screen::LevelUp));
        c.input.push(Intent::LevelUp(LevelAsk::Raise(0)));
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(player(&c).level_up.unwrap().pool, 2);
        // F: the guild window; renaming a rank asks for the name in a field.
        c.input.push(Intent::LevelUp(LevelAsk::Ascend));
        c.frame(&gpu, TICK).unwrap();
        assert!(!c.screens.is_open());
        assert!(c.key(K::KeyF, true, false) && c.screens.shown() == Some(Screen::Guild));
        c.input.push(Intent::Guild(GuildAsk::RenameRank { rank: 1, name: "Keeper".into() }));
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(player(&c).guild.unwrap().rank_names[1], "Keeper");
        let _ = TradeAsk::Close;
    }

    #[test]
    fn controls_rebind_a_key_and_settings_step_a_value() {
        use crate::screens::Screen;
        use winit::keyboard::KeyCode as K;
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Some(gpu) = Gpu::headless().ok() else { return };
        let source = crate::offline::OfflineViewer::new(None, None);
        let mut c = Client::new(&gpu, dfo_render::OFFSCREEN_FORMAT, Box::new(source), Some(a), false, 1.0);
        c.skin_override = Some("classic".into());
        let (w, h) = (960, 600);
        let target = dfo_ui::gpu::offscreen_target(&gpu, w, h);
        let view = target.create_view(&Default::default());
        c.frame(&gpu, 0.0).unwrap();
        assert!(c.screens.open(Screen::Controls, &Ctx::of(&*c.source)));
        c.draw(&gpu, &view, w, h);
        // The grid's first button (MoveForwards), then K: forward is on K.
        let b = &dfo_ui::controls::grid_buttons()[0];
        assert_eq!(b.action, "MoveForwards");
        c.click((b.x + 5.0) * 3.0, (b.y + 3.0) * 3.0, false);
        c.key(K::KeyK, true, false);
        c.key(K::Escape, true, false);
        assert_eq!(c.screens.shown(), Some(Screen::Pause), "Close goes back to the pause window");
        assert_eq!(c.screens.bindings.actions(Button::Key(K::KeyK)), ["MoveForwards"]);
        c.key(K::Escape, false, false);
        // F12: the settings; Down selects the first row, Right steps it.
        c.key(K::Escape, true, false);
        c.key(K::Escape, false, false);
        assert!(!c.screens.is_open());
        assert!(c.key(K::F12, true, false) && c.screens.shown() == Some(Screen::Settings));
        let before = c.screens.store.get("Video/FieldOfView", "65").to_string();
        c.key(K::ArrowDown, true, false);
        c.key(K::ArrowDown, true, false);
        c.key(K::ArrowRight, true, false);
        assert_ne!(c.screens.store.get("Video/FieldOfView", "65"), before, "the second row, the field of view");
    }

    #[test]
    fn a_talk_the_world_opens_stops_the_walk_and_opens_again_after_goodbye() {
        use crate::screens::Screen;
        use winit::keyboard::KeyCode as K;
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Some(gpu) = Gpu::headless().ok() else { return };
        let source = crate::offline::OfflineViewer::new(None, None);
        let mut c = Client::new(&gpu, dfo_render::OFFSCREEN_FORMAT, Box::new(source), Some(a), false, 1.0);
        c.skin_override = Some("classic".into());
        c.frame(&gpu, 0.0).unwrap();
        let z0 = c.source.view().pose.eye[2];
        // W held, then E: the talk opens from the world's view, not from a key, and the walk stops.
        c.key(K::KeyW, true, false);
        c.key(K::KeyE, true, false);
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(c.screens.shown(), Some(Screen::Talk));
        c.key(K::KeyW, false, false);
        c.key(K::KeyE, false, false);
        c.frame(&gpu, TICK).unwrap();
        let z1 = c.source.view().pose.eye[2];
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(c.source.view().pose.eye[2], z1, "no walking behind the talk");
        assert!(z1 > z0);
        c.key(K::Escape, true, false);
        c.key(K::Escape, false, false);
        c.frame(&gpu, TICK).unwrap();
        assert!(!c.screens.is_open());
        // The same greeting opens again on the next E.
        c.key(K::KeyE, true, false);
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(c.screens.shown(), Some(Screen::Talk), "talk again");
        // A talk that ends under another screen is forgotten: the same one opens next time.
        c.key(K::KeyE, false, false);
        c.screens.open(Screen::Inventory, &Ctx::of(&*c.source));
        c.input.push(Intent::Goodbye);
        c.frame(&gpu, TICK).unwrap();
        c.key(K::F6, true, false);
        c.key(K::F6, false, false);
        assert!(!c.screens.is_open());
        c.key(K::KeyE, true, false);
        c.frame(&gpu, TICK).unwrap();
        assert_eq!(c.screens.shown(), Some(Screen::Talk), "the same greeting after a talk ended under the inventory");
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

    #[test]
    fn the_dfo_windows_open_on_their_keys_over_the_game() {
        use crate::panels::{samples, PanelId};
        use winit::keyboard::KeyCode as K;
        let Some(a) = dfo_assets::arena2_path() else { return };
        let Some((gpu, mut c, ticks)) = client_at(Some(a), None, None) else { return };
        c.frame(&gpu, 0.0).unwrap();
        c.panels.feed.social = Some(Box::new(samples::social_a::Hub));
        // F with no player in sight: the social panel, not the guild window; the game does not see the press.
        assert!(c.key(K::KeyF, true, false));
        assert_eq!((c.panels.shown(), c.screens.shown()), (Some(PanelId::Social), None));
        assert!(c.covered());
        // While it is up the window takes the keys: W does not walk.
        c.key(K::KeyW, true, false);
        c.frame(&gpu, TICK).unwrap();
        assert!(!ticks.lock().unwrap().iter().any(|t| held_forward(t)), "no walk");
        c.key(K::KeyW, false, false);
    }

    #[test]
    fn a_pads_keys_walk_and_open_as_the_keyboards_do() {
        use dfo_ui_systems::input::InputRequest as R;
        let Some((gpu, mut c, ticks)) = client() else { return };
        c.pad_requests(vec![R::KeyDown("KeyW".into())]);
        c.frame(&gpu, TICK).unwrap();
        assert!(held_forward(ticks.lock().unwrap().last().unwrap()), "the pad's W walks");
        c.pad_requests(vec![R::KeyUp("KeyW".into()), R::Attack { dx: 0.0, dy: 1.0, held: true, repeat: true }]);
        c.frame(&gpu, TICK).unwrap();
        let t = ticks.lock().unwrap().last().unwrap().clone();
        assert!(!held_forward(&t) && !t.contains(&Intent::Attack), "let go; a held swing's repeat is no new attack");
    }
}
