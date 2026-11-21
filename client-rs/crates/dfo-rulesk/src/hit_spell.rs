//! A strike spell's fields on a hit (`src/net/wire.js` `hitSpellFields`): the striker's half of a spell that rides a hit
//! to the foe's owner. dfo-wire ports the rest of wire.js; its `castSpellOf` is private there and holds the cast frame's
//! two range types, so the projection with all five range types the hit carries is ported here.

use dfo_items::js::template_string;
use dfo_trades::horse::wire::sanitize_label;
use dfo_wire::relay::limits::{
    CAST_EFFECTS_MAX, CAST_ICON_MAX, CAST_LEVEL_MAX, CAST_NAME_MAX, CAST_SETTING_MAX, PARTY_LOC_MAX,
};
use serde_json::{json, Map, Value};

/// `HIT_SPELL_RANGE_TYPES`: a hit carries a spell of any of the five range types.
pub const HIT_SPELL_RANGE_TYPES: [f64; 5] = [0.0, 1.0, 2.0, 3.0, 4.0];

/// `CAST_SETTINGS`: the eleven components of an effect, each a classic byte.
const CAST_SETTINGS: [&str; 11] = [
    "durationBase",
    "durationMod",
    "durationPerLevel",
    "chanceBase",
    "chanceMod",
    "chancePerLevel",
    "magnitudeBaseLow",
    "magnitudeBaseHigh",
    "magnitudeLevelBase",
    "magnitudeLevelHigh",
    "magnitudePerLevel",
];

/// `Number.isInteger(v) && v >= lo && v <= hi`.
fn int_in(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    v.and_then(Value::as_f64).is_some_and(|x| x.fract() == 0.0 && x >= lo && x <= hi)
}

/// `castSpellOf(sp, rangeTypes)`: a spell record through the cast frame's projection, or None for one it refuses whole.
pub fn cast_spell_of(sp: &Value, range_types: &[f64]) -> Option<Value> {
    let sp = sp.as_object()?;
    if !int_in(sp.get("element"), 0.0, 4.0) {
        return None;
    }
    let rt = sp.get("rangeType").and_then(Value::as_f64)?;
    if !range_types.contains(&rt) {
        return None;
    }
    let icon = match sp.get("icon") {
        None | Some(Value::Null) => json!(0),
        Some(i) if int_in(Some(i), 0.0, CAST_ICON_MAX as f64) => i.clone(),
        _ => return None,
    };
    let list = sp.get("effects")?.as_array()?;
    if list.is_empty() || list.len() > CAST_EFFECTS_MAX as usize {
        return None;
    }
    let mut effects = Vec::new();
    for e in list {
        let e = e.as_object()?;
        if !int_in(e.get("type"), 0.0, 44.0) || !int_in(e.get("subType"), -1.0, 255.0) {
            return None;
        }
        let mut out = Map::new();
        out.insert("type".into(), e["type"].clone());
        out.insert("subType".into(), e["subType"].clone());
        for k in CAST_SETTINGS {
            let v = match e.get(k) {
                None | Some(Value::Null) => json!(0),
                Some(v) => v.clone(),
            };
            if !int_in(Some(&v), 0.0, CAST_SETTING_MAX as f64) {
                return None;
            }
            out.insert(k.into(), v);
        }
        effects.push(Value::Object(out));
    }
    // sanitizeLabel keeps printable ASCII alone, so a byte cut is a UTF-16 cut
    let name = match sp.get("name").and_then(Value::as_str) {
        Some(n) => {
            let s = sanitize_label(n, PARTY_LOC_MAX as usize);
            s[..s.len().min(CAST_NAME_MAX as usize)].to_string()
        }
        None => String::new(),
    };
    Some(
        json!({ "name": name, "element": sp["element"], "rangeType": sp["rangeType"], "icon": icon, "effects": effects }),
    )
}

/// `hitSpellFields(record, level)`: the hit's `sp` (the record through the cast projection, its icon 0 and its empty or
/// typeless effect slots dropped) and `lv` (the level, 1..CAST_LEVEL_MAX), or None for a record the projection refuses
/// - which the striker lands locally instead. `level` is `Number(level)`.
pub fn hit_spell_fields(record: Option<&Value>, level: f64) -> Option<Value> {
    let r = record.filter(|r| r.is_object())?;
    let name = match r.get("name") {
        None | Some(Value::Null) => String::new(),
        n => template_string(n),
    };
    let effects: Vec<Value> = r
        .get("effects")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter(|e| e.is_object() && int_in(e.get("type"), 0.0, f64::INFINITY)).cloned().collect())
        .unwrap_or_default();
    let mut rec = Map::new();
    rec.insert("name".into(), Value::from(name));
    for k in ["element", "rangeType"] {
        if let Some(v) = r.get(k) {
            rec.insert(k.into(), v.clone());
        }
    }
    rec.insert("icon".into(), json!(0));
    rec.insert("effects".into(), Value::Array(effects));
    let sp = cast_spell_of(&Value::Object(rec), &HIT_SPELL_RANGE_TYPES)?;
    let n = if level.is_nan() || level == 0.0 { 1.0 } else { level.trunc() };
    Some(json!({ "sp": sp, "lv": n.max(1.0).min(CAST_LEVEL_MAX as f64) }))
}
