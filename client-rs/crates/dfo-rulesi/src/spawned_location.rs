//! A spawned dungeon's location record (src/world/spawnedDungeons.js `synthesizeDungeonLocation`): a real location
//! cloned onto a pixel, with its map row, the two location ids, its name and where it stands changed.
//!
//! The rest of spawnedDungeons.js (the roll, the kind, the map id, the template pick) is dfo-worldrules `spawned`.

use serde_json::{json, Map, Value};

use dfo_worldrules::spawned::{spawned_map_id, ELITE_NAME_PREFIX};

/// `{ ...o }` of a value as the JS spreads it: an object's own fields, nothing for anything else.
fn spread(o: Option<&Value>) -> Map<String, Value> {
    o.and_then(Value::as_object).cloned().unwrap_or_default()
}

/// A JS string of a template's field in a template literal (`${template.name}`).
fn text(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => dfo_js::num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Null) => "null".into(),
        Some(v) => v.to_string(),
    }
}

/// `synthesizeDungeonLocation(template, { salt, px, py, where, elite, mapId })`. `map_id` is a zone hall's own id;
/// none rolls the spawned id off the salt and pixel. `None` where the JS throws (a bad salt or pixel).
pub fn synthesize_dungeon_location(
    template: &Value,
    salt: f64,
    px: f64,
    py: f64,
    place: &Value,
    elite: bool,
    map_id: Option<f64>,
) -> Option<Value> {
    let map_id = match map_id {
        Some(id) => Value::from(id),
        None => Value::from(spawned_map_id(salt, px, py)?),
    };
    // mapsFile.js mapPixelToLongitudeLatitude
    let (lon, lat) = (px * 128.0, (499.0 - py) * 128.0);
    let mut o = spread(Some(template));
    let name = format!(
        "{}{} ({},{})",
        if elite { ELITE_NAME_PREFIX } else { "" },
        text(template.get("name")),
        dfo_js::num_str(px),
        dfo_js::num_str(py)
    );
    o.insert("name".into(), json!(name));
    for k in ["regionIndex", "regionName", "politic", "climate"] {
        match place.get(k).filter(|v| !v.is_null()).or_else(|| template.get(k)) {
            Some(v) => o.insert(k.into(), v.clone()),
            None => o.remove(k),
        };
    }
    o.insert("locationIndex".into(), json!(-1));
    let mut table = spread(template.get("mapTableData"));
    table.insert("mapId".into(), map_id.clone());
    table.insert("longitude".into(), json!(lon));
    table.insert("latitude".into(), json!(lat));
    o.insert("mapTableData".into(), Value::Object(table));
    let mut ext = spread(template.get("exterior"));
    let mut ext_data = spread(template.pointer("/exterior/exteriorData"));
    ext_data.insert("locationId".into(), map_id.clone());
    ext.insert("exteriorData".into(), Value::Object(ext_data));
    o.insert("exterior".into(), Value::Object(ext));
    let mut dun = spread(template.get("dungeon"));
    let mut rec = spread(template.pointer("/dungeon/recordElement"));
    let mut header = spread(template.pointer("/dungeon/recordElement/header"));
    header.insert("locationId".into(), map_id);
    rec.insert("header".into(), Value::Object(header));
    dun.insert("recordElement".into(), Value::Object(rec));
    o.insert("dungeon".into(), Value::Object(dun));
    o.insert("spawned".into(), json!(true));
    o.insert("elite".into(), json!(elite));
    Some(Value::Object(o))
}
