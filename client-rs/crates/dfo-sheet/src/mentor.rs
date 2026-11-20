//! Mentor mode's reads (src/systems/mentorMode.js): what a mentored character's skills, attributes and level
//! read as. The profile itself (`entity._mentor`) is worked out from the party and laid on by the page.

use crate::character::{Character, Stat};
use crate::js;

/// `MENTOR_SKILL_BASELINE`: a skill at or below it is never cut.
pub const MENTOR_SKILL_BASELINE: f64 = 30.0;
/// `MENTOR_PUPIL_TALLY`: a pupil's skill uses count this many times below 100.
pub const MENTOR_PUPIL_TALLY: f64 = 1.2;

/// `expectedSkillAt(level)`: the skill a character of `level` is expected to hold.
pub fn expected_skill_at(level: f64) -> f64 {
    5.0 * js::max(1.0, level) + 30.0
}

/// `effectiveLevel(entity)`: the level the world builds around.
pub fn effective_level(e: &Character) -> f64 {
    e.mentor
        .as_ref()
        .and_then(|m| m.world_level)
        .or(e.level)
        .unwrap_or(1.0)
}

/// `castingLevel(entity)`: the level a spell is cast at.
pub fn casting_level(e: &Character) -> f64 {
    e.mentor
        .as_ref()
        .and_then(|m| m.level)
        .or(e.level)
        .unwrap_or(1.0)
}

/// `lootGateLevel(entity)`: always the real level.
pub fn loot_gate_level(e: &Character) -> f64 {
    e.level_or1()
}

/// `mentorPowerScale(entity)`.
pub fn mentor_power_scale(e: &Character) -> f64 {
    e.mentor.as_ref().and_then(|m| m.power_scale).unwrap_or(1.0)
}

/// `mentorGearScale(entity)`.
pub fn mentor_gear_scale(e: &Character) -> f64 {
    e.mentor.as_ref().and_then(|m| m.gear_scale).unwrap_or(1.0)
}

/// `mentorDamageTakenMult(entity)`.
pub fn mentor_damage_taken_mult(e: &Character) -> f64 {
    e.mentor
        .as_ref()
        .and_then(|m| m.damage_taken_mult)
        .unwrap_or(1.0)
}

/// `mentorArmorValue(entity, raw)`: the armour term the to-hit roll reads (100 = unarmoured).
pub fn mentor_armor_value(e: &Character, raw: f64) -> f64 {
    let k = e.mentor.as_ref().and_then(|m| m.gear_scale);
    match k {
        Some(k) if k != 0.0 && !k.is_nan() && k < 1.0 && raw < 100.0 => {
            js::round(100.0 - (100.0 - raw) * k)
        }
        _ => raw,
    }
}

/// `mentorScaled(entity, n)`: `n` at the mentor's power scale.
pub fn mentor_scaled(e: &Character, n: f64) -> f64 {
    let k = mentor_power_scale(e);
    if k == 1.0 || !n.is_finite() {
        n
    } else {
        n * k
    }
}

/// `mentoredSkill(entity, raw)`: a permanent skill value as the mentored character holds it.
pub fn mentored_skill(e: &Character, raw: f64) -> f64 {
    let Some(m) = &e.mentor else { return raw };
    if !(raw > MENTOR_SKILL_BASELINE) {
        return raw;
    }
    let factor = m.skill_factor.unwrap_or(f64::NAN);
    let ceiling = m.skill_ceiling.unwrap_or(f64::NAN);
    let scaled = MENTOR_SKILL_BASELINE + (raw - MENTOR_SKILL_BASELINE) * factor;
    js::max(
        js::min(raw, MENTOR_SKILL_BASELINE),
        js::min(js::min(raw, ceiling), scaled.floor()),
    )
}

/// `mentoredStat(entity, stat, raw)`: a permanent attribute as the mentored character holds it.
pub fn mentored_stat(e: &Character, stat: Stat, raw: f64) -> f64 {
    let cut = e
        .mentor
        .as_ref()
        .and_then(|m| m.stat_cut.as_ref())
        .and_then(|c| c.get(stat));
    match cut {
        Some(c) if c != 0.0 && !c.is_nan() => raw - c,
        _ => raw,
    }
}
