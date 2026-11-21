//! The New Era host (src/scenes/newEraHost.js `createNewEraHost`): the hub's live event word walked into a weight
//! (dfo-scene `events::Weight`), the line a watcher is owed, the show's sounds and kicks (dfo-hosts
//! `foes::new_era::NewEraEar::hear`) and the engines' bed while the gunship flies.
//!
//! Drawn by dfo-render's `new_era_pass` (src/render/newEraPass.js): the burning sky, the blasts' glows, the sky's
//! cracks, the shocks' domes and the clouds. The gunship and the bombs are drawn as the pass's meshes, and the white canvas
//! (src/ui/newEraCanvas.js) as dfo-render's `new_era_canvas` over the picture; its words are said as the caption. The made sounds (dfo-hosts NEWERA_SOUND_KEYS) are made and handed to
//! the engine the first time the show is on (`HostOut::made`). The deep voice is said as its caption's words.

use dfo_audio::cues::{Clip as AClip, Cue, Opts3d};
use dfo_audio::made::Mulberry32;
use dfo_hosts::foes::new_era::NEWERA_EAR_M;
use dfo_hosts::foes::new_era::{engine_bed_volume, Clip, Heard, NewEraEar, NEWERA_ENGINE_BED, NEWERA_MAX_DISTANCE};
use dfo_scene::events::newera::{
    create_new_era, new_era_cue, new_era_drops, new_era_phase, new_era_plane, new_era_shards, Drop, Shard, NEWERA_CUES,
};
use dfo_scene::events::Weight;
// pkg-worldhosts-passes
use dfo_hosts::foes::new_era::NEWERA_REGROUND_S;
use dfo_render::new_era_pass::{new_era_frame_of, new_era_model, NewEraShow, ShowGround, ShowPuff};
use dfo_scene::events::newera::{new_era_cloud, new_era_dome, new_era_sky_cracks, NEWERA_GLOW_S, NEWERA_GROUND};
use dfo_scene::events::newera::{NEWERA_BOMB_SCALE, NEWERA_FALL_S};
// pkg-worldhosts-passes end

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
    // pkg-worldhosts-passes
    /// newEraHost.js `pins`: each landed drop's eye and ground zero's ground, read once.
    pins: std::collections::HashMap<usize, ([f64; 3], f64)>,
    /// newEraHost.js `sky`: the stage's sky cracks (newEraSkyCracks).
    sky: (Vec<[f64; 3]>, [f64; 3]),
    /// newEraHost.js `cracks.origin` (where the ground's cracks were first seen), the grid, where it was laid, its age.
    cracks: Option<[f64; 2]>,
    grid: Vec<f32>,
    grid_at: Option<[f64; 2]>,
    grid_age: f64,
    /// The made sounds handed to the engine once (newEraHost.js `made`).
    made: bool,
    // pkg-worldhosts-passes end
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
            pins: Default::default(),
            sky: (Vec::new(), [0.0; 3]),
            cracks: None,
            grid: Vec::new(),
            grid_at: None,
            grid_age: 0.0,
            made: false,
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
        // keyOf: the made sounds registered the first time the show is on
        if !self.made && weight > 0.0 {
            self.made = true;
            let rate = dfo_hosts::foes::new_era::NEWERA_RATE;
            out.made.extend(
                dfo_hosts::foes::new_era::new_era_made_sounds().into_iter().map(|(k, v)| (k.to_string(), v, rate)),
            );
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
            // pkg-worldhosts-passes
            self.sky = new_era_sky_cracks(self.era.at);
            self.pins.clear();
            self.cracks = None;
            self.grid.clear();
            self.grid_at = None;
        }
        let sec = phase.t;
        let plane = new_era_plane(sec, self.era.at);
        // newEraHost.js paint: the canvas over the picture (newEraCanvas.js draw's state, less the words)
        out.new_era_canvas = Some(dfo_render::new_era_canvas::CanvasState {
            weight: weight as f32,
            flash: dfo_scene::events::newera::new_era_flash(&self.drops, phase.t) as f32,
            screen_crack: phase.screen_crack as f32,
            peel: phase.peel as f32,
            white: phase.white as f32,
            shards: self
                .shards
                .iter()
                .map(|s| dfo_render::new_era_canvas::CanvasShard {
                    poly: s.poly.iter().map(|q| [q[0] as f32, q[1] as f32]).collect(),
                    way: [s.way[0] as f32, s.way[1] as f32],
                    k: dfo_scene::events::newera::new_era_peel_of(s, phase.peel) as f32,
                    delay: s.delay as f32,
                })
                .collect(),
        });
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
        // pkg-worldhosts-passes: the show drawn (newEraHost.js frame's `shown` and draw)
        if phase.world {
            // the ground's grid, laid again as the traveller moves on or every few seconds (newEraHost.js frame)
            if phase.crack > 0.0 {
                self.cracks.get_or_insert([stand[0], stand[2]]);
                self.grid_age += f.dt.max(0.0);
                let moved = self.grid_at.is_some_and(|g| (stand[0] - g[0]).hypot(stand[2] - g[1]) > NEWERA_GROUND[3]);
                if self.grid.is_empty() || moved || self.grid_age > NEWERA_REGROUND_S {
                    self.grid = lay_grid(stand, |x, z| f.ground_at(x, z).unwrap_or(stand[1]));
                    self.grid_at = Some([stand[0], stand[2]]);
                    self.grid_age = 0.0;
                }
            }
            let mut show = self.show(f, sec, weight, phase.burn * weight, phase.crack * weight);
            // newEraHost.js draw's planeModel: the gunship at the eye's offset, at NEWERA_PLANE.scale
            if plane.on {
                let e = f.eye;
                let at = [e[0] + plane.pos[0], e[1] + plane.pos[1], e[2] + plane.pos[2]];
                show.plane = Some(new_era_model(
                    at,
                    plane.left,
                    plane.up,
                    plane.forward,
                    dfo_scene::events::newera::plane::SCALE,
                ));
            }
            if let Some(o) = self.cracks {
                show.ground = Some(ShowGround {
                    crack: (phase.crack * weight) as f32,
                    anchor: [0.0, 0.0],
                    origin: [o[0] as f32, o[1] as f32],
                    reach: NEWERA_GROUND[0] as f32,
                    cell: NEWERA_GROUND[2] as f32,
                    grid: self.grid.clone(),
                });
            }
            out.new_era = Some(show);
        }
    }

    /// newEraHost.js draw: each landed drop's cloud, dome and glow, the burn and the sky's cracks, round `f.eye`.
    /// The falling bombs too (newEraBombAt, newEraFrameOf, newEraModel).
    fn show(&mut self, f: &HostFrame, sec: f64, weight: f64, burn: f64, crack: f64) -> NewEraShow {
        let eye = f.eye;
        let v = |a: [f64; 3]| a.map(|c| c as f32);
        let mut show = NewEraShow {
            burn: burn as f32,
            sky_crack: crack as f32,
            sky_from: self.sky.0.iter().map(|w| v(*w)).collect(),
            sky_offset: v(self.sky.1),
            seconds: sec,
            lum: 1.0,
            ..NewEraShow::default()
        };
        for drop in &self.drops {
            if sec < drop.drop_at {
                continue;
            }
            // pinOf: the eye and the ground under ground zero, read the first frame the drop falls
            let (pin_eye, ground) = *self
                .pins
                .entry(drop.index)
                .or_insert_with(|| (eye, f.ground_at(eye[0] + drop.to[0], eye[2] + drop.to[1]).unwrap_or(eye[1])));
            if sec < drop.land_at {
                // newEraHost.js draw: the falling bomb, from the drop's start over the pin to ground zero
                let start = [pin_eye[0] + drop.from[0], pin_eye[1] + drop.from[1], pin_eye[2] + drop.from[2]];
                let zero = [pin_eye[0] + drop.to[0], ground, pin_eye[2] + drop.to[1]];
                let [pos, dir] =
                    dfo_scene::events::newera::new_era_bomb_at(start, zero, (sec - drop.drop_at) / NEWERA_FALL_S);
                let (fw, left, up) = new_era_frame_of(dir);
                show.bombs.push(new_era_model(pos, left, up, fw, NEWERA_BOMB_SCALE));
                continue;
            }
            let zero = [pin_eye[0] + drop.to[0], ground, pin_eye[2] + drop.to[1]];
            let age = sec - drop.land_at;
            for p in new_era_cloud(age, drop.seed) {
                show.puffs.push(ShowPuff {
                    at: v([zero[0] + p.at[0], zero[1] + p.at[1], zero[2] + p.at[2]]),
                    size: p.size as f32,
                    heat: p.heat as f32,
                    alpha: (p.alpha * weight) as f32,
                    seed: ((drop.seed % 1000) as f64 / 1000.0) as f32,
                });
            }
            let [radius, alpha] = new_era_dome(age, drop.dist);
            if alpha > 0.0 {
                show.domes.push((v(zero), radius as f32, (alpha * weight) as f32));
            }
            let way = unit([zero[0] - eye[0], zero[1] + 300.0 - eye[1], zero[2] - eye[2]]);
            show.glows.push((v(way), ((-age / NEWERA_GLOW_S).exp() * weight) as f32));
        }
        show
    }
}

/// newEraHost.js layGrid: the grid round `stand` the ground's cracks are cut from, each corner on the ground 0.25 m
/// over it, the cells past the reach (and a cell) left out. Triangles, xyz.
pub fn lay_grid(stand: [f64; 3], ground: impl Fn(f64, f64) -> f64) -> Vec<f32> {
    let (reach, cells) = (NEWERA_GROUND[0], NEWERA_GROUND[1] as usize);
    let step = 2.0 * reach / cells as f64;
    let (left, top) = (stand[0] - reach, stand[2] - reach);
    let mut heights = vec![0.0; (cells + 1) * (cells + 1)];
    for j in 0..=cells {
        for i in 0..=cells {
            heights[j * (cells + 1) + i] = ground(left + i as f64 * step, top + j as f64 * step) + 0.25;
        }
    }
    let corner = |i: usize, j: usize| {
        [(left + i as f64 * step) as f32, heights[j * (cells + 1) + i] as f32, (top + j as f64 * step) as f32]
    };
    let mut out = Vec::new();
    for j in 0..cells {
        for i in 0..cells {
            let (mx, mz) = (left + (i as f64 + 0.5) * step - stand[0], top + (j as f64 + 0.5) * step - stand[2]);
            if mx.hypot(mz) > reach + step {
                continue;
            }
            for c in [
                corner(i, j),
                corner(i, j + 1),
                corner(i + 1, j + 1),
                corner(i, j),
                corner(i + 1, j + 1),
                corner(i + 1, j),
            ] {
                out.extend_from_slice(&c);
            }
        }
    }
    out
}

#[cfg(test)]
mod grid_tests {
    use super::*;

    #[test]
    fn the_grid_is_a_disc_on_the_ground() {
        let g = lay_grid([10.0, 5.0, -3.0], |_, _| 2.0);
        assert_eq!(g.len() % 9, 0);
        assert!(g.chunks(3).all(|v| v[1] == 2.25));
        // the corners of the square are left out: fewer cells than the whole 48 x 48
        let cells = g.len() / 18;
        assert!(cells < 48 * 48 && cells > 1500, "{cells}");
    }
}
