//! `src/systems/decor/decorDraft.js`: a decorating session's final differences, what they cost, and the bar's line.
//! Nothing here talks to the service.

use serde_json::{Map, Value};

use super::law::{decor_gold_move, mint_decor_id};
use super::val::{en_us, get, strict_eq, truthy};

/// The fields a piece is compared by, as the JS's `shapeOf` writes them.
fn shape_of(p: &Value) -> String {
    let f = |k: &str| match get(Some(p), k) {
        None | Some(Value::Null) => Value::Null,
        Some(v) => v.clone(),
    };
    let mut m = Map::new();
    for k in ["model", "flat", "item", "pos", "rot", "scale", "light"] {
        m.insert(k.into(), f(k));
    }
    m.insert("storage".into(), Value::Bool(truthy(get(Some(p), "storage"))));
    m.insert("paid".into(), get(Some(p), "paid").filter(|v| !v.is_null()).cloned().unwrap_or(Value::from(0)));
    m.insert("station".into(), f("station"));
    m.insert("name".into(), f("name"));
    serde_json::to_string(&Value::Object(m)).unwrap_or_default()
}

/// `mintDecorTxn(rand)`: a Confirm's id, two piece ids long.
pub fn mint_decor_txn(rand: &mut impl FnMut() -> f64) -> String {
    let a = mint_decor_id(rand);
    a + &mint_decor_id(rand)
}

/// A JS `Map` keyed by each piece's `id` (a truthy one): later pieces of an id replace earlier ones in place.
fn by_id(list: Option<&Value>) -> Vec<(&Value, &Value)> {
    let mut out: Vec<(&Value, &Value)> = Vec::new();
    for p in list.and_then(Value::as_array).into_iter().flatten() {
        let Some(id) = get(Some(p), "id").filter(|id| truthy(Some(id))) else { continue };
        match out.iter_mut().find(|(k, _)| same_key(k, id)) {
            Some(e) => e.1 = p,
            None => out.push((id, p)),
        }
    }
    out
}
/// A Map's SameValueZero for keys read off JSON: primitives by value, objects never.
fn same_key(a: &Value, b: &Value) -> bool {
    strict_eq(Some(a), Some(b))
}
fn find<'a>(map: &[(&Value, &'a Value)], id: &Value) -> Option<&'a Value> {
    map.iter().find(|(k, _)| same_key(k, id)).map(|(_, p)| *p)
}

/// `decorDelta(before, after)`'s answer: the pieces to write and the ids to drop.
#[derive(Debug, Clone, PartialEq)]
pub struct DecorDelta {
    pub put: Vec<Value>,
    pub drop: Vec<Value>,
}
/// `decorDelta(before, after)`: the final differences (a piece added and removed is neither; several edits its last).
pub fn decor_delta(before: Option<&Value>, after: Option<&Value>) -> DecorDelta {
    let was = by_id(before);
    let now = by_id(after);
    let drop = was.iter().filter(|(id, _)| find(&now, id).is_none()).map(|(id, _)| (*id).clone()).collect();
    let put = now
        .iter()
        .filter(|(id, p)| find(&was, id).is_none_or(|old| shape_of(old) != shape_of(p)))
        .map(|(_, p)| (*p).clone())
        .collect();
    DecorDelta { put, drop }
}

/// `decorDraftParts`' answer: the purse's net (`delta`, negative: it pays), what is spent and what comes back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DraftParts {
    pub delta: f64,
    pub pay: f64,
    pub back: f64,
}
/// `decorDraftParts(before, after)`: what the session costs, split.
pub fn decor_draft_parts(before: Option<&Value>, after: Option<&Value>) -> DraftParts {
    let was = by_id(before);
    let now = by_id(after);
    let mut out = DraftParts { delta: 0.0, pay: 0.0, back: 0.0 };
    let mut add = |d: f64| {
        out.delta += d;
        if d > 0.0 {
            out.back += d;
        } else if d < 0.0 {
            out.pay -= d;
        }
    };
    for (id, p) in &was {
        if find(&now, id).is_none() {
            add(decor_gold_move(Some(*p), None, get(Some(*p), "paid")).delta);
        }
    }
    for (id, p) in &now {
        let old = find(&was, id);
        if old.is_none_or(|o| shape_of(o) != shape_of(p)) {
            let ledger = match get(old, "paid") {
                None | Some(Value::Null) => Value::from(0),
                Some(v) => v.clone(),
            };
            add(decor_gold_move(old, Some(*p), Some(&ledger)).delta);
        }
    }
    out
}
/// `decorDraftGold(before, after)`: the session's net.
pub fn decor_draft_gold(before: Option<&Value>, after: Option<&Value>) -> f64 {
    decor_draft_parts(before, after).delta
}

/// `decorHallDraftText(parts)`: the bar's line in a guild hall.
pub fn decor_hall_draft_text(parts: Option<&DraftParts>) -> String {
    let pay = parts.map_or(0.0, |p| p.pay);
    let back = parts.map_or(0.0, |p| p.back);
    let t = |x: f64| x != 0.0 && !x.is_nan();
    if t(pay) && t(back) {
        return format!("{} gold to confirm, {} to the guild", en_us(pay), en_us(back));
    }
    if t(back) {
        return format!("{} gold to the guild", en_us(back));
    }
    decor_draft_text(-pay)
}
/// `decorDraftText(delta)`: the bar's line for that gold, before Confirm.
pub fn decor_draft_text(delta: f64) -> String {
    if delta == 0.0 || delta.is_nan() {
        return "nothing to pay".into();
    }
    let n = en_us(delta.abs());
    if delta < 0.0 {
        format!("{n} gold to confirm")
    } else {
        format!("{n} gold back on confirm")
    }
}
