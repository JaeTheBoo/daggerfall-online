//! The plane, Carpentry's act at the workbench (src/systems/planeAct.js): a steady drag along the grain, its mean
//! deviation scored. CLIENT-DECIDES: the act's `clean` report moves the service's roll by one quality step at most.

use crate::js::jsmath;

/// src/net/recipeLaw.js `PLANE_ACT`.
pub mod law {
    pub const TOL: f64 = 0.18;
    pub const MASTER_WIDEN: f64 = 0.5;
    pub const MIN_S: f64 = 1.2;
    pub const MAX_S: f64 = 4.0;
    pub const HEAD_X: f64 = 0.08;
    pub const FOOT_X: f64 = 0.98;
    pub const WAVE_A: f64 = 0.35;
    pub const WAVES: f64 = 1.5;
    pub const STEP: f64 = 0.025;
}

/// `planeTolerance(rank, band)` (src/net/recipeLaw.js).
pub fn plane_tolerance(rank: f64, band: f64) -> f64 {
    law::TOL * band * (1.0 + (law::MASTER_WIDEN * crate::js::max(0.0, crate::js::min(100.0, rank))) / 100.0)
}

/// `grainAt(x, phase)` (src/net/recipeLaw.js): the grain's line, a share of the half-height.
pub fn grain_at(x: f64, phase: f64) -> f64 {
    law::WAVE_A * jsmath::sin(2.0 * std::f64::consts::PI * (law::WAVES * x + phase))
}

/// A finished pass's report.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaneReport {
    pub clean: bool,
    pub deviation: f64,
    pub seconds: f64,
    pub slips: u32,
}

/// One planing act.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaneAct {
    pub phase: f64,
    pub tol: f64,
    pub gentle: bool,
    pub planing: bool,
    pub t0: Option<f64>,
    pub x: f64,
    pub y: f64,
    pub devs: Vec<f64>,
    pub slips: u32,
    pub done: bool,
    pub cancelled: bool,
    pub deviation: f64,
    pub seconds: f64,
}

impl PlaneAct {
    /// `createPlaneAct({ rank, band, gentle, rng })`: `phase` is the one roll.
    pub fn new(rank: f64, band: f64, gentle: bool, phase: f64) -> Self {
        PlaneAct {
            phase,
            tol: plane_tolerance(rank, band),
            gentle,
            planing: false,
            t0: None,
            x: 0.0,
            y: 0.0,
            devs: Vec::new(),
            slips: 0,
            done: false,
            cancelled: false,
            deviation: 0.0,
            seconds: 0.0,
        }
    }
    /// `grain(x)`.
    pub fn grain(&self, x: f64) -> f64 {
        grain_at(x, self.phase)
    }
    /// `progress`.
    pub fn progress(&self) -> f64 {
        if self.planing {
            crate::js::min(1.0, self.x / law::FOOT_X)
        } else if self.done {
            1.0
        } else {
            0.0
        }
    }
    /// `press(x, y, t)`: a pass starts only at the grain's head.
    pub fn press(&mut self, x: f64, y: f64, _t: f64) -> bool {
        if self.done || self.cancelled || self.planing || !(x <= law::HEAD_X) {
            return false;
        }
        self.planing = true;
        self.t0 = None;
        self.x = crate::js::max(0.0, x);
        self.y = y;
        self.devs = vec![(y - grain_at(self.x, self.phase)).abs()];
        true
    }
    /// `move(x, y, t)`: each step forward measured against the grain; the foot ends the pass.
    pub fn move_to(&mut self, x: f64, y: f64, t: f64) {
        if !self.planing || self.done {
            return;
        }
        if x > self.x {
            if self.t0.is_none() {
                self.t0 = Some(t);
            }
            let (x0, y0, x1) = (self.x, self.y, crate::js::min(1.0, x));
            let n = crate::js::max(1.0, jsmath::ceil((x1 - x0) / law::STEP - 1e-9));
            let mut i = 1.0;
            while i <= n {
                self.devs.push((y0 + ((y - y0) * i) / n - grain_at(x0 + ((x1 - x0) * i) / n, self.phase)).abs());
                i += 1.0;
            }
            self.x = x1;
        }
        self.y = y;
        if self.x >= law::FOOT_X {
            self.planing = false;
            self.done = true;
            self.seconds = t - self.t0.unwrap_or(t);
            self.deviation = self.devs.iter().fold(0.0, |a, b| a + b) / self.devs.len() as f64;
        }
    }
    /// `release()`: a pass not at its foot starts again.
    pub fn release(&mut self) {
        if !self.planing || self.done {
            return;
        }
        self.planing = false;
        self.slips += 1;
        self.devs.clear();
        self.x = 0.0;
    }
    /// `cancel()`.
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.planing = false;
    }
    /// `report()`: None until a pass is done.
    pub fn report(&self) -> Option<PlaneReport> {
        if !self.done {
            return None;
        }
        let steady = self.seconds >= law::MIN_S && self.seconds <= law::MAX_S;
        Some(PlaneReport {
            clean: !self.gentle && steady && self.deviation <= self.tol,
            deviation: self.deviation,
            seconds: self.seconds,
            slips: self.slips,
        })
    }
}
