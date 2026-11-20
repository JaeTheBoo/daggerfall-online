//! The Recall anchor across contexts (src/systems/teleportAnchor.js, Teleport.cs): what an anchor keeps, and the
//! plan a recall to it follows. Anchors are the save's JSON; pixels are world map pixels, so an anchor past the Bay
//! keeps its own.

use serde_json::{json, Value};

/// TEXT.RSC: teleport or set the anchor.
pub const TELEPORT_OR_SET_ANCHOR: u32 = 4000;
/// TEXT.RSC: the anchor must be set.
pub const ANCHOR_MUST_BE_SET: u32 = 4001;

/// src/net/instanceRoom.js `instanceOfWord(word)`: a dungeon instance's word, `<16 hex>.<8 hex>`.
pub fn instance_word_ok(word: &Value) -> bool {
    let Some(w) = word.as_str() else { return false };
    let hex = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    w.split_once('.').is_some_and(|(a, b)| hex(a, 16) && hex(b, 8))
}

fn pos(v: &Value) -> Value {
    if v.as_f64().is_some_and(|n| n > 0.0) {
        v.clone()
    } else {
        Value::Null
    }
}

/// `makeAnchor(o)`: `o` holds the JS options (`worldContext`, `pixel`, `nativeX`, `nativeZ`, `y`, `local`, `yaw`,
/// `pitch`, `interior`, `buildingKey`, `terrainScale`, `groundFrame`, `dungeon`). `layout` is the town layout's stamp
/// at the pixel (src/systems/layoutPins.js layoutStampOfPixel), kept on an anchor set inside a building when it is not the
/// classic one.
pub fn make_anchor(o: &Value, layout: Option<&str>) -> Value {
    let ctx = o.get("worldContext").filter(|v| !v.is_null()).and_then(Value::as_str).unwrap_or("Exterior");
    let (in_b, in_d) = (ctx == "Interior", ctx == "Dungeon");
    let or = |k: &str, d: Value| o.get(k).filter(|v| !v.is_null()).cloned().unwrap_or(d);
    let px = o.get("pixel").cloned().unwrap_or(Value::Null);
    let dungeon = match o.get("dungeon").filter(|d| in_d && crate::js::truthy(Some(d))) {
        Some(d) => {
            let mut w = json!({});
            if d.get("ins").is_some_and(instance_word_ok) {
                w["ins"] = d["ins"].clone();
            }
            w["whole"] = json!(d.get("whole") == Some(&Value::Bool(true)));
            w
        }
        None => Value::Null,
    };
    let local = o.get("local").filter(|l| crate::js::truthy(Some(l))).and_then(Value::as_array).cloned();
    let mut a = json!({
        "worldContext": ctx,
        "mode": if in_b { "interior" } else if in_d { "dungeon" } else { "world-exterior" },
        "pixel": { "x": px.get("x").cloned().unwrap_or(Value::Null), "y": px.get("y").cloned().unwrap_or(Value::Null) },
        "y": or("y", json!(0)), "terrainScale": pos(&or("terrainScale", Value::Null)), "groundFrame": pos(&or("groundFrame", Value::Null)),
        "local": local, "yaw": or("yaw", json!(0)), "pitch": or("pitch", json!(0)),
        "insideBuilding": in_b, "insideDungeon": in_d,
        "buildingKey": if in_b { or("buildingKey", json!(0)) } else { json!(0) },
        "interior": if in_b { or("interior", Value::Null) } else { Value::Null },
        "dungeon": dungeon,
    });
    // an option left out is `undefined`, which the save's JSON drops
    for k in ["nativeX", "nativeZ"] {
        if let Some(v) = o.get(k) {
            a[k] = v.clone();
        }
    }
    if in_b {
        if let Some(l) = layout.filter(|l| !l.is_empty() && *l != "classic") {
            a["layout"] = json!(l);
        }
    }
    a
}

/// `anchorContextOf(anchor)`: Nothing, Exterior, Interior or Dungeon.
pub fn anchor_context_of(anchor: &Value) -> String {
    if !crate::js::truthy(Some(anchor)) {
        return "Nothing".into();
    }
    if let Some(c) = anchor.get("worldContext").filter(|c| crate::js::truthy(Some(c))) {
        return crate::js::value_to_string(c);
    }
    match anchor.get("mode").and_then(Value::as_str) {
        Some("interior") => "Interior".into(),
        Some("dungeon") => "Dungeon".into(),
        _ => "Exterior".into(),
    }
}

fn same_pixel(a: &Value, h: &Value) -> bool {
    let g = |v: &Value, k: &str| v.get("pixel").and_then(|p| p.get(k)).cloned();
    crate::js::strict_eq(g(a, "x").as_ref(), g(h, "x").as_ref())
        && crate::js::strict_eq(g(a, "y").as_ref(), g(h, "y").as_ref())
}

/// `isSameInterior(anchor, here)`: the anchor's building (by key and pixel) or dungeon (by pixel) is where the
/// caster stands.
pub fn is_same_interior(anchor: &Value, here: &Value) -> bool {
    let t = |k: &str| crate::js::truthy(here.get(k));
    if !(t("insideBuilding") || t("insideDungeon")) || !crate::js::truthy(Some(anchor)) {
        return false;
    }
    let ctx = anchor_context_of(anchor);
    if t("insideBuilding") && ctx == "Interior" {
        let key = |v: &Value| v.get("buildingKey").filter(|k| !k.is_null()).cloned().unwrap_or(json!(0));
        return crate::js::strict_eq(Some(&key(anchor)), Some(&key(here))) && same_pixel(anchor, here);
    }
    t("insideDungeon") && ctx == "Dungeon" && same_pixel(anchor, here)
}

/// `teleportPlan(anchor, here)`: a recall within the same interior, or across contexts. None for no anchor.
pub fn teleport_plan(anchor: &Value, here: &Value) -> Option<Value> {
    if !crate::js::truthy(Some(anchor)) {
        return None;
    }
    let in_d = crate::js::truthy(here.get("insideDungeon"));
    if is_same_interior(anchor, here) {
        let or = |k: &str| anchor.get(k).filter(|v| !v.is_null()).cloned().unwrap_or(json!(0));
        let local = anchor.get("local").filter(|l| crate::js::truthy(Some(l))).and_then(Value::as_array).cloned();
        return Some(
            json!({ "kind": "same-interior", "local": local, "yaw": or("yaw"), "pitch": or("pitch"), "teleportedIntoDungeon": in_d }),
        );
    }
    let ctx = anchor_context_of(anchor);
    let arrive = match ctx.as_str() {
        "Dungeon" => "dungeon",
        "Interior" => "building",
        _ => "exterior",
    };
    let cache = if in_d {
        Value::Null
    } else if crate::js::truthy(here.get("insideBuilding")) {
        json!("building")
    } else {
        json!("exterior")
    };
    Some(json!({
        "kind": "cross", "cacheScene": cache, "dungeonExitImmediate": in_d, "arrive": arrive, "anchor": anchor,
        "teleportedIntoDungeon": ctx == "Dungeon",
    }))
}
