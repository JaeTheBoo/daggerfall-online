//! The family (`src/systems/legacy/family.js`): Project Legacy's record of persons, its births and inheritance, its
//! deaths and the mantle, and the record read back off storage or a save.
//!
//! A family is its JSON record, kept and changed as the JS keeps it. Every roll takes the caller's `rng` (a [0, 1)
//! draw); the name banks (`characters/nameHelper.js`, DFRandom's one stream) are the caller's `NameBanks`; and a
//! member's look is held to the hello's law (`net/wire.js` validLook) by the caller's `look_law`.

use super::age::start_age_of;
use super::influence::{read_heard, read_news, read_standing};
use super::jsv::{self, g, Obj, Value};
use super::law::{blood_gift, read_union_kin, sid_ok, ESTATE_MAX, ESTATE_SHARE, HEARTH_MAX};
use super::leaf::read_house;
use super::tables::{is_race, race_id, CLASS_CAREERS, FACES_PER_RACE, RACES, SKILL_COUNT, STAT_KEYS_ORDER};
use serde_json::json;

/// The deeds a courtship keeps the days of.
pub const COURT_DEEDS: [&str; 4] = ["compliment", "gift", "embrace", "kiss"];
/// The save-data vendor and the settings' vendor key.
pub const LEGACY_VENDOR: &str = "ProjectLegacy";
pub const LEGACY_MOD: &str = "project-legacy";
pub const FAMILY_VERSION: f64 = 1.0;
/// The two models.
pub const MODEL_BLOODLINE: &str = "bloodline";
pub const MODEL_ENDURING: &str = "enduring";
/// The Descendants choice: Random and Always.
pub const DESCENDANTS_RANDOM: f64 = 0.0;
pub const DESCENDANTS_ALWAYS: f64 = 1.0;
pub const SIBLINGS_MAX_DEFAULT: f64 = 2.0;
pub const SIBLINGS_CHANCE_DEFAULT: f64 = 50.0;
pub const HEIR_CHANCE: f64 = 0.5;
pub const RACE_INHERIT_CHANCE: f64 = 0.7;
pub const SURNAME_KEEP_CHANCE: f64 = 0.9;
pub const CAREER_INHERIT_CHANCE: f64 = 0.5;
/// The states remains pass through.
pub const REMAINS_STATES: [&str; 3] = ["lying", "taken", "rested"];

/// The caller's dice: each call a draw in [0, 1).
pub type Rng<'a> = dyn FnMut() -> f64 + 'a;
/// The hello's look law (`validLook`): the look as the wire keeps it, or null.
pub type LookLaw<'a> = &'a dyn Fn(&Value) -> Value;

/// The name banks on DFRandom's one stream (`characters/nameHelper.js`).
pub trait NameBanks {
    /// `setSeed(seed)`, the stream's own seed kept aside to be put back at `end`.
    fn begin(&mut self, seed: f64);
    /// `firstName(getNameBank(race), gender)`.
    fn first_name(&mut self, race: &str, female: bool) -> String;
    /// `surname(getNameBank(race))`.
    fn surname(&mut self, race: &str) -> String;
    /// `setSeed(was)`: the stream put back.
    fn end(&mut self);
}

/// `isModel(m)`.
pub fn is_model(m: Option<&Value>) -> bool {
    matches!(jsv::str_of(m), Some(MODEL_BLOODLINE) | Some(MODEL_ENDURING))
}

/// `isLegacyChoice(c)`: a model, or no lineage.
pub fn is_legacy_choice(c: Option<&Value>) -> bool {
    is_model(c) || jsv::str_of(c) == Some(super::leaf::NO_LINEAGE)
}

/// `familyRng(seed)`: the family's own seeded dice (mulberry32).
pub fn family_rng(seed: f64) -> impl FnMut() -> f64 {
    let mut m = crate::js::Mulberry32::new(crate::js::to_uint32(seed));
    move || m.next_f64()
}

fn pick<'a>(rng: &mut Rng, list: &[&'a str]) -> &'a str {
    let n = list.len() as f64;
    list[jsv::min(n - 1.0, (rng() * n).floor()) as usize]
}

fn with_bank_seed<T>(rng: &mut Rng, banks: &mut dyn NameBanks, f: impl FnOnce(&mut Rng, &mut dyn NameBanks) -> T) -> T {
    banks.begin((rng() * 2147483647.0).floor());
    let out = f(rng, banks);
    banks.end();
    out
}

fn words(full: Option<&Value>) -> Vec<String> {
    let s = jsv::s(full);
    jsv::trim(&s).split(dfo_items::js::is_js_space).filter(|w| !w.is_empty()).map(String::from).collect()
}

fn seat_of_at(parts: &[String]) -> Option<usize> {
    let i = parts.iter().skip(1).position(|w| w == "of")? + 1;
    (i < parts.len() - 1).then_some(i)
}

/// `surnameOf(fullName)`: the last word of a full name, or a seat's house's "of <seat>" whole.
pub fn surname_of(full: Option<&Value>) -> String {
    let parts = words(full);
    if let Some(of) = seat_of_at(&parts) {
        return parts[of..].join(" ");
    }
    if parts.len() > 1 {
        parts[parts.len() - 1].clone()
    } else {
        String::new()
    }
}

/// `givenOf(fullName)`: every word but the surname's.
pub fn given_of(full: Option<&Value>) -> String {
    let parts = words(full);
    if let Some(of) = seat_of_at(&parts) {
        return parts[..of].join(" ");
    }
    if parts.len() > 1 {
        parts[..parts.len() - 1].join(" ")
    } else {
        parts.first().cloned().unwrap_or_default()
    }
}

/// `fullNameOf(given, sur)`: the surname left off when there is none.
pub fn full_name_of(given: &str, sur: &str) -> String {
    if sur.is_empty() {
        given.to_string()
    } else {
        format!("{given} {sur}")
    }
}

/// `fullNameOf(p.given, p.surname)` of a person's fields (as a template literal writes them).
pub fn person_name(p: &Value) -> String {
    let sur = g(Some(p), "surname");
    if jsv::truthy(sur) {
        format!("{} {}", jsv::s_raw(g(Some(p), "given")), jsv::s_raw(sur))
    } else {
        jsv::s_raw(g(Some(p), "given"))
    }
}

/// `newPerson(id)`: a blank person, every field present.
pub fn new_person(id: Value) -> Value {
    json!({
        "id": id, "gen": 0, "given": "", "surname": "", "gender": "male", "race": "Breton", "raceId": 1, "face": 0,
        "careerIndex": 0, "className": CLASS_CAREERS[0], "career": null, "level": 1, "stats": null, "skills": null,
        "groups": { "primary": [], "major": [], "minor": [] }, "blood": {}, "hearth": {}, "estate": 0,
        "parents": [], "children": [], "spouse": null, "born": 0, "died": null, "heir": null, "characterId": null,
        "leveling": null, "kind": "member", "residentId": null, "startAge": 20, "toll": 0, "bornOwn": 0, "lived": 0,
        "retired": null, "bequest": [], "parked": null, "deedsTaken": [],
    })
}

/// `nextId++`: the record's counter's value, and the counter one past it.
pub fn take_next_id(family: &mut Value) -> Value {
    let id = g(Some(family), "nextId").cloned().unwrap_or(Value::Null);
    jsv::set(family, "nextId", jsv::num(jsv::n(Some(&id)) + 1.0));
    id
}

fn base36(mut x: u64) -> String {
    if x == 0 {
        return "0".into();
    }
    let mut out = Vec::new();
    while x > 0 {
        out.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(x % 36) as usize]);
        x /= 36;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// `mintFamilyId(now, rng)`: a fresh family id - time and dice.
pub fn mint_family_id(now: f64, rng: &mut Rng) -> String {
    let d = (rng() * 36f64.powi(6)).floor() as u64;
    format!("fam-{}-{:0>6}", base36(now.max(0.0) as u64), base36(d))
}

fn skill_ids(a: Option<&Value>) -> Value {
    Value::Array(
        jsv::arr(a)
            .iter()
            .filter(|v| jsv::is_int(Some(v)) && jsv::n(Some(v)) >= 0.0 && jsv::n(Some(v)) < SKILL_COUNT)
            .cloned()
            .collect(),
    )
}

/// `groupsOf(career)`: the career's three skill groups.
pub fn groups_of(career: Option<&Value>) -> Value {
    json!({
        "primary": skill_ids(g(career, "primarySkills")),
        "major": skill_ids(g(career, "majorSkills")),
        "minor": skill_ids(g(career, "minorSkills")),
    })
}

fn at_index(v: Option<&Value>, i: usize) -> Option<&Value> {
    match v {
        Some(Value::Array(a)) => a.get(i),
        Some(Value::Object(m)) => m.get(&i.to_string()),
        _ => None,
    }
}

/// `permanentStats(entity)`: the permanent eight.
pub fn permanent_stats(entity: Option<&Value>) -> Value {
    let stats = g(entity, "stats");
    Value::Object(STAT_KEYS_ORDER.iter().map(|k| (k.to_string(), jsv::num(jsv::round(jsv::n0(g(stats, k)))))).collect())
}

/// `permanentSkills(entity)`: the permanent thirty-five.
pub fn permanent_skills(entity: Option<&Value>) -> Value {
    let s = g(entity, "skills");
    Value::Array((0..SKILL_COUNT as usize).map(|i| jsv::num(jsv::round(jsv::n0(at_index(s, i))))).collect())
}

/// `CLASS_CAREERS[v]`: the stock career at an index (a canonical index string reads as the number).
fn career_at(v: Option<&Value>) -> Option<&'static str> {
    let i = match v {
        Some(Value::Number(n)) => n.as_f64()?,
        Some(Value::String(s)) if s == "0" || (!s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit())) => {
            s.parse().ok()?
        }
        _ => return None,
    };
    (i.trunc() == i && i >= 0.0).then(|| CLASS_CAREERS.get(i as usize).copied()).flatten()
}

fn is_swapped(career: Option<&Value>) -> bool {
    g(career, "swapped") == Some(&Value::Bool(true))
}

fn career_fields(entity: Option<&Value>) -> Obj {
    let ci = g(entity, "careerIndex");
    let idx =
        if jsv::is_int(ci) && jsv::n(ci) >= 0.0 && jsv::n(ci) < CLASS_CAREERS.len() as f64 { jsv::n(ci) } else { 0.0 };
    let stock = CLASS_CAREERS[idx as usize];
    let career = g(entity, "career").filter(|c| !c.is_null());
    let name = g(career, "name");
    let class_name = if jsv::truthy(name) { jsv::s_raw(name) } else { stock.to_string() };
    let keep = jsv::truthy(career) && (is_swapped(career) || jsv::s(name) != stock);
    let mut o = Obj::new();
    o.insert("careerIndex".into(), jsv::num(idx));
    o.insert("className".into(), json!(class_name));
    o.insert("career".into(), if keep { career.cloned().unwrap_or(Value::Null) } else { Value::Null });
    o.insert("groups".into(), groups_of(career));
    o
}

fn assign(p: &mut Value, o: Obj) {
    for (k, v) in o {
        jsv::set(p, &k, v);
    }
}

/// `isCustomCareer(person)`: a career object whose name is not its index's stock name (or a swapped class).
pub fn is_custom_career(person: Option<&Value>) -> bool {
    let career = g(person, "career");
    jsv::truthy(career)
        && (is_swapped(career) || Some(jsv::s(g(career, "name")).as_str()) != career_at(g(person, "careerIndex")))
}

/// `writePlayer(person, entity)`: the played character written into their person. Mutates the person.
pub fn write_player(person: &mut Value, entity: Option<&Value>) {
    let name = jsv::s(g(entity, "name"));
    let name = json!(jsv::trim(&name));
    let sur = surname_of(Some(&name));
    let given = given_of(Some(&name));
    if !given.is_empty() {
        jsv::set(person, "given", json!(given));
    } else if g(Some(person), "given").is_none() {
        jsv::del(person, "given");
    }
    if !sur.is_empty() {
        jsv::set(person, "surname", json!(sur));
    }
    let female = jsv::str_of(g(entity, "gender")) == Some("female");
    jsv::set(person, "gender", json!(if female { "female" } else { "male" }));
    let race = g(entity, "race");
    if is_race(race) {
        let key = race.and_then(Value::as_str).unwrap_or("");
        jsv::set(person, "race", json!(key));
        jsv::set(person, "raceId", json!(race_id(key)));
    }
    let face = jsv::clamp(jsv::n0(g(entity, "faceIndex")).floor(), 0.0, FACES_PER_RACE - 1.0);
    jsv::set(person, "face", jsv::num(face));
    assign(person, career_fields(entity));
    let lv = jsv::n(g(entity, "level"));
    let lv = if lv.is_nan() || lv == 0.0 { 1.0 } else { lv };
    jsv::set(person, "level", jsv::num(jsv::max(1.0, lv.floor())));
    jsv::set(person, "stats", permanent_stats(entity));
    jsv::set(person, "skills", permanent_skills(entity));
    if jsv::truthy(g(entity, "characterId")) {
        jsv::set(person, "characterId", json!(jsv::s_raw(g(entity, "characterId"))));
    }
    if jsv::truthy(g(entity, "levelingSystem")) {
        jsv::set(person, "leveling", json!(jsv::s_raw(g(entity, "levelingSystem"))));
    }
}

/// `heirAnswer(settings, rng)`: the heir answer, rolled once per person at birth.
pub fn heir_answer(settings: Option<&Value>, rng: &mut Rng) -> bool {
    if descendants_always(settings) {
        true
    } else {
        rng() > HEIR_CHANCE
    }
}

fn descendants_always(settings: Option<&Value>) -> bool {
    match g(settings, "descendants") {
        None | Some(Value::Null) => false,
        v => jsv::strict_eq(v, Some(&json!(1))),
    }
}

/// The founding's choices (`foundFamily`'s options).
pub struct Founding<'a> {
    pub model: Option<&'a Value>,
    pub seat: Option<&'a Value>,
    pub at: Value,
    pub settings: Option<&'a Value>,
    /// The family's id; none mints one from `now` and the dice.
    pub id: Option<Value>,
    /// `Date.now()`, for a minted id.
    pub now: f64,
}

/// `foundFamily(entity, o)`: a family founded around the character being played.
pub fn found_family(entity: Option<&Value>, o: Founding, rng: &mut Rng) -> Value {
    let mut founder = new_person(json!(1));
    write_player(&mut founder, entity);
    jsv::set(&mut founder, "born", o.at.clone());
    let sa = start_age_of(g(Some(&founder), "race"));
    jsv::set(&mut founder, "startAge", jsv::num(sa));
    let heir = heir_answer(o.settings, rng);
    jsv::set(&mut founder, "heir", json!(heir));
    let sur = g(Some(&founder), "surname").filter(|v| jsv::truthy(Some(v))).cloned().unwrap_or(json!(""));
    jsv::set(&mut founder, "surname", sur.clone());
    let id = match o.id {
        Some(id) if !id.is_null() => id,
        _ => json!(mint_family_id(o.now, rng)),
    };
    let seat = o.seat.filter(|s| jsv::truthy(Some(s))).map(|s| {
        let mut v = json!({ "region": jsv::s_raw(g(Some(s), "region")), "loc": jsv::s_raw(g(Some(s), "loc")) });
        if jsv::is_int(g(Some(s), "mapId")) {
            jsv::set(&mut v, "mapId", g(Some(s), "mapId").cloned().unwrap_or(Value::Null));
        }
        v
    });
    let model = match o.model {
        None => MODEL_ENDURING.into(),
        Some(m) if is_model(Some(m)) => m.clone(),
        Some(_) => json!(MODEL_ENDURING),
    };
    let mut family = json!({
        "v": 1, "id": id, "surname": sur, "model": model, "seat": seat, "rev": 1, "nextId": 2, "currentId": 1,
        "founded": o.at, "ended": null, "people": [founder], "remains": [], "pending": null, "houses": [], "home": null,
    });
    name_at_seat(&mut family);
    family
}

/// `nameAtSeat(family)`: a house with no name named for its seat ("of Sentinel"). Answers whether it named it.
pub fn name_at_seat(family: &mut Value) -> bool {
    let named = !jsv::trim(&jsv::s(g(Some(family), "surname"))).is_empty();
    let loc = g(g(Some(family), "seat"), "loc");
    if !jsv::truthy(Some(family)) || named || !jsv::truthy(loc) {
        return false;
    }
    let sur = format!("of {}", jsv::s_raw(loc));
    name_house(family, &sur);
    true
}

/// `nameHouse(family, sur)`: the house takes the name, and every member of its blood with none takes it too.
pub fn name_house(family: &mut Value, sur: &str) {
    jsv::set(family, "surname", json!(sur));
    if let Some(Value::Array(people)) = family.get_mut("people") {
        for p in people.iter_mut() {
            if jsv::kind(p) == "member" && jsv::trim(&jsv::s(g(Some(p), "surname"))).is_empty() {
                jsv::set(p, "surname", json!(sur));
            }
        }
    }
}

/// `personOf(family, id)`: the person, or none.
pub fn person_of<'a>(family: &'a Value, id: Option<&Value>) -> Option<&'a Value> {
    jsv::person_ix(family, id).map(|i| &family["people"][i])
}

/// `currentOf(family)`: the one played.
pub fn current_of(family: &Value) -> Option<&Value> {
    person_of(family, g(Some(family), "currentId"))
}

/// `isAlive(p)`.
pub fn is_alive(p: Option<&Value>) -> bool {
    jsv::truthy(p) && !jsv::truthy(g(p, "died"))
}

/// `parentsOf(family, p)`: the parents the record holds.
pub fn parents_of<'a>(family: &'a Value, p: Option<&Value>) -> Vec<&'a Value> {
    jsv::list(p, "parents").iter().filter_map(|id| person_of(family, Some(id))).collect()
}

/// `childrenOf(family, p)`.
pub fn children_of<'a>(family: &'a Value, p: Option<&Value>) -> Vec<&'a Value> {
    jsv::list(p, "children").iter().filter_map(|id| person_of(family, Some(id))).collect()
}

/// `siblingsOf(family, p)`: anyone else sharing a parent - for the founder's generation, its other parentless members.
pub fn siblings_of<'a>(family: &'a Value, p: Option<&Value>) -> Vec<&'a Value> {
    let Some(p) = p.filter(|p| jsv::truthy(Some(p))) else { return Vec::new() };
    let people = jsv::list(Some(family), "people");
    let pid = g(Some(p), "id");
    let pp = jsv::list(Some(p), "parents");
    if pp.is_empty() {
        if jsv::kind(p) != "member" {
            return Vec::new();
        }
        return people
            .iter()
            .filter(|o| {
                !jsv::strict_eq(g(Some(o), "id"), pid)
                    && jsv::list(Some(o), "parents").is_empty()
                    && jsv::str_of(g(Some(o), "kind")) == Some("member")
                    && jsv::strict_eq(g(Some(o), "gen"), g(Some(p), "gen"))
                    && !jsv::strict_eq(g(Some(o), "spouse"), pid)
            })
            .collect();
    }
    people
        .iter()
        .filter(|o| {
            !jsv::strict_eq(g(Some(o), "id"), pid)
                && jsv::list(Some(o), "parents").iter().any(|id| jsv::has(pp, Some(id)))
        })
        .collect()
}

/// `touch(family)`: the record's revision bumped.
pub fn touch(family: &mut Value) {
    let rev = jsv::i(g(Some(family), "rev")) as f64 + 1.0;
    jsv::set(family, "rev", jsv::num(rev));
}

/// `leanRecord(family)`: a dead member's standing dropped once no child of theirs can take it. Answers whether
/// anything went.
pub fn lean_record(family: &mut Value) -> bool {
    let fallen = g(g(Some(family), "pending"), "fallenId").cloned();
    let mut drop = Vec::new();
    for (i, p) in jsv::list(Some(family), "people").iter().enumerate() {
        if !jsv::truthy(g(Some(p), "died"))
            || !jsv::truthy(g(Some(p), "standing"))
            || jsv::strict_eq(fallen.as_ref(), g(Some(p), "id"))
        {
            continue;
        }
        let waiting = children_of(family, Some(p)).iter().any(|c| {
            jsv::kind(c) == "member" && !jsv::truthy(g(Some(c), "died")) && jsv::nullish(g(Some(c), "characterId"))
        });
        if !waiting {
            drop.push(i);
        }
    }
    for &i in &drop {
        jsv::set(jsv::person_mut(family, i), "standing", Value::Null);
    }
    !drop.is_empty()
}

/// `inheritCareer(parent, rng)`: half the time the parent's career, else one of the eighteen by index.
pub fn inherit_career(parent: Option<&Value>, rng: &mut Rng) -> Obj {
    let mut o = Obj::new();
    if jsv::truthy(parent) && rng() < CAREER_INHERIT_CHANCE {
        for k in ["careerIndex", "className"] {
            match g(parent, k) {
                Some(v) => o.insert(k.into(), v.clone()),
                None => o.insert(k.into(), Value::Null),
            };
        }
        let c =
            if is_custom_career(parent) { g(parent, "career").cloned().unwrap_or(Value::Null) } else { Value::Null };
        o.insert("career".into(), c);
        return o;
    }
    let n = CLASS_CAREERS.len() as f64;
    let i = jsv::min(n - 1.0, (rng() * n).floor());
    o.insert("careerIndex".into(), jsv::num(i));
    o.insert("className".into(), json!(CLASS_CAREERS[i as usize]));
    o.insert("career".into(), Value::Null);
    o
}

const RACE_KEYS: [&str; 8] =
    [RACES[0].0, RACES[1].0, RACES[2].0, RACES[3].0, RACES[4].0, RACES[5].0, RACES[6].0, RACES[7].0];

/// `inheritRace(parent, other, rng)`: the parent's race, else the other parent's, else any of the eight (`None` the
/// parent's race unset).
pub fn inherit_race(parent: Option<&Value>, other: Option<&Value>, rng: &mut Rng) -> Option<Value> {
    if jsv::truthy(parent) && rng() < RACE_INHERIT_CHANCE {
        return g(parent, "race").cloned();
    }
    if jsv::truthy(other) && is_race(g(other, "race")) {
        return g(other, "race").cloned();
    }
    Some(json!(pick(rng, &RACE_KEYS)))
}

/// `bloodOf(...parents)`: what each stat gains from the better parent.
pub fn blood_of(parents: &[Option<&Value>]) -> Value {
    let mut out = Obj::new();
    for k in STAT_KEYS_ORDER {
        let best = parents.iter().fold(0.0, |m, p| jsv::max(m, jsv::n0(g(g(*p, "stats"), k))));
        out.insert(k.into(), jsv::num(blood_gift(Some(&jsv::num(best)))));
    }
    Value::Object(out)
}

/// `hearthOf(parent)`: what each of the parent's primary and major skills hands down, keyed by skill id.
pub fn hearth_of(parent: Option<&Value>) -> Value {
    let mut out = Obj::new();
    let skills = g(parent, "skills");
    if jsv::truthy(skills) {
        let groups = g(parent, "groups");
        for id in jsv::list(groups, "primary").iter().chain(jsv::list(groups, "major")) {
            let sv = match (skills, id.as_f64()) {
                (Some(Value::Array(a)), Some(x)) if x >= 0.0 && x.trunc() == x => a.get(x as usize),
                (Some(Value::Object(m)), _) => m.get(&jsv::s_raw(Some(id))),
                _ => None,
            };
            let v = jsv::clamp((jsv::n0(sv) / 20.0).floor(), 0.0, HEARTH_MAX);
            if v > 0.0 {
                out.insert(jsv::s_raw(Some(id)), jsv::num(v));
            }
        }
    }
    let mut v = Value::Object(out);
    jsv::js_order(&mut v);
    v
}

/// `estateOf(gold)`: a quarter of the gold the dead carried, at most ESTATE_MAX.
pub fn estate_of(gold: Option<&Value>) -> f64 {
    jsv::min(ESTATE_MAX, jsv::max(0.0, (jsv::n0(gold) * ESTATE_SHARE).floor()))
}

/// `lineSurnameOf(family, parent)`: the surname a child of `parent` is born to.
pub fn line_surname_of(family: Option<&Value>, parent: Option<&Value>) -> String {
    let own = if jsv::kind(parent.unwrap_or(&Value::Null)) == "member" { g(parent, "surname") } else { None };
    let pick = if jsv::truthy(own) {
        own
    } else if jsv::truthy(g(family, "surname")) {
        g(family, "surname")
    } else {
        None
    };
    jsv::trim(&jsv::s(pick)).to_string()
}

/// `nameChild(family, race, gender, rng, parent)`: `(given, surname, changed)` - a lore surname change one time in ten.
pub fn name_child(
    family: &Value,
    race: &str,
    female: bool,
    rng: &mut Rng,
    banks: &mut dyn NameBanks,
    parent: Option<&Value>,
) -> (String, String, bool) {
    let line = line_surname_of(Some(family), parent);
    with_bank_seed(rng, banks, |rng, banks| {
        let given = Some(banks.first_name(race, female)).filter(|s| !s.is_empty()).unwrap_or_else(|| "Nameless".into());
        let keep = rng() < SURNAME_KEEP_CHANCE;
        if keep || line.is_empty() {
            return (given, line.clone(), false);
        }
        let fresh = banks.surname(race);
        if !fresh.is_empty() && fresh != line {
            (given, fresh, true)
        } else {
            (given, line.clone(), false)
        }
    })
}

/// The birth's dice, time and dials (`addChild`'s and `rollSiblings`' options).
pub struct Birth<'a, 'r> {
    pub rng: &'a mut Rng<'r>,
    pub banks: &'a mut dyn NameBanks,
    pub at: Value,
    pub settings: Option<&'a Value>,
}

/// `addChild(family, parentId, o)`: a new member born to the parent (and their spouse). Answers the new person's
/// index in `people`, whether a lore surname change named them, and the line's surname it left.
pub fn add_child(family: &mut Value, parent_id: Option<&Value>, b: &mut Birth) -> (usize, bool, String) {
    let pix = jsv::person_ix(family, parent_id);
    let parent = pix.map(|i| family["people"][i].clone());
    let six = parent
        .as_ref()
        .and_then(|p| g(Some(p), "spouse"))
        .filter(|s| !s.is_null())
        .and_then(|s| jsv::person_ix(family, Some(s)));
    let other = six.map(|i| family["people"][i].clone());
    let (parent, other) = (parent.as_ref(), other.as_ref());
    let id = take_next_id(family);
    let mut p = new_person(id.clone());
    let gen = match g(parent, "gen") {
        None | Some(Value::Null) => 0.0,
        v => jsv::n(v),
    };
    jsv::set(&mut p, "gen", jsv::num(gen + 1.0));
    let rng = &mut *b.rng;
    jsv::set(&mut p, "gender", json!(if rng() < 0.5 { "male" } else { "female" }));
    let race = inherit_race(parent, other, rng);
    let key = race.as_ref().and_then(Value::as_str).unwrap_or("").to_string();
    set_or_drop(&mut p, "race", race.clone());
    set_or_drop(&mut p, "raceId", race_id(&key).map(Value::from));
    jsv::set(&mut p, "startAge", jsv::num(start_age_of(race.as_ref())));
    jsv::set(&mut p, "face", jsv::num((rng() * FACES_PER_RACE).floor()));
    assign(&mut p, inherit_career(parent, rng));
    let female = jsv::str_of(g(Some(&p), "gender")) == Some("female");
    let (given, surname, changed) = name_child(family, &key, female, rng, b.banks, parent);
    jsv::set(&mut p, "given", json!(given));
    jsv::set(&mut p, "surname", json!(surname));
    jsv::set(&mut p, "blood", blood_of(&[parent, other]));
    jsv::set(&mut p, "hearth", hearth_of(parent));
    jsv::set(&mut p, "leveling", g(parent, "leveling").filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null));
    let parents: Vec<Value> =
        [g(parent, "id"), g(other, "id")].into_iter().flatten().filter(|v| !v.is_null()).cloned().collect();
    jsv::set(&mut p, "parents", Value::Array(parents));
    jsv::set(&mut p, "born", b.at.clone());
    let heir = heir_answer(b.settings, rng);
    jsv::set(&mut p, "heir", json!(heir));
    let from = line_surname_of(Some(family), parent);
    push_person(family, p);
    let ix = jsv::list(Some(family), "people").len() - 1;
    for par in [pix, six].into_iter().flatten() {
        let kids = jsv::ensure(jsv::person_mut(family, par), "children", json!([]));
        if let Some(a) = kids.as_array_mut() {
            if !jsv::has(a, Some(&id)) {
                a.push(id.clone());
            }
        }
    }
    touch(family);
    (ix, changed, from)
}

fn set_or_drop(p: &mut Value, k: &str, v: Option<Value>) {
    match v {
        Some(v) => jsv::set(p, k, v),
        None => jsv::del(p, k),
    }
}

fn push_person(family: &mut Value, p: Value) {
    if let Some(a) = jsv::ensure(family, "people", json!([])).as_array_mut() {
        a.push(p);
    }
}

/// `rollSiblings(family, personId, o)`: with the setting's probability, one to its maximum siblings. Answers the new
/// persons' indices.
pub fn roll_siblings(family: &mut Value, person_id: Option<&Value>, b: &mut Birth) -> Vec<usize> {
    let pix = jsv::person_ix(family, person_id);
    let ms = g(b.settings, "maxSiblings").filter(|v| !v.is_null()).cloned().unwrap_or(json!(SIBLINGS_MAX_DEFAULT));
    let max = jsv::clamp(jsv::n(Some(&ms)).floor(), 0.0, 10.0);
    let sc = g(b.settings, "siblingChance").filter(|v| !v.is_null()).cloned().unwrap_or(json!(SIBLINGS_CHANCE_DEFAULT));
    let chance = jsv::clamp(jsv::n(Some(&sc)), 0.0, 100.0) / 100.0;
    let Some(pix) = pix else { return Vec::new() };
    if max < 1.0 || (b.rng)().partial_cmp(&chance) != Some(std::cmp::Ordering::Less) {
        return Vec::new();
    }
    let n = 1.0 + ((b.rng)() * max).floor();
    let mut out = Vec::new();
    let mut i = 0.0;
    while i < n {
        let parent0 = jsv::list(Some(&family["people"][pix]), "parents").first().cloned();
        match parent0 {
            Some(par) => out.push(add_child(family, Some(&par), b).0),
            None => out.push(add_founder_sibling(family, pix, b)),
        }
        i += 1.0;
    }
    out
}

fn add_founder_sibling(family: &mut Value, of: usize, b: &mut Birth) -> usize {
    let of = family["people"][of].clone();
    let id = take_next_id(family);
    let mut s = new_person(id);
    jsv::set(&mut s, "gen", g(Some(&of), "gen").cloned().unwrap_or(Value::Null));
    let rng = &mut *b.rng;
    jsv::set(&mut s, "gender", json!(if rng() < 0.5 { "male" } else { "female" }));
    let race = if rng() < RACE_INHERIT_CHANCE {
        g(Some(&of), "race").cloned().unwrap_or(Value::Null)
    } else {
        json!(pick(rng, &RACE_KEYS))
    };
    let key = race.as_str().unwrap_or("").to_string();
    jsv::set(&mut s, "race", race.clone());
    set_or_drop(&mut s, "raceId", race_id(&key).map(Value::from));
    jsv::set(&mut s, "startAge", jsv::num(start_age_of(Some(&race))));
    jsv::set(&mut s, "face", jsv::num((rng() * FACES_PER_RACE).floor()));
    assign(&mut s, inherit_career(None, rng));
    let female = jsv::str_of(g(Some(&s), "gender")) == Some("female");
    let given = with_bank_seed(rng, b.banks, |_, banks| {
        Some(banks.first_name(&key, female)).filter(|x| !x.is_empty()).unwrap_or_else(|| "Nameless".into())
    });
    jsv::set(&mut s, "given", json!(given));
    jsv::set(&mut s, "surname", g(Some(family), "surname").cloned().unwrap_or(Value::Null));
    jsv::set(&mut s, "leveling", g(Some(&of), "leveling").cloned().unwrap_or(Value::Null));
    jsv::set(&mut s, "born", b.at.clone());
    let heir = heir_answer(b.settings, rng);
    jsv::set(&mut s, "heir", json!(heir));
    push_person(family, s);
    touch(family);
    jsv::list(Some(family), "people").len() - 1
}

/// `bornValues(person, rolled)`: the chargen roll with the blood on each stat and the hearth on each skill.
pub fn born_values(person: &Value, rolled: &Value) -> Value {
    let mut stats = Obj::new();
    for k in STAT_KEYS_ORDER {
        let v = jsv::i(g(g(Some(rolled), "stats"), k)) as f64 + jsv::i(g(g(Some(person), "blood"), k)) as f64;
        stats.insert(k.into(), jsv::num(jsv::clamp(v, 1.0, 100.0)));
    }
    let mut skills: Vec<Value> = jsv::list(Some(rolled), "skills").to_vec();
    if let Some(Value::Object(h)) = g(Some(person), "hearth") {
        let mut keys: Vec<(&String, &Value)> = h.iter().collect();
        keys.sort_by_key(|(k, _)| {
            k.parse::<u32>().ok().filter(|_| !k.starts_with('0') || k.as_str() == "0").map_or(u64::MAX, u64::from)
        });
        for (id, v) in keys {
            let i = jsv::n(Some(&json!(id)));
            if (0.0..SKILL_COUNT).contains(&i) && i.trunc() == i {
                let i = i as usize;
                if skills.len() <= i {
                    skills.resize(i + 1, Value::Null);
                }
                let x = jsv::i(skills.get(i)) as f64 + jsv::i(Some(v)) as f64;
                skills[i] = jsv::num(jsv::clamp(x, 0.0, 100.0));
            }
        }
    }
    json!({ "stats": stats, "skills": skills })
}

/// `recordDeath(family, id, { at, cause, place, by })`: every final death written. Answers the person's index.
pub fn record_death(
    family: &mut Value,
    id: Option<&Value>,
    at: Value,
    cause: &str,
    place: Value,
    by: Value,
) -> Option<usize> {
    let ix = jsv::person_ix(family, id)?;
    if jsv::truthy(g(Some(&family["people"][ix]), "died")) {
        return Some(ix);
    }
    let p = jsv::person_mut(family, ix);
    jsv::set(p, "died", json!({ "at": at, "cause": cause, "place": place, "by": by }));
    jsv::del(p, "look");
    jsv::del(p, "heard");
    touch(family);
    Some(ix)
}

/// `successors(family)`: the members who may carry the line on, oldest generation first, then by id.
pub fn successors(family: &Value) -> Vec<&Value> {
    let cur = g(Some(family), "currentId");
    let mut out: Vec<&Value> = jsv::list(Some(family), "people")
        .iter()
        .filter(|p| {
            is_alive(Some(p))
                && !jsv::strict_eq(g(Some(p), "id"), cur)
                && jsv::str_of(g(Some(p), "kind")) == Some("member")
                && jsv::nullish(g(Some(p), "retired"))
        })
        .collect();
    out.sort_by(|a, b| {
        let d = jsv::n(g(Some(a), "gen")) - jsv::n(g(Some(b), "gen"));
        let d = if d == 0.0 || d.is_nan() { jsv::n(g(Some(a), "id")) - jsv::n(g(Some(b), "id")) } else { d };
        d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

/// `newbornAllowed(family, fallen, settings)`: the heir answer rolled at their birth, or the Descendants dial at Always now.
pub fn newborn_allowed(fallen: Option<&Value>, settings: Option<&Value>) -> bool {
    jsv::truthy(fallen) && (g(fallen, "heir") == Some(&Value::Bool(true)) || descendants_always(settings))
}

/// `lineContinues(family, fallen, settings)`.
pub fn line_continues(family: &Value, fallen: Option<&Value>, settings: Option<&Value>) -> bool {
    !successors(family).is_empty() || newborn_allowed(fallen, settings)
}

/// `endFamily(family, at)`: an extinct line closed.
pub fn end_family(family: &mut Value, at: Value) {
    if jsv::nullish(g(Some(family), "ended")) {
        jsv::set(family, "ended", at);
        jsv::set(family, "pending", Value::Null);
        touch(family);
    }
}

/// `setCurrent(family, id)`: `id` the one played.
pub fn set_current(family: &mut Value, id: &Value) {
    if person_of(family, Some(id)).is_some() && !jsv::strict_eq(g(Some(family), "currentId"), Some(id)) {
        jsv::set(family, "currentId", id.clone());
        touch(family);
    }
}

fn objects(a: Option<&Value>) -> Value {
    Value::Array(jsv::arr(a).iter().filter(|it| jsv::objlike(Some(it))).cloned().collect())
}

fn nn(v: Option<&Value>) -> Value {
    v.filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null)
}

fn deed_key_ok(k: &str) -> bool {
    let k = k.strip_prefix('-').unwrap_or(k);
    let Some((a, b)) = k.split_once(':') else { return false };
    !a.is_empty() && !b.is_empty() && a.bytes().all(|c| c.is_ascii_digit()) && b.bytes().all(|c| c.is_ascii_digit())
}

fn read_courting(raw: Option<&Value>) -> Value {
    let Some(Value::Object(m)) = raw else { return json!({}) };
    let mut out = Obj::new();
    for (k, c) in m {
        if !jsv::objlike(Some(c)) {
            continue;
        }
        let c = Some(c);
        let day = g(c, "day");
        let face = g(c, "face");
        let mut o = json!({
            "name": jsv::s(g(c, "name")),
            "mapId": jsv::i(g(c, "mapId")),
            "town": jsv::s(g(c, "town")),
            "affection": jsv::clamp(jsv::i(g(c, "affection")) as f64, 0.0, 100.0) as i64,
            "day": if jsv::is_int(day) { day.cloned().unwrap_or(Value::Null) } else { json!(-1) },
            "betrothed": jsv::truthy(g(c, "betrothed")),
            "sex": if jsv::str_of(g(c, "sex")) == Some("female") { "female" } else { "male" },
            "race": if is_race(g(c, "race")) { g(c, "race").cloned().unwrap_or(Value::Null) } else { json!("") },
            "face": if jsv::is_int(face) && jsv::n(face) >= 0.0 { face.cloned().unwrap_or(Value::Null) } else { json!(0) },
        });
        let deeds = g(c, "deeds");
        if jsv::objlike(deeds) {
            let d: Obj = match deeds {
                Some(Value::Object(dm)) => dm
                    .iter()
                    .filter(|(dk, dv)| COURT_DEEDS.contains(&dk.as_str()) && jsv::is_int(Some(dv)))
                    .map(|(dk, dv)| (dk.clone(), dv.clone()))
                    .collect(),
                _ => Obj::new(),
            };
            jsv::set(&mut o, "deeds", Value::Object(d));
        }
        out.insert(k.clone(), o);
    }
    Value::Object(out)
}

/// `readFamily(rec)`: a record read off storage or a save, held to the shape `foundFamily` writes - or null.
pub fn read_family(rec: Option<&Value>, look_law: LookLaw) -> Value {
    let Some(rec) = rec.filter(|r| r.is_object() || r.is_array()) else { return Value::Null };
    let raw_people = jsv::list(Some(rec), "people");
    if !jsv::strict_eq(g(Some(rec), "v"), Some(&json!(1))) || raw_people.is_empty() {
        return Value::Null;
    }
    if !jsv::str_of(g(Some(rec), "id")).is_some_and(|s| !s.is_empty()) {
        return Value::Null;
    }
    let mut people: Vec<Value> = Vec::new();
    for raw in raw_people {
        if !jsv::truthy(Some(raw)) || !jsv::is_int(g(Some(raw), "id")) {
            continue;
        }
        people.push(read_person(raw, look_law));
    }
    if people.is_empty() {
        return Value::Null;
    }
    drop_cycles(&mut people);
    let max_id = people.iter().fold(f64::NEG_INFINITY, |m, p| jsv::max(m, jsv::n(g(Some(p), "id"))));
    let seat = g(Some(rec), "seat").filter(|s| jsv::objlike(Some(s))).map(|s| {
        let mut v = json!({ "region": jsv::s(g(Some(s), "region")), "loc": jsv::s(g(Some(s), "loc")) });
        if jsv::is_int(g(Some(s), "mapId")) {
            jsv::set(&mut v, "mapId", g(Some(s), "mapId").cloned().unwrap_or(Value::Null));
        }
        if jsv::n(g(Some(s), "at")) > 0.0 {
            jsv::set(&mut v, "at", jsv::num(jsv::n(g(Some(s), "at")).floor()));
        }
        v
    });
    let cur = g(Some(rec), "currentId");
    let current = if people.iter().any(|p| jsv::strict_eq(g(Some(p), "id"), cur)) {
        cur.cloned().unwrap_or(Value::Null)
    } else {
        g(Some(&people[0]), "id").cloned().unwrap_or(Value::Null)
    };
    let ended = match g(Some(rec), "ended") {
        None | Some(Value::Null) => Value::Null,
        v => jsv::num(jsv::n(v)),
    };
    let remains: Vec<Value> = jsv::list(Some(rec), "remains").iter().filter_map(read_remains).collect();
    let pending = read_pending(g(Some(rec), "pending"), &people);
    let houses: Vec<Value> = jsv::list(Some(rec), "houses")
        .iter()
        .filter(|h| jsv::truthy(Some(h)) && jsv::is_int(g(Some(h), "mapId")) && jsv::i(g(Some(h), "buildingKey")) > 0)
        .map(|h| {
            let h = Some(h);
            let mut o = json!({
                "regionIndex": jsv::i(g(h, "regionIndex")),
                "mapId": g(h, "mapId"),
                "buildingKey": jsv::i(g(h, "buildingKey")),
                "location": jsv::s(g(h, "location")),
            });
            if jsv::str_of(g(h, "layout")).is_some_and(|l| !l.is_empty()) {
                jsv::set(&mut o, "layout", g(h, "layout").cloned().unwrap_or(Value::Null));
            }
            jsv::set(
                &mut o,
                "by",
                if jsv::is_int(g(h, "by")) { g(h, "by").cloned().unwrap_or(Value::Null) } else { Value::Null },
            );
            if jsv::is_int(g(h, "from")) {
                jsv::set(&mut o, "from", g(h, "from").cloned().unwrap_or(Value::Null));
            }
            o
        })
        .collect();
    let home = g(Some(rec), "home");
    let home = if jsv::truthy(home) && jsv::is_int(g(home, "mapId")) {
        json!({ "mapId": g(home, "mapId"), "buildingKey": jsv::i(g(home, "buildingKey")) })
    } else {
        Value::Null
    };
    let model = if is_model(g(Some(rec), "model")) {
        g(Some(rec), "model").cloned().unwrap_or(Value::Null)
    } else {
        json!(MODEL_ENDURING)
    };
    json!({
        "v": 1,
        "id": g(Some(rec), "id"),
        "surname": jsv::s(g(Some(rec), "surname")),
        "model": model,
        "seat": seat,
        "rev": jsv::num(jsv::max(1.0, jsv::i(g(Some(rec), "rev")) as f64)),
        "nextId": jsv::num(jsv::max(max_id + 1.0, jsv::i(g(Some(rec), "nextId")) as f64)),
        "currentId": current,
        "founded": jsv::num(jsv::n0(g(Some(rec), "founded"))),
        "ended": ended,
        "people": people,
        "remains": remains,
        "pending": pending,
        "houses": houses,
        "home": home,
        "news": read_news(g(Some(rec), "news")),
    })
}

fn read_person(raw: &Value, look_law: LookLaw) -> Value {
    let mut p = new_person(g(Some(raw), "id").cloned().unwrap_or(Value::Null));
    if let Some(m) = raw.as_object() {
        for (k, v) in m {
            jsv::set(&mut p, k, v.clone());
        }
    }
    let r = Some(raw);
    let ints = |a: Option<&Value>| Value::Array(jsv::arr(a).iter().filter(|v| jsv::is_int(Some(v))).cloned().collect());
    jsv::set(&mut p, "parents", ints(g(r, "parents")));
    jsv::set(&mut p, "children", ints(g(r, "children")));
    let gr = g(r, "groups");
    jsv::set(
        &mut p,
        "groups",
        json!({ "primary": skill_ids(g(gr, "primary")), "major": skill_ids(g(gr, "major")), "minor": skill_ids(g(gr, "minor")) }),
    );
    let stats = g(r, "stats");
    jsv::set(&mut p, "stats", if jsv::objlike(stats) { stats.cloned().unwrap_or(Value::Null) } else { Value::Null });
    let skills = match g(r, "skills") {
        Some(Value::Array(a)) => Value::Array(a.iter().map(|v| jsv::num(jsv::n0(Some(v)))).collect()),
        _ => Value::Null,
    };
    jsv::set(&mut p, "skills", skills);
    for k in ["blood", "hearth"] {
        let v = g(r, k);
        jsv::set(&mut p, k, if jsv::objlike(v) { v.cloned().unwrap_or(Value::Null) } else { json!({}) });
    }
    jsv::set(&mut p, "estate", jsv::num(jsv::max(0.0, jsv::n0(g(r, "estate")).floor())));
    jsv::set(&mut p, "bequest", objects(g(r, "bequest")));
    let deeds = match g(r, "deedsTaken") {
        Some(Value::Array(a)) => {
            let mut seen: Vec<Value> = Vec::new();
            for k in a {
                if k.as_str().is_some_and(deed_key_ok) && !seen.contains(k) {
                    seen.push(k.clone());
                }
            }
            Value::Array(seen)
        }
        _ => json!([]),
    };
    jsv::set(&mut p, "deedsTaken", deeds);
    let d = g(r, "died");
    let died = if jsv::objlike(d) {
        let cause = match g(d, "cause") {
            None | Some(Value::Null) => "unknown".to_string(),
            v => jsv::s_raw(v),
        };
        json!({ "at": jsv::num(jsv::n0(g(d, "at"))), "cause": cause, "place": nn(g(d, "place")), "by": nn(g(d, "by")) })
    } else {
        Value::Null
    };
    jsv::set(&mut p, "died", died);
    let revived: Vec<Value> = jsv::arr(g(r, "revived")).iter().filter(|v| jsv::is_fin(Some(v))).cloned().collect();
    jsv::set(&mut p, "revived", Value::Array(revived));
    jsv::set(&mut p, "courting", read_courting(g(r, "courting")));
    let pick = |k: &str, ok: bool| if ok { g(r, k).cloned().unwrap_or(Value::Null) } else { Value::Null };
    jsv::set(&mut p, "wedAt", pick("wedAt", jsv::is_fin(g(r, "wedAt"))));
    jsv::set(&mut p, "childDay", pick("childDay", jsv::is_int(g(r, "childDay"))));
    jsv::set(&mut p, "minor", json!(jsv::truthy(g(r, "minor"))));
    jsv::set(&mut p, "residentFace", pick("residentFace", jsv::is_int(g(r, "residentFace"))));
    let saved = g(r, "savedAt");
    jsv::set(
        &mut p,
        "savedAt",
        if jsv::is_safe(saved) && jsv::n(saved) > 0.0 { saved.cloned().unwrap_or(json!(0)) } else { json!(0) },
    );
    let kind = jsv::str_of(g(Some(&p), "kind")).map(String::from);
    if kind.as_deref() == Some("resident") {
        jsv::set(
            &mut p,
            "mapId",
            if jsv::is_int(g(r, "mapId")) { g(r, "mapId").cloned().unwrap_or(json!(0)) } else { json!(0) },
        );
    }
    let pk = g(r, "parked");
    let parked = if jsv::truthy(pk) && jsv::is_int(g(pk, "mapId")) && jsv::i(g(pk, "buildingKey")) > 0 {
        json!({ "mapId": g(pk, "mapId"), "buildingKey": jsv::i(g(pk, "buildingKey")) })
    } else {
        Value::Null
    };
    jsv::set(&mut p, "parked", parked);
    jsv::set(&mut p, "standing", read_standing(g(r, "standing")));
    match read_heard(g(r, "heard")) {
        Value::Null => jsv::del(&mut p, "heard"),
        h => jsv::set(&mut p, "heard", h),
    }
    if kind.as_deref() == Some("player") {
        jsv::set(&mut p, "realm", read_union(g(r, "realm")));
    } else {
        jsv::del(&mut p, "realm");
    }
    if kind.as_deref() == Some("union") {
        jsv::set(&mut p, "union", read_union_kin(g(r, "union")));
        jsv::set(&mut p, "characterId", Value::Null);
    } else {
        jsv::del(&mut p, "union");
    }
    let look = g(r, "look");
    if !jsv::nullish(look) {
        match member_look(look.unwrap_or(&Value::Null), look_law) {
            Value::Null => jsv::del(&mut p, "look"),
            l => jsv::set(&mut p, "look", l),
        }
    }
    p
}

fn drop_cycles(people: &mut [Value]) {
    fn ancestor(people: &[Value], p: usize, id: &Value, seen: &mut Vec<Value>) -> bool {
        let parents = jsv::list(Some(&people[p]), "parents").to_vec();
        parents.iter().any(|q| {
            if jsv::strict_eq(Some(q), Some(id)) {
                return true;
            }
            if seen.contains(q) {
                return false;
            }
            seen.push(q.clone());
            match jsv::last_ix(people, Some(q)) {
                Some(qi) => ancestor(people, qi, id, seen),
                None => false,
            }
        })
    }
    for i in 0..people.len() {
        let pid = g(Some(&people[i]), "id").cloned().unwrap_or(Value::Null);
        let parents = jsv::list(Some(&people[i]), "parents").to_vec();
        let kept: Vec<Value> = parents
            .into_iter()
            .filter(|q| {
                if jsv::strict_eq(Some(q), Some(&pid)) {
                    return false;
                }
                match jsv::last_ix(people, Some(q)) {
                    Some(qi) => !ancestor(people, qi, &pid, &mut Vec::new()),
                    None => true,
                }
            })
            .collect();
        jsv::set(&mut people[i], "parents", Value::Array(kept));
    }
}

/// `memberLook(look)`: a member's look held to the hello's law, with no Eye Of The Beholder set - or null.
pub fn member_look(look: &Value, look_law: LookLaw) -> Value {
    let mut v = look_law(look);
    if !jsv::truthy(Some(&v)) {
        return Value::Null;
    }
    jsv::del(&mut v, "eo");
    v
}

fn read_union(u: Option<&Value>) -> Value {
    if !jsv::objlike(u) || !sid_ok(g(u, "sid")) {
        return Value::Null;
    }
    json!({
        "sid": g(u, "sid"),
        "player": jsv::slice_units(&jsv::s(g(u, "player")), 40),
        "char": jsv::slice_units(&jsv::s(g(u, "char")), 21),
        "house": read_house(g(u, "house")),
    })
}

/// `readRemains(r)`: a remains row held to its shape, or none.
pub fn read_remains(r: &Value) -> Option<Value> {
    if !r.is_object() || jsv::str_of(g(Some(r), "id")).is_none() || !jsv::is_int(g(Some(r), "of")) {
        return None;
    }
    let mut o = r.clone();
    let rr = Some(r);
    jsv::set(&mut o, "name", json!(jsv::s(g(rr, "name"))));
    let place = g(rr, "place");
    jsv::set(&mut o, "place", if jsv::objlike(place) { place.cloned().unwrap_or(Value::Null) } else { Value::Null });
    jsv::set(&mut o, "items", objects(g(rr, "items")));
    let first =
        if g(rr, "first").is_some_and(Value::is_array) { objects(g(rr, "first")) } else { objects(g(rr, "items")) };
    jsv::set(&mut o, "first", first);
    let state = jsv::str_of(g(rr, "state")).filter(|s| REMAINS_STATES.contains(s)).unwrap_or("lying");
    jsv::set(&mut o, "state", json!(state));
    jsv::set(
        &mut o,
        "by",
        if jsv::is_int(g(rr, "by")) { g(rr, "by").cloned().unwrap_or(Value::Null) } else { Value::Null },
    );
    let killer = match g(rr, "killer") {
        None | Some(Value::Null) => Value::Null,
        v => json!(jsv::s_raw(v)),
    };
    jsv::set(&mut o, "killer", killer);
    jsv::set(&mut o, "at", jsv::num(jsv::n0(g(rr, "at"))));
    Some(o)
}

fn read_pending(p: Option<&Value>, people: &[Value]) -> Value {
    if !jsv::objlike(p) || !people.iter().any(|x| jsv::strict_eq(g(Some(x), "id"), g(p, "fallenId"))) {
        return Value::Null;
    }
    json!({
        "fallenId": g(p, "fallenId"),
        "at": jsv::num(jsv::n0(g(p, "at"))),
        "estate": jsv::num(jsv::max(0.0, jsv::n0(g(p, "estate")).floor())),
        "bequest": objects(g(p, "bequest")),
    })
}
