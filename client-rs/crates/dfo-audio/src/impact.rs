//! A landing spell's sound (`src/systems/spell/spellImpactSound.js`): each look made at runtime out of the player's own
//! DAGGER.SND records layered with a little synthesis, at the archive's 11025 Hz and folded to 8 bits; the heal's own
//! WAV (public/sfx/spell-heal.wav) once it is in, a made chime before. `build_impact_sound` is pure.

// The checks below keep the JS's NaN-false comparisons and its index loops, so the draws line up.
#![allow(clippy::needless_range_loop, clippy::manual_clamp)]

use std::collections::{HashMap, HashSet};
use std::f64::consts::{PI, TAU};

use crate::cues::{Clip, Cue, Opts3d};
use crate::made::{add_voice, js_round, lowpass, noise, Dice, Mulberry32, VoiceOpts};

pub const IMPACT_SOUND_RATE: f64 = 11025.0;
const R: f64 = IMPACT_SOUND_RATE;
/// The looks, in FX_INDEX order.
pub const KINDS: [&str; 6] = ["fire", "frost", "poison", "shock", "magic", "heal"];
/// A look's key on the engine.
pub fn impact_key(kind: &str) -> String {
    format!("spellfx:{kind}")
}
/// DAGGER.SND record indexes the looks lay over.
pub const CLIP_IGNITE: u32 = 16;
pub const CLIP_SPLASH_SMALL_LOW: u32 = 334;
pub const CLIP_SPLASH_LARGE: u32 = 342;
pub const CLIP_LIGHTNING_SHORT: u32 = 348;
pub const CLIP_BURNING: u32 = 420;
/// The element cast clips by sound ID (resolved to an index by the bank).
pub fn cast_id(kind: &str) -> u32 {
    match kind {
        "fire" => 352,
        "frost" => 353,
        "poison" => 350,
        "shock" => 351,
        _ => 349,
    }
}
fn seconds(kind: &str) -> f64 {
    match kind {
        "fire" | "poison" => 1.5,
        "frost" | "magic" => 1.3,
        "shock" => 1.1,
        "heal" => 1.9,
        _ => 1.3,
    }
}
/// Each look's level when it plays.
pub fn impact_level(kind: &str) -> f64 {
    match kind {
        "fire" | "shock" => 0.85,
        "frost" => 0.8,
        "poison" | "magic" => 0.75,
        "heal" => 0.55,
        _ => 0.8,
    }
}
pub const HEAL_SOUND_FILE: &str = "spell-heal.wav";
pub const HEAL_SYNTH_KEY: &str = "spellfx:heal-synth";
pub const HEAL_SYNTH_LEVEL: f64 = 0.3;
pub const HEAL_PITCH_SPREAD: f64 = 0.03;
pub const IMPACT_GAP_MS: f64 = 70.0;
pub const IMPACT_SOUND_SEED: u32 = 0x5f1c3d;

/// src/systems/spell/spellImpactSound.js parseWav: a PCM WAV's samples (8/16/24-bit, channels mixed to one) and its rate.
pub fn parse_wav(b: &[u8]) -> Option<(Vec<f32>, u32)> {
    let tag = |o: usize| b.get(o..o + 4);
    let u16_at = |o: usize| u16::from_le_bytes([b[o], b[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    if b.len() < 44 || tag(0) != Some(b"RIFF") || tag(8) != Some(b"WAVE") {
        return None;
    }
    let (mut fmt, mut data) = (None, None);
    let mut o = 12usize;
    while o + 8 <= b.len() {
        let id = tag(o)?;
        let len = u32_at(o + 4) as usize;
        if id == b"fmt " && o + 24 <= b.len() {
            fmt = Some((u16_at(o + 8), u16_at(o + 10), u32_at(o + 12), u16_at(o + 22)));
        } else if id == b"data" {
            data = Some((o + 8, len.min(b.len() - o - 8)));
        }
        o += 8 + len + (len & 1);
    }
    let ((format, ch, rate, bits), (at, dlen)) = (fmt?, data?);
    if (format != 1 && format != 0xfffe) || ch == 0 || rate == 0 {
        return None;
    }
    let bps = bits as usize / 8;
    let frame = bps * ch as usize;
    if !(1..=3).contains(&bps) || dlen / frame == 0 {
        return None;
    }
    let n = dlen / frame;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let mut sum = 0f64;
        for c in 0..ch as usize {
            let o = at + i * frame + c * bps;
            sum += match bps {
                1 => (b[o] as f64 - 128.0) / 128.0,
                2 => i16::from_le_bytes([b[o], b[o + 1]]) as f64 / 32768.0,
                _ => {
                    ((((b[o] as u32) | ((b[o + 1] as u32) << 8) | ((b[o + 2] as u32) << 16)) << 8) as i32 >> 8) as f64
                        / 8388608.0
                }
            };
        }
        out.push((sum / ch as f64) as f32);
    }
    Some((out, rate))
}

fn env(t: f64, atk: f64, dec: f64) -> f64 {
    if t < 0.0 {
        0.0
    } else {
        (if atk > 0.0 { (t / atk).min(1.0) } else { 1.0 }) * (-t / dec).exp()
    }
}

fn voice(out: &mut [f32], src: Option<&[f32]>, o: VoiceOpts) {
    add_voice(out, R, src, R, o);
}
fn vo(ratio: f64, gain: f64, take: f64, fade_out: f64) -> VoiceOpts<'static> {
    VoiceOpts { ratio, gain, take, fade_in: 0.003, fade_out, ..Default::default() }
}

fn bandpass(x: &mut [f32], hz: impl Fn(f64) -> f64, q: f64) {
    let (mut x1, mut x2, mut y1, mut y2) = (0f64, 0f64, 0f64, 0f64);
    let (mut b0, mut b2, mut a1, mut a2) = (0f64, 0f64, 0f64, 0f64);
    for i in 0..x.len() {
        if i & 31 == 0 {
            let f = hz(i as f64 / R).min(R * 0.45).max(40.0);
            let w = TAU * f / R;
            let al = w.sin() / (2.0 * q);
            let a0 = 1.0 + al;
            b0 = al / a0;
            b2 = -al / a0;
            a1 = -2.0 * w.cos() / a0;
            a2 = (1.0 - al) / a0;
        }
        let xi = x[i] as f64;
        let y = b0 * xi + b2 * x2 - a1 * y1 - a2 * y2;
        x2 = x1;
        x1 = xi;
        y2 = y1;
        y1 = y;
        x[i] = y as f32;
    }
}
fn low_cut(x: &mut [f32], hz: f64) {
    let a = 1.0 - (-hz * TAU / R).exp();
    let mut y = 0f64;
    for s in x.iter_mut() {
        y += a * (*s as f64 - y);
        *s = (*s as f64 - y) as f32;
    }
}
fn add_shaped(out: &mut [f32], x: &[f32], e: impl Fn(f64) -> f64, gain: f64) {
    for (i, (o, &v)) in out.iter_mut().zip(x).enumerate() {
        *o = (*o as f64 + v as f64 * e(i as f64 / R) * gain) as f32;
    }
}
fn add_tone(out: &mut [f32], f: impl Fn(f64) -> f64, e: impl Fn(f64) -> f64, gain: f64, from: f64, to: f64) {
    let mut ph = 0f64;
    let a = (from * R).floor().max(0.0) as usize;
    let b = ((to * R).floor().min(out.len() as f64)).max(0.0) as usize;
    for i in a..b {
        let t = i as f64 / R;
        ph += f(t) / R;
        out[i] = (out[i] as f64 + (TAU * ph).sin() * e(t) * gain) as f32;
    }
}
fn add_crackle(
    out: &mut [f32],
    rng: &mut Mulberry32,
    rate: impl Fn(f64) -> f64,
    amp: impl Fn(f64) -> f64,
    tone: f64,
    until: f64,
) {
    let n = (out.len() as f64).min((until * R).floor()) as usize;
    for i in 0..n {
        let t = i as f64 / R;
        if rng.next_f64() >= rate(t) / R {
            continue;
        }
        let len = ((0.002 + rng.next_f64() * 0.006) * R).floor() as usize;
        let a = amp(t) * (0.4 + 0.6 * rng.next_f64());
        let mut ph = rng.next_f64();
        let mut k = 0;
        while k < len && i + k < out.len() {
            ph += tone * (0.7 + 0.6 * rng.next_f64()) / R;
            let v = (TAU * ph).sin();
            let s = (rng.next_f64() * 2.0 - 1.0) * 0.6 * a * (-(k as f64) / (len as f64 * 0.35)).exp()
                + v * 0.4 * a * (1.0 - k as f64 / len as f64);
            out[i + k] = (out[i + k] as f64 + s) as f32;
            k += 1;
        }
    }
}

/// src/systems/spell/spellImpactSound.js finish: no DC, levelled, softly saturated (a soft look only levelled), 8 bits, a tail fade.
pub fn finish(out: &mut [f32], soft: bool) {
    low_cut(out, 25.0);
    let peak = out.iter().fold(0f64, |p, &v| p.max((v as f64).abs()));
    let g = if peak > 1e-6 { 1.15 / peak } else { 0.0 };
    let sat = 1.3f64.tanh();
    let tail = (0.04 * R).floor() as usize;
    let n = out.len();
    for i in 0..n {
        let v = out[i] as f64;
        let mut s = if soft { v * g / 1.15 * 0.9 } else { (v * g * 1.3).tanh() / sat * 0.9 };
        if i + tail > n {
            s *= (n - i) as f64 / tail as f64;
        }
        out[i] = (js_round(s * 127.0) / 127.0) as f32;
    }
}

/// The archive's voices one look is built over (src/systems/spell/spellImpactSound.js impactVoices' answer), any of them missing.
#[derive(Default, Clone, Copy)]
pub struct ImpactVoices<'a> {
    pub cast: Option<&'a [f32]>,
    pub ignite: Option<&'a [f32]>,
    pub burning: Option<&'a [f32]>,
    pub splash_large: Option<&'a [f32]>,
    pub splash_small_low: Option<&'a [f32]>,
    pub lightning_short: Option<&'a [f32]>,
}

/// src/systems/spell/spellImpactSound.js impactVoices: the records a look asks for, read through `samples_of(index)`; the cast clip by
/// its sound ID through `index_for_id`.
pub fn impact_voices<'a>(
    kind: &str,
    samples_of: &dyn Fn(u32) -> Option<&'a [f32]>,
    index_for_id: &dyn Fn(u32) -> Option<u32>,
) -> ImpactVoices<'a> {
    let cast = index_for_id(cast_id(if kind == "heal" { "magic" } else { kind })).and_then(samples_of);
    let only = |k: &str, i: u32| if kind == k { samples_of(i) } else { None };
    ImpactVoices {
        cast,
        ignite: only("fire", CLIP_IGNITE),
        burning: only("fire", CLIP_BURNING),
        splash_large: only("frost", CLIP_SPLASH_LARGE),
        splash_small_low: only("poison", CLIP_SPLASH_SMALL_LOW),
        lightning_short: only("shock", CLIP_LIGHTNING_SHORT),
    }
}

fn fx_index(kind: &str) -> u32 {
    KINDS.iter().position(|k| *k == kind).unwrap_or(4) as u32
}

/// src/systems/spell/spellImpactSound.js buildImpactSound: one look's samples (mono, IMPACT_SOUND_RATE). Pure.
pub fn build_impact_sound(kind: &str, v: &ImpactVoices, seed: u32) -> Vec<f32> {
    let mut rng = Mulberry32::new(seed ^ fx_index(kind).wrapping_mul(0x9e37_79b1));
    let sec = seconds(kind);
    let mut out = vec![0f32; (sec * R).floor() as usize];
    let n = out.len();
    let inf = f64::INFINITY;
    match kind {
        "fire" => {
            add_tone(&mut out, |t| 38.0 + 75.0 * (-t / 0.07).exp(), |t| env(t, 0.004, 0.28), 0.75, 0.0, inf);
            let mut x = noise(n, &mut rng);
            bandpass(&mut x, |t| 300.0 + 1900.0 * (-t / 0.25).exp(), 0.8);
            add_shaped(&mut out, &x, |t| env(t, 0.008, 0.42), 0.9);
            add_crackle(
                &mut out,
                &mut rng,
                |t| 140.0 * (-t / 0.35).exp() + 10.0,
                |t| 0.32 * (-t / 0.7).exp(),
                2600.0,
                sec - 0.05,
            );
            voice(&mut out, v.ignite, vo(0.82, 0.55, 1.0, 0.5));
            voice(&mut out, v.cast, vo(0.7, 0.35, 0.8, 0.4));
            voice(&mut out, v.burning, VoiceOpts { offset: 0.15, fade_in: 0.2, ..vo(1.0, 0.3, 1.2, 0.6) });
        }
        "frost" => {
            if v.splash_large.is_some() {
                voice(&mut out, v.splash_large, vo(1.08, 0.85, 1.1, 0.4));
            } else {
                let mut x = noise(n, &mut rng);
                bandpass(&mut x, |_| 1400.0, 1.1);
                add_shaped(&mut out, &x, |t| env(t, 0.003, 0.22), 0.9);
            }
            add_tone(&mut out, |t| 50.0 + 50.0 * (-t / 0.05).exp(), |t| env(t, 0.003, 0.12), 0.4, 0.0, inf);
            let mut x = noise(n, &mut rng);
            low_cut(&mut x, 2500.0);
            add_shaped(&mut out, &x, |t| env(t, 0.01, 0.38), 0.22);
            for _ in 0..10 {
                let mut r = |a: f64, b: f64| a + rng.next_f64() * (b - a);
                let (t0, f, d, a) = (r(0.02, 0.6), r(1400.0, 3900.0), r(0.04, 0.11), r(0.06, 0.16));
                add_tone(&mut out, |_| f, |t| env(t - t0, 0.001, d), a, t0, t0 + d * 6.0);
                if f * 1.38 < R * 0.45 {
                    add_tone(&mut out, |_| f * 1.38, |t| env(t - t0, 0.001, d * 0.6), a * 0.4, t0, t0 + d * 4.0);
                }
            }
            voice(&mut out, v.cast, vo(0.85, 0.22, 0.6, 0.3));
        }
        "poison" => {
            voice(&mut out, v.splash_small_low, vo(0.72, 0.65, 0.9, 0.35));
            let mut x = noise(n, &mut rng);
            bandpass(&mut x, |t| 220.0 + 900.0 * (-t / 0.12).exp(), 4.0);
            add_shaped(&mut out, &x, |t| env(t, 0.005, 0.22), 1.1);
            for _ in 0..11 {
                let mut r = |a: f64, b: f64| a + rng.next_f64() * (b - a);
                let (t0, f0, d, a) = (r(0.05, 1.1), r(220.0, 600.0), r(0.04, 0.08), r(0.08, 0.2));
                add_tone(
                    &mut out,
                    |t| f0 * (1.0 + 1.2 * ((t - t0) / d).min(1.0)),
                    |t| if t < t0 || t > t0 + d { 0.0 } else { (PI * (t - t0) / d).sin().powi(2) },
                    a,
                    t0,
                    t0 + d,
                );
            }
            let mut x = noise(n, &mut rng);
            low_cut(&mut x, 3000.0);
            add_shaped(&mut out, &x, |t| env(t, 0.08, 0.7) * (0.6 + 0.4 * (t * 90.0).sin()), 0.12);
            voice(&mut out, v.cast, vo(0.7, 0.22, 0.7, 0.3));
        }
        "shock" => {
            let x = noise(n, &mut rng);
            add_shaped(&mut out, &x, |t| env(t, 0.0005, 0.012), 1.0);
            if v.lightning_short.is_some() {
                voice(&mut out, v.lightning_short, vo(1.25, 0.8, 0.85, 0.55));
            } else {
                let mut x = noise(n, &mut rng);
                bandpass(&mut x, |_| 2000.0, 0.7);
                add_shaped(&mut out, &x, |t| env(t, 0.001, 0.12), 0.9);
            }
            let bn = n.min((0.75 * R).floor() as usize);
            let (mut ph, mut f, mut hop, mut on) = (0f64, 90f64, 0usize, 1f64);
            let nz = noise(bn, &mut rng);
            let mut buzz = vec![0f32; bn];
            for i in 0..bn {
                if i >= hop {
                    f = 55.0 + rng.next_f64() * (140.0 - 55.0);
                    on = if rng.next_f64() < 0.72 { 1.0 } else { 0.0 };
                    hop = i + ((0.012 + rng.next_f64() * (0.03 - 0.012)) * R).floor() as usize;
                }
                ph += f / R;
                let s = (if (TAU * ph).sin() >= 0.0 { 1.0 } else { -1.0 }) * 0.7 + nz[i] as f64 * 0.3;
                buzz[i] = (js_round(s * on * env(i as f64 / R, 0.002, 0.3) * 7.0) / 7.0) as f32;
            }
            lowpass(&mut buzz, R, 2500.0);
            for i in 0..bn {
                out[i] = (out[i] as f64 + buzz[i] as f64 * 0.4) as f32;
            }
            add_crackle(
                &mut out,
                &mut rng,
                |t| 260.0 * (-t / 0.2).exp(),
                |t| 0.3 * (-t / 0.4).exp(),
                3200.0,
                sec - 0.05,
            );
            voice(&mut out, v.cast, vo(1.15, 0.25, 0.6, 0.3));
        }
        "heal" => {
            let notes = [440.0, 554.37, 659.25, 880.0, 1108.73, 1318.51];
            for (i, &f) in notes.iter().enumerate() {
                let t0 = 0.04 + i as f64 * 0.085;
                let a = 0.17 * (1.0 - i as f64 * 0.09);
                let e = |t: f64| env(t - t0, 0.035, 0.7);
                let vib = |t: f64| 1.0 + 0.003 * (TAU * 5.0 * t).sin();
                add_tone(&mut out, |t| f * vib(t), e, a, t0, inf);
                add_tone(&mut out, |t| 2.0 * f * vib(t), e, a * 0.12, t0, inf);
            }
            add_tone(&mut out, |_| 220.0, |t| (t / 0.25).min(1.0) * (-(t - 0.25).max(0.0) / 0.6).exp(), 0.1, 0.0, inf);
            add_tone(&mut out, |_| 330.0, |t| (t / 0.3).min(1.0) * (-(t - 0.3).max(0.0) / 0.55).exp(), 0.07, 0.0, inf);
            let mut x = noise(n, &mut rng);
            bandpass(&mut x, |t| 500.0 + 1500.0 * (t / 1.0).min(1.0), 1.5);
            add_shaped(&mut out, &x, |t| (t / 0.35).min(1.0) * (-(t - 0.35).max(0.0) / 0.5).exp(), 0.08);
            voice(&mut out, v.cast, VoiceOpts { fade_in: 0.08, ..vo(1.35, 0.08, 0.6, 0.35) });
            lowpass(&mut out, R, 2600.0);
            lowpass(&mut out, R, 2600.0);
            finish(&mut out, true);
            return out;
        }
        _ => {
            add_tone(&mut out, |t| 70.0 + 110.0 * (-t / 0.09).exp(), |t| env(t, 0.004, 0.4), 0.6, 0.0, inf);
            add_tone(&mut out, |t| 1.5 * (70.0 + 110.0 * (-t / 0.09).exp()), |t| env(t, 0.004, 0.3), 0.3, 0.0, inf);
            for _ in 0..5 {
                let f = 700.0 + rng.next_f64() * 1000.0;
                let tr = 9.0 + rng.next_f64() * 5.0;
                add_tone(&mut out, |_| f, |t| env(t, 0.02, 0.6) * (0.7 + 0.3 * (TAU * tr * t).sin()), 0.07, 0.0, inf);
            }
            let mut x = noise(n, &mut rng);
            bandpass(&mut x, |t| 500.0 + 2600.0 * (-t / 0.2).exp(), 1.2);
            add_shaped(&mut out, &x, |t| env(t, 0.01, 0.3), 0.45);
            voice(&mut out, v.cast, vo(0.78, 0.4, 0.9, 0.4));
        }
    }
    finish(&mut out, false);
    out
}

/// The heal's own clip, as it comes in.
#[derive(Clone, Debug, PartialEq)]
pub enum HealClip {
    Pending,
    Failed,
    Ready(Vec<f32>, u32),
}

/// src/systems/spell/spellImpactSound.js createSpellImpactSounds: the driver. The app builds and registers each look's samples when
/// `wants_build` names it (it holds the archive), and tells the driver with `registered`.
pub struct SpellImpactSounds {
    pub heal_clip: HealClip,
    registered: HashSet<String>,
    last: HashMap<&'static str, f64>,
}

impl Default for SpellImpactSounds {
    fn default() -> Self {
        Self { heal_clip: HealClip::Pending, registered: HashSet::new(), last: HashMap::new() }
    }
}

impl SpellImpactSounds {
    /// The engine took `key`'s samples.
    pub fn registered(&mut self, key: &str) {
        self.registered.insert(key.to_string());
    }
    pub fn is_registered(&self, key: &str) -> bool {
        self.registered.contains(key)
    }
    /// The key a play of `kind` needs on the engine: the look's own, the heal's file once in, or the chime before.
    pub fn key_for(&self, kind: &str) -> String {
        if kind == "heal" {
            if matches!(self.heal_clip, HealClip::Ready(..)) || self.registered.contains(&impact_key("heal")) {
                impact_key("heal")
            } else {
                HEAL_SYNTH_KEY.to_string()
            }
        } else {
            impact_key(kind)
        }
    }

    /// A look landing at `pos` (`now_ms` the clock), heard out to `heard` m: the play, or None (too soon after the
    /// last of its look, a bad place, or its sound not on the engine yet).
    pub fn play(
        &mut self,
        kind: &str,
        pos: [f64; 3],
        volume: f64,
        heard: f64,
        now_ms: f64,
        dice: &mut impl Dice,
    ) -> Option<Cue> {
        let k: &'static str = KINDS.iter().find(|k| **k == kind).copied().unwrap_or("magic");
        if !pos.iter().all(|v| v.is_finite()) {
            return None;
        }
        if now_ms - self.last.get(k).copied().unwrap_or(f64::NEG_INFINITY) < IMPACT_GAP_MS {
            return None;
        }
        self.last.insert(k, now_ms);
        let key = self.key_for(k);
        if !self.registered.contains(&key) {
            return None;
        }
        let (level, pitch) = if k == "heal" {
            let file = key == impact_key("heal");
            let p = 1.0 + (dice.roll() * 2.0 - 1.0) * HEAL_PITCH_SPREAD;
            (if file { impact_level("heal") } else { HEAL_SYNTH_LEVEL }, p)
        } else {
            (impact_level(k), 0.94 + dice.roll() * 0.12)
        };
        let opts =
            Opts3d { ref_distance: Some(2.5), max_distance: Some(heard), pitch: Some(pitch), ..Default::default() };
        Some(Cue::Play3d { clip: Clip::Key(key), pos, volume: volume * level, opts })
    }
}
