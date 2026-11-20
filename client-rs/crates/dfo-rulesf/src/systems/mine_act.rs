//! Mining's act at a vein or a boulder: `src/systems/mineAct.js` aimOff and createMineAct (the strikes, the glint
//! that moves over MINE_POINTS, the landed blows and the report the gather's intent carries). MINE_POINTS is
//! dfo-ui-systems `professions::reticle`; the act's numbers (MINE_ACT, strikesFor) are dfo-trades
//! `professions::law`. The die is the host's. The report rides the intent; the server bounds it and rules the yield
//! and the gems.

use dfo_motor::jsmath;
use dfo_trades::professions::law::{strikes_for, MINE_ACT};

/// `MINE_POINTS`: the five points on a node's face, `[yaw, pitch]` degrees from its centre.
pub const MINE_POINTS: [[f64; 2]; 5] = [[0.0, 0.0], [-5.0, 2.5], [5.0, 2.5], [-4.0, -2.5], [4.0, -2.5]];

/// src/characters/weaponStates.js `MELEE_HIT_SHARE`: the share of a swing before its blow lands.
const MELEE_HIT_SHARE: f64 = 0.4;

/// The swing still to run once its blow has landed.
fn rest_s() -> f64 {
    MINE_ACT.swing_s * (1.0 - MELEE_HIT_SHARE)
}

/// `aimOff(aim, point)`: degrees from the crosshair to a point on the face; no aim reads as (99, 99).
pub fn aim_off(aim: Option<(f64, f64)>, point: [f64; 2]) -> f64 {
    let (yaw, pitch) = aim.unwrap_or((99.0, 99.0));
    jsmath::hypot2(yaw - point[0], pitch - point[1])
}

/// The last strike's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strike {
    Glint,
    Plain,
}

/// A finished act's report.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MineReport {
    pub strikes: f64,
    pub glints: f64,
    pub clean: bool,
}

/// `createMineAct({ tier, band, master, gentle, rng })`'s state.
#[derive(Clone, Debug, PartialEq)]
pub struct MineAct {
    pub need: f64,
    pub points: f64,
    pub strikes: f64,
    pub glints: f64,
    pub done: bool,
    pub cancelled: bool,
    pub gentle: bool,
    /// The glinting point (-1 for none) and how long it has left.
    pub glint: i64,
    pub glint_left: f64,
    pub glint_s: f64,
    pub swing: f64,
    pub landed: f64,
    pub last: Option<Strike>,
    /// The crosshair this frame.
    pub aim: Option<(f64, f64)>,
}

impl MineAct {
    /// A new act; the first glint is drawn at once.
    pub fn new(tier: f64, band: f64, master: bool, gentle: bool, rng: &mut dyn FnMut() -> f64) -> Self {
        let glint_s = (if master { MINE_ACT.master_glint_s } else { MINE_ACT.glint_s }) * band;
        let mut a = MineAct {
            need: strikes_for(tier),
            points: 0.0,
            strikes: 0.0,
            glints: 0.0,
            done: false,
            cancelled: false,
            gentle,
            glint: -1,
            glint_left: 0.0,
            glint_s,
            swing: 0.0,
            landed: 0.0,
            last: None,
            aim: None,
        };
        a.move_glint(rng);
        a
    }

    fn move_glint(&mut self, rng: &mut dyn FnMut() -> f64) {
        if self.gentle {
            self.glint = -1;
            return;
        }
        let n = MINE_POINTS.len() as i64;
        loop {
            let g = (rng() * n as f64).floor();
            // a NaN die ends the draw on a glint JS never counts (NaN >= 0 is false): none, here
            if g.is_nan() {
                self.glint = -1;
                break;
            }
            let g = g as i64;
            if g != self.glint {
                self.glint = g;
                break;
            }
        }
        self.glint_left = self.glint_s;
    }

    /// `progress`: the strikes' count against the node's, 0 to 1.
    pub fn progress(&self) -> f64 {
        jsmath::min(1.0, self.points / self.need)
    }

    /// `swing`: the swing's phase, 0 (none) to 1 (just struck).
    pub fn swing_share(&self) -> f64 {
        if self.swing > 0.0 {
            self.swing / MINE_ACT.swing_s
        } else {
            0.0
        }
    }

    /// `landsIn`: seconds until the swing under way lands its blow.
    pub fn lands_in(&self) -> f64 {
        jsmath::max(0.0, self.swing - rest_s())
    }

    /// `tick(dt, { attack, aim })`: one frame.
    pub fn tick(&mut self, dt: f64, attack: bool, aim: Option<(f64, f64)>, rng: &mut dyn FnMut() -> f64) {
        let rest = rest_s();
        let aloft = self.swing > rest;
        self.swing = jsmath::max(0.0, self.swing - dt);
        if aloft && self.swing.partial_cmp(&rest) != Some(std::cmp::Ordering::Greater) {
            self.landed += 1.0;
        }
        if self.done || self.cancelled {
            return;
        }
        self.aim = aim;
        if !self.gentle {
            self.glint_left -= dt;
            if self.glint_left <= 0.0 {
                self.move_glint(rng);
            }
        }
        if !attack || self.swing > 0.0 {
            return;
        }
        self.swing = MINE_ACT.swing_s;
        // a die past 1 names no point: the JS throws there, this strike is plain
        let on_glint = !self.gentle
            && self.glint >= 0
            && MINE_POINTS.get(self.glint as usize).is_some_and(|&p| aim_off(aim, p) <= MINE_ACT.radius_deg);
        self.strikes += 1.0;
        self.points += if on_glint { 2.0 } else { 1.0 };
        if on_glint {
            self.glints += 1.0;
        }
        self.last = Some(if on_glint { Strike::Glint } else { Strike::Plain });
        if self.points >= self.need {
            self.done = true;
            return;
        }
        self.move_glint(rng);
    }

    /// `cancel()`: ended, nothing lost.
    pub fn cancel(&mut self) {
        self.cancelled = true;
    }

    /// `report()`: None until done; clean when every strike was on the glint.
    pub fn report(&self) -> Option<MineReport> {
        self.done.then_some(MineReport {
            strikes: self.strikes,
            glints: self.glints,
            clean: !self.gentle && self.glints == self.strikes,
        })
    }
}
