//! A realm character's owned copy (`src/net/realm/ownedFields.js`): the values of its save the server keeps, group by
//! group, the events that move them, and where a save differs from the copy. The copy is the JS's JSON shape.
//!
//! Left out: `applyOwn`, whose use events go in by `src/net/realm/ownUses.js` (it waits on src/systems/skills.js `skillUseGain`).

use std::collections::BTreeSet;

use serde_json::{json, Map, Value};

use crate::js::{number_to_string, stringify, template_string, units};
use crate::net::v::{is_safe, num, rec};
use crate::systems::item::item_ids::ledger_key_of;
use crate::systems::item::possessed_items::possessed_item_lists;

use super::held_groups::OWN_HELD_GROUPS;
use super::home_change::count_gold;
use super::kill_renown::kill_renown_ok;
use super::law_book::law_crime_ok;
use super::own_seats::{seat_event_valid, seat_nonce_ok, use_marks_valid, SEAT_EVENT_KINDS};
use super::piece_book_shape::piece_uid_ok;
use super::served_piece_law::{served_piece_valid, SERVED_PIECE_KINDS};

/// The copy's shape.
pub const OWN_V: f64 = 2.0;
/// The value groups, in the order their differences are said.
pub const OWN_GROUPS: [&str; 6] = ["gold", "items", "skills", "level", "spells", "standing"];
/// A group's modes.
pub const OWN_MODES: [&str; 3] = ["page", "measure", "server"];
/// The groups `server` may name.
pub const OWN_SERVER_GROUPS: [&str; 1] = ["skills"];
/// The events the game server sends.
pub const OWN_EVENT_KINDS: [&str; 12] =
    ["crime", "loot", "use", "kill", "death", "join", "leave", "pupil", "wear", "raised", "beside", "spent"];
/// The most differences one comparison lists in a group.
pub const OWN_DIFF_MAX: usize = 64;
/// The skills whose uses the measure leaves out, by id.
pub const OWN_UNMEASURED_USES: [usize; 12] = [1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 16];
/// A save's skill slots.
pub const OWN_SKILL_SLOTS: f64 = 35.0;
/// The most uses one event may count for one skill.
pub const OWN_USES_MAX: f64 = 10_000.0;

const STATS: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

fn safe(v: Option<&Value>) -> Option<f64> {
    is_safe(v).then(|| v.and_then(Value::as_f64)).flatten()
}
fn whole(v: Option<&Value>) -> bool {
    safe(v).is_some_and(|n| n >= 0.0)
}
fn int(v: Option<&Value>) -> f64 {
    safe(v).unwrap_or(0.0)
}
fn ints(a: Option<&Value>) -> Value {
    Value::Array(a.and_then(Value::as_array).map_or_else(Vec::new, |a| a.iter().map(|x| num(int(Some(x)))).collect()))
}
fn slots_of(a: Option<&Value>) -> Value {
    let mut s: Vec<f64> = Vec::new();
    for x in a.and_then(Value::as_array).into_iter().flatten() {
        if let Some(n) = safe(Some(x)).filter(|n| *n >= 0.0 && *n < OWN_SKILL_SLOTS) {
            if !s.contains(&n) {
                s.push(n);
            }
        }
    }
    dfo_js::sort_by(&mut s, |x, y| x - y);
    Value::Array(s.into_iter().map(num).collect())
}
fn defined(m: &Map<String, Value>, k: &str) -> bool {
    m.contains_key(k)
}
fn is(v: Option<&Value>, x: f64) -> bool {
    v.and_then(Value::as_f64) == Some(x)
}
fn zero_or(v: Option<&Value>) -> f64 {
    v.filter(|v| !v.is_null()).and_then(Value::as_f64).unwrap_or(0.0)
}

/// FNV-1a over a string's UTF-16 units, as 8 hex digits.
fn fnv(s: &str) -> String {
    let mut h: u32 = 0x811c_9dc5;
    for u in units(s) {
        h = (h ^ u32::from(u)).wrapping_mul(0x0100_0193);
    }
    format!("{h:08x}")
}

/// `heldGroupsOf(text)`: the held groups the relay's setting names `server`, in OWN_HELD_GROUPS' order.
pub fn held_groups_of(text: Option<&Value>) -> Vec<&'static str> {
    let words: Vec<String> =
        text_of(text).split(',').map(|w| w.split(':').map(crate::js::trim).collect::<Vec<_>>().join(":")).collect();
    OWN_HELD_GROUPS.iter().map(|(g, _)| *g).filter(|g| words.contains(&format!("{g}:server"))).collect()
}

fn text_of(text: Option<&Value>) -> String {
    match text {
        None | Some(Value::Null) => String::new(),
        v => template_string(v),
    }
}

fn held_word(w: &str) -> bool {
    let p: Vec<&str> = w.split(':').map(crate::js::trim).collect();
    p.len() == 2 && OWN_HELD_GROUPS.iter().any(|(g, _)| *g == p[0]) && (p[1] == "server" || p[1] == "page")
}

/// `pieceKeyOf(it)`: its ledger key when it has one, else its template and material.
pub fn piece_key_of(it: &Value) -> String {
    if let Some(k) = ledger_key_of(it) {
        return k;
    }
    let part = |k: &str| safe(it.get(k)).map_or_else(|| "-".into(), number_to_string);
    format!("t{}:{}", part("templateIndex"), part("material"))
}

/// `pieceCountOf(it)`: its stack, or one.
pub fn piece_count_of(it: &Value) -> f64 {
    safe(it.get("stackCount")).filter(|n| *n > 0.0).unwrap_or(1.0)
}

fn pieces_of(save: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    for list in possessed_item_lists(save, false) {
        for it in list.iter().filter(|it| it.is_object() || it.is_array()) {
            let k = piece_key_of(it);
            let was = zero_or(out.get(&k));
            out.insert(k, num(was + piece_count_of(it)));
        }
    }
    out
}

fn spells_of(save: &Value) -> Value {
    let keys: BTreeSet<String> = save
        .get("spells")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|sp| {
            if let Some(n) = safe(Some(sp)) {
                Some(format!("i{}", number_to_string(n)))
            } else {
                sp.is_object().then(|| format!("c{}", fnv(&stringify(sp))))
            }
        })
        .collect();
    json!(keys)
}

fn standing_of(save: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    let f = save.get("factionRep");
    let (Some(ids), Some(rep)) = (
        f.and_then(|f| f.get("ids")).and_then(Value::as_array),
        f.and_then(|f| f.get("rep")).and_then(Value::as_array),
    ) else {
        return out;
    };
    for (i, id) in ids.iter().enumerate() {
        if let Some(id) = safe(Some(id)) {
            out.insert(format!("f{}", number_to_string(id)), num(int(rep.get(i))));
        }
    }
    out
}

/// `ownOf(save)`: the owned copy of a save.
pub fn own_of(save: &Value) -> Value {
    let (c, p) = count_gold(save);
    let stats: Map<String, Value> =
        STATS.iter().map(|k| ((*k).into(), num(int(save.get("stats").and_then(|s| s.get(*k)))))).collect();
    json!({
        "v": 2,
        "gold": { "c": num(c), "p": num(p) },
        "items": pieces_of(save),
        "skills": { "val": ints(save.get("skills")), "uses": ints(save.get("skillUses")), "ma": slots_of(save.get("masteredSkills")) },
        "level": { "level": num(int(save.get("level"))), "hp": num(int(save.get("maxHealth"))), "stats": stats },
        "spells": spells_of(save),
        "standing": standing_of(save),
        "seen": { "kills": 0, "deaths": 0 },
    })
}

/// `ownValid(own)`: whether a stored copy is one this file reads.
pub fn own_valid(own: Option<&Value>) -> bool {
    let Some(o) = rec(own) else { return false };
    let r = |v: Option<&Value>| rec(v).is_some();
    let arr = |v: Option<&Value>| v.is_some_and(Value::is_array);
    let sk = o.get("skills");
    is(o.get("v"), OWN_V)
        && OWN_GROUPS.iter().all(|g| o.contains_key(*g))
        && r(o.get("gold"))
        && r(o.get("items"))
        && r(sk)
        && arr(sk.and_then(|s| s.get("val")))
        && arr(sk.and_then(|s| s.get("uses")))
        && r(o.get("level"))
        && arr(o.get("spells"))
        && r(o.get("standing"))
        && r(o.get("seen"))
}

fn slot_word(s: &str) -> bool {
    (1..=2).contains(&s.len())
        && s.bytes().all(|b| b.is_ascii_digit())
        && s.parse::<f64>().is_ok_and(|n| n < OWN_SKILL_SLOTS)
}

/// `ownEventValid(ev)`: a loot take, skill uses, a kill, a death, a seat's word, a worn set, a raise, a mate's kill,
/// a spent wear, a crime, or a served piece.
pub fn own_event_valid(ev: Option<&Value>) -> bool {
    let Some(e) = rec(ev) else { return false };
    let ev = ev.unwrap_or(&Value::Null);
    let k = e.get("k").and_then(Value::as_str).unwrap_or("");
    if SERVED_PIECE_KINDS.contains(&k) && e.get("k").is_some_and(Value::is_string) {
        return served_piece_valid(Some(ev));
    }
    if !e.get("k").is_some_and(Value::is_string) || !OWN_EVENT_KINDS.contains(&k) {
        return false;
    }
    let g = |key: &str| e.get(key);
    let hm_ok = !defined(e, "hm") || is(g("hm"), 1.0);
    match k {
        "loot" => {
            if g("item").is_none_or(Value::is_null) {
                whole(g("gold")) && int(g("gold")) > 0.0
            } else {
                rec(g("item")).is_some() && int(g("gold")) == 0.0
            }
        }
        "use" => {
            let u = rec(g("u"));
            u.is_some_and(|u| {
                !u.is_empty()
                    && u.iter().all(|(s, n)| {
                        slot_word(s) && whole(Some(n)) && int(Some(n)) > 0.0 && int(Some(n)) <= OWN_USES_MAX
                    })
            }) && use_marks_valid(ev)
        }
        "kill" => {
            if !hm_ok {
                return false;
            }
            if defined(e, "tg") && !safe(g("tg")).is_some_and(|t| t > 0.0) {
                return false;
            }
            kill_renown_ok(Some(ev))
                && whole(g("t"))
                && whole(g("l"))
                && dfo_events::board::kill_law::event_kill_fields_ok(ev)
        }
        "beside" => whole(g("t")) && whole(g("l")) && hm_ok,
        _ if SEAT_EVENT_KINDS.contains(&k) => seat_event_valid(ev),
        "wear" => dfo_sheet::sheet_slice::worn_list_ok(g("worn").unwrap_or(&Value::Null)) && seat_nonce_ok(g("n")),
        "spent" => g("u").is_some_and(piece_uid_ok) && whole(g("c")) && whole(g("w")) && int(g("w")) < int(g("c")),
        "crime" => law_crime_ok(g("c")) && (!defined(e, "w") || is(g("w"), 1.0)),
        _ => true,
    }
}

fn shift_counts(to: &mut Value, a: Option<&Value>, b: Option<&Value>) {
    let (Some(a), Some(b)) = (rec(a), rec(b)) else { return };
    let Some(to) = to.as_object_mut() else { return };
    let mut keys: Vec<&String> = a.keys().collect();
    keys.extend(b.keys().filter(|k| !a.contains_key(*k)));
    for k in keys {
        let n = zero_or(to.get(k)) + zero_or(a.get(k)) - zero_or(b.get(k));
        if n == 0.0 {
            to.remove(k);
        } else {
            to.insert(k.clone(), num(n));
        }
    }
}

fn shift_list(to: &mut Value, a: Option<&Value>, b: Option<&Value>) {
    let empty = Vec::new();
    let a = a.and_then(Value::as_array).unwrap_or(&empty);
    let b = b.and_then(Value::as_array).unwrap_or(&empty);
    let Some(to) = to.as_array_mut() else { return };
    let n = to.len().max(a.len()).max(b.len());
    to.resize(n, Value::Null);
    for (i, x) in to.iter_mut().enumerate() {
        *x = num(zero_or(Some(x)) + zero_or(a.get(i)) - zero_or(b.get(i)));
    }
}

fn list_of(v: Option<&Value>) -> Vec<Value> {
    v.and_then(Value::as_array).cloned().unwrap_or_default()
}

/// The set `own` moved by what `after` added over `before` and dropped from it, sorted by `cmp`.
fn shift_set(own: &mut Vec<Value>, after: &[Value], before: &[Value], cmp: fn(&Value, &Value) -> f64) {
    let mut set: Vec<Value> = Vec::new();
    for x in own.iter() {
        if !set.contains(x) {
            set.push(x.clone());
        }
    }
    for x in after.iter().filter(|x| !before.contains(x)) {
        if !set.contains(x) {
            set.push(x.clone());
        }
    }
    set.retain(|x| !(before.contains(x) && !after.contains(x)));
    dfo_js::sort_by(&mut set, cmp);
    *own = set;
}

/// `ownShift(own, before, after)`: what an act changed, applied to the copy in place.
pub fn own_shift(own: &mut Value, before: &Value, after: &Value) {
    let at = |v: &Value, p: &str| v.pointer(p).cloned();
    for p in ["/gold/c", "/gold/p", "/level/level", "/level/hp"] {
        let d = zero_or(at(after, p).as_ref()) - zero_or(at(before, p).as_ref());
        if let Some(x) = own.pointer_mut(p) {
            *x = num(zero_or(Some(x)) + d);
        }
    }
    if let Some(to) = own.get_mut("items") {
        shift_counts(to, after.get("items"), before.get("items"));
    }
    for p in ["/skills/val", "/skills/uses"] {
        if let Some(to) = own.pointer_mut(p) {
            shift_list(to, after.pointer(p), before.pointer(p));
        }
    }
    if let Some(sk) = own.get_mut("skills").and_then(Value::as_object_mut) {
        let mut ma = list_of(sk.get("ma"));
        // `(x, y) => x - y`
        let num_cmp = |x: &Value, y: &Value| crate::js::to_number(Some(x)) - crate::js::to_number(Some(y));
        shift_set(&mut ma, &list_of(after.pointer("/skills/ma")), &list_of(before.pointer("/skills/ma")), num_cmp);
        sk.insert("ma".into(), Value::Array(ma));
    }
    if let Some(to) = own.pointer_mut("/level/stats") {
        shift_counts(to, after.pointer("/level/stats"), before.pointer("/level/stats"));
    }
    if let Some(o) = own.as_object_mut() {
        let mut spells = list_of(o.get("spells"));
        let str_cmp =
            |x: &Value, y: &Value| units(x.as_str().unwrap_or("")).cmp(&units(y.as_str().unwrap_or(""))) as i8 as f64;
        shift_set(&mut spells, &list_of(after.get("spells")), &list_of(before.get("spells")), str_cmp);
        o.insert("spells".into(), Value::Array(spells));
    }
    if let Some(to) = own.get_mut("standing") {
        shift_counts(to, after.get("standing"), before.get("standing"));
    }
}

/// One difference: the group, the value's name, as the copy holds it and as the page sent it.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnDiff {
    pub g: &'static str,
    pub k: String,
    pub own: Value,
    pub page: Value,
}

/// `ownDiff(own, save)`: where a save differs from the copy, OWN_DIFF_MAX at most a group, `more` the rest.
pub fn own_diff(own: &Value, save: &Value) -> (Vec<OwnDiff>, Map<String, Value>) {
    let page = own_of(save);
    let mut diffs = Vec::new();
    let mut more = Map::new();
    let mut counts = |g: &'static str, a: Map<String, Value>, b: Map<String, Value>| {
        let zero = json!(0);
        let val = |m: &Map<String, Value>, k: &str| {
            m.get(k).filter(|v| !v.is_null()).cloned().unwrap_or_else(|| zero.clone())
        };
        let mut keys: Vec<String> = a.keys().chain(b.keys().filter(|k| !a.contains_key(*k))).cloned().collect();
        keys.retain(|k| !crate::js::strict_eq(Some(&val(&a, k)), Some(&val(&b, k))));
        keys.sort_by_key(|k| units(k));
        for k in keys.iter().take(OWN_DIFF_MAX) {
            diffs.push(OwnDiff { g, k: k.clone(), own: val(&a, k), page: val(&b, k) });
        }
        if keys.len() > OWN_DIFF_MAX {
            more.insert(g.into(), json!(keys.len() - OWN_DIFF_MAX));
        }
    };
    let obj = |v: Option<&Value>| rec(v).cloned().unwrap_or_default();
    let skills = |o: &Value| {
        let mut m = Map::new();
        for (i, n) in list_of(o.pointer("/skills/val")).into_iter().enumerate() {
            m.insert(format!("v{i}"), n);
        }
        for (i, n) in list_of(o.pointer("/skills/uses")).into_iter().enumerate() {
            if !OWN_UNMEASURED_USES.contains(&i) {
                m.insert(format!("u{i}"), n);
            }
        }
        m
    };
    let level = |o: &Value| {
        let mut m = Map::new();
        m.insert("level".into(), o.pointer("/level/level").cloned().unwrap_or(Value::Null));
        m.insert("hp".into(), o.pointer("/level/hp").cloned().unwrap_or(Value::Null));
        for (k, n) in obj(o.pointer("/level/stats")) {
            m.insert(format!("s.{k}"), n);
        }
        m
    };
    let held = |o: &Value| -> Map<String, Value> {
        list_of(o.get("spells")).iter().map(|k| (template_string(Some(k)), json!(1))).collect()
    };
    counts("gold", obj(own.get("gold")), obj(page.get("gold")));
    counts("items", obj(own.get("items")), obj(page.get("items")));
    counts("skills", skills(own), skills(&page));
    counts("level", level(own), level(&page));
    counts("spells", held(own), held(&page));
    counts("standing", obj(own.get("standing")), obj(page.get("standing")));
    (diffs, more)
}

/// `ownGroupsApart(held, copy)`: the value groups in which two saves differ, in OWN_GROUPS' order.
pub fn own_groups_apart(held: &Value, copy: &Value) -> Vec<&'static str> {
    let (diffs, _) = own_diff(&own_of(held), copy);
    OWN_GROUPS.iter().copied().filter(|g| diffs.iter().any(|d| d.g == *g)).collect()
}

/// `ownModeRefusal(text)`: why a value is no setting of the modes, or None when it is one.
pub fn own_mode_refusal(text: Option<&Value>) -> Option<String> {
    let mut text = text_of(text);
    let all: Vec<&str> = text.split(',').collect();
    let own: Vec<&str> = all.iter().copied().filter(|w| !held_word(w)).collect();
    if own.len() < all.len() {
        let j = own.join(",");
        text = if j.is_empty() { "page".into() } else { j };
    }
    let words: Vec<Vec<&str>> = text.split(',').map(|w| w.split(':').map(crate::js::trim).collect()).collect();
    let unheld = words.iter().any(|w| match w.get(1) {
        None => w[0] == "server",
        Some(m) => *m == "server" && !OWN_SERVER_GROUPS.contains(&w[0]),
    });
    if unheld {
        return Some(format!("ownMode's server is for {} alone, as group:server", OWN_SERVER_GROUPS.join(", ")));
    }
    let known = words.iter().all(|w| match w.len() {
        1 => OWN_MODES.contains(&w[0]),
        2 => OWN_GROUPS.contains(&w[0]) && OWN_MODES.contains(&w[1]),
        _ => false,
    });
    (!known).then(|| {
        format!("ownMode is {}, or group:mode pairs between commas ({})", OWN_MODES.join(" or "), OWN_GROUPS.join(", "))
    })
}

/// `ownModesOf(text)`: each group's mode from the relay's setting, `page` where unnamed or unknown.
pub fn own_modes_of(text: Option<&Value>) -> Map<String, Value> {
    let mut out: Map<String, Value> = OWN_GROUPS.iter().map(|g| ((*g).into(), json!("page"))).collect();
    let text = text_of(text);
    for w in text.split(',').map(crate::js::trim).filter(|w| !w.is_empty()) {
        let (g, m) = match w.find(':') {
            Some(_) => {
                let mut p = w.split(':').map(crate::js::trim);
                (p.next().unwrap_or(""), p.next().unwrap_or(""))
            }
            None => ("*", w),
        };
        if m == "server" && !OWN_SERVER_GROUPS.contains(&g) {
            continue;
        }
        if !OWN_MODES.contains(&m) {
            continue;
        }
        if g == "*" {
            for k in OWN_GROUPS {
                out.insert(k.into(), json!(m));
            }
        } else if OWN_GROUPS.contains(&g) {
            out.insert(g.into(), json!(m));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_trimmed_as_js_trims() {
        let g = OWN_HELD_GROUPS[0].0;
        assert_eq!(held_groups_of(Some(&json!(format!("\u{feff}{g} : server\u{feff}")))), vec![g]);
        // U+0085 is no JS space
        assert!(held_groups_of(Some(&json!(format!("\u{85}{g}:server")))).is_empty());
    }
}
