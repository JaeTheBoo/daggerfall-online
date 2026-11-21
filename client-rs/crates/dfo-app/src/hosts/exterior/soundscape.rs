//! The soundscape host (src/scenes/soundscapeHost.js `createSoundscapeHost`): once an exterior frame it asks its dear
//! questions on their own clock (dfo-hosts `sea::sound::Soundscape::due`), then hands the deck's air (dfo-audio
//! `scape::SeaAir`) or the land's (`scape::WorldAir`) their frame, and posts the cues they answer. Off the street,
//! or with the port's own sounds off, both fall silent (`stopAll`).
//!
//! Not asked yet: Come Sail Away's port and boat (no boat host stands in the app, so I am never aboard), the town's
//! smithy and tavern doors (the loaded town keeps no door list), the wind drive's strength (the default air), and the
//! made beds (`ensure` answers false: the app's engine registers no made bed, so surf, lap, marsh and the town's
//! murmur stay unheard while the wild's and the weather's clips play).

use dfo_audio::cues::Cue;
use dfo_audio::made::Mulberry32;
use dfo_audio::scape::{SeaAir, WorldAir};
use dfo_hosts::sea::sound::{shore_edge, Asked, ScapeFrame, ScapeIn, Soundscape};

use super::{HostFrame, HostOut};

/// src/scenes/soundscapeHost.js's state: the host half, the two drivers and their dice.
pub struct SoundscapeHost {
    host: Soundscape,
    asked: Asked,
    sea: SeaAir,
    world: WorldAir,
    dice: Mulberry32,
    /// A driver has sounded since the last stop (so a stop is posted once).
    live: bool,
}

impl Default for SoundscapeHost {
    fn default() -> Self {
        SoundscapeHost {
            host: Soundscape::default(),
            asked: Asked::default(),
            sea: SeaAir::new(),
            world: WorldAir::default(),
            dice: Mulberry32::new(0x50_5d_5c_a9),
            live: false,
        }
    }
}

impl SoundscapeHost {
    /// `stop`: every modal frame, nothing left looping.
    fn stop(&mut self, out: &mut HostOut) {
        self.host.stop();
        if std::mem::take(&mut self.live) {
            out.cues.extend(self.sea.stop());
            out.cues.extend(self.world.stop());
        }
    }

    /// The dear questions (`ask`): the shore's edge off the sea's depth under the water sheets, the town's blocks.
    fn ask(&mut self, f: &HostFrame) {
        let column = |x: f64, z: f64| {
            let top = f64::from(f.sea?);
            let floor = f.ground_at(x, z)?;
            Some((top - floor, top))
        };
        self.asked.shore = f.sea.and_then(|_| shore_edge(f.eye, column)).map(|(d, dir, at)| (d, Some(dir), Some(at)));
        let town = f.loaded.and_then(|l| l.town.as_ref());
        self.asked.town_blocks = town.map_or(1.0, |t| (t.width * t.height).max(1) as f64);
        // shortcut: no sea pixel test stands in the app; the land near and the port are only heard aboard, and no deck
        // stands yet. Ask them here once a boat host feeds the frame.
        self.asked.land = false;
        self.asked.port = false;
        self.asked.smithies.clear();
        self.asked.taverns.clear();
    }

    /// `frame(dt, f)`: the exterior frame's sounds.
    pub fn frame(&mut self, f: &HostFrame, out: &mut HostOut) {
        if !f.outside || !f.own_sounds || !f.eye.iter().all(|v| v.is_finite()) {
            self.stop(out);
            return;
        }
        if self.host.due(f.dt, f.eye) {
            self.ask(f);
        }
        let v = f.view;
        let input = ScapeIn {
            ear: f.eye,
            fwd: f.fwd,
            wind: None,
            weather: &v.weather,
            minute: f64::from(v.minute),
            climate: v.climate.map_or(0, i32::from),
            winter: v.winter.unwrap_or(v.season == 3),
            paused: f.paused,
            boat: None,
            helm_way: None,
            bow: None,
            aboard: false,
            fight: false,
            in_town: f.loaded.is_some_and(|l| l.town.is_some()),
        };
        let mut ensure = |_: &str| false;
        let cues: Vec<Cue> = match self.host.frame(f.dt, &input, &self.asked, false) {
            ScapeFrame::Sea(s) => {
                let mut c = self.world.stop();
                c.extend(self.sea.frame(f.dt, &s, &mut ensure, &mut self.dice));
                c
            }
            ScapeFrame::World(w) => {
                let mut c = self.sea.stop();
                c.extend(self.world.frame(f.dt, &w, &mut ensure, &mut self.dice));
                c
            }
        };
        self.live = true;
        out.cues.extend(cues);
    }
}
