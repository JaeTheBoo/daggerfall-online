//! Weapons (`src/characters/weapons.js`, `thunderlockIds.js`, `handWrapsIds.js`): the material ladder, damage
//! ranges and the skill a weapon is swung with.

use crate::js;
use crate::rri::{ClassKind, Rri};

/// `WEAPONS`: the classic weapons' template indices.
pub mod w {
    pub const DAGGER: i64 = 113;
    pub const TANTO: i64 = 114;
    pub const STAFF: i64 = 115;
    pub const SHORTSWORD: i64 = 116;
    pub const WAKAZASHI: i64 = 117;
    pub const BROADSWORD: i64 = 118;
    pub const SABER: i64 = 119;
    pub const LONGSWORD: i64 = 120;
    pub const KATANA: i64 = 121;
    pub const CLAYMORE: i64 = 122;
    pub const DAI_KATANA: i64 = 123;
    pub const MACE: i64 = 124;
    pub const FLAIL: i64 = 125;
    pub const WARHAMMER: i64 = 126;
    pub const BATTLE_AXE: i64 = 127;
    pub const WAR_AXE: i64 = 128;
    pub const SHORT_BOW: i64 = 129;
    pub const LONG_BOW: i64 = 130;
    pub const ARROW: i64 = 131;
}

/// The Dwarven Thunderlock, the port's own gun.
pub const THUNDERLOCK_TEMPLATE: i64 = 560;
/// The Dwemer Pellet, both guns' ammunition.
pub const PELLET_TEMPLATE: i64 = 561;
/// The Dwarven Pistolet.
pub const PISTOLET_TEMPLATE: i64 = 562;
/// The hand wraps, the fists' weapon.
pub const HAND_WRAPS_TEMPLATE: i64 = 563;

/// The skills a weapon is swung with (`SKILLS`).
pub const SKILL_SHORT_BLADE: i64 = 28;
pub const SKILL_LONG_BLADE: i64 = 29;
pub const SKILL_HAND_TO_HAND: i64 = 30;
pub const SKILL_AXE: i64 = 31;
pub const SKILL_BLUNT: i64 = 32;
pub const SKILL_ARCHERY: i64 = 33;

/// `weightMultipliersByMaterial`, `valueMultipliersByMaterial`, `conditionMultipliersByMaterial` (Iron..Daedric).
pub const WEIGHT_MULTIPLIERS: [f64; 10] = [4.0, 5.0, 4.0, 4.0, 3.0, 4.0, 4.0, 2.0, 4.0, 5.0];
pub const VALUE_MULTIPLIERS: [f64; 10] =
    [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0, 256.0, 512.0];
pub const CONDITION_MULTIPLIERS: [f64; 10] =
    [4.0, 6.0, 6.0, 8.0, 12.0, 16.0, 20.0, 24.0, 28.0, 32.0];
/// `WEAPON_CONDITION_POOL`: every weapon type's condition before its material.
pub const WEAPON_CONDITION_POOL: f64 = 1600.0;

/// A ladder's entry for a material, `None` past it (`table[material]` reading `undefined`).
pub fn ladder(table: &[f64; 10], material: Option<f64>) -> Option<f64> {
    let i = js::index_of(material?)?;
    usize::try_from(i).ok().and_then(|i| table.get(i).copied())
}

const MIN_DAMAGE: [(&[i64], i64); 4] = [
    (
        &[
            w::DAGGER,
            w::TANTO,
            w::WAKAZASHI,
            w::SHORTSWORD,
            w::BROADSWORD,
            w::STAFF,
            w::MACE,
        ],
        1,
    ),
    (
        &[
            w::LONGSWORD,
            w::CLAYMORE,
            w::BATTLE_AXE,
            w::WAR_AXE,
            w::FLAIL,
        ],
        2,
    ),
    (&[w::SABER, w::KATANA, w::DAI_KATANA, w::WARHAMMER], 3),
    (&[w::SHORT_BOW, w::LONG_BOW], 5),
];
const MAX_DAMAGE: [(&[i64], i64); 10] = [
    (&[w::DAGGER], 6),
    (&[w::TANTO, w::SHORTSWORD, w::STAFF], 8),
    (&[w::WAKAZASHI], 10),
    (&[w::BROADSWORD, w::SABER, w::BATTLE_AXE, w::MACE], 12),
    (&[w::FLAIL], 14),
    (&[w::LONGSWORD, w::KATANA, w::WAR_AXE], 16),
    (&[w::SHORT_BOW], 17),
    (&[w::CLAYMORE, w::WARHAMMER], 18),
    (&[w::LONG_BOW], 19),
    (&[w::DAI_KATANA], 21),
];
const SKILL_USED: [(&[i64], i64); 5] = [
    (
        &[w::DAGGER, w::TANTO, w::WAKAZASHI, w::SHORTSWORD],
        SKILL_SHORT_BLADE,
    ),
    (
        &[
            w::BROADSWORD,
            w::LONGSWORD,
            w::SABER,
            w::KATANA,
            w::CLAYMORE,
            w::DAI_KATANA,
        ],
        SKILL_LONG_BLADE,
    ),
    (&[w::BATTLE_AXE, w::WAR_AXE], SKILL_AXE),
    (&[w::FLAIL, w::MACE, w::WARHAMMER, w::STAFF], SKILL_BLUNT),
    (&[w::SHORT_BOW, w::LONG_BOW], SKILL_ARCHERY),
];

fn lookup(table: &[(&[i64], i64)], i: Option<i64>) -> Option<i64> {
    let i = i?;
    table
        .iter()
        .find(|(ws, _)| ws.contains(&i))
        .map(|&(_, v)| v)
}

fn damage(template_index: Option<f64>, rri: &Rri, max: bool) -> i64 {
    let i = template_index.and_then(js::index_of);
    match i {
        Some(THUNDERLOCK_TEMPLATE) => return if max { 26 } else { 7 },
        Some(PISTOLET_TEMPLATE) => return if max { 15 } else { 4 },
        _ => {}
    }
    if let Some(ClassKind::Weapon {
        min: lo, max: hi, ..
    }) = rri.class(template_index).map(|c| c.kind)
    {
        return if max { hi } else { lo };
    }
    if let Some(v) = rri.weapon_damage(template_index, max) {
        return v;
    }
    lookup(if max { &MAX_DAMAGE } else { &MIN_DAMAGE }, i).unwrap_or(0)
}

/// `weaponMinDamage(templateIndex)`.
pub fn weapon_min_damage(template_index: Option<f64>, rri: &Rri) -> i64 {
    damage(template_index, rri, false)
}

/// `weaponMaxDamage(templateIndex)`.
pub fn weapon_max_damage(template_index: Option<f64>, rri: &Rri) -> i64 {
    damage(template_index, rri, true)
}

/// `weaponSkillUsed(templateIndex)`: the skill, or `None` for anything that is no weapon.
pub fn weapon_skill_used(template_index: Option<f64>, rri: &Rri) -> Option<i64> {
    let i = template_index.and_then(js::index_of);
    match i {
        Some(THUNDERLOCK_TEMPLATE) | Some(PISTOLET_TEMPLATE) => return Some(SKILL_ARCHERY),
        Some(HAND_WRAPS_TEMPLATE) => return Some(SKILL_HAND_TO_HAND),
        _ => {}
    }
    if let Some(ClassKind::Weapon { skill, .. }) = rri.class(template_index).map(|c| c.kind) {
        return Some(skill);
    }
    lookup(&SKILL_USED, i)
}

/// `weaponMaterialModifier(material)`: Iron -1 up to Daedric 6, anything else 0.
pub fn weapon_material_modifier(material: f64) -> i64 {
    match js::index_of(material) {
        Some(0) => -1,
        Some(1) | Some(2) => 0,
        Some(3) => 1,
        Some(4) => 2,
        Some(5) | Some(6) => 3,
        Some(7) => 4,
        Some(8) => 5,
        Some(9) => 6,
        _ => 0,
    }
}

/// `weaponToHit(material)`.
pub fn weapon_to_hit(material: f64) -> i64 {
    weapon_material_modifier(material) * 10
}

fn round_half_even(x: f64) -> f64 {
    let f = x.floor();
    if x - f == 0.5 {
        if f % 2.0 == 0.0 {
            f
        } else {
            f + 1.0
        }
    } else {
        js::round(x)
    }
}

/// `weightForMaterial(weightInKg, material)`: whole quarter kilograms, times the material's ladder over four.
pub fn weight_for_material(weight_kg: f64, material: Option<f64>) -> f64 {
    let quarters = (weight_kg * 4.0).trunc();
    let mat_quarters = quarters * ladder(&WEIGHT_MULTIPLIERS, material).unwrap_or(4.0) / 4.0;
    round_half_even(mat_quarters) / 4.0
}
