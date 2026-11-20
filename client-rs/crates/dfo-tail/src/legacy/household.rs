//! The bloodline in the world (`src/systems/legacy/household.js`): the family's houses, the dead's deeds due, where a
//! member lives, the member as a town's resident, and what kin call each other.

use super::family::{is_alive, is_custom_career, person_name, person_of};
use super::jsv::{self, g, Value};
use super::store::stringify;
use super::tables::{
    heads_of, person_face_records, person_textures, CLASS_CAREERS, FACES_PER_RACE, GENDER_FEMALE, GENDER_MALE,
};
use serde_json::json;

/// The day a family resident keeps, their census roll letter, their day's seed offset and the class sprites' base.
pub const FAMILY_JOB: &str = "homemaker";
pub const FAMILY_ROLL: &str = "f";
pub const FAMILY_SLOT_BASE: f64 = 9000.0;
pub const CLASS_MOBILE_BASE: f64 = 128.0;

/// `familyResId(familyId, personId)`: `F<familyId>.<personId>`.
pub fn family_res_id(family_id: &Value, person_id: &Value) -> String {
    format!("F{}.{}", jsv::s_raw(Some(family_id)), jsv::s_raw(Some(person_id)))
}

/// `familyResOf(id)`: `{ familyId, personId }`, or null for any other resident.
pub fn family_res_of(id: Option<&Value>) -> Value {
    let s = jsv::s(id);
    let Some(rest) = s.strip_prefix('F') else { return Value::Null };
    let Some((fam, pid)) = rest.rsplit_once('.') else { return Value::Null };
    if fam.is_empty() || fam.contains('\n') || pid.is_empty() || !pid.bytes().all(|b| b.is_ascii_digit()) {
        return Value::Null;
    }
    json!({ "familyId": fam, "personId": jsv::num(jsv::n(Some(&json!(pid)))) })
}

/// `isFamilyRes(res)`: one of the line among a town's residents.
pub fn is_family_res(res: Option<&Value>) -> bool {
    jsv::truthy(g(res, "legacy")) && jsv::is_int(g(g(res, "legacy"), "personId"))
}

/// `houseKeyOf(h)`: `<mapId>:<buildingKey>`.
pub fn house_key_of(h: Option<&Value>) -> String {
    format!("{}:{}", jsv::i(g(h, "mapId")), jsv::i(g(h, "buildingKey")))
}

/// `sameHouse(a, b)`.
pub fn same_house(a: Option<&Value>, b: Option<&Value>) -> bool {
    jsv::truthy(a) && jsv::truthy(b) && house_key_of(a) == house_key_of(b)
}

/// `heldByDead(family, h)`: whether a row's holder is one of the line's dead.
pub fn held_by_dead(family: &Value, h: &Value) -> bool {
    jsv::truthy(g(person_of(family, g(Some(h), "by")), "died"))
}

/// `syncHouses(family, personId, held, taken, { whole })`: the family's houses as the one played holds them now.
/// Answers whether anything changed.
pub fn sync_houses(family: &mut Value, person_id: &Value, held: &[Value], taken: &[String], whole: bool) -> bool {
    let mine: Vec<Value> = held
        .iter()
        .filter(|h| jsv::i(g(Some(h), "buildingKey")) > 0 && jsv::i(g(Some(h), "mapId")) != 0)
        .map(|h| {
            let h = Some(h);
            let mut o = json!({
                "regionIndex": jsv::i(g(h, "regionIndex")),
                "mapId": jsv::i(g(h, "mapId")),
                "buildingKey": jsv::i(g(h, "buildingKey")),
                "location": jsv::s(g(h, "location")),
            });
            if jsv::str_of(g(h, "layout")).is_some_and(|l| !l.is_empty()) {
                jsv::set(&mut o, "layout", g(h, "layout").cloned().unwrap_or(Value::Null));
            }
            jsv::set(&mut o, "by", person_id.clone());
            o
        })
        .collect();
    let holds = |h: &Value| mine.iter().any(|m| same_house(Some(m), Some(h)));
    let is_taken = |h: &Value| taken.contains(&house_key_of(Some(h)));
    let took = |h: &Value| is_taken(h) && held_by_dead(family, h);
    let was = jsv::list(Some(family), "houses").to_vec();
    let mut next: Vec<Value> = Vec::new();
    for h in &was {
        if jsv::strict_eq(g(Some(h), "by"), Some(person_id)) {
            if holds(h) {
                next.push(h.clone());
            } else if jsv::is_int(g(Some(h), "from")) && !is_taken(h) {
                let mut row = h.clone();
                let from = g(Some(h), "from").cloned().unwrap_or(Value::Null);
                jsv::del(&mut row, "from");
                jsv::set(&mut row, "by", from);
                next.push(row);
            }
        } else if !took(h) {
            if !whole || holds(h) {
                next.push(h.clone());
            }
        } else if holds(h) {
            let mut row = h.clone();
            let by = g(Some(h), "by").cloned().unwrap_or(Value::Null);
            jsv::set(&mut row, "by", person_id.clone());
            jsv::set(&mut row, "from", by);
            next.push(row);
        }
    }
    for m in mine {
        if !next.iter().any(|h| same_house(Some(h), Some(&m))) {
            next.push(m);
        }
    }
    let next = Value::Array(next);
    if stringify(&next) == stringify(&Value::Array(was)) {
        return false;
    }
    jsv::set(family, "houses", next);
    true
}

/// `deedsDue(family, p)`: every house of the line's whose holder is dead and which `p`'s save has not taken up.
pub fn deeds_due(family: &Value, p: Option<&Value>) -> Vec<Value> {
    if !is_alive(p) {
        return Vec::new();
    }
    let taken = jsv::list(p, "deedsTaken");
    jsv::list(Some(family), "houses")
        .iter()
        .filter(|h| {
            held_by_dead(family, h)
                && !taken.iter().any(|k| jsv::str_of(Some(k)) == Some(house_key_of(Some(h)).as_str()))
        })
        .cloned()
        .collect()
}

/// `familyHome(family)`: the house marked, else the one in the seat, else the first; none with no house.
pub fn family_home(family: &Value) -> Option<&Value> {
    let houses = jsv::list(Some(family), "houses");
    if houses.is_empty() {
        return None;
    }
    let home = g(Some(family), "home");
    if let Some(h) = houses.iter().find(|h| same_house(Some(h), home)) {
        return Some(h);
    }
    let loc = g(g(Some(family), "seat"), "loc");
    if jsv::truthy(loc) {
        if let Some(h) = houses.iter().find(|h| jsv::strict_eq(g(Some(h), "location"), loc)) {
            return Some(h);
        }
    }
    houses.first()
}

/// `setFamilyHome(family, house)`: answers whether it is one of theirs.
pub fn set_family_home(family: &mut Value, house: &Value) -> bool {
    let Some(h) = jsv::list(Some(family), "houses").iter().find(|x| same_house(Some(x), Some(house))).cloned() else {
        return false;
    };
    jsv::set(family, "home", json!({ "mapId": g(Some(&h), "mapId"), "buildingKey": g(Some(&h), "buildingKey") }));
    true
}

/// `homeOf(family, p)`: where a member lives - `{ mapId, buildingKey, lent }` - or null.
pub fn home_of(family: &Value, p: &Value) -> Value {
    if !is_alive(Some(p))
        || jsv::str_of(g(Some(p), "kind")) != Some("member")
        || jsv::strict_eq(g(Some(p), "id"), g(Some(family), "currentId"))
    {
        return Value::Null;
    }
    let houses = jsv::list(Some(family), "houses");
    if jsv::truthy(g(Some(p), "characterId")) && jsv::nullish(g(Some(p), "retired")) {
        let pk = g(Some(p), "parked");
        let parked = if jsv::truthy(pk) { houses.iter().find(|h| same_house(Some(h), pk)) } else { None };
        return match parked {
            Some(h) => json!({ "mapId": g(Some(h), "mapId"), "buildingKey": g(Some(h), "buildingKey"), "lent": false }),
            None => Value::Null,
        };
    }
    if let Some(h) = family_home(family) {
        return json!({ "mapId": g(Some(h), "mapId"), "buildingKey": g(Some(h), "buildingKey"), "lent": false });
    }
    let sm = g(g(Some(family), "seat"), "mapId");
    let seat = if jsv::truthy(sm) { jsv::i(sm) } else { 0 };
    if seat != 0 {
        json!({ "mapId": seat, "buildingKey": 0, "lent": true })
    } else {
        Value::Null
    }
}

/// `householdOf(family)`: the members who stand in the world, each with where they live (`(index, home)`).
pub fn household_of(family: &Value) -> Vec<(usize, Value)> {
    jsv::list(Some(family), "people")
        .iter()
        .enumerate()
        .map(|(i, p)| (i, home_of(family, p)))
        .filter(|(_, h)| jsv::truthy(Some(h)))
        .collect()
}

fn outfit_race_of(race: &str) -> &'static str {
    match race {
        "Nord" => "Nord",
        "Redguard" | "Khajiit" | "Argonian" => "Redguard",
        _ => "Breton",
    }
}

/// `hashOf(s)`: FNV-1a over the string's UTF-16 units.
pub fn hash_of(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for c in s.encode_utf16() {
        h ^= c as u32;
        h = h.wrapping_mul(16777619);
    }
    h
}

/// `residentOf(family, p, home)`: the member as a resident of their town, in the census's shape.
pub fn resident_of(family: &Value, p: &Value, home: &Value) -> Value {
    let pp = Some(p);
    let female = jsv::str_of(g(pp, "gender")) == Some("female");
    let race = jsv::str_of(g(pp, "race")).unwrap_or("");
    let outfit = outfit_race_of(race);
    let pick = hash_of(&format!("{}:{}", jsv::s_raw(g(Some(family), "id")), jsv::s_raw(g(pp, "id"))));
    let set = person_textures(outfit, female);
    let variant = (pick % set.len() as u32) as usize;
    let faces = person_face_records(outfit, female);
    let ci = g(pp, "careerIndex");
    let career = g(pp, "career");
    let stock = jsv::is_int(ci)
        && jsv::n(ci) >= 0.0
        && jsv::n(ci) < CLASS_CAREERS.len() as f64
        && (!is_custom_career(pp)
            || (g(career, "swapped") == Some(&Value::Bool(true))
                && jsv::s(g(career, "name")) == CLASS_CAREERS[jsv::n(ci) as usize]));
    let fam = g(Some(family), "id").cloned().unwrap_or(Value::Null);
    let pid = g(pp, "id").cloned().unwrap_or(Value::Null);
    let sex = if female { "female" } else { "male" };
    json!({
        "id": family_res_id(&fam, &pid),
        "town": jsv::u(g(Some(home), "mapId")),
        "slot": jsv::num(FAMILY_SLOT_BASE + jsv::n(Some(&pid))),
        "roll": FAMILY_ROLL,
        "name": person_name(p),
        "gender": if female { GENDER_FEMALE } else { GENDER_MALE },
        "sex": sex,
        "race": g(pp, "race"),
        "variant": variant,
        "archive": set[variant],
        "face": faces[variant] + ((pick >> 8) % 24) as i64,
        "guard": false,
        "job": FAMILY_JOB,
        "home": jsv::i(g(Some(home), "buildingKey")),
        "work": null,
        "temper": 1,
        "social": 0.6,
        "pious": 0.4,
        "drink": 0.2,
        "cls": if stock { jsv::num(CLASS_MOBILE_BASE + jsv::n(ci)) } else { Value::Null },
        "level": jsv::max(1.0, jsv::i(g(pp, "level")) as f64) as i64,
        "faction": 0,
        "legacy": { "familyId": fam, "personId": pid },
        "household": format!("F{}", jsv::s_raw(Some(&fam))),
        "portrait": { "archive": heads_of(race, female), "record": jsv::clamp(jsv::i(g(pp, "face")) as f64, 0.0, FACES_PER_RACE - 1.0) as i64 },
        "look": g(pp, "look").filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null),
    })
}

fn ancestors_of(family: &Value, p: &Value, depth: usize) -> Vec<(Value, usize)> {
    let mut out: Vec<(Value, usize)> = Vec::new();
    let mut ring: Vec<&Value> = vec![p];
    for d in 1..=depth {
        let mut next = Vec::new();
        for x in ring {
            for id in jsv::list(Some(x), "parents") {
                if let Some(q) = person_of(family, Some(id)) {
                    let qid = g(Some(q), "id").cloned().unwrap_or(Value::Null);
                    if !out.iter().any(|(k, _)| jsv::strict_eq(Some(k), Some(&qid))) {
                        out.push((qid, d));
                        next.push(q);
                    }
                }
            }
        }
        ring = next;
    }
    out
}

fn depth_of(m: &[(Value, usize)], id: Option<&Value>) -> Option<usize> {
    m.iter().find(|(k, _)| jsv::strict_eq(Some(k), id)).map(|(_, d)| *d)
}

/// `kinOf(family, viewer, other)`: what `other` is to `viewer` ('father', 'sister', 'cousin' ... or 'kin').
pub fn kin_of(family: &Value, viewer: Option<&Value>, other: Option<&Value>) -> &'static str {
    kin_at(family, viewer, other, 0)
}

fn kin_at(family: &Value, viewer: Option<&Value>, other: Option<&Value>, depth: usize) -> &'static str {
    let (Some(v), Some(o)) = (viewer.filter(|x| jsv::truthy(Some(x))), other.filter(|x| jsv::truthy(Some(x)))) else {
        return "kin";
    };
    if jsv::strict_eq(g(Some(v), "id"), g(Some(o), "id")) || depth > 1 {
        return "kin";
    }
    let f = jsv::str_of(g(Some(o), "gender")) == Some("female");
    let w = |a: &'static str, b: &'static str| if f { a } else { b };
    if jsv::strict_eq(g(Some(v), "spouse"), g(Some(o), "id")) {
        return w("wife", "husband");
    }
    let up = ancestors_of(family, v, 3);
    let down = ancestors_of(family, o, 3);
    match depth_of(&up, g(Some(o), "id")) {
        Some(1) => return w("mother", "father"),
        Some(2) => return w("grandmother", "grandfather"),
        _ => {}
    }
    match depth_of(&down, g(Some(v), "id")) {
        Some(1) => return w("daughter", "son"),
        Some(2) => return w("granddaughter", "grandson"),
        _ => {}
    }
    if jsv::kind(v) != "member" || jsv::kind(o) != "member" {
        return "kin";
    }
    let (vp, op) = (jsv::list(Some(v), "parents"), jsv::list(Some(o), "parents"));
    let shared = vp.iter().any(|id| jsv::has(op, Some(id)))
        || (vp.is_empty() && op.is_empty() && jsv::strict_eq(g(Some(v), "gen"), g(Some(o), "gen")));
    if shared {
        return w("sister", "brother");
    }
    let sib = |k: &str| k == "brother" || k == "sister";
    if up.iter().any(|(id, d)| *d == 1 && sib(kin_at(family, person_of(family, Some(id)), Some(o), depth + 1))) {
        return w("aunt", "uncle");
    }
    if down.iter().any(|(id, d)| *d == 1 && sib(kin_at(family, person_of(family, Some(id)), Some(v), depth + 1))) {
        return w("niece", "nephew");
    }
    if jsv::strict_eq(g(Some(o), "gen"), g(Some(v), "gen")) {
        return "cousin";
    }
    "kin"
}

/// `kinLine(family, viewer, other)`: "Your sister." - "One of your house." for kin further out.
pub fn kin_line(family: &Value, viewer: Option<&Value>, other: Option<&Value>) -> String {
    match kin_of(family, viewer, other) {
        "kin" => "One of your house.".into(),
        is => format!("Your {is}."),
    }
}

/// `kinGreeting(family, viewer, other, { elder })`: `{ word, is, lines }`.
pub fn kin_greeting(family: &Value, viewer: Option<&Value>, other: Option<&Value>, elder: bool) -> Value {
    let word = kin_of(family, other, viewer);
    let address = match word {
        "father" => "Father",
        "mother" => "Mother",
        "son" => "my son",
        "daughter" => "my daughter",
        "brother" => "brother",
        "sister" => "sister",
        "grandfather" => "Grandfather",
        "grandmother" => "Grandmother",
        "grandson" | "granddaughter" => "child",
        "uncle" => "Uncle",
        "aunt" => "Aunt",
        "nephew" => "nephew",
        "niece" => "niece",
        "husband" | "wife" => "my love",
        "cousin" => "cousin",
        _ => "kin",
    };
    let fallen = jsv::list(Some(family), "people").iter().filter(|p| jsv::truthy(g(Some(p), "died"))).count();
    let mut cs = address.chars();
    let cap: String = cs.next().map(|c| c.to_uppercase().collect::<String>() + cs.as_str()).unwrap_or_default();
    let second = if elder {
        "\"These old bones are glad of the company.\""
    } else if fallen > 0 {
        "\"We remember the ones we lost. The house goes on because of you.\""
    } else {
        "\"The house is well. Tell me of the road.\""
    };
    json!({ "word": word, "is": kin_line(family, viewer, other), "lines": [format!("\"{cap}! You're home.\""), second] })
}
