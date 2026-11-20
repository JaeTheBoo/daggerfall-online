//! The words an item's card shows (`src/systems/item/itemInfo.js`), in English: its weight, damage, hands, armour,
//! armour type, material and condition.

use crate::armor::{family_of_native, item_armor_value, ARMOR_CHAIN, ARMOR_CHAIN2, ARMOR_LEATHER};
use crate::item::Item;
use crate::js;
use crate::weapons::{
    weapon_material_modifier, weapon_max_damage, weapon_min_damage, HAND_WRAPS_TEMPLATE,
};
use crate::{equip::Hands, ItemRules};

/// `MATERIAL_NAMES`: the metals, Iron to Daedric.
pub const MATERIAL_NAMES: [&str; 10] = [
    "Iron",
    "Steel",
    "Silver",
    "Elven",
    "Dwarven",
    "Mithril",
    "Adamantium",
    "Ebony",
    "Orcish",
    "Daedric",
];
/// `CONDITION_WORDS` (English) and the percentages each stands for at most (`CONDITION_THRESHOLDS`).
pub const CONDITION_WORDS: [&str; 8] = [
    "Broken",
    "Useless",
    "Battered",
    "Worn",
    "Used",
    "Slightly Used",
    "Almost New",
    "New",
];
pub const CONDITION_THRESHOLDS: [f64; 8] = [1.0, 5.0, 15.0, 40.0, 60.0, 75.0, 91.0, 101.0];
/// `ARMOR_TYPE_WORDS`, by material family.
pub const ARMOR_TYPE_WORDS: [&str; 3] = ["Leather", "Chain", "Plate"];

fn name_at(i: f64) -> &'static str {
    js::index_of(i)
        .and_then(|i| usize::try_from(i).ok())
        .and_then(|i| MATERIAL_NAMES.get(i))
        .copied()
        .unwrap_or("")
}

/// `MATERIAL_NAMES[key]`: the key read as a property key, so "3" names Elven and "x" nothing.
fn name_by_key(v: &serde_json::Value) -> &'static str {
    let key = js::value_to_string(v);
    MATERIAL_NAMES
        .iter()
        .enumerate()
        .find(|(i, _)| i.to_string() == key)
        .map_or("", |(_, n)| *n)
}

/// `materialName(item)`: the metal's (or Leather's, or Chain's) name, empty where there is none.
pub fn material_name(item: &Item) -> &'static str {
    if item.in_group("Armor") {
        let m = item.num_or_nan("material");
        if m == ARMOR_LEATHER as f64 {
            return "Leather";
        }
        if m == ARMOR_CHAIN as f64 || m == ARMOR_CHAIN2 as f64 {
            return "Chain";
        }
        let m = match item.get("material") {
            None | Some(serde_json::Value::Null) => 0.0,
            m => js::to_number(m),
        };
        return name_at((js::to_int32(m) & 0xff) as f64);
    }
    match item.get("material") {
        None | Some(serde_json::Value::Null) => MATERIAL_NAMES[0],
        Some(v) => name_by_key(v),
    }
}

/// `conditionWord(item)`: the condition's word, or the bare number where the piece has no sane maximum.
pub fn condition_word(item: &Item) -> String {
    let max = item.num_or("maxCondition", 0.0);
    if !(max > 0.0 && item.num_or("currentCondition", 0.0) <= max) {
        return match item.get("currentCondition") {
            None | Some(serde_json::Value::Null) => "0".into(),
            Some(v) => js::value_to_string(v),
        };
    }
    let pct = crate::value::condition_percentage(item);
    let mut i = 0;
    while i < CONDITION_THRESHOLDS.len() - 1 && pct > CONDITION_THRESHOLDS[i] {
        i += 1;
    }
    CONDITION_WORDS[i].into()
}

impl ItemRules {
    /// `weightString(item)`: the stack's weight, whole or to two places.
    pub fn weight_string(&self, item: &Item) -> String {
        let weight = self.unit_weight_kg(item) * item.num_or("stackCount", 1.0);
        if weight % 1.0 == 0.0 {
            js::number_to_string(weight)
        } else {
            js::to_fixed(weight, 2)
        }
    }

    /// `weaponDamageRange(item)`: the least and most a weapon's blow does, its material's modifier on both.
    pub fn weapon_damage_range(&self, item: &Item) -> (i64, i64) {
        let m = weapon_material_modifier(item.num_or("material", 0.0));
        let i = item.template_index();
        (
            weapon_min_damage(i, &self.rri) + m,
            weapon_max_damage(i, &self.rri) + m,
        )
    }

    /// `weaponDamageString(item)`: "min - max".
    pub fn weapon_damage_string(&self, item: &Item) -> String {
        let (lo, hi) = self.weapon_damage_range(item);
        format!("{lo} - {hi}")
    }

    /// `armourModString(item)`: "+n", "-n" or "0".
    pub fn armour_mod_string(&self, item: &Item) -> String {
        let v = item_armor_value(item, &self.rri);
        if v > 0.0 {
            format!("+{}", js::number_to_string(v))
        } else if v < 0.0 {
            format!("-{}", js::number_to_string(v.abs()))
        } else {
            "0".into()
        }
    }

    /// `itemDamageLine(item)`: a weapon's damage, none for ammunition and the hand wraps.
    pub fn item_damage_line(&self, item: &Item) -> Option<String> {
        (item.in_group("Weapons")
            && !self.is_ammunition(item)
            && !item.is_template(HAND_WRAPS_TEMPLATE))
        .then(|| self.weapon_damage_string(item))
    }

    /// `itemHandsLine(item)`: "One-handed" or "Two-handed" for a weapon (`bow_left_hand` as in `item_hands`).
    pub fn item_hands_line(&self, item: &Item, bow_left_hand: bool) -> Option<&'static str> {
        (item.in_group("Weapons") && !self.is_ammunition(item)).then(|| {
            if self.item_hands(item, bow_left_hand) == Hands::Both {
                "Two-handed"
            } else {
                "One-handed"
            }
        })
    }

    /// `itemArmourLine(item)`: an armour piece's modifier.
    pub fn item_armour_line(&self, item: &Item) -> Option<String> {
        item.in_group("Armor").then(|| self.armour_mod_string(item))
    }

    /// `itemArmorTypeLine(item)`: Leather, Chain or Plate, by the piece's native material.
    pub fn item_armor_type_line(&self, item: &Item) -> Option<&'static str> {
        if !item.in_group("Armor") {
            return None;
        }
        let f = family_of_native(self.rri.native_material(item))?;
        ARMOR_TYPE_WORDS.get(usize::try_from(f).ok()?).copied()
    }
}
