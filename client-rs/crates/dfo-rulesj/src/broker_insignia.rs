//! A row of the Broker's insignia window (src/scenes/brokerInsignia.js insigniaRowOf): the offer, its name in the
//! player's words, whether the account owns it and wears it, and an armory piece's slot and line. insigniaEquip (the
//! account card's doors) is WIRING.

use dfo_netrest::side::armory::{armory_kit_pieces, armory_piece_of};
use serde_json::Value;

/// insigniaRowOf: `o` the offer (`{ id, kind, key, ... }`), `ins` the account's last word (`{ held, title, aura,
/// armory }`), `name_of(kind, key)` the vocabularies (TITLE_TEXT, AURA_TEXT, armoryPieceName) - the key where none.
pub fn insignia_row_of(o: &Value, ins: &Value, name_of: &dyn Fn(&str, &str) -> Option<String>) -> Value {
    let kind = o["kind"].as_str().unwrap_or("");
    let key = o["key"].as_str().unwrap_or("");
    let piece = if kind == "armory" { armory_piece_of(o.get("key")) } else { None };
    let words = match (kind, piece) {
        ("title", _) => name_of("title", key),
        (_, Some(_)) => name_of("armory", key),
        _ => name_of("aura", key),
    };
    let name = words.unwrap_or_else(|| key.to_string());
    let worn = match (kind, piece) {
        ("title", _) => ins["title"] == o["key"],
        (_, Some(p)) => armory_kit_pieces(ins.get("armory"))
            .iter()
            .any(|(slot, k)| *slot == p.slot && *k == Some(p.key) && p.key == key),
        _ => ins["aura"] == o["key"],
    };
    let owned = ins["held"].as_array().is_some_and(|h| h.contains(&o["id"]));
    let mut row = o.as_object().cloned().unwrap_or_default();
    row.insert("name".into(), name.into());
    row.insert("owned".into(), owned.into());
    row.insert("worn".into(), worn.into());
    if let Some(p) = piece {
        row.insert("slot".into(), p.slot.into());
        row.insert("line".into(), p.line.into());
    }
    Value::Object(row)
}
