//! The soundscape out of doors: the deck's air at sea (`src/systems/soundscape/seaAir.js`), the land's air - the shore,
//! the wild by climate, the town (`src/systems/soundscape/worldAir.js`) - the clips they play (`src/systems/soundscape/soundscapeSfx.js`) and the
//! clip loader's retry law (`src/systems/soundscape/clipInstall.js`). Each driver answers [`Cue`]s; `ensure(bed)` is the app's
//! (beds::MadeStore over the engine), true once that bed stands.

// The checks below keep the JS's NaN-false comparisons and its index loops, so the draws line up.
#![allow(clippy::type_complexity)]

use std::f64::consts::PI;

use crate::cues::{Clip, Cue, Opts3d};
use crate::made::Dice;

fn clamp01(v: f64) -> f64 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let u = clamp01((x - a) / (b - a));
    u * u * (3.0 - 2.0 * u)
}
fn between(d: &mut impl Dice, a: f64, b: f64) -> f64 {
    a + (b - a) * d.roll()
}
fn pick<'a>(d: &mut impl Dice, list: &'a [String]) -> &'a str {
    &list[((d.roll() * list.len() as f64).floor() as usize).min(list.len() - 1)]
}

// ---- the clips (src/systems/soundscape/soundscapeSfx.js) ----

/// The groups' takes: (group, stem, count).
pub const SCAPE_GROUPS: [(&str, &str, usize); 7] = [
    ("gull", "sea-gull", 6),
    ("shoreCrash", "shore-crash", 2),
    ("owl", "wild-owl", 2),
    ("howl", "wild-howl", 2),
    ("crow", "wild-crow", 1),
    ("frog", "wild-frog", 4),
    ("anvil", "town-anvil", 2),
];
/// A group's keys (each its file's stem under public/sfx).
pub fn scape_sfx(group: &str) -> Vec<String> {
    SCAPE_GROUPS
        .iter()
        .filter(|g| g.0 == group)
        .flat_map(|&(_, stem, n)| (1..=n).map(move |i| format!("{stem}-{i}")))
        .collect()
}

// ---- the loader (src/systems/soundscape/clipInstall.js) ----

/// The gaps after a pass that left a clip unloaded, then none (ms).
pub const CLIP_RETRY_MS: [f64; 4] = [2000.0, 8000.0, 30000.0, 120000.0];

/// createClipInstaller's law: which keys stand, which the server refused, when the next pass may run.
#[derive(Clone, Debug, Default)]
pub struct ClipInstaller {
    pub keys: Vec<String>,
    pub ready: std::collections::HashSet<String>,
    refused: std::collections::HashSet<String>,
    next_at: f64,
    tries: usize,
    gave_up: bool,
}

impl ClipInstaller {
    pub fn new(keys: Vec<String>) -> Self {
        Self { keys, ..Default::default() }
    }
    fn finished(&self) -> bool {
        self.ready.len() + self.refused.len() >= self.keys.len()
    }
    /// Whether a pass is due at `now` ms: the keys to load.
    pub fn due(&self, now: f64) -> Vec<String> {
        if self.gave_up || self.finished() || now < self.next_at {
            return vec![];
        }
        self.keys.iter().filter(|k| !self.ready.contains(*k) && !self.refused.contains(*k)).cloned().collect()
    }
    /// A pass's answers: each key loaded, refused (a 4xx: never asked again), or failed (asked on the next pass).
    pub fn settle(&mut self, now: f64, results: &[(String, Result<(), Option<u16>>)]) -> usize {
        for (k, r) in results {
            match r {
                Ok(()) => {
                    self.ready.insert(k.clone());
                }
                Err(Some(s)) if (400..500).contains(s) => {
                    self.refused.insert(k.clone());
                }
                Err(_) => {}
            }
        }
        if !self.finished() {
            if self.tries < CLIP_RETRY_MS.len() {
                self.next_at = now + CLIP_RETRY_MS[self.tries];
                self.tries += 1;
            } else {
                self.gave_up = true;
            }
        }
        self.ready.len()
    }
    pub fn has(&self, key: &str) -> bool {
        self.ready.contains(key)
    }
}

// ---- the deck (src/systems/soundscape/seaAir.js) ----

pub const SEA_FAR: &str = "seaAir";
pub const SWELL: (&str, f64, f64, f64) = ("sea:swell", 0.15, 0.78, 0.55);
pub const WASH: (&str, f64, f64, f64) = ("sea:wash", 0.6, 0.4, 7.0);
pub const RIGGING: (&str, f64, f64) = ("sea:rigging", 0.42, 0.5);
pub const SWELL_WAVES: [[f64; 3]; 3] = [[8.3, 0.55, 0.0], [12.7, 0.3, 1.3], [5.1, 0.15, 0.4]];
pub const SEA_STATE_FLOOR: f64 = 0.15;

fn sea_weather(w: &str) -> f64 {
    match w {
        "rain" => 0.12,
        "thunder" => 0.35,
        "snow" => 0.06,
        _ => 0.0,
    }
}
/// src/systems/soundscape/seaAir.js seaState: the floor, the wind's seven tenths, the weather's own.
pub fn sea_state(wind: f64, weather: &str) -> f64 {
    clamp01(SEA_STATE_FLOOR + 0.7 * clamp01(wind) + sea_weather(weather))
}
/// src/systems/soundscape/seaAir.js seaSwellAt: the three long waves summed, 0..1.
pub fn sea_swell_at(t: f64) -> f64 {
    let mut v = 0.0;
    for [period, share, phase] in SWELL_WAVES {
        v += share * ((2.0 * PI / period) * t + phase).sin();
    }
    clamp01(0.5 + 0.5 * v)
}
/// A bed's (volume, pitch).
pub type BedLevel = (f64, f64);
/// src/systems/soundscape/seaAir.js swellBed.
pub fn swell_bed(state: f64, t: f64) -> BedLevel {
    let (_, min, max, depth) = SWELL;
    let s = sea_swell_at(t);
    ((min + (max - min) * clamp01(state)) * (1.0 - depth + depth * s), 0.9 + 0.1 * clamp01(state) + 0.06 * (s - 0.5))
}
/// src/systems/soundscape/seaAir.js washBed.
pub fn wash_bed(way: f64, state: f64, t: f64) -> BedLevel {
    let (_, max, from, full) = WASH;
    let w = smooth(from, full, way);
    (max * w * (0.75 + 0.25 * sea_swell_at(t - 1.7)) * (0.8 + 0.2 * clamp01(state)), 0.85 + 0.3 * clamp01(way / full))
}
/// src/systems/soundscape/seaAir.js riggingBed.
pub fn rigging_bed(wind: f64, gust: f64, weather: &str) -> BedLevel {
    let (_, max, from) = RIGGING;
    let add = match weather {
        "thunder" => 0.3,
        "rain" => 0.1,
        _ => 0.0,
    };
    let w = clamp01(clamp01(wind) + add);
    (max * smooth(from, 1.0, w) * (0.6 + 0.4 * clamp01(gust)), 0.92 + 0.2 * w + 0.06 * (clamp01(gust) - 0.5))
}
pub const GULL_GAP_S: [f64; 2] = [7.0, 26.0];
pub const GULL_PAIR: f64 = 0.3;
/// src/systems/soundscape/seaAir.js gullsAbout.
pub fn gulls_about(near_land: bool, night: bool, weather: &str) -> bool {
    near_land && !night && !matches!(weather, "rain" | "thunder" | "snow")
}
/// src/systems/soundscape/seaAir.js watchBells: the bells struck at a minute of the day.
pub fn watch_bells(minute_of_day: f64) -> u32 {
    let m = (minute_of_day.floor() as i64).rem_euclid(1440);
    let n = (m % 240) / 30;
    if n == 0 {
        8
    } else {
        n as u32
    }
}
pub const BELL_STROKE_S: f64 = 0.42;
pub const BELL_PAIR_S: f64 = 1.15;
/// src/systems/soundscape/seaAir.js bellStrokes: the strokes' times from the first.
pub fn bell_strokes(n: u32) -> Vec<f64> {
    (0..n).map(|i| (i / 2) as f64 * BELL_PAIR_S + (i % 2) as f64 * BELL_STROKE_S).collect()
}
pub const BELL_MIN_REAL_S: f64 = 60.0;
pub const NORMAL_PACE: f64 = 0.2;
pub const BELL_MAX_PACE: f64 = 0.5;
pub const BELL_PACE_TAU_S: f64 = 3.0;
pub const BELL_CLIP: u32 = 107;
pub const BELL_PITCH: f64 = 1.22;

/// src/systems/soundscape/seaAir.js's SeaFrame.
#[derive(Clone, Debug, Default)]
pub struct SeaFrame {
    pub ear: [f64; 3],
    pub fwd: [f64; 3],
    pub bow: Option<[f64; 3]>,
    pub way: f64,
    pub wind: f64,
    pub gust: f64,
    pub weather: String,
    pub night: bool,
    pub near_land: bool,
    pub minute: Option<f64>,
    pub paused: bool,
}

enum SeaShot {
    Gull { clip: String, az: f64, d: f64, h: f64, k: f64, volume: f64, pitch: f64 },
    Bell,
}

fn play3d(clip: Clip, pos: [f64; 3], volume: f64, pitch: f64, r: f64, max: f64, far: &'static str) -> Cue {
    Cue::Play3d {
        clip,
        pos,
        volume,
        opts: Opts3d {
            ref_distance: Some(r),
            max_distance: Some(max),
            pitch: Some(pitch),
            far: Some(far),
            ..Default::default()
        },
    }
}

/// src/systems/soundscape/seaAir.js createSeaAir.
#[derive(Default)]
pub struct SeaAir {
    t: f64,
    pub on: bool,
    last_minute: Option<f64>,
    last_bell_t: Option<f64>,
    pace: f64,
    gull_in: f64,
    due: Vec<(f64, SeaShot)>,
}

impl SeaAir {
    pub fn new() -> Self {
        Self { pace: NORMAL_PACE, ..Default::default() }
    }
    fn gull(s: &SeaShot, ear: [f64; 3]) -> Option<Cue> {
        let SeaShot::Gull { clip, az, d, h, k, volume, pitch } = s else { return None };
        let pos = [ear[0] + az.sin() * d * k, ear[1] + h, ear[2] + az.cos() * d * k];
        Some(play3d(Clip::key(clip), pos, *volume, *pitch, 18.0, 400.0, SEA_FAR))
    }
    /// A frame on the deck: `dt` real seconds.
    pub fn frame(
        &mut self,
        dt: f64,
        s: &SeaFrame,
        ensure: &mut dyn FnMut(&str) -> bool,
        d: &mut impl Dice,
    ) -> Vec<Cue> {
        let mut out = vec![];
        let step = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        if !s.paused {
            self.t += step;
        }
        if !self.on {
            self.gull_in = between(d, 2.0, GULL_GAP_S[0]);
        }
        self.on = true;
        let state = sea_state(s.wind, &s.weather);
        for (name, (v, p)) in [
            (SWELL.0, swell_bed(state, self.t)),
            (WASH.0, wash_bed(s.way, state, self.t)),
            (RIGGING.0, rigging_bed(s.wind, s.gust, &s.weather)),
        ] {
            if ensure(name) {
                out.push(Cue::SetBed { name, clip: (v > 0.002).then(|| name.to_string()), volume: v, pitch: p });
            }
        }
        if s.paused || step == 0.0 {
            return out;
        }
        if gulls_about(s.near_land, s.night, &s.weather) {
            self.gull_in -= step;
            if self.gull_in <= 0.0 {
                let az = between(d, -PI, PI);
                let dist = between(d, 25.0, 70.0);
                let h = between(d, 12.0, 30.0);
                let gulls = scape_sfx("gull");
                let shot = |k: f64, d: &mut _| SeaShot::Gull {
                    clip: pick(d, &gulls).to_string(),
                    az,
                    d: dist,
                    h,
                    k,
                    volume: between(d, 0.35, 0.6),
                    pitch: between(d, 0.92, 1.08),
                };
                let first = shot(1.0, d);
                out.extend(Self::gull(&first, s.ear));
                if d.roll() < GULL_PAIR {
                    let at = self.t + between(d, 0.5, 1.6);
                    // the second gull's clip and level are drawn when it falls due, as the JS's closure draws them
                    self.due.push((
                        at,
                        SeaShot::Gull { clip: String::new(), az, d: dist, h, k: 0.9, volume: 0.0, pitch: 0.0 },
                    ));
                }
                self.gull_in = between(d, GULL_GAP_S[0], GULL_GAP_S[1]);
            }
        } else {
            self.gull_in = between(d, 2.0, GULL_GAP_S[0]);
        }
        if let Some(minute) = s.minute.filter(|m| m.is_finite()) {
            if let Some(lm) = self.last_minute {
                let dm = ((minute - lm) % 1440.0 + 1440.0 + 720.0) % 1440.0 - 720.0;
                if dm.abs() <= 30.0 {
                    self.pace += (dm / step - self.pace) * (step / BELL_PACE_TAU_S).min(1.0);
                }
                let half = (minute / 30.0).floor();
                let since = self.last_bell_t.map_or(f64::INFINITY, |b| self.t - b);
                if ((half - (lm / 30.0).floor()) % 48.0 + 48.0) % 48.0 == 1.0
                    && self.pace <= BELL_MAX_PACE
                    && since >= BELL_MIN_REAL_S
                {
                    self.last_bell_t = Some(self.t);
                    for k in bell_strokes(watch_bells((half * 30.0) % 1440.0)) {
                        self.due.push((self.t + k, SeaShot::Bell));
                    }
                }
            }
            self.last_minute = Some(minute);
        }
        if !self.due.is_empty() {
            let t = self.t;
            let (now, later): (Vec<_>, Vec<_>) =
                std::mem::take(&mut self.due).into_iter().partition(|(at, _)| *at <= t);
            self.due = later;
            for (_, shot) in now {
                match shot {
                    SeaShot::Bell => {
                        let b = s.bow.unwrap_or(s.fwd);
                        let l = b[0].hypot(b[2]);
                        let l = if l == 0.0 { 1.0 } else { l };
                        let h = [b[0] / l, 0.0, b[2] / l];
                        let pos = [s.ear[0] + h[0] * 3.0, s.ear[1] + 2.5, s.ear[2] + h[2] * 3.0];
                        out.push(play3d(Clip::Index(BELL_CLIP), pos, 0.4, BELL_PITCH, 6.0, 300.0, SEA_FAR));
                    }
                    SeaShot::Gull { az, d: dist, h, k, .. } => {
                        let gulls = scape_sfx("gull");
                        let g = SeaShot::Gull {
                            clip: pick(d, &gulls).to_string(),
                            az,
                            d: dist,
                            h,
                            k,
                            volume: between(d, 0.35, 0.6),
                            pitch: between(d, 0.92, 1.08),
                        };
                        out.extend(Self::gull(&g, s.ear));
                    }
                }
            }
        }
        out
    }
    /// Off the deck: the beds faded, the far shots let go, the clocks forgotten.
    pub fn stop(&mut self) -> Vec<Cue> {
        self.last_minute = None;
        self.due.clear();
        self.gull_in = 0.0;
        self.pace = NORMAL_PACE;
        if !std::mem::take(&mut self.on) {
            return vec![];
        }
        let mut out: Vec<Cue> = [SWELL.0, WASH.0, RIGGING.0]
            .into_iter()
            .map(|name| Cue::SetBed { name, clip: None, volume: 0.0, pitch: 1.0 })
            .collect();
        out.push(Cue::FadeFar(SEA_FAR));
        out
    }
}

// ---- the land (src/systems/soundscape/worldAir.js) ----

pub const SURF_NAME: &str = "shore:surf";
pub const SURF_MAX: f64 = 0.3;
pub const SURF_REACH: f64 = 220.0;
pub const SURF_FULL: f64 = 8.0;
pub const SURF_FLOOR: f64 = 0.22;
pub const LAP_NAME: &str = "shore:lap";
pub const LAP_MAX: f64 = 0.16;
pub const LAP_REACH: f64 = 14.0;
pub const LAP_STATE: f64 = 0.45;
pub const CRASH_REACH: f64 = 90.0;
pub const CRASH_PEAK_S: [f64; 2] = [0.83, 1.0];
pub const BREAKER_PERIOD: [f64; 2] = [7.0, 11.0];
pub const BREAKER_CURL_S: f64 = 1.0;
pub const BREAKER_RUN: f64 = 0.45;
pub const SURF_REF: f64 = 12.0;

/// src/systems/soundscape/worldAir.js surfReach.
pub fn surf_reach(d: f64) -> f64 {
    if !d.is_finite() || d >= SURF_REACH {
        return 0.0;
    }
    if d <= SURF_FULL {
        return 1.0;
    }
    let fall = 1.0 / (1.0 + ((d - SURF_FULL) / 25.0).powf(1.5));
    fall * ((SURF_REACH - d) / 40.0).min(1.0)
}
/// src/systems/soundscape/worldAir.js breakerAt.
pub fn breaker_at(u: f64, period: f64) -> f64 {
    let t = if u.is_nan() { 0.0 } else { u.max(0.0) };
    if t < BREAKER_CURL_S {
        return SURF_FLOOR + (1.0 - SURF_FLOOR) * (t / BREAKER_CURL_S).powi(2);
    }
    let run = (period * BREAKER_RUN).max(0.5);
    SURF_FLOOR + (1.0 - SURF_FLOOR) * (-(t - BREAKER_CURL_S) / (run / 3.0)).exp()
}
/// src/systems/soundscape/worldAir.js surfGain.
pub fn surf_gain(dist: f64, state: f64, env: f64) -> f64 {
    SURF_MAX * surf_reach(dist) * (0.4 + 0.6 * clamp01(state)) * clamp01(env)
}
/// src/systems/soundscape/worldAir.js surfEdgeGain.
pub fn surf_edge_gain(dist: f64, state: f64, env: f64) -> f64 {
    if dist < SURF_REACH {
        SURF_MAX * ((SURF_REACH - dist) / 40.0).min(1.0) * (0.4 + 0.6 * clamp01(state)) * clamp01(env)
    } else {
        0.0
    }
}
/// src/systems/soundscape/worldAir.js lapGain.
pub fn lap_gain(dist: f64, state: f64) -> f64 {
    if dist < LAP_REACH && clamp01(state) < LAP_STATE {
        LAP_MAX * (1.0 - dist / LAP_REACH) * (1.0 - clamp01(state) / LAP_STATE)
    } else {
        0.0
    }
}

/// A wild voice: its kind, gap, distance, lift and volume ranges, its chorus.
#[derive(Clone, Debug, PartialEq)]
pub struct WildVoice {
    pub kind: &'static str,
    pub gap: [f64; 2],
    pub dist: [f64; 2],
    pub lift: [f64; 2],
    pub volume: [f64; 2],
    pub chorus: u32,
    pub id: String,
}
const fn wv(
    kind: &'static str,
    gap: [f64; 2],
    dist: [f64; 2],
    lift: [f64; 2],
    volume: [f64; 2],
    chorus: u32,
) -> (&'static str, [f64; 2], [f64; 2], [f64; 2], [f64; 2], u32) {
    (kind, gap, dist, lift, volume, chorus)
}
type WildRow = (&'static str, [f64; 2], [f64; 2], [f64; 2], [f64; 2], u32);
const CROW: WildRow = wv("crow", [25.0, 70.0], [20.0, 60.0], [8.0, 20.0], [0.3, 0.5], 0);
const CROW_OFTEN: WildRow = wv("crow", [14.0, 40.0], [18.0, 55.0], [8.0, 20.0], [0.3, 0.5], 0);
const OWL: WildRow = wv("owl", [25.0, 60.0], [18.0, 55.0], [6.0, 12.0], [0.2, 0.32], 0);
const OWL_SELDOM: WildRow = wv("owl", [60.0, 150.0], [25.0, 60.0], [6.0, 12.0], [0.18, 0.28], 0);
const WOLF: WildRow = wv("howl", [90.0, 240.0], [160.0, 420.0], [10.0, 30.0], [0.4, 0.6], 0);
const WOLF_OFTEN: WildRow = wv("howl", [45.0, 120.0], [140.0, 380.0], [10.0, 30.0], [0.4, 0.65], 0);
const JACKAL: WildRow = wv("jackal", [120.0, 300.0], [180.0, 420.0], [5.0, 15.0], [0.3, 0.45], 0);
const FROG_DAY: WildRow = wv("frog", [8.0, 25.0], [6.0, 28.0], [-0.5, 0.0], [0.3, 0.5], 1);
const FROG_NIGHT: WildRow = wv("frog", [1.5, 6.0], [5.0, 30.0], [-0.5, 0.0], [0.3, 0.55], 3);
const FROG_SELDOM: WildRow = wv("frog", [10.0, 30.0], [8.0, 30.0], [-0.5, 0.0], [0.3, 0.45], 2);

/// src/systems/soundscape/worldAir.js WILD: (day, night, marsh) by climate.
fn wild(climate: i32) -> Option<(&'static [WildRow], &'static [WildRow], bool)> {
    Some(match climate {
        231 => (&[CROW], &[OWL, WOLF], false),
        230 => (&[CROW], &[OWL, WOLF_OFTEN], false),
        226 => (&[CROW], &[WOLF_OFTEN, OWL_SELDOM], false),
        232 => (&[CROW_OFTEN], &[OWL, WOLF_OFTEN], false),
        228 | 227 => (&[FROG_DAY], &[FROG_NIGHT, OWL_SELDOM], true),
        229 => (&[CROW], &[FROG_SELDOM, OWL_SELDOM], false),
        224 | 225 => (&[], &[JACKAL], false),
        _ => return None,
    })
}
pub const MARSH_NAME: &str = "wild:marsh";
pub const MARSH_DAY: f64 = 0.08;
pub const MARSH_NIGHT: f64 = 0.13;
pub const TOWN_WILD_GAP: f64 = 3.0;
pub const TOWN_WILD_FAR: f64 = 1.6;

/// The time and the place the wild's law reads.
#[derive(Clone, Debug, Default)]
pub struct WildNow<'a> {
    pub night: bool,
    pub weather: &'a str,
    pub winter: bool,
    pub in_town: bool,
}

/// src/systems/soundscape/worldAir.js wildVoicesFor.
pub fn wild_voices_for(climate: i32, n: &WildNow) -> Vec<WildVoice> {
    let Some((day, night, _)) = wild(climate) else { return vec![] };
    let mut out = vec![];
    let wet = n.weather == "rain" || n.weather == "thunder";
    for (i, &(kind, gap, dist, lift, volume, chorus)) in (if n.night { night } else { day }).iter().enumerate() {
        let frog = kind == "frog";
        if frog && (n.winter || n.weather == "snow") {
            continue;
        }
        if !frog && wet && kind != "howl" {
            continue;
        }
        if n.weather == "thunder" && !frog {
            continue;
        }
        if n.in_town && (frog || kind == "howl" || kind == "jackal") {
            continue;
        }
        let k = (if frog && wet { 0.5 } else { 1.0 }) * if n.in_town { TOWN_WILD_GAP } else { 1.0 };
        let far = if n.in_town { TOWN_WILD_FAR } else { 1.0 };
        out.push(WildVoice {
            kind,
            gap: [gap[0] * k, gap[1] * k],
            dist: [dist[0] * far, dist[1] * far],
            lift,
            volume,
            chorus,
            id: format!("{}:{i}", if n.night { "night" } else { "day" }),
        });
    }
    out
}
/// src/systems/soundscape/worldAir.js marshGain.
pub fn marsh_gain(climate: i32, n: &WildNow) -> f64 {
    match wild(climate) {
        Some((_, _, true)) if !n.in_town && !n.winter && n.weather != "snow" => {
            (if n.night { MARSH_NIGHT } else { MARSH_DAY }) * if n.weather == "thunder" { 0.4 } else { 1.0 }
        }
        _ => 0.0,
    }
}

pub const MURMUR_NAME: &str = "town:murmur";
pub const MURMUR_TWIN: &str = "town:murmur:2";
pub const MURMUR_TWIN_PITCH: f64 = 0.917;
pub const TAVERN_NAME: &str = "town:tavern";
pub const SMITHY_REACH: f64 = 45.0;
pub const TAVERN_REACH: f64 = 35.0;
pub const TAVERN_REF: f64 = 4.0;

fn in_hours(h: f64, from: f64, to: f64) -> bool {
    if from <= to {
        h >= from && h < to
    } else {
        h >= from || h < to
    }
}
fn hour24(h: f64) -> f64 {
    (h % 24.0 + 24.0) % 24.0
}
/// src/systems/soundscape/worldAir.js murmurGain.
pub fn murmur_gain(hour: f64, blocks: f64, weather: &str) -> f64 {
    let h = hour24(hour);
    let (max, open, close, busy) = (0.22, 6.5, 21.5, [10.0, 17.0]);
    if h < open || h >= close {
        return 0.0;
    }
    let busyness = if h < busy[0] {
        (h - open) / (busy[0] - open)
    } else if h <= busy[1] {
        1.0
    } else {
        (close - h) / (close - busy[1])
    };
    let blocks = if blocks.is_finite() && blocks != 0.0 { blocks } else { 1.0 };
    let size = clamp01(blocks / 16.0).sqrt();
    let w = match weather {
        "rain" => 0.45,
        "thunder" => 0.2,
        "snow" => 0.6,
        _ => 1.0,
    };
    max * clamp01(busyness) * size * w
}
/// src/systems/soundscape/worldAir.js smithAtWork.
pub fn smith_at_work(hour: f64) -> bool {
    in_hours(hour24(hour), 7.0, 19.0)
}
/// src/systems/soundscape/worldAir.js tavernGain.
pub fn tavern_gain(hour: f64) -> f64 {
    let h = hour24(hour);
    if in_hours(h, 17.0, 2.0) {
        0.5
    } else if in_hours(h, 2.0, 10.0) {
        0.03
    } else {
        0.18
    }
}

pub const WORLD_AIR_FAR: &str = "worldAir";
fn wild_clips(kind: &str) -> Vec<String> {
    scape_sfx(match kind {
        "jackal" => "howl",
        k => k,
    })
}
fn wild_pitch(kind: &str) -> [f64; 2] {
    match kind {
        "crow" => [0.9, 1.1],
        "owl" => [0.94, 1.06],
        "howl" => [0.9, 1.05],
        "jackal" => [1.25, 1.45],
        _ => [0.85, 1.2],
    }
}

/// src/systems/soundscape/worldAir.js's WorldFrame.
#[derive(Clone, Debug, Default)]
pub struct WorldFrame {
    pub ear: [f64; 3],
    pub climate: i32,
    pub night: bool,
    pub hour: f64,
    pub weather: String,
    pub wind: f64,
    pub winter: bool,
    pub in_town: bool,
    pub town_blocks: f64,
    /// the sea's nearest edge: distance, its bearing [x, z], its place.
    pub shore: Option<(f64, Option<[f64; 2]>, Option<[f64; 3]>)>,
    pub smithies: Vec<[f64; 3]>,
    pub taverns: Vec<[f64; 3]>,
    pub paused: bool,
}

struct Due {
    at: f64,
    anvil: bool,
    cue: Cue,
}

/// src/systems/soundscape/worldAir.js createWorldAir.
pub struct WorldAir {
    pub on: bool,
    wave_t: f64,
    period: f64,
    wild_in: Vec<(String, f64)>,
    anvil_left: i64,
    anvil_next: f64,
    due: Vec<Due>,
    t: f64,
}

impl Default for WorldAir {
    fn default() -> Self {
        Self {
            on: false,
            wave_t: 0.0,
            period: BREAKER_PERIOD[0],
            wild_in: vec![],
            anvil_left: 0,
            anvil_next: 0.0,
            due: vec![],
            t: 0.0,
        }
    }
}

fn near(ear: [f64; 3], list: &[[f64; 3]], reach: f64) -> Option<[f64; 3]> {
    let mut best = None;
    let mut bd = reach;
    for p in list {
        let d = (p[0] - ear[0]).hypot(p[2] - ear[2]);
        if d < bd {
            bd = d;
            best = Some(*p);
        }
    }
    best
}

fn bed(name: &'static str, clip: &str, volume: f64, pitch: f64) -> Cue {
    Cue::SetBed { name, clip: (volume > 0.002).then(|| clip.to_string()), volume, pitch }
}
fn bed3d(name: &'static str, clip: &str, pos: Option<[f64; 3]>, volume: f64, r: f64, max: f64) -> Cue {
    Cue::SetBed3d {
        name,
        clip: (volume > 0.002 && pos.is_some()).then(|| clip.to_string()),
        pos,
        volume,
        ref_distance: r,
        max_distance: max,
    }
}

impl WorldAir {
    /// A frame on land. `ensure(bed)` the app's: the bed stands (for the town's two, made out of the people's voices).
    pub fn frame(
        &mut self,
        dt: f64,
        w: &WorldFrame,
        ensure: &mut dyn FnMut(&str) -> bool,
        d: &mut impl Dice,
    ) -> Vec<Cue> {
        let mut out = vec![];
        let step = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        if !w.paused {
            self.t += step;
        }
        self.on = true;
        let state = sea_state(w.wind, &w.weather);
        let shore = w.shore.filter(|s| s.0.is_finite());
        match shore.filter(|s| surf_reach(s.0) > 0.0) {
            Some((sd, dir, at)) => {
                if !w.paused {
                    self.wave_t += step;
                }
                let edge = at.or_else(|| dir.map(|v| [w.ear[0] + v[0] * sd, w.ear[1] - 1.0, w.ear[2] + v[1] * sd]));
                let dist = at.map_or(sd, |a| (a[0] - w.ear[0]).hypot(a[2] - w.ear[2]));
                if self.wave_t >= self.period {
                    self.wave_t -= self.period;
                    self.period = between(d, BREAKER_PERIOD[0], BREAKER_PERIOD[1]) * (1.0 - 0.33 * state);
                    if let (true, Some(e)) = (dist < CRASH_REACH, edge) {
                        let crashes = scape_sfx("shoreCrash");
                        let k = (crashes.len() - 1).min((d.roll() * crashes.len() as f64).floor() as usize);
                        // the pitch is drawn when the crash falls due in the JS; drawn here with its place
                        self.due.push(Due {
                            at: self.t + (BREAKER_CURL_S - CRASH_PEAK_S[k]).max(0.0),
                            anvil: false,
                            cue: play3d(
                                Clip::key(&crashes[k]),
                                e,
                                0.35 + 0.5 * state,
                                f64::NAN,
                                12.0,
                                260.0,
                                WORLD_AIR_FAR,
                            ),
                        });
                    }
                }
                if ensure(SURF_NAME) {
                    let env = breaker_at(self.wave_t, self.period);
                    let g = if edge.is_some() { surf_edge_gain(dist, state, env) } else { 0.0 };
                    out.push(bed3d(SURF_NAME, SURF_NAME, edge, g, SURF_REF, SURF_REACH + 60.0));
                    out.push(bed(
                        SURF_NAME,
                        SURF_NAME,
                        if edge.is_some() { 0.0 } else { surf_gain(dist, state, env) },
                        1.0,
                    ));
                }
                if ensure(LAP_NAME) {
                    out.push(bed(LAP_NAME, LAP_NAME, lap_gain(dist, state), 1.0));
                }
            }
            None => {
                out.push(bed(SURF_NAME, SURF_NAME, 0.0, 1.0));
                out.push(bed3d(SURF_NAME, SURF_NAME, None, 0.0, 1.0, 1.0));
                out.push(bed(LAP_NAME, LAP_NAME, 0.0, 1.0));
            }
        }
        let now = WildNow { night: w.night, weather: &w.weather, winter: w.winter, in_town: w.in_town };
        let mut keep = vec![];
        for v in wild_voices_for(w.climate, &now) {
            let id = format!("{}|{}", w.climate, v.id);
            let mut left = match self.wild_in.iter().find(|(k, _)| *k == id) {
                Some((_, l)) => *l,
                None => between(d, v.gap[0] * 0.3, v.gap[0]),
            };
            if !w.paused {
                left -= step;
            }
            if left <= 0.0 {
                let az = between(d, -PI, PI);
                let dist = between(d, v.dist[0], v.dist[1]);
                let lift = between(d, v.lift[0], v.lift[1]);
                let pos = [w.ear[0] + az.sin() * dist, w.ear[1] + lift, w.ear[2] + az.cos() * dist];
                let calls = if v.chorus > 0 { 1 + (d.roll() * v.chorus as f64).floor() as u32 } else { 1 };
                let clips = wild_clips(v.kind);
                for k in 0..calls {
                    let clip = pick(d, &clips).to_string();
                    let pr = wild_pitch(v.kind);
                    let pitch = between(d, pr[0], pr[1]);
                    let vol = between(d, v.volume[0], v.volume[1]);
                    if k == 0 {
                        let r = if v.kind == "howl" || v.kind == "jackal" { 60.0 } else { 10.0 };
                        out.push(play3d(Clip::Key(clip), pos, vol, pitch, r, 900.0, WORLD_AIR_FAR));
                    } else {
                        let p = [pos[0] + between(d, -6.0, 6.0), pos[1], pos[2] + between(d, -6.0, 6.0)];
                        let at = self.t + between(d, 0.15, 0.9) * k as f64;
                        self.due.push(Due {
                            at,
                            anvil: false,
                            cue: play3d(Clip::Key(clip), p, vol * 0.85, pitch, 10.0, 900.0, WORLD_AIR_FAR),
                        });
                    }
                }
                left = between(d, v.gap[0], v.gap[1]);
            }
            keep.push((id, left));
        }
        self.wild_in = keep;
        let marsh = marsh_gain(w.climate, &now);
        if marsh <= 0.0 || ensure(MARSH_NAME) {
            out.push(bed(MARSH_NAME, MARSH_NAME, marsh, 1.0));
        }
        let towned = w.in_town && {
            let (m, t) = (ensure(MURMUR_NAME), ensure(TAVERN_NAME));
            m && t
        };
        let murmur =
            if towned { murmur_gain(w.hour, w.town_blocks, &w.weather) * std::f64::consts::FRAC_1_SQRT_2 } else { 0.0 };
        out.push(bed(MURMUR_NAME, MURMUR_NAME, murmur, 1.0));
        out.push(bed(MURMUR_TWIN, MURMUR_NAME, murmur, MURMUR_TWIN_PITCH));
        let tavern = if towned { near(w.ear, &w.taverns, TAVERN_REACH) } else { None };
        let tg = tavern.map_or(0.0, |_| tavern_gain(w.hour) * if w.weather == "thunder" { 0.7 } else { 1.0 });
        out.push(bed3d(
            TAVERN_NAME,
            TAVERN_NAME,
            tavern.map(|t| [t[0], t[1] + 1.0, t[2]]),
            tg,
            TAVERN_REF,
            TAVERN_REACH + 15.0,
        ));
        let smithy = if w.in_town && smith_at_work(w.hour) { near(w.ear, &w.smithies, SMITHY_REACH) } else { None };
        match smithy {
            Some(sm) if !w.paused => {
                self.anvil_next -= step;
                if self.anvil_next <= 0.0 {
                    if self.anvil_left <= 0 {
                        self.anvil_left = crate::made::js_round(between(d, 3.0, 9.0)) as i64;
                    }
                    let anvil = scape_sfx("anvil");
                    let at = [sm[0], sm[1] + 1.0, sm[2]];
                    let vol = between(d, 0.45, 0.65);
                    let pitch = between(d, 0.96, 1.04);
                    out.push(play3d(Clip::key(&anvil[0]), at, vol, pitch, 6.0, SMITHY_REACH + 30.0, WORLD_AIR_FAR));
                    self.anvil_left -= 1;
                    self.anvil_next = if self.anvil_left > 0 { between(d, 0.55, 0.8) } else { between(d, 5.0, 16.0) };
                    if self.anvil_left <= 0 && d.roll() < 0.25 {
                        let when = self.t + between(d, 5.0, 16.0) * 0.5;
                        self.due.push(Due {
                            at: when,
                            anvil: true,
                            cue: play3d(Clip::key(&anvil[1]), at, 0.5, 1.0, 6.0, SMITHY_REACH + 30.0, WORLD_AIR_FAR),
                        });
                    }
                }
            }
            Some(_) => {}
            None => {
                self.anvil_left = 0;
                self.anvil_next = between(d, 0.5, 3.0);
                self.due.retain(|x| !x.anvil);
            }
        }
        if !self.due.is_empty() {
            let t = self.t;
            let (ready, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.due).into_iter().partition(|x| x.at <= t);
            self.due = later;
            for mut x in ready {
                if let Cue::Play3d { opts, .. } = &mut x.cue {
                    if opts.pitch.is_some_and(f64::is_nan) {
                        opts.pitch = Some(between(d, 0.94, 1.06));
                    }
                }
                out.push(x.cue);
            }
        }
        out
    }

    /// Every other frame: the beds off, the far shots let go.
    pub fn stop(&mut self) -> Vec<Cue> {
        self.wild_in.clear();
        self.due.clear();
        self.anvil_left = 0;
        self.anvil_next = 0.0;
        if !std::mem::take(&mut self.on) {
            return vec![];
        }
        let mut out: Vec<Cue> = [SURF_NAME, LAP_NAME, MARSH_NAME, MURMUR_NAME, MURMUR_TWIN]
            .into_iter()
            .map(|name| Cue::SetBed { name, clip: None, volume: 0.0, pitch: 1.0 })
            .collect();
        for name in [SURF_NAME, TAVERN_NAME] {
            out.push(Cue::SetBed3d { name, clip: None, pos: None, volume: 0.0, ref_distance: 0.0, max_distance: 0.0 });
        }
        out.push(Cue::FadeFar(WORLD_AIR_FAR));
        out
    }
}
