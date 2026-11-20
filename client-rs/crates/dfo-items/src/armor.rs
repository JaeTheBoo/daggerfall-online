//! Armour materials (`src/systems/armorMaterials.js`): the material word, armour values, shields and the variant
//! clamps the pictures read.

use crate::item::Item;
use crate::js;
use crate::rri::Rri;

/// `ARMOR_MATERIAL`: leather, chain (and the classic second chain) and the ten plates, Iron 0x0200 to Daedric 0x0209.
pub const ARMOR_LEATHER: i64 = 0x0000;
pub const ARMOR_CHAIN: i64 = 0x0100;
pub const ARMOR_CHAIN2: i64 = 0x0103;
pub const ARMOR_IRON: i64 = 0x0200;
pub const ARMOR_DAEDRIC: i64 = 0x0209;

/// `BODY_PARTS`.
pub mod part {
    pub const HEAD: i32 = 0;
    pub const RIGHT_ARM: i32 = 1;
    pub const LEFT_ARM: i32 = 2;
    pub const CHEST: i32 = 3;
    pub const HANDS: i32 = 4;
    pub const LEGS: i32 = 5;
    pub const FEET: i32 = 6;
}
/// `NUMBER_BODY_PARTS`.
pub const NUMBER_BODY_PARTS: usize = 7;

/// `isLeather`.
pub fn is_leather(m: f64) -> bool {
    m == ARMOR_LEATHER as f64
}
/// `isChain`.
pub fn is_chain(m: f64) -> bool {
    m == ARMOR_CHAIN as f64 || m == ARMOR_CHAIN2 as f64
}
/// `isPlate`.
pub fn is_plate(m: f64) -> bool {
    m >= ARMOR_IRON as f64
}
/// `plateMetal`: a plate's metal on the weapons' ladder (0 Iron..9 Daedric), `None` for anything else.
pub fn plate_metal(m: f64) -> Option<f64> {
    (is_plate(m) && m <= ARMOR_DAEDRIC as f64).then_some(m - ARMOR_IRON as f64)
}

const PLATE_ARMOR_VALUES: [f64; 10] = [7.0, 9.0, 9.0, 11.0, 13.0, 15.0, 15.0, 17.0, 19.0, 21.0];

/// `materialArmorValue(material)`.
pub fn material_armor_value(m: f64) -> f64 {
    if is_leather(m) {
        return 3.0;
    }
    if is_chain(m) {
        return 6.0;
    }
    if is_plate(m) {
        return crate::weapons::ladder(&PLATE_ARMOR_VALUES, plate_metal(m)).unwrap_or(0.0);
    }
    0.0
}

/// `SHIELD_VALUES`: buckler, round, kite and tower shield.
pub fn shield_value(template_index: Option<f64>) -> Option<f64> {
    match template_index.and_then(js::index_of)? {
        109 => Some(1.0),
        110 => Some(2.0),
        111 => Some(3.0),
        112 => Some(4.0),
        _ => None,
    }
}

/// `SHIELD_PARTS`: the body parts a shield covers.
pub fn shield_parts(template_index: Option<f64>) -> &'static [i32] {
    use part::*;
    match template_index.and_then(js::index_of) {
        Some(109) => &[LEFT_ARM, HANDS],
        Some(110) | Some(111) => &[LEFT_ARM, HANDS, LEGS],
        Some(112) => &[HEAD, LEFT_ARM, HANDS, LEGS],
        _ => &[],
    }
}

/// `isShieldTemplate`.
pub fn is_shield_template(template_index: Option<f64>) -> bool {
    shield_value(template_index).is_some()
}

/// `itemArmorValue(item)`: the mod's class first, a shield's own, else its material's (an artifact's halved).
pub fn item_armor_value(item: &Item, rri: &Rri) -> f64 {
    if let Some(v) = rri.armor_value(item) {
        return v;
    }
    if item.in_group("Armor") {
        if let Some(v) = shield_value(item.template_index()) {
            return v;
        }
    }
    let mut result = material_armor_value(item.num_or("material", ARMOR_LEATHER as f64));
    if item.truthy("artifact") && item.in_group("Armor") {
        result = (result / 2.0).trunc();
    }
    result
}

/// `clampArmorVariant(templateIndex, material, variant)`: the variants each material family draws.
pub fn clamp_armor_variant(template_index: f64, material: f64, variant: f64) -> f64 {
    let leather = is_leather(material);
    let chain = is_chain(material);
    // Math.max(lo, Math.min(hi, v)): a NaN stays NaN, where f64::max would drop it
    let clamp = |v: f64, lo: f64, hi: f64| if v.is_nan() { v } else { lo.max(hi.min(v)) };
    match js::index_of(template_index) {
        Some(102) | Some(105) | Some(106) => {
            if leather {
                0.0
            } else if chain {
                4.0
            } else {
                clamp(variant, 1.0, 3.0)
            }
        }
        Some(104) => {
            if leather {
                clamp(variant, 0.0, 1.0)
            } else if chain {
                6.0
            } else {
                clamp(variant, 2.0, 5.0)
            }
        }
        Some(103) => {
            if leather {
                0.0
            } else {
                1.0
            }
        }
        Some(108) => {
            if leather {
                0.0
            } else {
                clamp(variant, 1.0, 2.0)
            }
        }
        _ => variant,
    }
}

/// `FIRST_FEMALE_ARCHIVE`, `FIRST_MALE_ARCHIVE`: the armour pictures' archives by body.
pub const FIRST_FEMALE_ARCHIVE: i64 = 245;
pub const FIRST_MALE_ARCHIVE: i64 = 249;

/// `armorArchive(gender, morphology)`.
pub fn armor_archive(male: bool, morphology: i64) -> i64 {
    (if male {
        FIRST_MALE_ARCHIVE
    } else {
        FIRST_FEMALE_ARCHIVE
    }) + morphology
}

/// `familyOfNative(m)`: 0 leather, 1 chain, 2 plate; `None` for no material.
pub fn family_of_native(m: f64) -> Option<i64> {
    (m.is_finite() && m.fract() == 0.0 && m >= 0.0).then(|| ((js::to_int32(m) >> 8) as i64).min(2))
}

/// `armorVariant(templateIndex, family, requested)`.
pub fn armor_variant(template_index: f64, family: Option<i64>, requested: f64) -> f64 {
    let material = match family {
        Some(0) => ARMOR_LEATHER,
        Some(1) => ARMOR_CHAIN,
        _ => ARMOR_IRON,
    };
    clamp_armor_variant(template_index, material as f64, requested)
}
