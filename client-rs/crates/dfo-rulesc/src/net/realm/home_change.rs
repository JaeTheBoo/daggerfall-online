//! What a realm character's home did to its save and tells the page (`src/net/realm/homeChange.js`): a numbered change of
//! uses (`u`), shifts (`d`), coin (`c`) and paper (`p`), and pieces dropped, put back or added. The home and the page
//! place a change alike.

use serde_json::{json, Map, Value};

use crate::js::{js_key_order, strict_eq, to_number};
use crate::net::v::{is_safe, num, rec};
use crate::systems::item::possessed_items::{possessed_item_list_paths, possessed_item_lists, ListAt};

/// DFU's clamp on a skill's uses.
pub const USES_CLAMP: f64 = 20_000.0;
/// Where a skill that may pass 100 starts to, and where it stops.
pub const SKILL_PASS: f64 = 100.0;
pub const SKILL_TOP: f64 = 200.0;
const SLOTS: f64 = 35.0;
/// The most one change moves a slot by.
pub const CHANGE_MOST: f64 = 1_000_000.0;
/// The most one change moves coin or paper by.
pub const GOLD_CHANGE_MOST: f64 = 1_000_000_000.0;
const COINS_TEMPLATE: f64 = 276.0;
const LETTER_TEMPLATE: f64 = 275.0;
/// The most changes a home keeps told and unheard.
pub const TOLD_MAX: usize = 64;
/// The most pieces one change names.
pub const CHANGE_PIECES_MOST: usize = 32;

fn slot_ok(s: &str) -> bool {
    (1..=2).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit()) && s.parse::<f64>().is_ok_and(|n| n < SLOTS)
}
fn safe(v: Option<&Value>) -> Option<f64> {
    is_safe(v).then(|| v.and_then(Value::as_f64)).flatten()
}
fn whole(v: Option<&Value>) -> bool {
    safe(v).is_some_and(|n| n >= 0.0)
}
fn number(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).filter(|n| n.is_finite()).unwrap_or(0.0)
}
fn plus(v: Option<&Value>) -> f64 {
    safe(v).filter(|n| *n > 0.0).unwrap_or(0.0)
}
fn undef(ch: &Map<String, Value>, k: &str) -> bool {
    !ch.contains_key(k)
}

/// `usesValid(u)`: uses by slot, each a count past 0.
pub fn uses_valid(u: Option<&Value>) -> bool {
    rec(u).is_some_and(|m| {
        m.iter().all(|(s, n)| slot_ok(s) && safe(Some(n)).is_some_and(|n| n > 0.0 && n <= CHANGE_MOST))
    })
}
/// `shiftsValid(d)`: shifts by slot, each a whole number but 0.
pub fn shifts_valid(d: Option<&Value>) -> bool {
    rec(d).is_some_and(|m| {
        m.iter().all(|(s, n)| slot_ok(s) && safe(Some(n)).is_some_and(|n| n != 0.0 && n.abs() <= CHANGE_MOST))
    })
}
fn gold_move(v: Option<&Value>) -> bool {
    safe(v).is_some_and(|n| n != 0.0 && n.abs() <= GOLD_CHANGE_MOST)
}
/// `goldIn(ch)`: whether `ch` moves gold.
pub fn gold_in(ch: Option<&Value>) -> bool {
    rec(ch).is_some_and(|m| gold_move(m.get("c")) || gold_move(m.get("p")))
}

fn id_ok(u: Option<&Value>) -> bool {
    u.and_then(Value::as_str)
        .is_some_and(|u| u.len() == 16 && u.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}
fn pieces_part(v: Option<&Value>, each: impl Fn(&Value) -> bool) -> bool {
    v.and_then(Value::as_array).is_some_and(|a| !a.is_empty() && a.len() <= CHANGE_PIECES_MOST && a.iter().all(each))
}

/// `changeValid(ch)`: its number, and uses, shifts, gold, or pieces dropped, put back or added.
pub fn change_valid(ch: Option<&Value>) -> bool {
    let Some(m) = rec(ch) else { return false };
    if !whole(m.get("n")) || number(m.get("n")) < 1.0 {
        return false;
    }
    if ["a", "u", "d", "c", "p", "x", "b", "m"].iter().all(|k| undef(m, k)) {
        return false;
    }
    let laid = |it: &Value| {
        it.as_object().is_some_and(|o| {
            id_ok(o.get("uid"))
                || (!o.contains_key("uid") && whole(o.get("stackCount")) && number(o.get("stackCount")) > 0.0)
        })
    };
    let by_id = |it: &Value| it.as_object().is_some_and(|o| id_ok(o.get("uid")));
    (undef(m, "a") || pieces_part(m.get("a"), laid))
        && (undef(m, "x") || pieces_part(m.get("x"), |u| id_ok(Some(u))))
        && (undef(m, "b") || pieces_part(m.get("b"), by_id))
        && (undef(m, "m") || pieces_part(m.get("m"), by_id))
        && (undef(m, "u") || uses_valid(m.get("u")))
        && (undef(m, "d") || shifts_valid(m.get("d")))
        && (undef(m, "c") || gold_move(m.get("c")))
        && (undef(m, "p") || gold_move(m.get("p")))
}

fn is_coins(it: &Value) -> bool {
    it.get("group").and_then(Value::as_str) == Some("Currency")
        && it.get("templateIndex").and_then(Value::as_f64) == Some(COINS_TEMPLATE)
}
fn is_letter(it: &Value) -> bool {
    it.get("templateIndex").and_then(Value::as_f64) == Some(LETTER_TEMPLATE)
}

/// `countGold(save)`: the gold a save holds, coin and paper apart, over the lists it holds.
pub fn count_gold(save: &Value) -> (f64, f64) {
    let mut c = plus(save.get("goldPieces"));
    let mut p = 0.0;
    if !save.is_object() {
        return (c, p);
    }
    for list in possessed_item_lists(save, true) {
        for it in &list {
            if is_coins(it) {
                c += plus(it.get("stackCount"));
            } else if is_letter(it) {
                p += plus(it.get("value"));
            }
        }
    }
    (c, p)
}

fn light(t: &Map<String, Value>) -> Option<f64> {
    safe(t.get("lightSourceIndex")).filter(|n| *n >= 0.0)
}

/// `placeGold`: coin in to the purse, coin out from the purse then the piles; paper in as one letter at the pack's
/// front, paper out from the pack's letters in order. Answers what could not be placed.
fn place_gold(target: &mut Value, c: f64, p: f64) -> (f64, f64) {
    let (mut rest_c, mut rest_p) = (0.0, 0.0);
    let purse = plus(target.get("goldPieces"));
    let cv = Some(json!(c));
    let pv = Some(json!(p));
    if gold_move(cv.as_ref()) && c > 0.0 {
        target["goldPieces"] = num(purse + c);
    } else if gold_move(cv.as_ref()) {
        let mut owed = -c;
        let take = purse.min(owed);
        target["goldPieces"] = num(purse - take);
        owed -= take;
        let lists = if owed > 0.0 { possessed_item_list_paths(target, true) } else { Vec::new() };
        for at in lists {
            match at {
                ListAt::List(path) => {
                    let mut i = 0;
                    while owed > 0.0 {
                        let Some(list) = target.pointer_mut(&path).and_then(Value::as_array_mut) else { break };
                        let Some(it) = list.get_mut(i) else { break };
                        if is_coins(it) {
                            let have = plus(it.get("stackCount"));
                            let t = have.min(owed);
                            owed -= t;
                            if t >= have {
                                list.remove(i);
                                if path == "/items" {
                                    drop_light(target, i);
                                }
                                continue;
                            }
                            it["stackCount"] = num(have - t);
                        }
                        i += 1;
                    }
                }
                // a list of single pieces is a fresh array in the JS: a pile taken whole stays where it lies
                ListAt::Pieces(paths) => {
                    for path in paths {
                        if owed <= 0.0 {
                            break;
                        }
                        let Some(it) = target.pointer_mut(&path) else { continue };
                        if !is_coins(it) {
                            continue;
                        }
                        let have = plus(it.get("stackCount"));
                        let t = have.min(owed);
                        owed -= t;
                        if t < have {
                            it["stackCount"] = num(have - t);
                        }
                    }
                }
            }
        }
        rest_c = if owed != 0.0 { -owed } else { 0.0 };
    }
    let Some(t) = target.as_object_mut() else { return (rest_c, rest_p) };
    if gold_move(pv.as_ref()) && p > 0.0 {
        if !t.get("items").is_some_and(Value::is_array) {
            t.insert("items".into(), json!([]));
        }
        if let Some(items) = t.get_mut("items").and_then(Value::as_array_mut) {
            let letter = json!({ "group": "MiscItems", "templateIndex": 275, "name": "Letter of Credit", "value": num(p), "stackCount": 1 });
            items.insert(0, letter);
        }
        if let Some(l) = light(t) {
            t.insert("lightSourceIndex".into(), num(l + 1.0));
        }
    } else if gold_move(pv.as_ref()) {
        let mut owed = -p;
        let mut i = 0;
        let mut dropped = Vec::new();
        if let Some(items) = t.get_mut("items").and_then(Value::as_array_mut) {
            while i < items.len() && owed > 0.0 {
                if !is_letter(&items[i]) {
                    i += 1;
                    continue;
                }
                let v = plus(items[i].get("value"));
                if owed < v {
                    items[i]["value"] = num(v - owed);
                    owed = 0.0;
                    break;
                }
                owed -= v;
                items.remove(i);
                dropped.push(i);
            }
        }
        for i in dropped {
            drop_light(target, i);
        }
        rest_p = if owed != 0.0 { -owed } else { 0.0 };
    }
    (rest_c, rest_p)
}

/// The lit light's index follows a piece out of the pack at `i`.
fn drop_light(target: &mut Value, i: usize) {
    if let Some(t) = target.as_object_mut() {
        if let Some(l) = light(t).filter(|l| *l > i as f64) {
            t.insert("lightSourceIndex".into(), num(l - 1.0));
        }
    }
}

/// `usesAfter(have, n, value, mayPass)`: a skill's uses after `n` more, by the tally's own branch.
pub fn uses_after(have: f64, n: f64, value: f64, may_pass: bool) -> f64 {
    if value >= SKILL_PASS && may_pass {
        return if value >= SKILL_TOP { have } else { have + n };
    }
    (have + n).min(USES_CLAMP)
}

/// What `placeChange` could not place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rest {
    pub u: Map<String, Value>,
    pub d: Map<String, Value>,
    pub c: f64,
    pub p: f64,
}

impl Rest {
    /// The JS's `{ u, d, c, p }`.
    pub fn to_value(&self) -> Value {
        json!({ "u": self.u, "d": self.d, "c": num(self.c), "p": num(self.p) })
    }
}

/// `placeChange(target, ch, only)`: change `ch` placed in `target` in place. `only` keeps the skills to those slots.
pub fn place_change(target: &mut Value, ch: Option<&Value>, only: Option<&[f64]>) -> Rest {
    let mut rest = Rest::default();
    let (Some(_), Some(chm)) = (target.as_object(), rec(ch)) else { return rest };
    if gold_in(ch) {
        (rest.c, rest.p) = place_gold(target, number(chm.get("c")), number(chm.get("p")));
    }
    let Some(t) = target.as_object_mut() else { return rest };
    if !t.get("skillUses").is_some_and(Value::is_array) {
        t.insert("skillUses".into(), json!([]));
    }
    let skills: Vec<Value> = t.get("skills").and_then(Value::as_array).cloned().unwrap_or_default();
    let mastered: Vec<Value> = t.get("masteredSkills").and_then(Value::as_array).cloned().unwrap_or_default();
    let Some(uses) = t.get_mut("skillUses").and_then(Value::as_array_mut) else { return rest };
    let slot = |uses: &mut Vec<Value>, s: &str| -> Option<usize> {
        let i: f64 = s.parse().ok()?;
        if only.is_some_and(|o| !o.contains(&i)) {
            return None;
        }
        let i = i as usize;
        while uses.len() <= i {
            uses.push(json!(0));
        }
        Some(i)
    };
    if uses_valid(chm.get("u")) {
        let u = rec(chm.get("u")).cloned().unwrap_or_default();
        for s in js_key_order(&u) {
            let n = number(u.get(s));
            let Some(i) = slot(uses, s) else { continue };
            let have = number(uses.get(i));
            let may = mastered.iter().any(|m| m.as_f64() == Some(i as f64));
            let after = uses_after(have, n, number(skills.get(i)), may);
            uses[i] = num(after);
            if after - have < n {
                rest.u.insert(s.clone(), num(n - (after - have)));
            }
        }
    }
    if shifts_valid(chm.get("d")) {
        let d = rec(chm.get("d")).cloned().unwrap_or_default();
        for s in js_key_order(&d) {
            let n = number(d.get(s));
            let Some(i) = slot(uses, s) else { continue };
            let have = number(uses.get(i));
            let after = (have + n).max(0.0);
            uses[i] = num(after);
            if after - have != n {
                rest.d.insert(s.clone(), num(n - (after - have)));
            }
        }
    }
    rest
}

/// `applyChange(save, ch, only)`: `save` with change `ch` placed, a fresh copy, and what could not be placed.
pub fn apply_change(save: Option<&Value>, ch: Option<&Value>, only: Option<&[f64]>) -> (Value, Rest) {
    let mut out = save.filter(|s| s.is_object()).cloned().unwrap_or_else(|| json!({}));
    let uses = save.and_then(|s| s.get("skillUses")).filter(|u| u.is_array()).cloned().unwrap_or_else(|| json!([]));
    out["skillUses"] = uses;
    let rest = place_change(&mut out, ch, only);
    (out, rest)
}

/// `weighedAlike(value, mastered, w)`: whether uses weighed at `w` (`[value, mastered 0|1]`) go into a skill the save
/// holds at `value`.
pub fn weighed_alike(value: f64, mastered: bool, w: Option<&Value>) -> bool {
    let Some(w) = w.and_then(Value::as_array) else { return value < SKILL_PASS };
    let (v, m) = (w.first(), w.get(1));
    if value < SKILL_PASS && crate::js::lt(v, Some(&json!(SKILL_PASS))) {
        return true;
    }
    strict_eq(v, Some(&num(value))) && (m.and_then(Value::as_f64) == Some(1.0)) == mastered
}

/// `changesAfter(tl, ca)`: the told changes after `ca`.
pub fn changes_after(tl: Option<&Value>, ca: f64) -> Vec<Value> {
    let list = tl.and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    list.iter().filter(|c| change_valid(Some(c)) && number(c.get("n")) > ca).cloned().collect()
}

/// `movedBy(changes)`: what `changes` move each slot by, uses and shifts together.
pub fn moved_by(changes: &[Value]) -> Map<String, Value> {
    let mut out = Map::new();
    for c in changes {
        for part in [c.get("u"), c.get("d")] {
            let Some(m) = rec(part) else { continue };
            for s in js_key_order(m) {
                let was = out.get(s).map_or(0.0, |v| to_number(Some(v)));
                out.insert(s.clone(), num(was + to_number(m.get(s))));
            }
        }
    }
    out
}

/// `goldMoved(changes)`: what `changes` move the gold by, coin and paper apart.
pub fn gold_moved(changes: &[Value]) -> (f64, f64) {
    let (mut c, mut p) = (0.0, 0.0);
    for ch in changes {
        if gold_move(ch.get("c")) {
            c += number(ch.get("c"));
        }
        if gold_move(ch.get("p")) {
            p += number(ch.get("p"));
        }
    }
    (c, p)
}

/// `toldOf(tl, tn)`: the told list as a save keeps it: valid changes numbered up to `tn`, the last TOLD_MAX.
pub fn told_of(tl: Option<&Value>, tn: f64) -> Vec<Value> {
    let list = tl.and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    let kept: Vec<Value> = list.iter().filter(|c| change_valid(Some(c)) && number(c.get("n")) <= tn).cloned().collect();
    kept[kept.len().saturating_sub(TOLD_MAX)..].to_vec()
}
