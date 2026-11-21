//! src/scenes/gsWearHost.js on the page: the wear host is dfo-net's (`gs_hosts::wear`): it tells the server the set
//! worn, lays back a refused one and keeps what the server holds each other player of the room wears (`kits`). Here:
//! a peer's look worn as the server holds it (`dressedLook`), for whoever draws the room's peers.

use dfo_sysa::cape_shown::{look_capes_hidden, CAPE_SLOTS};
use serde_json::{Map, Value};

/// `dressedLook(look, rows)`: the server's rows in place of the look's own items. A weapon keeps the glow the look
/// gave the same piece in that slot (only its owner's page knows it); a cape stays hidden where the look hides it.
pub fn dressed_look(look: &Value, rows: &[Value]) -> Value {
    let hidden = look_capes_hidden(look);
    let slot = |it: &Value| it.get("equipSlot").and_then(Value::as_u64);
    let own: Vec<&Value> = (look.get("items").and_then(Value::as_array).into_iter().flatten())
        .filter(|it| it.get("glow").is_some_and(|g| !g.is_null() && *g != Value::Bool(false)))
        .collect();
    let mut items = Vec::new();
    for row in rows {
        if hidden && slot(row).is_some_and(|s| CAPE_SLOTS.contains(&(s as usize))) {
            continue;
        }
        // the Map's last word for a slot wins, as `new Map(...)` keeps the last entry
        let was = own.iter().rev().find(|it| slot(it) == slot(row));
        let same = was.is_some_and(|w| {
            w.get("templateIndex") == row.get("templateIndex") && w.get("material") == row.get("material")
        });
        match (was, same) {
            (Some(w), true) => {
                let mut r = row.as_object().cloned().unwrap_or_default();
                r.insert("glow".into(), w["glow"].clone());
                items.push(Value::Object(r));
            }
            _ => items.push(row.clone()),
        }
    }
    let mut out: Map<String, Value> = look.as_object().cloned().unwrap_or_default();
    out.insert("items".into(), Value::Array(items));
    Value::Object(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_servers_rows_keep_the_glow_and_the_hidden_cape() {
        let look = json!({ "hc": 1, "items": [{ "equipSlot": 9, "templateIndex": 3, "material": 2, "glow": "red" }] });
        let rows = [
            json!({ "equipSlot": 9, "templateIndex": 3, "material": 2 }),
            json!({ "equipSlot": 14, "templateIndex": 1, "material": 0 }),
            json!({ "equipSlot": 2, "templateIndex": 5, "material": 0 }),
        ];
        let d = dressed_look(&look, &rows);
        let items = d["items"].as_array().unwrap();
        assert_eq!(items.len(), 2, "the hidden cape is left off");
        assert_eq!(items[0]["glow"], "red");
        assert!(items[1].get("glow").is_none());
        assert_eq!(d["hc"], 1);
        // another piece in the slot carries no glow
        let other = dressed_look(&look, &[json!({ "equipSlot": 9, "templateIndex": 4, "material": 2 })]);
        assert!(other["items"][0].get("glow").is_none());
    }
}
