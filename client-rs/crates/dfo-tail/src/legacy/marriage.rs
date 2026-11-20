//! Courting, the wedding and children (`src/systems/legacy/marriage.js`): the law and the lines. A member is named by
//! their index in the family's `people`.

use super::family::{add_child, full_name_of, is_alive, new_person, take_next_id, touch, Birth};
use super::jsv::{self, g, Value};
use super::leaf::{house_word, read_house};
use super::tables::{is_race, FRIEND_AT};
use serde_json::json;

pub const AFFECTION_MAX: f64 = 100.0;
pub const COURT_BASE: f64 = 6.0;
pub const COURT_TASTE: f64 = 3.0;
pub const CHILD_DAYS: f64 = 30.0;
pub const CHILD_CHANCE: f64 = 0.25;
pub const CHILDREN_MAX: usize = 6;
pub const DAY_MINUTES: f64 = 1440.0;

/// The topics a resident offers.
pub const TOPIC_COURT: &str = "court";
pub const TOPIC_PROPOSE: &str = "propose";
pub const TOPIC_WEDDING: &str = "wedding";
pub const TOPIC_FAMILY: &str = "family";
const COUNT_WORDS: [&str; 7] = ["none", "one", "two", "three", "four", "five", "six"];

/// `dayOf(minutes)`: the world's day of a clock reading.
pub fn day_of(minutes: Option<&Value>) -> f64 {
    (jsv::n0(minutes) / DAY_MINUTES).floor()
}

/// `splitName(name)`: a resident's given name and the rest.
pub fn split_name(name: Option<&Value>) -> (String, String) {
    let s = jsv::s(name);
    let w: Vec<&str> = jsv::trim(&s).split(dfo_items::js::is_js_space).filter(|x| !x.is_empty()).collect();
    (w.first().map_or("Someone".into(), |x| x.to_string()), w.get(1..).map_or(String::new(), |r| r.join(" ")))
}

/// `courtable(res)`: a townsperson of a household (never the watch, a traveller, a visitor or one of the line).
pub fn courtable(res: Option<&Value>) -> bool {
    jsv::truthy(res)
        && jsv::str_of(g(res, "roll")) == Some("h")
        && !jsv::truthy(g(res, "guard"))
        && !jsv::truthy(g(res, "legacy"))
}

/// `residentInHouse(family, residentId)`: a member's spouse already.
pub fn resident_in_house(family: &Value, resident_id: Option<&Value>) -> bool {
    jsv::list(Some(family), "people").iter().any(|p| {
        jsv::str_of(g(Some(p), "kind")) == Some("resident") && jsv::strict_eq(g(Some(p), "residentId"), resident_id)
    })
}

fn courting_of<'a>(p: &'a Value, rid: &str) -> Option<&'a Value> {
    g(g(Some(p), "courting"), rid)
}

/// `betrothedElsewhere(family, member, residentId)`: betrothed to another member of the house.
pub fn betrothed_elsewhere(family: &Value, member: usize, resident_id: &str) -> bool {
    jsv::list(Some(family), "people")
        .iter()
        .enumerate()
        .any(|(i, p)| i != member && is_alive(Some(p)) && jsv::truthy(g(courting_of(p, resident_id), "betrothed")))
}

/// `spouseOf(family, member)`: the member's living spouse, or none.
pub fn spouse_of(family: &Value, member: usize) -> Option<usize> {
    let s = g(Some(&family["people"][member]), "spouse").filter(|s| !s.is_null())?;
    let ix = jsv::person_ix(family, Some(s))?;
    is_alive(Some(&family["people"][ix])).then_some(ix)
}

/// `topicsFor(family, member, res, regard)`: the topics a resident offers the one played, in order.
pub fn topics_for(family: &Value, member: Option<usize>, res: &Value, regard: f64) -> Vec<&'static str> {
    let Some(m) = member.filter(|&m| is_alive(family["people"].get(m))) else { return Vec::new() };
    let rid = g(Some(res), "id");
    if !jsv::truthy(rid) {
        return Vec::new();
    }
    if !courtable(Some(res)) && !resident_in_house(family, rid) {
        return Vec::new();
    }
    if let Some(s) = spouse_of(family, m) {
        return if jsv::strict_eq(g(Some(&family["people"][s]), "residentId"), rid) {
            vec![TOPIC_FAMILY]
        } else {
            Vec::new()
        };
    }
    let key = jsv::s_raw(rid);
    if resident_in_house(family, rid) || betrothed_elsewhere(family, m, &key) {
        return Vec::new();
    }
    let c = courting_of(&family["people"][m], &key);
    if jsv::truthy(g(c, "betrothed")) {
        return vec![TOPIC_WEDDING];
    }
    if jsv::truthy(c) && jsv::n(g(c, "affection")) >= AFFECTION_MAX {
        return vec![TOPIC_PROPOSE];
    }
    if jsv::truthy(c) || regard >= FRIEND_AT {
        return vec![TOPIC_COURT];
    }
    Vec::new()
}

/// `topicLabel(t)`.
pub fn topic_label(t: &str) -> &str {
    match t {
        "court" => "Courtship",
        "propose" => "Marriage",
        "wedding" => "Our wedding",
        "family" => "Our family",
        x => x,
    }
}

/// `topicQuestion(t, tone)`: the player's side of each topic, by tone (Polite, Normal, Blunt).
pub fn topic_question(t: &str, tone: Option<&Value>) -> &'static str {
    let tone = match tone {
        None => 1,
        v => jsv::i(v),
    };
    let i = tone.clamp(0, 2) as usize;
    match t {
        "court" => [
            "Would you let me court you?",
            "I would like to spend some time with you.",
            "You and me - what do you say?",
        ][i],
        "propose" => ["Will you do me the honor of marrying me?", "Will you marry me?", "Marry me."][i],
        "wedding" => "When shall we be wed?",
        _ => "How is our family?",
    }
}

fn opt(o: Option<&Value>, k: &str, d: f64) -> f64 {
    match g(o, k) {
        None => d,
        v => jsv::n(v),
    }
}

/// `courtGain({ personality, etiquette, taste, roll })`: a day's affection.
pub fn court_gain(o: Option<&Value>) -> f64 {
    let taste = opt(o, "taste", 0.0);
    if taste < 0.0 {
        return -COURT_TASTE;
    }
    let base = COURT_BASE
        + (jsv::max(0.0, opt(o, "personality", 50.0)) / 20.0).floor()
        + (jsv::max(0.0, opt(o, "etiquette", 0.0)) / 20.0).floor()
        + if taste > 0.0 { COURT_TASTE } else { 0.0 };
    let roll = jsv::max(0.0, jsv::min(1.0, opt(o, "roll", 0.5)));
    jsv::max(1.0, jsv::round(base * (0.75 + 0.5 * roll)))
}

/// `court(member, res, o)`: once a day, the day's affection. Answers `{ gained, affection, again, cooled? }`.
pub fn court(member: &mut Value, res: &Value, o: &Value) -> Value {
    let key = jsv::s_raw(g(Some(res), "id"));
    let female = jsv::str_of(g(Some(res), "sex")) == Some("female");
    let fresh = json!({
        "name": jsv::s_raw(g(Some(res), "name")),
        "mapId": jsv::i(g(Some(res), "town")),
        "town": jsv::s(g(Some(o), "townName")),
        "affection": 0,
        "day": -1,
        "betrothed": false,
        "sex": if female { "female" } else { "male" },
        "race": jsv::s(g(Some(res), "race")),
        "face": jsv::i(g(Some(res), "face")),
    });
    let courts = jsv::ensure(member, "courting", json!({}));
    let c = jsv::ensure(courts, &key, fresh);
    let day = g(Some(o), "day");
    if dfo_items::js::ge(g(Some(c), "day"), day) {
        return json!({ "gained": 0, "affection": g(Some(c), "affection"), "again": true });
    }
    let gain = court_gain(Some(o));
    let aff = jsv::n(g(Some(c), "affection"));
    let gained = jsv::max(-aff, jsv::min(AFFECTION_MAX - aff, gain));
    jsv::set(c, "affection", jsv::num(aff + gained));
    jsv::set(c, "day", day.cloned().unwrap_or(Value::Null));
    json!({ "gained": jsv::num(gained), "affection": jsv::num(aff + gained), "again": false, "cooled": gain < 0.0 })
}

/// `warmCourtship(member, residentId, n, { deed, day })`: a deed's affection added to a courtship begun and not yet
/// betrothed. Answers `{ warmed, affection }`, or null.
pub fn warm_courtship(
    member: &mut Value,
    resident_id: &str,
    n: Option<&Value>,
    deed: Option<&str>,
    day: Option<&Value>,
) -> Value {
    let Some(c) = member.get_mut("courting").and_then(|c| c.get_mut(resident_id)) else { return Value::Null };
    if !jsv::truthy(Some(c)) || jsv::truthy(g(Some(c), "betrothed")) {
        return Value::Null;
    }
    let aff = jsv::n(g(Some(c), "affection"));
    let warmed = jsv::max(0.0, jsv::min(AFFECTION_MAX - aff, jsv::n0(n).trunc()));
    jsv::set(c, "affection", jsv::num(aff + warmed));
    if let (true, Some(deed), true) = (warmed > 0.0, deed.filter(|d| !d.is_empty()), jsv::is_int(day)) {
        let mut d = match g(Some(c), "deeds") {
            Some(Value::Object(m)) => Value::Object(m.clone()),
            _ => json!({}),
        };
        jsv::set(&mut d, deed, day.cloned().unwrap_or(Value::Null));
        jsv::set(c, "deeds", d);
    }
    json!({ "warmed": jsv::num(warmed), "affection": jsv::num(aff + warmed) })
}

/// `deedDoneOn(courtship, kind, day)`: whether `kind` warmed this courtship on `day` or later.
pub fn deed_done_on(courtship: Option<&Value>, kind: &str, day: f64) -> bool {
    let d = g(g(courtship, "deeds"), kind);
    jsv::is_int(d) && jsv::n(d) >= day
}

/// `propose(member, residentId)`: at full affection, the two are betrothed. Answers whether it was taken.
pub fn propose(member: &mut Value, resident_id: &str) -> bool {
    let Some(c) = member.get_mut("courting").and_then(|c| c.get_mut(resident_id)) else { return false };
    if !jsv::truthy(Some(c)) || jsv::n(g(Some(c), "affection")) < AFFECTION_MAX || jsv::truthy(g(Some(c), "betrothed"))
    {
        return false;
    }
    jsv::set(c, "betrothed", json!(true));
    true
}

/// `betrothalOf(member)`: `(residentId, courtship)`, or none.
pub fn betrothal_of(member: &Value) -> Option<(String, Value)> {
    let Some(Value::Object(m)) = g(Some(member), "courting") else { return None };
    let mut keys: Vec<&String> = dfo_items::js::js_key_order(m);
    keys.retain(|k| jsv::truthy(g(m.get(*k), "betrothed")));
    keys.first().map(|k| ((*k).clone(), m[*k].clone()))
}

/// `forgetCourtship(member, residentId)`.
pub fn forget_courtship(member: &mut Value, resident_id: &str) {
    if let Some(c) = member.get_mut("courting") {
        if jsv::truthy(g(Some(c), resident_id)) {
            jsv::del(c, resident_id);
        }
    }
}

/// `wed(family, member, res, at, { takeName })`: the resident made a person of the house, wed to the member. Answers
/// the spouse's index, or none (one of the house already).
pub fn wed(family: &mut Value, member: usize, res: &Value, at: Value, take_name: bool) -> Option<usize> {
    let rid = jsv::s_raw(g(Some(res), "id"));
    if resident_in_house(family, Some(&json!(rid))) {
        return None;
    }
    let id = take_next_id(family);
    let mut s = new_person(id.clone());
    let (given, own) = split_name(g(Some(res), "name"));
    let surname = if take_name { g(Some(family), "surname").cloned().unwrap_or(Value::Null) } else { json!(own) };
    let r = Some(res);
    jsv::set(&mut s, "kind", json!("resident"));
    jsv::set(&mut s, "residentId", json!(rid));
    jsv::set(&mut s, "given", json!(given));
    jsv::set(&mut s, "surname", surname);
    jsv::set(&mut s, "gender", json!(if jsv::str_of(g(r, "sex")) == Some("female") { "female" } else { "male" }));
    jsv::set(
        &mut s,
        "race",
        if is_race(g(r, "race")) { g(r, "race").cloned().unwrap_or(Value::Null) } else { json!("Breton") },
    );
    jsv::set(&mut s, "residentFace", g(r, "face").filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null));
    let m = &family["people"][member];
    jsv::set(&mut s, "gen", json!(jsv::i(g(Some(m), "gen"))));
    jsv::set(&mut s, "spouse", g(Some(m), "id").cloned().unwrap_or(Value::Null));
    jsv::set(&mut s, "wedAt", at.clone());
    let mp = jsv::person_mut(family, member);
    jsv::set(mp, "spouse", id);
    jsv::set(mp, "wedAt", at);
    jsv::set(mp, "courting", json!({}));
    if let Some(Value::Array(people)) = family.get_mut("people") {
        for p in people.iter_mut() {
            forget_courtship(p, &rid);
        }
    }
    let map_id =
        [g(r, "mapId"), g(r, "town")].into_iter().find(|v| !jsv::nullish(*v)).flatten().cloned().unwrap_or(json!(0));
    jsv::set(&mut s, "mapId", map_id);
    family["people"].as_array_mut()?.push(s);
    touch(family);
    Some(family["people"].as_array()?.len() - 1)
}

/// `wedPlayer(family, member, card, sid, at)`: another player's character wed to the member, as a person of kind
/// 'player'. Answers the spouse's index.
pub fn wed_player(family: &mut Value, member: usize, card: &Value, sid: &Value, at: Value) -> usize {
    let id = take_next_id(family);
    let mut s = new_person(id.clone());
    let c = Some(card);
    let (given, own) = split_name(g(c, "name"));
    let house = read_house(g(c, "house"));
    jsv::set(&mut s, "kind", json!("player"));
    jsv::set(&mut s, "given", g(Some(&house), "hc").filter(|v| !v.is_null()).cloned().unwrap_or(json!(given)));
    jsv::set(&mut s, "surname", g(Some(&house), "hn").filter(|v| !v.is_null()).cloned().unwrap_or(json!(own)));
    jsv::set(&mut s, "gender", json!(if jsv::str_of(g(c, "gender")) == Some("female") { "female" } else { "male" }));
    jsv::set(
        &mut s,
        "race",
        if is_race(g(c, "race")) { g(c, "race").cloned().unwrap_or(Value::Null) } else { json!("Breton") },
    );
    let face = g(c, "face");
    jsv::set(
        &mut s,
        "face",
        if jsv::is_int(face) && jsv::n(face) >= 0.0 { face.cloned().unwrap_or(json!(0)) } else { json!(0) },
    );
    let m = &family["people"][member];
    jsv::set(&mut s, "gen", json!(jsv::i(g(Some(m), "gen"))));
    jsv::set(&mut s, "spouse", g(Some(m), "id").cloned().unwrap_or(Value::Null));
    jsv::set(&mut s, "wedAt", at.clone());
    jsv::set(
        &mut s,
        "realm",
        json!({ "sid": jsv::s_raw(Some(sid)), "player": jsv::s(g(c, "player")), "char": jsv::s(g(c, "char")), "house": house }),
    );
    let mp = jsv::person_mut(family, member);
    jsv::set(mp, "spouse", id);
    jsv::set(mp, "wedAt", at);
    jsv::set(mp, "courting", json!({}));
    if let Some(a) = family["people"].as_array_mut() {
        a.push(s);
    }
    touch(family);
    family["people"].as_array().map_or(0, |a| a.len() - 1)
}

/// `unionSpouse(family, sid)`: the person a union recorded, or none.
pub fn union_spouse(family: &Value, sid: &Value) -> Option<usize> {
    jsv::list(Some(family), "people").iter().position(|p| {
        jsv::str_of(g(Some(p), "kind")) == Some("player") && jsv::strict_eq(g(g(Some(p), "realm"), "sid"), Some(sid))
    })
}

/// `playerSpouseLost(family, spouse, at, why)`: a union the realm ended. Answers whether it changed anything.
pub fn player_spouse_lost(family: &mut Value, spouse: Option<usize>, at: Value, why: &str) -> bool {
    let Some(s) = spouse else { return false };
    let p = &family["people"][s];
    if jsv::str_of(g(Some(p), "kind")) != Some("player") || jsv::truthy(g(Some(p), "died")) {
        return false;
    }
    let cause = if why == "gone" { "gone" } else { "fell" };
    jsv::set(jsv::person_mut(family, s), "died", json!({ "at": at, "cause": cause, "place": null, "by": null }));
    touch(family);
    true
}

/// `childrenTogether(family, member, spouse)`: the children the two have had together in this house.
pub fn children_together(family: &Value, member: &Value, spouse: &Value) -> usize {
    let (m, s) = (g(Some(member), "id"), g(Some(spouse), "id"));
    jsv::list(Some(family), "people")
        .iter()
        .filter(|p| {
            let pp = jsv::list(Some(p), "parents");
            jsv::kind(p) == "member" && jsv::has(pp, m) && jsv::has(pp, s)
        })
        .count()
}

/// `childStep(family, member, { day, rng, at, settings })`: every CHILD_DAYS days, CHILD_CHANCE of a child while both
/// live. Answers the child's index, or none.
pub fn child_step(family: &mut Value, member: usize, day: f64, b: &mut Birth) -> Option<usize> {
    let s = spouse_of(family, member)?;
    if !is_alive(Some(&family["people"][member])) {
        return None;
    }
    let cd = g(Some(&family["people"][member]), "childDay").cloned();
    if jsv::nullish(cd.as_ref()) {
        jsv::set(jsv::person_mut(family, member), "childDay", jsv::num(day));
        touch(family);
        return None;
    }
    let from = jsv::n(cd.as_ref());
    if day - from < CHILD_DAYS {
        return None;
    }
    jsv::set(
        jsv::person_mut(family, member),
        "childDay",
        jsv::num(from + CHILD_DAYS * ((day - from) / CHILD_DAYS).floor()),
    );
    touch(family);
    let together = children_together(family, &family["people"][member], &family["people"][s]);
    if together >= CHILDREN_MAX || (b.rng)().partial_cmp(&CHILD_CHANCE) != Some(std::cmp::Ordering::Less) {
        return None;
    }
    let mid = g(Some(&family["people"][member]), "id").cloned();
    let (ix, _, _) = add_child(family, mid.as_ref(), b);
    jsv::set(jsv::person_mut(family, ix), "minor", json!(true));
    Some(ix)
}

/// MARRIAGE_TEXT: the lines a resident answers with.
pub mod text {
    use super::*;
    /// `courted(name, affection)`.
    pub fn courted(name: &str, affection: f64) -> String {
        if affection >= AFFECTION_MAX {
            format!("{name} takes your hand. \"If you have a question for me, ask it.\"")
        } else if affection >= 67.0 {
            format!("{name} laughs, and walks with you a while. \"Come back tomorrow.\"")
        } else if affection >= 34.0 {
            format!("{name} smiles. \"I like your company. Come and find me again.\"")
        } else {
            format!("{name} looks at you a long moment. \"You're kind. We'll see.\"")
        }
    }
    pub fn again(name: &str) -> String {
        format!("{name} smiles. \"You've had my day already. Tomorrow.\"")
    }
    pub fn cooled(name: &str) -> String {
        jsv::t("{name} stiffens. \"That is no way to ask me. Another day.\"", &[("name", json!(name))])
    }
    fn in_town(town: &str) -> String {
        if town.is_empty() {
            String::new()
        } else {
            format!(" in {town}")
        }
    }
    pub fn accepted(name: &str, town: &str) -> String {
        format!("{name} says yes. \"Meet me at the temple{}, and we'll be wed.\"", in_town(town))
    }
    pub fn wedding(town: &str) -> String {
        format!("\"The temple{} is waiting on us - walk in, and we'll be wed.\"", in_town(town))
    }
    pub fn family(n: usize) -> String {
        if n == 0 {
            return "\"All is well at home. Come back to me safe.\"".into();
        }
        let who = if n == 1 {
            "little one is".to_string()
        } else {
            format!("{} children are", COUNT_WORDS.get(n).unwrap_or(&"many"))
        };
        format!("\"The {who} well. Come home when you can.\"")
    }
    pub fn ask(name: &str) -> String {
        format!("Be wed to {name} here, before the gods?")
    }
    pub fn wed(name: &str, house: Option<&Value>) -> String {
        let h = house_word(house);
        let of = if h.is_empty() { String::new() } else { format!(" of {h}") };
        format!("You and {name} are wed. {name} is of the house{of} now.")
    }
    pub fn child(name: &str, spouse: &str) -> String {
        format!("A child is born to you and {spouse}: {name}.")
    }
    pub fn lost(name: &str) -> String {
        format!("Word reaches you: {name} is dead.")
    }
    pub fn wed_player(name: &str) -> String {
        format!("You and {name} are wed, before the gods. Each of you keeps your own house.")
    }
    pub fn gone(name: &str) -> String {
        format!("Word reaches you: {name} has gone from the realm.")
    }
}

/// `childLine(child, spouse)`: the child's announcement.
pub fn child_line(child: &Value, spouse: &Value) -> String {
    let name = full_name_of(&jsv::s_raw(g(Some(child), "given")), &jsv::s(g(Some(child), "surname")));
    text::child(&name, &jsv::s_raw(g(Some(spouse), "given")))
}
