//! The climb's sounds as numbers: `src/player/climb/climbSounds.js` `ClimbSounds` - which clip of which sound plays,
//! at what volume and pitch, and when. Loading and playing the clips is the audio bus's.

use super::feel::{GRIP_LOW, REACH, SHIMMY_SPAN};
use super::{ClimbEvent, ClimbFrame, EventType, HoldMode, MoveKind};
use crate::jsmath::{floor, hypot3, max, min};

/// The sounds, in climbSounds.js CLIMB_SFX's order, each with its clips.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    Grab,
    Catch,
    Step,
    Scrape,
    Pull,
    Whoosh,
    Crumble,
}

impl Sound {
    pub const ALL: [Sound; 7] = [
        Sound::Grab,
        Sound::Catch,
        Sound::Step,
        Sound::Scrape,
        Sound::Pull,
        Sound::Whoosh,
        Sound::Crumble,
    ];
    /// The sound's clips, as indices into [`CLIP_KEYS`].
    pub fn clips(self) -> &'static [usize] {
        match self {
            Sound::Grab => &[0, 1],
            Sound::Catch => &[2],
            Sound::Step => &[3, 4, 5],
            Sound::Scrape => &[6, 7],
            Sound::Pull => &[8],
            Sound::Whoosh => &[9],
            Sound::Crumble => &[10],
        }
    }
}

/// The clips' bus keys, in CLIMB_SFX's flattened order.
pub const CLIP_KEYS: [&str; 11] = [
    "climb:grab-1",
    "climb:grab-2",
    "climb:catch",
    "climb:step-1",
    "climb:step-2",
    "climb:step-3",
    "climb:scrape-1",
    "climb:scrape-2",
    "climb:pull",
    "climb:whoosh",
    "climb:crumble",
];

const GRAB: f64 = 0.6;
const CATCH_BASE: f64 = 0.5;
const CATCH_PER_SPEED: f64 = 0.06;
const CATCH_MAX: f64 = 0.95;
const HARD_CATCH_SPEED: f64 = 5.0;
const STEP: f64 = 0.34;
const SHIMMY: f64 = 0.26;
const SHIMMY_PITCH: f64 = 1.08;
const FOOT: f64 = 0.22;
const FOOT_PITCH: f64 = 0.72;
const SCRAPE: f64 = 0.4;
const PULL: f64 = 0.55;
const STEP_UP_RISE: f64 = 0.7;
const HIGH_PULL_RISE: f64 = 1.2;
const WHOOSH: f64 = 0.42;
const CRUMBLE: f64 = 0.5;
const TRICKLE: f64 = 0.3;
const TRICKLE_MIN_S: f64 = 1.6;
const TRICKLE_MAX_S: f64 = 3.4;
const LET_GO: f64 = 0.22;
const SLIP: f64 = 0.55;
const PITCH_JITTER: f64 = 0.06;
const STRAIN: f64 = 0.6;
const STRAIN_GAP_S: f64 = 3.0;

/// One play on the bus: a clip (an index into [`CLIP_KEYS`]) or the player's own voice clip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Play {
    Clip { key: usize, vol: f64, pitch: f64 },
    Voice { clip: f64, vol: f64, pitch: f64 },
}

/// The climber's effort voice (hostCombat.js playerClimbStrain): `clip` and the pitch's lift.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    pub clip: f64,
    pub pitch_lift: Option<f64>,
}

/// What the sounds ask of their host each time they sound.
pub trait SoundHost {
    /// The variety's dice (`rand`).
    fn rand(&mut self) -> f64;
    /// The effort voice (`strain(rolls)`); it may draw on `rand` itself.
    fn strain(&mut self) -> Option<Voice>;
    /// The bus's playOneShot.
    fn play(&mut self, play: Play);
    /// The switch (`on`): the port's own sounds.
    fn on(&mut self) -> bool;
}

/// A move's cue: `(t, sound, volume, pitch, strain chance)`.
pub type Cue = (f64, Sound, f64, f64, f64);

/// climbSounds.js climbClip: one of `sound`'s clips, never `prev` while it has another, and the pitch moved.
pub fn climb_clip(
    sound: Sound,
    prev: Option<usize>,
    rand: &mut dyn FnMut() -> f64,
    pitch: f64,
) -> (usize, f64) {
    let keys = sound.clips();
    let n = keys.len() as f64;
    let mut i = (floor(rand() * n) % n) as usize;
    if keys.len() > 1 && Some(keys[i]) == prev {
        i = (i + 1) % keys.len();
    }
    (keys[i], pitch * (1.0 + PITCH_JITTER * (2.0 * rand() - 1.0)))
}

/// climbSounds.js moveCues: a move's cues, sorted by t. `from` the hold it came out of this frame.
pub fn move_cues(e: &ClimbEvent, from: Option<HoldMode>) -> Vec<Cue> {
    let split = match e.split {
        Some(s) if s.is_finite() => min(1.0, max(0.0, s)),
        _ => 0.5,
    };
    let rise = e.rise.unwrap_or(0.0);
    let mut cues: Vec<Cue> = Vec::new();
    match e.kind {
        Some(MoveKind::Catch) | Some(MoveKind::Reach) => {
            let speed = e.speed.unwrap_or(0.0);
            cues.push((
                0.0,
                Sound::Catch,
                min(CATCH_MAX, CATCH_BASE + CATCH_PER_SPEED * speed),
                1.0,
                if speed > HARD_CATCH_SPEED { 0.5 } else { 0.0 },
            ));
        }
        Some(MoveKind::Mantle) => {
            if rise < STEP_UP_RISE {
                if from.is_none() {
                    cues.push((0.0, Sound::Grab, GRAB * 0.7, 1.0, 0.0));
                }
                cues.push((split, Sound::Scrape, SCRAPE * 0.6, 1.0, 0.0));
            } else {
                if from.is_none() {
                    cues.push((0.0, Sound::Grab, GRAB * 0.9, 1.0, 0.0));
                }
                cues.push((
                    0.06,
                    Sound::Pull,
                    PULL * (if rise >= HIGH_PULL_RISE { 1.0 } else { 0.7 }),
                    1.0,
                    if from == Some(HoldMode::Hang) {
                        0.5
                    } else if rise >= 1.4 {
                        0.35
                    } else {
                        0.0
                    },
                ));
                cues.push((split, Sound::Scrape, SCRAPE * 0.75, 1.0, 0.0));
            }
        }
        Some(MoveKind::Vault) => {
            cues.push((split * 0.6, Sound::Grab, GRAB * 0.8, 1.08, 0.0));
            cues.push((split, Sound::Whoosh, WHOOSH * 0.6, 1.1, 0.0));
        }
        Some(MoveKind::Lower) => {
            cues.push((0.0, Sound::Scrape, SCRAPE, 0.92, 0.0));
            cues.push((split, Sound::Grab, GRAB, 1.0, 0.0));
            cues.push((0.92, Sound::Step, FOOT, FOOT_PITCH, 0.0));
        }
        Some(MoveKind::Corner) => {
            cues.push((0.2, Sound::Step, SHIMMY * 1.15, SHIMMY_PITCH, 0.0));
            cues.push((0.7, Sound::Step, SHIMMY * 1.15, SHIMMY_PITCH, 0.0));
        }
        Some(MoveKind::Leap) => {
            cues.push((
                0.0,
                Sound::Step,
                STEP,
                0.75,
                if rise > 0.3 { 0.6 } else { 0.4 },
            ));
            cues.push((0.02, Sound::Whoosh, WHOOSH, 1.0, 0.0));
            cues.push((1.0, Sound::Grab, GRAB * 1.2, 1.0, 0.0));
        }
        Some(MoveKind::Wallrun) => {
            cues.push((0.0, Sound::Whoosh, WHOOSH * 0.5, 0.9, 0.35));
            cues.push((0.1, Sound::Step, FOOT * 2.0, FOOT_PITCH, 0.0));
            cues.push((0.32, Sound::Step, FOOT * 1.9, FOOT_PITCH * 0.95, 0.0));
            cues.push((0.54, Sound::Step, FOOT * 1.8, FOOT_PITCH * 1.03, 0.0));
            cues.push((1.0, Sound::Grab, GRAB * 1.1, 1.0, 0.0));
        }
        None => {}
    }
    // Array.prototype.sort is stable, as sort_by is; a NaN difference keeps the pair's order
    cues.sort_by(|a, b| {
        let d = a.0 - b.0;
        if d < 0.0 {
            std::cmp::Ordering::Less
        } else if d > 0.0 {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    cues
}

/// climbSounds.js ClimbSounds, less the clips' loading.
#[derive(Clone, Debug)]
pub struct ClimbSounds {
    pub t: f64,
    pub prev: Option<[f64; 3]>,
    /// The move in flight's cues not yet played (Some of an empty list is still a move's).
    pub cues: Option<Vec<Cue>>,
    pub climb_phase: f64,
    pub shimmy_phase: f64,
    pub trickle_at: f64,
    pub last_strain: f64,
    /// The clip each sound last played.
    pub last: Vec<(Sound, usize)>,
}

impl Default for ClimbSounds {
    fn default() -> Self {
        Self::new()
    }
}

impl ClimbSounds {
    pub fn new() -> Self {
        ClimbSounds {
            t: 0.0,
            prev: None,
            cues: None,
            climb_phase: 0.0,
            shimmy_phase: 0.0,
            trickle_at: f64::INFINITY,
            last_strain: f64::NEG_INFINITY,
            last: Vec::new(),
        }
    }

    /// Back to rest (the clips last heard are kept, as the JS keeps them).
    pub fn reset(&mut self) {
        let last = std::mem::take(&mut self.last);
        *self = Self::new();
        self.last = last;
    }

    /// The clip `sound` last played.
    pub fn last_of(&self, sound: Sound) -> Option<usize> {
        self.last.iter().find(|(s, _)| *s == sound).map(|(_, k)| *k)
    }

    /// One render frame, after the motor moved.
    pub fn update(&mut self, dt: f64, m: &ClimbFrame, host: &mut dyn SoundHost) {
        self.t += min(max(dt, 0.0), 1.0 / 20.0);
        if !host.on() {
            self.cues = None;
            self.prev = None;
            return;
        }
        let live = m.mv;
        let moving = m.events.iter().any(|e| e.ty == EventType::Move);
        let mut from: Option<HoldMode> = None;
        for e in m.events {
            match e.ty {
                EventType::Release => {
                    from = e.mode;
                    if !moving {
                        if !(m.grip > 0.0) {
                            self.play(host, Sound::Scrape, SLIP, 1.0);
                            self.play(host, Sound::Crumble, CRUMBLE, 1.0);
                            self.strain(host, 0.7, Some(m.grip));
                        } else {
                            self.play(host, Sound::Step, LET_GO, 1.15);
                        }
                    }
                    self.trickle_at = f64::INFINITY;
                }
                EventType::Move => {
                    self.flush(host, 1.0, None);
                    self.cues = Some(move_cues(e, from));
                    from = None;
                    self.due(host, 0.0, Some(m.grip));
                }
                EventType::Hold => {
                    self.climb_phase = 0.0;
                    self.shimmy_phase = 0.0;
                    if self.cues.is_some() && live.is_none() {
                        self.flush(host, 1.0, Some(m.grip));
                    } else {
                        let k = if e.mode == Some(HoldMode::Hang) {
                            0.85
                        } else {
                            0.75
                        };
                        self.play(host, Sound::Grab, GRAB * k, 1.0);
                    }
                }
                EventType::Launch => {
                    self.play(host, Sound::Step, STEP, 0.75);
                    self.play(host, Sound::Whoosh, WHOOSH, 1.0);
                    self.strain(host, 0.45, Some(m.grip));
                }
                EventType::GripLow => {
                    self.play(host, Sound::Crumble, CRUMBLE, 1.0);
                    self.trickle_at = self.t + self.between(host, TRICKLE_MIN_S, TRICKLE_MAX_S);
                }
            }
        }
        if self.cues.is_some() {
            match live {
                Some(l) => self.due(host, l.t, Some(m.grip)),
                None => self.flush(host, 1.0, Some(m.grip)),
            }
        }
        let p = m.track;
        let (mut dx, mut dy, mut dz) = (0.0, 0.0, 0.0);
        if let Some(prev) = self.prev {
            if m.on_wall && live.is_none() {
                dx = p[0] - prev[0];
                dy = p[1] - prev[1];
                dz = p[2] - prev[2];
            }
        }
        self.prev = if m.on_wall || live.is_some() {
            Some(p)
        } else {
            None
        };
        if hypot3(dx, dy, dz) > 1.0 {
            (dx, dy, dz) = (0.0, 0.0, 0.0);
        }
        if m.on_wall && live.is_none() {
            if m.hanging {
                let along = m
                    .wall_normal
                    .map_or(0.0, |n| (-n[2] * dx + n[0] * dz).abs());
                if along > 1e-5 {
                    let was = self.shimmy_phase;
                    self.shimmy_phase += along / SHIMMY_SPAN;
                    if floor(self.shimmy_phase) > floor(was) {
                        self.play(host, Sound::Step, SHIMMY, SHIMMY_PITCH);
                    }
                }
            } else {
                let travel = hypot3(dx, dy, dz);
                if travel > 1e-5 {
                    let was = self.climb_phase;
                    self.climb_phase += travel / REACH;
                    if floor(self.climb_phase) > floor(was) {
                        self.play(host, Sound::Step, STEP, 1.0);
                    }
                    if floor(self.climb_phase - 0.5) > floor(was - 0.5) {
                        self.play(host, Sound::Step, FOOT, FOOT_PITCH);
                    }
                }
            }
            if m.grip <= GRIP_LOW && self.t >= self.trickle_at {
                self.play(host, Sound::Crumble, TRICKLE, 1.0);
                self.trickle_at = self.t + self.between(host, TRICKLE_MIN_S, TRICKLE_MAX_S);
            }
        } else if live.is_none() {
            self.trickle_at = f64::INFINITY;
        }
    }

    /// The cues due by `t`; `grip` the climber's (None: no climber read).
    fn due(&mut self, host: &mut dyn SoundHost, t: f64, grip: Option<f64>) {
        loop {
            let Some(c) = self.cues.as_mut() else { return };
            if c.is_empty() || !(c[0].0 <= t + 1e-9) {
                return;
            }
            let (_, sound, vol, pitch, strain) = c.remove(0);
            self.play(host, sound, vol, pitch);
            if strain > 0.0 {
                self.strain(host, strain, grip);
            }
        }
    }

    fn flush(&mut self, host: &mut dyn SoundHost, t: f64, grip: Option<f64>) {
        self.due(host, t, grip);
        self.cues = None;
    }

    fn play(&mut self, host: &mut dyn SoundHost, sound: Sound, vol: f64, pitch: f64) {
        let prev = self.last_of(sound);
        let (key, pitch) = climb_clip(sound, prev, &mut || host.rand(), pitch);
        match self.last.iter_mut().find(|(s, _)| *s == sound) {
            Some(slot) => slot.1 = key,
            None => self.last.push((sound, key)),
        }
        host.play(Play::Clip {
            key,
            vol: min(1.0, vol),
            pitch,
        });
    }

    fn strain(&mut self, host: &mut dyn SoundHost, chance: f64, grip: Option<f64>) {
        if self.t - self.last_strain < STRAIN_GAP_S {
            return;
        }
        let grip = match grip {
            Some(g) if g.is_finite() => min(1.0, max(0.0, g)),
            _ => 1.0,
        };
        if host.rand() >= min(0.9, chance * (1.0 + (1.0 - grip))) {
            return;
        }
        let Some(voice) = host.strain() else { return };
        if !(voice.clip >= 0.0) {
            return;
        }
        self.last_strain = self.t;
        host.play(Play::Voice {
            clip: voice.clip,
            vol: STRAIN,
            pitch: 1.0 + voice.pitch_lift.unwrap_or(0.0),
        });
    }

    fn between(&mut self, host: &mut dyn SoundHost, a: f64, b: f64) -> f64 {
        a + (b - a) * host.rand()
    }
}
