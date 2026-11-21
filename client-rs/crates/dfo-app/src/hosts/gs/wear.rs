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

/// An equip or unequip pressed online (src/player/equip.js equipItem / unequipItem through the equip table): the piece
/// goes to its slot as the item law places it (`getEquipSlot`), what stood there back to the pack, and the pack shows
/// it. The wear host then tells the server the new set (`wear`), which keeps or refuses it.
/// CLIENT-DECIDES: the page lays the piece first, as the JS does; the server's refusal lays its own set back.
pub fn equip(save: &mut Value, player: &mut dfo_intent::Player, item: u64, on: bool) {
    let Some(items) = save.get_mut("items").and_then(Value::as_array_mut) else { return };
    let id_of = |it: &Value| it.get("id").and_then(Value::as_f64).map(|i| i as u64);
    let Some(at) = items.iter().position(|it| id_of(it) == Some(item)) else { return };
    let slot = if on {
        let mut table: Vec<Option<dfo_items::Item>> = vec![None; 27];
        for it in items.iter().filter_map(dfo_items::Item::from_value) {
            if let Some(s) = it.num("equipSlot").filter(|s| *s >= 0.0 && (*s as usize) < 27) {
                table[s as usize] = Some(it);
            }
        }
        let Some(piece) = dfo_items::Item::from_value(&items[at]) else { return };
        let s = crate::itemart::rules().equip_slot(&table, &piece, false);
        if s < 0 {
            return;
        }
        for it in items.iter_mut().filter(|it| it.get("equipSlot").and_then(Value::as_f64) == Some(f64::from(s))) {
            if let Some(o) = it.as_object_mut() {
                o.remove("equipSlot");
            }
        }
        Some(s)
    } else {
        None
    };
    if let Some(o) = items[at].as_object_mut() {
        match slot {
            Some(s) => o.insert("equipSlot".into(), Value::from(s)),
            None => o.remove("equipSlot"),
        };
    }
    shown(save, player);
}

/// The server's set laid back on a refused wear: each named piece at the slot the server holds it in, every other
/// named piece off; the pack shows it.
pub fn lay_back(save: &mut Value, player: &mut dfo_intent::Player, worn: &[(String, u32)]) {
    for it in save.get_mut("items").and_then(Value::as_array_mut).into_iter().flatten() {
        let Some(o) = it.as_object_mut() else { continue };
        let Some(uid) = o.get("uid").and_then(Value::as_str).map(str::to_owned) else { continue };
        match worn.iter().find(|(u, _)| *u == uid) {
            Some((_, s)) => o.insert("equipSlot".into(), Value::from(*s)),
            None => o.remove("equipSlot"),
        };
    }
    shown(save, player);
}

/// The pack's worn slots read off the save's pieces.
fn shown(save: &Value, player: &mut dfo_intent::Player) {
    for it in save["items"].as_array().into_iter().flatten() {
        let Some(id) = it.get("id").and_then(Value::as_f64).map(|i| i as u64) else { continue };
        let slot = it.get("equipSlot").and_then(Value::as_u64).map(|s| s as u8);
        player.items.iter_mut().filter(|p| p.id == id).for_each(|p| p.worn = slot);
    }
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

    #[test]
    fn a_refused_wear_lays_the_servers_set_back_on_the_pack() {
        let mut save = serde_json::json!({ "items": [
            { "id": 1, "uid": "u1", "equipSlot": 18 }, { "id": 2, "uid": "u2" }
        ] });
        let items = vec![
            dfo_intent::Item { id: 1, worn: Some(18), ..Default::default() },
            dfo_intent::Item { id: 2, ..Default::default() },
        ];
        let mut p = dfo_intent::Player { items, ..Default::default() };
        lay_back(&mut save, &mut p, &[("u2".into(), 19)]);
        assert_eq!((p.items[0].worn, p.items[1].worn), (None, Some(19)));
        equip(&mut save, &mut p, 2, false);
        assert_eq!(p.items[1].worn, None);
    }
}
