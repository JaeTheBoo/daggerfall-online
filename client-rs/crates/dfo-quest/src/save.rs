//! The quest's save envelope (`getSaveData` / `restoreSaveData` of `quest.js`, `task.js`, `message.js`, the five
//! resources and the actions): the JSON the JS writes, field for field, and a quest rebuilt from it with no script.
//!
//! A restore builds the quest bare, as the JS does: what the save does not carry takes the JS constructor's default.
//! Fields the JS keeps that this crate does not model (a site's or a marker's own, an NPC record's) ride along as read,
//! so a JS save restored here is written back the same.

use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{json, Map, Value};

use crate::action::{Action, Kind};
use crate::bind::{faction_race_from_race, Faction, NpcData};
use crate::message::Message;
use crate::quest::{Questor, SiteLink, Task, TaskType};
use crate::resource::{
    Clock, Foe, Item, Marker, Person, Place, QueuedSpell, Resource, ResourceKind, Scope, Site,
};
use crate::text::{err, QResult, Symbol};
use crate::{Dice, Quest, World};

/// The JS `GOLD_TEMPLATE` (inventory.js): the gold pieces' item template.
pub const GOLD_TEMPLATE: i64 = 276;

/// The order site links were made in, over every quest (the JS keeps one list on the machine).
static LINK_SEQ: AtomicU64 = AtomicU64::new(0);

pub(crate) fn next_link_seq() -> u64 {
    LINK_SEQ.fetch_add(1, Ordering::Relaxed)
}

/// A number as `JSON.stringify` writes it: a whole number without a fraction.
pub fn num(x: f64) -> Value {
    if x.fract() == 0.0 && x.abs() < 9.0e15 {
        json!(x as i64)
    } else {
        json!(x)
    }
}

/// `symbolToSaveData`.
pub fn sym(s: &Symbol) -> Value {
    json!({ "original": s.original })
}

fn opt_sym(s: Option<&Symbol>) -> Value {
    s.map_or(Value::Null, sym)
}

/// A symbol as `structuredClone` writes it (a site link's, a marker's targets).
pub fn sym_full(s: &Symbol) -> Value {
    json!({ "original": s.original, "name": s.name })
}

/// `symbolFromSaveData`: `None` for null.
pub fn sym_from(v: &Value) -> Option<Symbol> {
    let o = v.as_object()?;
    Some(Symbol::new(
        o.get("original").and_then(Value::as_str).unwrap_or(""),
    ))
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}
fn i(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_f64).map_or(0, |x| x as i64)
}
fn i32_of(v: &Value, k: &str) -> i32 {
    i(v, k) as i32
}
fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}
fn f(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}
fn arr<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}
fn strings(v: &Value) -> Option<Vec<String>> {
    v.as_array().map(|a| {
        a.iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect()
    })
}

/// `isGoldPieces`.
pub fn is_gold_pieces(item: &Value) -> bool {
    item.get("group").and_then(Value::as_str) == Some("Currency")
        && item.get("templateIndex").and_then(Value::as_i64) == Some(GOLD_TEMPLATE)
}

/// `goldStack(amount)`, linked to the quest (item.js `_createGold`).
pub fn gold_stack(amount: i32, uid: u64, symbol: &Symbol) -> Value {
    let mut v = json!({
        "group": "Currency", "templateIndex": GOLD_TEMPLATE, "name": "Gold Pieces", "value": 1, "stackCount": amount,
    });
    link_item(&mut v, uid, symbol);
    v
}

/// `_link` (LinkQuestItem): the item is the quest's.
pub fn link_item(item: &mut Value, uid: u64, symbol: &Symbol) {
    if let Some(o) = item.as_object_mut() {
        o.insert("questItem".into(), json!(true));
        o.insert("questUID".into(), json!(uid));
        o.insert("questSymbol".into(), sym_full(symbol));
    }
}

/// `makeItemPermanent`: the item is no quest's any more.
pub fn make_item_permanent(item: &mut Value) {
    let Some(o) = item.as_object_mut() else {
        return;
    };
    if o.get("questItem")
        .is_some_and(|q| q.as_bool() != Some(false) && !q.is_null())
    {
        o.insert("questUID".into(), json!(0));
        o.insert("questSymbol".into(), Value::Null);
        o.insert("questItem".into(), json!(false));
        o.remove("questClone");
    }
}

// ---- sites and markers ----

/// Where a site's markers come from, for a marker this crate made (no JS record to write back).
struct MarkerOwner<'a> {
    uid: u64,
    place: &'a Symbol,
    marker_type: i32,
}

fn targets_value(handle: Option<usize>, lists: &[Vec<Symbol>]) -> Value {
    match handle.and_then(|h| lists.get(h)) {
        Some(list) => Value::Array(list.iter().map(sym_full).collect()),
        None => Value::Null,
    }
}

fn marker_value(m: &Marker, lists: &[Vec<Symbol>], owner: Option<&MarkerOwner>) -> Value {
    let mut o = match (&m.raw, owner) {
        (Some(raw), _) => (**raw).clone(),
        // `_createQuestMarker`
        (None, Some(w)) => {
            let mut o = Map::new();
            o.insert("questUID".into(), json!(w.uid));
            o.insert("placeSymbol".into(), sym_full(w.place));
            o.insert("markerType".into(), json!(w.marker_type));
            o.insert(
                "flatPosition".into(),
                json!({ "x": num(m.pos[0]), "y": num(m.pos[1]), "z": num(m.pos[2]) }),
            );
            o.insert("dungeonX".into(), json!(m.dungeon_x));
            o.insert("dungeonZ".into(), json!(m.dungeon_z));
            o.insert("buildingKey".into(), json!(0));
            o.insert("markerID".into(), json!(m.marker_id));
            o
        }
        (None, None) => Map::new(),
    };
    o.insert("targetResources".into(), targets_value(m.targets, lists));
    Value::Object(o)
}

fn marker_from(v: &Value, lists: &mut Vec<Vec<Symbol>>) -> Marker {
    let o = v.as_object().cloned().unwrap_or_default();
    let targets = v.get("targetResources").and_then(Value::as_array).map(|a| {
        lists.push(a.iter().filter_map(sym_from).collect());
        lists.len() - 1
    });
    let pos = v
        .get("flatPosition")
        .map_or([0.0; 3], |p| [f(p, "x"), f(p, "y"), f(p, "z")]);
    Marker {
        targets,
        pos,
        dungeon_x: i32_of(v, "dungeonX"),
        dungeon_z: i32_of(v, "dungeonZ"),
        marker_id: i(v, "markerID"),
        raw: Some(Box::new(o)),
    }
}

impl Site {
    /// The site as `siteDetails` (a structured clone in the JS save): `uid` and `place` name the markers this crate
    /// made itself.
    pub(crate) fn save_value(&self, lists: &[Vec<Symbol>], uid: u64, place: &Symbol) -> Value {
        let model = self.raw.is_none();
        let mut o = self.raw.clone().unwrap_or_default();
        let has = |o: &Map<String, Value>, k: &str| model || o.contains_key(k);
        if model {
            o.insert("questUID".into(), json!(uid));
            o.insert("locationId".into(), json!(self.location_id));
            o.insert("regionIndex".into(), json!(self.region_index));
            o.insert("regionName".into(), json!(self.region_name));
            o.insert("locationName".into(), json!(self.location_name));
            if let Some((x, y)) = self.world_pixel {
                o.insert("worldPixel".into(), json!({ "x": num(x), "y": num(y) }));
            }
        }
        o.insert("siteType".into(), json!(self.site_type));
        o.insert("mapId".into(), json!(self.map_id));
        o.insert("buildingKey".into(), json!(self.building_key));
        o.insert("magicNumberIndex".into(), json!(self.magic_number_index));
        if has(&o, "buildingName") || self.building_name.is_some() {
            o.insert("buildingName".into(), json!(self.building_name));
        }
        if self.near_site || o.contains_key("nearSite") {
            o.insert("nearSite".into(), json!(self.near_site));
        }
        if self.reached || o.contains_key("reached") {
            o.insert("reached".into(), json!(self.reached));
        }
        if let Some(l) = &self.layout {
            o.entry("layout").or_insert_with(|| json!(l));
        }
        for (key, list, marker_type) in [
            ("questSpawnMarkers", &self.spawn_markers, 11),
            ("questItemMarkers", &self.item_markers, 18),
        ] {
            if !has(&o, key) && list.is_empty() {
                continue;
            }
            let owner = model.then_some(MarkerOwner {
                uid,
                place,
                marker_type,
            });
            let v = if list.is_empty() && o.get(key).is_none_or(Value::is_null) {
                Value::Null
            } else {
                Value::Array(
                    list.iter()
                        .map(|m| marker_value(m, lists, owner.as_ref()))
                        .collect(),
                )
            };
            o.insert(key.into(), v);
        }
        o.insert(
            "selectedMarker".into(),
            marker_value(&self.selected, lists, None),
        );
        Value::Object(o)
    }

    /// A site from its `siteDetails`; the marker targets become lists of `lists`.
    pub fn from_save(v: &Value, lists: &mut Vec<Vec<Symbol>>) -> Option<Site> {
        let o = v.as_object()?;
        let markers = |k: &str, lists: &mut Vec<Vec<Symbol>>| -> Vec<Marker> {
            arr(v, k).iter().map(|m| marker_from(m, lists)).collect()
        };
        let spawn_markers = markers("questSpawnMarkers", lists);
        let item_markers = markers("questItemMarkers", lists);
        let selected = v
            .get("selectedMarker")
            .map(|m| marker_from(m, lists))
            .unwrap_or_default();
        Some(Site {
            site_type: i32_of(v, "siteType"),
            map_id: i(v, "mapId"),
            building_key: i(v, "buildingKey"),
            magic_number_index: i(v, "magicNumberIndex"),
            building_name: v
                .get("buildingName")
                .and_then(Value::as_str)
                .map(str::to_string),
            spawn_markers,
            item_markers,
            selected,
            location_id: v.get("locationId").and_then(Value::as_i64),
            region_index: i32_of(v, "regionIndex"),
            region_name: s(v, "regionName"),
            location_name: s(v, "locationName"),
            world_pixel: v
                .get("worldPixel")
                .filter(|p| p.is_object())
                .map(|p| (f(p, "x"), f(p, "y"))),
            near_site: b(v, "nearSite"),
            layout: v.get("layout").and_then(Value::as_str).map(str::to_string),
            reached: b(v, "reached"),
            raw: Some(o.clone()),
        })
    }
}

// ---- resources ----

fn scope_name(s: Scope) -> &'static str {
    match s {
        Scope::None => "none",
        Scope::Local => "local",
        Scope::Remote => "remote",
        Scope::Fixed => "fixed",
    }
}

fn scope_of(s: &str) -> Scope {
    match s {
        "local" => Scope::Local,
        "remote" => Scope::Remote,
        "fixed" => Scope::Fixed,
        _ => Scope::None,
    }
}

/// The JS `ZERO_NPC_DATA` keys, in its order.
const NPC_KEYS: [&str; 13] = [
    "hash",
    "flags",
    "factionID",
    "nameSeed",
    "gender",
    "race",
    "context",
    "mapID",
    "locationID",
    "buildingKey",
    "nameBank",
    "billboardArchiveIndex",
    "billboardRecordIndex",
];

fn npc_value(n: &NpcData) -> Value {
    let mut o = Map::new();
    for k in NPC_KEYS {
        o.insert(k.into(), json!(0));
    }
    for (k, v) in &n.extra {
        o.insert(k.clone(), v.clone());
    }
    o.insert("hash".into(), json!(n.hash));
    o.insert("mapID".into(), json!(n.map_id));
    o.insert("nameSeed".into(), json!(n.name_seed));
    o.insert("buildingKey".into(), json!(n.building_key));
    o.insert("factionID".into(), json!(n.faction_id));
    o.insert("gender".into(), json!(n.gender));
    if let Some(l) = &n.layout {
        o.insert("layout".into(), json!(l));
    }
    Value::Object(o)
}

fn npc_from(v: &Value) -> NpcData {
    let mut extra = v.as_object().cloned().unwrap_or_default();
    for k in [
        "hash",
        "mapID",
        "nameSeed",
        "buildingKey",
        "factionID",
        "gender",
        "layout",
    ] {
        extra.remove(k);
    }
    NpcData {
        hash: i(v, "hash"),
        map_id: i(v, "mapID"),
        name_seed: i(v, "nameSeed"),
        building_key: i(v, "buildingKey"),
        faction_id: i32_of(v, "factionID"),
        gender: i32_of(v, "gender"),
        layout: v.get("layout").and_then(Value::as_str).map(str::to_string),
        extra,
    }
}

impl Resource {
    /// `getResourceSaveData`.
    pub(crate) fn save_value(&self, q: &Quest) -> Value {
        let specific = match &self.kind {
            ResourceKind::Clock(c) => json!({
                "lastWorldTimeSample": c.last_sample,
                "startingTimeInSeconds": c.starting_seconds,
                "remainingTimeInSeconds": c.remaining_seconds,
                "flag": c.flag,
                "minRange": c.min_range,
                "maxRange": c.max_range,
                "clockEnabled": c.enabled,
                "clockFinished": c.finished,
                "startedAfterSuccess": c.started_after_success,
                "declaredAtOnce": c.declared_at_once,
                "travelArm": c.travel_arm,
            }),
            ResourceKind::Item(it) => {
                let mut v = json!({
                    "artifact": it.artifact,
                    "useClicked": it.use_clicked,
                    "actionWatching": it.action_watching,
                    "allowDrop": it.allow_drop,
                    "playerDropped": it.player_dropped,
                    "madePermanent": it.made_permanent,
                    "item": it.data.clone().unwrap_or(Value::Null),
                });
                if it.gold_paid {
                    v["goldPaid"] = json!(true);
                }
                v
            }
            ResourceKind::Person(p) => json!({
                "race": p.race,
                "nameBank": p.name_bank,
                "npcGender": p.gender,
                "faceIndex": p.face_index,
                "nameSeed": p.name_seed,
                "isQuestor": p.is_questor,
                "isIndividualNPC": p.is_individual,
                "isIndividualAtHome": p.individual_at_home,
                "displayName": p.display_name,
                "homePlaceSymbol": opt_sym(p.home_place.as_ref()),
                "lastAssignedPlaceSymbol": opt_sym(p.assigned_place.as_ref()),
                "assignedToHome": p.assigned_to_home,
                "factionID": p.faction.as_ref().map_or(0, |f| f.id),
                "factionTableKey": p.faction_table_key,
                "questorData": npc_value(&p.questor_data),
                "discoveredThroughTalkManager": p.discovered_through_talk,
                "isMuted": p.muted,
                "isDestroyed": p.destroyed,
            }),
            ResourceKind::Foe(fo) => {
                let mut items: Vec<Value> = fo.item_queue_saved.clone();
                items.extend(fo.item_queue.iter().map(|s| {
                    q.resource(&s.name)
                        .and_then(Resource::item)
                        .and_then(|it| it.data.clone())
                        .unwrap_or(Value::Null)
                }));
                json!({
                    "spawnCount": fo.spawn_count,
                    "foeId": fo.foe_type,
                    "humanoidGender": fo.humanoid_gender,
                    "injuredTrigger": fo.injured,
                    "restrained": fo.restrained,
                    "killCount": fo.kill_count,
                    "displayName": fo.display_name,
                    "typeName": fo.type_name,
                    "spellQueue": if fo.spell_queue.is_empty() { Value::Null } else { json!(fo.spell_queue) },
                    "itemQueue": if items.is_empty() { Value::Null } else { Value::Array(items) },
                })
            }
            ResourceKind::Place(p) => json!({
                "scope": scope_name(p.scope),
                "name": p.name,
                "p1": p.p1, "p2": p.p2, "p3": p.p3,
                "siteDetails": p.site.as_ref().map_or(Value::Null, |site| site.save_value(&q.marker_lists, q.uid, &self.symbol)),
            }),
        };
        json!({
            "type": self.kind_name(),
            "symbol": sym(&self.symbol),
            "infoMessageID": self.info_message_id,
            "usedMessageID": self.used_message_id,
            "rumorsMessageID": 0,
            "hasPlayerClicked": self.player_clicked,
            "isHidden": self.hidden,
            "resourceSpecific": specific,
        })
    }

    /// `restoreResourceSaveData` on a bare resource of the saved type.
    fn from_save(
        v: &Value,
        uid: u64,
        lists: &mut Vec<Vec<Symbol>>,
        world: &mut dyn World,
    ) -> QResult<Resource> {
        let symbol = v.get("symbol").and_then(sym_from).unwrap_or_default();
        let d = v.get("resourceSpecific").unwrap_or(&Value::Null);
        let kind = match v.get("type").and_then(Value::as_str).unwrap_or("") {
            "Clock" => ResourceKind::Clock(clock_from(d, world)),
            "Item" => ResourceKind::Item(item_from(d, uid, &symbol, world)),
            "Person" => ResourceKind::Person(person_from(d, world)?),
            "Foe" => ResourceKind::Foe(foe_from(d)),
            "Place" => ResourceKind::Place(place_from(d, lists)),
            other => return err(format!("Could not restore resource type {other}")),
        };
        Ok(Resource {
            symbol,
            info_message_id: i32_of(v, "infoMessageID"),
            used_message_id: i32_of(v, "usedMessageID"),
            rumors_message_id: -1,
            hidden: b(v, "isHidden"),
            player_clicked: b(v, "hasPlayerClicked"),
            kind,
        })
    }
}

fn clock_from(d: &Value, world: &dyn World) -> Clock {
    let flag = i32_of(d, "flag");
    let max_range = i32_of(d, "maxRange");
    let starting = i(d, "startingTimeInSeconds");
    let travel_armed = (flag & 16) == 16 || ((flag & 1) == 1 && max_range > 0 && starting == 0);
    Clock {
        flag,
        min_range: i32_of(d, "minRange"),
        max_range,
        starting_seconds: starting,
        remaining_seconds: i(d, "remainingTimeInSeconds"),
        enabled: b(d, "clockEnabled"),
        finished: b(d, "clockFinished"),
        travel_pending: false,
        declared_at_once: d
            .get("declaredAtOnce")
            .and_then(Value::as_bool)
            .unwrap_or(starting == 0 && !travel_armed),
        started_after_success: d.get("startedAfterSuccess") == Some(&json!(true)),
        travel_arm: d
            .get("travelArm")
            .and_then(Value::as_bool)
            .unwrap_or((flag & 16) == 16),
        last_sample: d
            .get("lastWorldTimeSample")
            .and_then(Value::as_f64)
            .map_or_else(|| world.now_seconds().floor() as i64, |x| x as i64),
        last_raised: None,
    }
}

fn item_from(d: &Value, uid: u64, symbol: &Symbol, world: &dyn World) -> Item {
    let data = d.get("item").filter(|x| !x.is_null()).cloned();
    let gold = data.as_ref().filter(|x| is_gold_pieces(x));
    Item {
        item_name: String::new(),
        display_name: String::new(),
        item_class: -1,
        item_sub_class: -1,
        item_template: -1,
        artifact: b(d, "artifact"),
        item_key: -1,
        is_gold: gold.is_some(),
        range_low: -1,
        range_high: -1,
        gold: gold.map(|g| i32_of(g, "stackCount")),
        quest_linked: data.as_ref().is_some_and(|x| b(x, "questItem")),
        made_permanent: b(d, "madePermanent"),
        action_watching: b(d, "actionWatching"),
        use_clicked: b(d, "useClicked"),
        player_dropped: b(d, "playerDropped"),
        allow_drop: b(d, "allowDrop"),
        gold_paid: d.get("goldPaid") == Some(&json!(true)),
        minted: data
            .as_ref()
            .filter(|_| gold.is_none())
            .and_then(|x| world.restored_item(uid, &symbol.name, x)),
        data,
    }
}

fn person_from(d: &Value, world: &mut dyn World) -> QResult<Person> {
    let id = i32_of(d, "factionID");
    let record = world.faction_data(id);
    if record.is_none() && id != 0 {
        return err("Could not deserialize Person resource FactionID to FactionData");
    }
    let race = d.get("race").and_then(Value::as_i64).unwrap_or(-1) as i32;
    Ok(Person {
        individual_name: String::new(),
        faction_name: String::new(),
        faction_type_name: String::new(),
        group_name: String::new(),
        gender_name: String::new(),
        scope_name: String::new(),
        at_home: false,
        face_index: i32_of(d, "faceIndex"),
        is_questor: b(d, "isQuestor"),
        muted: b(d, "isMuted"),
        destroyed: b(d, "isDestroyed"),
        faction_id: Some(record.as_ref().map_or(0, |f| f.id)),
        is_individual: b(d, "isIndividualNPC"),
        individual_at_home: b(d, "isIndividualAtHome"),
        display_name: s(d, "displayName"),
        assigned_place: d.get("lastAssignedPlaceSymbol").and_then(sym_from),
        home_place: d.get("homePlaceSymbol").and_then(sym_from),
        assigned_to_home: b(d, "assignedToHome"),
        faction: Some(record.unwrap_or(Faction {
            id: 0,
            ..Faction::default()
        })),
        faction_table_key: s(d, "factionTableKey"),
        race,
        faction_race: faction_race_from_race(race),
        name_bank: d.get("nameBank").and_then(Value::as_i64).map(|x| x as i32),
        gender: i32_of(d, "npcGender"),
        name_seed: i(d, "nameSeed"),
        questor_data: npc_from(d.get("questorData").unwrap_or(&Value::Null)),
        discovered_through_talk: b(d, "discoveredThroughTalkManager"),
    })
}

fn foe_from(d: &Value) -> Foe {
    Foe {
        foe_name: String::new(),
        foe_type: i32_of(d, "foeId"),
        spawn_count: i32_of(d, "spawnCount"),
        injured: b(d, "injuredTrigger"),
        restrained: b(d, "restrained"),
        kill_count: i32_of(d, "killCount"),
        death_trigger: false,
        spell_queue: arr(d, "spellQueue")
            .iter()
            .filter_map(|x| serde_json::from_value::<QueuedSpell>(x.clone()).ok())
            .collect(),
        item_queue: Vec::new(),
        item_queue_saved: arr(d, "itemQueue").to_vec(),
        type_name: s(d, "typeName"),
        display_name: s(d, "displayName"),
        humanoid_gender: i32_of(d, "humanoidGender"),
        learned_kills: Vec::new(),
    }
}

fn place_from(d: &Value, lists: &mut Vec<Vec<Symbol>>) -> Place {
    Place {
        scope: scope_of(&s(d, "scope")),
        name: s(d, "name"),
        p1: i(d, "p1"),
        p2: i(d, "p2"),
        p3: i(d, "p3"),
        site: d
            .get("siteDetails")
            .filter(|x| !x.is_null())
            .and_then(|x| Site::from_save(x, lists)),
    }
}

// ---- tasks and actions ----

fn task_type_of(s: &str) -> TaskType {
    match s {
        "headless" => TaskType::Headless,
        "persistUntil" => TaskType::PersistUntil,
        "variable" => TaskType::Variable,
        "globalVarLink" => TaskType::GlobalVarLink,
        _ => TaskType::Standard,
    }
}

impl Action {
    /// `getActionSaveData`.
    pub fn save_value(&self) -> Value {
        let specific = match self.save_data() {
            Value::Object(o) if o.is_empty() => Value::Null,
            v => v,
        };
        json!({
            "type": self.type_name(),
            "isComplete": self.is_complete,
            "isTriggerCondition": self.is_trigger_condition(),
            "isAlwaysOnTriggerCondition": self.is_always_on(),
            "debugSource": "",
            "actionSpecific": specific,
        })
    }

    /// `restoreActionSaveData` on a bare action of the saved type.
    pub fn from_save(v: &Value) -> QResult<Action> {
        let name = v.get("type").and_then(Value::as_str).unwrap_or("");
        let data = match v.get("actionSpecific") {
            Some(Value::Object(o)) => Value::Object(o.clone()),
            _ => Value::Object(Map::new()),
        };
        let kind = Kind::from_save(name, &data)?;
        Ok(Action {
            kind,
            is_complete: b(v, "isComplete"),
        })
    }
}

impl Task {
    /// `getSaveData`.
    pub fn save_value(&self) -> Value {
        json!({
            "symbol": sym(&self.symbol),
            "targetSymbol": opt_sym(self.target.as_ref()),
            "triggered": self.triggered,
            "prevTriggered": self.prev_triggered,
            "type": self.kind.name(),
            "dropped": self.dropped,
            "globalVarName": self.global_var_name,
            "globalVarLink": self.global_var_link,
            "hasTriggerConditions": self.has_trigger_conditions,
            "actions": self.actions.iter().map(Action::save_value).collect::<Vec<_>>(),
        })
    }

    /// `restoreSaveData`: the flag is set with no global link and no rearm, the actions last.
    fn from_save(v: &Value) -> QResult<Task> {
        let actions = arr(v, "actions")
            .iter()
            .map(Action::from_save)
            .collect::<QResult<Vec<_>>>()?;
        Ok(Task {
            symbol: v.get("symbol").and_then(sym_from).unwrap_or_default(),
            target: v.get("targetSymbol").and_then(sym_from),
            triggered: b(v, "triggered"),
            prev_triggered: b(v, "prevTriggered"),
            kind: task_type_of(&s(v, "type")),
            dropped: b(v, "dropped"),
            global_var_name: s(v, "globalVarName"),
            global_var_link: v
                .get("globalVarLink")
                .and_then(Value::as_i64)
                .map_or(-1, |x| x as i32),
            has_trigger_conditions: b(v, "hasTriggerConditions"),
            actions,
            pending_lines: Vec::new(),
        })
    }
}

// ---- the quest ----

impl Quest {
    /// `getSaveData`: the quest's envelope; `world` reads the clock it is taken on (`ownSecondsAt`).
    pub fn save_data(&self, world: &dyn World) -> Value {
        let mut v = json!({
            "uid": self.uid,
            "questComplete": self.complete,
            "questSuccess": self.success,
            "questName": self.name,
            "displayName": self.display_name,
            "factionId": self.faction_id,
            "questStartTime": num(self.start_time),
            "questTombstoned": self.tombstoned,
            "questTombstoneTime": num(self.tombstone_time),
            "smallerDungeonsState": self.smaller_dungeons_state,
            "compiledByVersion": "",
            "activeLogMessages": self.log.iter().map(|e| json!({ "stepID": e.step, "messageID": e.message, "time": num(e.time) })).collect::<Vec<_>>(),
            "messages": self.messages.iter().map(|m| json!({ "id": m.id, "lines": m.source_lines() })).collect::<Vec<_>>(),
            "resources": self.resources.iter().map(|r| r.save_value(self)).collect::<Vec<_>>(),
            "questors": self.questors.iter().map(|q| json!({ "name": q.symbol.name, "symbol": sym(&q.symbol), "displayName": q.name })).collect::<Vec<_>>(),
            "tasks": self.tasks.iter().map(Task::save_value).collect::<Vec<_>>(),
            "oneTimeDisplayedMessages": self.one_time_shown,
            "shareId": self.share_id,
            "instanceEpoch": self.instance_epoch,
            "shelvedAt": self.shelved_at,
            "shelvedSites": self.shelved_sites,
            "shelvedItems": self.shelved_items,
            "ql": self.ql.as_ref().map(crate::questlines::state::QlState::to_value),
            "ownSecondsAt": num(world.now_seconds().floor()),
        });
        if let Some(r) = self.quest_roll {
            v["questRoll"] = json!(r);
        }
        v
    }

    /// `restoreSaveData` on a bare quest: the script is not read again, the save is the quest.
    pub fn from_save(data: &Value, dice: Box<dyn Dice>, world: &mut dyn World) -> QResult<Quest> {
        let Some(uid) = data.get("uid").and_then(Value::as_u64) else {
            return err("A quest save has no uid");
        };
        let mut q = Quest::new(uid, dice);
        q.share_id = data
            .get("shareId")
            .and_then(Value::as_str)
            .filter(|x| !x.is_empty())
            .map(str::to_string);
        q.instance_epoch = data
            .get("instanceEpoch")
            .filter(|x| is_instance_epoch(x))
            .cloned()
            .unwrap_or(Value::Null);
        q.shelved_at = data
            .get("shelvedAt")
            .and_then(Value::as_i64)
            .filter(|&x| x != 0);
        if q.shelved_at.is_some() {
            q.shelved_sites = data.get("shelvedSites").and_then(strings);
            q.shelved_items = data.get("shelvedItems").and_then(strings);
        }
        q.ql = data
            .get("ql")
            .and_then(crate::questlines::state::QlState::read);
        q.quest_roll = data
            .get("questRoll")
            .and_then(Value::as_i64)
            .filter(|&x| x >= 0);
        q.complete = b(data, "questComplete");
        q.success = b(data, "questSuccess");
        q.name = s(data, "questName");
        q.display_name = data
            .get("displayName")
            .and_then(Value::as_str)
            .map(str::to_string);
        q.faction_id = i32_of(data, "factionId");
        q.start_time = f(data, "questStartTime");
        q.tombstoned = b(data, "questTombstoned");
        q.tombstone_time = f(data, "questTombstoneTime");
        q.smaller_dungeons_state = i32_of(data, "smallerDungeonsState");
        for e in arr(data, "activeLogMessages") {
            q.add_log_step(i32_of(e, "stepID"), i32_of(e, "messageID"), f(e, "time"));
        }
        for m in arr(data, "messages") {
            let lines = m.get("lines").and_then(strings).unwrap_or_default();
            q.add_message(Message::new(i32_of(m, "id"), &lines))?;
        }
        let mut lists = Vec::new();
        for r in arr(data, "resources") {
            let resource = Resource::from_save(r, uid, &mut lists, world)?;
            // a Map keyed by name: a repeated name takes the first's place
            match q.resource_index(&resource.symbol.name) {
                Some(at) => q.resources[at] = resource,
                None => q.resources.push(resource),
            }
        }
        q.marker_lists = lists;
        for x in arr(data, "questors") {
            let symbol = x.get("symbol").and_then(sym_from).unwrap_or_default();
            let name = s(x, "displayName");
            match q
                .questors
                .iter_mut()
                .find(|e| e.symbol.name == s(x, "name"))
            {
                Some(e) => *e = Questor { symbol, name },
                None => q.questors.push(Questor { symbol, name }),
            }
        }
        for t in arr(data, "tasks") {
            let mut task = Task::from_save(t)?;
            // CreateFoe's restore: a wave saved before its first update is stamped now, a full interval to wait
            for a in &mut task.actions {
                if let Kind::CreateFoe(c) = &mut a.kind {
                    if c.last_spawn_time == 0 {
                        c.last_spawn_time = world.now_seconds().floor() as i64;
                    }
                }
            }
            match q.task_index(&task.symbol.name) {
                Some(at) => q.tasks[at] = task,
                None => q.tasks.push(task),
            }
        }
        for id in arr(data, "oneTimeDisplayedMessages") {
            if let Some(id) = id.as_i64().map(|x| x as i32) {
                if !q.one_time_shown.contains(&id) {
                    q.one_time_shown.push(id);
                }
            }
        }
        Ok(q)
    }
}

/// `isInstanceEpoch` (net/instanceRoom.js): a positive whole number.
fn is_instance_epoch(v: &Value) -> bool {
    v.as_f64().is_some_and(|x| x > 0.0 && x.fract() == 0.0)
}

// ---- site links ----

impl SiteLink {
    /// The machine's `siteLinks` row.
    pub(crate) fn save_value(&self, uid: u64) -> Value {
        let mut o = Map::new();
        o.insert("questUID".into(), json!(uid));
        o.insert("placeSymbol".into(), sym_full(&self.place));
        if let Some((t, m, k, n)) = self.site {
            o.insert("siteType".into(), json!(t));
            o.insert("mapId".into(), json!(m));
            o.insert("buildingKey".into(), json!(k));
            o.insert("magicNumberIndex".into(), json!(n));
        } else {
            o.insert("buildingKey".into(), json!(0));
            o.insert("magicNumberIndex".into(), json!(0));
        }
        Value::Object(o)
    }

    /// A site link from its row: (quest uid, link).
    pub(crate) fn from_save(v: &Value) -> Option<(u64, SiteLink)> {
        let uid = v.get("questUID").and_then(Value::as_u64)?;
        let place = v.get("placeSymbol").and_then(sym_from)?;
        let site = v.get("siteType").and_then(Value::as_i64).map(|t| {
            (
                t as i32,
                i(v, "mapId"),
                i(v, "buildingKey"),
                i(v, "magicNumberIndex"),
            )
        });
        Some((
            uid,
            SiteLink {
                place,
                site,
                seq: next_link_seq(),
            },
        ))
    }
}

// ---- moving a quest's stamps (questStamps.js) ----

/// `QUEST_OWN_SECOND_KEYS`: the stamps on the character's clock.
pub const QUEST_OWN_SECOND_KEYS: [&str; 6] = [
    "lastWorldTimeSample",
    "lastTimePlayed",
    "lastSpawnTime",
    "guardAnchor",
    "questTombstoneTime",
    "shelvedAt",
];

/// `shiftQuestStamps(node, delta, { own, world })` with `own` true or false: every stamp a quest tree holds moved by
/// `delta` seconds (zero, each one's "never", stays).
pub fn shift_quest_stamps(node: &mut Value, delta: f64, own: bool, world: bool) {
    if delta == 0.0 || !delta.is_finite() {
        return;
    }
    let bump = |v: &mut Value| {
        if let Some(x) = v.as_f64().filter(|&x| x != 0.0) {
            *v = num(x + delta);
        }
    };
    match node {
        Value::Array(a) => a
            .iter_mut()
            .for_each(|v| shift_quest_stamps(v, delta, own, world)),
        Value::Object(o) => {
            for (k, v) in o.iter_mut() {
                if QUEST_OWN_SECOND_KEYS.contains(&k.as_str()) {
                    if own {
                        bump(v);
                    }
                } else if k == "questStartTime" {
                    if world {
                        bump(v);
                    }
                } else if k == "activeLogMessages" && v.is_array() {
                    if world {
                        for m in v.as_array_mut().into_iter().flatten() {
                            if let Some(t) = m.get_mut("time") {
                                bump(t);
                            }
                        }
                    }
                } else if v.is_object() || v.is_array() {
                    shift_quest_stamps(v, delta, own, world);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_print_as_js_does() {
        assert_eq!(num(3600.0).to_string(), "3600");
        assert_eq!(num(0.5).to_string(), "0.5");
    }

    #[test]
    fn stamps_move_but_zero_stays() {
        let mut v =
            json!({ "lastSpawnTime": 10, "x": { "lastTimePlayed": 0, "questStartTime": 5 } });
        shift_quest_stamps(&mut v, 7.0, true, false);
        assert_eq!(
            v,
            json!({ "lastSpawnTime": 17, "x": { "lastTimePlayed": 0, "questStartTime": 5 } })
        );
    }

    #[test]
    fn a_site_past_the_bay_keeps_its_pixel() {
        // a manor near Solitude: its own world pixel, far past the Bay's 1000 x 500
        let saved = json!({
            "questUID": 3, "siteType": 3, "mapId": 2_000_123, "locationId": 77, "regionIndex": 61,
            "regionName": "Skyrim", "locationName": "Solitude", "worldPixel": { "x": 1712, "y": 233 },
            "buildingKey": 4242, "buildingName": "The Winking Skeever", "magicNumberIndex": 0,
            "questSpawnMarkers": [{ "markerType": 11, "flatPosition": { "x": 1.5, "y": 0, "z": -2 }, "targetResources": null }],
            "questItemMarkers": null,
            "selectedMarker": { "targetResources": [{ "original": "_npc_", "name": "npc" }] },
            "layout": "pack-a",
        });
        let mut lists = Vec::new();
        let site = Site::from_save(&saved, &mut lists).expect("site");
        assert_eq!(site.world_pixel, Some((1712.0, 233.0)));
        assert_eq!(site.spawn_markers[0].pos, [1.5, 0.0, -2.0]);
        let again = site.save_value(&lists, 3, &Symbol::new("_inn_"));
        assert_eq!(again, saved);
    }
}
