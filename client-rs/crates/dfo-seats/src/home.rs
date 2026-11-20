//! An online home (`src/net/homeLaw.js`): one owner a building server-wide - its price, its deeds in a save, who walks
//! in, the layout its town was bought in, the arena's displaced cell, a rented room's bounds and an owner's paint. The
//! account service keeps the one registry (server-account/src/homes.js); the client's door reads the same law.

use regex::Regex;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

use crate::js::{is_safe_int, max, min, safe_int, stringify, to_number};

/// `HOME_CAP`: town homes one character may hold in a region.
pub const HOME_CAP: usize = 3;
/// `HOME_ENTRIES`: who may walk in.
pub const HOME_ENTRIES: [&str; 4] = ["private", "party", "public", "guild"];
pub const HOME_ENTRY_DEFAULT: &str = "private";
pub const HOME_PRICE_PER_M2: f64 = 300.0;
pub const HOME_PRICE_MIN: f64 = 5_000.0;
pub const HOME_PRICE_MAX: f64 = 250_000.0;
pub const HOME_PRICE_STEP: f64 = 100.0;
pub const HOME_TOWN_BLOCKS_MAX: f64 = 64.0;
pub const HOME_GROUND_MAX: f64 = 2000.0;
pub const HOME_CLAIMS_MAX: f64 = 20.0;
pub const HOME_CLAIMS_WINDOW_S: f64 = 3600.0;
pub const HOME_TOWN_MAX: f64 = 2048.0;
pub const HOME_REGION_MAX: f64 = 70.0;
pub const HOME_KEY_MAX: f64 = 16_777_216.0;
pub const HOME_SALE_SHARE: f64 = 0.85;
pub const DEED_LOCATION_MAX: usize = 64;
pub const HOME_LAYOUT_MODS: [&str; 2] = ["beautiful-villages", "beautiful-cities"];
pub const HOME_LAYOUT_MAX: usize = 96;
pub const HOME_LAYOUTS_MAX: f64 = 20000.0;
pub const HOME_KEYS_MAX: f64 = 3.0 * HOME_LAYOUTS_MAX;
pub const HOME_ORDER_KEYS_MAX: f64 = 16.0;
pub const HOME_ARENA_MAP_ID: f64 = 1291010263.0;
pub const HOME_ARENA_CELL: [i32; 2] = [4, 3];
pub const RENT_ANCHOR_MOVED: &str = "null";
pub const RENT_ROOMS_MAX: f64 = 8.0;
pub const RENT_PRICE_MIN: f64 = 1.0;
pub const RENT_PRICE_MAX: f64 = 10_000.0;
pub const RENT_DAY_S: f64 = 86_400.0;
pub const RENT_DAYS: [f64; 5] = [1.0, 3.0, 7.0, 14.0, 30.0];
pub const RENT_DAYS_MAX: f64 = 30.0;
pub const RENT_HELD_MAX: f64 = 3.0;
pub const RENT_WRITES_MAX: f64 = 120.0;
pub const RENT_WRITES_WINDOW_S: f64 = 3600.0;
pub const RENT_ANCHOR_MAX: f64 = 256.0;

/// `homeTownFactor`: how much a town's size raises its homes' price - 1 a hamlet, 2.75 at 8 x 8.
pub fn home_town_factor(blocks: f64) -> f64 {
    let n = if blocks.is_finite() { min(HOME_TOWN_BLOCKS_MAX, max(1.0, blocks.trunc())) } else { 1.0 };
    (3.0 + n.sqrt()) / 4.0
}
/// `homeOnlinePrice`: a home's price online off the ground it stands on (m²) and its town's blocks; 0 unmeasured.
pub fn home_online_price(footprint_m2: f64, town_blocks: f64) -> f64 {
    if !(footprint_m2.is_finite() && footprint_m2 > 0.0) {
        return 0.0;
    }
    let price =
        dfo_items::js::round(footprint_m2 * HOME_PRICE_PER_M2 * home_town_factor(town_blocks) / HOME_PRICE_STEP)
            * HOME_PRICE_STEP;
    min(HOME_PRICE_MAX, max(HOME_PRICE_MIN, price))
}
/// `homeGroundOk`: a claim's ground stands only where its price is the one the law sets from it.
pub fn home_ground_ok(ground: f64, town_blocks: f64, price: f64) -> bool {
    ground.is_finite()
        && ground > 0.0
        && ground <= HOME_GROUND_MAX
        && is_safe_int(town_blocks)
        && (0.0..=HOME_TOWN_BLOCKS_MAX).contains(&town_blocks)
        && home_online_price(ground, town_blocks) == price
}
/// `homeGroundKept`: the ground to a tenth of a square metre.
pub fn home_ground_kept(ground: f64) -> f64 {
    dfo_items::js::round(ground * 10.0) / 10.0
}
/// `homeMapIdOk`: a town's unsigned map id.
pub fn home_map_id_ok(v: f64) -> bool {
    is_safe_int(v) && v > 0.0 && v <= 4_294_967_295.0
}
/// `homeBuildingKeyOk`.
pub fn home_building_key_ok(v: f64) -> bool {
    is_safe_int(v) && v > 0.0 && v <= HOME_KEY_MAX
}
/// `homeRegionOk`: 0..70, past the Bay too.
pub fn home_region_ok(v: f64) -> bool {
    is_safe_int(v) && (0.0..=HOME_REGION_MAX).contains(&v)
}
/// `homePriceOk`: inside the range, in whole hundreds.
pub fn home_price_ok(v: f64) -> bool {
    is_safe_int(v) && (HOME_PRICE_MIN..=HOME_PRICE_MAX).contains(&v) && v % HOME_PRICE_STEP == 0.0
}
/// `homeEntryOk`.
pub fn home_entry_ok(v: &str) -> bool {
    HOME_ENTRIES.contains(&v)
}
/// `homeSaleRefund`: what selling a home bought for `price` pays back.
pub fn home_sale_refund(price: f64) -> f64 {
    ((if is_safe_int(price) && price > 0.0 { price } else { 0.0 }) * HOME_SALE_SHARE).trunc()
}

/// `>>> 0` of a JS number.
fn unsigned(x: f64) -> f64 {
    dfo_items::js::to_uint32(x) as f64
}

/// `regionDeedsOf`: a region's deeds in a save's `houses` - its slot, then the ones beside it - owned ones only.
pub fn region_deeds_of(houses: &Value, region: f64) -> Vec<Value> {
    let slot = match houses.as_array() {
        Some(a) if is_safe_int(region) && region >= 0.0 => a.get(region as usize),
        _ => None,
    };
    let Some(slot @ Value::Object(o)) = slot else { return Vec::new() };
    let more = o.get("more").and_then(Value::as_array).cloned().unwrap_or_default();
    std::iter::once(slot.clone())
        .chain(more)
        .filter(|d| d.is_object() && crate::js::or_zero(to_number(d.get("buildingKey"))) > 0.0)
        .collect()
}
/// `deedsOfHouses`: every deed, region by region.
pub fn deeds_of_houses(houses: &Value) -> Vec<Value> {
    houses.as_array().map_or_else(Vec::new, |a| (0..a.len()).flat_map(|r| region_deeds_of(houses, r as f64)).collect())
}
/// `homeDeedOf`: the deed a save holds to a building that the realm gave it (never one customs carried in), or None.
pub fn home_deed_of(houses: &Value, region: f64, map_id: f64, building_key: f64) -> Option<Value> {
    let id = unsigned(map_id);
    if !home_region_ok(region) || !home_building_key_ok(building_key) || !home_map_id_ok(id) {
        return None;
    }
    region_deeds_of(houses, region).into_iter().find(|d| {
        !dfo_items::js::truthy(d.get("crossed"))
            && d.get("buildingKey").and_then(Value::as_f64) == Some(building_key)
            && unsigned(to_number(d.get("mapId"))) == id
    })
}
/// `deedIntoSave`: a deed written into a save's `houses` as the bank writes it. None once the save holds it,
/// `home-full` at HOME_CAP deeds, `bad-home` else.
pub fn deed_into_save(
    save: &mut Value,
    region: f64,
    map_id: f64,
    building_key: f64,
    location: &Value,
    layout: &Value,
) -> Option<&'static str> {
    if !save.is_object() || !home_region_ok(region) || !home_layout_ok(layout) {
        return Some("bad-home");
    }
    if !home_map_id_ok(unsigned(map_id)) || !home_building_key_ok(building_key) {
        return Some("bad-home");
    }
    let id = unsigned(map_id);
    let held = save.get("houses").cloned().unwrap_or(Value::Null);
    if home_deed_of(&held, region, id, building_key).is_some() {
        return None;
    }
    if region_deeds_of(&held, region).len() >= HOME_CAP {
        return Some("home-full");
    }
    let o = save.as_object_mut()?;
    if !o.get("houses").is_some_and(Value::is_array) {
        o.insert("houses".into(), json!([]));
    }
    let houses = o.get_mut("houses").and_then(Value::as_array_mut)?;
    let r = region as usize;
    while houses.len() <= r {
        houses.push(Value::Null);
    }
    for (i, h) in houses.iter_mut().enumerate().take(r + 1) {
        if !h.is_object() {
            *h = json!({ "regionIndex": i, "location": "", "mapId": 0, "buildingKey": 0 });
        }
    }
    let name = location.as_str().map_or_else(String::new, |s| dfo_items::js::slice_units(s, DEED_LOCATION_MAX));
    let mut deed = Map::new();
    deed.insert("regionIndex".into(), dfo_items::js::number(region));
    deed.insert("location".into(), json!(name));
    deed.insert("mapId".into(), json!(dfo_items::js::to_int32(id)));
    deed.insert("buildingKey".into(), dfo_items::js::number(building_key));
    if dfo_items::js::truthy(Some(layout)) {
        deed.insert("layout".into(), layout.clone());
    }
    let first = houses[r].as_object_mut()?;
    if crate::js::or_zero(to_number(first.get("buildingKey"))) > 0.0 {
        if !first.get("more").is_some_and(Value::is_array) {
            first.insert("more".into(), json!([]));
        }
        first.get_mut("more").and_then(Value::as_array_mut)?.push(Value::Object(deed));
    } else {
        if let Some(more) = first.get("more").filter(|m| m.is_array()).cloned() {
            deed.insert("more".into(), more);
        }
        houses[r] = Value::Object(deed);
    }
    None
}

/// A town answer's row for a home, as the door reads it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HomeDoor {
    /// A guild's hall.
    pub hall: bool,
    /// The playing character is one of the hall's members (the service's word).
    pub member: bool,
    /// The home is this account's.
    pub mine: bool,
    pub entry: String,
    pub owner: String,
    /// When the playing character's tenancy there ends (s), or NaN for none.
    pub tenant: f64,
    /// The playing character shares the owner's character's guild (the service's word).
    pub guildmate: bool,
}
/// `homeMayEnter`: whether a player may walk in. None is a building no player owns: its own law stands.
pub fn home_may_enter(home: Option<&HomeDoor>, party_names: &[String], now_s: f64) -> bool {
    let Some(h) = home else { return true };
    if h.hall {
        return h.member || h.entry == "public";
    }
    if h.mine || rent_days_left(h.tenant, now_s) > 0.0 {
        return true;
    }
    match h.entry.as_str() {
        "public" => true,
        "party" => party_names
            .iter()
            .any(|n| !n.is_empty() && !h.owner.is_empty() && n.to_lowercase() == h.owner.to_lowercase()),
        "guild" => h.guildmate,
        _ => false,
    }
}

fn layout_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^([a-z-]+)@([0-9A-Za-z.?-]{1,16})$").expect("layout pattern"))
}
/// `homeLayoutOk`: null (Daggerfall's own town) or `vendor@version` of the layout mods, joined by '+', each once.
pub fn home_layout_ok(v: &Value) -> bool {
    let s = match v {
        Value::Null => return true,
        Value::String(s) => s,
        _ => return false,
    };
    if s.is_empty() || crate::js::js_len(s) > HOME_LAYOUT_MAX {
        return false;
    }
    let mut seen: Vec<&str> = Vec::new();
    for part in s.split('+') {
        let Some(m) = layout_re().captures(part) else { return false };
        let name = m.get(1).map_or("", |g| g.as_str());
        if !HOME_LAYOUT_MODS.contains(&name) || seen.contains(&name) {
            return false;
        }
        seen.push(name);
    }
    true
}
/// `homeLayoutsMatch`: two stamps name the same layout mods, whatever their versions.
pub fn home_layouts_match(a: &Value, b: &Value) -> bool {
    let mods = |v: &Value| -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        if let Some(s) = v.as_str().filter(|s| !s.is_empty()) {
            for p in s.split('+') {
                let m = p.split('@').next().unwrap_or("");
                if HOME_LAYOUT_MODS.contains(&m) && !out.iter().any(|x| x == m) {
                    out.push(m.to_string());
                }
            }
        }
        out
    };
    let (x, y) = (mods(a), mods(b));
    x.len() == y.len() && x.iter().all(|m| y.contains(m))
}
/// `homeMoved`: what an act moved, as one act's answer says it.
pub fn home_moved(map_id: f64, on: &[f64], off: &[f64]) -> Value {
    let n = |v: &[f64]| Value::Array(v.iter().map(|x| dfo_items::js::number(*x)).collect());
    json!([{ "mapId": dfo_items::js::number(map_id), "on": n(on), "off": n(off) }])
}
/// `homeInArenaCell`: a building key of Daggerfall naming the arena's cell (read off the raw key).
pub fn home_in_arena_cell(map_id: f64, key: f64) -> bool {
    let k = dfo_items::js::to_int32(key);
    map_id == HOME_ARENA_MAP_ID
        && home_building_key_ok(key)
        && k >> 16 == HOME_ARENA_CELL[0]
        && ((k >> 8) & 0xff) == HOME_ARENA_CELL[1]
}

/// `rentRoomOk`.
pub fn rent_room_ok(v: f64) -> bool {
    is_safe_int(v) && (1.0..=RENT_ROOMS_MAX).contains(&v)
}
/// `rentPriceOk`.
pub fn rent_price_ok(v: f64) -> bool {
    is_safe_int(v) && (RENT_PRICE_MIN..=RENT_PRICE_MAX).contains(&v)
}
/// `rentDaysOk`.
pub fn rent_days_ok(v: f64) -> bool {
    is_safe_int(v) && (1.0..=RENT_DAYS_MAX).contains(&v)
}
/// `rentAnchorOf`: a room's point to a centimetre, or None.
pub fn rent_anchor_of(raw: &Value) -> Option<[f64; 3]> {
    let a = raw.as_array().filter(|a| a.len() == 3)?;
    let mut out = [0.0; 3];
    for (i, v) in a.iter().enumerate() {
        let x = crate::js::finite(Some(v)).filter(|x| x.abs() <= RENT_ANCHOR_MAX)?;
        out[i] = dfo_items::js::round(x * 100.0) / 100.0;
    }
    Some(out)
}
/// `rentCost`: what `days` of a room at `price` a day cost, or 0.
pub fn rent_cost(price: f64, days: f64) -> f64 {
    if rent_price_ok(price) && rent_days_ok(days) {
        price * days
    } else {
        0.0
    }
}
/// `rentUntil`: when a tenancy ends with `days` more at `now_s`, or None past RENT_DAYS_MAX days ahead. `until` NaN for
/// none.
pub fn rent_until(now_s: f64, until: f64, days: f64) -> Option<f64> {
    if !rent_days_ok(days) || !is_safe_int(now_s) {
        return None;
    }
    let from = if is_safe_int(until) && until > now_s { until } else { now_s };
    let end = from + days * RENT_DAY_S;
    (end - now_s <= RENT_DAYS_MAX * RENT_DAY_S).then_some(end)
}
/// `rentDaysLeft`: whole days (up) a tenancy ending `until` has left; 0 once it ran out. `until` NaN for none.
pub fn rent_days_left(until: f64, now_s: f64) -> f64 {
    if is_safe_int(until) && until > now_s {
        ((until - now_s) / RENT_DAY_S).ceil()
    } else {
        0.0
    }
}

/// `HOME_LOOK_PARTS`.
pub const HOME_LOOK_PARTS: [&str; 4] = ["walls", "windows", "roof", "door"];
/// `HOME_LOOK_CLIMATES`.
pub const HOME_LOOK_CLIMATES: [(&str, f64); 4] =
    [("desert", 0.0), ("mountain", 100.0), ("temperate", 300.0), ("swamp", 400.0)];
/// `HOME_LOOK_SETS`.
pub const HOME_LOOK_SETS: [(&str, f64); 10] = [
    ("castle", 9.0),
    ("cityA", 12.0),
    ("cityB", 14.0),
    ("farm", 26.0),
    ("magesGuild", 35.0),
    ("manor", 38.0),
    ("merchant", 42.0),
    ("tavern", 58.0),
    ("temple", 61.0),
    ("village", 64.0),
];
/// `HOME_LOOK_SET_NAMES`.
pub const HOME_LOOK_SET_NAMES: [(&str, &str); 10] = [
    ("castle", "Castle"),
    ("cityA", "City stone"),
    ("cityB", "City plaster"),
    ("farm", "Farmhouse"),
    ("magesGuild", "Mages Guild"),
    ("manor", "Manor"),
    ("merchant", "Merchant"),
    ("tavern", "Tavern"),
    ("temple", "Temple"),
    ("village", "Village"),
];
/// `HOME_LOOK_CLIMATE_NAMES`.
pub const HOME_LOOK_CLIMATE_NAMES: [(&str, &str); 4] =
    [("desert", "Desert"), ("mountain", "Mountain"), ("temperate", "Temperate"), ("swamp", "Swamp")];
/// `HOME_LOOK_PART_NAMES`.
pub const HOME_LOOK_PART_NAMES: [(&str, &str); 4] =
    [("walls", "Walls"), ("windows", "Windows"), ("roof", "Roof"), ("door", "Door")];
pub const HOME_LOOK_RECORD_MAX: f64 = 15.0;
pub const HOME_LOOK_DOOR_KEPT: f64 = 3.0;

fn look_climate_ok(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str).is_some_and(|s| HOME_LOOK_CLIMATES.iter().any(|(k, _)| *k == s))
}
fn look_set_ok(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str).is_some_and(|s| HOME_LOOK_SETS.iter().any(|(k, _)| *k == s))
}
fn look_record_ok(v: Option<&Value>, part: &str) -> bool {
    safe_int(v)
        .is_some_and(|r| (0.0..=HOME_LOOK_RECORD_MAX).contains(&r) && !(part == "door" && r == HOME_LOOK_DOOR_KEPT))
}
/// `homeLookOf`: a look, projected - the parts changed alone, in the parts' order - or None (no part changed, or one
/// the law refuses). Text is parsed.
pub fn home_look_of(raw: &Value) -> Option<Value> {
    let parsed;
    let v = match raw {
        Value::String(s) => {
            parsed = serde_json::from_str::<Value>(s).ok()?;
            &parsed
        }
        _ => raw,
    };
    let o = v.as_object()?;
    let mut out = Map::new();
    for (k, c) in o {
        if !HOME_LOOK_PARTS.contains(&k.as_str()) {
            return None;
        }
        if c.is_null() {
            continue;
        }
        let co = match c {
            Value::Object(co) => Some(co),
            Value::Array(_) => None,
            _ => return None,
        };
        let get = |f: &str| co.and_then(|co| co.get(f));
        if k == "walls" || k == "windows" {
            if !look_set_ok(get("set")) || !look_climate_ok(get("climate")) {
                return None;
            }
            out.insert(k.clone(), json!({ "set": get("set"), "climate": get("climate") }));
        } else {
            if !look_climate_ok(get("climate")) || !look_record_ok(get("record"), k) {
                return None;
            }
            out.insert(k.clone(), json!({ "climate": get("climate"), "record": get("record") }));
        }
    }
    let mut ordered = Map::new();
    for k in HOME_LOOK_PARTS {
        if let Some(p) = out.remove(k) {
            ordered.insert(k.into(), p);
        }
    }
    (!ordered.is_empty()).then_some(Value::Object(ordered))
}
/// `homeLookSig`: a look as one string; '' for none.
pub fn home_look_sig(look: &Value) -> String {
    if dfo_items::js::truthy(Some(look)) {
        stringify(&home_look_of(look).unwrap_or(Value::Null))
    } else {
        String::new()
    }
}
