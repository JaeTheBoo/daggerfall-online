//! `src/systems/boatCabinOwnership.js`: which of the player's ships the bank's old cabin moves into, and the link the
//! save keeps for it.

use serde_json::{json, Map, Value};

/// `src/systems/banking.js` SHIP_INTERIOR_MAP_IDS: the bank ship cabins' map ids, by ship type.
pub const SHIP_INTERIOR_MAP_IDS: [f64; 2] = [1_050_578.0, 2_102_157.0];
/// `src/systems/talk/talkTopics.js` BUILDING_KEY_0.
pub const BUILDING_KEY_0: f64 = (1 << 24) as f64;
/// `src/systems/comeSailAway/comeSailAwayItems.js`: a boat's parts and its deed.
pub const BOAT_PARTS_TEMPLATE: f64 = 1320.0;
pub const BOAT_DEED_TEMPLATE: f64 = 1321.0;

/// `src/net/boatIdentity.js` boatUid: a positive safe integer.
pub fn cabin_uid(uid: Option<&Value>) -> bool {
    crate::js::safe_int(uid).is_some_and(|u| u > 0.0)
}

/// `src/systems/sailingCabin.js` cabinShipType: hull 2 is a small ship (0), 3 and 4 a large one (1), anything else none (-1).
pub fn cabin_ship_type(hull: &Value) -> f64 {
    let hull = hull.as_f64().unwrap_or(f64::NAN);
    if hull == 2.0 {
        0.0
    } else if hull == 3.0 || hull == 4.0 {
        1.0
    } else {
        -1.0
    }
}

/// `src/systems/sailingCabin.js` cabinSceneName.
pub fn cabin_scene_name(uid: &Value) -> Option<String> {
    cabin_uid(Some(uid)).then(|| format!("SailingCabin [UID={}]", crate::js::js_string(uid)))
}

/// `src/systems/sceneCache.js` interiorSceneName.
pub fn interior_scene_name(map_id: f64, building_key: f64) -> String {
    format!(
        "DaggerfallInterior [MapID={}, BuildingKey={}]",
        crate::js::num_str(map_id),
        crate::js::num_str(building_key)
    )
}

/// `src/net/boatIdentity.js` readBankCabinLink: the link as kept, or None.
pub fn read_bank_cabin_link(v: &Value) -> Option<Value> {
    let n = |k: &str| v.get(k).and_then(Value::as_f64);
    let (hull, ty) = (n("hull")?, n("type")?);
    let ok = n("v") == Some(1.0)
        && cabin_uid(v.get("uid"))
        && (ty == 0.0 || ty == 1.0)
        && [2.0, 3.0, 4.0].contains(&hull)
        && (if hull == 2.0 { 0.0 } else { 1.0 }) == ty;
    ok.then(|| json!({ "v": 1, "uid": v["uid"], "hull": v["hull"], "type": v["type"] }))
}

/// A ship the cabin could move into.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub uid: Value,
    /// As the boat or the deed says it (the JS compares it strictly).
    pub hull: Value,
}

/// `bankCabinCandidates(type, boats, items)`: the owned ships (not booked, not one stood in) and the deeds or parts
/// carried, by uid; a uid seen with two hulls is left out.
pub fn bank_cabin_candidates(ty: &Value, boats: &[Value], items: &[Value]) -> Vec<Candidate> {
    let Some(ty) = ty.as_f64().filter(|t| *t == 0.0 || *t == 1.0) else { return Vec::new() };
    let mut by_uid: Vec<Candidate> = Vec::new();
    let mut conflicts: Vec<Value> = Vec::new();
    let mut add = |uid: &Value, hull: Value| {
        if !cabin_uid(Some(uid)) {
            return;
        }
        if let Some(c) = by_uid.iter_mut().find(|c| &c.uid == uid) {
            if c.hull != hull && !conflicts.contains(uid) {
                conflicts.push(uid.clone());
            }
            c.hull = hull;
        } else {
            by_uid.push(Candidate { uid: uid.clone(), hull });
        }
    };
    for b in boats {
        if !b.get("inside").is_some_and(crate::js::truthy) && !b.get("charter").is_some_and(crate::js::truthy) {
            add(b.get("uid").unwrap_or(&Value::Null), b.get("hull").cloned().unwrap_or(Value::Null));
        }
    }
    for it in items {
        let t = it.get("templateIndex").and_then(Value::as_f64);
        if matches!(t, Some(x) if x == BOAT_DEED_TEMPLATE || x == BOAT_PARTS_TEMPLATE) {
            if let Some(m) = crate::js::int_of(it.get("message")) {
                add(it.get("UID").unwrap_or(&Value::Null), crate::js::jnum((m / 10.0).floor()));
            }
        }
    }
    by_uid.into_iter().filter(|b| !conflicts.contains(&b.uid) && cabin_ship_type(&b.hull) == ty).collect()
}

/// The player's scene cache as the move touches it: the scenes by name (in insertion order) and the permanent ones.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneCache {
    pub scenes: Map<String, Value>,
    pub permanent: Vec<String>,
}

/// What `linkBankCabin` answers.
#[derive(Debug, Clone, PartialEq)]
pub enum CabinLink {
    Linked(Value),
    Choose(Vec<Candidate>),
    Unmatched(Vec<Candidate>),
    Conflict(Vec<Candidate>),
}

/// `linkBankCabin(player, boats, items, chosenUid)`: keeps the prior link of the owned ship's type, else picks the one
/// candidate (or the chosen one), moves the bank cabin's scene to the ship's name and sets `boatCabinLink`.
pub fn link_bank_cabin(
    player: &mut Value,
    cache: Option<&mut SceneCache>,
    boats: &[Value],
    items: &[Value],
    chosen: Option<&Value>,
) -> CabinLink {
    let owned = player.get("ownedShip").cloned().unwrap_or(Value::Null);
    if let Some(prior) = player.get("boatCabinLink").and_then(read_bank_cabin_link) {
        if prior["type"].as_f64() == owned.as_f64() {
            return CabinLink::Linked(prior);
        }
    }
    let candidates = bank_cabin_candidates(&owned, boats, items);
    let pick = match chosen {
        None => (candidates.len() == 1).then(|| candidates[0].clone()),
        Some(u) => candidates.iter().find(|b| &b.uid == u).cloned(),
    };
    let Some(pick) = pick else {
        return if candidates.len() > 1 { CabinLink::Choose(candidates) } else { CabinLink::Unmatched(candidates) };
    };
    // owned is 0 or 1 here: a candidate exists only for those
    let map_id = SHIP_INTERIOR_MAP_IDS[owned.as_f64().unwrap_or(0.0) as usize];
    let old_key = interior_scene_name(map_id, BUILDING_KEY_0);
    let key = cabin_scene_name(&pick.uid).unwrap_or_default();
    if let Some(cache) = cache {
        if cache.scenes.contains_key(&old_key) && cache.scenes.contains_key(&key) {
            return CabinLink::Conflict(candidates);
        }
        if let Some(scene) = cache.scenes.shift_remove(&old_key) {
            cache.scenes.insert(key.clone(), scene);
        }
        cache.permanent.retain(|k| k != &old_key);
        if !cache.permanent.contains(&key) {
            cache.permanent.push(key);
        }
    }
    let link = json!({ "v": 1, "uid": pick.uid, "hull": pick.hull, "type": owned });
    if let Some(o) = player.as_object_mut() {
        o.insert("boatCabinLink".into(), link.clone());
    }
    CabinLink::Linked(link)
}
