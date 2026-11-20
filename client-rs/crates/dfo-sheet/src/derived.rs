//! FormulaHelper's derived stats (src/combat/formulas.js) and chargen's health and magicka rules
//! (src/systems/chargen.js): what the bonus-stats screen and the sheet show.

use crate::character::{Career, Character, Stat};
use crate::special::spell_point_multiplier;
use crate::stats::live_stat;

/// `damageModifier(strength)`.
pub fn damage_modifier(strength: f64) -> f64 {
    ((strength - 50.0) / 5.0).floor()
}

/// The Physical Combat and Armor Overhaul's DamageModifier (pcaao.js `pcaaoDamageModifier`), which the game uses
/// while its `fixedStrengthDamageModifier` module is on: (Strength - 50) / 10.
pub fn pcaao_damage_modifier(strength: f64) -> f64 {
    ((strength - 50.0) / 10.0).floor()
}

/// `maxEncumbrance(strength)`: the chargen screen's formula on a raw value.
pub fn max_encumbrance(strength: f64) -> f64 {
    (strength * 1.5).floor()
}

/// `entityWeightMult(entity)`: Increased Weight Allowance's multiplier plus the channels'.
pub fn entity_weight_mult(e: &Character) -> f64 {
    e.enchant_mods
        .as_ref()
        .map_or(0.0, |x| x.weight_allowance_mult.or(0.0))
        + e.mods.as_ref().map_or(0.0, |x| x.weight_mult.or(0.0))
}

/// `entityMaxEncumbrance(entity)`: the live carry limit, the weight allowance's share truncated.
pub fn entity_max_encumbrance(e: &Character) -> f64 {
    let amount = max_encumbrance(live_stat(e, Stat::Strength));
    let mult = entity_weight_mult(e);
    if mult > 0.0 {
        amount + (amount * mult).trunc()
    } else {
        amount
    }
}

/// `spellPointsFor(intelligence, multiplier)`.
pub fn spell_points_for(intelligence: f64, multiplier: f64) -> f64 {
    (intelligence * multiplier).floor()
}

/// `magicResist(willpower)`.
pub fn magic_resist(willpower: f64) -> f64 {
    (willpower / 10.0).floor()
}

/// `toHitModifier(agility)`.
pub fn to_hit_modifier(agility: f64) -> f64 {
    (agility / 10.0).floor() - 5.0
}

/// `hitPointsModifier(endurance)`.
pub fn hit_points_modifier(endurance: f64) -> f64 {
    (endurance / 10.0).floor() - 5.0
}

/// `healingRateModifier(endurance)`.
pub fn healing_rate_modifier(endurance: f64) -> f64 {
    (endurance / 10.0).floor() - 5.0
}

/// `rollMaxHealthLevel1(career)`: 25 + the class's health a level.
pub fn roll_max_health_level1(career: &Career) -> f64 {
    25.0 + career.hit_points_per_level.num()
}

/// `hitPointsPerLevelUp(career, endurance, rolls)`: a level's health roll, at least 1. `roll` is the next value
/// of the dice (0..1).
pub fn hit_points_per_level_up(career: &Career, endurance: f64, roll: f64) -> f64 {
    let h = career.hit_points_per_level.num();
    let min_roll = (h / 2.0).trunc();
    let mut add = min_roll + (roll * (h + 1.0 - min_roll)).floor();
    add += hit_points_modifier(endurance);
    if add < 1.0 {
        1.0
    } else {
        add
    }
}

/// The class's spell point multiplier, `x1.00` (0x1000) for a class with no field.
pub fn career_spell_point_multiplier(career: &Career) -> f64 {
    spell_point_multiplier(career.ability_flags_and_spell_points_bitfield.or(4096.0))
}

/// The seven derived stats the bonus-stats screen and the sheet show, read off live attributes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DerivedStats {
    /// `damageModifier`.
    pub damage_modifier: f64,
    /// `maxEncumbrance` on live Strength.
    pub max_encumbrance: f64,
    /// `entityMaxEncumbrance`.
    pub entity_max_encumbrance: f64,
    /// `magicResist`.
    pub magic_resist: f64,
    /// `toHitModifier`.
    pub to_hit_modifier: f64,
    /// `hitPointsModifier`.
    pub hit_points_modifier: f64,
    /// `healingRateModifier`.
    pub healing_rate_modifier: f64,
    /// `spellPointsFor` on live Intelligence and the class's multiplier.
    pub spell_points: f64,
}

/// Every derived stat of a character, on its live attributes. `pcaao_fixed_strength`: the overhaul's
/// `fixedStrengthDamageModifier` module is on (the game's settings say).
pub fn derived_stats(e: &Character, pcaao_fixed_strength: bool) -> DerivedStats {
    let ls = |s| live_stat(e, s);
    // `spellPointMultiplier(e.career?.abilityFlagsAndSpellPointsBitfield ?? 0x1000)`
    let mult = e.career.as_ref().map_or(
        spell_point_multiplier(4096.0),
        career_spell_point_multiplier,
    );
    DerivedStats {
        damage_modifier: if pcaao_fixed_strength {
            pcaao_damage_modifier(ls(Stat::Strength))
        } else {
            damage_modifier(ls(Stat::Strength))
        },
        max_encumbrance: max_encumbrance(ls(Stat::Strength)),
        entity_max_encumbrance: entity_max_encumbrance(e),
        magic_resist: magic_resist(ls(Stat::Willpower)),
        to_hit_modifier: to_hit_modifier(ls(Stat::Agility)),
        hit_points_modifier: hit_points_modifier(ls(Stat::Endurance)),
        healing_rate_modifier: healing_rate_modifier(ls(Stat::Endurance)),
        spell_points: spell_points_for(ls(Stat::Intelligence), mult),
    }
}
