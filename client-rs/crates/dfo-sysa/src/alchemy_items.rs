//! `src/systems/alchemyItems.js`: the potions a brew bottles and the line that tells it.

use serde_json::Value;

use dfo_magic::alchemy::{potent_able, potent_lasts, potent_ok, potion_by_id};

use crate::js::{num_str, round, safe_int, to_number};

/// What the cauldron says when the brew's answer is late.
pub const BREW_KEPT_TEXT: &str =
    "The cauldron bubbled, but no word came back. The brew is kept and will be bottled when word comes.";

fn potion(data: &Value) -> Option<&'static dfo_magic::alchemy::Potion> {
    data.get("potion").and_then(Value::as_str).and_then(potion_by_id)
}

/// The Potent share the brew may carry (`potentOk(potent) && potentAble(p)`), or 0.
fn potent_of(data: &Value, p: &'static dfo_magic::alchemy::Potion) -> f64 {
    match data.get("potent").and_then(Value::as_f64) {
        Some(x) if potent_ok(x) && potent_able(Some(p)) => x,
        _ => 0.0,
    }
}

/// `brewItems(data)`: 1..3 potions of the recipe, each a Potent one's worth raised by its share. `create_potion` is
/// `loot.js` createPotion, given the recipe's key.
pub fn brew_items(data: &Value, create_potion: impl Fn(i32) -> Value) -> Vec<Value> {
    let Some(p) = potion(data) else { return Vec::new() };
    let n = safe_int(data.get("count")).map_or(1.0, |c| c.clamp(1.0, 3.0));
    let potent = potent_of(data, p);
    (0..n as usize)
        .map(|_| {
            let mut it = create_potion(p.key);
            if potent != 0.0 {
                if let Some(o) = it.as_object_mut() {
                    let v = to_number(o.get("value"));
                    let v = if v.is_nan() || v == 0.0 { 0.0 } else { v };
                    o.insert("potent".into(), crate::js::jnum(potent));
                    o.insert("value".into(), crate::js::jnum(round(v * (100.0 + potent) / 100.0)));
                }
            }
            it
        })
        .collect()
}

/// `brewedText(data)`.
pub fn brewed_text(data: &Value) -> String {
    let Some(p) = potion(data) else { return "You brewed nothing.".into() };
    let n = safe_int(data.get("count")).unwrap_or(1.0);
    let potent = data.get("potent").and_then(Value::as_f64).is_some_and(|x| potent_ok(x) && potent_able(Some(p)));
    let tail = if !potent {
        String::new()
    } else {
        let pct = num_str(data["potent"].as_f64().unwrap_or(0.0));
        if potent_lasts(Some(p)) {
            format!(" (lasts {pct}% longer)")
        } else {
            format!(" (+{pct}% magnitude)")
        }
    };
    format!(
        "You brewed {} {}{} of {}{}",
        if n == 1.0 { "a".to_string() } else { num_str(n) },
        if potent { "Potent " } else { "" },
        if n == 1.0 { "Potion" } else { "Potions" },
        p.name,
        tail
    )
}
