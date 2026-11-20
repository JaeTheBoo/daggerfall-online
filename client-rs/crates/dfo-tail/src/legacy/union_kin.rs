//! A child of two players' union as the other house hears of them (`src/systems/legacy/unionKin.js`): a person of kind
//! 'union' under the couple, never played there.

use super::family::{full_name_of, new_person, take_next_id, touch};
use super::jsv::{self, g, Value};
use super::law::{kin_card, UNION_KIN_MAX};
use super::leaf::house_word;
use super::revived::{drop_revived, revived_of, stamp_revived};
use super::tables::{is_race, race_id};
use serde_json::json;

/// `unionKinOf(family, sid)`: the children of union `sid` this house has heard of (their indices).
pub fn union_kin_of(family: &Value, sid: &Value) -> Vec<usize> {
    jsv::list(Some(family), "people")
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            jsv::str_of(g(Some(p), "kind")) == Some("union") && jsv::strict_eq(g(g(Some(p), "union"), "sid"), Some(sid))
        })
        .map(|(i, _)| i)
        .collect()
}

fn take_card(p: &mut Value, c: &Value) -> bool {
    let cc = Some(c);
    let race = if is_race(g(cc, "race")) { g(cc, "race").cloned() } else { g(Some(p), "race").cloned() };
    let or = |k: &str| if jsv::truthy(g(cc, k)) { g(cc, k).cloned() } else { g(Some(p), k).cloned() };
    let rid = race
        .as_ref()
        .and_then(Value::as_str)
        .and_then(race_id)
        .map(Value::from)
        .or_else(|| g(Some(p), "raceId").cloned());
    let next: [(&str, Option<Value>); 7] = [
        ("given", or("given")),
        ("surname", or("surname")),
        ("gender", g(cc, "gender").cloned()),
        ("race", race),
        ("raceId", rid),
        ("face", g(cc, "face").cloned()),
        ("minor", g(cc, "minor").cloned()),
    ];
    let mut changed = false;
    for (k, v) in next {
        if !jsv::strict_eq(g(Some(p), k), v.as_ref()) {
            match v {
                Some(v) => jsv::set(p, k, v),
                None => jsv::del(p, k),
            }
            changed = true;
        }
    }
    let house = g(cc, "house");
    if jsv::truthy(house) && !jsv::strict_eq(g(g(Some(p), "union"), "house"), house) {
        if let Some(u) = p.get_mut("union") {
            jsv::set(u, "house", house.cloned().unwrap_or(Value::Null));
        }
        changed = true;
    }
    for at in jsv::list(cc, "revived").iter().filter_map(Value::as_f64) {
        if !revived_of(Some(p)).contains(&at) {
            stamp_revived(p, at);
            changed = true;
        }
    }
    let d = g(cc, "died");
    if jsv::truthy(d) && !jsv::truthy(g(Some(p), "died")) && !revived_of(Some(p)).contains(&jsv::n(g(d, "at"))) {
        jsv::set(p, "died", json!({ "at": g(d, "at"), "cause": g(d, "cause"), "place": null, "by": null }));
        changed = true;
    }
    changed
}

/// `unionKinHeard(family, spouse, cards)`: the union's children as the realm says them, under the member and the
/// other player's character (`spouse`, an index). Answers `(added indices, changed)`.
pub fn union_kin_heard(family: &mut Value, spouse: usize, cards: &Value) -> (Vec<usize>, bool) {
    let mut added = Vec::new();
    let mut changed = false;
    let sp = family["people"][spouse].clone();
    let sid = g(g(Some(&sp), "realm"), "sid").cloned();
    let member = if jsv::truthy(sid.as_ref()) { jsv::person_ix(family, g(Some(&sp), "spouse")) } else { None };
    let (Some(m), Some(sid), Value::Array(cards)) = (member, sid, cards) else { return (added, changed) };
    let mv = family["people"][m].clone();
    for raw in cards.iter().take(UNION_KIN_MAX) {
        let c = kin_card(raw);
        if c.is_null() {
            continue;
        }
        let key = g(Some(&c), "key");
        let found = union_kin_of(family, &sid)
            .into_iter()
            .find(|&i| jsv::strict_eq(g(g(Some(&family["people"][i]), "union"), "key"), key));
        let ix = match found {
            Some(i) => i,
            None => {
                let id = take_next_id(family);
                let mut p = new_person(id.clone());
                jsv::set(&mut p, "kind", json!("union"));
                jsv::set(&mut p, "union", json!({ "sid": sid, "key": key, "house": g(Some(&c), "house") }));
                jsv::set(&mut p, "gen", json!(jsv::i(g(Some(&mv), "gen")) + 1));
                jsv::set(&mut p, "parents", json!([g(Some(&mv), "id"), g(Some(&sp), "id")]));
                jsv::set(&mut p, "born", g(Some(&c), "born").cloned().unwrap_or(Value::Null));
                if let Some(a) = family["people"].as_array_mut() {
                    a.push(p);
                }
                let ix = family["people"].as_array().map_or(0, |a| a.len() - 1);
                for par in [m, spouse] {
                    if let Some(Value::Array(kids)) = family["people"][par].get_mut("children") {
                        if !jsv::has(kids, Some(&id)) {
                            kids.push(id.clone());
                        }
                    }
                }
                added.push(ix);
                ix
            }
        };
        if take_card(jsv::person_mut(family, ix), &c) {
            changed = true;
        }
    }
    if drop_revived(family) {
        changed = true;
    }
    if !added.is_empty() || changed {
        touch(family);
    }
    (added, changed)
}

/// `raisedWord(p)`: the card's chip - the house that raises them.
pub fn raised_word(p: &Value) -> String {
    let house = house_word(g(g(Some(p), "union"), "house"));
    if house.is_empty() {
        "Raised in another house".into()
    } else {
        jsv::t("Raised in the house of {house}", &[("house", json!(house))])
    }
}

/// `kinBornLine(child, spouse)`: the HUD's word when this house first hears of such a child.
pub fn kin_born_line(child: &Value, spouse: &Value) -> String {
    let name = full_name_of(&jsv::s_raw(g(Some(child), "given")), &jsv::s(g(Some(child), "surname")));
    jsv::t(
        "Word reaches you: {child} is born to you and {spouse}.",
        &[("child", json!(name)), ("spouse", json!(jsv::s_raw(g(Some(spouse), "given"))))],
    )
}
