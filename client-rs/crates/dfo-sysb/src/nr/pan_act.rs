//! The pan, Cooking's act at the fire (src/systems/panAct.js): each pan's heat climbs from raw to burnt, and a take
//! in its window is done. CLIENT-DECIDES: the act's `clean` report moves the service by its bounded step.

/// src/net/recipeLaw.js `PAN_ACT`.
pub mod law {
    pub const PANS: f64 = 3.0;
    pub const FEAST_PANS: f64 = 5.0;
    pub const BURN_S: f64 = 3.0;
    pub const LO: f64 = 0.6;
    pub const W: f64 = 0.12;
    pub const MASTER_WIDEN: f64 = 0.5;
    pub const SKILLET: f64 = 1.5;
    pub const PACE_LO: f64 = 0.85;
    pub const PACE_HI: f64 = 1.2;
    pub const GAP_S: f64 = 0.3;
    /// src/systems/stitchAct.js `PRESS_LEAD_MAX_S`.
    pub const PRESS_LEAD_MAX_S: f64 = 0.1;
    /// `PROF_RANK_MAX`.
    pub const PROF_RANK_MAX: f64 = 100.0;
}

/// `panWindow(rank, band, skillet)` (src/net/recipeLaw.js): the done band, never past 0.95.
pub fn pan_window(rank: f64, band: f64, skillet: bool) -> [f64; 2] {
    let r = crate::js::max(0.0, crate::js::min(law::PROF_RANK_MAX, rank));
    let w =
        law::W * band * (1.0 + (law::MASTER_WIDEN * r) / law::PROF_RANK_MAX) * if skillet { law::SKILLET } else { 1.0 };
    [law::LO, crate::js::min(0.95, law::LO + w)]
}

/// What one act's report says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanReport {
    pub pans: usize,
    pub hits: usize,
    pub burnt: usize,
    pub clean: bool,
}

/// One cooking act.
pub struct PanAct<R: FnMut() -> f64> {
    rng: R,
    gentle: bool,
    pub t: f64,
    pub need: usize,
    pub lo: f64,
    pub hi: f64,
    pub heat: f64,
    pub rate: f64,
    pub takes: Vec<bool>,
    pub burnt: usize,
    pub last_at: f64,
    pub done: bool,
}

impl<R: FnMut() -> f64> PanAct<R> {
    fn pace(&mut self) -> f64 {
        let r = (self.rng)();
        let r = if r.is_nan() { 0.0 } else { r };
        law::PACE_LO + (law::PACE_HI - law::PACE_LO) * crate::js::max(0.0, crate::js::min(1.0, r))
    }
    /// `createPanAct({ pans, done, gentle, rng })`.
    pub fn new(pans: f64, done: [f64; 2], gentle: bool, rng: R) -> Self {
        let mut a = PanAct {
            rng,
            gentle,
            t: 0.0,
            need: f64::from(crate::js::to_int32(pans)).max(1.0) as usize,
            lo: done[0],
            hi: done[1],
            heat: 0.0,
            rate: 0.0,
            takes: Vec::new(),
            burnt: 0,
            last_at: f64::NEG_INFINITY,
            done: false,
        };
        a.rate = a.pace() / law::BURN_S;
        a
    }
    fn window(&self, h: f64) -> bool {
        !self.gentle && h >= self.lo && h <= self.hi
    }
    fn off(&mut self, ok: bool, at: f64) {
        self.takes.push(ok);
        self.last_at = at;
        if self.takes.len() >= self.need {
            self.done = true;
            return;
        }
        self.heat = 0.0;
        self.rate = self.pace() / law::BURN_S;
    }
    /// `inWindow`: the pan on the fire is done now.
    pub fn in_window(&self) -> bool {
        !self.done && self.window(self.heat)
    }
    /// `tick(dt)`: the heat climbs; a pan left to 1 burns and the next goes on.
    pub fn tick(&mut self, dt: f64) {
        if self.done || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.t += dt;
        self.heat += self.rate * dt;
        if self.heat >= 1.0 {
            self.burnt += 1;
            self.heat = 1.0;
            let t = self.t;
            self.off(false, t);
        }
    }
    /// `take(lead)`: Some(done) for the pan taken off, None too soon after the last or the act over.
    pub fn take(&mut self, lead: f64) -> Option<bool> {
        let l = crate::js::max(0.0, crate::js::min(law::PRESS_LEAD_MAX_S, if lead.is_nan() { 0.0 } else { lead }));
        let at = self.t + l;
        if self.done || at - self.last_at < law::GAP_S {
            return None;
        }
        let ok = self.window(crate::js::min(1.0, self.heat + self.rate * l));
        self.off(ok, at);
        Some(ok)
    }
    /// `cancel()`.
    pub fn cancel(&mut self) {
        self.done = true;
    }
    /// `report()`.
    pub fn report(&self) -> PanReport {
        let hits = self.takes.iter().filter(|&&t| t).count();
        PanReport {
            pans: self.takes.len(),
            hits,
            burnt: self.burnt,
            clean: self.takes.len() >= self.need && hits == self.takes.len(),
        }
    }
}
