//! What the world remembers of the house (`src/systems/legacy/influence.js`): a member's standing, the birth's share
//! of it, and the house's news its towns tell.

use super::jsv::{self, g, Obj, Value};
use super::leaf::house_word;
use super::tables::{LEGAL_REP_MAX, LEGAL_REP_MIN};
use serde_json::json;
use std::cmp::Ordering;

pub const STANDING_SHARE: f64 = 0.25;
pub const REGARD_SHARE: f64 = 0.5;
pub const FACTIONS_KEPT: usize = 40;
pub const REGARDS_KEPT: usize = 60;
pub const REGARD_FLOOR: f64 = 10.0;
pub const HOUSE_NEWS_DAYS: f64 = 7.0;
pub const NEWS_MAX: usize = 24;
pub const NEWS_KINDS: [&str; 4] = ["died", "rested", "wed", "born"];
const DAY_MIN: f64 = 1440.0;
const NAME_MAX: usize = 60;

/// `top(entries, n)`: the `n` furthest from nothing, ties by key.
fn top(mut e: Vec<(String, f64)>, n: usize) -> Vec<(String, f64)> {
    e.sort_by(|a, b| {
        let d = b.1.abs() - a.1.abs();
        if d > 0.0 {
            Ordering::Greater
        } else if d < 0.0 || jsv::str_lt(&a.0, &b.0) {
            Ordering::Less
        } else {
            Ordering::Greater
        }
    });
    e.truncate(n);
    e
}

fn obj_of(e: Vec<(String, f64)>) -> Value {
    let mut v = Value::Object(e.into_iter().map(|(k, x)| (k, jsv::num(x))).collect());
    jsv::js_order(&mut v);
    v
}

fn entries(v: Option<&Value>) -> Vec<(String, Value)> {
    match v {
        Some(Value::Object(m)) => m.iter().map(|(k, x)| (k.clone(), x.clone())).collect(),
        Some(Value::Array(a)) => a.iter().enumerate().map(|(i, x)| (i.to_string(), x.clone())).collect(),
        _ => Vec::new(),
    }
}

fn digits(k: &str, lo: usize, hi: usize) -> bool {
    (lo..=hi).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_digit())
}

/// `memberStanding(entity, regards, day)`: the standing the played character holds now. `entity.factionRep.dict` is
/// the faction store as an object of id to `{ rep }`; `regards` the Living World's relations as `(id, regard(id, day))`.
pub fn member_standing(entity: &Value, regards: Option<&[(String, f64)]>) -> Value {
    let mut legal = Obj::new();
    for (k, v) in entries(g(Some(entity), "legalRep")) {
        let n = jsv::n(Some(&v)).trunc();
        if n.is_finite() && n != 0.0 && digits(&k, 1, usize::MAX) {
            legal.insert(k, jsv::num(jsv::clamp(n, LEGAL_REP_MIN, LEGAL_REP_MAX)));
        }
    }
    let facs: Vec<(String, f64)> = match g(g(Some(entity), "factionRep"), "dict") {
        Some(Value::Object(m)) => m
            .iter()
            .map(|(id, f)| (id.clone(), jsv::n0(g(Some(f), "rep")).trunc()))
            .filter(|(_, r)| *r != 0.0)
            .collect(),
        _ => Vec::new(),
    };
    let regs: Vec<(String, f64)> = regards
        .unwrap_or(&[])
        .iter()
        .map(|(id, r)| (id.clone(), jsv::round(*r)))
        .filter(|(_, r)| r.abs() >= REGARD_FLOOR)
        .collect();
    let mut legal = Value::Object(legal);
    jsv::js_order(&mut legal);
    json!({ "legal": legal, "factions": obj_of(top(facs, FACTIONS_KEPT)), "regard": obj_of(top(regs, REGARDS_KEPT)) })
}

/// `readStanding(raw)`: a standing read back - the shape held, anything else dropped; null when there is none.
pub fn read_standing(raw: Option<&Value>) -> Value {
    if !jsv::objlike(raw) {
        return Value::Null;
    }
    let pick = |o: Option<&Value>, key_ok: &dyn Fn(&str) -> bool, lo: f64, hi: f64, n: usize| {
        let e: Vec<(String, f64)> = entries(o.filter(|v| jsv::objlike(Some(v))))
            .into_iter()
            .map(|(k, v)| (k, jsv::n(Some(&v)).trunc()))
            .filter(|(k, v)| key_ok(k) && v.is_finite() && *v != 0.0)
            .map(|(k, v)| (k, jsv::clamp(v, lo, hi)))
            .collect();
        obj_of(top(e, n))
    };
    json!({
        "legal": pick(g(raw, "legal"), &|k| digits(k, 1, 3), LEGAL_REP_MIN, LEGAL_REP_MAX, 200),
        "factions": pick(g(raw, "factions"), &|k| digits(k, 1, 6), -100.0, 100.0, FACTIONS_KEPT),
        "regard": pick(g(raw, "regard"), &|k| { let l = jsv::len(k); l > 0 && l <= 40 }, -100.0, 100.0, REGARDS_KEPT),
    })
}

/// `inheritStanding(entity, parent)`: STANDING_SHARE of what the parent held over the newborn's own start, added to
/// theirs (the faction store as `member_standing` reads it). Answers how many standings moved.
pub fn inherit_standing(entity: &mut Value, parent: Option<&Value>) -> usize {
    if !jsv::truthy(Some(entity)) || !jsv::truthy(parent) {
        return 0;
    }
    let mut n = 0;
    for (k, v) in entries(g(parent, "legal")) {
        let own = jsv::n0(g(g(Some(entity), "legalRep"), &k));
        let d = ((jsv::n(Some(&v)) - own) * STANDING_SHARE).trunc();
        if d == 0.0 || d.is_nan() {
            continue;
        }
        let rep = jsv::ensure(entity, "legalRep", json!({}));
        jsv::set(rep, &k, jsv::num(jsv::clamp(own + d, LEGAL_REP_MIN, LEGAL_REP_MAX)));
        n += 1;
    }
    for (id, v) in entries(g(parent, "factions")) {
        let key = jsv::num_str(jsv::n(Some(&json!(id))));
        let Some(f) = entity.get_mut("factionRep").and_then(|s| s.get_mut("dict")).and_then(|d| d.get_mut(&key)) else {
            continue;
        };
        if !jsv::truthy(Some(f)) {
            continue;
        }
        let d = ((jsv::n(Some(&v)) - jsv::n0(g(Some(f), "rep"))) * STANDING_SHARE).trunc();
        if d != 0.0 && !d.is_nan() {
            let rep = jsv::clamp(jsv::n(g(Some(f), "rep")) + d, -100.0, 100.0);
            jsv::set(f, "rep", jsv::num(rep));
            n += 1;
        }
    }
    if let Some(rep) = entity.get_mut("legalRep") {
        jsv::js_order(rep);
    }
    n
}

/// The relations' `inherit(id, amount)`.
pub type Inherit<'a> = dyn FnMut(&str, f64) + 'a;

/// `inheritRegards(relations, parent, day)`: REGARD_SHARE of each resident's regard of the parent, handed to
/// `inherit(id, amount)` (the relations' `inherit` at the day). Answers how many residents know the child now.
pub fn inherit_regards(inherit: Option<&mut Inherit>, parent: Option<&Value>) -> usize {
    let (Some(inherit), true) = (inherit, jsv::truthy(parent)) else { return 0 };
    let mut n = 0;
    for (id, r) in entries(g(parent, "regard")) {
        let d = (jsv::n(Some(&r)) * REGARD_SHARE).trunc();
        if d != 0.0 && !d.is_nan() {
            inherit(&id, d);
            n += 1;
        }
    }
    n
}

fn str_cmp(a: &str, b: &str) -> f64 {
    if jsv::str_lt(a, b) {
        -1.0
    } else if jsv::str_lt(b, a) {
        1.0
    } else {
        0.0
    }
}

fn m_or(n: &Value) -> f64 {
    match g(Some(n), "m") {
        None | Some(Value::Null) => -1.0,
        v => jsv::n(v),
    }
}

/// The news in one order: its minute, then its kind, its name, its town.
fn news_order(a: &Value, b: &Value) -> Ordering {
    let sk = |n: &Value, k: &str| jsv::s_raw(g(Some(n), k));
    let mut d = jsv::n(g(Some(a), "t")) - jsv::n(g(Some(b), "t"));
    if d == 0.0 || d.is_nan() {
        d = str_cmp(&sk(a, "k"), &sk(b, "k"));
    }
    if d == 0.0 {
        d = str_cmp(&sk(a, "who"), &sk(b, "who"));
    }
    if d == 0.0 {
        d = m_or(a) - m_or(b);
    }
    if d > 0.0 {
        Ordering::Greater
    } else if d < 0.0 {
        Ordering::Less
    } else {
        Ordering::Equal
    }
}

/// `newsKey(n)`: one piece of news as a reader's `heard` names it.
pub fn news_key(n: &Value) -> String {
    format!("{}|{}|{}", jsv::s_raw(g(Some(n), "k")), jsv::s_raw(g(Some(n), "t")), jsv::s_raw(g(Some(n), "who")))
}

fn same_news(a: &Value, b: &Value) -> bool {
    ["k", "who", "t"].iter().all(|k| jsv::strict_eq(g(Some(a), k), g(Some(b), k)))
}

fn keep_last(mut v: Vec<Value>, n: usize) -> Vec<Value> {
    let cut = v.len().saturating_sub(n);
    v.drain(..cut);
    v
}

/// `readNews(raw)`: the house's news read back - kinds known, names bounded, the newest NEWS_MAX.
pub fn read_news(raw: Option<&Value>) -> Vec<Value> {
    let mut out: Vec<Value> = jsv::arr(raw)
        .iter()
        .filter(|n| {
            jsv::truthy(Some(n))
                && jsv::str_of(g(Some(n), "k")).is_some_and(|k| NEWS_KINDS.contains(&k))
                && jsv::str_of(g(Some(n), "who")).is_some_and(|w| !w.is_empty())
                && jsv::n(g(Some(n), "t")).is_finite()
        })
        .map(|n| {
            let m = g(Some(n), "m");
            json!({
                "k": g(Some(n), "k"),
                "who": jsv::slice_units(jsv::str_of(g(Some(n), "who")).unwrap_or(""), NAME_MAX),
                "t": jsv::num(jsv::n(g(Some(n), "t"))),
                "m": if jsv::is_int(m) { json!(jsv::u(m)) } else { Value::Null },
            })
        })
        .collect();
    out.sort_by(news_order);
    keep_last(out, NEWS_MAX)
}

/// `noteNews(family, kind, who, t, mapId)`: something befell the house that its towns will talk of. Answers whether
/// it was new.
pub fn note_news(family: &mut Value, kind: &str, who: &str, t: f64, map_id: Option<&Value>) -> bool {
    if !jsv::truthy(Some(family)) || !NEWS_KINDS.contains(&kind) || who.is_empty() || !t.is_finite() {
        return false;
    }
    let n = json!({
        "k": kind,
        "who": jsv::slice_units(who, NAME_MAX),
        "t": jsv::num(t.floor()),
        "m": if jsv::is_int(map_id) { json!(jsv::u(map_id)) } else { Value::Null },
    });
    let list = jsv::ensure(family, "news", json!([]));
    let Some(list) = list.as_array_mut() else { return false };
    if list.iter().any(|x| same_news(x, &n)) {
        return false;
    }
    list.push(n);
    if list.len() > NEWS_MAX {
        let cut = list.len() - NEWS_MAX;
        list.drain(..cut);
    }
    true
}

/// `mergeNews(a, b)`: two copies' news as one - the union, the newest NEWS_MAX.
pub fn merge_news(a: Option<&Value>, b: Option<&Value>) -> Vec<Value> {
    let mut out = read_news(a);
    for n in read_news(b) {
        if !out.iter().any(|x| same_news(x, &n)) {
            out.push(n);
        }
    }
    out.sort_by(news_order);
    keep_last(out, NEWS_MAX)
}

/// `hearNews(family, reader, t)`: when the one played heard each piece of the house's news, on their own clock -
/// into `reader.heard`. Answers whether anything was heard.
pub fn hear_news(family: &Value, reader: &mut Value, t: f64) -> bool {
    if !jsv::truthy(Some(reader)) || !t.is_finite() {
        return false;
    }
    let was_v = g(Some(reader), "heard").filter(|v| jsv::objlike(Some(v))).cloned();
    let was: Vec<(String, Value)> = entries(was_v.as_ref());
    let get = |k: &str| was.iter().find(|(x, _)| x == k).map(|(_, v)| v);
    let mut heard = Obj::new();
    let mut fresh = false;
    for n in jsv::list(Some(family), "news") {
        let k = news_key(n);
        match get(&k) {
            Some(v) if jsv::is_fin(Some(v)) => {
                heard.insert(k, v.clone());
            }
            _ => {
                heard.insert(k, jsv::num(jsv::min(jsv::n(g(Some(n), "t")), t).floor()));
                fresh = true;
            }
        }
    }
    let dropped = was.iter().any(|(k, _)| !heard.contains_key(k));
    if fresh || dropped || !jsv::truthy(g(Some(reader), "heard")) {
        let mut h = Value::Object(heard);
        jsv::js_order(&mut h);
        jsv::set(reader, "heard", h);
    }
    fresh || dropped
}

/// `readHeard(raw)`: a reader's `heard` read back - news keys to minutes, at most NEWS_MAX of them - or null.
pub fn read_heard(raw: Option<&Value>) -> Value {
    let Some(Value::Object(m)) = raw else { return Value::Null };
    let e: Vec<(&String, &Value)> =
        m.iter().filter(|(k, v)| jsv::len(k) <= NAME_MAX + 40 && jsv::is_fin(Some(v))).collect();
    let e = &e[e.len().saturating_sub(NEWS_MAX)..];
    if e.is_empty() {
        return Value::Null;
    }
    let mut v = Value::Object(e.iter().map(|(k, v)| ((*k).clone(), jsv::num(jsv::n(Some(v)).floor()))).collect());
    jsv::js_order(&mut v);
    v
}

/// `mergeHeard(a, b)`: two copies' `heard` of one reader as one - each the earlier hearing - or null.
pub fn merge_heard(a: Option<&Value>, b: Option<&Value>) -> Value {
    let mut out = match read_heard(a) {
        Value::Object(m) => m,
        _ => Obj::new(),
    };
    if let Value::Object(m) = read_heard(b) {
        for (k, v) in m {
            let earlier = out.get(&k).is_none_or(|o| jsv::n(Some(&v)) < jsv::n(Some(o)));
            if earlier {
                out.insert(k, v);
            }
        }
    }
    if out.is_empty() {
        Value::Null
    } else {
        let mut v = Value::Object(out);
        jsv::js_order(&mut v);
        v
    }
}

/// `newsFor(family, mapId, t, heard)`: what a town says of the house at minute `t`.
pub fn news_for(family: &Value, map_id: &Value, t: f64, heard: Option<&Value>) -> Vec<Value> {
    let news = jsv::list(Some(family), "news");
    if news.is_empty() || !t.is_finite() {
        return Vec::new();
    }
    let here = jsv::u(Some(map_id));
    let seat_id = g(g(Some(family), "seat"), "mapId");
    let seat = !jsv::nullish(seat_id) && jsv::u(seat_id) == here;
    let at = |n: &Value| {
        let h = g(heard.filter(|h| jsv::truthy(Some(h))), &news_key(n));
        if jsv::is_fin(h) {
            jsv::n(h)
        } else {
            jsv::n(g(Some(n), "t"))
        }
    };
    let house = house_word(g(Some(family), "surname"));
    let mut out: Vec<(f64, Value)> = news
        .iter()
        .filter(|n| {
            let a = at(n);
            let m = g(Some(n), "m");
            a <= t && t - a < HOUSE_NEWS_DAYS * DAY_MIN && (seat || (!jsv::nullish(m) && jsv::n(m) == here as f64))
        })
        .map(|n| {
            let a = at(n);
            (
                a,
                json!({
                    "kind": g(Some(n), "k"),
                    "kin": true,
                    "who": g(Some(n), "who"),
                    "house": house,
                    "foe": "",
                    "place": "",
                    "t": jsv::num(a),
                    "seen": true,
                }),
            )
        })
        .collect();
    out.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal));
    out.into_iter().map(|x| x.1).collect()
}
