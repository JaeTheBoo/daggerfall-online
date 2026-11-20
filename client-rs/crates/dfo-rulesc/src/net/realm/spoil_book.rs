//! The spoils book's shape (`src/net/realm/spoilBookShape.js`) and the kills it counts (`src/net/realm/spoilKills.js`): the rolls a
//! character has open and done, the kills the bounty board credits, its errands and its sites.
//!
//! Full paths of the JS this module ports: `src/net/realm/spoilKills.js`.

use serde_json::{json, Map, Value};

use dfo_trades::bounty::board::bounty_names;
use dfo_travel::clock::{shared_classic_minutes, ONLINE_MINUTES_PER_MS};

use super::site_terms::{site_terms_ok, SITE_POOLS};
use crate::net::v::{is_safe, n, rec, round, s};

/// `SPOIL_ROLL_KIND`.
pub const SPOIL_ROLL_KIND: &str = "spoilroll";
/// `SPOIL_POOLS`.
pub const SPOIL_POOLS: [&str; 16] = [
    "gate", "raid", "staff", "dragon", "serpent", "ketch", "sd", "star", "bounty", "mark", "eg", "tithe", "delve",
    "errand", "hideout", "remains",
];
/// `SPOIL_EARNED`.
pub const SPOIL_EARNED: [&str; 2] = ["bounty", "mark"];
/// `SPOIL_RECEIPT_MAX`.
pub const SPOIL_RECEIPT_MAX: usize = 1024;
/// `SPOIL_OPEN_MAX`.
pub const SPOIL_OPEN_MAX: usize = 32;
/// `SPOIL_DONE_MAX`.
pub const SPOIL_DONE_MAX: usize = 256;
/// `SPOIL_SLOTS_MAX`.
pub const SPOIL_SLOTS_MAX: usize = 64;
/// `SPOIL_LEVEL_MOST`.
pub const SPOIL_LEVEL_MOST: f64 = 999.0;
/// `SPOIL_KILL_MARK`: a kill row's flag for a marked foe.
pub const SPOIL_KILL_MARK: i32 = 1;
/// `SPOIL_KILL_ROWS_MAX`.
pub const SPOIL_KILL_ROWS_MAX: usize = 1024;
/// `ERRAND_ROWS_MAX`.
pub const ERRAND_ROWS_MAX: usize = 8;

/// `ID_RE`: `/^[0-9a-z]{1,11}$/`.
fn id_ok(v: &Value) -> bool {
    v.as_str()
        .is_some_and(|s| (1..=11).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase()))
}
/// `SLOT_KEY_RE`: `g`, or `p:`/`s:` and an id.
fn slot_key_ok(v: &Value) -> bool {
    v.as_str().is_some_and(|s| {
        s == "g" || ((s.starts_with("p:") || s.starts_with("s:")) && id_ok(&Value::String(s[2..].to_owned())))
    })
}
/// `RID_RE`: `/^[^\n\r]{1,64}$/` (length in UTF-16 units).
fn rid_ok(v: &Value) -> bool {
    v.as_str().is_some_and(|s| (1..=64).contains(&crate::net::v::len16(s)) && !s.contains(['\n', '\r']))
}
/// `WORD_RE`: `/^[A-Za-z]{1,16}$/`.
fn word_ok(v: &Value) -> bool {
    v.as_str().is_some_and(|s| (1..=16).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphabetic()))
}
fn count(v: Option<&Value>) -> bool {
    is_safe(v) && n(v).is_some_and(|x| x >= 0.0)
}
fn seed_ok(v: Option<&Value>) -> bool {
    count(v) && n(v).is_some_and(|x| x <= 4_294_967_295.0)
}
fn unit(v: &Value) -> bool {
    v.as_f64().is_some_and(|x| x.is_finite() && (-1.0..=1.0).contains(&x))
}
fn errand_row_ok(e: &Value) -> bool {
    let Some(e) = e.as_array().filter(|e| e.len() == 8) else { return false };
    let quad = e[6].as_array().is_some_and(|q| q.len() == 4 && q.iter().all(unit));
    let tail = n(Some(&e[7])) == Some(0.0)
        || e[7].as_array().is_some_and(|t| {
            t.len() == 2
                && t[0].as_f64().is_some_and(|x| x.fract() == 0.0 && (1.0..=5.0).contains(&x))
                && unit(&t[1])
                && t[1].as_f64().is_some_and(|x| x >= 0.0)
        });
    id_ok(&e[0])
        && rid_ok(&e[1])
        && word_ok(&e[2])
        && word_ok(&e[3])
        && seed_ok(e.get(4))
        && count(e.get(5))
        && quad
        && tail
}
fn site_row_ok(e: &Value) -> bool {
    e.as_array().is_some_and(|e| {
        e.len() == 4
            && id_ok(&e[0])
            && seed_ok(e.get(1))
            && s(e.get(2)).is_some_and(|p| SITE_POOLS.contains(&p))
            && site_terms_ok(e.get(2), e.get(3))
    })
}
fn slot_ok(v: &Value) -> bool {
    n(Some(v)) == Some(0.0)
        || v.as_array().is_some_and(|a| {
            a.len() == 2 && slot_key_ok(&a[0]) && count(a.get(1)) && n(a.get(1)).is_some_and(|x| x > 0.0)
        })
}

/// The last `max` rows of list `k` that pass `ok`.
fn rows<'a>(o: &'a Map<String, Value>, k: &str, max: usize, ok: impl Fn(&Value) -> bool) -> Vec<&'a Value> {
    let all: Vec<&Value> = o.get(k).and_then(Value::as_array).into_iter().flatten().filter(|e| ok(e)).collect();
    all[all.len().saturating_sub(max)..].to_vec()
}

/// `spoilBookOf`: the lawful book, or None when it holds nothing.
pub fn spoil_book_of(v: Option<&Value>) -> Option<Value> {
    let o = rec(v)?;
    let mut out = Map::new();
    let open = rows(o, "o", SPOIL_OPEN_MAX, |e| {
        e.as_array().is_some_and(|e| {
            e.len() == 4
                && id_ok(&e[0])
                && count(e.get(1))
                && count(e.get(2))
                && n(e.get(2)).is_some_and(|x| (1.0..=SPOIL_LEVEL_MOST).contains(&x))
                && e[3].as_array().is_some_and(|sl| sl.len() <= SPOIL_SLOTS_MAX && sl.iter().all(slot_ok))
        })
    });
    if !open.is_empty() {
        let o2 = open.iter().map(|e| {
            let slots: Vec<Value> = e[3]
                .as_array()
                .into_iter()
                .flatten()
                .map(|s| if n(Some(s)) == Some(0.0) { json!(0) } else { json!([s[0], s[1]]) })
                .collect();
            json!([e[0], e[1], e[2], slots])
        });
        out.insert("o".into(), Value::Array(o2.collect()));
    }
    let done =
        rows(o, "d", SPOIL_DONE_MAX, |e| e.as_array().is_some_and(|e| e.len() == 2 && id_ok(&e[0]) && count(e.get(1))));
    if !done.is_empty() {
        out.insert("d".into(), Value::Array(done.iter().map(|e| json!([e[0], e[1]])).collect()));
    }
    let kills = rows(o, "k", SPOIL_KILL_ROWS_MAX, |e| {
        e.as_array().is_some_and(|e| {
            e.len() == 4
                && e.iter().all(|x| count(Some(x)))
                && n(e.get(1)).is_some_and(|x| x <= 255.0)
                && n(e.get(3)).is_some_and(|x| x > 0.0)
        })
    });
    if !kills.is_empty() {
        out.insert("k".into(), Value::Array(kills.iter().map(|e| json!([e[0], e[1], e[2], e[3]])).collect()));
    }
    if count(o.get("tp")) && n(o.get("tp")).is_some_and(|x| x > 0.0) {
        out.insert("tp".into(), o["tp"].clone());
    }
    let er = rows(o, "er", ERRAND_ROWS_MAX, errand_row_ok);
    if !er.is_empty() {
        let er2 = er.iter().map(|e| {
            let tail = if n(Some(&e[7])) == Some(0.0) { json!(0) } else { json!([e[7][0], e[7][1]]) };
            json!([e[0], e[1], e[2], e[3], e[4], e[5], e[6], tail])
        });
        out.insert("er".into(), Value::Array(er2.collect()));
    }
    let rc = rows(o, "rc", ERRAND_ROWS_MAX, |e| {
        e.as_array().is_some_and(|e| e.len() == 2 && rid_ok(&e[0]) && seed_ok(e.get(1)))
    });
    if !rc.is_empty() {
        out.insert("rc".into(), Value::Array(rc.iter().map(|e| json!([e[0], e[1]])).collect()));
    }
    let st = rows(o, "st", SPOIL_OPEN_MAX, site_row_ok);
    if !st.is_empty() {
        out.insert("st".into(), Value::Array(st.iter().map(|e| json!([e[0], e[1], e[2], e[3]])).collect()));
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

/// `EARNED_DAYS_BACK`.
pub const EARNED_DAYS_BACK: f64 = 3.0;
/// `EARNED_DAYS_AHEAD`.
pub const EARNED_DAYS_AHEAD: f64 = 1.0;
const MINUTES_PER_DAY: f64 = 1440.0;

/// `GAME_DAYS_PER_WEEK`: the game days a real week holds.
pub fn game_days_per_week() -> f64 {
    round((7.0 * 86_400_000.0 * ONLINE_MINUTES_PER_MS) / MINUTES_PER_DAY)
}

/// `killDayAt`: the shared game day at real `ms`.
pub fn kill_day_at(ms: f64) -> f64 {
    (shared_classic_minutes(ms) / MINUTES_PER_DAY).floor()
}

/// A kill row: `[foe, flags, day, count]`.
pub type KillRow = [f64; 4];

/// `killRowLive`: a marked kill lives two weeks; an earned one a few days.
pub fn kill_row_live(r: &KillRow, today: f64) -> bool {
    if crate::js::to_int32(r[1]) & SPOIL_KILL_MARK != 0 {
        today <= r[2] + 2.0 * game_days_per_week()
    } else {
        today <= r[2] + EARNED_DAYS_AHEAD + EARNED_DAYS_BACK
    }
}

/// `killRowsLive`.
pub fn kill_rows_live(rows: &[KillRow], today: f64) -> Vec<KillRow> {
    rows.iter().filter(|r| kill_row_live(r, today)).copied().collect()
}

/// `killRowsHeard`: the live rows with the kills heard at `ms` counted in (`{ t, hm }` each).
pub fn kill_rows_heard(rows: &[KillRow], kills: &[Value], ms: f64) -> Vec<KillRow> {
    let day = kill_day_at(ms);
    let mut out = kill_rows_live(rows, day);
    for ev in kills {
        let t = ev.get("t");
        if !count(t) || !bounty_names(n(t).unwrap_or(f64::NAN)) {
            continue;
        }
        let t = n(t).unwrap_or(f64::NAN);
        let flags = if n(ev.get("hm")) == Some(1.0) { f64::from(SPOIL_KILL_MARK) } else { 0.0 };
        match out.iter_mut().find(|r| r[0] == t && r[1] == flags && r[2] == day) {
            Some(r) => r[3] += 1.0,
            None => out.push([t, flags, day, 1.0]),
        }
    }
    out.split_off(out.len().saturating_sub(SPOIL_KILL_ROWS_MAX))
}

/// `killRowsSpent`: the rows less what `spent` (`[row, count]` pairs) took, the empty ones dropped.
pub fn kill_rows_spent(rows: &[KillRow], spent: Option<&Value>) -> Vec<KillRow> {
    let mut out = rows.to_vec();
    for sp in spent.and_then(Value::as_array).into_iter().flatten() {
        let Some(sp) = sp.as_array() else { continue };
        if !count(sp.first()) || !count(sp.get(1)) {
            continue;
        }
        let (i, k) = (n(sp.first()).unwrap_or(0.0), n(sp.get(1)).unwrap_or(0.0));
        if let Some(r) = usize::try_from(i as i64).ok().and_then(|i| out.get_mut(i)) {
            r[3] = crate::js::max(0.0, r[3] - k);
        }
    }
    out.into_iter().filter(|r| r[3] > 0.0).collect()
}
