//! The arena's crowd, made at runtime out of the player's own DAGGER.SND people (AmbientPeople1-10) and filtered noise
//! (`src/systems/arena/arenaSound.js`): the bed, the cheer, the roar, the boo and the applause, and the driver that
//! plays the crowd law's cues. The synthesis is pure: the voices and the seed in, samples out.

// The checks below keep the JS's NaN-false comparisons and its index loops, so the draws line up.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::cues::{Clip, Cue};
use crate::made::{add_voice, band, level, lowpass, swell, Dice, Mulberry32, VoiceOpts};

/// DAGGER.SND AmbientPeople1-10.
pub const PEOPLE_RECORDS: [u32; 10] = [441, 442, 443, 444, 445, 446, 447, 448, 449, 450];
/// Daggerfall's own clips the crowd plays as they are.
pub mod clips {
    pub const MALE_GASP: u32 = 386;
    pub const FEMALE_GASP: u32 = 387;
    pub const GROAN: u32 = 458;
    pub const DRUMS: u32 = 28;
    pub const DRUMS_CALL: u32 = 374;
    pub const BELL: u32 = 107;
    pub const FANFARE: u32 = 32;
    pub const TITLE: u32 = 33;
}
/// The made sounds' keys on the engine.
pub const KEY_BED: &str = "arena:bed";
pub const KEY_CHEER: &str = "arena:cheer";
pub const KEY_ROAR: &str = "arena:roar";
pub const KEY_BOO: &str = "arena:boo";
pub const KEY_APPLAUSE: &str = "arena:applause";
/// The rate the made sounds are built at.
pub const ARENA_SOUND_RATE: f64 = 22050.0;
/// DAGGER.SND's own rate (src/formats/sndFile.js SAMPLE_RATE).
pub const SND_RATE: f64 = 11025.0;
/// Each made sound's length, seconds: bed, cheer, roar, boo, applause.
pub const SECONDS: [f64; 5] = [8.0, 2.6, 3.6, 2.8, 3.4];
/// Each made sound's level (RMS), in the same order.
pub const RMS: [f64; 5] = [0.05, 0.11, 0.15, 0.1, 0.09];
/// Every cue at this share of its volume (the verdict's cues together clipped).
pub const ARENA_CUE_TRIM: f64 = 0.8;
/// How long the bed takes to fall silent when it stops.
pub const BED_FADE_S: f64 = 0.4;
/// The shouts' top: the layered 8-bit voices hiss above it.
pub const SHOUT_TOP_HZ: f64 = 3400.0;
/// The made sounds' seed.
pub const ARENA_SOUND_SEED: u32 = 0x4352_4f57;
/// The bed's gain at rest.
pub const BED_GAIN: f64 = 0.55;

fn usable<'a>(voices: &'a [&'a [f32]]) -> Vec<&'a [f32]> {
    voices.iter().copied().filter(|v| v.len() > 32).collect()
}

/// src/systems/arena/arenaSound.js synthBed: the voices layered round the loop over a murmur (noise only with no voices). Periodic.
pub fn synth_bed(voices: &[&[f32]], rate: f64, src_rate: f64, seed: u32) -> Vec<f32> {
    let mut rng = Mulberry32::new(seed);
    let n = crate::made::js_round(SECONDS[0] * rate) as usize;
    let mut out = band(n, rate, &mut rng, 180.0, 900.0);
    let vs = usable(voices);
    let k = if vs.is_empty() { 0.06 } else { 0.0 };
    for s in out.iter_mut() {
        *s = (*s as f64 * k) as f32;
    }
    let fade = crate::made::js_round(0.05 * rate) as usize;
    for i in 0..fade {
        let t = i as f64 / fade as f64;
        out[i] = (out[i] as f64 * t + out[n - fade + i] as f64 * (1.0 - t)) as f32;
    }
    for layer in 0..vs.len() * 2 {
        let v = vs[layer % vs.len()];
        let ratio = 0.88 + rng.next_f64() * 0.24;
        let offset = rng.next_f64() * SECONDS[0];
        let gain = 0.55 + rng.next_f64() * 0.3;
        add_voice(
            &mut out,
            rate,
            Some(v),
            src_rate,
            VoiceOpts { ratio, offset, gain, wrap: true, ..Default::default() },
        );
    }
    level(&mut out, RMS[0]);
    out
}

struct Shout {
    seconds: f64,
    count: usize,
    pitch: f64,
    spread: f64,
    noise_lo: f64,
    noise_hi: f64,
    noise_gain: f64,
    env: (f64, f64),
    target: f64,
}

fn shout(voices: &[&[f32]], rate: f64, src_rate: f64, seed: u32, s: Shout) -> Vec<f32> {
    let mut rng = Mulberry32::new(seed);
    let n = crate::made::js_round(s.seconds * rate) as usize;
    let mut out = band(n, rate, &mut rng, s.noise_lo, s.noise_hi);
    let vs = usable(voices);
    let hiss = if vs.is_empty() { 1.0 } else { 0.0 };
    let env = swell(s.env.0, s.env.1);
    for (i, v) in out.iter_mut().enumerate() {
        *v = (*v as f64 * (s.noise_gain * hiss * env(i as f64 / n as f64))) as f32;
    }
    let count = if vs.is_empty() { 0 } else { s.count };
    for _ in 0..count {
        let v = vs[(rng.next_f64() * vs.len() as f64).floor() as usize];
        let ratio = s.pitch * (1.0 - s.spread + rng.next_f64() * s.spread * 2.0);
        let offset = rng.next_f64() * s.seconds * 0.35 - 0.2;
        let gain = 0.5 + rng.next_f64() * 0.5;
        add_voice(
            &mut out,
            rate,
            Some(v),
            src_rate,
            VoiceOpts { ratio, offset, gain, env: Some(&env), ..Default::default() },
        );
    }
    lowpass(&mut out, rate, SHOUT_TOP_HZ);
    level(&mut out, s.target);
    out
}

/// src/systems/arena/arenaSound.js synthCheer.
pub fn synth_cheer(voices: &[&[f32]], rate: f64, src_rate: f64, seed: u32) -> Vec<f32> {
    let s = Shout {
        seconds: SECONDS[1],
        count: 14,
        pitch: 1.22,
        spread: 0.12,
        noise_lo: 500.0,
        noise_hi: 3200.0,
        noise_gain: 0.15,
        env: (0.12, 0.45),
        target: RMS[1],
    };
    shout(voices, rate, src_rate, seed, s)
}
/// src/systems/arena/arenaSound.js synthRoar.
pub fn synth_roar(voices: &[&[f32]], rate: f64, src_rate: f64, seed: u32) -> Vec<f32> {
    let s = Shout {
        seconds: SECONDS[2],
        count: 26,
        pitch: 1.15,
        spread: 0.16,
        noise_lo: 350.0,
        noise_hi: 3600.0,
        noise_gain: 0.22,
        env: (0.08, 0.55),
        target: RMS[2],
    };
    shout(voices, rate, src_rate, seed, s)
}
/// src/systems/arena/arenaSound.js synthBoo.
pub fn synth_boo(voices: &[&[f32]], rate: f64, src_rate: f64, seed: u32) -> Vec<f32> {
    let s = Shout {
        seconds: SECONDS[3],
        count: 16,
        pitch: 0.66,
        spread: 0.08,
        noise_lo: 90.0,
        noise_hi: 520.0,
        noise_gain: 0.18,
        env: (0.18, 0.5),
        target: RMS[3],
    };
    shout(voices, rate, src_rate, seed, s)
}

/// src/systems/arena/arenaSound.js synthApplause: many hand claps, thickening then thinning, a few voices under them.
pub fn synth_applause(voices: &[&[f32]], rate: f64, src_rate: f64, seed: u32) -> Vec<f32> {
    let mut rng = Mulberry32::new(seed);
    let n = crate::made::js_round(SECONDS[4] * rate) as usize;
    let mut out = vec![0f32; n];
    let env = swell(0.15, 0.55);
    for _ in 0..2200 {
        let mut t = rng.next_f64();
        let mut tries = 0;
        while tries < 4 && rng.next_f64() > env(t) {
            t = rng.next_f64();
            tries += 1;
        }
        let at = (t * n as f64).floor() as usize;
        let len = ((0.008 + rng.next_f64() * 0.014) * rate).floor() as usize;
        let g = 0.4 + rng.next_f64() * 0.6;
        let hp = 900.0 + rng.next_f64() * 1400.0;
        let (mut y, mut px) = (0.0f64, 0.0f64);
        let a = (-hp * 2.0 * std::f64::consts::PI / rate).exp();
        let mut i = 0;
        while i < len && at + i < n {
            let x = (rng.next_f64() * 2.0 - 1.0) * (-(i as f64) / (len as f64 * 0.35)).exp();
            y = a * (y + x - px);
            px = x;
            out[at + i] = (out[at + i] as f64 + y * g) as f32;
            i += 1;
        }
    }
    let vs = usable(voices);
    for _ in 0..(if vs.is_empty() { 0 } else { 5 }) {
        let v = vs[(rng.next_f64() * vs.len() as f64).floor() as usize];
        let offset = rng.next_f64() * 1.5;
        add_voice(
            &mut out,
            rate,
            Some(v),
            src_rate,
            VoiceOpts { ratio: 1.1, offset, gain: 0.25, env: Some(&env), ..Default::default() },
        );
    }
    level(&mut out, RMS[4]);
    out
}

/// src/systems/arena/arenaSound.js synthArenaSounds: every made sound by key, at the crowd's rate and seeds.
pub fn synth_arena_sounds(voices: &[&[f32]]) -> Vec<(&'static str, Vec<f32>)> {
    let (r, s, seed) = (ARENA_SOUND_RATE, SND_RATE, ARENA_SOUND_SEED);
    vec![
        (KEY_BED, synth_bed(voices, r, s, seed)),
        (KEY_CHEER, synth_cheer(voices, r, s, seed + 1)),
        (KEY_ROAR, synth_roar(voices, r, s, seed + 2)),
        (KEY_BOO, synth_boo(voices, r, s, seed + 3)),
        (KEY_APPLAUSE, synth_applause(voices, r, s, seed + 4)),
    ]
}

/// src/systems/arena/arenaSound.js bedGain: a murmur at rest, louder either way the mood goes, by how near the crowd is.
pub fn bed_gain(mood: f64, near: f64) -> f64 {
    near.clamp(0.0, 1.0) * BED_GAIN * (0.55 + 0.45 * (mood.abs() * 1.4).min(1.0))
}

/// A crowd law cue (src/systems/arena/arenaCrowd.js crowdHear): its sound and volume.
pub struct CrowdCue<'a> {
    pub s: &'a str,
    pub v: f64,
}

/// What the bed asks of the engine (the JS driver's loop handle).
#[derive(Clone, Debug, PartialEq)]
pub enum BedCue {
    /// audio.loop(KEY_BED, 0) then setVolume.
    Start(f64),
    Volume(f64),
    /// fadeStop(BED_FADE_S).
    FadeStop,
}

/// src/systems/arena/arenaSound.js createArenaSound: `made` once the sounds are built and registered (the app's doing); `cue` the crowd
/// law's cues; `bed` the bed's level.
#[derive(Default)]
pub struct ArenaSound {
    pub made: bool,
    bed_on: bool,
    flip: bool,
}

impl ArenaSound {
    /// The cues as the engine's one-shots. A made sound plays only once `made`.
    pub fn cue(&mut self, list: &[CrowdCue], near: f64, dice: &mut impl Dice) -> Vec<Cue> {
        let mut out = vec![];
        if !(near > 0.0) {
            return out;
        }
        for c in list {
            let vol = (c.v * near).clamp(0.0, 1.0) * ARENA_CUE_TRIM;
            let one = |clip: u32| Cue::OneShot { clip: Clip::Index(clip), volume: vol, pitch: 1.0 };
            match c.s {
                "cheer" | "roar" | "boo" | "applause" => {
                    if self.made {
                        let key = match c.s {
                            "cheer" => KEY_CHEER,
                            "roar" => KEY_ROAR,
                            "boo" => KEY_BOO,
                            _ => KEY_APPLAUSE,
                        };
                        out.push(Cue::OneShot { clip: Clip::key(key), volume: vol, pitch: 0.94 + dice.roll() * 0.12 });
                    }
                }
                "gasp" => {
                    self.flip = !self.flip;
                    out.push(one(if self.flip { clips::MALE_GASP } else { clips::FEMALE_GASP }));
                }
                "groan" => out.push(one(clips::GROAN)),
                "drums" => out.push(one(clips::DRUMS)),
                "drumsCall" => out.push(one(clips::DRUMS_CALL)),
                "bell" => out.push(one(clips::BELL)),
                "fanfare" => out.push(one(clips::FANFARE)),
                "title" => out.push(one(clips::TITLE)),
                _ => {}
            }
        }
        out
    }

    /// The bed at a mood and nearness; `near` 0 stops it.
    pub fn bed(&mut self, mood: f64, near: f64) -> Option<BedCue> {
        if !(near > 0.0) {
            return self.stop();
        }
        if !self.made {
            return None;
        }
        let g = bed_gain(mood, near);
        if self.bed_on {
            Some(BedCue::Volume(g))
        } else {
            self.bed_on = true;
            Some(BedCue::Start(g))
        }
    }

    pub fn stop(&mut self) -> Option<BedCue> {
        std::mem::take(&mut self.bed_on).then_some(BedCue::FadeStop)
    }
}
