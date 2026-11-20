//! The limiter's compressor, the stage before the soft ceiling (`_limiter` in `src/systems/audio.js`): a
//! DynamicsCompressorNode at LIMITER's settings (threshold -3 dB, no knee, ratio 20, attack 1 ms, release 120 ms).
//!
//! The JS takes the node's make-up gain back out with `limiterTrim`, so the stage is unity below the threshold; here
//! there is no make-up to take out. Like the browser's compressor it looks ahead: the signal is delayed by
//! PRE_DELAY_S while the detector reads it undelayed. Its release is one time constant, where Chromium's adapts its
//! release curve to how far the gain has to come back.

use crate::mix::{LIMITER_ATTACK_S, LIMITER_RATIO, LIMITER_RELEASE_S, LIMITER_THRESHOLD_DB};

/// The look-ahead (s): Chromium's compressor delays its signal by 256 frames at 44.1 kHz.
pub const PRE_DELAY_S: f64 = 0.006;

/// The static curve: the gain (dB, at most 0) a peak of `in_db` takes, hard-kneed at the threshold.
pub fn compressor_gain_db(in_db: f64) -> f64 {
    if in_db <= LIMITER_THRESHOLD_DB {
        0.0
    } else {
        LIMITER_THRESHOLD_DB + (in_db - LIMITER_THRESHOLD_DB) / LIMITER_RATIO - in_db
    }
}

/// A stereo-linked feed-forward compressor over interleaved frames.
pub struct Compressor {
    delay: [Vec<f32>; 2],
    at: usize,
    gain_db: f64,
    attack: f64,
    release: f64,
}

impl Compressor {
    pub fn new(sample_rate: f64) -> Self {
        let n = ((PRE_DELAY_S * sample_rate).round() as usize).max(1);
        let k = |s: f64| 1.0 - (-1.0 / (s * sample_rate)).exp();
        Self {
            delay: [vec![0.0; n], vec![0.0; n]],
            at: 0,
            gain_db: 0.0,
            attack: k(LIMITER_ATTACK_S),
            release: k(LIMITER_RELEASE_S),
        }
    }

    /// One frame in; the frame from PRE_DELAY_S ago out, at the gain the peaks since then call for.
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        let peak = l.abs().max(r.abs()) as f64;
        let target = if peak > 0.0 { compressor_gain_db(20.0 * peak.log10()) } else { 0.0 };
        let k = if target < self.gain_db { self.attack } else { self.release };
        self.gain_db += (target - self.gain_db) * k;
        let g = 10f64.powf(self.gain_db / 20.0) as f32;
        let out = (self.delay[0][self.at] * g, self.delay[1][self.at] * g);
        self.delay[0][self.at] = l;
        self.delay[1][self.at] = r;
        self.at = (self.at + 1) % self.delay[0].len();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(c: &mut Compressor, amp: f32, n: usize, rate: f64) -> f32 {
        let mut peak = 0f32;
        for i in 0..n {
            let s = amp * (i as f64 * 440.0 * std::f64::consts::TAU / rate).sin() as f32;
            let (l, r) = c.process(s, -s);
            assert_eq!(l, -r);
            if i > n / 2 {
                peak = peak.max(l.abs());
            }
        }
        peak
    }

    #[test]
    fn quiet_passes_whole_and_loud_is_held_near_the_threshold() {
        let rate = 48000.0;
        let mut c = Compressor::new(rate);
        let quiet = sine(&mut c, 0.5, 48000, rate);
        assert!((quiet - 0.5).abs() < 1e-3, "{quiet}");
        let mut c = Compressor::new(rate);
        // 2.0 is +6 dB: 9 dB over the threshold, 0.45 dB over it after the ratio
        let loud = sine(&mut c, 2.0, 48000, rate);
        let want = 10f64.powf((LIMITER_THRESHOLD_DB + (20.0 * 2f64.log10() - LIMITER_THRESHOLD_DB) / 20.0) / 20.0);
        assert!((loud as f64 - want).abs() < 0.03, "{loud} vs {want}");
    }

    #[test]
    fn it_looks_ahead() {
        let mut c = Compressor::new(1000.0);
        let out: Vec<f32> = (0..20).map(|i| c.process(if i == 0 { 0.1 } else { 0.0 }, 0.0).0).collect();
        assert_eq!(out.iter().position(|&s| s != 0.0), Some(6));
    }
}
