//! Better Ambience 0.1.4 (Joshua Steinhauer), the mod's sound (`src/systems/betterAmbience.js`): Better Footsteps (a
//! SoundList per ground, an armour clank over it), the dungeon's reverb preset, and the indoor rain source. The camera
//! shake and the dungeon fog are the mod's look: dfo-hosts' `better_ambience` holds them.
//!
//! Better Footsteps ships OFF in the port (Immersive Footsteps' author asks for it off; its warning is
//! `immersive::compat_warning_due`).

use crate::cues::{Clip, Cue, Opts3d};
use crate::made::Dice;

/// The classic footstep clips (src/systems/footsteps.js FOOTSTEP) the mod reads.
pub mod footstep {
    pub const STONE2: u32 = 330;
    pub const OUTSIDE2: u32 = 331;
    pub const SNOW1: u32 = 311;
    pub const SNOW2: u32 = 332;
    pub const SUBMERGED: u32 = 346;
}

/// The mod's settings (readBetterAmbienceSettings' defaults; the view's are dfo-hosts').
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub footsteps_enable: bool,
    pub armor_volume: f64,
    pub footstep_volume: f64,
    pub reverb_level: i32,
}
impl Default for Settings {
    fn default() -> Self {
        Self { enabled: true, footsteps_enable: false, armor_volume: 1.0, footstep_volume: 1.0, reverb_level: 1 }
    }
}

/// The lists, in the JS `lists` order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    Dungeon,
    Outside,
    Snow,
    Building,
    Shallow,
    Submerged,
    Armor,
}
impl List {
    pub fn name(self) -> &'static str {
        match self {
            List::Dungeon => "FootstepSoundDungeon",
            List::Outside => "FootstepSoundOutside",
            List::Snow => "FootstepSoundSnow",
            List::Building => "FootstepSoundBuilding",
            List::Shallow => "FootstepSoundShallow",
            List::Submerged => "FootstepSoundSubmerged",
            List::Armor => "FootstepsArmor",
        }
    }
}

/// ApplyFootsteps' lists of the mod's own clips: (list, stem, count, pitch range).
pub const CLIP_LISTS: [(List, &str, u32, [f64; 2]); 5] = [
    (List::Building, "sfx_footstep_wood", 4, [0.8, 1.2]),
    (List::Dungeon, "sfx_footstep_stone", 4, [0.8, 1.2]),
    (List::Armor, "sfx_footstep_armor_light", 11, [1.0, 1.2]),
    (List::Outside, "sfx_footstep_crunchy-grass", 4, [0.8, 1.2]),
    (List::Shallow, "sfx_footstep_water", 6, [0.8, 1.2]),
];
pub const AMBIENT_RAIN_CLIP: &str = "AmbientRaining";
pub const AMBIENT_RAIN_LOWPASS_HZ: f64 = 4236.0;
/// SoundUtility's clip names: `stem_000`.
pub fn ba_clip_name(stem: &str, i: u32) -> String {
    format!("{stem}_{i:03}")
}
/// Every name TryImportAudioClips asks for.
pub fn ba_clip_names() -> Vec<String> {
    let mut out: Vec<String> = CLIP_LISTS.iter().flat_map(|(_, s, n, _)| (0..*n).map(|i| ba_clip_name(s, i))).collect();
    out.push(AMBIENT_RAIN_CLIP.into());
    out
}
pub fn ba_sound_key(name: &str) -> String {
    format!("ba:{name}")
}
/// DisableBuiltInFootsteps, verbatim: the two classic clips it forgot to null.
pub fn classic_clip_kept(clip: u32) -> bool {
    clip == footstep::STONE2 || clip == footstep::OUTSIDE2
}

/// SoundList: classic clips first, the mod's after, a random pitch.
#[derive(Clone, Debug)]
pub struct SoundList {
    pub sound_clips: Vec<u32>,
    pub audio_clips: Vec<String>,
    pub pitch: [f64; 2],
    pub volume: f64,
}
impl Default for SoundList {
    fn default() -> Self {
        Self { sound_clips: vec![], audio_clips: vec![], pitch: [1.0, 1.0], volume: 1.0 }
    }
}
impl SoundList {
    /// PlayRandomClip: the pitch rolled, then the clip.
    pub fn play_random_clip(&self, volume: f64, d: &mut impl Dice) -> Option<Cue> {
        let pitch = self.pitch[0] + d.roll() * (self.pitch[1] - self.pitch[0]);
        let max = self.sound_clips.len() + self.audio_clips.len();
        if max == 0 {
            return None;
        }
        let r = (d.roll() * max as f64).floor() as usize;
        let clip = if r < self.sound_clips.len() {
            Clip::Index(self.sound_clips[r])
        } else {
            // [verbatim] the unshifted roll indexes the mod's clips; no list mixes the two kinds
            Clip::Key(self.audio_clips.get(r)?.clone())
        };
        Some(Cue::OneShot { clip, volume: self.volume * volume, pitch })
    }
}

pub const BA_STEP_INTERVAL: f64 = 2.5;
pub const BA_FOOTSTEP_VOLUME_SCALE: f64 = 0.7;
pub const SHALLOW_ENTER: f64 = 0.55;
pub const SHALLOW_LEAVE: f64 = 0.95;
pub const ARMOR_LEATHER: i32 = 0;

/// HasArmor: chest or legs worn and not leather (their native material values, None for an empty slot).
pub fn has_armor(chest: Option<i32>, legs: Option<i32>) -> bool {
    chest.is_some_and(|m| m != ARMOR_LEATHER) || legs.is_some_and(|m| m != ARMOR_LEATHER)
}

/// One frame of BetterFootstepsComponentPlayer.Update's reads.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub load_in_progress: bool,
    pub winter: bool,
    pub climate: i32,
    pub inside: bool,
    pub in_building: bool,
    pub in_dungeon: bool,
    pub on_exterior_water: bool,
    pub on_exterior_path: bool,
    pub on_static_geometry: bool,
    pub water_surface_y: Option<f64>,
    pub centre_y: f64,
    pub swimming: bool,
    pub motor_swimming: bool,
    pub levitating: bool,
    pub on_foot: Option<bool>,
    pub on_exterior_water_any: bool,
    pub grounded: bool,
    pub standing_still: bool,
    pub running: bool,
    pub slow: bool,
    pub pos: [f64; 3],
    /// chest's and legs' native material values.
    pub armor: (Option<i32>, Option<i32>),
    pub paused: bool,
}

/// BetterFootstepsComponentPlayer.
pub struct BetterFootsteps {
    pub lists: [SoundList; 7],
    last_position: Option<[f64; 3]>,
    lost_grounding: bool,
    distance: f64,
    ignore_lost_grounding: bool,
    pub current: List,
    state: (i32, i32, bool, bool, bool, bool),
}

impl Default for BetterFootsteps {
    fn default() -> Self {
        Self {
            lists: Default::default(),
            last_position: None,
            lost_grounding: false,
            distance: 0.0,
            ignore_lost_grounding: true,
            current: List::Dungeon,
            state: (0, 0, false, false, false, false),
        }
    }
}

fn idx(l: List) -> usize {
    l as usize
}

impl BetterFootsteps {
    pub fn list(&self, l: List) -> &SoundList {
        &self.lists[idx(l)]
    }
    /// ApplyFootsteps: the clips that loaded (`present`, by name) into their lists, by key; the classic pairs by index.
    pub fn apply_footsteps(&mut self, present: &dyn Fn(&str) -> bool) {
        for (l, stem, count, pitch) in CLIP_LISTS {
            let list = &mut self.lists[idx(l)];
            list.audio_clips
                .extend((0..count).map(|i| ba_clip_name(stem, i)).filter(|n| present(n)).map(|n| ba_sound_key(&n)));
            list.pitch = pitch;
        }
        let sub = &mut self.lists[idx(List::Submerged)];
        sub.sound_clips.push(footstep::SUBMERGED);
        sub.pitch = [0.8, 1.2];
        let snow = &mut self.lists[idx(List::Snow)];
        snow.sound_clips.extend([footstep::SNOW1, footstep::SNOW2]);
        snow.pitch = [0.8, 1.2];
    }
    /// LoadSettings: each list's own volume times its switch.
    pub fn load_settings(&mut self, s: &Settings) {
        let set = |l: &mut SoundList, v| l.volume = v;
        set(&mut self.lists[idx(List::Armor)], 0.4 * s.armor_volume);
        set(&mut self.lists[idx(List::Dungeon)], 0.3 * s.footstep_volume);
        set(&mut self.lists[idx(List::Building)], 0.4 * s.footstep_volume);
        set(&mut self.lists[idx(List::Shallow)], 0.4 * s.footstep_volume);
        set(&mut self.lists[idx(List::Outside)], 0.15 * s.footstep_volume);
        set(&mut self.lists[idx(List::Submerged)], s.footstep_volume);
        set(&mut self.lists[idx(List::Snow)], s.footstep_volume);
    }
    fn play_footstep(&self, volume: f64, armor: (Option<i32>, Option<i32>), d: &mut impl Dice, out: &mut Vec<Cue>) {
        out.extend(self.list(self.current).play_random_clip(volume, d));
        if self.current != List::Submerged && has_armor(armor.0, armor.1) {
            out.extend(self.list(List::Armor).play_random_clip(volume, d));
        }
    }
    /// The floating origin moved (StreamingWorld's reposition): the next landing step is swallowed.
    pub fn rebase(&mut self) {
        self.last_position = None;
        self.ignore_lost_grounding = true;
    }

    /// Update: the frame.
    pub fn update(&mut self, m: &Frame, snow_free: &dyn Fn(i32) -> bool, d: &mut impl Dice) -> Vec<Cue> {
        let mut out = vec![];
        if m.load_in_progress {
            self.ignore_lost_grounding = true;
            return out;
        }
        let horizontal = |p: [f64; 3]| [p[0], 0.0, p[2]];
        if self.last_position.is_none() {
            self.last_position = Some(horizontal(m.pos));
        }
        let now = (m.winter as i32, m.climate, m.inside, m.on_exterior_water, m.on_exterior_path, m.on_static_geometry);
        if now != self.state {
            self.state = now;
            self.current = if !m.inside && !m.on_static_geometry {
                if m.winter && !snow_free(m.climate) {
                    List::Snow
                } else {
                    List::Outside
                }
            } else if m.in_building {
                List::Building
            } else {
                List::Dungeon
            };
        }
        if m.on_exterior_water {
            self.current = List::Submerged;
        }
        if m.on_exterior_path {
            self.current = List::Dungeon;
        }
        if let (true, Some(w)) = (m.in_dungeon, m.water_surface_y) {
            if self.current != List::Submerged && m.swimming {
                self.current = List::Submerged;
            } else if self.current != List::Shallow && !m.swimming && m.centre_y - SHALLOW_ENTER < w {
                self.current = List::Shallow;
            }
        }
        if !m.on_exterior_water
            && matches!(self.current, List::Submerged | List::Shallow)
            && m.water_surface_y.is_none_or(|w| m.centre_y - SHALLOW_LEAVE >= w)
        {
            self.current = List::Dungeon;
        }
        if m.levitating || (m.on_foot == Some(false) && !m.on_exterior_water_any) {
            self.distance = 0.0;
            return out;
        }
        if !m.motor_swimming {
            if !m.grounded {
                self.distance = 0.0;
                self.lost_grounding = true;
                return out;
            }
            if self.lost_grounding {
                self.distance = 0.0;
                self.last_position = Some(horizontal(m.pos));
                self.lost_grounding = false;
                if self.ignore_lost_grounding {
                    self.ignore_lost_grounding = false;
                } else {
                    self.play_footstep(BA_FOOTSTEP_VOLUME_SCALE, m.armor, d, &mut out);
                }
                return out;
            }
        }
        if m.standing_still {
            return out;
        }
        let p = horizontal(m.pos);
        let l = self.last_position.unwrap();
        self.distance += ((p[0] - l[0]).powi(2) + (p[2] - l[2]).powi(2)).sqrt();
        self.last_position = Some(p);
        if self.distance > BA_STEP_INTERVAL {
            let v = BA_FOOTSTEP_VOLUME_SCALE * if m.slow { 0.5 } else { 1.0 };
            self.play_footstep(v, m.armor, d, &mut out);
            self.distance = 0.0;
        }
        out
    }
}

/// ReverbMod's presets by level: 0 Low, 1 Medium, 2 High.
pub fn reverb_preset_for(level: i32) -> Option<&'static str> {
    ["Cave", "Stoneroom", "Quarry"].get(usize::try_from(level).ok()?).copied()
}

/// The four-frame wait after a start, a load or a transition.
pub const TRANSITION_WAIT_FRAMES: i32 = 4;

/// Where the rain source stands (InteriorAmbientSoundSource): 2D in a building, 3D at a dungeon's exit.
#[derive(Clone, Debug, PartialEq)]
pub enum RainKind {
    Interior,
    Exit([f64; 3]),
}

/// The engine's answer about the rain loop.
#[derive(Clone, Debug, PartialEq)]
pub enum RainCue {
    /// loop the mod's rain at this gain (2D, through the low-pass), or 3D at the exit.
    Start {
        at: Option<[f64; 3]>,
        volume: f64,
    },
    Stop,
}

/// The place a transition lands in.
#[derive(Clone, Debug, Default)]
pub struct Place {
    pub dungeon: Option<Option<[f64; 3]>>,
    pub building: bool,
}

/// The sound half of createBetterAmbience: the reverb, the rain source, Better Footsteps.
pub struct BetterAmbience {
    pub s: Settings,
    pub footsteps: BetterFootsteps,
    pub clips_loaded: bool,
    rain_present: bool,
    place: Place,
    reverb_on: Option<&'static str>,
    rain_playing: bool,
    rain_kind: Option<RainKind>,
    rain_weather: Option<String>,
    wait_frames: i32,
}

impl BetterAmbience {
    pub fn new(s: Settings) -> Self {
        let mut footsteps = BetterFootsteps::default();
        footsteps.load_settings(&s);
        Self {
            s,
            footsteps,
            clips_loaded: false,
            rain_present: false,
            place: Place::default(),
            reverb_on: None,
            rain_playing: false,
            rain_kind: None,
            rain_weather: None,
            wait_frames: -1,
        }
    }
    pub fn set_settings(&mut self, s: Settings) {
        self.footsteps.load_settings(&s);
        self.s = s;
    }
    /// The clips that loaded (Start: DisableBuiltInFootsteps, AddComponent, ApplyFootsteps).
    pub fn loaded(&mut self, present: &dyn Fn(&str) -> bool) {
        self.rain_present = present(AMBIENT_RAIN_CLIP);
        self.footsteps.apply_footsteps(present);
        self.clips_loaded = true;
    }
    pub fn owns_stride(&self) -> bool {
        self.s.enabled && self.s.footsteps_enable && self.clips_loaded
    }
    pub fn rain_playing(&self) -> bool {
        self.rain_playing
    }
    pub fn reverb(&self) -> Option<&'static str> {
        self.reverb_on
    }

    /// OnStartGame / OnLoad: the four frames owed.
    pub fn on_start(&mut self) {
        self.wait_frames = TRANSITION_WAIT_FRAMES;
    }
    /// A transition: the rain stops and its kind goes with the place; settled after the wait.
    pub fn on_transition(&mut self, next: Place) -> Vec<RainCue> {
        self.place = next;
        let out = self.stop_rain();
        self.rain_kind = None;
        self.wait_frames = TRANSITION_WAIT_FRAMES;
        self.footsteps.rebase();
        out
    }
    fn stop_rain(&mut self) -> Vec<RainCue> {
        self.rain_weather = None;
        if std::mem::take(&mut self.rain_playing) {
            vec![RainCue::Stop]
        } else {
            vec![]
        }
    }
    fn settle(&mut self) -> Vec<RainCue> {
        let out = self.stop_rain();
        self.rain_kind = if !self.s.enabled {
            None
        } else if let Some(exit) = &self.place.dungeon {
            exit.map(RainKind::Exit)
        } else if self.place.building {
            Some(RainKind::Interior)
        } else {
            None
        };
        out
    }

    /// The frame: `heard` the weather the player hears ('rain', 'thunder' ...), `rain_target` the rain's gain the
    /// street's level matches (the JS rainTarget: heardRainGain x the clips' RMS match x INDOOR_RAIN_GAIN indoors).
    /// Answers the reverb's change, if any, and the rain's cues.
    pub fn frame(
        &mut self,
        in_dungeon: bool,
        reverb_held: bool,
        heard: &str,
        rain_target: f64,
    ) -> (Option<Option<&'static str>>, Vec<RainCue>) {
        let mut rain = vec![];
        if self.wait_frames >= 0 {
            self.wait_frames -= 1;
            if self.wait_frames < 0 {
                rain.extend(self.settle());
            }
        }
        let mut reverb = None;
        if !self.s.enabled {
            if self.reverb_on.is_some() {
                reverb = self.update_reverb(false, reverb_held);
            }
            if self.rain_playing {
                rain.extend(self.stop_rain());
            }
            return (reverb, rain);
        }
        reverb = self.update_reverb(in_dungeon, reverb_held);
        if self.rain_kind.is_some() && self.rain_weather.as_deref() != Some(heard) {
            rain.extend(self.update_source(heard, rain_target));
        }
        (reverb, rain)
    }
    fn update_reverb(&mut self, in_dungeon: bool, held: bool) -> Option<Option<&'static str>> {
        if held {
            self.reverb_on = None;
            return None;
        }
        let want = if self.s.enabled && in_dungeon { reverb_preset_for(self.s.reverb_level) } else { None };
        if want == self.reverb_on {
            return None;
        }
        self.reverb_on = want;
        Some(want)
    }
    fn update_source(&mut self, w: &str, target: f64) -> Vec<RainCue> {
        let mut out = vec![];
        if w == "rain" || w == "thunder" {
            if !self.rain_playing && self.rain_present {
                let at = match self.rain_kind {
                    Some(RainKind::Exit(p)) => Some(p),
                    _ => None,
                };
                out.push(RainCue::Start { at, volume: target });
                self.rain_playing = true;
            }
            self.rain_weather = self.rain_playing.then(|| w.to_string());
        } else {
            out.extend(self.stop_rain());
            self.rain_weather = Some(w.to_string());
        }
        out
    }
    /// Better Footsteps' frame (only while its switch is on and its clips are in).
    pub fn footsteps_frame(&mut self, m: &Frame, snow_free: &dyn Fn(i32) -> bool, d: &mut impl Dice) -> Vec<Cue> {
        if self.s.enabled && self.s.footsteps_enable && self.clips_loaded {
            self.footsteps.update(m, snow_free, d)
        } else {
            vec![]
        }
    }
}

/// The rain cue as the engine's loop (the JS loop / loop3d options).
pub fn rain_loop_opts(at: Option<[f64; 3]>) -> Opts3d {
    match at {
        Some(_) => Opts3d {
            ref_distance: Some(1.0),
            max_distance: Some(500.0),
            distance_model: Some("inverse"),
            lowpass: Some(AMBIENT_RAIN_LOWPASS_HZ),
            ..Default::default()
        },
        None => Opts3d { lowpass: Some(AMBIENT_RAIN_LOWPASS_HZ), ..Default::default() },
    }
}

/// classicFootstepAllowed: the classic stride's clip under both mods' DisableBuiltInFootsteps.
pub fn classic_footstep_allowed(clip: u32, immersive_owns: bool, better_owns: bool) -> bool {
    if immersive_owns {
        return false;
    }
    if better_owns {
        return classic_clip_kept(clip);
    }
    true
}
