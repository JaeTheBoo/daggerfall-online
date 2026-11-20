//! A claim's room word (src/systems/roomLoot.js `validRoomWord`): the terms a container was rolled on, the base places
//! gone, the drawn-down counts, the stored pieces and their ids, the claims and puts heard, and the verdicts heard.
//!
//! The pieces in it (`b`, `s`, an `a` put's `it`) are items, and an item is judged by the game's item law
//! (src/systems/loot/loot.js `wireLootItem` and src/systems/item/itemLaw.js), which this crate does not hold: the
//! reader asks an [`ItemLaw`] for each one. The conformance tests pass the JS law's own verdicts.

use super::js::*;
use super::other::{LOOT_LIST_MAX, LOOT_STACK_MAX, ROOM_CLAIMS_MAX};
use serde_json::Value;

/// roomLoot.js `ROOM_LEVEL_MAX`.
pub const ROOM_LEVEL_MAX: f64 = 100.0;
/// roomLoot.js `ROOM_BASE_MAX`: the most base places a container has.
pub const ROOM_BASE_MAX: f64 = 255.0;
/// roomLoot.js `ROOM_ANSWERS_KEPT`: the most verdicts a word carries.
pub const ROOM_ANSWERS_KEPT: usize = 32;
/// The most a word's `n` (the members a room's roll is for) may be.
pub const ROOM_TERMS_N_MAX: f64 = 8.0;

/// What the item law makes of one record off the wire (loot.js `validLootList([record])`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemVerdict {
    /// No item this build reads (`null`): the word holding it is refused.
    NotAnItem,
    /// An item the law refuses (`[]`): it goes, the word stays, except where the word must hold it (`b`).
    Refused,
    /// An item (`[item]`).
    Item,
}

/// The game's item law, asked of every piece a room word carries.
pub trait ItemLaw {
    /// The verdict on `record`, a JSON object that is not an array (anything else is no item, before the law).
    fn judge(&self, record: &Value) -> ItemVerdict;
}

/// An item law that takes every record as an item.
///
/// shortcut: the item law (loot.js wireLootItem and the rows of itemLaw.js) is not ported, so a room word with a
/// forged piece passes here where the JS refuses it; port it with the loot crate and pass that law instead.
#[derive(Debug, Clone, Copy, Default)]
pub struct TrustItems;

impl ItemLaw for TrustItems {
    fn judge(&self, _: &Value) -> ItemVerdict {
        ItemVerdict::Item
    }
}

/// `validLootList([v])`: wireLootItem's first test, then the law.
fn one_item(v: Option<&Value>, law: &dyn ItemLaw) -> ItemVerdict {
    match v {
        Some(r @ Value::Object(_)) => law.judge(r),
        _ => ItemVerdict::NotAnItem,
    }
}

type V<'a> = Option<&'a Value>;

/// roomLoot.js `validRoomId`: `/^[A-Za-z0-9_.:-]{3,80}$/`.
pub fn room_id(v: V) -> bool {
    string(v).is_some_and(|s| {
        run_of(s, 3, 80, |c| {
            c.is_ascii_alphanumeric() || "_.:-".contains(c)
        })
    })
}
/// `x !== undefined && !Number.isFinite(x)`: a present value that is no number.
fn bad_time(v: V) -> bool {
    v.is_some() && !finite(v)
}
fn int_in(v: V, lo: f64, hi: f64) -> bool {
    integer(v) && num(v).is_some_and(|n| n >= lo && n <= hi)
}
/// A base place: a whole number in `0..ROOM_BASE_MAX`.
fn base_place(v: V) -> bool {
    integer(v) && num(v).is_some_and(|n| (0.0..ROOM_BASE_MAX).contains(&n))
}
fn list(v: &Value, max: f64) -> Option<&Vec<Value>> {
    v.as_array().filter(|a| a.len() as f64 <= max)
}

/// roomLoot.js `validRoomTerms` (with `isRoomWord` before it): the generation, the level, the members, the mint.
fn terms(rec: &Value) -> bool {
    let g = |k: &str| get(rec, k);
    safe_integer(g("g"))
        && num(g("g")).is_some_and(|n| n >= 0.0)
        && int_in(g("lv"), 1.0, ROOM_LEVEL_MAX)
        && g("n").is_none_or(|n| int_in(Some(n), 1.0, ROOM_TERMS_N_MAX))
        && !bad_time(g("tm"))
}

/// roomLoot.js `validRoomWord`: whether `rec` is a room's word, its pieces judged by `law`.
pub fn room_word(rec: &Value, law: &dyn ItemLaw) -> bool {
    let g = |k: &str| get(rec, k);
    if !rec.is_object() || !terms(rec) {
        return false;
    }
    if g("h").is_some_and(|h| {
        !h.as_str()
            .is_some_and(|h| run_of(h, 1, 16, |c| c.is_ascii_digit() || c.is_ascii_lowercase()))
    }) {
        return false;
    }
    // the base list as rolled: each piece an item the law takes
    if let Some(b) = g("b") {
        let Some(b) = list(b, LOOT_LIST_MAX).filter(|_| g("h").is_some()) else {
            return false;
        };
        if !b
            .iter()
            .all(|r| one_item(Some(r), law) == ItemVerdict::Item)
        {
            return false;
        }
    }
    // the base places gone, each once
    if let Some(x) = g("x") {
        let Some(x) = list(x, ROOM_BASE_MAX) else {
            return false;
        };
        if !x.iter().all(|i| base_place(Some(i))) || !unique(x) {
            return false;
        }
    }
    // the drawn-down counts: `[place, count]`
    if let Some(c) = g("c") {
        let pair = |p: &Value| {
            p.as_array().is_some_and(|p| {
                p.len() == 2 && base_place(p.first()) && int_in(p.get(1), 1.0, LOOT_STACK_MAX)
            })
        };
        if !list(c, ROOM_BASE_MAX).is_some_and(|c| c.iter().all(pair)) {
            return false;
        }
    }
    // the stored pieces and their ids (`s:<i>` where none are given), each id once; a piece the law refuses goes
    if let Some(s) = g("s") {
        let Some(s) = list(s, LOOT_LIST_MAX) else {
            return false;
        };
        let si = match g("si") {
            None => None,
            Some(Value::Array(si)) if si.len() == s.len() => Some(si),
            Some(_) => return false,
        };
        let mut ids: Vec<String> = Vec::with_capacity(s.len());
        for (i, piece) in s.iter().enumerate() {
            let id = si.map_or_else(|| Value::from(format!("s:{i}")), |si| si[i].clone());
            if one_item(Some(piece), law) == ItemVerdict::NotAnItem || !room_id(Some(&id)) {
                return false;
            }
            let id = id.as_str().unwrap_or_default().to_owned();
            if ids.contains(&id) {
                return false;
            }
            ids.push(id);
        }
    }
    // the claims heard: a base place `p` or a stored piece `sp`, never both
    if let Some(q) = g("q") {
        let claim = |cl: &Value| {
            let f = |k: &str| get(cl, k);
            object_like(Some(cl))
                && room_id(f("id"))
                && int_in(f("n"), 1.0, LOOT_STACK_MAX)
                && !bad_time(f("tm"))
                && f("p").is_none() != f("sp").is_none()
                && f("p").is_none_or(|p| base_place(Some(p)))
                && f("sp").is_none_or(|sp| room_id(Some(sp)))
        };
        if !list(q, ROOM_CLAIMS_MAX as f64).is_some_and(|q| q.iter().all(claim)) {
            return false;
        }
    }
    // the puts heard: each its piece, which may be one the law refuses
    if let Some(a) = g("a") {
        let put = |p: &Value| {
            object_like(Some(p))
                && room_id(get(p, "id"))
                && !bad_time(get(p, "tm"))
                && one_item(get(p, "it"), law) != ItemVerdict::NotAnItem
        };
        if !list(a, ROOM_CLAIMS_MAX as f64).is_some_and(|a| a.iter().all(put)) {
            return false;
        }
    }
    // the verdicts heard: `[claim, count granted]`
    if let Some(y) = g("y") {
        let answer = |p: &Value| {
            p.as_array().is_some_and(|p| {
                p.len() == 2 && room_id(p.first()) && int_in(p.get(1), 0.0, LOOT_STACK_MAX)
            })
        };
        if !list(y, ROOM_ANSWERS_KEPT as f64).is_some_and(|y| y.iter().all(answer)) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct RefuseAll;
    impl ItemLaw for RefuseAll {
        fn judge(&self, _: &Value) -> ItemVerdict {
            ItemVerdict::Refused
        }
    }

    #[test]
    fn a_word_holds_its_pieces_to_the_law() {
        let word = json!({"g": 1, "lv": 3, "h": "abc", "b": [{"templateIndex": 1}], "s": [{"templateIndex": 1}],
            "a": [{"id": "abc", "it": {"templateIndex": 1}}], "x": [0, 1], "c": [[2, 3]], "y": [["abc", 0]]});
        assert!(room_word(&word, &TrustItems));
        // a refused piece costs the base list the word, a stored or put piece only itself
        assert!(!room_word(&word, &RefuseAll));
        let mut no_base = word.clone();
        no_base.as_object_mut().map(|o| o.remove("b"));
        assert!(room_word(&no_base, &RefuseAll));
        let mut twice = word.clone();
        twice["x"] = json!([1, 1.0]);
        assert!(!room_word(&twice, &TrustItems));
    }
}
