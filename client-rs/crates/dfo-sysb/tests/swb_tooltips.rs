//! World Tooltips' namer ladder against the JS: conformance/fixtures/sysb/swb_tooltips.json.

mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_sysb::swb::world_tooltips::{self as w, ActionObject, DecorPiece, DecorWords, DoorKind, StaticDoor, Word};

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

fn opt(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(str::to_string)
}

fn yes(v: &Value, k: &str) -> bool {
    v.get(k) == Some(&Value::Bool(true))
}

fn word(w: Option<Word>) -> Value {
    let Some(w) = w else { return Value::Null };
    let mut m = serde_json::Map::new();
    m.insert("title".into(), json!(w.title));
    if let Some(subs) = w.subs {
        m.insert("subs".into(), json!(subs));
    }
    if let Some(t) = w.tone {
        m.insert("tone".into(), json!(t));
    }
    Value::Object(m)
}

/// The item rules' long name, as the JS answered it (`_n`).
fn long_name(it: &Value) -> String {
    opt(it, "_n").unwrap_or_default()
}

fn door(d: &Value) -> StaticDoor {
    StaticDoor {
        display_name: opt(d, "displayName").unwrap_or_default(),
        location_name: opt(d, "locationName").unwrap_or_default(),
        region_name: opt(d, "regionName").unwrap_or_default(),
        building_type: d.get("buildingType").map_or(w::BUILDING_NONE, f),
        unlocked: d.get("unlocked") != Some(&Value::Bool(false)),
        quality: d.get("quality").map_or(0.0, f),
        in_town: yes(d, "inTown"),
        tier: opt(d, "tier"),
        size: opt(d, "size"),
    }
}

fn kind(k: &str) -> DoorKind {
    match k {
        "building" => DoorKind::Building,
        "buildingExit" => DoorKind::BuildingExit,
        "dungeonEntrance" => DoorKind::DungeonEntrance,
        "dungeonExit" => DoorKind::DungeonExit,
        _ => DoorKind::Other,
    }
}

#[test]
fn swb_tooltips_match_js() {
    check("swb_tooltips.json", 300, |name, a| match name {
        "npcHoverName" => json!(w::npc_hover_name(&s(&a[0]), f(&a[1]), f(&a[2]))),
        "actionName" => json!(w::action_name(f(&a[0]), f(&a[1]), a[2] == Value::Bool(true))),
        "houseContainerName" => json!(w::house_container_name(f(&a[0]))),
        "houseContainerHover" => {
            word(w::house_container_hover(&s(&a[0]), a[1] == Value::Bool(true), a[2] == Value::Bool(true)))
        }
        "lootPileName" => json!(w::loot_pile_name(a[0].as_array().map(Vec::as_slice), &long_name)),
        "corpseName" => json!(w::corpse_name(a[0].as_str())),
        "mobileEntityName" => json!(w::mobile_entity_name(&s(&a[0]), a[1] == Value::Bool(true))),
        "mobilePersonName" => json!(w::mobile_person_name(&s(&a[0]))),
        "questResourceName" => json!(w::quest_resource_name(Some(&a[0]), f(&a[1]), f(&a[2]), &long_name)),
        "actionDoorName" => word(Some(w::action_door_name(a[0] == Value::Bool(true), f(&a[1])))),
        "actionObjectName" => {
            let o = a[0].as_object().map(|_| ActionObject {
                trigger_flag: f(&a[0]["triggerFlag"]),
                model_id_num: f(&a[0]["modelIdNum"]),
                kind: s(&a[0]["kind"]),
                special: yes(&a[0], "special"),
                current_lock_value: a[0].get("currentLockValue").map(f),
            });
            word(w::action_object_name(o.as_ref(), a[1] == Value::Bool(true)))
        }
        "staticDoorName" => word(w::static_door_name(kind(&s(&a[0])), &door(&a[1]))),
        "indoorDecorHover" => {
            let p = a[0].as_object().map(|_| DecorPiece {
                item: yes(&a[0], "item"),
                storage: yes(&a[0], "storage"),
                station: yes(&a[0], "station"),
                has_model: a[0].get("model").is_some_and(|m| !m.is_null()),
            });
            let o = &a[1];
            let ws = DecorWords {
                item_title: opt(o, "itemTitle"),
                board_title: opt(o, "boardTitle"),
                catalogue_name: opt(o, "catalogueName"),
                container_name: opt(o, "containerName"),
                station_name: opt(o, "stationName"),
            };
            word(w::indoor_decor_hover(p.as_ref(), &ws))
        }
        _ => panic!("unknown case {name}"),
    });
}
