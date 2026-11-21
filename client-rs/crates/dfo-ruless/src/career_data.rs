//! A custom class's special picks folded onto its career: src/systems/specialAdvantages.js `parseCareerData` (DFU's
//! ParseCareerData and its Set* helpers), the write the builder's exit makes. The read back (GetClassSpecials) and
//! the windows' gates are dfo-rulesf's (`custom_class`); the bit tables are the JS file's own, keyed by the pick names.

use serde_json::{json, Value};

const EFFECT_BITS: [(&str, i32); 7] = [
    ("toParalysis", 1),
    ("toMagic", 2),
    ("toPoison", 4),
    ("toFire", 8),
    ("toFrost", 16),
    ("toShock", 32),
    ("toDisease", 64),
];
const PROFICIENCY_BITS: [(&str, i32); 6] =
    [("shortBlade", 1), ("longBlade", 2), ("handToHand", 4), ("axe", 8), ("bluntWeapon", 16), ("missileWeapon", 32)];
const ARMOR_BITS: [(&str, i32); 3] = [("leather", 1), ("chain", 2), ("plate", 4)];
const ARMOR_BITS_SHIFT: i32 = 6;
const SHIELD_BITS: [(&str, i32); 4] = [("buckler", 1), ("roundShield", 2), ("kiteShield", 4), ("towerShield", 8)];
const MATERIAL_BITS: [(&str, i32); 10] = [
    ("iron", 1),
    ("steel", 2),
    ("silver", 4),
    ("elven", 8),
    ("dwarven", 16),
    ("mithril", 32),
    ("adamantium", 64),
    ("ebony", 128),
    ("orcish", 256),
    ("daedric", 512),
];
const ABSORPTION_FLAGS: [(&str, i32); 3] = [("general", 4), ("inDarkness", 2), ("inLight", 1)];
const REGENERATION_FLAGS: [(&str, i32); 4] = [("general", 8), ("inDarkness", 2), ("inLight", 1), ("whileImmersed", 4)];
const RAPID_HEALING_FLAGS: [(&str, i32); 3] = [("general", 4), ("inDarkness", 2), ("inLight", 1)];
/// The attack-modifier byte's (bonus, phobia) bits per enemy group.
const ATTACK_BITS: [(&str, [i32; 2]); 4] =
    [("undead", [0x01, 0x10]), ("daedra", [0x02, 0x20]), ("humanoid", [0x04, 0x40]), ("animals", [0x08, 0x80])];
const MAGERY_MULT_BITS: [(&str, i32); 5] = [
    ("intInSpellPoints", 16),
    ("intInSpellPoints15", 12),
    ("intInSpellPoints175", 8),
    ("intInSpellPoints2", 4),
    ("intInSpellPoints3", 0),
];
const ACUTE_HEARING: i32 = 1;
const ATHLETICISM: i32 = 2;
const ADRENALINE_RUSH: i32 = 4;
const NO_REGEN_SPELL_POINTS: i32 = 8;
const SUN_DAMAGE: i32 = 16;
const HOLY_DAMAGE: i32 = 32;

fn bit<T: Copy>(table: &[(&str, T)], key: &str) -> Option<T> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// A field as JS `|` reads it: ToInt32 of its number (absent or null as 0).
fn int(career: &Value, key: &str) -> i32 {
    dfo_js::to_int32(career.get(key).and_then(Value::as_f64).unwrap_or(0.0))
}

fn set(career: &mut Value, key: &str, v: i32) {
    career[key] = json!(v);
}

fn or(career: &mut Value, key: &str, bits: i32) {
    let v = int(career, key) | bits;
    set(career, key, v);
}

/// `parseCareerData(career, list)`: each `(primary, secondary)` pick written onto the career's bitfields, in place.
/// An unknown secondary writes 0 (or nothing where the field is or-ed); an unknown primary is skipped.
pub fn parse_career_data(career: &mut Value, list: &[(String, String)]) {
    const ABILITY: &str = "abilityFlagsAndSpellPointsBitfield";
    const WAS: &str = "weaponArmorShieldsBitfield";
    for (primary, secondary) in list {
        let s = secondary.as_str();
        match primary.as_str() {
            "bonusToHit" => or(career, "attackModifierFlags", bit(&ATTACK_BITS, s).map_or(0, |b| b[0])),
            "phobia" => or(career, "attackModifierFlags", bit(&ATTACK_BITS, s).map_or(0, |b| b[1])),
            "expertiseIn" => or(career, WAS, bit(&PROFICIENCY_BITS, s).unwrap_or(0) << 16),
            "forbiddenWeaponry" => or(career, WAS, bit(&PROFICIENCY_BITS, s).unwrap_or(0)),
            "immunity" => or(career, "immunityFlags", bit(&EFFECT_BITS, s).unwrap_or(0)),
            "resistance" => or(career, "resistanceFlags", bit(&EFFECT_BITS, s).unwrap_or(0)),
            "criticalWeakness" => or(career, "criticalWeaknessFlags", bit(&EFFECT_BITS, s).unwrap_or(0)),
            "lowTolerance" => or(career, "lowToleranceFlags", bit(&EFFECT_BITS, s).unwrap_or(0)),
            "increasedMagery" => {
                // the multiplier replaces the three bits, it is not or-ed
                if let Some(b) = bit(&MAGERY_MULT_BITS, s) {
                    let v = (int(career, ABILITY) & !0x1c00) | (b << 8);
                    set(career, ABILITY, v);
                }
            }
            "rapidHealing" => set(career, "rapidHealing", bit(&RAPID_HEALING_FLAGS, s).unwrap_or(0)),
            "spellAbsorption" => set(career, "spellAbsorptionFlags", bit(&ABSORPTION_FLAGS, s).unwrap_or(0)),
            "regenerateHealth" => set(career, "regeneration", bit(&REGENERATION_FLAGS, s).unwrap_or(0)),
            "damage" => or(career, ABILITY, if s == "fromSunlight" { SUN_DAMAGE } else { HOLY_DAMAGE }),
            "darknessPoweredMagery" => {
                let v = if s == "unableToUseMagicInDaylight" { 1 } else { 2 };
                let x = (int(career, ABILITY) & !0x300) | (v << 8);
                set(career, ABILITY, x);
            }
            "lightPoweredMagery" => {
                let v = if s == "unableToUseMagicInDarkness" { 1 } else { 2 };
                let x = (int(career, ABILITY) & !0x00c0) | (v << 6);
                set(career, ABILITY, x);
            }
            "forbiddenArmorType" => or(career, WAS, bit(&ARMOR_BITS, s).unwrap_or(0) << ARMOR_BITS_SHIFT),
            "forbiddenShieldTypes" => or(career, WAS, bit(&SHIELD_BITS, s).unwrap_or(0) << 9),
            "forbiddenMaterial" => or(career, "forbiddenMaterialsFlags", bit(&MATERIAL_BITS, s).unwrap_or(0)),
            "inabilityToRegen" => or(career, ABILITY, NO_REGEN_SPELL_POINTS),
            "acuteHearing" => or(career, ABILITY, ACUTE_HEARING),
            "athleticism" => or(career, ABILITY, ATHLETICISM),
            "adrenalineRush" => or(career, ABILITY, ADRENALINE_RUSH),
            _ => {}
        }
    }
    // the packed fields are u32 in the file: `>>>= 0`
    for k in [WAS, ABILITY] {
        let v = int(career, k) as u32;
        career[k] = json!(v);
    }
}
