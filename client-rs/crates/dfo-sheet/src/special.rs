//! The career bitfields (src/systems/specialAdvantages.js): the bits a class's advantages and disadvantages set
//! in DFCareer's fields. The advantage picker and the CLASS*.CFG decode stay with chargen and `dfo-assets`.

/// `EFFECT_BITS`: DFCareer.EffectFlags (resistance, immunity, low tolerance, critical weakness).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectBits {
    /// Paralysis.
    pub to_paralysis: i64,
    /// Magic.
    pub to_magic: i64,
    /// Poison.
    pub to_poison: i64,
    /// Fire.
    pub to_fire: i64,
    /// Frost.
    pub to_frost: i64,
    /// Shock.
    pub to_shock: i64,
    /// Disease.
    pub to_disease: i64,
}

/// `EFFECT_BITS`.
pub const EFFECT_BITS: EffectBits = EffectBits {
    to_paralysis: 1,
    to_magic: 2,
    to_poison: 4,
    to_fire: 8,
    to_frost: 16,
    to_shock: 32,
    to_disease: 64,
};

/// `PROFICIENCY_BITS`: the weapon expertise and forbidden-weapon bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProficiencyBits {
    /// Short blade.
    pub short_blade: i64,
    /// Long blade.
    pub long_blade: i64,
    /// Hand-to-hand.
    pub hand_to_hand: i64,
    /// Axe.
    pub axe: i64,
    /// Blunt weapon.
    pub blunt_weapon: i64,
    /// Missile weapon.
    pub missile_weapon: i64,
}

/// `PROFICIENCY_BITS`.
pub const PROFICIENCY_BITS: ProficiencyBits = ProficiencyBits {
    short_blade: 1,
    long_blade: 2,
    hand_to_hand: 4,
    axe: 8,
    blunt_weapon: 16,
    missile_weapon: 32,
};

/// `SPECIAL_ABILITY_BITS`: the low byte of `abilityFlagsAndSpellPointsBitfield`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecialAbilityBits {
    /// Acute hearing.
    pub acute_hearing: i64,
    /// Athleticism (+10% jump).
    pub athleticism: i64,
    /// Adrenaline rush.
    pub adrenaline_rush: i64,
    /// No spell point regeneration.
    pub no_regen_spell_points: i64,
    /// Sun damage.
    pub sun_damage: i64,
    /// Holy damage.
    pub holy_damage: i64,
}

/// `SPECIAL_ABILITY_BITS`.
pub const SPECIAL_ABILITY_BITS: SpecialAbilityBits = SpecialAbilityBits {
    acute_hearing: 1,
    athleticism: 2,
    adrenaline_rush: 4,
    no_regen_spell_points: 8,
    sun_damage: 16,
    holy_damage: 32,
};

/// `ARMOR_BITS` (shifted by `ARMOR_BITS_SHIFT` in the weapon/armour/shield field): leather, chain, plate.
pub const ARMOR_BITS: [(&str, i64); 3] = [("leather", 1), ("chain", 2), ("plate", 4)];
/// `ARMOR_BITS_SHIFT`.
pub const ARMOR_BITS_SHIFT: u32 = 6;
/// `SHIELD_BITS`.
pub const SHIELD_BITS: [(&str, i64); 4] = [
    ("buckler", 1),
    ("roundShield", 2),
    ("kiteShield", 4),
    ("towerShield", 8),
];
/// `MATERIAL_BITS`: the forbidden materials field.
pub const MATERIAL_BITS: [(&str, i64); 10] = [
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
/// `DEFAULT_MAGERY_BITS`: x0.50 spell points.
pub const DEFAULT_MAGERY_BITS: i64 = 20;

/// `SPELL_POINT_MULTIPLIERS` (chargen.js), keyed by bits 10..12 of the ability field shifted down by 8.
pub const SPELL_POINT_MULTIPLIERS: [(i64, f64); 6] = [
    (0, 3.0),
    (4, 2.0),
    (8, 1.75),
    (12, 1.5),
    (16, 1.0),
    (20, 0.5),
];

/// `spellPointMultiplier(bitfield)`: the class's spell points per point of Intelligence (the field read as int32,
/// as the JS bit operators read it).
pub fn spell_point_multiplier(bitfield: f64) -> f64 {
    let key = i64::from((crate::js::to_int32(bitfield) & 0x1c00) >> 8);
    SPELL_POINT_MULTIPLIERS
        .iter()
        .find(|(k, _)| *k == key)
        .map_or(1.0, |(_, m)| *m)
}
