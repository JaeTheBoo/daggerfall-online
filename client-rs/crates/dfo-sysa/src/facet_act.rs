//! `src/systems/facetAct.js`: the facet, Jewelcrafting's act at the jeweller's bench. The stone turns toward a light
//! drawn for each facet; a press stops the turn, and within the window about the light the facet is caught. A stone let
//! turn twice round loses its facet. The act is the client's: the service reads only `clean`.

use crate::heat_act::{int_of, press_lead};
use crate::js::jsmath;

/// `src/net/recipeLaw.js` FACET_ACT.
pub const FACETS: f64 = 3.0;
pub const GEM_FACETS: f64 = 5.0;
pub const DEG_PER_S: f64 = 60.0;
pub const WINDOW_DEG: f64 = 10.0;
pub const TURNS: f64 = 2.0;
pub const LIGHT_LO: f64 = 60.0;
pub const LIGHT_HI: f64 = 300.0;
pub const FACET_GAP_S: f64 = 0.3;

/// `bearingGap(a, b)`: the angle between two bearings, 0 to 180 degrees.
pub fn bearing_gap(a: f64, b: f64) -> f64 {
    let d = ((((a - b) % 360.0) + 360.0) % 360.0).abs();
    jsmath::min(d, 360.0 - d)
}

/// The stone's bearing for how far it has turned, 0 to 360.
pub fn bearing(turned: f64) -> f64 {
    ((turned % 360.0) + 360.0) % 360.0
}

/// The act's report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FacetReport {
    pub facets: usize,
    pub hits: usize,
    pub passed: usize,
    pub clean: bool,
}

/// `createFacetAct({ facets, windowDeg, gentle, rng })`'s machine.
pub struct FacetAct {
    pub t: f64,
    pub need: usize,
    pub half: f64,
    pub turned: f64,
    pub light: f64,
    pub cuts: Vec<bool>,
    pub passed: usize,
    pub last_at: f64,
    pub done: bool,
    gentle: bool,
    rng: Box<dyn FnMut() -> f64>,
}

impl FacetAct {
    pub fn new(facets: f64, window_deg: f64, gentle: bool, rng: Box<dyn FnMut() -> f64>) -> Self {
        let w = if window_deg.is_nan() { 0.0 } else { window_deg };
        let mut a = FacetAct {
            t: 0.0,
            need: int_of(facets).max(1) as usize,
            half: jsmath::max(0.0, w) / 2.0,
            turned: 0.0,
            light: 0.0,
            cuts: Vec::new(),
            passed: 0,
            last_at: f64::NEG_INFINITY,
            done: false,
            gentle,
            rng,
        };
        a.light = a.draw_light();
        a
    }

    /// The light's bearing for a facet, by one throw of the dice.
    fn draw_light(&mut self) -> f64 {
        let r = (self.rng)();
        let r = if r.is_nan() { 0.0 } else { r };
        LIGHT_LO + (LIGHT_HI - LIGHT_LO) * jsmath::max(0.0, jsmath::min(1.0, r))
    }

    fn window(&self, turned: f64) -> bool {
        !self.gentle && bearing_gap(bearing(turned), self.light) <= self.half
    }

    fn end(&mut self, ok: bool, at: f64) {
        self.cuts.push(ok);
        self.last_at = at;
        if self.cuts.len() >= self.need {
            self.done = true;
            return;
        }
        self.turned = 0.0;
        self.light = self.draw_light();
    }

    /// The stone's bearing now.
    pub fn bearing(&self) -> f64 {
        bearing(self.turned)
    }

    /// Whether the stone stands in the light now (never under Gentle acts).
    pub fn in_window(&self) -> bool {
        !self.done && self.window(self.turned)
    }

    pub fn tick(&mut self, dt: f64) {
        if self.done || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.t += dt;
        self.turned += DEG_PER_S * dt;
        if self.turned >= 360.0 * TURNS {
            self.passed += 1;
            self.end(false, self.t);
        }
    }

    /// The turn stopped: caught, lost, or `None` too soon after the last stop or once the act is over.
    pub fn stop(&mut self, lead: f64) -> Option<bool> {
        let l = press_lead(lead);
        let at = self.t + l;
        if self.done || at - self.last_at < FACET_GAP_S {
            return None;
        }
        let ok = self.window(self.turned + DEG_PER_S * l);
        self.end(ok, at);
        Some(ok)
    }

    pub fn cancel(&mut self) {
        self.done = true;
    }

    pub fn report(&self) -> FacetReport {
        let hits = self.cuts.iter().filter(|h| **h).count();
        FacetReport {
            facets: self.cuts.len(),
            hits,
            passed: self.passed,
            clean: self.cuts.len() >= self.need && hits == self.cuts.len(),
        }
    }
}
