//! `src/systems/heatAct.js`: the heat, Smithing's act at the anvil. The ingot's glow rises and falls; strike three times
//! while it is in the band. The act is the client's, so the service reads only `clean` and moves its roll by one
//! quality step at most. Gentle acts strike plain: every strike counts, none is a hit, no act is clean.

use crate::js::{jsmath, to_int32};

/// `src/net/recipeLaw.js` HEAT_ACT: three strikes, a two-second breath, the band's floor and width, a hammer's gap.
pub const HEAT_STRIKES: usize = 3;
pub const HEAT_PERIOD_S: f64 = 2.0;
pub const HEAT_BAND_LO: f64 = 0.62;
pub const HEAT_BAND_W: f64 = 0.2;
pub const HEAT_GAP_S: f64 = 0.35;
/// `src/systems/stitchAct.js` PRESS_LEAD_MAX_S: how far past the act's last frame a press's own moment may stand.
pub const PRESS_LEAD_MAX_S: f64 = 0.1;

/// `glowAt(t)`: 0 cold to 1 white; it starts cold and breathes.
pub fn glow_at(t: f64) -> f64 {
    0.5 - 0.5 * jsmath::cos((2.0 * std::f64::consts::PI * t) / HEAT_PERIOD_S)
}

/// `heatWindow(band)`: the band the act is struck in, `[lo, hi]`, never past white.
pub fn heat_window(band: f64) -> [f64; 2] {
    let w = HEAT_BAND_W * band;
    let hi = jsmath::min(1.0, HEAT_BAND_LO + w);
    [hi - w, hi]
}

/// `Math.max(0, Math.min(PRESS_LEAD_MAX_S, Number(lead) || 0))`.
pub fn press_lead(lead: f64) -> f64 {
    let l = if lead.is_nan() { 0.0 } else { lead };
    jsmath::max(0.0, jsmath::min(PRESS_LEAD_MAX_S, l))
}

/// The act's report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeatReport {
    pub strikes: usize,
    pub hits: usize,
    pub clean: bool,
}

/// `createHeatAct({ band, gentle })`'s machine.
#[derive(Clone, Debug, PartialEq)]
pub struct HeatAct {
    pub t: f64,
    pub lo: f64,
    pub hi: f64,
    pub strikes: Vec<bool>,
    pub last_at: f64,
    pub done: bool,
    pub gentle: bool,
}

impl HeatAct {
    pub fn new(band: f64, gentle: bool) -> Self {
        let [lo, hi] = heat_window(band);
        HeatAct { t: 0.0, lo, hi, strikes: Vec::new(), last_at: f64::NEG_INFINITY, done: false, gentle }
    }

    /// The glow now.
    pub fn glow(&self) -> f64 {
        glow_at(self.t)
    }

    /// Whether the glow stands in the band now.
    pub fn in_band(&self) -> bool {
        let g = glow_at(self.t);
        g >= self.lo && g <= self.hi
    }

    pub fn tick(&mut self, dt: f64) {
        if !self.done && dt.is_finite() && dt > 0.0 {
            self.t += dt;
        }
    }

    /// A strike: `Some(true)` on the band, `Some(false)` off it, `None` too soon after the last or once the act is over.
    pub fn strike(&mut self, lead: f64) -> Option<bool> {
        let at = self.t + press_lead(lead);
        if self.done || at - self.last_at < HEAT_GAP_S {
            return None;
        }
        let g = glow_at(at);
        let hit = !self.gentle && g >= self.lo && g <= self.hi;
        self.strikes.push(hit);
        self.last_at = at;
        if self.strikes.len() >= HEAT_STRIKES {
            self.done = true;
        }
        Some(hit)
    }

    pub fn cancel(&mut self) {
        self.done = true;
    }

    pub fn report(&self) -> HeatReport {
        let hits = self.strikes.iter().filter(|h| **h).count();
        HeatReport {
            strikes: self.strikes.len(),
            hits,
            clean: !self.gentle && self.strikes.len() >= HEAT_STRIKES && hits == self.strikes.len(),
        }
    }
}

/// `x | 0` for a count read from a number.
pub(crate) fn int_of(x: f64) -> i64 {
    i64::from(to_int32(x))
}
