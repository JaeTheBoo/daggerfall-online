//! `src/systems/chopAct.js`: the wood-axe's act. A ring shrinks onto the notch; a chop while it stands within the
//! band is a Clean Cut, worth two. The report rides the gather's intent; the server rules the yield.

use dfo_trades::professions::law::{chops_for, ring_band, CHOP_ACT};

/// `src/characters/weaponStates.js` MELEE_HIT_SHARE: the share of a swing before its blow lands.
pub const MELEE_HIT_SHARE: f64 = 0.4;

/// The swing's rest after its blow.
pub fn chop_rest_s() -> f64 {
    CHOP_ACT.swing_s * (1.0 - MELEE_HIT_SHARE)
}

/// `ringAt(t)`: the ring's size (times the notch's) `t` seconds into a pass.
pub fn ring_at(t: f64) -> f64 {
    CHOP_ACT.ring_from - ((CHOP_ACT.ring_from - 1.0) * t) / CHOP_ACT.ring_s
}

/// `RING_PASS_S`: one pass, from `ringFrom` down to `ringTo`.
pub fn ring_pass_s() -> f64 {
    (CHOP_ACT.ring_s * (CHOP_ACT.ring_from - CHOP_ACT.ring_to)) / (CHOP_ACT.ring_from - 1.0)
}

/// The last chop's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chop {
    Clean,
    Plain,
}

/// What a finished act reports.
#[derive(Debug, Clone, PartialEq)]
pub struct ChopReport {
    pub chops: f64,
    pub cuts: f64,
    pub clean: bool,
}

/// `createChopAct({ tier, rank, band, lumberjack, gentle })`'s state.
#[derive(Debug, Clone, PartialEq)]
pub struct ChopAct {
    pub need: f64,
    pub points: f64,
    pub chops: f64,
    pub cuts: f64,
    pub done: bool,
    pub cancelled: bool,
    pub gentle: bool,
    pub ring: f64,
    pub band: f64,
    pub swing: f64,
    pub last: Option<Chop>,
    pub landed: f64,
    pub creaked: bool,
}

impl ChopAct {
    pub fn new(tier: f64, rank: f64, band: f64, lumberjack: bool, gentle: bool) -> Self {
        Self {
            need: chops_for(tier, lumberjack),
            points: 0.0,
            chops: 0.0,
            cuts: 0.0,
            done: false,
            cancelled: false,
            gentle,
            ring: 0.0,
            band: if gentle { 0.0 } else { ring_band(rank, band) },
            swing: 0.0,
            last: None,
            landed: 0.0,
            creaked: false,
        }
    }
    /// `progress`.
    pub fn progress(&self) -> f64 {
        dfo_motor::jsmath::min(1.0, self.points / self.need)
    }
    /// `ring`.
    pub fn ring_size(&self) -> f64 {
        ring_at(self.ring)
    }
    /// `inBand`.
    pub fn in_band(&self) -> bool {
        !self.gentle && (ring_at(self.ring) - 1.0).abs() <= self.band
    }
    /// `swing`: the share of the swing left.
    pub fn swing_share(&self) -> f64 {
        if self.swing > 0.0 {
            self.swing / CHOP_ACT.swing_s
        } else {
            0.0
        }
    }
    /// `landsIn`.
    pub fn lands_in(&self) -> f64 {
        dfo_motor::jsmath::max(0.0, self.swing - chop_rest_s())
    }
    /// `tick(dt, { attack })`.
    pub fn tick(&mut self, dt: f64, attack: bool) {
        let rest = chop_rest_s();
        let aloft = self.swing > rest;
        self.swing = dfo_motor::jsmath::max(0.0, self.swing - dt);
        if aloft && !(self.swing > rest) {
            self.landed += 1.0;
        }
        if self.done || self.cancelled {
            return;
        }
        if dt.is_finite() && dt > 0.0 {
            self.ring += dt;
            if self.ring >= ring_pass_s() {
                self.ring -= ring_pass_s();
            }
        }
        if !attack || self.swing > 0.0 {
            return;
        }
        self.swing = CHOP_ACT.swing_s;
        let clean = self.in_band();
        self.chops += 1.0;
        self.points += if clean { 2.0 } else { 1.0 };
        if clean {
            self.cuts += 1.0;
        }
        self.last = Some(if clean { Chop::Clean } else { Chop::Plain });
        self.ring = 0.0;
        if !self.creaked && self.points >= self.need * CHOP_ACT.creak_at {
            self.creaked = true;
        }
        if self.points >= self.need {
            self.done = true;
        }
    }
    /// `cancel()`.
    pub fn cancel(&mut self) {
        self.cancelled = true;
    }
    /// `report()`: None until done.
    pub fn report(&self) -> Option<ChopReport> {
        self.done.then_some(ChopReport {
            chops: self.chops,
            cuts: self.cuts,
            clean: !self.gentle && self.cuts == self.chops,
        })
    }
}
