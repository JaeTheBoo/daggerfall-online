//! `src/systems/discovery.js`: what the player has found. The buildings of each town (PlayerGPS's discovered buildings:
//! their names, a quest's override, the automap's own name, the last lockpick try), the places found by map id, the
//! layout each town's records were made in, and the save's snapshot and restore.
//!
//! The town's layout stamp and the layouts' match are the layout pins' (dfo-sysa `layout_pins`): the host hands them
//! in through [`Layouts`]. A quest's live building name is the quest machine's, through [`QuestNames`].

use serde_json::{json, Map, Value};

use crate::js::{number_to_string, string_to_number, to_int32, to_uint32, truthy};
use dfo_assets::maps::is_province_region;
use dfo_worldrules::place_ids::{is_made_place_id, BAY_PIXEL_IDS};

/// The Thieves Guild's and the Dark Brotherhood's factions: their buildings are never renamed or forgotten.
const THIEVES_GUILD_FACTION: f64 = 42.0;
const DARK_BROTHERHOOD_FACTION: f64 = 108.0;
/// `BUILDING_TYPES.Bank`.
const BANK: f64 = 3.0;
/// The classic layout's stamp.
pub const CLASSIC_LAYOUT: &str = "classic";

/// The town layout pins, as the host has them (`layoutStampOfTown`, `layoutsMatch`).
pub trait Layouts {
    /// The layout a town's records are made in now; None when the town is not placed.
    fn stamp_of_town(&self, location_id: &str) -> Option<String>;
    /// Whether two stamps are one layout (a missing stamp is classic).
    fn matches(&self, kept: Option<&str>, now: &str) -> bool;
}

/// The quest machine's live building names (`isBuildingQuestResource`, `ownsHouse`).
pub trait QuestNames {
    /// The override name of a building that is a quest resource the player learned of, in the current map.
    fn quest_name(&self, building_key: &Value) -> Option<String>;
    /// Whether the player owns the house.
    fn owns_house(&self, building_key: &Value) -> bool;
}

/// `discoveryKeyOf`: a Bay pixel's id by its low 20 bits, any other map id whole.
pub fn discovery_key_of(map_id: f64) -> f64 {
    let low = to_int32(map_id) & 0xfffff;
    if (low as u32) < BAY_PIXEL_IDS {
        f64::from(low)
    } else {
        f64::from(to_uint32(map_id))
    }
}

/// `townBookId`: the discovery book a town keeps its buildings under; a made place's carries its map id.
pub fn town_book_id(region_index: f64, name: &str, map_id: f64) -> String {
    book_id(&number_to_string(region_index), name, map_id)
}

/// `townBookId` with the region as `${regionIndex}` writes it (a location's region may be any value).
fn book_id(region: &str, name: &str, map_id: f64) -> String {
    let book = format!("{region}:{name}");
    let id = if map_id.is_nan() { 0.0 } else { map_id };
    if discovery_key_of(id) < f64::from(BAY_PIXEL_IDS) {
        book
    } else {
        format!("{book}#{}", to_uint32(id))
    }
}

/// `townBookOf`: a location's book (its region, name and map table's id).
pub fn town_book_of(loc: Option<&Value>) -> String {
    let get = |k: &str| loc.and_then(|l| l.get(k)).filter(|v| !v.is_null());
    let region = get("regionIndex").map_or_else(|| "-1".to_string(), crate::js::value_to_string);
    let name = get("name").map_or(String::new(), crate::js::value_to_string);
    let map_id = loc
        .and_then(|l| l.get("mapTableData")?.get("mapId"))
        .filter(|v| !v.is_null())
        .map_or(0.0, |v| crate::js::to_number(Some(v)));
    let map_id = if map_id.is_nan() { 0.0 } else { map_id };
    book_id(&region, &name, map_id)
}

/// `isHallMapId` (src/net/wire.js): an Elite hall's map id, in the world lane 0xf.
pub fn is_hall_map_id(id: f64) -> bool {
    id.fract() == 0.0
        && id.abs() <= 9_007_199_254_740_991.0
        && (0.0..=4_294_967_295.0).contains(&id)
        && (id as u64) >> 28 == 0xf
}

fn past_bay_book_of_old(loc_id: &str) -> Option<(i64, String)> {
    let (r, name) = loc_id.split_once(':')?;
    if r.is_empty() || !r.bytes().all(|b| b.is_ascii_digit()) || name.contains('#') {
        return None;
    }
    let region: f64 = r.parse().ok()?;
    (region <= f64::from(i32::MAX) && is_province_region(region as i32)).then(|| (region as i64, name.to_string()))
}

/// `shownBuildingName`: a record's name; a bank not renamed shows its live name.
pub fn shown_building_name(rec: Option<&Value>, live: Option<&str>) -> String {
    let Some(rec) = rec.filter(|r| truthy(Some(r))) else { return String::new() };
    if rec.get("buildingType").and_then(Value::as_f64) == Some(BANK)
        && !truthy(rec.get("isOverrideName"))
        && live.is_some_and(|l| !l.is_empty())
    {
        return live.unwrap_or_default().to_string();
    }
    match rec.get("displayName") {
        None | Some(Value::Null) => String::new(),
        Some(v) => crate::js::value_to_string(v),
    }
}

/// The location types a baked map already knows (`BAKED_KNOWN_TYPES`).
pub const BAKED_KNOWN_TYPES: [f64; 10] = [0.0, 1.0, 2.0, 3.0, 8.0, 11.0, 6.0, 5.0, 9.0, 14.0];

/// A building record (its JSON, as the save keeps it).
pub type Record = Map<String, Value>;

/// The player's discoveries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Discovery {
    /// Each town's book: its records by building key, in the order found.
    pub buildings: Vec<(String, Vec<(Value, Record)>)>,
    /// The found places by discovery key: (region name, location name).
    pub locations: Vec<(f64, Value)>,
    /// A town's layout, where it is not classic.
    pub layouts: Vec<(String, String)>,
    /// Bumped whenever the places change.
    pub generation: u64,
}

fn num_key(v: &Value) -> Value {
    v.clone()
}

fn same_key(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

fn str_of(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(v) => crate::js::value_to_string(v),
    }
}

impl Discovery {
    fn book(&self, loc: &str) -> Option<&Vec<(Value, Record)>> {
        self.buildings.iter().find(|b| b.0 == loc).map(|b| &b.1)
    }

    fn book_mut(&mut self, loc: &str) -> Option<&mut Vec<(Value, Record)>> {
        self.buildings.iter_mut().find(|b| b.0 == loc).map(|b| &mut b.1)
    }

    fn rec_mut(&mut self, loc: &str, key: &Value) -> Option<&mut Record> {
        self.book_mut(loc)?.iter_mut().find(|r| same_key(&r.0, key)).map(|r| &mut r.1)
    }

    fn set_layout(&mut self, loc: &str, stamp: Option<String>) {
        self.layouts.retain(|l| l.0 != loc);
        if let Some(s) = stamp {
            self.layouts.push((loc.to_string(), s));
        }
    }

    fn note_town_layout(&mut self, loc: &str, layouts: &dyn Layouts) {
        let Some(stamp) = layouts.stamp_of_town(loc) else { return };
        if stamp != CLASSIC_LAYOUT {
            match self.layouts.iter_mut().find(|l| l.0 == loc) {
                Some(l) => l.1 = stamp,
                None => self.layouts.push((loc.to_string(), stamp)),
            }
        } else {
            self.set_layout(loc, None);
        }
    }

    /// Finds a building (`discoverBuilding`): a fresh record, or a known one's quest name stamped again. `building`
    /// is the scene's (`buildingKey`, `name`, `factionId`, `quality`, `buildingType`).
    pub fn discover_building(
        &mut self,
        loc: &str,
        building: Option<&Value>,
        override_name: Option<&str>,
        quests: Option<&dyn QuestNames>,
        layouts: &dyn Layouts,
    ) -> bool {
        let Some(b) = building.filter(|b| truthy(Some(b))) else { return false };
        let Some(key) = b.get("buildingKey").filter(|k| !k.is_null()).map(num_key) else { return false };
        if self.book(loc).is_none() {
            self.buildings.push((loc.to_string(), Vec::new()));
        }
        if override_name.is_none() {
            if let Some(rec) = self.rec_mut(loc, &key) {
                return restamp_quest_name(rec, quests);
            }
        }
        let or = |k: &str, d: Value| b.get(k).filter(|v| !v.is_null()).cloned().unwrap_or(d);
        let mut rec = Record::new();
        rec.insert("buildingKey".into(), key.clone());
        rec.insert("displayName".into(), or("name", json!("")));
        rec.insert("factionId".into(), or("factionId", json!(0)));
        rec.insert("quality".into(), or("quality", json!(0)));
        rec.insert("buildingType".into(), or("buildingType", json!(0)));
        rec.insert("lastLockpickAttempt".into(), json!(0));
        rec.insert("customUserDisplayName".into(), json!(""));
        rec.insert("isOverrideName".into(), json!(false));
        rec.insert("oldDisplayName".into(), Value::Null);
        let mut name = override_name.map(str::to_string);
        if name.is_none() {
            if let Some(q) = quests.and_then(|q| q.quest_name(&key)) {
                if json!(q) != rec["displayName"] {
                    name = Some(q);
                }
            }
        }
        if let Some(n) = name {
            let was = rec["displayName"].clone();
            rec.insert("oldDisplayName".into(), was);
            rec.insert("displayName".into(), json!(n));
            rec.insert("isOverrideName".into(), json!(true));
        }
        if rec["oldDisplayName"] == rec["displayName"] {
            rec.insert("isOverrideName".into(), json!(false));
        }
        let book = self.book_mut(loc).expect("made above");
        match book.iter_mut().find(|r| same_key(&r.0, &key)) {
            Some(r) => r.1 = rec,
            None => book.push((key, rec)),
        }
        self.note_town_layout(loc, layouts);
        true
    }

    /// Stamps every record of a town with its quest's live name (`restampQuestNames`); the count changed.
    pub fn restamp_quest_names(&mut self, loc: &str, quests: Option<&dyn QuestNames>) -> usize {
        let Some(book) = self.book_mut(loc) else { return 0 };
        book.iter_mut().map(|r| restamp_quest_name(&mut r.1, quests)).filter(|x| *x).count()
    }

    /// The automap's own name for a building (`setDiscoveredBuildingCustomName`).
    pub fn set_custom_name(&mut self, loc: &str, key: &Value, name: Option<&Value>) -> bool {
        let Some(rec) = self.rec_mut(loc, key) else { return false };
        rec.insert("customUserDisplayName".into(), json!(crate::js::trim(&str_of(name))));
        true
    }

    /// The skill of the last failed lockpick try (`getLastLockpickAttempt`).
    pub fn last_lockpick_attempt(&self, loc: &str, key: &Value) -> Value {
        self.get(loc, key)
            .and_then(|r| r.get("lastLockpickAttempt").filter(|v| !v.is_null()).cloned())
            .unwrap_or(json!(0))
    }

    /// Notes a failed lockpick try (`setLastLockpickAttempt`).
    pub fn set_last_lockpick_attempt(&mut self, loc: &str, key: &Value, skill: Value) {
        if let Some(rec) = self.rec_mut(loc, key) {
            rec.insert("lastLockpickAttempt".into(), skill);
        }
    }

    /// Whether a building is found (`hasDiscoveredBuilding`).
    pub fn has_building(&self, loc: &str, key: &Value) -> bool {
        self.get(loc, key).is_some()
    }

    /// A found building's record (`getDiscoveredBuilding`).
    pub fn get(&self, loc: &str, key: &Value) -> Option<&Record> {
        self.book(loc)?.iter().find(|r| same_key(&r.0, key)).map(|r| &r.1)
    }

    /// Forgets a building (`undiscoverBuilding`): never a guild's hidden hall; only a residence when asked; only one
    /// of that name when named.
    pub fn undiscover_building(&mut self, loc: &str, key: &Value, only_if_residence: bool, match_name: Option<&str>) {
        let Some(rec) = self.get(loc, key) else { return };
        let ty = rec.get("buildingType").and_then(Value::as_f64).unwrap_or(f64::NAN);
        if only_if_residence && !(17.0..=20.0).contains(&ty) {
            return;
        }
        let faction = rec.get("factionId").and_then(Value::as_f64);
        if faction == Some(THIEVES_GUILD_FACTION) || faction == Some(DARK_BROTHERHOOD_FACTION) {
            return;
        }
        if let Some(n) = match_name {
            if rec.get("displayName") != Some(&json!(n)) {
                return;
            }
        }
        if let Some(book) = self.book_mut(loc) {
            book.retain(|r| !same_key(&r.0, key));
        }
    }

    /// A town's found buildings (`discoveredBuildings`).
    pub fn buildings_of(&self, loc: &str) -> Vec<Record> {
        self.book(loc).map(|b| b.iter().map(|r| r.1.clone()).collect()).unwrap_or_default()
    }

    /// Finds a place (`discoverLocation`): false for an Elite hall or a place found before.
    pub fn discover_location(
        &mut self,
        map_id: f64,
        region_name: Option<&Value>,
        location_name: Option<&Value>,
    ) -> bool {
        if is_hall_map_id(map_id) {
            return false;
        }
        let key = discovery_key_of(map_id);
        if self.locations.iter().any(|l| l.0 == key) {
            return false;
        }
        let or = |v: Option<&Value>| v.filter(|v| !v.is_null()).cloned().unwrap_or(json!(""));
        self.locations.push((key, json!({ "regionName": or(region_name), "locationName": or(location_name) })));
        self.generation += 1;
        true
    }

    /// The made places found, with names (`foundMadePlaces`).
    pub fn found_made_places(&self) -> Vec<Value> {
        self.locations
            .iter()
            .filter(|(k, v)| is_made_place_id(*k) && truthy(v.get("locationName")))
            .map(|(k, v)| json!({ "mapId": k, "regionName": v["regionName"], "locationName": v["locationName"] }))
            .collect()
    }

    /// Whether a place is found (`hasDiscoveredLocationId`).
    pub fn has_location(&self, map_id: f64) -> bool {
        !is_hall_map_id(map_id) && self.locations.iter().any(|l| l.0 == discovery_key_of(map_id))
    }

    /// Finds one of a region's unfound places at random (`discoverRandomLocation`): the place found, if any.
    /// `region_locations` are `{ discovered, mapId, regionName, name }`.
    pub fn discover_random_location(
        &mut self,
        region_locations: &[Value],
        roll: &mut dyn FnMut() -> f64,
    ) -> Option<Value> {
        let candidates: Vec<&Value> = region_locations
            .iter()
            .filter(|l| !truthy(l.get("discovered")) && !self.has_location(crate::js::to_number(l.get("mapId"))))
            .collect();
        if candidates.is_empty() {
            return None;
        }
        let i = crate::js::jsmath::floor(roll() * candidates.len() as f64);
        let pick = (*candidates.get(i as usize)?).clone();
        self.discover_location(crate::js::to_number(pick.get("mapId")), pick.get("regionName"), pick.get("name"));
        Some(pick)
    }

    /// The save's snapshot (`snapshotDiscovery`).
    pub fn snapshot(&self) -> Value {
        let mut buildings = Map::new();
        for (loc, book) in &self.buildings {
            let recs: Map<String, Value> =
                book.iter().map(|(k, r)| (crate::js::value_to_string(k), Value::Object(r.clone()))).collect();
            buildings.insert(loc.clone(), Value::Object(recs));
        }
        let locations: Map<String, Value> =
            self.locations.iter().map(|(k, v)| (number_to_string(*k), v.clone())).collect();
        let mut out = json!({ "buildings": buildings, "locations": locations });
        if !self.layouts.is_empty() {
            out["layouts"] = Value::Object(self.layouts.iter().map(|(k, v)| (k.clone(), json!(v))).collect());
        }
        out
    }

    /// Restores a snapshot (`restoreDiscovery`): an old save's flat book reads as its buildings, and a book of a town
    /// past the Bay kept under its name alone moves to the books the player's deeds (`houses`) name.
    pub fn restore(&mut self, snap: Option<&Value>, houses: Option<&[Value]>) {
        self.buildings.clear();
        self.locations.clear();
        self.layouts = snap
            .and_then(|s| s.get("layouts")?.as_object())
            .map(|m| {
                m.iter()
                    .filter_map(|(k, v)| v.as_str().filter(|s| !s.is_empty()).map(|s| (k.clone(), s.to_string())))
                    .collect()
            })
            .unwrap_or_default();
        self.generation += 1;
        let Some(snap) = snap.filter(|s| truthy(Some(s))) else { return };
        let legacy = !truthy(snap.get("buildings")) && !truthy(snap.get("locations"));
        let empty = Map::new();
        let buildings = if legacy {
            snap.as_object()
        } else {
            snap.get("buildings").filter(|v| !v.is_null()).and_then(Value::as_object)
        }
        .unwrap_or(&empty);
        let deeds: Vec<&Value> = houses
            .unwrap_or(&[])
            .iter()
            .filter(|h| {
                truthy(Some(h))
                    && to_int32(crate::js::to_number(h.get("buildingKey"))) > 0
                    && discovery_key_of(nan0(crate::js::to_number(h.get("mapId")))) >= f64::from(BAY_PIXEL_IDS)
            })
            .collect();
        for (loc, b) in buildings {
            let Some(b) = b.as_object().filter(|_| truthy(Some(b))) else { continue };
            let recs: Vec<(Value, Record)> = b
                .iter()
                .map(|(k, r)| {
                    let mut rec = Record::new();
                    rec.insert("customUserDisplayName".into(), json!(""));
                    rec.insert("isOverrideName".into(), json!(false));
                    rec.insert("oldDisplayName".into(), Value::Null);
                    if let Some(o) = r.as_object() {
                        for (k2, v2) in o {
                            rec.insert(k2.clone(), v2.clone());
                        }
                    }
                    (crate::js::number(string_to_number(k)), rec)
                })
                .collect();
            let Some((region, name)) = past_bay_book_of_old(loc) else {
                match self.book_mut(loc) {
                    Some(had) => {
                        for (k, r) in recs {
                            match had.iter_mut().find(|x| same_key(&x.0, &k)) {
                                Some(x) => x.1 = r,
                                None => had.push((k, r)),
                            }
                        }
                    }
                    None => self.buildings.push((loc.clone(), recs)),
                }
                continue;
            };
            self.set_layout(loc, None);
            for h in &deeds {
                if h.get("location") != Some(&json!(name)) {
                    continue;
                }
                let hk = f64::from(to_int32(crate::js::to_number(h.get("buildingKey"))));
                let Some(rec) = recs.iter().find(|r| r.0.as_f64() == Some(hk)).map(|r| r.1.clone()) else { continue };
                let to = town_book_id(region as f64, &name, crate::js::to_number(h.get("mapId")));
                if self.book(&to).is_none() {
                    self.buildings.push((to.clone(), Vec::new()));
                }
                let rk = rec.get("buildingKey").cloned().unwrap_or(Value::Null);
                let book = self.book_mut(&to).expect("made above");
                if !book.iter().any(|x| same_key(&x.0, &rk)) {
                    book.push((rk, rec));
                }
            }
        }
        if let Some(locs) = snap.get("locations").and_then(Value::as_object) {
            for (k, r) in locs {
                let key = string_to_number(k);
                if key >= f64::from(BAY_PIXEL_IDS) && key < 1_048_576.0 {
                    continue;
                }
                let v = if r.is_object() { r.clone() } else { json!({}) };
                match self.locations.iter_mut().find(|l| l.0 == key) {
                    Some(l) => l.1 = v,
                    None => self.locations.push((key, v)),
                }
            }
        }
    }

    /// Forgets the books of towns whose layout changed since they were made (`pruneDiscoveryLayouts`): the records
    /// dropped.
    pub fn prune_layouts(&mut self, layouts: &dyn Layouts) -> usize {
        let mut n = 0;
        let locs: Vec<String> = self.buildings.iter().map(|b| b.0.clone()).collect();
        for loc in locs {
            let Some(now) = layouts.stamp_of_town(&loc) else { continue };
            let kept = self.layouts.iter().find(|l| l.0 == loc).map(|l| l.1.clone());
            if layouts.matches(kept.as_deref(), &now) {
                continue;
            }
            n += self.book(&loc).map_or(0, Vec::len);
            self.buildings.retain(|b| b.0 != loc);
            self.set_layout(&loc, None);
        }
        n
    }
}

fn nan0(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}

fn restamp_quest_name(rec: &mut Record, quests: Option<&dyn QuestNames>) -> bool {
    let faction = rec.get("factionId").and_then(Value::as_f64);
    if faction == Some(THIEVES_GUILD_FACTION) || faction == Some(DARK_BROTHERHOOD_FACTION) {
        return false;
    }
    let key = rec.get("buildingKey").cloned().unwrap_or(Value::Null);
    let Some(q) = quests else { return false };
    let Some(renamed) = q.quest_name(&key).filter(|n| !n.is_empty()) else { return false };
    if rec.get("displayName") == Some(&json!(renamed)) {
        return false;
    }
    if q.owns_house(&key) {
        return false;
    }
    let old = if truthy(rec.get("isOverrideName")) {
        rec.get("oldDisplayName").filter(|v| !v.is_null()).cloned().unwrap_or(json!(""))
    } else {
        rec.get("displayName").cloned().unwrap_or(Value::Null)
    };
    let differs = old != json!(renamed);
    rec.insert("oldDisplayName".into(), old);
    rec.insert("displayName".into(), json!(renamed));
    rec.insert("isOverrideName".into(), json!(differs));
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_book_writes_the_region_as_given() {
        assert_eq!(town_book_of(Some(&json!({ "regionIndex": "05", "name": "Daggerfall" }))), "05:Daggerfall");
        assert_eq!(town_book_of(Some(&json!({ "regionIndex": 17, "name": "Wayrest" }))), "17:Wayrest");
        assert_eq!(town_book_of(None), "-1:");
    }
}
