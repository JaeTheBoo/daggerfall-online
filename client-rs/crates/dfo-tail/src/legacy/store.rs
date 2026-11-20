//! Where a family lives and the birth's handoff (`src/systems/legacy/store.js`): the store's record, the merge of two
//! copies' world facts, and the birth left in the tab's storage for the boot. Storage is the caller's (`Storage`); a
//! storage that refuses reads as none and writes as false, as the JS shields every call.

use super::family::{lean_record, name_at_seat, name_house, read_family, LookLaw};
use super::influence::{merge_heard, merge_news};
use super::jsv::{self, g, Value};
use super::revived::take_revived;
use serde_json::json;

pub const FAMILY_KEY_PREFIX: &str = "dagger.legacy.family.";
pub const BIRTH_KEY: &str = "dagger.legacy.birth";
/// A birth's handoff older than this is stale.
pub const BIRTH_MAX_AGE_MS: f64 = 10.0 * 60.0 * 1000.0;

/// A Web Storage (`appStorage` / `tabStorage`): each call may refuse (`Err`), as storage throws under some privacy modes.
/// The JS learns nothing from the throw but that it threw, so neither does the `Err`.
#[allow(clippy::result_unit_err)]
pub trait Storage {
    fn get_item(&self, key: &str) -> Result<Option<String>, ()>;
    fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()>;
    fn remove_item(&mut self, key: &str) -> Result<(), ()>;
    /// Every key, in the storage's order.
    fn keys(&self) -> Result<Vec<String>, ()>;
}

/// `JSON.stringify(v)` of a record (its keys in the JS order).
pub fn stringify(v: &Value) -> String {
    let mut v = v.clone();
    jsv::js_order(&mut v);
    serde_json::to_string(&v).unwrap_or_default()
}

fn key_of(id: &str) -> String {
    format!("{FAMILY_KEY_PREFIX}{id}")
}

/// `loadFamily(storage, id)`: the stored family, read and shaped, or null.
pub fn load_family(storage: &dyn Storage, id: &str, look_law: LookLaw) -> Value {
    if id.is_empty() {
        return Value::Null;
    }
    let Ok(text) = storage.get_item(&key_of(id)) else { return Value::Null };
    match serde_json::from_str::<Value>(text.as_deref().unwrap_or("null")) {
        Ok(v) => read_family(Some(&v), look_law),
        Err(_) => Value::Null,
    }
}

/// `storeFamily(storage, family, base)`: a family written, never losing a fact the store holds. `base` the store's
/// rev the copy was made from (`seenRevOf`), or none. Answers the rev written (the copy's new `seen` rev), or none
/// when the storage refused.
pub fn store_family(
    storage: &mut dyn Storage,
    family: &mut Value,
    base: Option<f64>,
    look_law: LookLaw,
) -> Option<f64> {
    let id = jsv::str_of(g(Some(family), "id")).filter(|s| !s.is_empty())?.to_string();
    let was = load_family(storage, &id, look_law);
    if !was.is_null() {
        let was_rev = jsv::n(g(Some(&was), "rev"));
        let rev = jsv::n(g(Some(family), "rev"));
        let stale = match base {
            Some(b) => was_rev != b,
            None => was_rev >= rev,
        };
        if stale {
            merge_facts(family, &was);
            jsv::set(family, "rev", jsv::num(jsv::max(was_rev, rev) + 1.0));
        }
    }
    lean_record(family);
    storage.set_item(&key_of(&id), &stringify(family)).ok()?;
    Some(jsv::n(g(Some(family), "rev")))
}

/// What a member's own save writes of them, kept as a whole from the copy that saved that member last.
pub const MEMBER_SAVE_FIELDS: [&str; 18] = [
    "given",
    "surname",
    "gender",
    "race",
    "raceId",
    "face",
    "careerIndex",
    "className",
    "career",
    "groups",
    "level",
    "stats",
    "skills",
    "leveling",
    "standing",
    "look",
    "parked",
    "deedsTaken",
];

fn nn(v: Option<&Value>) -> Value {
    v.filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null)
}

fn sorted_ids(v: Option<&Value>) -> Vec<f64> {
    let mut a: Vec<f64> = jsv::arr(v).iter().map(|x| jsv::n(Some(x))).collect();
    a.sort_by(|x, y| (x - y).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
    a
}

/// `samePerson(p, o)`: whether two copies' persons of one id are one person.
pub fn same_person(p: Option<&Value>, o: Option<&Value>) -> bool {
    let (Some(p), Some(o)) = (p.filter(|x| jsv::truthy(Some(x))), o.filter(|x| jsv::truthy(Some(x)))) else {
        return false;
    };
    let (pp, oo) = (Some(p), Some(o));
    if jsv::kind(p) != jsv::kind(o) {
        return false;
    }
    let eq = |a: Option<&Value>, b: Option<&Value>| jsv::strict_eq(Some(&nn(a)), Some(&nn(b)));
    if !eq(g(pp, "residentId"), g(oo, "residentId")) || !eq(g(g(pp, "realm"), "sid"), g(g(oo, "realm"), "sid")) {
        return false;
    }
    if !eq(g(g(pp, "union"), "sid"), g(g(oo, "union"), "sid"))
        || !eq(g(g(pp, "union"), "key"), g(g(oo, "union"), "key"))
    {
        return false;
    }
    if jsv::n0(g(pp, "born")) != jsv::n0(g(oo, "born")) {
        return false;
    }
    let (a, b) = (sorted_ids(g(pp, "parents")), sorted_ids(g(oo, "parents")));
    a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| x == y)
}

fn kin_key(p: &Value) -> Option<String> {
    let u = g(Some(p), "union");
    (jsv::str_of(g(Some(p), "kind")) == Some("union") && jsv::truthy(u))
        .then(|| format!("{}|{}", jsv::s_raw(g(u, "sid")), jsv::s_raw(g(u, "key"))))
}

type Moves = Vec<(Value, Value)>;

fn moved_get<'a>(m: &'a Moves, id: &Value) -> Option<&'a Value> {
    m.iter().find(|(k, _)| jsv::strict_eq(Some(k), Some(id))).map(|(_, v)| v)
}

fn moved_set(m: &mut Moves, k: Value, v: Value) {
    match m.iter_mut().find(|(x, _)| jsv::strict_eq(Some(x), Some(&k))) {
        Some(slot) => slot.1 = v,
        None => m.push((k, v)),
    }
}

/// `rekeyClashes(mine, other)`: `mine`'s persons that `other` holds as others under their ids, given ids of their own
/// past both counters, every link moved with them. Answers the ids moved, old to new.
pub fn rekey_clashes(mine: &mut Value, other: &Value) -> Vec<(Value, Value)> {
    let theirs = jsv::list(Some(other), "people");
    let mut their_kin: Vec<(String, Value)> = Vec::new();
    for o in theirs {
        if let Some(k) = kin_key(o) {
            let id = g(Some(o), "id").cloned().unwrap_or(Value::Null);
            match their_kin.iter_mut().find(|(x, _)| *x == k) {
                Some(slot) => slot.1 = id,
                None => their_kin.push((k, id)),
            }
        }
    }
    let kin_of = |k: &str| their_kin.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone());
    let people = jsv::list(Some(mine), "people").to_vec();
    let twin: Vec<&Value> = people
        .iter()
        .filter(|p| kin_key(p).and_then(|k| kin_of(&k)).is_some_and(|t| !jsv::strict_eq(Some(&t), g(Some(p), "id"))))
        .collect();
    let twin_ids: Vec<Option<&Value>> = twin.iter().map(|p| g(Some(p), "id")).collect();
    let clash: Vec<&Value> = people
        .iter()
        .filter(|p| {
            let id = g(Some(p), "id");
            !twin_ids.iter().any(|t| jsv::strict_eq(*t, id))
                && jsv::last_ix(theirs, id).is_some_and(|i| !same_person(Some(p), Some(&theirs[i])))
        })
        .collect();
    let mut moved: Moves = Vec::new();
    if clash.is_empty() && twin.is_empty() {
        return moved;
    }
    let mut next = jsv::max(jsv::i(g(Some(mine), "nextId")) as f64, jsv::i(g(Some(other), "nextId")) as f64);
    for p in people.iter().chain(theirs) {
        next = jsv::max(next, jsv::n(g(Some(p), "id")) + 1.0);
    }
    for p in &twin {
        let to = kin_key(p).and_then(|k| kin_of(&k)).unwrap_or(Value::Null);
        moved_set(&mut moved, g(Some(p), "id").cloned().unwrap_or(Value::Null), to);
    }
    for p in &clash {
        moved_set(&mut moved, g(Some(p), "id").cloned().unwrap_or(Value::Null), jsv::num(next));
        next += 1.0;
    }
    let to = |id: Option<&Value>| -> Value {
        let id = id.cloned().unwrap_or(Value::Null);
        moved_get(&moved, &id).cloned().unwrap_or(id)
    };
    if let Some(Value::Array(ps)) = mine.get_mut("people") {
        for p in ps.iter_mut() {
            let id = to(g(Some(p), "id"));
            jsv::set(p, "id", id);
            for k in ["parents", "children"] {
                let l: Vec<Value> = jsv::list(Some(p), k).iter().map(|x| to(Some(x))).collect();
                jsv::set(p, k, Value::Array(l));
            }
            if !jsv::nullish(g(Some(p), "spouse")) {
                let s = to(g(Some(p), "spouse"));
                jsv::set(p, "spouse", s);
            }
        }
    }
    let cur = to(g(Some(mine), "currentId"));
    jsv::set(mine, "currentId", cur);
    if jsv::truthy(g(Some(mine), "pending")) {
        let f = to(g(g(Some(mine), "pending"), "fallenId"));
        jsv::set(&mut mine["pending"], "fallenId", f);
    }
    if let Some(Value::Array(rows)) = mine.get_mut("remains") {
        for r in rows.iter_mut() {
            let of = g(Some(r), "of").cloned();
            if jsv::is_int(of.as_ref()) && of.as_ref().and_then(|o| moved_get(&moved, o)).is_some() {
                let n = to(of.as_ref());
                jsv::set(r, "id", json!(format!("r{}", jsv::s_raw(Some(&n)))));
                jsv::set(r, "of", n);
            }
            if jsv::is_int(g(Some(r), "by")) {
                let b = to(g(Some(r), "by"));
                jsv::set(r, "by", b);
            }
        }
    }
    if let Some(Value::Array(hs)) = mine.get_mut("houses") {
        for h in hs.iter_mut() {
            for k in ["by", "from"] {
                if jsv::is_int(g(Some(h), k)) {
                    let v = to(g(Some(h), k));
                    jsv::set(h, k, v);
                }
            }
        }
    }
    jsv::set(mine, "nextId", jsv::num(next));
    moved
}

fn same_house_row(x: &Value, h: &Value) -> bool {
    jsv::i(g(Some(x), "mapId")) == jsv::i(g(Some(h), "mapId"))
        && jsv::i(g(Some(x), "buildingKey")) == jsv::i(g(Some(h), "buildingKey"))
}

/// `mergeFacts(mine, other)`: the world's facts of `other` (the store's copy) taken into `mine`, in place - facts only
/// ever added.
pub fn merge_facts(mine: &mut Value, other: &Value) {
    if !jsv::truthy(Some(mine))
        || !jsv::truthy(Some(other))
        || !jsv::strict_eq(g(Some(mine), "id"), g(Some(other), "id"))
    {
        return;
    }
    rekey_clashes(mine, other);
    let knew: Vec<(Value, bool)> = jsv::list(Some(mine), "people")
        .iter()
        .map(|p| (g(Some(p), "id").cloned().unwrap_or(Value::Null), jsv::truthy(g(Some(p), "died"))))
        .collect();
    let others = jsv::list(Some(other), "people");
    for o in others {
        let oid = g(Some(o), "id");
        let Some(ix) = jsv::person_ix(mine, oid) else {
            if let Some(a) = mine["people"].as_array_mut() {
                a.push(o.clone());
            }
            continue;
        };
        let p = jsv::person_mut(mine, ix);
        let op = Some(o);
        if !jsv::truthy(g(Some(p), "died")) && jsv::truthy(g(op, "died")) {
            jsv::set(p, "died", g(op, "died").cloned().unwrap_or(Value::Null));
        }
        if jsv::nullish(g(Some(p), "retired")) && !jsv::nullish(g(op, "retired")) {
            jsv::set(p, "retired", g(op, "retired").cloned().unwrap_or(Value::Null));
        }
        for k in ["toll", "lived"] {
            let v = jsv::max(jsv::i(g(Some(p), k)) as f64, jsv::i(g(op, k)) as f64);
            jsv::set(p, k, jsv::num(v));
        }
        if !jsv::truthy(g(Some(p), "characterId")) && jsv::truthy(g(op, "characterId")) {
            jsv::set(p, "characterId", g(op, "characterId").cloned().unwrap_or(Value::Null));
        }
        if jsv::n0(g(op, "savedAt")) > jsv::n0(g(Some(p), "savedAt")) {
            for k in MEMBER_SAVE_FIELDS {
                match g(op, k) {
                    None => jsv::del(p, k),
                    Some(v) => jsv::set(p, k, v.clone()),
                }
            }
            jsv::set(p, "savedAt", g(op, "savedAt").cloned().unwrap_or(Value::Null));
        }
        if !jsv::truthy(g(Some(p), "standing")) && jsv::truthy(g(op, "standing")) {
            jsv::set(p, "standing", g(op, "standing").cloned().unwrap_or(Value::Null));
        }
        if jsv::truthy(g(Some(p), "died")) {
            jsv::del(p, "heard");
        } else if jsv::truthy(g(Some(p), "heard")) || jsv::truthy(g(op, "heard")) {
            match merge_heard(g(Some(p), "heard"), g(op, "heard")) {
                Value::Null => jsv::del(p, "heard"),
                h => jsv::set(p, "heard", h),
            }
        }
        if jsv::nullish(g(Some(p), "childDay"))
            && !jsv::nullish(g(op, "childDay"))
            && jsv::strict_eq(g(Some(p), "spouse"), g(op, "spouse"))
        {
            jsv::set(p, "childDay", g(op, "childDay").cloned().unwrap_or(Value::Null));
        }
        for c in jsv::list(op, "children") {
            if let Some(Value::Array(kids)) = p.get_mut("children") {
                if !jsv::has(kids, Some(c)) {
                    kids.push(c.clone());
                }
            }
        }
    }
    for o in others {
        let Some(ix) = jsv::last_ix(jsv::list(Some(mine), "people"), g(Some(o), "id")) else { continue };
        let ospouse = g(Some(o), "spouse");
        let p = &mine["people"][ix];
        if jsv::nullish(ospouse) || jsv::strict_eq(g(Some(p), "spouse"), ospouse) {
            continue;
        }
        let ps = g(Some(p), "spouse");
        let mine_dead = !jsv::nullish(ps)
            && jsv::last_ix(jsv::list(Some(mine), "people"), ps)
                .is_some_and(|s| jsv::truthy(g(Some(&mine["people"][s]), "died")));
        if !jsv::nullish(ps) && !(mine_dead && jsv::n0(g(Some(o), "wedAt")) > jsv::n0(g(Some(p), "wedAt"))) {
            continue;
        }
        let wed = [g(Some(o), "wedAt"), g(Some(p), "wedAt")].into_iter().find(|v| !jsv::nullish(*v)).flatten().cloned();
        let p = jsv::person_mut(mine, ix);
        jsv::set(p, "spouse", ospouse.cloned().unwrap_or(Value::Null));
        jsv::set(p, "wedAt", wed.unwrap_or(Value::Null));
        jsv::set(p, "childDay", nn(g(Some(o), "childDay")));
    }
    for r in jsv::list(Some(other), "remains") {
        let rows = jsv::ensure(mine, "remains", json!([]));
        if let Some(a) = rows.as_array_mut() {
            if !a.iter().any(|x| jsv::strict_eq(g(Some(x), "id"), g(Some(r), "id"))) {
                a.push(r.clone());
            }
        }
    }
    for h in jsv::list(Some(other), "houses") {
        let rows = jsv::ensure(mine, "houses", json!([]));
        if let Some(a) = rows.as_array_mut() {
            if !a.iter().any(|x| same_house_row(x, h)) {
                a.push(h.clone());
            }
        }
    }
    let op = g(Some(other), "pending");
    if !jsv::truthy(g(Some(mine), "pending")) && jsv::truthy(op) {
        let fid = g(op, "fallenId");
        let heard_not = knew.iter().rev().find(|(k, _)| jsv::strict_eq(Some(k), fid)).is_some_and(|(_, d)| !d);
        if heard_not {
            jsv::set(mine, "pending", op.cloned().unwrap_or(Value::Null));
        }
    }
    let os = g(Some(other), "seat");
    if jsv::truthy(os) {
        let ms = g(Some(mine), "seat");
        if !jsv::truthy(ms) || jsv::n0(g(os, "at")) > jsv::n0(g(ms, "at")) {
            jsv::set(mine, "seat", os.cloned().unwrap_or(Value::Null));
        }
    }
    let a = jsv::trim(&jsv::s(g(Some(mine), "surname"))).to_string();
    let name = if a.is_empty() { jsv::trim(&jsv::s(g(Some(other), "surname"))).to_string() } else { a };
    if !name.is_empty() {
        name_house(mine, &name);
    }
    name_at_seat(mine);
    if !jsv::truthy(g(Some(mine), "home")) && jsv::truthy(g(Some(other), "home")) {
        jsv::set(mine, "home", g(Some(other), "home").cloned().unwrap_or(Value::Null));
    }
    let news = merge_news(g(Some(mine), "news"), g(Some(other), "news"));
    jsv::set(mine, "news", Value::Array(news));
    let mut next = jsv::max(jsv::i(g(Some(mine), "nextId")) as f64, jsv::i(g(Some(other), "nextId")) as f64);
    for p in jsv::list(Some(mine), "people") {
        next = jsv::max(next, jsv::n(g(Some(p), "id")) + 1.0);
    }
    jsv::set(mine, "nextId", jsv::num(next));
    take_revived(mine, Some(other));
}

/// `listFamilies(storage)`: every stored family, newest founded first.
pub fn list_families(storage: &dyn Storage, look_law: LookLaw) -> Vec<Value> {
    let mut out = Vec::new();
    if let Ok(keys) = storage.keys() {
        for k in keys {
            if let Some(id) = k.strip_prefix(FAMILY_KEY_PREFIX) {
                let f = load_family(storage, id, look_law);
                if !f.is_null() {
                    out.push(f);
                }
            }
        }
    }
    out.sort_by(|a, b| {
        let d = jsv::n(g(Some(b), "founded")) - jsv::n(g(Some(a), "founded"));
        if d > 0.0 {
            std::cmp::Ordering::Greater
        } else if d < 0.0 || jsv::str_lt(&jsv::s_raw(g(Some(a), "id")), &jsv::s_raw(g(Some(b), "id"))) {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        }
    });
    out
}

/// `leaveBirth(tab, birth, now)`: a birth left for the boot, stamped. Answers whether it was written.
pub fn leave_birth(tab: &mut dyn Storage, birth: &Value, now: f64) -> bool {
    let mut b = json!({ "v": 1 });
    if let Some(m) = birth.as_object() {
        for (k, v) in m {
            jsv::set(&mut b, k, v.clone());
        }
    }
    jsv::set(&mut b, "at", jsv::num(now));
    tab.set_item(BIRTH_KEY, &stringify(&b)).is_ok()
}

/// `readBirth(tab, personId, now)`: the waiting birth for `personId`, left where it waits - or null.
pub fn read_birth(tab: &dyn Storage, person_id: &Value, now: f64) -> Value {
    let Ok(text) = tab.get_item(BIRTH_KEY) else { return Value::Null };
    match serde_json::from_str::<Value>(text.as_deref().unwrap_or("null")) {
        Ok(b) => birth_of(&b, person_id, now),
        Err(_) => Value::Null,
    }
}

/// `clearBirth(tab)`.
pub fn clear_birth(tab: &mut dyn Storage) {
    let _ = tab.remove_item(BIRTH_KEY);
}

/// `birthOf(b, personId, now)`: a handoff read back - null when none, stale or another person's.
pub fn birth_of(b: &Value, person_id: &Value, now: f64) -> Value {
    let bb = Some(b);
    if !jsv::truthy(bb) || !jsv::strict_eq(g(bb, "v"), Some(&json!(1))) || jsv::str_of(g(bb, "familyId")).is_none() {
        return Value::Null;
    }
    if (now - jsv::n0(g(bb, "at"))).partial_cmp(&BIRTH_MAX_AGE_MS).is_none_or(|o| o == std::cmp::Ordering::Greater) {
        return Value::Null;
    }
    if jsv::s_raw(g(bb, "personId")) != jsv::s_raw(Some(person_id)) {
        return Value::Null;
    }
    let mut out = json!({
        "familyId": g(bb, "familyId"),
        "personId": jsv::num(jsv::n(g(bb, "personId"))),
        "region": jsv::s(g(bb, "region")),
        "loc": jsv::s(g(bb, "loc")),
        "estate": jsv::max(0.0, jsv::i(g(bb, "estate")) as f64) as i64,
    });
    if g(bb, "newborn") == Some(&Value::Bool(true)) {
        jsv::set(&mut out, "newborn", json!(true));
    }
    out
}

/// `newestSaveOf(info, characterId)`: a played member's newest save's key (`info` the saves' cards, key to card), or -1.
pub fn newest_save_of(info: &[(Value, Value)], character_id: Option<&Value>) -> Value {
    let mut best = json!(-1);
    let mut best_t = f64::NEG_INFINITY;
    for (key, card) in info {
        if !jsv::truthy(character_id) || !jsv::strict_eq(g(Some(card), "characterId"), character_id) {
            continue;
        }
        let t = jsv::n0(g(g(Some(card), "dateAndTime"), "realTime"));
        if t > best_t {
            best_t = t;
            best = key.clone();
        }
    }
    best
}
