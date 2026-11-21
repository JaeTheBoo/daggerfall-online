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

/// The worn set live: the save's pieces with each one's slot as the player's pack shows it now (`(id, worn slot)`), so
/// a piece put on or taken off moves the set the wear host tells (gsWearHost.js's equip listener).
pub fn worn_now(save: &Value, pack: &[(u64, Option<u8>)]) -> Value {
    let mut save = save.clone();
    if let Some(items) = save.get_mut("items").and_then(Value::as_array_mut) {
        for it in items.iter_mut().filter_map(Value::as_object_mut) {
            let Some(id) = it.get("id").and_then(Value::as_f64).map(|i| i as u64) else { continue };
            let Some((_, slot)) = pack.iter().find(|(p, _)| *p == id) else { continue };
            match slot {
                Some(s) => it.insert("equipSlot".into(), Value::from(*s)),
                None => it.remove("equipSlot"),
            };
        }
    }
    save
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

    #[test]
    fn a_piece_taken_off_leaves_the_worn_set() {
        let save = serde_json::json!({ "items": [{ "id": 1, "equipSlot": 18 }, { "id": 2 }] });
        let now = worn_now(&save, &[(1, None), (2, Some(19))]);
        assert!(now["items"][0].get("equipSlot").is_none());
        assert_eq!(now["items"][1]["equipSlot"], 19);
    }
}
