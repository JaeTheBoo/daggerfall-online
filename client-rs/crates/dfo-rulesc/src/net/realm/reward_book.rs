//! The book of a character's paid services (`src/net/realm/rewardBook.js`): `n` the counts each service's seed reads,
//! `k` the keys it opened with the event minute, `a` each service's last answer. Only the judge's acts write it; the
//! page reads its words from `a`.

use serde_json::{Map, Value};

use crate::net::v::{arr, rec, whole};

const COUNTS_MOST: usize = 64;
const KEYS_MOST: usize = 512;
const ANSWERS_MOST: usize = 32;
const PARTS: [&str; 3] = ["n", "k", "a"];
const ANSWER_LIST_MOST: usize = 8;
const ANSWER_MOST: f64 = 1_000_000_000.0;

/// `KEY_RE`: `^[a-z][a-z0-9:._-]{0,47}$`.
fn key_ok(k: &str) -> bool {
    let b = k.as_bytes();
    !b.is_empty()
        && b.len() <= 48
        && b[0].is_ascii_lowercase()
        && b[1..].iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b":._-".contains(c))
}

fn whole0(v: &Value) -> bool {
    whole(Some(v), 0.0, f64::INFINITY)
}

fn part(v: &Value, most: usize, ok: fn(&Value) -> bool) -> bool {
    rec(Some(v)).is_some_and(|m| m.len() <= most && m.iter().all(|(k, x)| key_ok(k) && ok(x)))
}

fn answer(v: &Value) -> bool {
    (whole0(v) && v.as_f64().is_some_and(|x| x <= ANSWER_MOST))
        || arr(Some(v)).is_some_and(|a| {
            a.len() <= ANSWER_LIST_MOST && a.iter().all(|x| whole0(x) && x.as_f64().is_some_and(|y| y <= ANSWER_MOST))
        })
}

/// `rewardBookOk`: whether `v` is a book as the acts write it.
pub fn reward_book_ok(v: Option<&Value>) -> bool {
    let Some(b) = rec(v) else { return false };
    b.keys().all(|k| PARTS.contains(&k.as_str()))
        && b.get("n").is_none_or(|x| part(x, COUNTS_MOST, whole0))
        && b.get("k").is_none_or(|x| part(x, KEYS_MOST, whole0))
        && b.get("a").is_none_or(|x| part(x, ANSWERS_MOST, answer))
}

/// `rewardBookEmpty`: none, or no part with an entry.
pub fn reward_book_empty(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::Object(m)) => m.values().all(|p| p.as_object().is_none_or(Map::is_empty)),
        _ => false,
    }
}

/// `rewardBookOf`: a fresh book the acts can write, or an empty one.
pub fn reward_book_of(v: Option<&Value>) -> Value {
    let mut out = Map::new();
    let b = if reward_book_ok(v) { rec(v) } else { None };
    for p in PARTS {
        let m = b.and_then(|b| b.get(p)).and_then(Value::as_object).cloned().unwrap_or_default();
        out.insert(p.into(), Value::Object(m));
    }
    Value::Object(out)
}

/// `storedRewardBook`: its parts with entries, or null when it holds none.
pub fn stored_reward_book(v: Option<&Value>) -> Value {
    if !reward_book_ok(v) || reward_book_empty(v) {
        return Value::Null;
    }
    let b = reward_book_of(v);
    let mut out = Map::new();
    for p in PARTS {
        if let Some(m) = b.get(p).and_then(Value::as_object).filter(|m| !m.is_empty()) {
            out.insert(p.into(), Value::Object(m.clone()));
        }
    }
    Value::Object(out)
}
