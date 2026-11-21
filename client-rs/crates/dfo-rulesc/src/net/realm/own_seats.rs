//! The seats that play an owned character (`src/net/realm/ownSeats.js`), the page's half: a seat's nonce, and whether a
//! use event's marks and a seat event hold.

use serde_json::Value;

use crate::net::v::{is_safe, n, rec, s, undef};

/// `SEAT_EVENT_KINDS`.
pub const SEAT_EVENT_KINDS: [&str; 3] = ["join", "leave", "pupil"];
/// `SKILL_WEIGHED_MAX`: the highest skill value a use says it was weighed at.
pub const SKILL_WEIGHED_MAX: f64 = 200.0;
/// `LEVEL_MAX`: the highest level a pupil state or a credit may name.
const LEVEL_MAX: f64 = 1000.0;
/// `SWINGS_MAX`: the most swings one seat batch may draw.
const SWINGS_MAX: f64 = 10_000.0;
/// `REFEREE_CREDITS_MAX` (src/net/refereeUses.js).
const REFEREE_CREDITS_MAX: usize = 64;
/// `CREDIT_SKILLS`: -1 (a weapon it did not know) and the weapon skills of src/net/refereeUses.js SWING_SKILLS less
/// Critical Strike, as src/systems/skills.js numbers them.
const CREDIT_SKILLS: [f64; 7] = [-1.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0];
/// `OTHER_SKILLS`: src/net/refereeUses.js REFEREE_SKILLS (Backstabbing, Dodging, Destruction, Restoration).
const OTHER_SKILLS: [f64; 4] = [19.0, 20.0, 22.0, 23.0];

fn whole(v: Option<&Value>, most: f64) -> bool {
    is_safe(v) && n(v).is_some_and(|x| x >= 0.0 && x <= most)
}

/// `seatNonceOk`: sixteen lower-case hex digits.
pub fn seat_nonce_ok(v: Option<&Value>) -> bool {
    s(v).is_some_and(|u| u.len() == 16 && u.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

fn credits_valid(ev: &Value, key: &str, skills: &[f64]) -> bool {
    n(ev.get("r")) == Some(1.0)
        && !undef(ev.get("m"))
        && ev.get(key).and_then(Value::as_array).is_some_and(|c| {
            (1..=REFEREE_CREDITS_MAX).contains(&c.len())
                && c.iter().all(|x| {
                    x.as_array().is_some_and(|x| {
                        x.len() == 2 && x[0].as_f64().is_some_and(|k| skills.contains(&k)) && whole(x.get(1), LEVEL_MAX)
                    })
                })
        })
}

/// `useMarksValid`: whether a use event's marks hold (its counts are the owner's to judge).
pub fn use_marks_valid(ev: &Value) -> bool {
    let g = |k: &str| ev.get(k);
    if !undef(g("n")) && !seat_nonce_ok(g("n")) {
        return false;
    }
    if !undef(g("m")) && ((undef(g("n")) && n(g("r")) != Some(1.0)) || !whole(g("m"), crate::net::v::MAX_SAFE)) {
        return false;
    }
    if !undef(g("r")) && (n(g("r")) != Some(1.0) || !undef(g("n"))) {
        return false;
    }
    if !undef(g("sw")) && (undef(g("n")) || !whole(g("sw"), SWINGS_MAX) || n(g("sw")).is_some_and(|x| x < 1.0)) {
        return false;
    }
    if !undef(g("c")) && !credits_valid(ev, "c", &CREDIT_SKILLS) {
        return false;
    }
    if !undef(g("x")) && !credits_valid(ev, "x", &OTHER_SKILLS) {
        return false;
    }
    if undef(g("w")) {
        return true;
    }
    let (Some(w), Some(u)) = (rec(g("w")), rec(g("u"))) else { return false };
    w.iter().all(|(k, v)| {
        u.contains_key(k)
            && v.as_array().is_some_and(|v| {
                v.len() == 2
                    && whole(v.first(), SKILL_WEIGHED_MAX)
                    && matches!(n(v.get(1)), Some(x) if x == 0.0 || x == 1.0)
            })
    })
}

/// `seatEventValid`: a pupil state's levels, or a join's or a leave's nonce.
pub fn seat_event_valid(ev: &Value) -> bool {
    if s(ev.get("k")) == Some("pupil") {
        return whole(ev.get("pl"), LEVEL_MAX)
            && n(ev.get("pl")).is_some_and(|x| x >= 1.0)
            && whole(ev.get("ml"), LEVEL_MAX);
    }
    seat_nonce_ok(ev.get("n"))
}
