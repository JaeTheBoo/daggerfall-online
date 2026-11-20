//! A carried item as the JS holds it: a JSON object whose fields the rules read and write in place. The pack, a
//! wagon's load and a dragon's saddlebags are lists of these; the item crate owns the whole item, these rules touch
//! only the fields they name.

use dfo_travel::js;
use dfo_travel::survival::CarriedItem;
use serde_json::{Map, Value};

/// One carried item: a JSON object (anything else has no fields).
pub type Item = Value;

/// A field's number, when it is a finite number.
pub fn num(item: &Item, key: &str) -> Option<f64> {
    item.get(key).and_then(Value::as_f64).filter(|x| x.is_finite())
}
/// A field's number, when it is a whole one (`Number.isInteger`).
pub fn int(item: &Item, key: &str) -> Option<f64> {
    num(item, key).filter(|&x| js::is_integer(x))
}
/// `item?.templateIndex === t`.
pub fn is_template(item: &Item, t: f64) -> bool {
    item.get("templateIndex").and_then(Value::as_f64) == Some(t)
}
/// A field as JS truthiness reads it.
pub fn truthy(item: &Item, key: &str) -> bool {
    match item.get(key) {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}
/// A number as JSON.stringify writes it: a whole number as an integer (so `720` reads back equal to the JS's), others
/// as a double; NaN and the infinities as `null`.
pub fn jnum(x: f64) -> Value {
    if js::is_safe_integer(x) {
        Value::from(x as i64)
    } else {
        serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
    }
}
/// Sets a field (the item made an object first if it was none).
pub fn set(item: &mut Item, key: &str, v: Value) {
    if !item.is_object() {
        *item = Value::Object(Map::new());
    }
    if let Some(m) = item.as_object_mut() {
        m.insert(key.into(), v);
    }
}
/// Drops a field (`delete item[key]`), keeping the others in their order.
pub fn del(item: &mut Item, key: &str) {
    if let Some(m) = item.as_object_mut() {
        m.shift_remove(key);
    }
}
/// `it.stackCount ?? 1`, for a stack that is a number.
///
/// shortcut: a stackCount that is not a number reads as 1 (the JS would concatenate a string); upgrade if the item law
/// ever lets one through.
pub fn stack(item: &Item) -> f64 {
    match item.get("stackCount") {
        None | Some(Value::Null) => 1.0,
        Some(v) => v.as_f64().unwrap_or(1.0),
    }
}
/// One of a stack spent: a stack one less, a last one taken out of `list` (src/systems/steedCare.js spend, the kit's own).
pub fn spend(list: &mut Vec<Item>, i: usize) {
    if i >= list.len() {
        return;
    }
    let n = stack(&list[i]);
    if n > 1.0 {
        set(&mut list[i], "stackCount", jnum(n - 1.0));
    } else {
        list.remove(i);
    }
}

/// The item as the travel crate's wagon rules read it.
pub fn carried(item: &Item) -> CarriedItem {
    let s = |k: &str| item.get(k).and_then(Value::as_str).map(String::from);
    CarriedItem {
        template_index: item
            .get("templateIndex")
            .and_then(Value::as_f64)
            .filter(|x| js::is_integer(*x))
            .map_or(-1, |x| x as i64),
        group: s("group"),
        name: s("name"),
        value: num(item, "value"),
        wagon_kind: s("wagonKind"),
        current_condition: num(item, "currentCondition"),
        max_condition: num(item, "maxCondition"),
        ..CarriedItem::default()
    }
}
/// Writes back what the wagon rules change: its condition.
pub fn put_back(item: &mut Item, c: &CarriedItem) {
    if let Some(m) = c.max_condition {
        set(item, "maxCondition", jnum(m));
    }
    if let Some(n) = c.current_condition {
        set(item, "currentCondition", jnum(n));
    }
}
/// Runs a travel-crate wagon rule on the item in place.
pub fn on_carried<T>(item: &mut Item, f: impl FnOnce(&mut CarriedItem) -> T) -> T {
    let mut c = carried(item);
    let before = c.clone();
    let out = f(&mut c);
    if c != before {
        put_back(item, &c);
    }
    out
}
