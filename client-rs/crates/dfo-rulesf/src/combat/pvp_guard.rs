//! What a player's spells let by, as the referee's health share reads it (`src/combat/pvpGuard.js`): `pvpWardKept`,
//! `pvpReflectChance`, `pvpAbsorbChance` and `pvpShielded`. `pvpArmorKept` and `pvpShieldShare` are dfo-combat
//! `damage::pvp`. The host hands each element's resistance and saving throw (dfo-rulese `scenes::stats_resist`).
//!
//! CLIENT-DECIDES: the page reports these numbers to the relay referee (`src/net/siege/refereeHealthMirror.js:239-242`
//! guard, ward, shield, evasion), which reads the page's figure. A modified client can report a full guard; the
//! referee should compute them from the character it holds.

use serde_json::Value;

use dfo_motor::jsmath::{max, min};

/// src/systems/absorption.js `SPELL_ABSORPTION_CHANCE_CAP`.
pub const SPELL_ABSORPTION_CHANCE_CAP: f64 = 50.0;

/// JS truthiness of a field (missing is false).
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// One element's guard, as the host reads it off the entity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElementGuard {
    /// src/systems/spellcast.js `elementalResistanceChance(entity, el)`.
    pub resisted: f64,
    /// src/systems/spellcast.js `savingChance(...)`: the target is immune.
    pub immune: bool,
    /// src/systems/spellcast.js `savingChance(...)`: the saving chance.
    pub chance: f64,
}

/// src/systems/spellcast.js `savingLands(saving)`: the per cent of a spell that lands past a saving throw, averaged over the roll.
pub fn saving_lands(saving: f64) -> f64 {
    let mut sum = 0.0;
    for roll in 1..=100 {
        let roll = f64::from(roll);
        sum += if roll > saving {
            100.0
        } else if saving - 20.0 <= roll {
            100.0 - 5.0 * (saving - roll)
        } else {
            0.0
        };
    }
    sum / 100.0
}

/// `pvpReflectChance(entity)`: the live reflection chance (src/systems/effects.js spellReflectionChance), held to 0..100.
pub fn pvp_reflect_chance(raw: f64) -> f64 {
    max(0.0, min(100.0, raw))
}

/// src/systems/effects.js `chanceValue(e, casterLevel)`.
fn chance_value(e: &Value, caster_level: f64) -> f64 {
    let g = |k: &str| e.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    g("chanceBase") + g("chanceMod") * (caster_level / max(1.0, g("chancePerLevel"))).floor()
}

/// `pvpAbsorbChance(entity)`: the best live Spell Absorption's chance at the entity's level, held to the cap.
pub fn pvp_absorb_chance(effects: &[Value], level: f64) -> f64 {
    let lvl = if level == 0.0 || level.is_nan() { 1.0 } else { level.trunc() };
    let mut best = 0.0;
    for a in effects {
        let ended = truthy(a.get("ended"));
        if a.get("kind").and_then(Value::as_str) == Some("spellAbsorption") && !ended {
            best = max(best, chance_value(a, lvl));
        }
    }
    max(0.0, min(SPELL_ABSORPTION_CHANCE_CAP, best))
}

/// `pvpShielded(entity)`: a live Shield with some of its pool left.
pub fn pvp_shielded(effects: &[Value]) -> bool {
    effects.iter().any(|a| {
        let ended = truthy(a.get("ended"));
        a.get("kind").and_then(Value::as_str) == Some("shield")
            && !ended
            && a.get("shieldRemaining").and_then(Value::as_f64).is_some_and(|r| r > 0.0)
    })
}

/// `pvpWardKept(entity)`: for each of the five elements, the per cent of a spell that gets through resistance, the
/// saving throw, Reflect and Absorb.
pub fn pvp_ward_kept(reflect: f64, absorb: f64, elements: &[ElementGuard; 5]) -> [f64; 5] {
    let turned = ((100.0 - reflect) * (100.0 - absorb)) / 100.0;
    elements.map(|g| {
        let resisted = min(100.0, g.resisted);
        let lands = if g.immune { 0.0 } else { saving_lands(g.chance) };
        max(0.0, min(100.0, dfo_js::round(((100.0 - resisted) * lands * turned) / 10_000.0)))
    })
}
