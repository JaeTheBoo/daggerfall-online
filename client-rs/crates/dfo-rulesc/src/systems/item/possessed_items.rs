//! src/systems/item/possessedItems.js: the lists a realm character holds - what the item law judges and the id ledger reads, and
//! what the client's shelf asks of the last save that landed. Its five own lists, what it set out or stored in a room,
//! the chests of its deeds' rooms, its rented rooms and its own rooms by name, a boat's hold and cargo, a companion's
//! pack, a sworn revenant's pack and kit, what it left standing in the world, a tamed dragon's saddlebags.
//!
//! The JS hands back the save's own arrays (and fresh arrays for a lone piece or a revenant's kit), so a caller can
//! change pieces in place. [`possessed_item_list_paths`] says where each list lives in the save as a JSON pointer, or
//! the pointers of the pieces of a list the JS builds fresh; [`possessed_item_lists`] copies them out.
//!
//! Full paths of the JS this module ports: `src/systems/item/possessedItems.js`.

use std::collections::HashSet;

use serde_json::{Map, Value};

use crate::js::{js_key_order, template_string, truthy, value_to_string};

/// Where a held list lives in the save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListAt {
    /// The save's own array at this JSON pointer.
    List(String),
    /// A list the JS builds fresh: the pointers of its pieces, in order.
    Pieces(Vec<String>),
}

/// The ship's two cabins and their building key.
const SHIP_CABINS: [f64; 2] = [1050578.0, 2102157.0];
const SHIP_KEY: f64 = (1u32 << 24) as f64;

fn esc(k: &str) -> String {
    k.replace('~', "~0").replace('/', "~1")
}

fn interior(map_id: &str, key: &str) -> String {
    format!("DaggerfallInterior [MapID={map_id}, BuildingKey={key}]")
}

fn arr(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// `Object.values(objectOf(x))` with each value's pointer under `at`.
fn values<'a>(v: Option<&'a Value>, at: &str) -> Vec<(String, &'a Value)> {
    match v {
        Some(Value::Object(m)) => {
            let m: &Map<String, Value> = m;
            js_key_order(m).into_iter().map(|k| (format!("{at}/{}", esc(k)), &m[k])).collect()
        }
        Some(Value::Array(a)) => a.iter().enumerate().map(|(i, x)| (format!("{at}/{i}"), x)).collect(),
        _ => Vec::new(),
    }
}

fn is_obj(v: &Value) -> bool {
    v.is_object() || v.is_array()
}

/// `standingHolders(save)`: the records that hold a piece the character left standing (a pitched camp's gear, a light
/// set down), in the save's world and in each scene it keeps, as the pointer of the piece itself.
pub fn standing_pieces(save: &Value) -> Vec<String> {
    let mut places: Vec<(String, Option<&Value>)> = vec![("/world".into(), save.get("world"))];
    for (i, s) in arr(save.get("sceneCache").and_then(|c| c.get("scenes"))).iter().enumerate() {
        places.push((format!("/sceneCache/scenes/{i}"), Some(s)));
    }
    let piece = |v: Option<&Value>| v.is_some_and(Value::is_object);
    let mut out = Vec::new();
    for (at, pl) in places {
        for field in ["camps", "outerCamps"] {
            for (i, rec) in arr(pl.and_then(|p| p.get(field))).iter().enumerate() {
                if piece(rec.get("gear")) {
                    out.push(format!("{at}/{field}/{i}/gear"));
                }
            }
        }
        for (i, rec) in arr(pl.and_then(|p| p.get("droppedTorches"))).iter().enumerate() {
            if piece(rec.get("piece")) {
                out.push(format!("{at}/droppedTorches/{i}/piece"));
            }
        }
    }
    out
}

/// The scene indices of the rooms a save's uncrossed deeds stand for (`deedsOf(save).map(d => d.room)`): the first
/// scene of each deed's room name.
fn deed_room_scenes(save: &Value, scenes: &[Value]) -> HashSet<usize> {
    let mut names = Vec::new();
    let ship = save.get("ownedShip").filter(|v| !v.is_null());
    if let Some(ship) = ship {
        if !(ship.as_f64() == Some(-1.0)) && !truthy(save.get("shipCrossed")) {
            let id = match value_to_string(ship).as_str() {
                "0" => crate::js::number_to_string(SHIP_CABINS[0]),
                "1" => crate::js::number_to_string(SHIP_CABINS[1]),
                _ => "undefined".into(),
            };
            names.push(interior(&id, &crate::js::number_to_string(SHIP_KEY)));
        }
    }
    for slot in dfo_seats::home::deeds_of_houses(save.get("houses").unwrap_or(&Value::Null)) {
        if !truthy(slot.get("crossed")) {
            names.push(interior(&template_string(slot.get("mapId")), &template_string(slot.get("buildingKey"))));
        }
    }
    names
        .iter()
        .filter_map(|n| scenes.iter().position(|s| s.get("sceneName").and_then(Value::as_str) == Some(n.as_str())))
        .collect()
}

/// `allDeedRooms(save)`: the room names of every deed held, crossed or not.
fn all_deed_rooms(save: &Value) -> HashSet<String> {
    let mut names = HashSet::new();
    match save.get("ownedShip").and_then(Value::as_f64) {
        Some(s) if s == 0.0 || s == 1.0 => {
            names.insert(interior(
                &crate::js::number_to_string(SHIP_CABINS[s as usize]),
                &crate::js::number_to_string(SHIP_KEY),
            ));
        }
        _ => {}
    }
    for slot in dfo_seats::home::deeds_of_houses(save.get("houses").unwrap_or(&Value::Null)) {
        names.insert(interior(&template_string(slot.get("mapId")), &template_string(slot.get("buildingKey"))));
    }
    names
}

fn own_room(name: &str) -> bool {
    ["OnlineHome [", "Caravan [", "SailingCabin ["].iter().any(|p| name.starts_with(p))
}

/// `possessedItemLists(save, { crossed })` as places in the save. `crossed` counts a crossed deed's rooms too.
pub fn possessed_item_list_paths(save: &Value, crossed: bool) -> Vec<ListAt> {
    let mut out = Vec::new();
    let list_at = |out: &mut Vec<ListAt>, v: Option<&Value>, at: String| {
        if v.is_some_and(Value::is_array) {
            out.push(ListAt::List(at));
        }
    };
    for k in ["items", "wagonItems", "bagItems", "furnishings", "otherItems"] {
        list_at(&mut out, save.get(k), format!("/{k}"));
    }
    let deed_rooms = crossed.then(|| all_deed_rooms(save));
    let scenes = arr(save.get("sceneCache").and_then(|c| c.get("scenes")));
    let rooms = deed_room_scenes(save, scenes);
    let rented: HashSet<String> = arr(save.get("rentedRooms"))
        .iter()
        .map(|r| interior(&template_string(r.get("mapId")), &template_string(r.get("buildingKey"))))
        .collect();
    for (i, sc) in scenes.iter().enumerate() {
        let at = format!("/sceneCache/scenes/{i}");
        for (p, piece) in values(sc.get("decorOwn"), &format!("{at}/decorOwn")) {
            if is_obj(piece) {
                out.push(ListAt::Pieces(vec![p]));
            }
        }
        for (p, held) in values(sc.get("decorItems"), &format!("{at}/decorItems")) {
            list_at(&mut out, Some(held), p);
        }
        let name = sc.get("sceneName").and_then(Value::as_str);
        let held = rooms.contains(&i)
            || name.is_some_and(|n| rented.contains(n))
            || name.is_some_and(|n| deed_rooms.as_ref().is_some_and(|d| d.contains(n)));
        if held || name.is_some_and(own_room) {
            for (j, c) in arr(sc.get("lootContainers")).iter().enumerate() {
                list_at(&mut out, c.get("items"), format!("{at}/lootContainers/{j}/items"));
            }
        }
    }
    let md = save.get("modData");
    let csa = md.and_then(|m| m.get("come-sail-away"));
    for (i, boat) in arr(csa.and_then(|c| c.get("placedBoats"))).iter().enumerate() {
        list_at(&mut out, boat.get("Items"), format!("/modData/come-sail-away/placedBoats/{i}/Items"));
    }
    for (p, v) in values(csa.and_then(|c| c.get("packedCargoes")), "/modData/come-sail-away/packedCargoes") {
        list_at(&mut out, Some(v), p);
    }
    let party = md.and_then(|m| m.get("NavalCombat")).and_then(|n| n.get("party")).and_then(|p| p.get("party"));
    for (i, c) in arr(party).iter().enumerate() {
        list_at(&mut out, c.get("items"), format!("/modData/NavalCombat/party/party/{i}/items"));
    }
    let revs = arr(md.and_then(|m| m.get("Revenant")).and_then(|r| r.get("list")));
    let sworn = |r: &Value| truthy(r.get("sworn")) && !truthy(r.get("defeated"));
    for (i, r) in revs.iter().enumerate() {
        if sworn(r) {
            let items = r.get("companion").and_then(|c| c.get("items"));
            list_at(&mut out, items, format!("/modData/Revenant/list/{i}/companion/items"));
        }
    }
    for (i, r) in revs.iter().enumerate() {
        if sworn(r) {
            let gear = r.get("companion").and_then(|c| c.get("gear"));
            let at = format!("/modData/Revenant/list/{i}/companion/gear");
            let pieces = values(gear, &at).into_iter().filter(|(_, v)| is_obj(v)).map(|(p, _)| p).collect();
            out.push(ListAt::Pieces(pieces));
        }
    }
    for p in standing_pieces(save) {
        out.push(ListAt::Pieces(vec![p]));
    }
    list_at(&mut out, save.get("dragonKeep").and_then(|d| d.get("bags")), "/dragonKeep/bags".into());
    out
}

/// `possessedItemLists(save, { crossed })`: each held list, copied out of the save.
pub fn possessed_item_lists(save: &Value, crossed: bool) -> Vec<Vec<Value>> {
    possessed_item_list_paths(save, crossed)
        .into_iter()
        .map(|at| match at {
            ListAt::List(p) => save.pointer(&p).and_then(Value::as_array).cloned().unwrap_or_default(),
            ListAt::Pieces(ps) => ps.iter().filter_map(|p| save.pointer(p).cloned()).collect(),
        })
        .collect()
}
