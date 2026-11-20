//! The family's own law as the realm asks it (`src/systems/legacy/legacyLaw.js`) and a union child's card
//! (`src/systems/legacy/unionKinLaw.js`): both the account service's and the client's, so the wire.

use super::jsv::{self, g, Obj, Value};
use super::leaf::house_name_ok;
use super::revived::revived_of;
use super::tables::SKILL_COUNT;
use serde_json::json;

/// THE BLOOD: a stat's gift, at most this.
pub const BLOOD_MAX: f64 = 3.0;
/// THE HEARTH: a skill's gift, at most this.
pub const HEARTH_MAX: f64 = 3.0;
/// THE ESTATE: a quarter of the purse the dead carried, at most ESTATE_MAX.
pub const ESTATE_SHARE: f64 = 0.25;
pub const ESTATE_MAX: f64 = 9_900.0;
/// The share of the fallen's purse that lies with them, at most REMAINS_GOLD_MAX.
pub const REMAINS_GOLD_SHARE: f64 = 0.1;
pub const REMAINS_GOLD_MAX: f64 = 2_500.0;
/// A member's blood names at most the eight stats.
pub const BLOOD_KEYS_MAX: usize = 8;

/// `bloodGift(value)`: the blood a parent's stat hands each child.
pub fn blood_gift(value: Option<&Value>) -> f64 {
    jsv::max(0.0, jsv::min(BLOOD_MAX, jsv::round((jsv::n0(value) - 50.0) / 10.0)))
}

fn whole(v: Option<&Value>, max: f64) -> bool {
    jsv::is_int(v) && jsv::n(v) >= 0.0 && jsv::n(v) <= max
}

fn skill_key_ok(k: &str) -> bool {
    let b = k.as_bytes();
    let shape = match b.len() {
        1 => b[0].is_ascii_digit(),
        2 => (b'1'..=b'9').contains(&b[0]) && b[1].is_ascii_digit(),
        _ => false,
    };
    shape && k.parse::<f64>().is_ok_and(|x| x < SKILL_COUNT)
}

/// `lineageLawFindings(record, stored)`: what a line's copy breaks of the family's own law - 'blood', 'hearth',
/// 'estate', and beside the stored copy 'member', 'death', 'retired', 'remains'. None for a lawful copy.
pub fn lineage_law_findings(record: &Value, stored: Option<&Value>) -> Vec<String> {
    let mut out: Vec<&str> = Vec::new();
    let add = |k: &'static str, out: &mut Vec<&str>| {
        if !out.contains(&k) {
            out.push(k);
        }
    };
    let people = jsv::list(Some(record), "people");
    for p in people {
        if let Some(b) = g(Some(p), "blood") {
            let ok = b
                .as_object()
                .is_some_and(|m| m.len() <= BLOOD_KEYS_MAX && m.values().all(|v| whole(Some(v), BLOOD_MAX)));
            if !ok {
                add("blood", &mut out);
            }
        }
        if let Some(h) = g(Some(p), "hearth") {
            let ok =
                h.as_object().is_some_and(|m| m.iter().all(|(k, v)| skill_key_ok(k) && whole(Some(v), HEARTH_MAX)));
            if !ok {
                add("hearth", &mut out);
            }
        }
    }
    let pend = g(Some(record), "pending");
    if !jsv::nullish(pend) {
        let est = g(pend, "estate").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0));
        if !whole(Some(&est), ESTATE_MAX) {
            add("estate", &mut out);
        }
    }
    if let Some(Value::Array(was_people)) = stored.filter(|s| jsv::truthy(Some(s))).and_then(|s| g(Some(s), "people")) {
        for was in was_people {
            let Some(ix) = jsv::last_ix(people, g(Some(was), "id")) else {
                add("member", &mut out);
                continue;
            };
            let now = &people[ix];
            if !jsv::truthy(Some(now)) {
                add("member", &mut out);
                continue;
            }
            let wd = g(Some(was), "died");
            if jsv::truthy(wd) && !jsv::truthy(g(Some(now), "died")) {
                let at = jsv::n(g(wd, "at"));
                let union = jsv::kind(was) == "union" && revived_of(Some(now)).contains(&at);
                if !union {
                    add("death", &mut out);
                }
            }
            if !jsv::nullish(g(Some(was), "retired")) && jsv::nullish(g(Some(now), "retired")) {
                add("retired", &mut out);
            }
        }
        let rows: Vec<Option<&Value>> = jsv::list(Some(record), "remains").iter().map(|r| g(Some(r), "id")).collect();
        for r in jsv::list(stored, "remains") {
            let id = g(Some(r), "id");
            if !rows.iter().any(|x| jsv::strict_eq(*x, id)) {
                add("remains", &mut out);
            }
        }
    }
    out.into_iter().map(String::from).collect()
}

/// The children a house rolls with one spouse.
pub const UNION_KIN_MAX: usize = 6;
pub const KIN_NAME_MAX: usize = 40;
pub const KIN_FACE_MAX: f64 = 999.0;
/// How a life ends on a card; any other word reads 'unknown'.
pub const KIN_CAUSES: [&str; 4] = ["fell", "slain", "years", "gone"];
/// The deaths taken back a card carries - the latest, at most.
pub const KIN_REVIVED_MAX: usize = 8;

/// The union's sid alphabet: `^[A-Za-z0-9]{6,16}$`.
pub fn sid_ok(v: Option<&Value>) -> bool {
    jsv::str_of(v).is_some_and(|s| (6..=16).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric()))
}

fn kin_name(v: Option<&Value>) -> String {
    let x = jsv::s(v);
    let x = jsv::trim(&x);
    if jsv::len(x) <= KIN_NAME_MAX {
        x.to_string()
    } else {
        String::new()
    }
}

fn race_word_ok(v: Option<&Value>) -> bool {
    jsv::str_of(v).is_some_and(|s| {
        let b = s.as_bytes();
        !b.is_empty()
            && b.len() <= 24
            && b[0].is_ascii_alphabetic()
            && b[1..].iter().all(|c| c.is_ascii_alphabetic() || *c == b' ')
    })
}

/// `kinCard(c)`: a union child's card held to its shape, or null.
pub fn kin_card(c: &Value) -> Value {
    if !c.is_object() && !c.is_array() {
        return Value::Null;
    }
    let key = g(Some(c), "key");
    if !jsv::is_safe(key) || jsv::n(key) < 0.0 {
        return Value::Null;
    }
    let d = g(Some(c), "died");
    let died = if jsv::truthy(d) && jsv::objlike(d) && jsv::is_fin(g(d, "at")) {
        let cause = jsv::str_of(g(d, "cause")).filter(|x| KIN_CAUSES.contains(x)).unwrap_or("unknown");
        json!({ "at": jsv::num(jsv::n(g(d, "at"))), "cause": cause })
    } else {
        Value::Null
    };
    let face = g(Some(c), "face");
    let born = g(Some(c), "born");
    let revived: Vec<Value> = match g(Some(c), "revived") {
        Some(Value::Array(a)) => {
            let f: Vec<Value> = a.iter().filter(|v| jsv::is_fin(Some(v))).map(|v| jsv::num(jsv::n(Some(v)))).collect();
            f[f.len().saturating_sub(KIN_REVIVED_MAX)..].to_vec()
        }
        _ => Vec::new(),
    };
    let mut o = Obj::new();
    o.insert("key".into(), key.cloned().unwrap_or(Value::Null));
    o.insert("given".into(), json!(kin_name(g(Some(c), "given"))));
    o.insert("surname".into(), json!(kin_name(g(Some(c), "surname"))));
    let house = g(Some(c), "house");
    o.insert("house".into(), if house_name_ok(house) { house.cloned().unwrap_or(Value::Null) } else { Value::Null });
    let female = jsv::str_of(g(Some(c), "gender")) == Some("female");
    o.insert("gender".into(), json!(if female { "female" } else { "male" }));
    let race = g(Some(c), "race");
    o.insert("race".into(), if race_word_ok(race) { race.cloned().unwrap_or(Value::Null) } else { Value::Null });
    let face_ok = jsv::is_safe(face) && jsv::n(face) >= 0.0 && jsv::n(face) <= KIN_FACE_MAX;
    o.insert("face".into(), if face_ok { face.cloned().unwrap_or(json!(0)) } else { json!(0) });
    let born_ok = jsv::is_fin(born) && jsv::n(born) >= 0.0;
    o.insert("born".into(), if born_ok { jsv::num(jsv::n(born).floor()) } else { json!(0) });
    o.insert("died".into(), died);
    o.insert("minor".into(), json!(g(Some(c), "minor") == Some(&Value::Bool(true))));
    o.insert("revived".into(), Value::Array(revived));
    Value::Object(o)
}

/// `readUnionKin(u)`: a union child's link - `{ sid, key, house }` - or null.
pub fn read_union_kin(u: Option<&Value>) -> Value {
    if !jsv::objlike(u) || !sid_ok(g(u, "sid")) || !jsv::is_safe(g(u, "key")) || jsv::n(g(u, "key")) < 0.0 {
        return Value::Null;
    }
    let house = g(u, "house");
    json!({
        "sid": g(u, "sid"),
        "key": g(u, "key"),
        "house": if house_name_ok(house) { house.cloned().unwrap_or(Value::Null) } else { Value::Null },
    })
}
