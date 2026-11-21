//! Each owned, enclosed sailing ship's cabin (src/systems/sailingCabin.js, src/net/boatIdentity.js): which hulls have
//! one, the cabin's scene name, and why the door refuses now.

use serde_json::{json, Value};

/// SHIP_TYPES (src/systems/banking.js): None -1, Small 0, Large 1.
pub const SHIP_NONE: i32 = -1;
/// The Warm Ashes ship blocks by ship type (src/systems/warmAshesShips.js `WA_SHIP_BLOCKS`).
pub const WA_SHIP_BLOCKS: [&str; 2] = ["SHIPAA00.RMB", "SHIPAA01.RMB"];

/// `CABIN_REFUSAL.helm`.
pub const REFUSAL_HELM: &str = "Leave the helm before entering the cabin.";
/// `CABIN_REFUSAL.aboard`.
pub const REFUSAL_ABOARD: &str = "Board your ship before entering the cabin.";
/// `CABIN_REFUSAL.unavailable`.
pub const REFUSAL_UNAVAILABLE: &str = "This ship's cabin is unavailable.";
/// `CABIN_REFUSAL.enemies` (English; the key is `cabin.refusal.enemies`).
pub const REFUSAL_ENEMIES: &str = "You cannot enter the cabin with enemies nearby.";

/// `cabinShipType(hull)`: the Small Ship (2) the small room, the Large Galley (3) and Carrack (4) the large one.
pub fn cabin_ship_type(hull: &Value) -> i32 {
    match hull.as_f64() {
        Some(2.0) => 0,
        Some(3.0 | 4.0) => 1,
        _ => SHIP_NONE,
    }
}

/// `cabinBlockName(hull)`.
pub fn cabin_block_name(hull: &Value) -> Option<&'static str> {
    usize::try_from(cabin_ship_type(hull)).ok().and_then(|i| WA_SHIP_BLOCKS.get(i).copied())
}

/// `boatUid(uid)`: a safe integer above 0.
pub fn boat_uid(uid: &Value) -> bool {
    uid.as_f64().is_some_and(|n| n.fract() == 0.0 && n > 0.0 && n <= 9_007_199_254_740_991.0)
}

/// `cabinSceneName(uid)`: `SailingCabin [UID=<uid>]`, or None.
pub fn cabin_scene_name(uid: &Value) -> Option<String> {
    boat_uid(uid).then(|| format!("SailingCabin [UID={}]", crate::js::value_to_string(uid)))
}

/// `hasSailingCabin(boat)`: an owned (not chartered) boat with a uid, a cabin hull, and not inside.
pub fn has_sailing_cabin(boat: &Value) -> bool {
    let t = |k: &str| crate::js::truthy(boat.get(k));
    !boat.is_null()
        && !t("charter")
        && boat.get("uid").is_some_and(boat_uid)
        && cabin_block_name(boat.get("hull").unwrap_or(&Value::Null)).is_some()
        && !t("inside")
}

/// What the door is asked with (`cabinEntryRefusal`'s options).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CabinAsk {
    /// The boat is one of the boats the page stands now.
    pub listed: bool,
    /// Its game object is active.
    pub active: bool,
    /// At the helm.
    pub sailing: bool,
    /// Leaving the helm.
    pub disembarking: bool,
    /// On the boat's deck.
    pub aboard: bool,
    /// A hostile ship within the sea's reach.
    pub hostile: bool,
}

/// `cabinEntryRefusal(boat, opts)`: why the cabin door refuses, or None.
pub fn cabin_entry_refusal(boat: &Value, ask: CabinAsk) -> Option<&'static str> {
    if !ask.listed || !has_sailing_cabin(boat) || !ask.active {
        Some(REFUSAL_UNAVAILABLE)
    } else if ask.sailing || ask.disembarking {
        Some(REFUSAL_HELM)
    } else if !ask.aboard {
        Some(REFUSAL_ABOARD)
    } else if ask.hostile {
        Some(REFUSAL_ENEMIES)
    } else {
        None
    }
}

fn vec3(v: Option<&Value>) -> Option<Vec<f64>> {
    let a = v?.as_array().filter(|a| a.len() == 3)?;
    a.iter().map(|n| n.as_f64().filter(|n| n.abs() <= 1e9)).collect()
}

/// `readSailingCabin(v)` (src/net/boatIdentity.js): the cabin descriptor saves, doors and staff teleports carry, or
/// None when `v` is not one.
pub fn read_sailing_cabin(v: &Value) -> Option<Value> {
    if v.get("v").and_then(Value::as_f64) != Some(1.0) || !v.get("uid").is_some_and(boat_uid) {
        return None;
    }
    let hull = v.get("hull").and_then(Value::as_f64).filter(|h| [2.0, 3.0, 4.0].contains(h))?;
    let origin = vec3(v.get("origin"))?;
    let deck = vec3(v.get("deck"))?;
    let yaw = v.get("yaw").and_then(Value::as_f64).filter(|y| y.abs() <= 1e9)?;
    Some(json!({ "v": 1, "uid": v["uid"], "hull": hull, "origin": origin, "deck": deck, "yaw": yaw }))
}

/// `savedCabinBoat(cabin, record)`: the index in `record.placedBoats` of the boat this save's cabin belongs to.
pub fn saved_cabin_boat(cabin: &Value, record: &Value) -> Option<usize> {
    let c = read_sailing_cabin(cabin)?;
    let boats = record.get("placedBoats")?.as_array()?;
    boats.iter().position(|b| {
        b.get("UID").and_then(Value::as_f64) == c["uid"].as_f64()
            && b.get("Hull").and_then(Value::as_f64) == c["hull"].as_f64()
            && !crate::js::truthy(b.get("inside"))
    })
}
