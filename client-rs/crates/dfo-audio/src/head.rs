//! The positional sound's head: what stands in for the JS's HRTF PannerNode (`PANNING_MODEL = 'HRTF'` in
//! `src/systems/audio.js`). The browser convolves each source with measured head-related impulse responses (IRCAM
//! Listen, in Chromium); no such kernels ship here, so this is the spherical-head model of Brown and Duda (1998):
//!
//! - the time difference: the far ear hears the source later, by Woodworth's (a/c)(θ + sin θ), up to ~0.66 ms;
//! - the head's shadow: a one-pole, one-zero filter per ear whose high band rises toward the source's side (+6 dB)
//!   and falls away from it (-20 dB), by the angle between the source and that ear;
//! - a front/back cue the sphere lacks: a source behind loses up to REAR_DEPTH of its band over REAR_CUT_HZ, as the
//!   pinna shades it.
//!
//! What it does not have of a measured HRTF: the pinna's notches (so no real elevation cue, and front/back rests on
//! the one shelf), the torso's reflection, and per-listener shape. Its loudness ahead is the equal-power panner's
//! (each ear at 1/√2), so a mix balanced on that panner keeps its level.

use crate::mix::azimuth_elevation;

/// The head's radius (m) and the speed of sound (m/s) the model is built on.
pub const HEAD_RADIUS_M: f64 = 0.0875;
pub const SPEED_OF_SOUND: f64 = 343.0;
/// Brown and Duda's shadow: the high-band gain away from the ear (α at its least) and the angle it falls to there.
const ALPHA_MIN: f64 = 0.1;
const THETA_MIN_DEG: f64 = 150.0;
/// The pinna's shade on a source behind: the band it takes, and how much of it at most.
pub const REAR_CUT_HZ: f64 = 2500.0;
pub const REAR_DEPTH: f64 = 0.5;
/// The delay line's length (frames), past the longest time difference at 192 kHz.
const RING: usize = 256;

/// What the head does to a source at one direction: each ear's delay (frames), its shadow filter's zeros (b0, b1;
/// the pole is the same for every angle), and the rear shade (0 ahead, 1 straight behind).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeadParams {
    pub delay: [f64; 2],
    pub b: [[f64; 2]; 2],
    pub rear: f64,
}

/// The shadow filter's pole term at `sample_rate` (the bilinear transform of Brown and Duda's s-plane filter).
fn pole(sample_rate: f64) -> f64 {
    let (beta, k) = (2.0 * SPEED_OF_SOUND / HEAD_RADIUS_M, 2.0 * sample_rate);
    (beta - k) / (beta + k)
}

/// The head for a source at azimuth `az` and elevation `el` (degrees, the Web Audio spec's: +90 is the right hand).
pub fn head_params(sample_rate: f64, az: f64, el: f64) -> HeadParams {
    let (az, el) = (az.to_radians(), el.to_radians());
    // the source's direction in the head's frame: x right, z ahead
    let (x, z) = (el.cos() * az.sin(), el.cos() * az.cos());
    let lateral = x.clamp(-1.0, 1.0).asin();
    let itd = HEAD_RADIUS_M / SPEED_OF_SOUND * (lateral.abs() + lateral.abs().sin()) * sample_rate;
    // the far ear waits: the left when the source is on the right
    let delay = if lateral > 0.0 { [itd, 0.0] } else { [0.0, itd] };
    let (beta, k) = (2.0 * SPEED_OF_SOUND / HEAD_RADIUS_M, 2.0 * sample_rate);
    let zeros = |toward_ear: f64| {
        let theta = toward_ear.clamp(-1.0, 1.0).acos().to_degrees();
        let alpha =
            (1.0 + ALPHA_MIN / 2.0) + (1.0 - ALPHA_MIN / 2.0) * (theta / THETA_MIN_DEG * std::f64::consts::PI).cos();
        [(beta + alpha * k) / (beta + k), (beta - alpha * k) / (beta + k)]
    };
    HeadParams { delay, b: [zeros(-x), zeros(x)], rear: (-z).max(0.0) }
}

/// One positional source's head: its delay line and filter states, moved smoothly from one block's direction to the
/// next.
pub struct Head {
    sample_rate: f64,
    a1: f64,
    rear_k: f64,
    ring: [f32; RING],
    w: usize,
    rear_low: f64,
    /// Each ear's last filter input and output.
    last: [(f64, f64); 2],
    from: Option<HeadParams>,
    to: Option<HeadParams>,
}

impl Head {
    pub fn new(sample_rate: f64) -> Self {
        Self {
            sample_rate,
            a1: pole(sample_rate),
            rear_k: 1.0 - (-std::f64::consts::TAU * REAR_CUT_HZ / sample_rate).exp(),
            ring: [0.0; RING],
            w: 0,
            rear_low: 0.0,
            last: [(0.0, 0.0); 2],
            from: None,
            to: None,
        }
    }

    /// The source's place for the next block: the head glides there from the last block's over the block.
    pub fn aim(&mut self, ear: [f64; 3], forward: [f64; 3], pos: [f64; 3]) {
        let (az, el) = azimuth_elevation(ear, forward, pos);
        let p = head_params(self.sample_rate, az, el);
        self.from = Some(self.to.unwrap_or(p));
        self.to = Some(p);
    }

    /// One mono sample in, (left, right) out; `x` in [0, 1] is how far through the block it is.
    pub fn process(&mut self, s: f64, x: f64) -> (f64, f64) {
        let (Some(a), Some(b)) = (self.from, self.to) else { return (s, s) };
        let lerp = |p: f64, q: f64| p + (q - p) * x;
        self.rear_low += (s - self.rear_low) * self.rear_k;
        let shade = 1.0 - REAR_DEPTH * lerp(a.rear, b.rear);
        let y = self.rear_low + shade * (s - self.rear_low);
        self.ring[self.w] = y as f32;
        let mut out = [0.0; 2];
        for (e, o) in out.iter_mut().enumerate() {
            let d = lerp(a.delay[e], b.delay[e]);
            let back = d.floor() as usize;
            let f = d - back as f64;
            let at = |n: usize| self.ring[(self.w + RING - n) % RING] as f64;
            let v = at(back) * (1.0 - f) + at(back + 1) * f;
            let (x1, y1) = self.last[e];
            let r = lerp(a.b[e][0], b.b[e][0]) * v + lerp(a.b[e][1], b.b[e][1]) * x1 - self.a1 * y1;
            self.last[e] = (v, r);
            *o = r * std::f64::consts::FRAC_1_SQRT_2;
        }
        self.w = (self.w + 1) % RING;
        (out[0], out[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (left, right) energy of a band of noise from a source at `pos`, the ear at the origin facing north (+z).
    fn energy(pos: [f64; 3], hz: Option<f64>) -> (f64, f64) {
        let rate = 44100.0;
        let mut h = Head::new(rate);
        h.aim([0.0; 3], [0.0, 0.0, 1.0], pos);
        let mut seed = 1u32;
        let (mut l, mut r) = (0.0, 0.0);
        for i in 0..8192 {
            let s = match hz {
                Some(f) => (i as f64 * f * std::f64::consts::TAU / rate).sin(),
                None => {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    seed as f64 / 4294967296.0 - 0.5
                }
            };
            let (a, b) = h.process(s, 1.0);
            if i > 1024 {
                l += a * a;
                r += b * b;
            }
        }
        (l, r)
    }

    #[test]
    fn a_source_on_the_right_is_louder_and_sooner_on_the_right() {
        let (l, r) = energy([5.0, 0.0, 0.0], None);
        assert!(r > 3.0 * l, "{l} {r}");
        let p = head_params(44100.0, 90.0, 0.0);
        assert_eq!(p.delay[1], 0.0);
        assert!((p.delay[0] / 44100.0 - 0.000656).abs() < 2e-5, "{:?}", p.delay);
        let (l, r) = energy([-5.0, 0.0, 0.0], None);
        assert!(l > 3.0 * r);
    }

    #[test]
    fn ahead_is_even_and_low_tones_barely_lateralise() {
        let (l, r) = energy([0.0, 0.0, 5.0], None);
        assert!((l - r).abs() < 1e-9 * l.max(1.0));
        let (l, r) = energy([5.0, 0.0, 0.0], Some(100.0));
        assert!(r / l < 1.2, "{l} {r}");
    }

    #[test]
    fn behind_differs_from_ahead() {
        let ahead = energy([2.0, 0.0, 5.0], Some(4000.0));
        let behind = energy([2.0, 0.0, -5.0], Some(4000.0));
        assert!(behind.1 < 0.6 * ahead.1, "{ahead:?} {behind:?}");
        let (fl, fr) = energy([2.0, 0.0, 5.0], Some(200.0));
        let (bl, br) = energy([2.0, 0.0, -5.0], Some(200.0));
        assert!((fl - bl).abs() / fl < 0.05 && (fr - br).abs() / fr < 0.05, "lows are kept");
    }

    #[test]
    fn dc_passes_at_one_over_root_two() {
        let mut h = Head::new(48000.0);
        h.aim([0.0; 3], [0.0, 0.0, 1.0], [3.0, 1.0, -2.0]);
        let mut o = (0.0, 0.0);
        for _ in 0..20000 {
            o = h.process(1.0, 1.0);
        }
        assert!((o.0 - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-6 && (o.1 - o.0).abs() < 1e-6, "{o:?}");
    }
}
