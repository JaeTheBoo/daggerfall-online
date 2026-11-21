//! The Elite Spire's air (src/scenes/eliteGates/egAir.js): four made beds (the void's wind, the band's drone, the band's
//! voices laid over themselves, the sleeping lord's breath), mixed by the Spire's moment, and the far events of the
//! Spire's clock (the legion's horn, drums and roars, each band's own), played from a stand-in out in their quarter.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's NaN reads: a NaN fails every test

use super::deadlands_air::{air_source_at, hash01_salted, AIR_BACKLOG_S, THUNDER_SOURCE_M};
use super::eg_call::{build_eg_horn, EG_HORN_KEY};
use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_audio::made::{add_voice, level, lowpass_loop, rms, Mulberry32, VoiceOpts};
use std::f64::consts::PI;

/// EG_AIR_CLIPS: DAGGER.SND's records the air reads.
pub mod clips {
    pub const GRIND: u32 = 68;
    pub const ROAR: u32 = 73;
    pub const BELL: u32 = 107;
    pub const HOWL: u32 = 113;
    pub const THUNDER: u32 = 349;
    pub const THUNDER_ROLL: u32 = 350;
    pub const DRUMS: u32 = 374;
    pub const DRUMS_ARENA: u32 = 28;
    pub const SPOOKY_HIGH: u32 = 0;
    pub const SPOOKY_MID: u32 = 1;
    pub const BLAST: u32 = 89;
    pub const CLUNK: u32 = 433;
    pub const MOAN: u32 = 65;
    pub const MOAN_DEEP: u32 = 66;
    pub const WIND_BLOW_1: u32 = 70;
    pub const WIND_BLOW_1A: u32 = 71;
    pub const WIND_BLOW_1B: u32 = 72;
    pub const BURNING: u32 = 420;
}
use clips::*;

/// src/formats/sndFile.js SAMPLE_RATE: DAGGER.SND's rate.
pub const SND_RATE: f64 = 11025.0;
pub const EG_AIR_RATE: f64 = 22050.0;
pub const EG_AIR_LOW_RATE: f64 = 11025.0;
/// EG_AIR_SECONDS: each bed's loop length.
pub const VOID_SECONDS: f64 = 29.0;
pub const DRONE_SECONDS: f64 = 12.0;
pub const BAND_SECONDS: f64 = 23.0;
pub const BREATH_SECONDS: f64 = 19.0;
const VOID_RMS: f64 = 0.06;
const DRONE_RMS: f64 = 0.05;
const BAND_RMS: f64 = 0.05;
const BREATH_RMS: f64 = 0.06;
/// EG_AIR_KEYS: the made sounds' keys (the drone's and band's carry ":<band>").
pub const KEY_VOID: &str = "egair:void";
pub const KEY_DRONE: &str = "egair:drone";
pub const KEY_BAND: &str = "egair:band";
pub const KEY_BREATH: &str = "egair:breath";
/// EG_AIR_BEDS: the beds' names on the engine.
pub const BED_VOID: &str = "egair:bed:void";
pub const BED_DRONE: &str = "egair:bed:drone";
pub const BED_BAND: &str = "egair:bed:band";
pub const BED_BREATH: &str = "egair:bed:breath";
/// EG_AIR_LEVEL: each bed's full level.
pub const LEVEL: Mix = Mix { void: 0.34, drone: 0.26, band: 0.3, breath: 0.36, events: 1.0 };
pub const EG_AIR_EASE_S: f64 = 1.5;
pub const EG_AIR_VOID_BREATH_S: f64 = 47.0;
pub const EG_AIR_LORD_BREATH_S: f64 = 6.5;
pub const EG_AIR_PERIOD: f64 = 720.0;
pub const EG_AIR_SEED: u32 = 0x5350_4952;
pub const EG_AIR_FAR: &str = "egAir";
/// src/systems/eliteGates/egScore.js SPIRE_END_MS: the end's length after the lord falls.
pub const SPIRE_END_MS: f64 = dfo_events::elite::spire::SPIRE_END_MS;

/// The mix's gains (EG_AIR_MIX's rows).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mix {
    pub void: f64,
    pub drone: f64,
    pub band: f64,
    pub breath: f64,
    pub events: f64,
}

/// The Spire's moment, which picks the mix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    Open,
    Trial,
    Sleep,
    Rest,
    End,
}

/// EG_AIR_MIX: each moment's gains.
pub fn mix_of(m: Moment) -> Mix {
    let r = |void, drone, band, breath, events| Mix { void, drone, band, breath, events };
    match m {
        Moment::Open => r(1.0, 1.0, 1.0, 0.0, 1.0),
        Moment::Trial => r(0.7, 0.55, 0.75, 0.0, 0.8),
        Moment::Sleep => r(0.8, 1.15, 0.5, 1.0, 0.5),
        Moment::Rest => r(0.45, 0.4, 0.5, 0.0, 0.35),
        Moment::End => r(0.6, 0.3, 0.4, 0.0, 0.3),
    }
}

/// What the air reads of the Spire's place (src/scenes/eliteGates/egClient.js's place): its stage, the hall's kind, the lord asleep, the end.
#[derive(Clone, Debug, Default)]
pub struct SpirePlace {
    pub band: i32,
    pub sg: String,
    pub kind: String,
    pub asleep: bool,
    pub end: bool,
    pub since_fall: Option<f64>,
}

/// egAirMoment: the moment a place stands in.
pub fn eg_air_moment(place: &SpirePlace) -> Moment {
    if place.end || place.since_fall.is_some_and(|s| (0.0..SPIRE_END_MS).contains(&s)) {
        return Moment::End;
    }
    match place.sg.as_str() {
        "rest" => Moment::Rest,
        "trial" if place.kind == "court" && place.asleep => Moment::Sleep,
        "trial" => Moment::Trial,
        _ => Moment::Open,
    }
}

/// egAirVoidGain: the void's wind breathing.
pub fn eg_air_void_gain(seconds: f64) -> f64 {
    1.0 - 0.3 * (0.5 - 0.5 * ((2.0 * PI * seconds) / EG_AIR_VOID_BREATH_S).sin())
}
/// egAirBreathGain: the lord's breath, in and out.
pub fn eg_air_breath_gain(seconds: f64) -> f64 {
    0.25 + 0.75 * (0.5 - 0.5 * ((2.0 * PI * seconds) / EG_AIR_LORD_BREATH_S).cos())
}

/// An event kind's slot, chance, clips and ranges (EG_AIR_EVENTS' rows).
struct EventKind {
    kind: &'static str,
    slot: f64,
    chance: f64,
    clips: &'static [EvClip],
    volume: [f64; 2],
    pitch: [f64; 2],
    lift: f64,
}
#[derive(Clone, Copy)]
enum EvClip {
    I(u32),
    Horn,
}
const fn ek(
    kind: &'static str,
    slot: f64,
    chance: f64,
    clips: &'static [EvClip],
    volume: [f64; 2],
    pitch: [f64; 2],
    lift: f64,
) -> EventKind {
    EventKind { kind, slot, chance, clips, volume, pitch, lift }
}
use EvClip::{Horn, I};
const LEGION: [EventKind; 5] = [
    ek("horn", 45.0, 0.5, &[Horn], [0.35, 0.6], [0.5, 0.68], -20.0),
    ek("drums", 36.0, 0.45, &[I(DRUMS), I(DRUMS_ARENA)], [0.3, 0.5], [0.55, 0.75], -25.0),
    ek("roar", 40.0, 0.45, &[I(ROAR)], [0.3, 0.5], [0.4, 0.6], -30.0),
    ek("tear", 30.0, 0.5, &[I(THUNDER), I(THUNDER_ROLL)], [0.35, 0.6], [0.45, 0.65], -40.0),
    ek("fall", 18.0, 0.5, &[I(GRIND), I(CLUNK)], [0.2, 0.35], [0.35, 0.55], -35.0),
];
const BAND_0: [EventKind; 1] = [ek("bell", 48.0, 0.5, &[I(BELL)], [0.25, 0.4], [0.5, 0.62], 15.0)];
const BAND_1: [EventKind; 2] = [
    ek("wail", 20.0, 0.55, &[I(MOAN), I(SPOOKY_HIGH)], [0.25, 0.4], [1.05, 1.35], 5.0),
    ek("toll", 60.0, 0.6, &[I(BELL)], [0.3, 0.45], [0.36, 0.42], 10.0),
];
const BAND_2: [EventKind; 2] = [
    ek("howl", 24.0, 0.5, &[I(HOWL)], [0.25, 0.4], [0.7, 0.9], 0.0),
    ek("whisper", 16.0, 0.4, &[I(SPOOKY_MID), I(SPOOKY_HIGH)], [0.15, 0.25], [0.8, 1.0], 0.0),
];
const BAND_3: [EventKind; 2] = [
    ek("hammer", 9.0, 0.6, &[I(CLUNK)], [0.25, 0.4], [0.45, 0.6], -10.0),
    ek("blast", 30.0, 0.45, &[I(BLAST)], [0.3, 0.45], [0.4, 0.55], -20.0),
];
const BANDS: [&[EventKind]; 4] = [&BAND_0, &BAND_1, &BAND_2, &BAND_3];

/// One far event: when (the unwrapped clock), its kind and clip, level, pitch, quarter and stand-in's lift.
#[derive(Clone, Debug, PartialEq)]
pub struct EgAirEvent {
    pub t: f64,
    pub kind: &'static str,
    pub clip: Clip,
    pub volume: f64,
    pub pitch: f64,
    pub az: f64,
    pub lift: f64,
}

fn hash01(n: f64) -> f64 {
    hash01_salted(n, 0x2c1b_3c6d)
}
fn span(r: [f64; 2], u: f64) -> f64 {
    r[0] + (r[1] - r[0]) * u
}
fn band_of(band: i32) -> usize {
    band.clamp(0, 3) as usize
}

/// egAirEvents: the events in (from, to] for band `band` and the breach's `seed`, in time order. Pure.
pub fn eg_air_events(from: f64, to: f64, band: i32, seed: u32) -> Vec<EgAirEvent> {
    let mut out = Vec::new();
    if !(to > from) || !from.is_finite() || !to.is_finite() {
        return out;
    }
    let b = band_of(band);
    let mut salt = (seed % 100_003) as f64;
    for e in LEGION.iter().chain(BANDS[b].iter()) {
        salt += 17.0 + b as f64;
        let n = (EG_AIR_PERIOD / e.slot).round();
        for k in ((from - e.slot) / e.slot).floor() as i64..=(to / e.slot).floor() as i64 {
            let (base, s) = (k as f64 * e.slot, ((k as f64 % n) + n) % n);
            let h = |j: f64| hash01(s * 97.0 + salt * 13.0 + j);
            if h(0.0) >= e.chance {
                continue;
            }
            let t = base + h(1.0) * (e.slot - 2.0);
            if !(t > from && t <= to) {
                continue;
            }
            let clip = match e.clips[(h(5.0) * e.clips.len() as f64).floor() as usize] {
                I(i) => Clip::Index(i),
                Horn => Clip::key(EG_HORN_KEY),
            };
            out.push(EgAirEvent {
                t,
                kind: e.kind,
                clip,
                volume: span(e.volume, h(2.0)),
                pitch: span(e.pitch, h(3.0)),
                az: (h(4.0) * 2.0 - 1.0) * PI,
                lift: e.lift,
            });
        }
    }
    dfo_js::sort_by(&mut out, |a, b| a.t - b.t);
    out
}

/// lfo: a gain curve `turns` times round the loop between (1 - depth) and 1.
fn lfo(n: usize, turns: f64, depth: f64, phase: f64) -> Vec<f32> {
    (0..n)
        .map(|i| (1.0 - depth * (0.5 - 0.5 * ((2.0 * PI * turns * i as f64) / n as f64 + phase).cos())) as f32)
        .collect()
}

/// addPartial: a sine of whole turns round the loop (so it seams), by recurrence, optionally under `am`.
fn add_partial(out: &mut [f32], rate: f64, hz: f64, amp: f64, phase: f64, am: Option<&[f32]>) {
    let n = out.len() as f64;
    let turns = 1f64.max(((hz * n) / rate).round());
    if turns >= n / 2.0 {
        return;
    }
    let w = (2.0 * PI * turns) / n;
    let c = 2.0 * w.cos();
    let (mut s0, mut s1) = (amp * (phase - w).sin(), amp * phase.sin());
    for (i, o) in out.iter_mut().enumerate() {
        let v = am.map_or(s1, |a| s1 * a[i] as f64);
        *o = (*o as f64 + v) as f32;
        let s2 = c * s1 - s0;
        s0 = s1;
        s1 = s2;
    }
}

/// buildSpireVoid: the void's wind, a resonant roar over a brown rumble, swelling twice a loop, crossfaded to seam.
pub fn build_spire_void(rate: f64, seconds: f64, seed: u32) -> Vec<f32> {
    let n = (rate * seconds).round() as usize;
    let x = (rate * 2.0).round() as usize;
    let mut rng = Mulberry32::new(seed);
    let mut raw = vec![0f32; n + x];
    let (mut brown, mut rumble, mut low, mut bandp, mut f, mut swell) = (0.0, 0.0, 0.0, 0.0, 0.0, 1.0);
    let a90 = 1.0 - ((-90.0 * 2.0 * PI) / rate).exp();
    for (i, r) in raw.iter_mut().enumerate() {
        if i % 64 == 0 {
            let u = (i % n) as f64 / n as f64;
            let fc = 170.0 + 350.0 * (0.5 - 0.5 * (2.0 * PI * 2.0 * u).cos());
            f = 2.0 * ((PI * fc) / rate).sin();
            swell = 1.0 - 0.35 * (0.5 - 0.5 * (2.0 * PI * 2.0 * u + 1.0).cos());
        }
        let wn = rng.next_f64() * 2.0 - 1.0;
        brown = brown * 0.998 + wn * 0.06;
        rumble += a90 * (brown - rumble);
        let high = wn - low - 0.3 * bandp;
        bandp += f * high;
        low += f * bandp;
        *r = ((bandp * 0.55 + rumble * 2.2) * swell) as f32;
    }
    let mut out = raw[..n].to_vec();
    for i in 0..x {
        let t = (i as f64 / x as f64) * (PI / 2.0);
        out[i] = (raw[i] as f64 * t.sin() + raw[n + i] as f64 * t.cos()) as f32;
    }
    level(&mut out, VOID_RMS);
    out
}

/// A partial: Hz, strength, LFO turns, LFO depth, phase.
type Partial = [f64; 5];
struct Stack {
    hz: f64,
    n: usize,
    chorus: &'static [f64],
    formants: &'static [[f64; 3]],
    dark: f64,
    lfo: [f64; 2],
}
struct Drone {
    partials: &'static [Partial],
    stack: Option<Stack>,
}
/// EG_AIR_DRONES: each band's drone.
const DRONES: [Drone; 4] = [
    Drone {
        partials: &[
            [82.41, 1.0, 1.0, 0.2, 0.0],
            [82.41 + 1.0 / 12.0, 0.6, 0.0, 0.0, 0.0],
            [123.47, 0.7, 2.0, 0.3, 1.0],
            [164.81, 0.5, 0.0, 0.0, 0.0],
            [246.94, 0.25, 3.0, 0.5, 2.0],
            [659.26, 0.06, 3.0, 1.0, 0.0],
            [698.46, 0.05, 2.0, 1.0, PI],
        ],
        stack: None,
    },
    Drone {
        partials: &[[41.2, 0.35, 0.0, 0.0, 0.0], [98.0, 0.4, 1.0, 0.3, 0.0], [123.47, 0.45, 2.0, 0.3, 2.0]],
        stack: Some(Stack {
            hz: 164.81,
            n: 16,
            chorus: &[0.0, 1.0, 2.0],
            formants: &[[450.0, 120.0, 1.0], [800.0, 160.0, 0.6], [2600.0, 300.0, 0.2]],
            dark: 0.0,
            lfo: [2.0, 0.4],
        }),
    },
    Drone {
        partials: &[
            [41.2, 0.6, 1.0, 0.3, 0.0],
            [82.41, 0.3, 0.0, 0.0, 0.0],
            [493.88, 0.12, 3.0, 0.9, 0.0],
            [523.25, 0.1, 2.0, 0.9, PI],
            [1396.91, 0.03, 5.0, 1.0, 1.0],
        ],
        stack: None,
    },
    Drone {
        partials: &[],
        stack: Some(Stack { hz: 41.2, n: 24, chorus: &[0.0, 1.0], formants: &[], dark: 400.0, lfo: [6.0, 0.5] }),
    },
];

/// buildSpireDrone: band `band`'s drone, partials of whole turns and a formant stack, levelled.
pub fn build_spire_drone(band: i32, rate: f64, seconds: f64) -> Vec<f32> {
    let d = &DRONES[band_of(band)];
    let n = (rate * seconds).round() as usize;
    let mut out = vec![0f32; n];
    for &[hz, amp, turns, depth, phase] in d.partials {
        let am = (depth > 0.0).then(|| lfo(n, turns, depth, phase));
        add_partial(&mut out, rate, hz, amp, phase, am.as_deref());
    }
    if let Some(s) = &d.stack {
        let am = lfo(n, s.lfo[0], s.lfo[1], 0.0);
        for k in 1..=s.n {
            let kf = k as f64;
            let f = s.hz * kf;
            let mut wgt = 1.0 / kf;
            if !s.formants.is_empty() {
                wgt = dfo_js::sum(s.formants.iter().map(|&[fc, bw, g]| g * (-((f - fc) / bw).powi(2)).exp()));
                wgt /= kf.sqrt();
            }
            if s.dark > 0.0 {
                wgt *= (-f / s.dark).exp();
            }
            if wgt < 4e-3 {
                continue;
            }
            for (j, c) in s.chorus.iter().enumerate() {
                let phase = (kf * 1.7 + j as f64 * 2.3) % (2.0 * PI);
                add_partial(&mut out, rate, f + c / seconds, wgt / s.chorus.len() as f64, phase, Some(&am));
            }
        }
    }
    level(&mut out, DRONE_RMS);
    out
}

/// src/scenes/superDungeon/sdAir.js layBed: `voice` laid `n` times round the loop at a spread of pitches, darkened, at the
/// voice's own level.
#[allow(clippy::too_many_arguments)]
pub fn lay_bed(
    voice: &[f32],
    src_rate: f64,
    rate: f64,
    seconds: f64,
    n: usize,
    pitch: f64,
    spread: f64,
    seed: u32,
    hz: f64,
) -> Vec<f32> {
    let mut out = vec![0f32; (rate * seconds).round() as usize];
    if voice.is_empty() {
        return out;
    }
    let h = |k: f64| hash01_salted(k, 0x51ed_270b);
    let seed = seed as f64;
    for i in 0..n {
        let i7 = i as f64 * 7.0;
        let ratio = pitch * (1.0 + spread * (h(seed + i7) * 2.0 - 1.0));
        let len = voice.len() as f64 / src_rate / ratio;
        add_voice(
            &mut out,
            rate,
            Some(voice),
            src_rate,
            VoiceOpts {
                ratio,
                offset: ((i as f64 + h(seed + i7 + 3.0)) / n as f64) * seconds,
                gain: 0.6 + 0.4 * h(seed + i7 + 5.0),
                wrap: true,
                fade_in: len * 0.4,
                fade_out: len * 0.4,
                ..Default::default()
            },
        );
    }
    lowpass_loop(&mut out, rate, hz);
    level(&mut out, rms(voice));
    out
}

/// EG_AIR_BANDS: each band's voices (DAGGER.SND records), pitch, spread, layers and darkening.
pub struct BandVoices {
    pub voices: &'static [u32],
    pub pitch: f64,
    pub spread: f64,
    pub n: usize,
    pub hz: f64,
}
pub const EG_AIR_BANDS: [BandVoices; 4] = [
    BandVoices { voices: &[WIND_BLOW_1, WIND_BLOW_1A, WIND_BLOW_1B], pitch: 0.75, spread: 0.15, n: 6, hz: 2200.0 },
    BandVoices { voices: &[MOAN], pitch: 0.62, spread: 0.18, n: 10, hz: 1400.0 },
    BandVoices { voices: &[MOAN], pitch: 1.3, spread: 0.2, n: 8, hz: 3200.0 },
    BandVoices { voices: &[BURNING, GRIND], pitch: 0.6, spread: 0.1, n: 7, hz: 1800.0 },
];

/// buildSpireBand: band `band`'s voices (in EG_AIR_BANDS' order, at DAGGER.SND's rate) laid into one loop.
pub fn build_spire_band(band: i32, voices: &[&[f32]]) -> Vec<f32> {
    let b = band_of(band);
    let bv = &EG_AIR_BANDS[b];
    let mut out = vec![0f32; (EG_AIR_RATE * BAND_SECONDS).round() as usize];
    for (i, v) in voices.iter().enumerate() {
        if v.is_empty() {
            continue;
        }
        let seed = EG_AIR_SEED + b as u32 * 31 + i as u32 * 7;
        let lay = lay_bed(v, SND_RATE, EG_AIR_RATE, BAND_SECONDS, bv.n, bv.pitch, bv.spread, seed, bv.hz);
        for (o, l) in out.iter_mut().zip(lay) {
            *o += l;
        }
    }
    lowpass_loop(&mut out, EG_AIR_RATE, bv.hz);
    level(&mut out, BAND_RMS);
    out
}

/// buildLordBreath: the deep moan laid low and slow, the sleeping lord's breath.
pub fn build_lord_breath(moan_deep: &[f32]) -> Vec<f32> {
    let mut out = lay_bed(moan_deep, SND_RATE, EG_AIR_RATE, BREATH_SECONDS, 6, 0.36, 0.06, EG_AIR_SEED + 911, 700.0);
    level(&mut out, BREATH_RMS);
    out
}

/// A made sound the driver wants registered on the engine: its key, its samples, its rate.
pub struct Made {
    pub key: String,
    pub samples: Vec<f32>,
    pub rate: f64,
}

/// createEgAir's driver: `frame` each frame inside the Spire, `stop` outside it. It builds one made sound a frame
/// (the app registers each [`Made`] it hands back, then calls [`EgAir::registered`]).
#[derive(Default)]
pub struct EgAir {
    last: Option<f64>,
    on: bool,
    gains: Option<Mix>,
    made: std::collections::HashSet<String>,
    period_key: Option<(usize, u32)>,
    period: Vec<EgAirEvent>,
}

impl EgAir {
    pub fn on(&self) -> bool {
        self.on
    }
    pub fn gains(&self) -> Option<Mix> {
        self.gains
    }
    /// The app registered `key` on the engine.
    pub fn registered(&mut self, key: &str) {
        self.made.insert(key.to_string());
    }

    /// One frame. `samples_of` answers DAGGER.SND's record's samples (the bands' voices and the deep moan) once
    /// they are loaded. Answers the cues and at most one made sound to register.
    pub fn frame(
        &mut self,
        place: Option<&SpirePlace>,
        seconds: f64,
        ear: [f64; 3],
        seed: u32,
        samples_of: &dyn Fn(u32) -> Option<Vec<f32>>,
    ) -> (Vec<Cue>, Option<Made>) {
        let Some(place) = place else { return (self.stop(), None) };
        let mut cues = Vec::new();
        if !seconds.is_finite() {
            return (cues, None);
        }
        let b = band_of(place.band);
        let target = mix_of(eg_air_moment(place));
        let dt = self.last.filter(|&l| seconds > l).map_or(0.0, |l| (seconds - l).min(1.0));
        let g = match self.gains {
            None => target,
            Some(g) => {
                let k = (dt / EG_AIR_EASE_S).min(1.0);
                let e = |a: f64, b: f64| a + (b - a) * k;
                Mix {
                    void: e(g.void, target.void),
                    drone: e(g.drone, target.drone),
                    band: e(g.band, target.band),
                    breath: e(g.breath, target.breath),
                    events: e(g.events, target.events),
                }
            }
        };
        self.gains = Some(g);
        let (dk, bk) = (format!("{KEY_DRONE}:{b}"), format!("{KEY_BAND}:{b}"));
        let mut built: Option<Made> = None;
        // one made sound a frame, as the JS's buildsLeft
        let mut want = |key: &str, rate: f64, f: &dyn Fn() -> Option<Vec<f32>>| -> bool {
            if self.made.contains(key) {
                return true;
            }
            if built.is_none() {
                if let Some(samples) = f() {
                    built = Some(Made { key: key.to_string(), samples, rate });
                }
            }
            false
        };
        let bed = |name: &'static str, clip: &str, volume: f64| Cue::SetBed {
            name,
            clip: Some(clip.to_string()),
            volume,
            pitch: 1.0,
        };
        if want(KEY_VOID, EG_AIR_LOW_RATE, &|| Some(build_spire_void(EG_AIR_LOW_RATE, VOID_SECONDS, EG_AIR_SEED))) {
            cues.push(bed(BED_VOID, KEY_VOID, LEVEL.void * g.void * eg_air_void_gain(seconds)));
        }
        if want(&dk, EG_AIR_LOW_RATE, &|| Some(build_spire_drone(b as i32, EG_AIR_LOW_RATE, DRONE_SECONDS))) {
            cues.push(bed(BED_DRONE, &dk, LEVEL.drone * g.drone));
        }
        let band_voices = || {
            let v: Option<Vec<Vec<f32>>> = EG_AIR_BANDS[b].voices.iter().map(|&r| samples_of(r)).collect();
            v.map(|v| build_spire_band(b as i32, &v.iter().map(Vec::as_slice).collect::<Vec<_>>()))
        };
        if want(&bk, EG_AIR_RATE, &band_voices) {
            cues.push(bed(BED_BAND, &bk, LEVEL.band * g.band));
        }
        if g.breath <= 0.01 {
            cues.push(Cue::SetBed { name: BED_BREATH, clip: None, volume: 0.0, pitch: 1.0 });
        } else if want(KEY_BREATH, EG_AIR_RATE, &|| samples_of(MOAN_DEEP).map(|m| build_lord_breath(&m))) {
            cues.push(bed(BED_BREATH, KEY_BREATH, LEVEL.breath * g.breath * eg_air_breath_gain(seconds)));
        }
        want(EG_HORN_KEY, super::eg_call::EG_HORN_RATE, &|| Some(build_eg_horn(super::eg_call::EG_HORN_SECONDS)));
        self.on = true;
        if let Some(last) = self.last.filter(|&l| seconds > l && seconds - l <= AIR_BACKLOG_S) {
            if self.period_key != Some((b, seed)) {
                self.period_key = Some((b, seed));
                self.period = eg_air_events(0.0, EG_AIR_PERIOD, b as i32, seed);
            }
            let p = EG_AIR_PERIOD;
            let from = last - (last / p).floor() * p;
            let to = from + (seconds - last);
            for e in &self.period {
                let hit = (e.t > from && e.t <= to) || (e.t + p > from && e.t + p <= to);
                if !hit || matches!(&e.clip, Clip::Key(k) if !self.made.contains(k)) {
                    continue;
                }
                cues.push(Cue::Play3d {
                    clip: e.clip.clone(),
                    pos: air_source_at(ear, e.az, e.lift),
                    volume: e.volume * g.events,
                    opts: Opts3d {
                        ref_distance: Some(THUNDER_SOURCE_M),
                        pitch: Some(e.pitch),
                        far: Some(EG_AIR_FAR),
                        ..Default::default()
                    },
                });
            }
        }
        self.last = Some(seconds);
        (cues, built)
    }

    /// Every bed off and the far events let go.
    pub fn stop(&mut self) -> Vec<Cue> {
        self.last = None;
        self.gains = None;
        if !self.on {
            return Vec::new();
        }
        self.on = false;
        let mut out: Vec<Cue> = [BED_VOID, BED_DRONE, BED_BAND, BED_BREATH]
            .into_iter()
            .map(|name| Cue::SetBed { name, clip: None, volume: 0.0, pitch: 1.0 })
            .collect();
        out.push(Cue::FadeFar(EG_AIR_FAR));
        out
    }
}

#[cfg(test)]
#[allow(clippy::excessive_precision)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} vs {b}");
    }
    use crate::events::fnv_f32 as fnv;

    // Pinned from a Node run of src/scenes/eliteGates/egAir.js.
    #[test]
    fn events_match_the_js() {
        let e = eg_air_events(0.0, 120.0, 2, 12345);
        assert_eq!(e.len(), 10);
        close(e[0].t, 14.469960790127516);
        assert_eq!((e[0].kind, &e[0].clip), ("fall", &Clip::Index(433)));
        close(e[0].volume, 0.3311326991417445);
        close(e[0].pitch, 0.5350798234343529);
        close(e[0].az, -1.0350443626665613);
        close(e[1].t, 19.764869142789394);
        close(e[2].t, 50.797928822692484);
        assert_eq!(eg_air_events(0.0, 720.0, 0, 0).len(), 62);
        let kinds: Vec<_> =
            eg_air_events(100.0, 200.0, 3, 7).into_iter().map(|e| (e.kind, e.clip.to_string())).collect();
        let want = [
            ("fall", "433"),
            ("drums", "374"),
            ("hammer", "433"),
            ("blast", "89"),
            ("drums", "28"),
            ("horn", "eg:horn"),
            ("roar", "73"),
        ];
        for (k, w) in kinds.iter().zip(want) {
            assert_eq!((k.0, k.1.as_str()), w);
        }
        assert_eq!(kinds.len(), 19);
    }

    #[test]
    fn gains_and_moments_match_the_js() {
        close(eg_air_void_gain(10.0), 0.9959137995647556);
        close(eg_air_breath_gain(2.0), 0.7579768326409508);
        let p = |sg: &str, kind: &str, asleep: bool| SpirePlace {
            sg: sg.into(),
            kind: kind.into(),
            asleep,
            ..Default::default()
        };
        assert_eq!(eg_air_moment(&p("trial", "court", true)), Moment::Sleep);
        assert_eq!(eg_air_moment(&SpirePlace { since_fall: Some(100.0), ..Default::default() }), Moment::End);
        assert_eq!(eg_air_moment(&p("rest", "", false)), Moment::Rest);
        assert_eq!(eg_air_moment(&SpirePlace::default()), Moment::Open);
    }

    #[test]
    fn made_beds_match_the_js() {
        let v = build_spire_void(EG_AIR_LOW_RATE, VOID_SECONDS, EG_AIR_SEED);
        assert_eq!(v.len(), 319_725);
        assert_eq!(v[0], -0.098_169_893_f32);
        assert_eq!(fnv(&v), 1_880_334_825);
        for (band, h, first) in [(0, 1_306_273_438u32, 0.035_817_66_f32), (1, 2_350_425_081, 0.031_747_047)] {
            let d = build_spire_drone(band, EG_AIR_LOW_RATE, DRONE_SECONDS);
            assert_eq!(d.len(), 132_300);
            assert!((d[0] - first).abs() < 1e-7, "{band} {}", d[0]);
            assert_eq!(fnv(&d), h, "drone {band}");
        }
        // Band 3's formant-free stack runs exp() 24 times: libm and V8 part in the last bit of a few samples.
        let d = build_spire_drone(3, EG_AIR_LOW_RATE, DRONE_SECONDS);
        let sum: f64 = d.iter().map(|v| v.abs() as f64).sum();
        assert!((sum - 4642.09447800968).abs() < 1e-6, "{sum}");
        assert_eq!([d[1], d[5000], d[77777]], [-0.003_160_447_1_f32, 0.024_552_414, -0.069_004_275]);
    }

    #[test]
    fn driver_builds_one_sound_a_frame_and_eases_the_mix() {
        let mut a = EgAir::default();
        let place = SpirePlace { sg: "trial".into(), ..Default::default() };
        let none = |_: u32| None;
        let (c, m) = a.frame(Some(&place), 0.0, [0.0; 3], 1, &none);
        assert!(!c.iter().any(|c| matches!(c, Cue::SetBed { name: BED_VOID, .. })));
        assert_eq!(m.unwrap().key, KEY_VOID);
        a.registered(KEY_VOID);
        let (c, m) = a.frame(Some(&place), 0.5, [0.0; 3], 1, &none);
        assert!(matches!(&c[0], Cue::SetBed { name: BED_VOID, .. }));
        assert_eq!(m.unwrap().key, "egair:drone:0");
        assert_eq!(a.gains().unwrap(), mix_of(Moment::Trial));
        let rest = SpirePlace { sg: "rest".into(), ..Default::default() };
        a.frame(Some(&rest), 1.25, [0.0; 3], 1, &none);
        close(a.gains().unwrap().void, 0.7 + (0.45 - 0.7) * 0.5);
        let s = a.frame(None, 2.0, [0.0; 3], 1, &none).0;
        assert_eq!(s.last(), Some(&Cue::FadeFar(EG_AIR_FAR)));
    }
}
