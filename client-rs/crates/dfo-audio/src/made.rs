//! The port's made sounds' shared parts: the seeded die (`src/systems/soundscape/bedDsp.js` mulberry32, the same
//! generator as `src/systems/wind/wind.js` seededRng and `src/systems/arena/arenaLadder.js`), the cookbook's second-order section, and the
//! crowd's mixer, noise, one-pole filters and levelling (`src/systems/arena/arenaSound.js`).
//!
//! Buffers are `f32` as the JS's Float32Arrays are; the arithmetic is `f64` as the JS's numbers are.

// The checks below keep the JS's NaN-false comparisons and its index loops, so the draws line up.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use std::f64::consts::PI;

/// mulberry32: a small seeded generator, [0, 1) (src/systems/soundscape/bedDsp.js mulberry32).
#[derive(Clone, Debug)]
pub struct Mulberry32(u32);

impl Mulberry32 {
    pub fn new(seed: u32) -> Self {
        Self(seed)
    }
    pub fn next_f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4_294_967_296.0
    }
}

/// A die the drivers roll: Math.random in the JS, any source here.
pub trait Dice {
    fn roll(&mut self) -> f64;
}
impl Dice for Mulberry32 {
    fn roll(&mut self) -> f64 {
        self.next_f64()
    }
}
impl<F: FnMut() -> f64> Dice for F {
    fn roll(&mut self) -> f64 {
        self()
    }
}

/// JS Math.round: halves up.
pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// The section kinds a bed's chain runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Lowpass,
    Bandpass,
    Highpass,
}

/// src/systems/soundscape/bedDsp.js section: the audio EQ cookbook's band-pass (0 dB peak), low-pass or high-pass, a0 divided out:
/// [b0, b1, b2, a1, a2].
pub fn section(kind: Section, f0: f64, q: f64, fs: f64) -> [f64; 5] {
    let w0 = 2.0 * PI * f0 / fs;
    let cos = w0.cos();
    let alpha = w0.sin() / (2.0 * q);
    let a0 = 1.0 + alpha;
    let b = match kind {
        Section::Bandpass => [alpha, 0.0, -alpha],
        Section::Highpass => [(1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0],
        Section::Lowpass => [(1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0],
    };
    [b[0] / a0, b[1] / a0, b[2] / a0, (-2.0 * cos) / a0, (1.0 - alpha) / a0]
}

/// src/systems/arena/arenaSound.js addVoice's options.
#[derive(Clone, Copy)]
pub struct VoiceOpts<'a> {
    pub ratio: f64,
    pub offset: f64,
    pub gain: f64,
    pub wrap: bool,
    pub env: Option<&'a dyn Fn(f64) -> f64>,
    pub take: f64,
    pub fade_in: f64,
    pub fade_out: f64,
}

impl Default for VoiceOpts<'_> {
    fn default() -> Self {
        Self {
            ratio: 1.0,
            offset: 0.0,
            gain: 1.0,
            wrap: false,
            env: None,
            take: f64::INFINITY,
            fade_in: 0.0,
            fade_out: 0.0,
        }
    }
}

/// src/systems/arena/arenaSound.js addVoice: `src` (at `src_rate`) resampled by `ratio` into `out` (at `rate`) from `offset` s, wrapping
/// round it when `wrap`, at `gain`, cut to `take` s with its fades.
pub fn add_voice(out: &mut [f32], rate: f64, src: Option<&[f32]>, src_rate: f64, o: VoiceOpts) {
    let Some(src) = src.filter(|s| !s.is_empty()) else { return };
    let step = src_rate / rate * o.ratio;
    let len = ((src.len() as f64 / step).floor()).min((o.take * rate).floor());
    if !(len > 0.0) {
        return;
    }
    let len = len as i64;
    let start = (o.offset * rate).floor() as i64;
    let faded = o.fade_in > 0.0 || o.fade_out > 0.0;
    let fi = (o.fade_in * rate).max(1.0);
    let fo = (o.fade_out * rate).max(1.0);
    let n = out.len() as i64;
    for i in 0..len {
        let mut j = start + i;
        if o.wrap {
            j = j.rem_euclid(n);
        } else if j < 0 || j >= n {
            continue;
        }
        let p = i as f64 * step;
        let k = p.floor() as usize;
        let f = p - k as f64;
        let a = src.get(k).copied().unwrap_or(0.0) as f64;
        let b = src.get(k + 1).or(src.get(k)).copied().unwrap_or(0.0) as f64;
        let s = a * (1.0 - f) + b * f;
        let e = o.env.map_or(1.0, |e| e(j as f64 / n as f64));
        let fade = if faded { 1f64.min(i as f64 / fi).min((len - i) as f64 / fo) } else { 1.0 };
        let j = j as usize;
        out[j] = (out[j] as f64 + s * o.gain * e * fade) as f32;
    }
}

/// src/systems/arena/arenaSound.js noise: white noise from the die.
pub fn noise(n: usize, rng: &mut Mulberry32) -> Vec<f32> {
    (0..n).map(|_| (rng.next_f64() * 2.0 - 1.0) as f32).collect()
}

/// src/systems/arena/arenaSound.js lowpass: a one-pole low-pass at `hz`, in place.
pub fn lowpass(x: &mut [f32], rate: f64, hz: f64) {
    let a = 1.0 - (-hz * 2.0 * PI / rate).exp();
    let mut y = 0.0f64;
    for s in x.iter_mut() {
        y += a * (*s as f64 - y);
        *s = y as f32;
    }
}

/// src/systems/arena/arenaSound.js lowpassLoop: the low-pass run on from the state the loop's end leaves, so the seam has no step.
pub fn lowpass_loop(x: &mut [f32], rate: f64, hz: f64) {
    let a = 1.0 - (-hz * 2.0 * PI / rate).exp();
    let mut y = 0.0f64;
    for s in x.iter() {
        y += a * (*s as f64 - y);
    }
    for s in x.iter_mut() {
        y += a * (*s as f64 - y);
        *s = y as f32;
    }
}

/// src/systems/arena/arenaSound.js highpass: a one-pole high-pass at `hz`, in place.
pub fn highpass(x: &mut [f32], rate: f64, hz: f64) {
    let a = (-hz * 2.0 * PI / rate).exp();
    let (mut px, mut y) = (0.0f64, 0.0f64);
    for s in x.iter_mut() {
        y = a * (y + *s as f64 - px);
        px = *s as f64;
        *s = y as f32;
    }
}

/// src/systems/arena/arenaSound.js band: noise between `lo` and `hi` Hz.
pub fn band(n: usize, rate: f64, rng: &mut Mulberry32, lo: f64, hi: f64) -> Vec<f32> {
    let mut x = noise(n, rng);
    highpass(&mut x, rate, lo);
    lowpass(&mut x, rate, hi);
    x
}

/// src/systems/arena/arenaSound.js rms.
pub fn rms(x: &[f32]) -> f64 {
    if x.is_empty() {
        return 0.0;
    }
    let s: f64 = x.iter().map(|&v| v as f64 * v as f64).sum();
    (s / x.len() as f64).sqrt()
}

/// src/systems/arena/arenaSound.js level: `x` to `target` RMS, its peaks held under 0.98 by a tanh knee over 0.7.
pub fn level(x: &mut [f32], target: f64) {
    let r = rms(x);
    let k = if r > 1e-9 { target / r } else { 0.0 };
    for s in x.iter_mut() {
        let v = *s as f64 * k;
        *s = if v.abs() < 0.7 { v } else { v.signum() * (0.7 + 0.28 * ((v.abs() - 0.7) / 0.28).tanh()) } as f32;
    }
}

/// src/systems/arena/arenaSound.js swell: up over `a` (a share of the whole), held, down over `r`.
pub fn swell(a: f64, r: f64) -> impl Fn(f64) -> f64 {
    move |t| {
        if t < a {
            t / a
        } else if t > 1.0 - r {
            ((1.0 - t) / r).max(0.0)
        } else {
            1.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mulberry_matches_its_published_first_draws() {
        // mulberry32(0)'s first draw, as the JS answers it.
        let mut r = Mulberry32::new(0);
        assert_eq!((r.next_f64() * 4_294_967_296.0) as u64, 1_144_304_738);
    }

    #[test]
    fn js_round_rounds_halves_up() {
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(2.5), 3.0);
    }
}
