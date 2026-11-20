//! The word travels (`src/systems/livingWorld/carried.js`): what happens in one town is heard in the next. A party
//! come in from a town tells what its own town knew when it set out; a courier carries one hop further. Each deed of
//! the character known in a town moves the regard of its strangers by its repute (read, never stored).
//!
//! News items are the towns' own records (`src/systems/livingWorld/lines.js` reads them), so they stay JSON objects here.

use crate::lw_day_plan::DAY_MIN;
use crate::lw_trips::NEWS_DAYS;
use crate::regard::{ENEMY_AT, FRIEND_AT};
use crate::town_js::{order, text_order, u32_of};
use dfo_sheet::js::{max, min, number_to_string};
use dfo_sheet::jsval::JsNum;
use serde_json::{Map, Value};

/// A stranger's regard by repute stays short of a friend's and an enemy's.
pub const REPUTE_MAX: f64 = FRIEND_AT - 1.0;
pub const REPUTE_MIN: f64 = ENEMY_AT + 1.0;
/// Of a stranger's words to the character, the share that speaks of a deed they heard of.
pub const HEARD_SHARE: f64 = 0.5;

/// `REPUTE`: what a deed of the character known in a town moves a stranger's regard by.
pub fn repute(kind: &str) -> f64 {
    match kind {
        "saved" => 4.0,
        "helped" => 2.0,
        "routed" => 5.0,
        "slain" => -8.0,
        "robbed" => -5.0,
        _ => 0.0,
    }
}

/// JS truthiness of a JSON value (a missing one is `undefined`).
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// A JSON value as a template string writes it.
fn js_string(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => {
            a.iter().map(|x| if x.is_null() { String::new() } else { js_string(Some(x)) }).collect::<Vec<_>>().join(",")
        }
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

fn num(v: Option<&Value>) -> f64 {
    v.map_or(f64::NAN, |v| JsNum::from_value(v).num())
}

/// `carriedKey(item)`: a news item's name across towns.
pub fn carried_key(item: &Value) -> String {
    if let Some(k) = item.get("key").filter(|k| !k.is_null()) {
        return js_string(Some(k));
    }
    if truthy(item.get("id")) {
        return format!("trip:{}", js_string(item.get("id")));
    }
    format!("{}|{}|{}", js_string(item.get("kind")), js_string(item.get("who")), js_string(item.get("t")))
}

/// The town a visit came from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FromTown {
    pub map_id: Option<f64>,
    pub name: Option<String>,
}

/// A party come in at `in_t` from the town it left at `out_t0`, with that town's news of the road then; a courier's
/// `relay` the visits its own town had.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Visit {
    pub from: Option<FromTown>,
    pub in_t: f64,
    pub out_t0: f64,
    pub courier: bool,
    pub news: Vec<Value>,
    pub relay: Vec<Visit>,
}

fn with(it: &Value, key: &str, from: &str, t: f64) -> Value {
    let mut m = it.as_object().cloned().unwrap_or_else(Map::new);
    m.insert("key".into(), Value::String(key.into()));
    m.insert("from".into(), Value::String(from.into()));
    m.insert("t".into(), serde_json::Number::from_f64(t).map_or(Value::Null, Value::Number));
    Value::Object(m)
}

fn from_or(it: &Value, w: &Visit) -> String {
    if truthy(it.get("from")) {
        js_string(it.get("from"))
    } else {
        w.from.as_ref().and_then(|f| f.name.clone()).unwrap_or_default()
    }
}

/// `carriedNews(visits, t, { own, deedsAt, here })`: the word carried in at minute `t`, newest first, each item with
/// its `key`, `carried`, `from` and `t` (the minute it came in).
pub fn carried_news(
    visits: &[Visit],
    t: f64,
    own: &[Value],
    deeds_at: &dyn Fn(Option<&FromTown>, f64) -> Vec<Value>,
    here: Option<f64>,
) -> Vec<Value> {
    let own_keys: Vec<String> = own.iter().map(carried_key).collect();
    let told_at = |w: &Visit| -> Vec<Value> {
        w.news
            .iter()
            .cloned()
            .chain(deeds_at(w.from.as_ref(), w.out_t0))
            .filter(|it| num(it.get("t")) <= w.out_t0)
            .collect()
    };
    let mut best: Vec<(String, Value, f64)> = Vec::new();
    for v in visits {
        if !(v.in_t <= t && t - v.in_t < NEWS_DAYS * DAY_MIN) {
            continue;
        }
        let mut items = told_at(v);
        if v.courier {
            for r in &v.relay {
                if !(r.in_t <= v.out_t0 && v.out_t0 - r.in_t < NEWS_DAYS * DAY_MIN) {
                    continue;
                }
                if here.is_some() && r.from.as_ref().and_then(|f| f.map_id) == here {
                    continue;
                }
                for it in told_at(r) {
                    let key = carried_key(&it);
                    let from = from_or(&it, r);
                    items.push(with(&it, &key, &from, r.in_t));
                }
            }
        }
        for it in items {
            let key = carried_key(&it);
            let had = best.iter().position(|(k, _, _)| *k == key);
            if own_keys.contains(&key) || had.is_some_and(|i| best[i].2 <= v.in_t) {
                continue;
            }
            let from = from_or(&it, v);
            let mut item = with(&it, &key, &from, v.in_t);
            if let Some(m) = item.as_object_mut() {
                m.insert("carried".into(), Value::Bool(true));
            }
            match had {
                Some(i) => best[i] = (key, item, v.in_t),
                None => best.push((key, item, v.in_t)),
            }
        }
    }
    dfo_js::sort_by(&mut best, |a, b| {
        ({
            let d = b.2 - a.2;
            if d != 0.0 && !d.is_nan() {
                order(d)
            } else {
                text_order(&a.0, &b.0)
            }
        }) as i8 as f64
    });
    best.into_iter().map(|(_, v, _)| v).collect()
}

/// `reputeKind(item)`: the repute's kind of a news item (a deed of the character's), or none.
pub fn repute_kind(item: &Value) -> Option<&'static str> {
    if item.is_null() || truthy(item.get("kin")) {
        return None;
    }
    match item.get("kind").and_then(Value::as_str) {
        Some("home") => Some("saved"),
        Some("routed") => Some("routed"),
        Some("held") => Some("robbed"),
        Some("slain") => truthy(item.get("seen")).then_some("slain"),
        _ => truthy(item.get("helped")).then_some("helped"),
    }
}

/// `reputeOf(items)`: a town's repute of the character (the stranger's regard), and the deeds, newest first.
pub fn repute_of(items: &[Value]) -> (f64, Vec<Value>) {
    let mut sum = 0.0;
    let mut deeds = Vec::new();
    for it in items {
        if let Some(k) = repute_kind(it) {
            sum += repute(k);
            deeds.push(it.clone());
        }
    }
    dfo_js::sort_by(&mut deeds, |a, b| (order(num(b.get("t")) - num(a.get("t")))) as i8 as f64);
    (max(REPUTE_MIN, min(REPUTE_MAX, sum)), deeds)
}

/// `regardWithRepute(known, own, repute)`.
pub fn regard_with_repute(known: bool, own: f64, repute: f64) -> f64 {
    if known {
        own
    } else {
        repute
    }
}

/// `heardOf(deeds, seed)`: the deed a stranger who has heard speaks of, by their seed.
pub fn heard_of(deeds: &[Value], seed: f64) -> Option<&Value> {
    let s = u32_of(seed);
    if deeds.is_empty() || f64::from(s % 1000) / 1000.0 >= HEARD_SHARE {
        return None;
    }
    deeds.get((s / 1000) as usize % deeds.len())
}
