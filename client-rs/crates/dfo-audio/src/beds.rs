//! The soundscape's beds, made in code: the sea's, the shore's and the marsh's (`src/systems/soundscape/soundBeds.js`),
//! the wind's (`src/systems/wind/windAudio.js`, with its gain law and its loop's driver), the town's murmur and tavern
//! (`src/systems/soundscape/townBeds.js`), and the store that makes each once (`src/systems/soundscape/soundJobs.js`).

// The checks below keep the JS's NaN-false comparisons and its index loops, so the draws line up.
#![allow(clippy::type_complexity)]

use std::collections::{HashMap, HashSet};

use crate::crowd::{synth_bed, ARENA_SOUND_RATE, SND_RATE};
use crate::made::{js_round, level, lowpass_loop, section, Mulberry32, Section};

/// The rate a bed is made at, and the low rate of a bed with nothing over 2.5 kHz.
pub const BED_RATE: f64 = 22050.0;
pub const BED_RATE_LOW: f64 = 11025.0;

/// A bed's recipe: `seconds` of noise from `seed` at `rate`, each layer's chain in series, summed at its gain, levelled
/// to `rms`.
pub struct BedSpec {
    pub seconds: f64,
    pub seed: u32,
    pub rms: f64,
    pub rate: f64,
    pub layers: &'static [(&'static [(Section, f64, f64)], f64)],
}

use Section::{Bandpass as B, Highpass as H, Lowpass as L};

/// src/systems/soundscape/soundBeds.js SOUND_BEDS, by key.
pub const SOUND_BEDS: [(&str, BedSpec); 6] = [
    (
        "sea:swell",
        BedSpec {
            seconds: 12.0,
            seed: 0x5ea5e11,
            rms: 0.05,
            rate: BED_RATE_LOW,
            layers: &[(&[(L, 520.0, 0.7), (L, 380.0, 0.8), (H, 40.0, 0.7)], 1.0), (&[(B, 160.0, 0.9)], 0.5)],
        },
    ),
    (
        "sea:wash",
        BedSpec {
            seconds: 9.0,
            seed: 0x5eaa45a,
            rms: 0.04,
            rate: BED_RATE,
            layers: &[(&[(B, 1500.0, 0.55), (L, 4800.0, 0.707)], 1.0)],
        },
    ),
    (
        "sea:rigging",
        BedSpec {
            seconds: 10.0,
            seed: 0x51661a6,
            rms: 0.03,
            rate: BED_RATE_LOW,
            layers: &[
                (&[(B, 410.0, 14.0), (B, 410.0, 14.0)], 1.0),
                (&[(B, 615.0, 16.0), (B, 615.0, 16.0)], 0.6),
                (&[(B, 900.0, 1.2)], 0.25),
            ],
        },
    ),
    (
        "shore:surf",
        BedSpec {
            seconds: 12.0,
            seed: 0x5a0f5e1,
            rms: 0.05,
            rate: BED_RATE,
            layers: &[(&[(L, 700.0, 0.7), (H, 45.0, 0.7)], 1.0), (&[(H, 1800.0, 0.6), (L, 7000.0, 0.707)], 0.45)],
        },
    ),
    (
        "shore:lap",
        BedSpec {
            seconds: 8.0,
            seed: 0x1a91a9,
            rms: 0.03,
            rate: BED_RATE_LOW,
            layers: &[(&[(B, 700.0, 0.9), (L, 2400.0, 0.707)], 1.0)],
        },
    ),
    (
        "wild:marsh",
        BedSpec {
            seconds: 10.0,
            seed: 0x3a125b,
            rms: 0.025,
            rate: BED_RATE,
            layers: &[(&[(B, 240.0, 3.0), (L, 900.0, 0.707)], 1.0), (&[(B, 4200.0, 6.0)], 0.35)],
        },
    ),
];

/// A bed's recipe by key.
pub fn bed_spec(key: &str) -> Option<&'static BedSpec> {
    SOUND_BEDS.iter().find(|(k, _)| *k == key).map(|(_, s)| s)
}

/// src/systems/soundscape/soundBeds.js bedSamples: each layer's chain run over the noise twice (the second pass kept, so the loop's seam is
/// any sample into the next), summed, levelled.
pub fn bed_samples(spec: &BedSpec, sample_rate: f64) -> Vec<f32> {
    let n = (js_round(sample_rate * spec.seconds) as usize).max(1);
    let mut next = Mulberry32::new(spec.seed);
    let x: Vec<f32> = (0..n).map(|_| (next.next_f64() * 2.0 - 1.0) as f32).collect();
    let mut sum = vec![0f64; n];
    let mut y = vec![0f64; n];
    for (chain, gain) in spec.layers {
        let mut st = vec![[0f64; 4]; chain.len()];
        for _ in 0..2 {
            for (o, &v) in y.iter_mut().zip(&x) {
                *o = v as f64;
            }
            for (k, &(kind, f0, q)) in chain.iter().enumerate() {
                let [c0, c1, c2, c3, c4] = section(kind, f0, q, sample_rate);
                let [mut x1, mut x2, mut y1, mut y2] = st[k];
                for v in y.iter_mut() {
                    let o = c0 * *v + c1 * x1 + c2 * x2 - c3 * y1 - c4 * y2;
                    x2 = x1;
                    x1 = *v;
                    y2 = y1;
                    y1 = o;
                    *v = o;
                }
                st[k] = [x1, x2, y1, y2];
            }
        }
        for (s, v) in sum.iter_mut().zip(&y) {
            *s += v * gain;
        }
    }
    finish_rms(&sum, spec.rms)
}

fn finish_rms(sum: &[f64], rms: f64) -> Vec<f32> {
    let acc: f64 = sum.iter().map(|v| v * v).sum();
    let k = if acc > 0.0 { rms / (acc / sum.len() as f64).sqrt() } else { 0.0 };
    sum.iter().map(|v| (v * k) as f32).collect()
}

// ---- the wind (src/systems/wind/windAudio.js) ----

pub const WIND_GAIN_MAX: f64 = 0.18;
pub const WIND_SLEW_PER_S: f64 = 0.06;
pub const WIND_GAIN_FLOOR: f64 = 0.004;
pub const WIND_BED_KEY: &str = "wind:bed";
pub const WIND_BED_RATE: f64 = 22050.0;
pub const WIND_BED_SECONDS: f64 = 8.0;
pub const WIND_BED_RMS: f64 = 0.0349;
pub const WIND_BED_SEED: u32 = 0x5749_4e44;

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// src/systems/wind/windAudio.js windGain: nothing in a calm, the ceiling in a gale, the gust worth a fifth on top.
pub fn wind_gain(strength01: f64, gust: f64) -> f64 {
    let g = gust.clamp(0.0, 1.0);
    WIND_GAIN_MAX.min(WIND_GAIN_MAX * smooth(0.12, 0.85, strength01) * (0.8 + 0.2 * g))
}

/// src/systems/wind/windAudio.js windPitchFor.
pub fn wind_pitch_for(strength01: f64) -> f64 {
    0.92 + 0.16 * strength01.clamp(0.0, 1.0)
}

/// src/systems/wind/windAudio.js windBedSamples: noise through a band-pass at 500 Hz (Q 0.6) and a low-pass at 1.8 kHz, twice, the
/// second pass kept, levelled to WIND_BED_RMS.
pub fn wind_bed_samples(sample_rate: f64, seconds: f64, seed: u32, rms: f64) -> Vec<f32> {
    let n = (js_round(sample_rate * seconds) as usize).max(1);
    let mut next = Mulberry32::new(seed);
    let x: Vec<f32> = (0..n).map(|_| (next.next_f64() * 2.0 - 1.0) as f32).collect();
    let [p0, p1, p2, p3, p4] = section(Section::Bandpass, 500.0, 0.6, sample_rate);
    let [l0, l1, l2, l3, l4] = section(Section::Lowpass, 1800.0, std::f64::consts::FRAC_1_SQRT_2, sample_rate);
    let (mut x1, mut x2, mut b1, mut b2, mut y1, mut y2) = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
    let mut y = vec![0f64; n];
    for _ in 0..2 {
        for i in 0..n {
            let v = x[i] as f64;
            let b = p0 * v + p1 * x1 + p2 * x2 - p3 * b1 - p4 * b2;
            let l = l0 * b + l1 * b1 + l2 * b2 - l3 * y1 - l4 * y2;
            x2 = x1;
            x1 = v;
            b2 = b1;
            b1 = b;
            y2 = y1;
            y1 = l;
            y[i] = l;
        }
    }
    finish_rms(&y, rms)
}

/// What the wind's loop asks of the engine.
#[derive(Clone, Debug, PartialEq)]
pub enum WindCue {
    /// register the bed (WIND_BED_KEY) once, then loop it at this gain and pitch.
    Start {
        gain: f64,
        pitch: f64,
    },
    Set {
        gain: f64,
        pitch: f64,
    },
    Stop,
}

/// src/systems/wind/windAudio.js createWindAudio: one loop for the whole blow, its gain slewed toward the wind's.
#[derive(Default)]
pub struct WindAudio {
    pub gain: f64,
    pub playing: bool,
}

impl WindAudio {
    /// A frame: `wd` (on, strength01, gust) windDrive's answer, `on` the enhanced sounds switch.
    pub fn update(&mut self, wd: Option<(bool, f64, f64)>, dt: f64, on: bool) -> Option<WindCue> {
        let target = match wd {
            Some((true, s, g)) if on => wind_gain(s, g),
            _ => 0.0,
        };
        let slew = WIND_SLEW_PER_S * dt.max(0.0);
        self.gain += (target - self.gain).clamp(-slew, slew);
        if self.gain < WIND_GAIN_FLOOR && target < WIND_GAIN_FLOOR {
            self.gain = 0.0;
            return self.stop();
        }
        let pitch = wind_pitch_for(wd.map_or(0.0, |w| w.1));
        if self.playing {
            Some(WindCue::Set { gain: self.gain, pitch })
        } else {
            self.playing = true;
            Some(WindCue::Start { gain: self.gain, pitch })
        }
    }
    pub fn stop(&mut self) -> Option<WindCue> {
        self.gain = 0.0;
        std::mem::take(&mut self.playing).then_some(WindCue::Stop)
    }
}

// ---- the town (src/systems/soundscape/townBeds.js) ----

pub const TOWN_SEED: u32 = 0x70a1e;
pub const TOWN_BED_RATE: f64 = ARENA_SOUND_RATE;

/// src/systems/soundscape/townBeds.js murmurSamples: the crowd's bed on the town's seed, darkened at 2.4 kHz round the loop.
pub fn murmur_samples(voices: &[&[f32]]) -> Vec<f32> {
    let mut x = synth_bed(voices, ARENA_SOUND_RATE, SND_RATE, TOWN_SEED);
    lowpass_loop(&mut x, ARENA_SOUND_RATE, 2400.0);
    x
}
/// src/systems/soundscape/townBeds.js tavernSamples: the next seed's bed, darker, levelled to 0.06.
pub fn tavern_samples(voices: &[&[f32]]) -> Vec<f32> {
    let mut x = synth_bed(voices, ARENA_SOUND_RATE, SND_RATE, TOWN_SEED + 1);
    lowpass_loop(&mut x, ARENA_SOUND_RATE, 1100.0);
    level(&mut x, 0.06);
    x
}

// ---- the store (src/systems/soundscape/soundJobs.js) ----

/// A job: a bed of SOUND_BEDS, or a town's bed out of the people's samples.
pub enum Job<'a> {
    Bed(&'a str),
    Murmur(&'a [&'a [f32]]),
    Tavern(&'a [&'a [f32]]),
}

/// src/systems/soundscape/soundJobs.js runJob.
pub fn run_job(job: &Job) -> Option<Vec<f32>> {
    match job {
        Job::Bed(k) => bed_spec(k).map(|s| bed_samples(s, s.rate)),
        Job::Murmur(v) if !v.is_empty() => Some(murmur_samples(v)),
        Job::Tavern(v) if !v.is_empty() => Some(tavern_samples(v)),
        _ => None,
    }
}

/// src/systems/soundscape/soundJobs.js ensureMade's law: each key made once and handed to the engine once.
/// shortcut: made on the caller's thread (the JS posts to a worker); move `run_job` to a thread if a frame hitches.
#[derive(Default)]
pub struct MadeStore {
    on: HashSet<String>,
    made: HashMap<String, Vec<f32>>,
}

impl MadeStore {
    /// True once `key` stands; `register(key, samples, rate)` is the engine's (false: no context yet, asked again).
    pub fn ensure(
        &mut self,
        key: &str,
        job: Option<Job>,
        rate: f64,
        register: &mut dyn FnMut(&str, &[f32], f64) -> bool,
    ) -> bool {
        if self.on.contains(key) {
            return true;
        }
        if !self.made.contains_key(key) {
            let Some(s) = job.as_ref().and_then(run_job) else { return false };
            self.made.insert(key.to_string(), s);
        }
        if !register(key, &self.made[key], rate) {
            return false;
        }
        self.made.remove(key);
        self.on.insert(key.to_string());
        true
    }
    /// src/systems/soundscape/soundJobs.js ensureBed.
    pub fn ensure_bed(&mut self, key: &str, register: &mut dyn FnMut(&str, &[f32], f64) -> bool) -> bool {
        match bed_spec(key) {
            Some(s) => self.ensure(key, Some(Job::Bed(key)), s.rate, register),
            None => false,
        }
    }
    pub fn has(&self, key: &str) -> bool {
        self.on.contains(key)
    }
}
