//! A character crossing into the realm (src/systems/realmCustoms.js `crossLeveling`, `crossDeeds`,
//! `reclaimCustomsDeeds`), the online climb's two conversions it runs (src/systems/levelClimb.js `onlineLevelConvert`,
//! `onlineLevelAnchor`) and a realm character's level at its load (src/systems/levelUpAct.js `realmLevelAtLoad`).
//! All work on the raw save in place, as the JS does.
//!
//! dfo-sheet `level` holds the climb's sums and levels (heldSum, onlineLevelFor, evenHpFloor, releaseCapLatch) and
//! `advance` checkForLevelUp; this module reads them over the save's `Character` view and writes the fields the JS
//! writes back into the save. Customs' gold and cards (`applyCustoms`, `cardCustoms`) need realmGoldLaw's and
//! cardWorthLaw's books, which no crate ports: see the README.
//!
//! CLIENT-DECIDES: src/systems/levelUpAct.js:181 `realmLevelAtLoad` and src/systems/realmCustoms.js:334 `crossLeveling`
//! rewrite a joining character's level, sums and latch on the page. Server: cross the record itself at the join (a
//! home's boot already does).

use serde_json::{json, Value};

use dfo_sheet::advance::check_for_level_up;
use dfo_sheet::jsval::JsNum;
use dfo_sheet::level::{
    even_hp_floor, held_sum, online_level_for, release_cap_latch, skills_whole, uses_virtue_leveling,
};
use dfo_sheet::skills::level_up_skill_sum;
use dfo_sheet::Character;
use dfo_sysb::nr::oblivion_leveling::{new_character_leveling_system, LEVELING_CLASSIC, STAT_KEYS_ORDER};

/// src/systems/levelCap.js `LEVEL_CAP` (levelClimb.js `ONLINE_LEVEL_CAP`).
pub const ONLINE_LEVEL_CAP: f64 = 45.0;
const HEAD_START: f64 = 28.0;
const PER_LEVEL: f64 = 15.0;
const CLIMB_SHARE: f64 = ONLINE_LEVEL_CAP * PER_LEVEL - HEAD_START;
/// src/systems/levelClimb.js `ROLLED_START_AVERAGE`.
pub const ROLLED_START_AVERAGE: f64 = 154.0;
/// src/systems/statMods.js `MAX_STAT_VALUE`.
pub const MAX_STAT_VALUE: f64 = 100.0;

fn view(snap: &Value) -> Character {
    serde_json::from_value(snap.clone()).unwrap_or_default()
}

/// `Number.isFinite(v)`: a finite number (never a string).
fn finite(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite())
}

fn js(v: &JsNum) -> Value {
    match v {
        JsNum::Undefined | JsNum::Null => Value::Null,
        JsNum::Num(x) => json!(x),
        JsNum::Bool(b) => json!(b),
        JsNum::Str(s) => json!(s),
        other => json!(other.num()),
    }
}

fn set(snap: &mut Value, k: &str, v: Value) {
    if let Some(o) = snap.as_object_mut() {
        o.insert(k.into(), v);
    }
}

/// levelClimb.js `levelStart(level, room)`.
fn level_start(level: f64, room: f64) -> f64 {
    dfo_motor::jsmath::max(0.0, ((PER_LEVEL * level - HEAD_START) * room / CLIMB_SHARE).ceil())
}

fn rolled_start_min() -> f64 {
    dfo_sheet::level::rolled_start_min()
}
fn level_sum_top() -> f64 {
    dfo_sheet::level::level_sum_top()
}

/// The stored start where it is a rolled one, else the average.
fn start_of(snap: &Value) -> f64 {
    finite(snap.get("startingLevelUpSkillSum")).filter(|s| *s >= rolled_start_min()).unwrap_or(ROLLED_START_AVERAGE)
}

/// levelClimb.js `liveSum(entity)`: the class's sum off whole skills, NaN else.
fn live_sum(e: &Character) -> f64 {
    if !e.has_career() || !skills_whole(e) {
        return f64::NAN;
    }
    level_up_skill_sum(e).unwrap_or(f64::NAN)
}

/// `onlineLevelConvert(snap)`: every realm character's level read again from its skills, capped at 45 - a level past
/// what its sums earn is taken back (its health floor with it), and one owed is given (no point left to place) or
/// offered at the join. Answers whether anything moved.
pub fn online_level_convert(snap: &mut Value) -> bool {
    if !snap.is_object() || !dfo_items::js::truthy(snap.get("career")) {
        return false;
    }
    let e = view(snap);
    let start = start_of(snap);
    let live = live_sum(&e);
    let stored = finite(snap.get("currentLevelUpSkillSum"));
    let current = match stored {
        Some(s) => {
            if live > s {
                live
            } else {
                s
            }
        }
        None if live.is_finite() => live,
        None => start,
    };
    let earned = online_level_for(start, current);
    let level = finite(snap.get("level")).map_or(1.0, f64::trunc);
    let mut moved = snap.get("startingLevelUpSkillSum").and_then(Value::as_f64) != Some(start)
        || snap.get("currentLevelUpSkillSum").and_then(Value::as_f64) != Some(current);
    set(snap, "startingLevelUpSkillSum", json!(start));
    set(snap, "currentLevelUpSkillSum", json!(current));
    let endurance = || snap.pointer("/stats/endurance").and_then(Value::as_f64).unwrap_or(f64::NAN);
    let floor = |end: f64| even_hp_floor(e.career.as_ref(), &JsNum::Num(earned), end);
    let all_max = STAT_KEYS_ORDER
        .iter()
        .all(|k| snap.get("stats").and_then(|s| s.get(*k)).and_then(Value::as_f64).unwrap_or(0.0) >= MAX_STAT_VALUE);
    if level > earned {
        let fl = floor(endurance());
        set(snap, "level", json!(earned));
        set(snap, "readyToLevelUp", json!(false));
        set(snap, "pendingLevel", Value::Null);
        set(snap, "pendingBonusPool", Value::Null);
        if let Some(max) = finite(snap.get("maxHealth")) {
            if fl > 0.0 && max > fl {
                set(snap, "maxHealth", json!(fl));
            }
        }
        if let (Some(h), Some(max)) = (finite(snap.get("health")), finite(snap.get("maxHealth"))) {
            if h > max {
                set(snap, "health", json!(max));
            }
        }
        moved = true;
    } else if level < earned && all_max {
        let fl = floor(endurance());
        set(snap, "level", json!(earned));
        set(snap, "readyToLevelUp", json!(false));
        set(snap, "pendingLevel", Value::Null);
        set(snap, "pendingBonusPool", Value::Null);
        if let Some(max) = finite(snap.get("maxHealth")) {
            if fl > 0.0 && max < fl {
                set(snap, "maxHealth", json!(fl));
            }
        }
        moved = true;
    } else if level < earned && snap.get("readyToLevelUp") != Some(&Value::Bool(true)) {
        set(snap, "readyToLevelUp", json!(true));
        set(snap, "pendingLevel", json!(level + 1.0));
        moved = true;
    }
    moved
}

/// `onlineLevelAnchor(snap, target)`: the sums set at the start of level `target` on the online law, so a switch keeps
/// its level and pays none out.
pub fn online_level_anchor(snap: &mut Value, target: f64) {
    let held = match held_sum(&view(snap)) {
        JsNum::Num(h) if h.is_finite() => h,
        _ => return,
    };
    let t = target.trunc();
    let t = if t == 0.0 || t.is_nan() { 1.0 } else { t };
    let level = dfo_motor::jsmath::max(1.0, dfo_motor::jsmath::min(ONLINE_LEVEL_CAP, t));
    let top = level_sum_top();
    let share = (PER_LEVEL * level - HEAD_START) / CLIMB_SHARE;
    let moved = if share < 1.0 { ((held - top * share) / (1.0 - share)).floor() } else { f64::NAN };
    if moved >= rolled_start_min() && online_level_for(moved, held) == level {
        set(snap, "startingLevelUpSkillSum", json!(moved));
        set(snap, "currentLevelUpSkillSum", json!(held));
        return;
    }
    let start = start_of(snap);
    set(snap, "startingLevelUpSkillSum", json!(start));
    set(snap, "currentLevelUpSkillSum", json!(dfo_motor::jsmath::max(held, start + level_start(level, top - start))));
}

/// `switchLeveling(snap)`: an Oblivion character switched onto the online law, its sums anchored at the level it has
/// (a level-up already earned kept). Answers whether it switched.
fn switch_leveling(snap: &mut Value) -> bool {
    let requested = snap.get("levelingSystem").and_then(Value::as_str);
    let system = new_character_leveling_system(requested, true);
    let now = match snap.get("levelingSystem") {
        None | Some(Value::Null) => Value::from(LEVELING_CLASSIC),
        Some(v) => v.clone(),
    };
    if now == system {
        return false;
    }
    set(snap, "levelingSystem", json!(system));
    set(snap, "levelProgress", json!(0));
    set(snap, "levelRollUp", json!(0));
    let level = finite(snap.get("level")).unwrap_or(1.0);
    let mut e = view(snap);
    if release_cap_latch(&mut e) {
        set(snap, "readyToLevelUp", json!(false));
        set(snap, "pendingLevel", Value::Null);
        set(snap, "pendingBonusPool", Value::Null);
    }
    let target = if snap.get("readyToLevelUp") == Some(&Value::Bool(true)) { level + 1.0 } else { level };
    online_level_anchor(snap, target);
    true
}

/// `crossLeveling(snap)`: a character coming into the realm crossed onto the online law, then its level read again
/// from its skills. Answers whether it switched.
pub fn cross_leveling(snap: &mut Value) -> bool {
    let switched = switch_leveling(snap);
    online_level_convert(snap);
    switched
}

/// `realmLevelAtLoad(snap, entity, boot)`: a realm character's level at its load - crossed here unless a home's boot
/// (`home`) crossed it, then the saved latch worked out again from the sums. Answers whether it crossed here. The
/// entity's `_online` flag is the host's to set.
pub fn realm_level_at_load(snap: &mut Value, home: bool) -> bool {
    if !snap.is_object() {
        return false;
    }
    let crossed = !home && cross_leveling(snap);
    if uses_virtue_leveling(&view(snap)) {
        return crossed;
    }
    let mut v = snap.clone();
    set(&mut v, "_online", json!(true));
    set(&mut v, "isPlayer", json!(true));
    let mut e = view(&v);
    e.ready_to_level_up = JsNum::Bool(false);
    e.pending_level = JsNum::Null;
    e.pending_bonus_pool = JsNum::Null;
    e.oghma_level_up = false;
    check_for_level_up(&mut e);
    set(snap, "readyToLevelUp", js(&e.ready_to_level_up));
    set(snap, "pendingLevel", js(&e.pending_level));
    set(snap, "pendingBonusPool", Value::Null);
    crossed
}

/// src/systems/banking.js `SHIP_INTERIOR_MAP_IDS`, `SHIP_TYPES.None`; src/systems/sceneCache.js `BUILDING_KEY_0`.
const SHIP_INTERIOR_MAP_IDS: [f64; 2] = [1050578.0, 2102157.0];
const BUILDING_KEY_0: f64 = 16_777_216.0;
/// src/systems/houses.js `HOUSES_PER_REGION`.
pub const HOUSES_PER_REGION: usize = 3;

fn word(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => dfo_js::num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(v) => v.to_string(),
    }
}

/// `interiorSceneName(mapId, buildingKey)`.
fn scene_name(map_id: Option<&Value>, key: Option<&Value>) -> String {
    format!("DaggerfallInterior [MapID={}, BuildingKey={}]", word(map_id), word(key))
}

fn ship_of(snap: &Value) -> Option<Value> {
    match snap.get("ownedShip") {
        None | Some(Value::Null) => None,
        Some(v) if v.as_f64() == Some(-1.0) => None,
        Some(v) => Some(v.clone()),
    }
}

fn ship_room(ship: &Value) -> String {
    let id = match ship.as_f64() {
        Some(x) if x == 0.0 || x == 1.0 => Some(json!(SHIP_INTERIOR_MAP_IDS[x as usize])),
        _ => None,
    };
    scene_name(id.as_ref(), Some(&json!(BUILDING_KEY_0)))
}

/// Every owned deed slot in `houses`: (region, None for the region's own slot or Some(i) in its `more`).
fn deed_slots(houses: &Value) -> Vec<(usize, Option<usize>)> {
    let owned = |d: &Value| d.is_object() && dfo_items::js::to_number(d.get("buildingKey")) > 0.0;
    let mut out = vec![];
    for (r, slot) in houses.as_array().map_or(&[][..], Vec::as_slice).iter().enumerate() {
        if !slot.is_object() {
            continue;
        }
        if owned(slot) {
            out.push((r, None));
        }
        for (i, d) in slot.get("more").and_then(Value::as_array).map_or(&[][..], Vec::as_slice).iter().enumerate() {
            if owned(d) {
                out.push((r, Some(i)));
            }
        }
    }
    out
}

fn slot_mut(snap: &mut Value, (r, i): (usize, Option<usize>)) -> &mut Value {
    let slot = &mut snap["houses"][r];
    match i {
        None => slot,
        Some(i) => &mut slot["more"][i],
    }
}

fn pay_nothing_back(snap: &mut Value, room: &str) {
    let Some(scenes) = snap.pointer_mut("/sceneCache/scenes").and_then(Value::as_array_mut) else { return };
    let Some(sc) = scenes.iter_mut().find(|s| s.get("sceneName").and_then(Value::as_str) == Some(room)) else {
        return;
    };
    for p in sc.get_mut("decor").and_then(Value::as_array_mut).into_iter().flatten() {
        if p.is_object() && !dfo_items::js::truthy(p.get("item")) {
            p["paid"] = json!(0);
        }
    }
}

/// `crossDeeds(snap)`: every deed not yet crossed crosses, marked - a house's slot `crossed`, the ship's
/// `shipCrossed` - with every bought piece in its room set to pay nothing back. Answers what crossed: 'ship' and
/// 'house' each.
pub fn cross_deeds(snap: &mut Value) -> Vec<&'static str> {
    let mut crossed = vec![];
    if let Some(ship) = ship_of(snap).filter(|_| !dfo_items::js::truthy(snap.get("shipCrossed"))) {
        set(snap, "shipCrossed", json!(true));
        pay_nothing_back(snap, &ship_room(&ship));
        crossed.push("ship");
    }
    let houses = snap.get("houses").cloned().unwrap_or(Value::Null);
    for at in deed_slots(&houses) {
        let slot = slot_mut(snap, at);
        if dfo_items::js::truthy(slot.get("crossed")) {
            continue;
        }
        slot["crossed"] = json!(true);
        let room = scene_name(slot.get("mapId"), slot.get("buildingKey"));
        pay_nothing_back(snap, &room);
        crossed.push("house");
    }
    crossed
}

/// What `reclaimCustomsDeeds` gave back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reclaimed {
    pub houses: Vec<String>,
    pub ship: bool,
    pub pieces: f64,
}

fn region_deeds(houses: &Value, region: usize) -> Vec<Value> {
    deed_slots(houses)
        .into_iter()
        .filter(|(r, _)| *r == region)
        .map(|(r, i)| match i {
            None => houses[r].clone(),
            Some(i) => houses[r]["more"][i].clone(),
        })
        .collect()
}

/// `reclaimCustomsDeeds(realm, offline)`: what customs kept back, given back - a deed the offline character still owns
/// whose room the realm character's save still keeps comes back crossed, with the offline room's bought pieces paying
/// nothing back; never past a region's three, never over a ship the realm character owns.
pub fn reclaim_customs_deeds(realm: &mut Value, offline: &Value) -> Reclaimed {
    let mut back = Reclaimed::default();
    if !realm.is_object() || !offline.is_object() {
        return back;
    }
    let permanent: Vec<Value> =
        realm.pointer("/sceneCache/permanentScenes").and_then(Value::as_array).cloned().unwrap_or_default();
    let has = |name: &str| permanent.iter().any(|p| p.as_str() == Some(name));
    let pieces_back = |realm: &mut Value, back: &mut Reclaimed, name: &str| {
        let find = |s: &Value| -> Option<usize> {
            s.pointer("/sceneCache/scenes")
                .and_then(Value::as_array)?
                .iter()
                .position(|sc| sc.get("sceneName").and_then(Value::as_str) == Some(name))
        };
        let (Some(ours), Some(theirs)) = (find(realm), find(offline)) else { return };
        let Some(their_decor) = offline["sceneCache"]["scenes"][theirs].get("decor").and_then(Value::as_array) else {
            return;
        };
        let room = &mut realm["sceneCache"]["scenes"][ours];
        if !room.get("decor").is_some_and(Value::is_array) {
            room["decor"] = json!([]);
        }
        let decor = room["decor"].as_array_mut().unwrap();
        let standing: Vec<Value> = decor.iter().map(|p| p.get("id").cloned().unwrap_or(Value::Null)).collect();
        for p in their_decor {
            if p.is_null() || !p.is_object() || dfo_items::js::truthy(p.get("item")) {
                continue;
            }
            if standing.contains(p.get("id").unwrap_or(&Value::Null)) {
                continue;
            }
            let mut q = p.clone();
            q["paid"] = json!(0);
            decor.push(q);
            back.pieces += 1.0;
        }
    };
    let n_ours = realm.get("houses").and_then(Value::as_array).map_or(0, Vec::len);
    let theirs = offline.get("houses").cloned().unwrap_or(Value::Null);
    let n_theirs = theirs.as_array().map_or(0, Vec::len);
    for region in 0..n_theirs.min(n_ours) {
        for slot in region_deeds(&theirs, region) {
            let name = scene_name(slot.get("mapId"), slot.get("buildingKey"));
            let houses = realm["houses"].clone();
            let mine = region_deeds(&houses, region);
            if !has(&name) || mine.len() >= HOUSES_PER_REGION {
                continue;
            }
            let id = |v: Option<&Value>| dfo_js::to_uint32(dfo_items::js::to_number(v));
            if mine
                .iter()
                .any(|d| d.get("buildingKey") == slot.get("buildingKey") && id(d.get("mapId")) == id(slot.get("mapId")))
            {
                continue;
            }
            let location = match slot.get("location") {
                None | Some(Value::Null) => json!(""),
                Some(l) => l.clone(),
            };
            let mut deed = json!({
                "regionIndex": region,
                "location": location,
                "mapId": slot.get("mapId").cloned().unwrap_or(Value::Null),
                "buildingKey": slot.get("buildingKey").cloned().unwrap_or(Value::Null),
                "crossed": true,
            });
            if slot.get("mapId").is_none() {
                deed.as_object_mut().unwrap().remove("mapId");
            }
            if let Some(l) = slot.get("layout").and_then(Value::as_str).filter(|l| !l.is_empty()) {
                deed["layout"] = json!(l);
            }
            let first = &mut realm["houses"][region];
            if first.get("buildingKey").and_then(Value::as_f64).is_some_and(|k| k > 0.0) {
                if !first.get("more").is_some_and(|m| !m.is_null()) {
                    first["more"] = json!([]);
                }
                if let Some(m) = first["more"].as_array_mut() {
                    m.push(deed);
                }
            } else {
                let more = first.get("more").filter(|m| m.is_array()).cloned();
                if let Some(m) = more {
                    deed["more"] = m;
                }
                *first = deed;
            }
            pieces_back(realm, &mut back, &name);
            back.houses.push(word(Some(&location)).to_string());
        }
    }
    if let Some(ship) = ship_of(offline) {
        if ship_of(realm).is_none() {
            let name = ship_room(&ship);
            if has(&name) {
                set(realm, "ownedShip", ship);
                set(realm, "shipCrossed", json!(true));
                pieces_back(realm, &mut back, &name);
                back.ship = true;
            }
        }
    }
    back
}
