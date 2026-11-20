//! Daggerfall Enemy Expansion's equipment reads (`src/systems/enemyExpansion/dexEquipment.js`): the class a row's
//! kit is drawn by and the armor piece its career allows. The arm that mints the kit (src/combat/rriEnemyEquipment.js
//! assignRriEnemyEquipment) is the combat crate's; `createDexEquipmentAssigner` only hands it these reads.
//!
//! CLIENT-DECIDES: a page-hosted foe's kit is rolled here (`dex_armor_template_index`'s coin, src/systems/enemyExpansion/dexEquipment.js:85).

use super::enums::{mobile_type, MOBILE_TYPES};
use super::tables::Props;
use serde_json::Value;

/// src/systems/enemyExpansion/dexEquipment.js `dexClassTable`: the class id a row's kit is drawn by - its own id where it names no table, the
/// City Watch for "Guard", a class by its name (any case) - or `None` where the table names no class.
pub fn dex_class_table(mobile_id: f64, props: Option<&Props>) -> Option<f64> {
    let table = props.and_then(|p| p.equipment_table.as_deref()).filter(|t| !t.is_empty());
    let Some(t) = table else { return Some(mobile_id) };
    let name = t.to_lowercase();
    if name == "guard" {
        return Some(146.0);
    }
    let (mage, knight) = (mobile_type("Mage"), mobile_type("Knight"));
    MOBILE_TYPES
        .iter()
        .find(|(n, id)| *id >= mage && *id <= knight && *n != "Knight_CityWatch" && n.to_lowercase() == name)
        .map(|(_, id)| *id as f64)
}

const CLASSIC_PIECE: &[(&str, i64)] = &[
    ("ChestArmor", 102),
    ("LegsArmor", 104),
    ("LeftArm", 105),
    ("RightArm", 106),
    ("Feet", 108),
    ("Gloves", 103),
    ("Head", 107),
];
const CHAIN_PIECE: &[(&str, i64)] = &[
    ("ChestArmor", 515),
    ("LegsArmor", 516),
    ("LeftArm", 517),
    ("RightArm", 518),
    ("Feet", 519),
    ("Gloves", 524),
    ("Head", 522),
];
const LEATHER_PIECE: &[(&str, i64)] = &[
    ("ChestArmor", 520),
    ("LegsArmor", 521),
    ("LeftArm", 525),
    ("RightArm", 526),
    ("Feet", 523),
    ("Gloves", 524),
    ("Head", 522),
];

fn piece(t: &[(&str, i64)], slot: &str) -> i64 {
    t.iter().find(|(s, _)| *s == slot).map_or(-1, |(_, v)| *v)
}

/// src/systems/enemyExpansion/dexEquipment.js `dexArmorTemplateIndex`: the slot's piece for a career's `weaponArmorShieldsBitfield`, or -1.
/// `new_armor` is RRI's newArmor (`rriModule('newArmor')`); the coin (`rolls`) is thrown only past the first two tests.
pub fn dex_armor_template_index(
    slot: &str,
    career: Option<&Value>,
    new_armor: bool,
    rolls: &mut dyn FnMut() -> f64,
) -> i64 {
    let bits = career.and_then(|c| c.get("weaponArmorShieldsBitfield"));
    let f = bits.map_or(0.0, |v| if v.is_null() { 0.0 } else { crate::js::to_number(Some(v)) });
    let forbidden = (crate::js::to_uint32(f) >> 6) & 7;
    if !new_armor || forbidden & 4 == 0 || (rolls() * 2.0).floor() == 0.0 {
        return piece(CLASSIC_PIECE, slot);
    }
    if forbidden & 2 == 0 {
        return piece(CHAIN_PIECE, slot);
    }
    if forbidden & 1 == 0 {
        return piece(LEATHER_PIECE, slot);
    }
    -1
}
