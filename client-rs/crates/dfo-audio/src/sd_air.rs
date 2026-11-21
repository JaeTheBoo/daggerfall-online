//! The Shattered Hour's air (src/scenes/superDungeon/sdAir.js): four beds made from DAGGER.SND's own clips (the
//! Works' tick and tock, the Orrery's hum, the void's wind, the arena's gears), the void's breathing, and the far
//! events (a toll, a clunk, a moan, a grind) laid on the Hour's clock so every screen hears the same at the same time.
//! Hearing decides nothing.

use crate::made::{add_voice, level, lowpass_loop, rms, VoiceOpts};

/// DAGGER.SND's own: the Orrery's clunk (Parry6), the gears' grind, the ship's bell, the deep moan.
pub const CLUNK: i64 = 433;
pub const GRIND: i64 = 68;
pub const BELL: i64 = 107;
pub const MOAN: i64 = 66;

/// The beds: each its loop name, its made clip, its level (and the void's pitch and breath).
pub const VOID_LOOP: &str = "sdair:void";
pub const VOID_CLIP: &str = "sd:void";
pub const VOID_VOLUME: f64 = 0.26;
pub const VOID_PITCH: f64 = 0.55;
pub const VOID_BREATH_TURNS: f64 = 24.0;
pub const VOID_DEPTH: f64 = 0.4;
pub const WORKS_LOOP: &str = "sdair:works";
pub const WORKS_CLIP: &str = "sd:works";
pub const WORKS_VOLUME: f64 = 0.2;
pub const WORKS_DUCK: f64 = 0.25;
pub const HUM_LOOP: &str = "sdair:hum";
pub const HUM_CLIP: &str = "sd:hum";
pub const HUM_VOLUME: f64 = 0.7;
pub const HUM_REF: f64 = 8.0;
pub const HUM_MAX: f64 = 50.0;
pub const GEARS_LOOP: &str = "sdair:gears";
pub const GEARS_CLIP: &str = "sd:gears";
pub const GEARS_VOLUME: f64 = 0.5;
pub const GEARS_PITCH: f64 = 0.55;
pub const GEARS_REF: f64 = 12.0;
pub const GEARS_MAX: f64 = 70.0;
/// Where the hum and the gears stand (the dungeon's frame): over the Orrery's centre, under the arena's.
pub const HUM_AT: [f64; 3] = [25.6, 3.0, 67.6];
pub const GEARS_AT: [f64; 3] = [25.6, -1.0, 271.6];
/// The far events' name, their source's distance from the ear (m), and the longest gap the events are caught up over.
pub const SD_AIR_FAR: &str = "sdAir";
pub const SOURCE_M: f64 = 13.0;
pub const AIR_BACKLOG_S: f64 = 2.0;
/// The Hour's sky period (s).
pub const SD_SKY_PERIOD: f64 = 720.0;

/// The made sounds' rate, lengths (s) and levels (RMS).
pub const SD_AIR_RATE: f64 = 22050.0;
pub const SD_WORKS_SECONDS: f64 = 2.0;
pub const SD_HUM_SECONDS: f64 = 8.0;
pub const SD_VOID_SECONDS: f64 = 23.0;
pub const SD_GEARS_SECONDS: f64 = 13.0;
const WORKS_RMS: f64 = 0.05;
const HUM_RMS: f64 = 0.06;
/// The works' tick and tock (the clunk's ratio).
pub const SD_WORKS_TICK: [f64; 2] = [0.8, 0.6];
/// DAGGER.SND's rate.
pub const SND_RATE: f64 = 11025.0;

/// An event kind: its slot (s), its share sounding, its clip, its loudness and pitch spans, its height over the ear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventKind {
    pub key: &'static str,
    pub slot: f64,
    pub chance: f64,
    pub clip: i64,
    pub volume: [f64; 2],
    pub pitch: [f64; 2],
    pub lift: f64,
}
/// SD_AIR_EVENTS, in the JS's order (the salt is the order).
pub const SD_AIR_EVENTS: [EventKind; 4] = [
    EventKind {
        key: "toll",
        slot: 24.0,
        chance: 0.5,
        clip: BELL,
        volume: [0.25, 0.45],
        pitch: [0.38, 0.5],
        lift: 20.0,
    },
    EventKind {
        key: "gear",
        slot: 12.0,
        chance: 0.45,
        clip: CLUNK,
        volume: [0.2, 0.35],
        pitch: [0.55, 0.85],
        lift: -25.0,
    },
    EventKind {
        key: "moan",
        slot: 30.0,
        chance: 0.4,
        clip: MOAN,
        volume: [0.2, 0.35],
        pitch: [0.45, 0.6],
        lift: -15.0,
    },
    EventKind {
        key: "grind",
        slot: 36.0,
        chance: 0.5,
        clip: GRIND,
        volume: [0.15, 0.3],
        pitch: [0.3, 0.42],
        lift: 35.0,
    },
];

/// The seeded hash, [0, 1).
pub fn hash01(n: i32) -> f64 {
    let mut x = (n ^ 0x51ed270b).wrapping_mul(0x85ebca6bu32 as i32) as u32;
    x ^= x >> 13;
    x = x.wrapping_mul(0xc2b2ae35);
    x ^= x >> 16;
    f64::from(x) / 4294967296.0
}
fn span(r: [f64; 2], u: f64) -> f64 {
    r[0] + (r[1] - r[0]) * u
}
fn buf(rate: f64, seconds: f64) -> Vec<f32> {
    vec![0.0; (rate * seconds).round() as usize]
}
fn wrapped(ratio: f64, offset: f64, gain: f64) -> VoiceOpts<'static> {
    VoiceOpts { ratio, offset, gain, wrap: true, ..VoiceOpts::default() }
}

/// buildHourWorks: the tick on the second's start, the tock half a loop on, the grind faint, darkened.
pub fn build_hour_works(clunk: Option<&[f32]>, grind: Option<&[f32]>, src_rate: f64) -> Vec<f32> {
    let (rate, s) = (SD_AIR_RATE, SD_WORKS_SECONDS);
    let mut out = buf(rate, s);
    if clunk.is_some_and(|c| !c.is_empty()) {
        add_voice(&mut out, rate, clunk, src_rate, wrapped(SD_WORKS_TICK[0], 0.0, 1.0));
        add_voice(&mut out, rate, clunk, src_rate, wrapped(SD_WORKS_TICK[1], s / 2.0, 0.8));
    }
    if grind.is_some_and(|g| !g.is_empty()) {
        add_voice(&mut out, rate, grind, src_rate, wrapped(0.5, s * 0.3, 0.12));
    }
    lowpass_loop(&mut out, rate, 2500.0);
    level(&mut out, WORKS_RMS);
    out
}

/// buildOrreryHum: the bell slowed to a drone with its fifth and octave, darkened, two swells a loop.
pub fn build_orrery_hum(bell: Option<&[f32]>, src_rate: f64) -> Vec<f32> {
    let (rate, s) = (SD_AIR_RATE, SD_HUM_SECONDS);
    let mut out = buf(rate, s);
    if bell.is_some_and(|b| !b.is_empty()) {
        add_voice(&mut out, rate, bell, src_rate, wrapped(0.25, 0.0, 1.0));
        add_voice(&mut out, rate, bell, src_rate, wrapped(0.375, s * 0.34, 0.6));
        add_voice(&mut out, rate, bell, src_rate, wrapped(0.5, s * 0.64, 0.4));
    }
    lowpass_loop(&mut out, rate, 700.0);
    let n = out.len() as f64;
    for (i, v) in out.iter_mut().enumerate() {
        let k = 1.0 - 0.25 * (0.5 - 0.5 * ((2.0 * std::f64::consts::PI * 2.0 * i as f64) / n).cos());
        *v = (f64::from(*v) * k) as f32;
    }
    level(&mut out, HUM_RMS);
    out
}

/// layBed's options.
#[derive(Clone, Copy, Debug)]
pub struct Bed {
    pub seconds: f64,
    pub n: u32,
    pub pitch: f64,
    pub spread: f64,
    pub seed: i32,
    pub hz: f64,
    pub fade: f64,
}
/// layBed: one voice laid over itself round a loop at a spread of pitches, each pass faded, darkened, at the voice's
/// own level.
pub fn lay_bed(voice: Option<&[f32]>, src_rate: f64, b: Bed) -> Vec<f32> {
    let rate = SD_AIR_RATE;
    let mut out = buf(rate, b.seconds);
    let Some(v) = voice.filter(|v| !v.is_empty()) else { return out };
    for i in 0..b.n as i32 {
        let ratio = b.pitch * (1.0 + b.spread * (hash01(b.seed.wrapping_add(i * 7)) * 2.0 - 1.0));
        let len = v.len() as f64 / src_rate / ratio;
        let o = VoiceOpts {
            ratio,
            offset: ((f64::from(i) + hash01(b.seed.wrapping_add(i * 7 + 3))) / f64::from(b.n)) * b.seconds,
            gain: 0.6 + 0.4 * hash01(b.seed.wrapping_add(i * 7 + 5)),
            wrap: true,
            fade_in: len * b.fade,
            fade_out: len * b.fade,
            ..VoiceOpts::default()
        };
        add_voice(&mut out, rate, Some(v), src_rate, o);
    }
    lowpass_loop(&mut out, rate, b.hz);
    level(&mut out, rms(v));
    out
}
/// buildVoidWind: the deep moan laid round SD_VOID_SECONDS.
pub fn build_void_wind(moan: Option<&[f32]>, src_rate: f64) -> Vec<f32> {
    let b = Bed {
        seconds: SD_VOID_SECONDS,
        n: 12,
        pitch: VOID_PITCH,
        spread: 0.12,
        seed: 0x766f6964,
        hz: 900.0,
        fade: 0.4,
    };
    lay_bed(moan, src_rate, b)
}
/// buildArenaGears: the grind laid round SD_GEARS_SECONDS, low.
pub fn build_arena_gears(grind: Option<&[f32]>, src_rate: f64) -> Vec<f32> {
    let b = Bed {
        seconds: SD_GEARS_SECONDS,
        n: 9,
        pitch: GEARS_PITCH,
        spread: 0.08,
        seed: 0x67656172,
        hz: 1400.0,
        fade: 0.4,
    };
    lay_bed(grind, src_rate, b)
}

/// A far event: when (the Hour's clock, s), its kind, clip, loudness, pitch, bearing and height over the ear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirEvent {
    pub t: f64,
    pub kind: &'static str,
    pub clip: i64,
    pub volume: f64,
    pub pitch: f64,
    pub az: f64,
    pub lift: f64,
}
/// sdAirEvents: the events in (from, to] on the Hour's clock (unwrapped), in time order.
pub fn sd_air_events(from: f64, to: f64) -> Vec<AirEvent> {
    let mut out = Vec::new();
    if !from.is_finite() || !to.is_finite() || to <= from {
        return out;
    }
    for (salt0, e) in SD_AIR_EVENTS.iter().enumerate() {
        let salt = salt0 as i32 + 1;
        let n = (SD_SKY_PERIOD / e.slot).round() as i64;
        let k0 = ((from - e.slot) / e.slot).floor() as i64;
        let k1 = (to / e.slot).floor() as i64;
        for k in k0..=k1 {
            let base = k as f64 * e.slot;
            let s = (((k % n) + n) % n) as i32;
            let h = |j: i32| hash01(s * 97 + salt * 13 + j);
            if h(0) >= e.chance {
                continue;
            }
            let t = base + h(1) * (e.slot - 2.0);
            if !(t > from && t <= to) {
                continue;
            }
            out.push(AirEvent {
                t,
                kind: e.key,
                clip: e.clip,
                volume: span(e.volume, h(2)),
                pitch: span(e.pitch, h(3)),
                az: (h(4) * 2.0 - 1.0) * std::f64::consts::PI,
                lift: e.lift,
            });
        }
    }
    out.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    out
}

/// sdAirWindGain: the void's wind at `seconds`, breathing between (1 - depth) and its full level.
pub fn sd_air_wind_gain(seconds: f64) -> f64 {
    let u = ((((seconds % SD_SKY_PERIOD) + SD_SKY_PERIOD) % SD_SKY_PERIOD) / SD_SKY_PERIOD)
        * VOID_BREATH_TURNS
        * 2.0
        * std::f64::consts::PI;
    VOID_VOLUME * (1.0 - VOID_DEPTH * (0.5 - 0.5 * u.sin()))
}
/// airSourceAt (src/scenes/deadlandsAir.js): where an event at bearing `az` and height `lift` sounds about the ear.
pub fn air_source_at(ear: [f64; 3], az: f64, lift: f64) -> [f64; 3] {
    [ear[0] + az.sin() * SOURCE_M, ear[1] + lift, ear[2] - az.cos() * SOURCE_M]
}

/// The Hour's air over frames (createSdAir): the works' duck and the clock last heard.
#[derive(Clone, Debug)]
pub struct SdAir {
    last: Option<f64>,
    duck: f64,
    period: Vec<AirEvent>,
}
/// One frame's sound: the beds' levels and the far events to play (clip, place, loudness, pitch).
#[derive(Clone, Debug, PartialEq)]
pub struct AirFrame {
    pub void_volume: f64,
    pub works_volume: f64,
    pub events: Vec<(i64, [f64; 3], f64, f64)>,
}
impl Default for SdAir {
    fn default() -> Self {
        Self::new()
    }
}
impl SdAir {
    pub fn new() -> Self {
        SdAir { last: None, duck: 1.0, period: sd_air_events(0.0, SD_SKY_PERIOD) }
    }
    /// One frame in the Hour: `seconds` its clock, `ear` the listener, `on_beat` whether the ear stands on the Beat's
    /// span of the Steps (the works duck under it).
    pub fn frame(&mut self, seconds: f64, ear: [f64; 3], on_beat: bool) -> Option<AirFrame> {
        if !seconds.is_finite() {
            return None;
        }
        let dt = self.last.filter(|&l| seconds > l).map_or(1.0, |l| (seconds - l).min(1.0));
        let want = if on_beat { WORKS_DUCK } else { 1.0 };
        self.duck += (want - self.duck) * (dt * 3.0).min(1.0);
        let mut events = Vec::new();
        if let Some(last) = self.last.filter(|&l| seconds > l && seconds - l <= AIR_BACKLOG_S) {
            let p = SD_SKY_PERIOD;
            let from = last - (last / p).floor() * p;
            let to = from + (seconds - last);
            for e in &self.period {
                if (e.t > from && e.t <= to) || (e.t + p > from && e.t + p <= to) {
                    events.push((e.clip, air_source_at(ear, e.az, e.lift), e.volume, e.pitch));
                }
            }
        }
        self.last = Some(seconds);
        Some(AirFrame { void_volume: sd_air_wind_gain(seconds), works_volume: WORKS_VOLUME * self.duck, events })
    }
    /// Off the Hour: silent, the duck reset.
    pub fn stop(&mut self) {
        self.last = None;
        self.duck = 1.0;
    }
}
