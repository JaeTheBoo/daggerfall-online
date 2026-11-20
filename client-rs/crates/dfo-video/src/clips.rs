//! Plays a video's audio clips, each at its own start time on the audio clock. In the JS each clip is a WebAudio
//! buffer source started at `when`; dfo-audio's engine has no door for a clip that is not a DAGGER.SND record, so the
//! host renders the engine first and then adds this mixer on top of the same buffer. The mixer's clock is the audio
//! clock the [`crate::VideoPlayer`] paces on: pass [`ClipMixer::now`] to `next`.

use crate::Clip;

#[derive(Default)]
pub struct ClipMixer {
    now: f64,
    /// Each clip with its read position in clip samples.
    clips: Vec<(Clip, f64)>,
}

impl ClipMixer {
    pub fn new(now: f64) -> Self {
        Self { now, clips: Vec::new() }
    }

    /// Seconds on the audio clock: the end of the last block mixed.
    pub fn now(&self) -> f64 {
        self.now
    }

    pub fn schedule(&mut self, clip: Clip) {
        self.clips.push((clip, 0.0));
    }

    /// Clips not yet played to their end.
    pub fn pending(&self) -> usize {
        self.clips.len()
    }

    /// Adds the clips to interleaved stereo `out` at `rate` frames a second (linear resampling), then moves the clock
    /// on by the block. A clip whose start has passed starts at once, as a late WebAudio `start(when)` does.
    pub fn mix(&mut self, out: &mut [f32], rate: f64) {
        let t0 = self.now;
        for (c, pos) in &mut self.clips {
            let step = c.sample_rate as f64 / rate;
            let first = if *pos == 0.0 { ((c.at - t0) * rate).ceil().max(0.0) as usize } else { 0 };
            for frame in out.chunks_exact_mut(2).skip(first) {
                let i = *pos as usize;
                let Some(&a) = c.samples.get(i) else { break };
                let b = c.samples.get(i + 1).copied().unwrap_or(0.0);
                let x = *pos - i as f64;
                let s = ((a as f64 * (1.0 - x) + b as f64 * x) * c.volume) as f32;
                frame[0] += s;
                frame[1] += s;
                *pos += step;
            }
        }
        self.clips.retain(|(c, pos)| (*pos as usize) < c.samples.len());
        self.now = t0 + (out.len() / 2) as f64 / rate;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_start_on_time_and_end() {
        let mut m = ClipMixer::new(0.0);
        m.schedule(Clip { at: 0.5, samples: vec![1.0; 4], sample_rate: 4, volume: 0.5 });
        let mut out = vec![0.0; 8];
        m.mix(&mut out, 4.0); // 0.0..1.0: the clip starts at frame 2
        assert_eq!(out, vec![0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 0.5, 0.5]);
        assert_eq!(m.now(), 1.0);
        let mut out = vec![0.0; 8];
        m.mix(&mut out, 4.0); // the clip's last two samples (the last fades to the silence after it), then nothing
        assert_eq!(out, vec![0.5, 0.5, 0.5, 0.5, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(m.pending(), 0);
    }
}
