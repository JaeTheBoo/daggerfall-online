//! The intro's score (`src/systems/introTheme.js` IntroTheme): theme.mp3 decoded once, looped from a start 60 ms
//! ahead on the engine's clock, at the MusicVolume setting times its level, the level ramped linearly. Its time is the
//! engine's clock less that start: the engine's clock is what has been rendered, so the JS's output-latency mapping
//! (`audibleContextTime`) has no counterpart here. The theme goes straight to the output, as the JS's gain node goes
//! to the destination, past the effects' compressor.

use std::sync::Arc;

use crate::packs::{decode_audio, Decoded};

/// `INTRO_THEME_GAIN`: the score's level while the film plays.
pub const INTRO_THEME_GAIN: f64 = 0.82;
/// `MENU_THEME_GAIN`: its level under the menu.
pub const MENU_THEME_GAIN: f64 = 0.26;
/// The start is scheduled this far ahead of the clock (`startedAt = currentTime + 0.06`).
pub const START_AHEAD: f64 = 0.06;

/// The decoded score, as its two channels (a mono file plays the same on both).
#[derive(Debug, Clone)]
pub struct ThemeClip {
    pub left: Arc<[f32]>,
    pub right: Arc<[f32]>,
    pub rate: f64,
}

impl ThemeClip {
    /// theme.mp3's bytes decoded (`decodeAudioData`); None when they will not decode (the JS's "music unavailable").
    pub fn decode(bytes: Vec<u8>) -> Option<ThemeClip> {
        Self::from_decoded(decode_audio(bytes, Some("mp3"))?)
    }

    pub fn from_decoded(d: Decoded) -> Option<ThemeClip> {
        let left: Arc<[f32]> = d.channels.first()?.as_slice().into();
        let right = d.channels.get(1).map(|c| Arc::from(c.as_slice())).unwrap_or_else(|| Arc::clone(&left));
        (!left.is_empty() && d.sample_rate > 0.0).then_some(ThemeClip { left, right, rate: d.sample_rate })
    }

    /// The score's length (s).
    pub fn seconds(&self) -> f64 {
        self.left.len() as f64 / self.rate
    }
}

/// A linear ramp of the level (`linearRampToValueAtTime` from the held value).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ramp {
    from: f64,
    to: f64,
    t0: f64,
    t1: f64,
}

impl Ramp {
    fn at(&self, t: f64) -> f64 {
        if t >= self.t1 {
            self.to
        } else if t <= self.t0 {
            self.from
        } else {
            self.from + (self.to - self.from) * (t - self.t0) / (self.t1 - self.t0)
        }
    }
}

/// The playing score: its clip, its start on the engine's clock, its read position and its level.
#[derive(Debug, Clone)]
pub struct Theme {
    clip: ThemeClip,
    at: f64,
    pos: f64,
    level: Ramp,
}

impl Theme {
    /// `start()`: looped from `now + START_AHEAD`, at `level`.
    pub fn start(clip: ThemeClip, now: f64, level: f64) -> Theme {
        let level = level.clamp(0.0, 1.0);
        Theme { clip, at: now + START_AHEAD, pos: 0.0, level: Ramp { from: level, to: level, t0: now, t1: now } }
    }

    /// `setLevel(level, seconds)`: from the level held at `now` to `level` over `seconds` (at least 10 ms).
    pub fn set_level(&mut self, now: f64, level: f64, seconds: f64) {
        let held = self.level.at(now);
        self.level = Ramp { from: held, to: level.clamp(0.0, 1.0), t0: now, t1: now + seconds.max(0.01) };
    }

    /// `time()`: seconds into the score at `now`, 0 before it starts.
    pub fn time(&self, now: f64) -> f64 {
        (now - self.at).max(0.0)
    }

    /// Add the block starting at `t0` into interleaved stereo `out` at the engine's `rate`, times `volume`.
    pub fn mix(&mut self, out: &mut [f32], t0: f64, rate: f64, volume: f64) {
        let n = self.clip.left.len();
        let step = self.clip.rate / rate;
        for (k, frame) in out.chunks_exact_mut(2).enumerate() {
            let t = t0 + k as f64 / rate;
            if t < self.at {
                continue;
            }
            let i = self.pos as usize % n;
            let j = (i + 1) % n;
            let x = self.pos.fract();
            let g = self.level.at(t) * volume;
            let s = |c: &[f32]| ((c[i] as f64 * (1.0 - x) + c[j] as f64 * x) * g) as f32;
            frame[0] += s(&self.clip.left);
            frame[1] += s(&self.clip.right);
            self.pos = (self.pos + step) % n as f64;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip() -> ThemeClip {
        let left: Arc<[f32]> = (0..100).map(|i| i as f32 / 100.0).collect();
        ThemeClip { right: Arc::clone(&left), left, rate: 100.0 }
    }

    #[test]
    fn starts_ahead_loops_and_ramps() {
        let mut t = Theme::start(clip(), 1.0, INTRO_THEME_GAIN);
        assert_eq!(t.time(1.0), 0.0);
        assert!((t.time(2.06) - 1.0).abs() < 1e-12);
        let mut out = vec![0.0f32; 2 * 300];
        t.mix(&mut out, 1.0, 100.0, 1.0);
        assert_eq!(out[0], 0.0, "silent before the start");
        assert!(out[2 * 5] == 0.0 && out[2 * 7] > 0.0, "begins at 60 ms");
        // 294 frames after the start: the clip of 100 has looped twice
        assert!((t.pos - 94.0).abs() < 1e-9, "{}", t.pos);
        t.set_level(4.0, MENU_THEME_GAIN, 1.0);
        assert_eq!(t.level.at(4.0), INTRO_THEME_GAIN);
        assert!((t.level.at(4.5) - (INTRO_THEME_GAIN + MENU_THEME_GAIN) / 2.0).abs() < 1e-12);
        assert_eq!(t.level.at(9.0), MENU_THEME_GAIN);
    }

    /// The repo's own theme.mp3 (DFO's asset, not ARENA2) decodes through symphonia's mp3.
    #[test]
    fn the_repo_theme_decodes() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/assets/intro/theme.mp3");
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("skip: no {path}");
            return;
        };
        let c = ThemeClip::decode(bytes).expect("theme.mp3 decodes");
        assert!(c.rate == 44100.0 || c.rate == 48000.0, "{}", c.rate);
        assert!(c.seconds() > 60.0, "{}", c.seconds());
        assert!(c.left.iter().any(|&s| s.abs() > 0.1), "not silence");
    }
}
