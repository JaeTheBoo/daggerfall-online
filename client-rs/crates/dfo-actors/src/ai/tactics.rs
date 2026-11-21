//! The tactics brain's numbers and the parts of it the client shows: src/ai/tactics.js and src/ai/tacticsClock.js.
//!
//! The brain itself (token boards, the ring, kiting, the wind-up and landing machine, `tacticsStep`) runs the
//! foes a page hosts and mutates their AI objects in place; it is the host port's, and a CLIENT-DECIDES item
//! (src/ai/tactics.js:497). What is here is what the target bar and the glint show (`poise_track`, `foe_glint`), the poise
//! meter's fill (src/ai/tactics.js:316) and the cowardice table.

use super::foe_blows::{BLOW_COLOR, BLOW_STALE};
use super::tells::{self, TellFoe};
use crate::shared::jsmath;

pub const MELEE_TOKENS: f64 = 2.0;
pub const RANGED_TOKENS: f64 = 2.0;
pub const ENGAGE_RANGE: f64 = 14.0;
pub const SHOOT_RANGE: f64 = 51.2;
pub const RING_GAP: f64 = 1.5;
pub const RING_SLACK: f64 = 0.6;
pub const CIRCLE_SPEED: f64 = 0.4;
pub const STEP_SPEED: f64 = 0.7;
pub const SLOT_TURN: f64 = 0.15;
pub const SWING: f64 = 0.7;
pub const RECOVER_MIN: f64 = 0.8;
pub const RECOVER_MAX: f64 = 1.6;
pub const PATIENCE: f64 = 6.0;
pub const HURT_SHARE: f64 = 0.25;
pub const HURT_WINDOW: f64 = 3.0;
pub const BACKOFF: f64 = 2.0;
pub const FLEE_SHARE: f64 = 0.2;
pub const FLEE_SECONDS: f64 = 8.0;
pub const KITE_IN: f64 = 6.0;
pub const KITE_OUT: f64 = 7.0;
pub const KITE_CORNERED: f64 = 3.0;
pub const KITE_MAX: f64 = 2.0;
pub const KITE_COOLDOWN: f64 = 8.0;
pub const RECOVER_HOP: f64 = 0.4;
pub const BACKOFF_COOLDOWN: f64 = 10.0;
pub const WALK_FACE_DEG: f64 = 45.0;
pub const FACE_BACK: f64 = 1.0;
pub const RANGED_LEASE: f64 = 5.0;
pub const BACKOFF_GAP: f64 = 2.0;
pub const BACK_TURNED_DEG: f64 = 110.0;
pub const STALE: f64 = 1.5;

/// `COWARD_CLASSES`: Mage, Sorcerer, Healer, Bard, Burglar, Acrobat, Thief.
pub const COWARD_CLASSES: [i64; 7] = [128, 131, 132, 134, 135, 137, 138];
/// The base table's Animal-affinity kinds (src/characters/enemy/enemyBasics.js): Rat, Giant Bat, Grizzly Bear, Sabertooth Tiger, Spider,
/// Giant Scorpion.
const ANIMALS: [i64; 6] = [0, 3, 4, 5, 6, 20];

/// `isCoward(mobileId)`: animals and the cowardly classes break and run when badly hurt.
pub fn is_coward(mobile_id: i64) -> bool {
    COWARD_CLASSES.contains(&mobile_id) || ANIMALS.contains(&mobile_id)
}

/// The foes' own clock (src/ai/tacticsClock.js): ticked by the hosts with the foe step, never the wall's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TacticsClock {
    t: f64,
}

impl TacticsClock {
    /// `tickTactics(dt)`: a held or bad step adds nothing.
    pub fn tick(&mut self, dt: f64) {
        if dt > 0.0 && dt.is_finite() {
            self.t += dt;
        }
    }

    /// `tacticsNow()`.
    pub fn now(&self) -> f64 {
        self.t
    }
}

/// A wind-up as the brain holds it (`ai._tac.blow`): what the bar, the glint and the meter read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrainBlow {
    pub start: f64,
    pub land: f64,
    /// "poise" or "iron".
    pub guard: String,
    pub feint: bool,
    pub color: Option<[f64; 3]>,
    /// The meter's poise, set at the first blow.
    pub poise: Option<f64>,
    /// The weight taken so far.
    pub taken: Option<f64>,
}

/// The brain's state of one foe (`ai._tac`): its state name, its wind-up, when it was last stepped.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrainState {
    pub state: String,
    pub blow: Option<BrainBlow>,
    pub seen: Option<f64>,
}

impl BrainState {
    /// `unseen(s, now)`: a state nobody is stepping.
    pub fn unseen(&self, now: f64) -> bool {
        self.seen.is_some_and(|s| now - s > BLOW_STALE)
    }

    fn windup(&self) -> Option<&BrainBlow> {
        if self.state == "windup" {
            self.blow.as_ref()
        } else {
            None
        }
    }
}

/// The target bar's poise track (`poiseTrack`).
#[derive(Clone, Debug, PartialEq)]
pub struct PoiseTrack {
    /// 'empty', 'windup', 'iron', 'staggered' or 'open'.
    pub state: &'static str,
    pub fill: f64,
    pub word: &'static str,
}

/// `poiseTrack(ai)`: `None` for a foe with no brain or with the Enhanced AI switch off.
pub fn poise_track(s: Option<&BrainState>, switch_on: bool, now: f64) -> Option<PoiseTrack> {
    let s = s?;
    if !switch_on {
        return None;
    }
    let t = |state, fill, word| Some(PoiseTrack { state, fill, word });
    if s.unseen(now) {
        return t("empty", 0.0, "");
    }
    if s.state == "staggered" {
        return t("staggered", 1.0, "Staggered");
    }
    if s.state == "overreach" {
        return t("open", 0.0, "Open");
    }
    let Some(b) = s.windup() else { return t("empty", 0.0, "") };
    if b.guard == "iron" {
        return t("iron", 1.0, "Iron");
    }
    let fill = match b.poise {
        Some(p) if p > 0.0 => jsmath::min(1.0, b.taken.unwrap_or(0.0) / p),
        _ => 0.0,
    };
    t("windup", fill, "")
}

/// `foeGlint(ai, now, reduced)`: `[r, g, b, strength]` in its blow's colour, `None` for no honest wind-up.
pub fn foe_glint(s: Option<&BrainState>, now: f64, reduced: bool) -> Option<[f64; 4]> {
    let s = s?;
    let b = s.windup()?;
    if b.feint || s.unseen(now) {
        return None;
    }
    let k = tells::glint_strength(now - b.start, b.land - now, reduced);
    if !(k > 0.0) {
        return None;
    }
    let c = b.color.unwrap_or(BLOW_COLOR);
    Some([c[0], c[1], c[2], k])
}

/// The poise meter's answer to one blow on a wind-up (`windupStruck`'s fill): 'hold', or 'full' when the poise
/// broke (the brain then shatters the mark and staggers or breaks). An iron blow holds and fills nothing.
pub fn poise_meter(b: &mut BrainBlow, ent: Option<&TellFoe>, weight: f64, v: f64) -> &'static str {
    if b.guard == "iron" {
        return "hold";
    }
    let poise = match b.poise {
        Some(p) if p.is_finite() => p,
        _ => tells::poise_of(ent, weight),
    };
    b.poise = Some(poise);
    let taken = b.taken.unwrap_or(0.0) + if v > 0.0 { v } else { 0.0 };
    b.taken = Some(taken);
    if taken < poise {
        "hold"
    } else {
        "full"
    }
}

/// `staggeredNow(ent, now)` / `overreachedNow(ent, now)`: `until` the entity's `staggerUntil` or `overreachUntil`.
pub fn until_now(until: Option<f64>, now: f64) -> bool {
    until.is_some_and(|u| u.is_finite() && now < u)
}
