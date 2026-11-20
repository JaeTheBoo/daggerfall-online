//! A player's spell power past Daggerfall's magnitude, from `src/systems/spell/spellPower.js`: a school past 100 is
//! its potency (1% a point of the climb, online), and the port's named modifiers add a percent to the damage or take
//! points off the target's saving throw. The modifiers' answers are the caller's (they are loot and set powers).
//!
//! These multiply what a cast lands. The game server decides a cast that hurts; the client shows the figures.

use dfo_sheet::character::Character;
use dfo_sheet::{master, mentor, softcap};

/// Each effective point of a school past 100 is this much more.
pub const SCHOOL_POTENCY_PER_POINT: f64 = 0.01;
/// The least a damage spell is multiplied by, whatever its modifiers add to.
pub const SPELL_POWER_FLOOR: f64 = 0.5;
/// The skill a school pays past (skillSoftcap.js SKILL_SOFT_CAP).
pub const SKILL_SOFT_CAP: f64 = 100.0;

/// The caster and target marks the rules read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Who {
    /// `isPlayer`.
    pub is_player: bool,
    /// `peer`: a peer's stand-in.
    pub peer: bool,
    /// `servedPlayer`: a record a game server rolls from.
    pub served_player: bool,
}

/// `ownPowers`: a player's own entity (a peer's stand-in only when served).
pub fn own_powers(e: Who) -> bool {
    e.is_player && (!e.peer || e.served_player)
}

/// `ownSpellAt`: MY spell at a target that is no player. `target` None is no target.
pub fn own_spell_at(caster: Who, target: Option<Who>) -> bool {
    own_powers(caster) && target.is_some_and(|t| !t.is_player)
}

/// `ownSpellOnSelf`: MY spell on myself, outside a refereed fight (`dueling`).
pub fn own_spell_on_self(caster: Who, same_entity: bool, dueling: bool) -> bool {
    own_powers(caster) && same_entity && !dueling
}

/// `fightingClimb`: the climb a character fights with - the raw skill capped by mastery, mentored, then the softcap's
/// effective value.
pub fn fighting_climb(e: &Character, id: usize) -> f64 {
    let raw = e.skill_raw(id).or(0.0);
    softcap::effective_skill(mentor::mentored_skill(e, master::master_capped_skill(e, raw, Some(id))))
}

/// `schoolPotency`: 1 to 100, then 1% a point of the school's climb. Online and a player alone (`online` is the page's
/// lane or a served record).
pub fn school_potency(is_player: bool, online: bool, climbed: f64) -> f64 {
    if !online || !is_player {
        return 1.0;
    }
    if climbed > SKILL_SOFT_CAP {
        1.0 + (climbed - SKILL_SOFT_CAP) * SCHOOL_POTENCY_PER_POINT
    } else {
        1.0
    }
}

/// `spellPowerMult`: the potency times every modifier's percent (non-finite and zero answers skipped), never under the
/// floor. 1 unless `own_at` ([`own_spell_at`]).
pub fn spell_power_mult(own_at: bool, potency: f64, mod_pcts: &[f64]) -> f64 {
    if !own_at {
        return 1.0;
    }
    let pct = mod_pcts.iter().filter(|v| v.is_finite() && **v != 0.0).fold(0.0, |a, v| a + v);
    potency * dfo_sheet::js::max(SPELL_POWER_FLOOR, 1.0 + pct / 100.0)
}

/// `spellPierce`: the points off the target's saving throw - each positive finite answer. 0 unless `own_at`.
pub fn spell_pierce(own_at: bool, mod_points: &[f64]) -> f64 {
    if !own_at {
        return 0.0;
    }
    mod_points.iter().filter(|v| v.is_finite() && **v > 0.0).fold(0.0, |a, v| a + v)
}
