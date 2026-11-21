//! The exterior's scene hosts (src/scenes/world.js `frame`'s outdoor half), stepped once a frame after the world
//! frame's own hosts and in world.js's order: the bounty boards' tick (bountyHost.js), the
//! soundscape (soundscapeHost.js), the snowfall (snowfallHost.js), then
//! the New Era (newEraHost.js), then the jungle's air (jungleHost.js), the wildlife (ambientLifeHost.js) and the aurora
//! (auroraHost.js).
//!
//! Each host reads a [`HostFrame`] and writes into a [`HostOut`]: the sounds go on the client's cue bus, the lines
//! to the HUD's message stack and the requests to the input's tick. Nothing here decides an outcome: every rule a
//! host wraps is its crate's, named beside it.

pub mod ambient;
pub mod aurora;
pub mod bounty;
pub mod jungle;
pub mod new_era;
pub mod snowfall;
pub mod soundscape;

use dfo_audio::cues::Cue;
use dfo_intent::{Intent, WorldView};

use dfo_hosts::land::jungle::Where;
use dfo_terrain::sampler::TERRAIN_SIZE;

use crate::places::Loaded;
use crate::store::Store;

/// What a host reads of the client's frame.
pub struct HostFrame<'a> {
    /// The frame's step (s), already capped.
    pub dt: f64,
    /// The shared clock (ms since the epoch): a live event's show runs on it.
    pub wall_ms: f64,
    pub view: &'a WorldView,
    /// The camera's eye and its forward (scene metres).
    pub eye: [f64; 3],
    pub fwd: [f64; 3],
    /// The place stands on its ground outdoors (an exterior, not a dungeon, a building or a lone block).
    pub outside: bool,
    /// The place drawn now (None while it loads).
    pub loaded: Option<&'a Loaded>,
    /// The sea's top under the place's water sheets, if any.
    pub sea: Option<f32>,
    /// An Enhanced skin is worn.
    pub enhanced: bool,
    /// The port's own sounds are on (src/systems/enhancedSounds.js enhancedSoundsOn).
    pub own_sounds: bool,
    /// A screen or window holds the game (the JS's gamePaused for the sounds).
    pub paused: bool,
    /// The fog's colour the world frame lit with.
    pub fog: [f64; 3],
    /// The player's settings (the hosts' switches).
    pub store: &'a Store,
}

impl HostFrame<'_> {
    /// The drawn ground's height at scene (x, z), None off the ground held.
    pub fn ground_at(&self, x: f64, z: f64) -> Option<f64> {
        self.loaded.and_then(|l| l.ground.as_ref()).and_then(|g| g.height_at(x, z))
    }

    /// Scene (x, z) as its map pixel and the point in that pixel's own metres, None with no ground.
    pub fn where_at(&self, x: f64, z: f64) -> Option<Where> {
        let g = self.loaded.and_then(|l| l.ground.as_ref())?;
        let ((px, py), (tx, ty)) = (g.pixel_at([x as f32, 0.0, z as f32]), g.origin());
        let (cx, cz) = ((px - tx) as f64 * TERRAIN_SIZE, -(py - ty) as f64 * TERRAIN_SIZE);
        Some(Where { px, py, lx: x - cx, lz: z - cz })
    }

    /// A switch in the settings ("true"/"false"), `default` when never set.
    pub fn pref(&self, key: &str, default: bool) -> bool {
        self.store.get(key, if default { "true" } else { "false" }).eq_ignore_ascii_case("true")
    }
}

/// What the hosts hand back this frame.
#[derive(Debug, Default)]
pub struct HostOut {
    pub cues: Vec<Cue>,
    /// Lines for the HUD's message stack, in the order said.
    pub says: Vec<String>,
    pub intents: Vec<Intent>,
    /// The camera's shaker's strongest kick this frame (0 none).
    pub shake: f64,
    /// The jungle's fog colour and haze uniforms (dfo-render haze_pass draws the sky's half).
    pub haze: Option<dfo_hosts::land::jungle::HazeOut>,
    /// The creatures' instances and how many are solid (dfo-render creature_pass).
    pub creatures: (Vec<[f32; dfo_hosts::ambient::AL_INSTANCE_FLOATS]>, usize),
    /// The aurora's draw (dfo-render aurora_pass).
    pub aurora: Option<dfo_hosts::land::aurora::AuroraDraw>,
    // pkg-worldhosts-passes
    /// The New Era's show for dfo-render's pass (newEraHost.js draw).
    pub new_era: Option<dfo_render::new_era_pass::NewEraShow>,
    /// The bounty's pack asked of the dungeon stood in (bountyHost.js standDungeonPack): its mobile type and count.
    pub dungeon_pack: Option<(u32, u32)>,
    // pkg-worldhosts-interior: the people lane
    /// The room's people standing this frame (held: no people pass draws them yet).
    pub room_people: Vec<crate::hosts::interior::doors::RoomPerson>,
    /// The ambient the aurora lends the land (auroraHost.js light, withAuroraLight).
    pub aurora_light: Option<[f64; 3]>,
    /// The snow's tiers for dfo-render's snow surface pass (snowfallHost.js draw).
    pub snow: Vec<dfo_render::snow_surface::SnowTier>,
    /// Made sounds to register with the engine: (key, mono samples, rate) (newEraHost.js keyOf, registerSamples).
    pub made: Vec<(String, Vec<f32>, f64)>,
    /// The New Era's white canvas (newEraHost.js paint).
    pub new_era_canvas: Option<dfo_render::new_era_canvas::CanvasState>,
}

/// The exterior's hosts, each made at the client's start.
#[derive(Default)]
pub struct ExteriorHosts {
    pub bounty: bounty::BountyHost,
    pub soundscape: soundscape::SoundscapeHost,
    pub snowfall: snowfall::SnowfallHost,
    pub new_era: new_era::NewEraHost,
    pub jungle: jungle::JungleHost,
    pub ambient: ambient::AmbientHost,
    pub aurora: aurora::AuroraHost,
}

impl ExteriorHosts {
    pub fn new() -> ExteriorHosts {
        ExteriorHosts::default()
    }

    /// The hosts' frame, in world.js's order.
    pub fn step(&mut self, f: &HostFrame) -> HostOut {
        let mut out = HostOut::default();
        self.bounty.tick(f, &mut out);
        let bay = self.bounty.bay.as_ref().and_then(Option::as_ref);
        self.soundscape.frame(f, bay, &mut out);
        self.snowfall.frame(f);
        // pkg-worldhosts-passes
        self.snowfall.stand(f, &mut out);
        self.new_era.frame(f, &mut out);
        self.jungle.frame(f, &mut out);
        self.ambient.frame(f, &mut out);
        self.aurora.frame(f, &mut out);
        out
    }

    /// `--scene <name>`: the offline viewer's sample of what a host shows (the relay's word online).
    pub fn stage(&mut self, name: &str, wall_ms: f64) {
        if name == "newera" {
            self.new_era.set(Some(wall_ms), true);
        }
        if name == "aurora" {
            self.aurora.door = Some(dfo_hosts::land::aurora::Door::Fixed(1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_audio::cues::Clip;

    static STORE: std::sync::LazyLock<Store> = std::sync::LazyLock::new(Store::default);

    fn frame<'a>(view: &'a WorldView, dt: f64, wall_ms: f64, outside: bool) -> HostFrame<'a> {
        HostFrame {
            dt,
            wall_ms,
            view,
            eye: [0.0, 1.7, 0.0],
            fwd: [0.0, 0.0, 1.0],
            outside,
            loaded: None,
            sea: None,
            enhanced: true,
            own_sounds: true,
            paused: false,
            fog: [0.5, 0.55, 0.6],
            store: &STORE,
        }
    }

    #[test]
    fn the_soundscape_sounds_outdoors_and_falls_silent_inside() {
        let view = WorldView { weather: "rain".into(), minute: 60, climate: Some(231), ..WorldView::default() };
        let mut hosts = ExteriorHosts::new();
        let mut heard = 0;
        for _ in 0..200 {
            heard += hosts.step(&frame(&view, 0.05, 0.0, true)).cues.len();
        }
        assert!(heard > 0, "the land's air answers cues outdoors");
        let inside = hosts.step(&frame(&view, 0.05, 0.0, false));
        assert!(!inside.cues.is_empty(), "the first modal frame posts the drivers' stop");
        assert!(hosts.step(&frame(&view, 0.05, 0.0, false)).cues.is_empty(), "and only once");
    }

    #[test]
    fn the_new_era_says_its_lines_and_booms_on_time() {
        let view = WorldView::default();
        let mut hosts = ExteriorHosts::new();
        hosts.stage("newera", 0.0);
        let first = hosts.step(&frame(&view, 0.05, 50.0, false));
        assert_eq!(first.says, vec![new_era::NEWERA_LINES[0].to_owned()]);
        assert!(first
            .cues
            .iter()
            .any(|c| matches!(c, Cue::OneShot { clip: Clip::Key(k), .. } if k == "newera:rumble")));
        // walk the show to its first boom: the storm's thunder (STORM_THUNDER) comes from the bomb's way
        let mut thunder = false;
        let mut t = 50.0;
        while t < 40_000.0 {
            t += 50.0;
            let out = hosts.step(&frame(&view, 0.05, t, false));
            thunder |= out.cues.iter().any(|c| matches!(c, Cue::Play3d { clip: Clip::Index(349), .. }));
        }
        assert!(thunder);
        // the word gone: the weight fades and the show stops sounding
        hosts.new_era.set(None, true);
        for _ in 0..80 {
            hosts.step(&frame(&view, 0.05, t, false));
        }
        assert!(hosts.step(&frame(&view, 0.05, t, false)).cues.is_empty());
    }

    #[test]
    fn the_hubs_live_word_starts_the_new_era_once_and_another_kind_ends_it() {
        let view = WorldView::default();
        let mut hosts = ExteriorHosts::new();
        let word = serde_json::json!({ "kind": "newera", "at": 0.0 });
        hosts.new_era.hear(&word);
        assert_eq!(hosts.step(&frame(&view, 0.05, 50.0, false)).says, vec![new_era::NEWERA_LINES[0].to_owned()]);
        hosts.new_era.hear(&word);
        assert!(hosts.step(&frame(&view, 0.05, 100.0, false)).says.is_empty(), "the same word is not said again");
        hosts.new_era.hear(&serde_json::json!({ "kind": "rocket", "at": 5.0 }));
        for _ in 0..80 {
            hosts.step(&frame(&view, 0.05, 200.0, false));
        }
        assert!(hosts.step(&frame(&view, 0.05, 200.0, false)).cues.is_empty(), "another event ends the show");
    }

    #[test]
    fn the_snowfall_reads_the_weather_and_the_desert() {
        let mut hosts = ExteriorHosts::new();
        let view = WorldView { weather: "snow".into(), climate: Some(231), ..WorldView::default() };
        hosts.step(&frame(&view, 0.05, 0.0, true));
        let f = hosts.snowfall.frame.unwrap();
        assert!(f.enabled && f.snowing && f.player_shown && !f.desert);
        let desert = WorldView { climate: Some(224), ..WorldView::default() };
        hosts.step(&frame(&desert, 0.05, 0.0, false));
        assert!(hosts.snowfall.frame.unwrap().desert && !hosts.snowfall.frame.unwrap().snowing);
        assert_eq!(hosts.snowfall.resets, 1, "out to in resets the snowpack once");
    }

    #[test]
    fn the_bounty_clock_counts_days_as_the_minute_wraps() {
        let mut b = bounty::BountyHost::default();
        assert_eq!(b.now(1430.0), 1430.0);
        assert_eq!(b.now(5.0), 1445.0);
        let view = WorldView::default();
        let mut out = HostOut::default();
        b.tick(&frame(&view, 1.0, 0.0, true), &mut out);
        assert!(out.says.is_empty(), "an empty ledger lapses nothing");
    }

    #[test]
    fn the_wildlife_casts_outdoors_by_day_and_clears_inside() {
        let view = WorldView { weather: "sunny".into(), minute: 12 * 60, climate: Some(231), ..WorldView::default() };
        let mut hosts = ExteriorHosts::new();
        for _ in 0..20 {
            hosts.step(&frame(&view, 0.05, 0.0, true));
        }
        assert_ne!(hosts.ambient.cast, dfo_hosts::ambient::NO_CAST, "a sunny noon outdoors casts creatures");
        hosts.step(&frame(&view, 0.05, 0.0, false));
        assert_eq!(hosts.ambient.life.live(), 0, "indoors nothing stands");
    }

    #[test]
    fn the_jungle_is_deep_inside_bantha_and_absent_far_from_it() {
        use dfo_hosts::land::jungle::Where;
        let mut j = jungle::JungleHost::default();
        let inside = (0..500)
            .flat_map(|y| (0..1000).map(move |x| (x, y)))
            .find(|&(x, y)| dfo_terrain::jungle::bantha::bantha_area_has(x, y))
            .expect("Bantha has pixels");
        let at = |(px, py): (i32, i32)| Where { px, py, lx: 400.0, lz: 400.0 };
        assert!(j.depth(at(inside)).is_some(), "a Bantha pixel has a depth");
        assert_eq!(j.depth(at((5, 5))), None, "the Bay's far corner has none");
    }

    #[test]
    fn the_aurora_door_draws_the_dome_outdoors_only() {
        let view = WorldView::default();
        let mut hosts = ExteriorHosts::new();
        hosts.stage("aurora", 0.0);
        let mut drawn = None;
        for k in 0..400 {
            drawn = hosts.step(&frame(&view, 0.05, k as f64 * 50.0, true)).aurora;
        }
        assert!(drawn.is_some_and(|d| d.weight > 0.9), "a fixed door eases to its full weight");
        assert!(hosts.step(&frame(&view, 0.05, 20_050.0, false)).aurora.is_none(), "no sky indoors");
    }
}
