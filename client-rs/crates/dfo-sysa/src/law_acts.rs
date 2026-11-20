//! The law's acts as the home answers them (`src/systems/lawActs.js`): the realm's refusal and whether the home
//! wrote an act's words, its seat and the seed the court's rolls are drawn on.
//!
//! The rules themselves (`lawFine`, `lawPenance`, `lawPardon`) read and write the standing book (src/systems/standing.js) and
//! the purse (src/systems/court.js); they are not ported here.

use serde_json::Value;

/// `lawRefused()`'s words.
pub fn law_refused_text() -> String {
    crate::js::t("The realm refused this change. Try again later.", &[])
}

/// `sessionSeed(v)` (src/net/realm/actKinds.js): 64 lowercase hex digits.
pub fn session_seed(v: &Value) -> bool {
    v.as_str().is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// `homeHeld(a)`: `lh` 1 says the home holds the standing, and `at` names the seat.
pub fn home_held(a: &Value) -> bool {
    a.get("lh").and_then(Value::as_f64) == Some(1.0) && a.get("at").is_some_and(Value::is_string)
}

/// `lawHomeSaid(a)`: the home held the act and drew its seed.
pub fn law_home_said(a: &Value) -> bool {
    home_held(a) && session_seed(a.get("r").unwrap_or(&Value::Null))
}
