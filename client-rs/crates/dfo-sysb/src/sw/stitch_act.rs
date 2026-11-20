//! The stitch, Outfitting's act at the loom (src/systems/stitchAct.js): eight presses on a beat. The act is the
//! client's; its report moves the service's roll by one quality step at most (the service reads `clean`).

/// src/net/recipeLaw.js `STITCH_ACT`: eight stitches, a beat every 0.75 s, a band 0.2 wide, 0.25 s between stitches.
pub const STITCHES: usize = 8;
/// The beat's period in seconds.
pub const BEAT_S: f64 = 0.75;
/// The band's width, as a share of the beat.
pub const BAND_W: f64 = 0.2;
/// The least time between two stitches.
pub const GAP_S: f64 = 0.25;
/// The most a press is judged past the act's last frame (`PRESS_LEAD_MAX_S`).
pub const PRESS_LEAD_MAX_S: f64 = 0.1;

/// src/net/recipeLaw.js `beatAt(t)`: where the beat stands at `t` seconds, 0 to 1.
pub fn beat_at(t: f64) -> f64 {
    ((t / BEAT_S) % 1.0 + 1.0) % 1.0
}

/// src/net/recipeLaw.js `onBeat(u, w)`.
pub fn on_beat(u: f64, w: f64) -> bool {
    u <= w / 2.0 || u >= 1.0 - w / 2.0
}

/// The act's report: its stitches, those on the beat, and whether it was clean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StitchReport {
    /// Stitches made.
    pub stitches: usize,
    /// Stitches on the beat.
    pub hits: usize,
    /// Eight, every one on the beat (never for a gentle act).
    pub clean: bool,
}

/// `createStitchAct({ band, gentle })`.
#[derive(Clone, Debug, PartialEq)]
pub struct StitchAct {
    /// The act's clock.
    pub t: f64,
    /// The band's width, times the attribute band.
    pub w: f64,
    /// Each stitch, on the beat or not.
    pub stitches: Vec<bool>,
    last_at: f64,
    /// Over: eight stitches, or let go.
    pub done: bool,
    gentle: bool,
}

impl StitchAct {
    /// A new act; `band` the attribute band's widening (recipeLaw stitchBand).
    pub fn new(band: f64, gentle: bool) -> StitchAct {
        StitchAct { t: 0.0, w: BAND_W * band, stitches: Vec::new(), last_at: f64::NEG_INFINITY, done: false, gentle }
    }
    /// Where the beat stands now.
    pub fn beat(&self) -> f64 {
        beat_at(self.t)
    }
    /// Whether a stitch now would be on the beat.
    pub fn on_beat(&self) -> bool {
        on_beat(beat_at(self.t), self.w)
    }
    /// The clock moves on by `dt`.
    pub fn tick(&mut self, dt: f64) {
        if !self.done && dt.is_finite() && dt > 0.0 {
            self.t += dt;
        }
    }
    /// A stitch `lead` seconds past the last frame: Some(on the beat), or None when too soon or over.
    pub fn stitch(&mut self, lead: f64) -> Option<bool> {
        let lead = if lead.is_nan() { 0.0 } else { lead };
        let at = self.t + crate::js::max(0.0, crate::js::min(PRESS_LEAD_MAX_S, lead));
        if self.done || at - self.last_at < GAP_S {
            return None;
        }
        let hit = !self.gentle && on_beat(beat_at(at), self.w);
        self.stitches.push(hit);
        self.last_at = at;
        if self.stitches.len() >= STITCHES {
            self.done = true;
        }
        Some(hit)
    }
    /// Let go: no more stitches.
    pub fn cancel(&mut self) {
        self.done = true;
    }
    /// The act's report.
    pub fn report(&self) -> StitchReport {
        let hits = self.stitches.iter().filter(|h| **h).count();
        StitchReport {
            stitches: self.stitches.len(),
            hits,
            clean: !self.gentle && self.stitches.len() >= STITCHES && hits == self.stitches.len(),
        }
    }
}
