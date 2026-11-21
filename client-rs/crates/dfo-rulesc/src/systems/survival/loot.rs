//! `src/systems/survival/loot.js`: the food a corpse carries. An animal's meat (or a slaughterfish's fish), half of it
//! already turning; a humanoid's ration, bread or waterskin on a good roll. The rolls are the client's; the host
//! mints each drop (src/systems/survival/items.js `createSurvivalItem`) and turns a spoiled one once (dfo-travel `rot_once`).
//! The corpse door's install is the host's wiring.

use serde_json::Value;

use crate::js::{jsmath, truthy};

/// The death handler's name.
pub const SURVIVAL_LOOT_HANDLER: &str = "survival";
/// Food templates (src/systems/survival/food.js `TEMPLATE`).
pub mod template {
    pub const RATIONS: i64 = 531;
    pub const APPLE: i64 = 532;
    pub const ORANGE: i64 = 533;
    pub const BREAD: i64 = 534;
    pub const RAW_FISH: i64 = 535;
    pub const COOKED_FISH: i64 = 536;
    pub const MEAT: i64 = 537;
    pub const RAW_MEAT: i64 = 538;
    pub const WATERSKIN: i64 = 539;
}
/// A humanoid carries food above this d20 (luck-moved), a second above the next.
pub const HUMANOID_FOOD_ABOVE: f64 = 17.0;
pub const HUMANOID_SECOND_ABOVE: f64 = 19.0;
/// The share of the classic counts that drops.
pub const ANIMAL_LOOT_SCALE: f64 = 0.5;
pub const HUMANOID_FOOD_SCALE: f64 = 0.5;

const SLAUGHTERFISH: f64 = 11.0;
const CENTAUR: f64 = 8.0;

/// An animal's meat range by mobile type (`MEAT_BY_TYPE`, `FISH_BY_TYPE`, `DEFAULT_ANIMAL_MEAT`): (min, max, fish).
pub fn meat_of(mobile_type: f64) -> (f64, f64, bool) {
    // Rat 0, GiantBat 3, GrizzlyBear 4, SabertoothTiger 5, Spider 6, GiantScorpion 20.
    const MEAT: [(f64, f64, f64); 6] =
        [(0.0, 1.0, 1.0), (3.0, 1.0, 1.0), (4.0, 6.0, 10.0), (5.0, 4.0, 8.0), (6.0, 2.0, 2.0), (20.0, 2.0, 3.0)];
    if mobile_type == SLAUGHTERFISH {
        return (2.0, 3.0, true);
    }
    MEAT.iter().find(|m| m.0 == mobile_type).map_or((1.0, 2.0, false), |m| (m.1, m.2, false))
}

/// A drop the host mints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    pub template: i64,
    pub stack_count: f64,
    /// A waterskin's water.
    pub water: Option<f64>,
    /// Whether it starts one stage turned.
    pub spoiled: bool,
}

fn drop(template: i64) -> Drop {
    Drop { template, stack_count: 1.0, water: None, spoiled: false }
}

fn luck_mod(luck: f64) -> f64 {
    (luck / 10.0).trunc()
}

fn range(min: f64, max: f64, roll: &mut dyn FnMut() -> f64) -> f64 {
    min + jsmath::floor(roll() * (max - min + 1.0))
}

fn scaled_count(n: f64, scale: f64, roll: &mut dyn FnMut() -> f64) -> f64 {
    if n <= 0.0 {
        return n;
    }
    let scaled = n * scale;
    let whole = jsmath::floor(scaled);
    let frac = scaled - whole;
    if frac > 0.0 && roll() < frac {
        whole + 1.0
    } else {
        whole
    }
}

/// `mobileType` as FISH_BY_TYPE[id] and MEAT_BY_TYPE[id] read it: a property key, so the string "5" finds the
/// number 5's row and "05" none (NaN here).
fn type_key(e: &Value) -> f64 {
    let key = e.get("mobileType").map_or_else(|| "undefined".to_string(), crate::js::value_to_string);
    key.parse::<f64>().ok().filter(|n| crate::js::number_to_string(*n) == key).unwrap_or(f64::NAN)
}

fn mobile_type(e: &Value) -> Option<f64> {
    e.get("mobileType").and_then(Value::as_f64)
}

/// Whether a body is an animal's (`isAnimal`).
pub fn is_animal(e: &Value) -> bool {
    e.get("basics").and_then(|b| b.get("affinity")).and_then(Value::as_str) == Some("Animal")
        || mobile_type(e) == Some(SLAUGHTERFISH)
}

/// Whether a body is a humanoid's (`isHumanoid`): a class enemy, an orc, a human, a centaur.
pub fn is_humanoid(e: &Value) -> bool {
    // `(mobileType ?? 0) & 128` reads a string id as a number
    let id = match e.get("mobileType") {
        None | Some(Value::Null) => 0.0,
        v => crate::js::to_number(v),
    };
    let basics = e.get("basics");
    (crate::js::to_int32(id) & 128) != 0
        || basics.and_then(|b| b.get("team")).and_then(Value::as_str) == Some("Orcs")
        || basics.and_then(|b| b.get("affinity")).and_then(Value::as_str) == Some("Human")
        || mobile_type(e) == Some(CENTAUR)
}

/// A humanoid's one food (`humanoidFood`).
pub fn humanoid_food(roll: &mut dyn FnMut() -> f64) -> Drop {
    let r = range(1.0, 10.0, roll);
    if r <= 4.0 {
        let n = range(1.0, 3.0, roll);
        return Drop { stack_count: n, ..drop(template::RATIONS) };
    }
    if r == 5.0 {
        return drop(template::MEAT);
    }
    if r == 6.0 {
        return drop(template::COOKED_FISH);
    }
    if r <= 8.0 {
        return drop(template::BREAD);
    }
    if r == 9.0 {
        return drop(if roll() < 0.5 { template::APPLE } else { template::ORANGE });
    }
    Drop { water: Some(1.0), ..drop(template::WATERSKIN) }
}

/// The food a corpse carries (`corpseFood`), by the player's luck (None: 50).
pub fn corpse_food(entity: Option<&Value>, luck: Option<f64>, roll: &mut dyn FnMut() -> f64) -> Vec<Drop> {
    let Some(e) = entity.filter(|e| truthy(Some(e))) else { return Vec::new() };
    let lm = luck_mod(luck.unwrap_or(50.0));
    if is_animal(e) {
        let (min, max, fish) = meat_of(type_key(e));
        let n = scaled_count(range(min, max + jsmath::max(0.0, lm - 5.0), roll), ANIMAL_LOOT_SCALE, roll);
        let mut out = Vec::new();
        let mut i = 0.0;
        while i < n {
            let spoiled = roll() < 0.5;
            out.push(Drop { spoiled, ..drop(if fish { template::RAW_FISH } else { template::RAW_MEAT }) });
            i += 1.0;
        }
        return out;
    }
    let mut out = Vec::new();
    if is_humanoid(e) {
        let r = range(1.0, 20.0, roll) + lm - 5.0;
        if r > HUMANOID_FOOD_ABOVE {
            out.push(humanoid_food(roll));
        }
        if r > HUMANOID_SECOND_ABOVE {
            out.push(humanoid_food(roll));
        }
        let keep = scaled_count(out.len() as f64, HUMANOID_FOOD_SCALE, roll);
        out.truncate(keep as usize);
    }
    out
}

#[cfg(test)]
mod type_key_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_string_id_is_a_property_key() {
        assert_eq!(type_key(&json!({ "mobileType": "5" })), 5.0);
        assert!(type_key(&json!({ "mobileType": "05" })).is_nan());
        assert!(is_humanoid(&json!({ "mobileType": "128" })));
    }
}
