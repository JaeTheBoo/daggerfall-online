//! The New Era host (src/scenes/newEraHost.js `createNewEraHost`): the hub's live event word walked into a weight
//! (dfo-scene `events::Weight`), the line a watcher is owed, the show's sounds and kicks (dfo-hosts
//! `foes::new_era::NewEraEar::hear`) and the engines' bed while the gunship flies.
//!
//! Not drawn: the burning sky, the gunship, the bombs, the clouds, the ground's cracks and the white canvas need the
//! New Era pass (src/render/newEraPass.js) and the canvas (src/ui/newEraCanvas.js), which dfo-render and the HUD do not
//! hold. The made sounds (dfo-hosts NEWERA_SOUND_KEYS) are posted by key; the app's engine has not registered them, so
//! only the game's own clips (the horse, the storm) are heard. The deep voice is said as its caption's words.

use dfo_audio::cues::{Clip as AClip, Cue, Opts3d};
use dfo_audio::made::Mulberry32;
use dfo_hosts::foes::new_era::NEWERA_EAR_M;
use dfo_hosts::foes::new_era::{engine_bed_volume, Clip, Heard, NewEraEar, NEWERA_ENGINE_BED, NEWERA_MAX_DISTANCE};
use dfo_scene::events::newera::{
    create_new_era, new_era_cue, new_era_drops, new_era_phase, new_era_plane, new_era_shards, Drop, Shard, NEWERA_CUES,
};
use dfo_scene::events::Weight;

use super::{HostFrame, HostOut};

/// src/world/newEraEvent.js NEWERA_LINES: each cue's words, by NEWERA_CUES's order.
pub const NEWERA_LINES: [&str; 7] = [
    "The ground rumbles. The world shakes.",
    "A giant AC-130 with a horse head flies into view!",
    "It drops atomic bombs.",
    "The ground cracks. The sky cracks.",
    "The layers peel away. Under them is a blank white canvas.",
    "IT IS DONE. WE BEGIN A NEW ERA.",
    "The world comes back. A new era begins.",
];
/// src/world/newEraEvent.js NEWERA_VOICE's words.
pub const NEWERA_VOICE_LINES: [&str; 2] = ["IT IS DONE.", "WE BEGIN A NEW ERA."];

pub struct NewEraHost {
    era: Weight,
    ear: NewEraEar,
    show_at: Option<f64>,
    drops: Vec<Drop>,
    shards: Vec<Shard>,
    bed_on: bool,
    /// The show's dice for the cracks' bearings and the pitches (the JS's Math.random).
    dice: Mulberry32,
    /// The hub's last live word heard (dfo-net SceneBook::live), so a word is set once.
    heard: serde_json::Value,
}

impl Default for NewEraHost {
    fn default() -> Self {
        NewEraHost {
            era: create_new_era(),
            ear: NewEraEar::default(),
            show_at: None,
            drops: Vec::new(),
            shards: Vec::new(),
            bed_on: false,
            dice: Mulberry32::new(0x6e_65_77_61),
            heard: serde_json::Value::Null,
        }
    }
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let l = v[0].hypot(v[1]).hypot(v[2]);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    v.map(|c| c / l)
}

impl NewEraHost {
    /// `set(word, {live})`: `Some(at)` while the New Era stands (its stage's moment, shared ms), None when it does not.
    /// The hub's live word (`{ kind, at }` or null, net/online.js onEvent): set when it changes. The New Era stands
    /// while its kind is the New Era's (src/world/newEraEvent.js NEWERA_EVENT).
    pub fn hear(&mut self, word: &serde_json::Value) {
        if *word == self.heard {
            return;
        }
        self.heard = word.clone();
        let on = word.get("kind").and_then(serde_json::Value::as_str) == Some("newera");
        let at = word.get("at").and_then(serde_json::Value::as_f64).unwrap_or(f64::NAN);
        self.set(on.then_some(at), true);
    }

    pub fn set(&mut self, at: Option<f64>, live: bool) {
        self.era.set(at, live);
        self.ear.last_t = None;
    }

    fn release_bed(&mut self, out: &mut HostOut, at: [f64; 3]) {
        if std::mem::take(&mut self.bed_on) {
            out.cues.push(Cue::SetBed3d {
                name: NEWERA_ENGINE_BED,
                clip: None,
                pos: Some(at),
                volume: 0.0,
                ref_distance: NEWERA_EAR_M,
                max_distance: NEWERA_MAX_DISTANCE,
            });
        }
    }

    /// `frame(dt, sharedMs, at, talk)`: the weight walked, the owed line said, the sounds heard and the camera kicked
    /// round the eye.
    pub fn frame(&mut self, f: &HostFrame, out: &mut HostOut) {
        let weight = self.era.tick(f.dt);
        let phase = new_era_phase((f.wall_ms - self.era.at) / 1000.0);
        let owed = self.era.frame(new_era_cue(phase.t), phase.done);
        if let Some(i) = owed {
            out.says.push(NEWERA_LINES[i].to_owned());
        }
        let stand = f.eye;
        // a NaN weight is no show, as the JS's `!(weight > 0)`
        if weight.is_nan() || weight <= 0.0 || !stand.iter().all(|v| v.is_finite()) || phase.done {
            self.ear.last_t = None;
            self.release_bed(out, stand);
            return;
        }
        if self.show_at != Some(self.era.at) {
            self.show_at = Some(self.era.at);
            self.drops = new_era_drops(self.era.at);
            self.shards = new_era_shards((self.era.at / 1000.0).floor());
            self.ear.last_t = None;
        }
        let sec = phase.t;
        let plane = new_era_plane(sec, self.era.at);
        if owed.is_some_and(|i| NEWERA_CUES[i].0 == "rumble") {
            out.cues.push(Cue::OneShot { clip: AClip::key("newera:rumble"), volume: 1.5 * weight, pitch: 1.0 });
        }
        if self.era.on() {
            let dice = &mut self.dice;
            let heard = self
                .ear
                .hear(f.dt.max(0.0), sec, weight, stand, plane.pos, &self.drops, &self.shards, || dice.next_f64());
            for h in heard {
                match h {
                    Heard::Play { clip, at, volume, pitch } => {
                        let clip = match clip {
                            Clip::Made(k) => AClip::key(k),
                            Clip::Game(i) => AClip::Index(u32::from(i)),
                        };
                        out.cues.push(match at {
                            None => Cue::OneShot { clip, volume, pitch },
                            Some(pos) => Cue::Play3d {
                                clip,
                                pos,
                                volume,
                                opts: Opts3d {
                                    ref_distance: Some(NEWERA_EAR_M),
                                    max_distance: Some(NEWERA_MAX_DISTANCE),
                                    pitch: Some(pitch),
                                    ..Opts3d::default()
                                },
                            },
                        });
                    }
                    Heard::Speak { line } => out.says.push(NEWERA_VOICE_LINES[line].to_owned()),
                    Heard::Shake { magnitude } => out.shake = out.shake.max(magnitude),
                }
            }
        }
        // `hum`: the engines' bed at the gunship's way while it flies over the world
        if plane.on && phase.world {
            let d = unit(plane.pos);
            let pos = [stand[0] + d[0] * NEWERA_EAR_M, stand[1] + d[1] * NEWERA_EAR_M, stand[2] + d[2] * NEWERA_EAR_M];
            out.cues.push(Cue::SetBed3d {
                name: NEWERA_ENGINE_BED,
                clip: Some("newera:engines".into()),
                pos: Some(pos),
                volume: engine_bed_volume(weight, plane.pos),
                ref_distance: NEWERA_EAR_M,
                max_distance: NEWERA_MAX_DISTANCE,
            });
            self.bed_on = true;
        } else {
            self.release_bed(out, stand);
        }
        self.ear.last_t = if self.era.on() { Some(sec) } else { None };
    }
}
