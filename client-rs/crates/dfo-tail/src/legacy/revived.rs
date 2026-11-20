//! A death taken back (`src/systems/legacy/revived.js`): the stamp every copy of a line carries, and the merge's law
//! that drops the death, its remains and its Succession. The account service's as much as the client's.

use super::jsv::{self, g, Value};

/// How long a fall is held for a party's Resurrect, in seconds.
pub const REZ_HOLD_S: f64 = 90.0;

/// `revivedOf(p)`: the deaths taken back on a person - their `died.at`s - or none.
pub fn revived_of(p: Option<&Value>) -> Vec<f64> {
    jsv::list(p, "revived").iter().filter(|v| jsv::is_fin(Some(v))).filter_map(Value::as_f64).collect()
}

/// `stampRevived(person, diedAt)`: the death at `died_at` taken back, in place.
pub fn stamp_revived(person: &mut Value, died_at: f64) {
    if !jsv::truthy(Some(person)) || !died_at.is_finite() {
        return;
    }
    let had = revived_of(Some(person));
    if !had.contains(&died_at) {
        let mut next: Vec<Value> = had.into_iter().map(jsv::num).collect();
        next.push(jsv::num(died_at));
        jsv::set(person, "revived", Value::Array(next));
    }
}

fn back_of(family: &Value) -> Vec<(Option<Value>, Vec<f64>)> {
    let mut back: Vec<(Option<Value>, Vec<f64>)> = Vec::new();
    for p in jsv::list(Some(family), "people") {
        let at = revived_of(Some(p));
        if at.is_empty() {
            continue;
        }
        let id = g(Some(p), "id").cloned();
        match back.iter_mut().find(|(k, _)| jsv::strict_eq(k.as_ref(), id.as_ref())) {
            Some(slot) => slot.1 = at,
            None => back.push((id, at)),
        }
    }
    back
}

fn back_has(back: &[(Option<Value>, Vec<f64>)], id: Option<&Value>, at: f64) -> bool {
    back.iter().find(|(k, _)| jsv::strict_eq(k.as_ref(), id)).is_some_and(|(_, l)| l.contains(&at))
}

/// `dropRevived(family)`: every death a stamp takes back dropped - the person's `died`, its remains row and its
/// waiting Succession. In place; answers whether anything went.
pub fn drop_revived(family: &mut Value) -> bool {
    let back = back_of(family);
    if back.is_empty() {
        return false;
    }
    let mut n = 0;
    if let Some(Value::Array(people)) = family.get_mut("people") {
        for p in people.iter_mut() {
            let d = g(Some(p), "died");
            if jsv::truthy(d) && back_has(&back, g(Some(p), "id"), jsv::n(g(d, "at"))) {
                jsv::set(p, "died", Value::Null);
                n += 1;
            }
        }
    }
    if let Some(Value::Array(rows)) = family.get_mut("remains") {
        let before = rows.len();
        rows.retain(|r| !back_has(&back, g(Some(r), "of"), jsv::n(g(Some(r), "at"))));
        n += before - rows.len();
    }
    let pend = g(Some(family), "pending");
    if jsv::truthy(pend) && back_has(&back, g(pend, "fallenId"), jsv::n(g(pend, "at"))) {
        jsv::set(family, "pending", Value::Null);
        n += 1;
    }
    n > 0
}

/// `takeRevived(mine, other)`: the stamps `other` carries taken into `mine` person by person, and every death they
/// take back dropped from `mine`. In place; answers whether anything went.
pub fn take_revived(mine: &mut Value, other: Option<&Value>) -> bool {
    if !jsv::truthy(Some(mine)) {
        return false;
    }
    for o in jsv::list(other, "people") {
        let ix = jsv::last_ix(jsv::list(Some(mine), "people"), g(Some(o), "id"));
        if let Some(ix) = ix {
            for at in revived_of(Some(o)) {
                stamp_revived(jsv::person_mut(mine, ix), at);
            }
        }
    }
    drop_revived(mine)
}
