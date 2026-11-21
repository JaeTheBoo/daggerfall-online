//! `src/systems/cookItems.js` `dishUse`: a dish used from the pack. With the survival arc on it is eaten by C&C's own
//! eat (`src/systems/survival/items.js` `eatFood`, a seam here: [`DishDoor::eat_food`]), its refusal its own; with
//! the arc off it is simply eaten. Its effect is laid on (dfo-sysa `cook_items::feed_effect`), and a feast is shared
//! with the party at the table (the host's share door, `setFeastShare`). Also `src/net/recipeLaw.js` `dishSpell`,
//! the feast's spell record the share door sends.
//!
//! dfo-sysa `cook_items` already holds the rest of cookItems.js (`shareFeastWith` among it); this module builds on it.

use dfo_sysa::cook_items::{self as cook, Dish, DISH_ICON};
use serde_json::{json, Value};

/// `src/net/recipeLaw.js` `DISH_LEVEL`: the level a dish's effect is laid on at.
pub const DISH_LEVEL: f64 = 30.0;

/// `STAT_SUBTYPE`: DFU's attribute order, a Fortify Attribute's subType.
fn stat_subtype(stat: &str) -> Option<f64> {
    let order = ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];
    order.iter().position(|s| *s == stat).map(|i| i as f64)
}

/// `dishSpell(d, hand)`: the dish's CasterOnly spell record of Magic, a Fortify Attribute per stat; `None` for a dish
/// that raises no attribute (the Tart).
pub fn dish_spell(d: &Dish, hand: Option<f64>) -> Option<Value> {
    if d.stats.is_empty() {
        return None;
    }
    let minutes = cook::dish_minutes(d, hand);
    let effects: Vec<Value> = d
        .stats
        .iter()
        .map(|(stat, n)| {
            json!({
                "type": 9,
                "subType": stat_subtype(stat),
                "durationBase": 0,
                "durationMod": dfo_js::round(minutes / DISH_LEVEL),
                "durationPerLevel": 1,
                "chanceBase": 0,
                "chanceMod": 0,
                "chancePerLevel": 1,
                "magnitudeBaseLow": n,
                "magnitudeBaseHigh": n,
                "magnitudeLevelBase": 0,
                "magnitudeLevelHigh": 0,
                "magnitudePerLevel": 1,
            })
        })
        .collect();
    Some(json!({ "name": d.name, "element": 4, "rangeType": 0, "icon": DISH_ICON, "effects": effects }))
}

/// What `dishUse` asks of the world it runs in.
pub trait DishDoor {
    /// `survivalOn()`: whether the survival arc is on.
    fn survival_on(&self) -> bool;
    /// C&C's `eatFood(item, collection, ...)` at the arc's tier: its answer (`{ kind, text, ... }`), or `None` for an
    /// item that is no food. It takes the item from `collection` itself when eaten.
    fn eat_food(&mut self, item: &Value, collection: &mut Vec<Value>) -> Option<Value>;
    /// `foodName(item)` (`src/systems/survival/food.js`): the name the arc-off line says.
    fn food_name(&self, item: &Value) -> String;
    /// `src/systems/effects.js` `assignModBundle`: a bundle of `kind` named `name` for `rounds`, pushed on `effects`.
    fn bundle(&self, effects: &mut Vec<Value>, name: &str, kind: &str, rounds: f64) -> Value;
    /// Whether a mate's gift entry `stat/settingsKey` is the feast `name`'s own (cookItems.js FEAST_FORMS).
    fn feast_entry(&self, name: &str, key: &str) -> bool;
    /// The host's share door (`setFeastShare`), `None` when it is down (offline): the names the feast went to.
    fn share(&mut self, spell: &Value, name: &str) -> Option<Vec<String>>;
}

/// `dishUse(item, collection, { entity })`: `None` for an item that is no dish; else the eat's answer, an eaten
/// one's text grown by what was laid on and shared and its `dish` id. `at` is where `item` stands in `collection`
/// (the JS's `indexOf`, by identity); `effects` is the eater's `activeEffects`, `None` with no entity.
pub fn dish_use(
    door: &mut dyn DishDoor,
    item: &Value,
    collection: &mut Vec<Value>,
    at: Option<usize>,
    effects: Option<&mut Vec<Value>>,
) -> Option<Value> {
    if !cook::is_dish(item) {
        return None;
    }
    let d = cook::dish_of(item.get("recipe").and_then(Value::as_str).unwrap_or(""))?;
    let out = if door.survival_on() {
        match door.eat_food(item, collection) {
            Some(o) if o.get("kind").and_then(Value::as_str) == Some("ate") => o,
            Some(o) => return Some(o),
            None => return Some(json!({ "kind": "none" })),
        }
    } else {
        if let Some(i) = at.filter(|i| *i < collection.len()) {
            collection.remove(i);
        }
        json!({ "kind": "ate", "text": format!("You eat the {}.", door.food_name(item)) })
    };
    let hand = cook::hand_of_dish(item);
    let mut lines = vec![out.get("text").and_then(Value::as_str).unwrap_or("").to_string()];
    if let Some(effects) = effects {
        let laid = {
            let door: &dyn DishDoor = door;
            cook::feed_effect(effects, d, hand, &|n, k| door.feast_entry(n, k), &mut |e, n, k, r| {
                door.bundle(e, n, k, r)
            })
        };
        if laid.is_empty() {
            lines.push(cook::dish_stands_line(Some(d)));
        }
    }
    if d.party {
        let names = match dish_spell(d, hand) {
            Some(sp) => door.share(&sp, d.name).unwrap_or_default(),
            None => Vec::new(),
        };
        if let Some(line) = cook::feast_shared_line(&names) {
            lines.push(line);
        }
    }
    let mut out = out;
    out["text"] = json!(lines.join(" "));
    out["dish"] = json!(d.id);
    Some(out)
}
