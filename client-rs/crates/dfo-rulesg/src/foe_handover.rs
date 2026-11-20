//! A foes frame split for handover (`// src/world/foeHandover.js`): the records a leaving owner hands on, in frames
//! under the relay's FOES_FRAME_MAX, each carrying the tags of its own records alone. An enemy's inventory is never
//! split across frames; a record too big for any frame stays with its owner.

use serde_json::{Map, Value};

use dfo_items::js::{stringify, truthy};
use dfo_wire::relay::limits::FOES_FRAME_MAX;

/// SameValueZero between two record ids, as a JS Set compares them.
fn same_id(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

fn arr<'a>(frame: &'a Value, key: &str) -> &'a [Value] {
    frame.get(key).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// One frame of `records` numbered `n`: `{ n, k, full: 0, f }` and the frame's tags kept for these records.
fn make(frame: &Value, records: &[&Value], n: f64) -> Value {
    let ids: Vec<&Value> = records.iter().filter_map(|r| r.get("i")).collect();
    // A record with no `i` puts `undefined` in the JS Set, which a tag with no first element then matches.
    let no_id = records.iter().any(|r| r.get("i").is_none());
    let has = |id: &Value| ids.iter().any(|i| same_id(i, id));
    let mut data = Map::new();
    data.insert("n".into(), dfo_items::js::number(n));
    if let Some(k) = frame.get("k") {
        data.insert("k".into(), k.clone());
    }
    data.insert("full".into(), 0.into());
    data.insert("f".into(), Value::Array(records.iter().map(|r| (*r).clone()).collect()));
    for key in ["st", "qf", "rz", "cz"] {
        let tags: Vec<Value> = arr(frame, key).iter().filter(|r| r.get(0).map_or(no_id, &has)).cloned().collect();
        if !tags.is_empty() {
            data.insert(key.into(), Value::Array(tags));
        }
    }
    for key in ["dz", "al", "cw"] {
        let tags: Vec<Value> = arr(frame, key).iter().filter(|id| has(id)).cloned().collect();
        if !tags.is_empty() {
            data.insert(key.into(), Value::Array(tags));
        }
    }
    // Companion names are parallel to cp, so the pair is projected together.
    let names = arr(frame, "cn");
    let pairs: Vec<(Value, Value)> = arr(frame, "cp")
        .iter()
        .enumerate()
        .map(|(i, id)| (id.clone(), names.get(i).filter(|v| !v.is_null()).cloned().unwrap_or_else(|| "".into())))
        .filter(|(id, _)| has(id))
        .collect();
    if !pairs.is_empty() {
        data.insert("cp".into(), pairs.iter().map(|p| p.0.clone()).collect());
        data.insert("cn".into(), pairs.into_iter().map(|p| p.1).collect());
    }
    Value::Object(data)
}

fn fits(data: &Value) -> bool {
    let mut whole = Map::new();
    whole.insert("t".into(), "foes".into());
    whole.insert("data".into(), data.clone());
    dfo_js::utf16_len(&stringify(&Value::Object(whole))) <= FOES_FRAME_MAX as usize
}

/// The handover frames of `frame` (`foeHandoverFrames`); `next_sequence` numbers each new frame. A record with no
/// `e` or no `it` is not handed on.
pub fn foe_handover_frames(frame: Option<&Value>, mut next_sequence: impl FnMut() -> f64) -> Vec<Value> {
    let Some(frame) = frame.filter(|f| truthy(Some(f))) else { return Vec::new() };
    let mut frames = Vec::new();
    let mut batch: Vec<&Value> = Vec::new();
    let mut n = next_sequence();
    for record in arr(frame, "f") {
        if !truthy(record.get("e")) || record.get("it").is_none() {
            continue;
        }
        if !fits(&make(frame, &[record], n)) {
            continue; // an unreadable or oversized foe stays with its original owner
        }
        let mut with = batch.clone();
        with.push(record);
        if !batch.is_empty() && !fits(&make(frame, &with, n)) {
            frames.push(make(frame, &batch, n));
            batch.clear();
            n = next_sequence();
        }
        batch.push(record);
    }
    if !batch.is_empty() {
        frames.push(make(frame, &batch, n));
    }
    frames
}
