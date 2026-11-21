//! `src/systems/clothingStanding.js`: what a player's clothes say of her. Common, fine and religious dress shift how each
//! social group (commoners, merchants, scholars, nobility, underworld) and the temples take her, each capped, with her
//! gear's own standing on top.
//!
//! Skipped (already in dfo-loot rarity): `dressClassOf`. The entity stays the host's JSON.

use crate::js::{jsmath, to_number, truthy};
use dfo_items::Item;
use serde_json::Value;

pub const DRESS_GROUP_COUNT: usize = 5;
/// `DRESS_SLOTS`: Cloak1, Cloak2, ChestClothes, LegsClothes, Feet.
pub const DRESS_SLOTS: [usize; 5] = [14, 16, 17, 24, 26];
pub const DRESS_CAP: f64 = 10.0;
pub const GEAR_STANDING_CAP: f64 = 10.0;
/// src/formats/factionFile.js `FACTION_TYPES.Temple`.
pub const FACTION_TYPE_TEMPLE: f64 = 9.0;

/// A dress class's shift on each group and on the temples (`DRESS_EFFECT`).
pub fn dress_effect(class: &str) -> Option<([f64; 5], f64)> {
    match class {
        "common" => Some(([3.0, 0.0, 0.0, -3.0, 0.0], 0.0)),
        "fine" => Some(([-1.0, 1.0, 0.0, 3.0, 0.0], 0.0)),
        "religious" => Some(([0.0, 0.0, 1.0, 0.0, 0.0], 3.0)),
        _ => None,
    }
}

/// The garment's dress class (dfo-loot `dress_class_of`).
pub fn dress_class_of(item: &Value) -> Option<&'static str> {
    let m = item.as_object()?;
    dfo_loot::rarity::dress_class_of(&Item(m.clone()))
}

/// The clothes a player wears (`wornClothing`): her equip table's dress slots, else her pack's items in them.
pub fn worn_clothing(entity: &Value) -> Vec<&Value> {
    if let Some(slots) = entity.get("equip").and_then(|e| e.get("slots")).filter(|s| truthy(Some(s))) {
        let at = |s: usize| match slots {
            Value::Array(a) => a.get(s),
            Value::Object(o) => o.get(&s.to_string()),
            _ => None,
        };
        return DRESS_SLOTS.iter().filter_map(|&s| at(s)).filter(|v| truthy(Some(v))).collect();
    }
    let items = entity.get("items").and_then(Value::as_array);
    items
        .into_iter()
        .flatten()
        .filter(|it| truthy(Some(it)))
        .filter(|it| {
            it.get("equipSlot").and_then(Value::as_f64).is_some_and(|s| DRESS_SLOTS.iter().any(|&d| d as f64 == s))
        })
        .collect()
}

fn cap(v: f64, c: f64) -> f64 {
    jsmath::max(-c, jsmath::min(c, v))
}

/// Her dress's standing (`dressStanding`): each group's shift and the temples', capped, plus her gear's own.
pub fn dress_standing(entity: &Value) -> ([f64; 5], f64) {
    let mut groups = [0.0; DRESS_GROUP_COUNT];
    let mut temple = 0.0;
    for it in worn_clothing(entity) {
        let Some((g, t)) = dress_class_of(it).and_then(dress_effect) else { continue };
        for (a, b) in groups.iter_mut().zip(g) {
            *a += b;
        }
        temple += t;
    }
    let gear = entity.get("_mods").and_then(|m| m.get("standing"));
    for (g, v) in groups.iter_mut().enumerate() {
        let n = to_number(gear.and_then(|s| s.get(g)));
        *v = cap(*v, DRESS_CAP) + cap(if n.is_nan() { 0.0 } else { n }, GEAR_STANDING_CAP);
    }
    (groups, cap(temple, DRESS_CAP))
}

/// The temples' bonus for a player's dress (`dressTempleBonus`): her kept `_dressStanding.temple` toward a temple.
pub fn dress_temple_bonus(faction_type: Option<f64>, dress_temple: Option<f64>) -> f64 {
    if faction_type != Some(FACTION_TYPE_TEMPLE) {
        return 0.0;
    }
    dress_temple.unwrap_or(0.0)
}

/// Lay a player's dress standing on her reaction mods and keep it as `_dressStanding` (`applyDressStanding`); None
/// for anyone not a player.
pub fn apply_dress_standing(entity: &mut Value) -> Option<([f64; 5], f64)> {
    if !truthy(entity.get("isPlayer")) {
        return None;
    }
    let (groups, temple) = dress_standing(entity);
    if let Some(Value::Array(mods)) = entity.get_mut("reactionMods") {
        for (m, g) in mods.iter_mut().zip(groups) {
            *m = crate::js::number(to_number(Some(m)) + g);
        }
    }
    if let Some(o) = entity.as_object_mut() {
        let n = crate::js::number;
        o.insert("_dressStanding".into(), serde_json::json!({ "groups": groups.map(n).to_vec(), "temple": n(temple) }));
    }
    Some((groups, temple))
}
