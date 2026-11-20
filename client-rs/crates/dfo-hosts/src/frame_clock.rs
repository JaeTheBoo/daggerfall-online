//! The frame clock (src/systems/frameClock.js): the main thread's share of each frame, so the FPS counter can say
//! whether a slow frame is the GPU's or ours. A host stamps `begin` at the top of its frame and `end` before it
//! re-arms; `abort` closes a frame that returned early without sampling it. Work lent between frames (a build slice)
//! is folded into the next sample. The JS keeps one clock per page; here the host owns one.

const WINDOW_MS: f64 = 1000.0;
const BEGINS: usize = 15;

/// One sample: end ms, busy ms, in-frame ms, before ms, stream ms, the frame's stamp.
type Sample = [f64; 6];

/// The last second's script time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameCpu {
    pub mean_ms: f64,
    pub worst_ms: f64,
    pub frames: usize,
    pub in_frame_ms: f64,
    pub before_ms: f64,
    pub stream_ms: f64,
}

/// One frame's script and its three parts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameSample {
    pub ms: f64,
    pub in_frame_ms: f64,
    pub before_ms: f64,
    pub stream_ms: f64,
}

#[derive(Clone, Debug, Default)]
pub struct FrameClock {
    open: Option<f64>,
    open_at: Option<f64>,
    samples: Vec<Sample>,
    lent: f64,
    last_own: f64,
    intervals: [f64; BEGINS],
    interval_count: usize,
    interval_at: usize,
    last_begin: Option<f64>,
    begun: u64,
}

impl FrameClock {
    /// frameBegin: `now` the frame's stamp (the display's beat), `started_at` when the callback itself began.
    pub fn begin(&mut self, now: f64, started_at: f64) {
        if let Some(last) = self.last_begin {
            if now > last {
                self.intervals[self.interval_at] = now - last;
                self.interval_at = (self.interval_at + 1) % BEGINS;
                if self.interval_count < BEGINS {
                    self.interval_count += 1;
                }
            }
        }
        self.last_begin = Some(now);
        self.open = Some(now);
        self.open_at = Some(started_at);
        self.begun += 1;
    }

    /// framesBegun: a count, only ever compared with itself.
    pub fn frames_begun(&self) -> u64 {
        self.begun
    }

    /// frameInterval: the median of the last 15 frame intervals, ms (60 Hz's period before two frames).
    pub fn interval(&self) -> f64 {
        if self.interval_count == 0 {
            return 1000.0 / 60.0;
        }
        let mut s = self.intervals[..self.interval_count].to_vec();
        s.sort_by(f64::total_cmp);
        s[self.interval_count >> 1]
    }

    /// lastBusy: the last frame's own script ms.
    pub fn last_busy(&self) -> f64 {
        self.last_own
    }

    /// lendFrame: work done between frames, lent to the next sample.
    pub fn lend(&mut self, ms: f64) {
        if ms > 0.0 {
            self.lent += ms;
        }
    }

    /// frameMark: the frame in flight as a token, None between frames.
    pub fn mark(&self) -> Option<f64> {
        self.open
    }

    /// frameAbort: close the frame without sampling it.
    pub fn abort(&mut self) {
        self.open = None;
        self.open_at = None;
    }

    /// frameEnd: the bottom of the frame, `now` measured.
    pub fn end(&mut self, now: f64) {
        let Some(open) = self.open else {
            self.abort();
            return;
        };
        self.last_own = (now - open).max(0.0);
        let busy = self.last_own + self.lent;
        let at = self.open_at.unwrap_or(open).max(open).min(open.max(now));
        let in_frame = (now - at).max(0.0);
        let before = (at - open).max(0.0);
        let stream = self.lent;
        self.lent = 0.0;
        self.abort();
        self.samples.push([now, busy, in_frame, before, stream, open]);
        let cut = now - WINDOW_MS;
        let i = self.samples.iter().take_while(|s| s[0] < cut).count();
        self.samples.drain(..i);
    }

    /// frameCpu: the last second's mean and worst frame, None before any frame.
    pub fn cpu(&self) -> Option<FrameCpu> {
        if self.samples.is_empty() {
            return None;
        }
        let (mut sum, mut worst, mut f, mut w, mut l) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for s in &self.samples {
            sum += s[1];
            if s[1] > worst {
                worst = s[1];
            }
            f += s[2];
            w += s[3];
            l += s[4];
        }
        let n = self.samples.len() as f64;
        Some(FrameCpu {
            mean_ms: sum / n,
            worst_ms: worst,
            frames: self.samples.len(),
            in_frame_ms: f / n,
            before_ms: w / n,
            stream_ms: l / n,
        })
    }

    /// frameSampleAt: one frame's script by the stamp it began at.
    pub fn sample_at(&self, stamp: f64) -> Option<FrameSample> {
        self.samples.iter().rev().find(|s| s[5] == stamp).map(|s| FrameSample {
            ms: s[1],
            in_frame_ms: s[2],
            before_ms: s[3],
            stream_ms: s[4],
        })
    }
}
