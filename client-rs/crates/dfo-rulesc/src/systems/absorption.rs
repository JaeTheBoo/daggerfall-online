//! `src/systems/absorption.js`: spell absorption. Whether a destruction spell's magicka is drunk by its target (her
//! active absorption effects, other registered chances, her career's absorption, an absorbing enchantment), and how
//! much of it.
//!
//! The spell's cost (`effectCastingCost`: dfo-magic `effect_cost` scaled by the range, floored) and whether it is a
//! destruction spell are the host's, handed in. The registered chances (`registerAbsorptionChance`) come in as a list,
//! each already read off the target. The target stays the host's JSON.

use crate::js::{jsmath, to_number};
use serde_json::Value;

/// `SPELL_ABSORPTION`: a career's absorption flags.
pub const ABSORB_NONE: f64 = 0.0;
pub const ABSORB_IN_LIGHT: f64 = 1.0;
pub const ABSORB_IN_DARKNESS: f64 = 2.0;
pub const ABSORB_ALWAYS: f64 = 4.0;
pub const ABSORB_ENCHANT_CHANCE: f64 = 50.0;
pub const SPELL_ABSORPTION_CHANCE_CAP: f64 = 50.0;
pub const ABSORB_REFUND_SCALE: f64 = 0.5;

/// The magicka an absorbed spell gives back (`absorbRefund`); `points` is `Number(points) || 0` already.
pub fn absorb_refund(points: f64) -> f64 {
    let p = if points.is_nan() { 0.0 } else { points };
    jsmath::max(0.0, jsmath::floor(p * ABSORB_REFUND_SCALE))
}

/// Whether a career absorbs spells now (`careerAbsorbs`): always, in darkness (inside or by night), or in light.
pub fn career_absorbs(career: Option<&Value>, day: bool, inside: bool) -> bool {
    let flags = career.and_then(|c| c.get("spellAbsorptionFlags")).filter(|v| !v.is_null());
    let flags = flags.and_then(Value::as_f64).unwrap_or(if flags.is_some() { f64::NAN } else { ABSORB_NONE });
    if flags == ABSORB_ALWAYS {
        true
    } else if flags == ABSORB_IN_DARKNESS {
        inside || !day
    } else if flags == ABSORB_IN_LIGHT {
        !inside && day
    } else {
        false
    }
}

fn num_or(v: Option<&Value>, d: f64) -> f64 {
    match v {
        None | Some(Value::Null) => d,
        Some(x) => to_number(Some(x)),
    }
}

/// The best chance among the target's running absorption effects, capped (`spellAbsorptionChance`).
pub fn spell_absorption_chance(target: Option<&Value>) -> f64 {
    let mut best = 0.0;
    let level = num_or(target.and_then(|t| t.get("level")), 1.0);
    let list = target.and_then(|t| t.get("activeEffects")).and_then(Value::as_array);
    for a in list.into_iter().flatten() {
        if a.get("kind").and_then(Value::as_str) != Some("spellAbsorption") || crate::js::truthy(a.get("ended")) {
            continue;
        }
        let per = jsmath::max(1.0, num_or(a.get("chancePerLevel"), 1.0));
        let chance = match a.get("chanceBase") {
            None | Some(Value::Null) => num_or(a.get("chance"), 0.0),
            Some(b) => to_number(Some(b)) + num_or(a.get("chanceMod"), 0.0) * jsmath::floor(level / per),
        };
        if chance > best {
            best = chance;
        }
    }
    jsmath::min(SPELL_ABSORPTION_CHANCE_CAP, best)
}

/// What a spell's moment of absorption reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AbsorbCtx {
    pub day: bool,
    pub inside: bool,
    /// The target wears an absorbing enchantment.
    pub absorbing: bool,
    /// The magicka the caster paid (0: the spell's cost).
    pub paid: f64,
}

/// The magicka a target drinks of a spell (`tryAbsorption`), 0 when she does not absorb it. `destruction` and `cost`
/// are the spell's school and casting cost; `chances` the registered chances on her.
pub fn try_absorption(
    destruction: bool,
    cost: f64,
    target: Option<&Value>,
    ctx: &AbsorbCtx,
    chances: &[f64],
    rolls: &mut dyn FnMut() -> f64,
) -> f64 {
    if !destruction {
        return 0.0;
    }
    let available =
        num_or(target.and_then(|t| t.get("maxMagicka")), 0.0) - num_or(target.and_then(|t| t.get("magicka")), 0.0);
    let drink = if ctx.paid > 0.0 { jsmath::min(cost, ctx.paid) } else { cost };
    if drink > available {
        return 0.0;
    }
    let chance = spell_absorption_chance(target);
    if chance > 0.0 && jsmath::floor(rolls() * 100.0) < chance {
        return drink;
    }
    for &c in chances {
        let c = if c.is_nan() { 0.0 } else { c };
        if c > 0.0 && jsmath::floor(rolls() * 100.0) < c {
            return drink;
        }
    }
    if career_absorbs(target.and_then(|t| t.get("career")), ctx.day, ctx.inside) {
        return drink;
    }
    if ctx.absorbing && jsmath::floor(rolls() * 100.0) < ABSORB_ENCHANT_CHANCE {
        return drink;
    }
    0.0
}
