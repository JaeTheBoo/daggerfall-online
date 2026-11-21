//! The exterior's scene hosts (src/scenes/world.js `frame`'s outdoor half), stepped once a frame after the world
//! frame's own hosts and in world.js's order: the bounty boards' tick (bountyHost.js), the
//! soundscape (soundscapeHost.js), the snowfall (snowfallHost.js), then
//! the New Era (newEraHost.js).
//!
//! Each host reads a [`HostFrame`] and writes into a [`HostOut`]: the sounds go on the client's cue bus, the lines
//! to the HUD's message stack and the requests to the input's tick. Nothing here decides an outcome: every rule a
//! host wraps is its crate's, named beside it.

pub mod bounty;
pub mod new_era;
pub mod snowfall;
pub mod soundscape;

use dfo_audio::cues::Cue;
use dfo_intent::{Intent, WorldView};

use crate::places::Loaded;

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
}

impl HostFrame<'_> {
    /// The drawn ground's height at scene (x, z), None off the ground held.
    pub fn ground_at(&self, x: f64, z: f64) -> Option<f64> {
        self.loaded.and_then(|l| l.ground.as_ref()).and_then(|g| g.height_at(x, z))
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
}

/// The exterior's hosts, each made at the client's start.
#[derive(Default)]
pub struct ExteriorHosts {
    pub bounty: bounty::BountyHost,
    pub soundscape: soundscape::SoundscapeHost,
    pub snowfall: snowfall::SnowfallHost,
    pub new_era: new_era::NewEraHost,
}

impl ExteriorHosts {
    pub fn new() -> ExteriorHosts {
        ExteriorHosts::default()
    }

    /// The hosts' frame, in world.js's order.
    pub fn step(&mut self, f: &HostFrame) -> HostOut {
        let mut out = HostOut::default();
        self.bounty.tick(f, &mut out);
        self.soundscape.frame(f, &mut out);
        self.snowfall.frame(f);
        self.new_era.frame(f, &mut out);
        out
    }

    /// `--scene <name>`: the offline viewer's sample of what a host shows (the relay's word online).
    pub fn stage(&mut self, name: &str, wall_ms: f64) {
        if name == "newera" {
            self.new_era.set(Some(wall_ms), true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_audio::cues::Clip;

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
}
