//! A sworn one's errand booked with the character's home (`src/systems/revenant/errandServed.js` errandBook,
//! errandCall): the asks the page sends (`go`, `call`), how it reads the home's answer, and its wait between asks (2 s,
//! doubling to 60 s). The haul at the return is the game server's roll (dfo-tail `revenant::errands` holds
//! errandHaulNow's own-roll fallback). The session's async loop is the host's: it sends `go_ask`, hands each answer to
//! `heard`, and waits `wait_ms` before asking again while the session stands.

use std::collections::HashSet;

use serde_json::{json, Value};

/// `ERRAND_BOOK_RETRY_MS`.
pub const ERRAND_BOOK_RETRY_MS: f64 = 2_000.0;
/// `ERRAND_BOOK_RETRY_MOST_MS`.
pub const ERRAND_BOOK_RETRY_MOST_MS: f64 = 60_000.0;
/// The answers that end the asking (`FINAL`).
pub const FINAL: [&str; 3] = ["off", "shape", "hello"];

/// `{ a: 'go', r, pl, v }`: book errand `rid` at its place and venture (fields JS leaves undefined are left out).
pub fn go_ask(rid: &Value, place: Option<&Value>, venture: Option<&Value>) -> Value {
    let mut o = json!({ "a": "go", "r": rid });
    if let Some(p) = place {
        o["pl"] = p.clone();
    }
    if let Some(v) = venture {
        o["v"] = v.clone();
    }
    o
}

/// `errandCall(rid)`'s ask: the sworn one called home.
pub fn call_ask(rid: &Value) -> Value {
    json!({ "a": "call", "r": rid })
}

/// What an answer to `go` does.
#[derive(Clone, Debug, PartialEq)]
pub enum Heard {
    /// The home booked it: adopt the seed `s`, the minute due back, and the place and venture it answered.
    Adopt { s: String, due: f64, pl: Option<Value>, v: Option<Value> },
    /// Asking ends.
    Done,
    /// Ask again after this many ms.
    Again(f64),
}

/// One errand's booking: its wait, and the errands whose home said `off` (their haul is the page's own).
#[derive(Clone, Debug)]
pub struct ErrandBook {
    pub wait_ms: f64,
    pub unheld: HashSet<String>,
}

impl Default for ErrandBook {
    fn default() -> Self {
        ErrandBook { wait_ms: ERRAND_BOOK_RETRY_MS, unheld: HashSet::new() }
    }
}

impl ErrandBook {
    /// The answer `r` (None: the ask threw or none came) for errand `rid`.
    pub fn heard(&mut self, rid: &str, r: Option<&Value>) -> Heard {
        let r = r.filter(|v| v.is_object());
        let get = |k: &str| r.and_then(|o| o.get(k));
        let due = get("due").and_then(Value::as_f64).filter(|d| d.fract() == 0.0 && d.is_finite());
        if let (Some(Value::Bool(true)), Some(Value::String(s)), Some(due)) = (get("ok"), get("s"), due) {
            return Heard::Adopt { s: s.clone(), due, pl: get("pl").cloned(), v: get("v").cloned() };
        }
        let why = get("why").and_then(Value::as_str);
        if why == Some("off") {
            self.unheld.insert(rid.into());
        }
        if why.is_some_and(|w| FINAL.contains(&w)) {
            return Heard::Done;
        }
        let wait = self.wait_ms;
        self.wait_ms = dfo_js::min(wait * 2.0, ERRAND_BOOK_RETRY_MOST_MS);
        Heard::Again(wait)
    }
}
