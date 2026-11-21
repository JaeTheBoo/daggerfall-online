//! The practice pace (`src/net/realm/practicePace.js`), the page's half: which skills the pace holds and which counts a
//! served room or a free one says, and the lawful read of a pace record and of a count table.

use serde_json::{json, Map, Value};

use crate::js::{js_key_order, string_to_number};
use crate::net::v::{is_safe, n, rec, undef};

const JUMPING: f64 = 3.0;
const STEALTH: f64 = 16.0;
const SWIMMING: f64 = 17.0;
const CLIMBING: f64 = 18.0;
const RUNNING: f64 = 21.0;
const SPAM_FREE: f64 = 6.0;

/// `PACED`: the skills the pace holds.
pub const PACED: [f64; 5] = [CLIMBING, SWIMMING, JUMPING, RUNNING, STEALTH];
/// `SERVED_COUNTS`: the counts a served room says.
pub const SERVED_COUNTS: [f64; 4] = [JUMPING, STEALTH, SWIMMING, RUNNING];
/// `FREE_COUNTS`: the counts a free room says.
pub const FREE_COUNTS: [f64; 3] = [JUMPING, SWIMMING, RUNNING];

const LANES: [&str; 5] = ["r", "b", "j", "s", "sa"];

fn count(v: Option<&Value>) -> bool {
    is_safe(v) && n(v).is_some_and(|x| x >= 0.0)
}

fn lane(v: Option<&Value>) -> bool {
    n(v).is_some_and(|x| x.is_finite() && x >= 0.0)
}

/// The entries of `seen` whose key names a paced skill and whose count is whole, in the JS's key order.
fn paced_counts(m: &Map<String, Value>) -> Map<String, Value> {
    js_key_order(m)
        .into_iter()
        .filter(|k| PACED.contains(&string_to_number(k)) && count(m.get(*k)))
        .map(|k| (k.clone(), m[k].clone()))
        .collect()
}

/// `practiceOf`: the lawful pace record, or None.
pub fn practice_of(v: Option<&Value>) -> Option<Value> {
    let o = rec(v)?;
    if !LANES.iter().all(|k| lane(o.get(*k))) {
        return None;
    }
    n(o.get("sv")).filter(|x| x.is_finite() && *x >= 0.0)?;
    n(o.get("sw")).filter(|x| x.is_finite() && *x <= SPAM_FREE)?;
    let seen = rec(o.get("seen"))?;
    if !(undef(o.get("pt")) || count(o.get("pt"))) {
        return None;
    }
    let g = |k: &str| n(o.get(k)).unwrap_or(f64::NAN);
    let pt = match o.get("pt") {
        Some(p) => p.clone(),
        None => json!(crate::js::max(crate::js::max(g("r") + g("b"), g("j") + g("b")), g("s")).ceil()),
    };
    Some(json!({
        "seen": paced_counts(seen), "pt": pt, "r": o["r"], "b": o["b"], "j": o["j"], "s": o["s"],
        "sv": o["sv"], "sa": o["sa"], "sw": o["sw"],
    }))
}

/// `practiceCounts`: the paced skills' whole counts of a table.
pub fn practice_counts(v: Option<&Value>) -> Value {
    Value::Object(rec(v).map(paced_counts).unwrap_or_default())
}
