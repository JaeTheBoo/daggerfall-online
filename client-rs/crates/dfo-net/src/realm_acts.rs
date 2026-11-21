//! The home's acts beyond the level-up (src/systems/realmActs.js doAct, src/net/realm/actKinds.js): which act moves
//! gold, its own id, and how a yes is made the page's ("lined": only the home's gold change stands).
//!
//! The client sends intents only: each act is asked, and the home's judge answers it.

use serde_json::{json, Value};

/// The `ui_ask` screen a window uses to ask a home act: the verb is the act's name (`deposit`, `specReset` ...) and
/// the first argument its arguments as JSON.
pub const REALM_ACT_SCREEN: &str = "realmAct";

/// actKinds.js's `money(...)` acts (`goldKind`): each carries its own id, and its gold is the home's change.
pub const GOLD_KINDS: [&str; 47] = [
    "specReset",
    "skillSwap",
    "spellBuy",
    "spellMake",
    "deposit",
    "withdraw",
    "depositLetters",
    "letter",
    "repay",
    "borrow",
    "shipBuy",
    "shipSell",
    "decorPay",
    "decorBack",
    "journey",
    "summon",
    "donate",
    "rentRoom",
    "repair",
    "identify",
    "wagonMend",
    "shipyardBuy",
    "shipRefit",
    "shipyardSell",
    "cargoBuy",
    "cargoSell",
    "crewBuy",
    "crewSell",
    "chartRead",
    "cacheRaise",
    "jobTake",
    "jobDone",
    "jobDrop",
    "seaMeet",
    "seaShot",
    "seaTake",
    "seaCask",
    "seaClaim",
    "taskTake",
    "taskStudy",
    "taskHaul",
    "taskDrop",
    "arrest",
    "plea",
    "lawFine",
    "penance",
    "pardon",
];

/// `goldKind(k)`.
pub fn gold_kind(k: &str) -> bool {
    GOLD_KINDS.contains(&k)
}

/// doAct's arguments: a money act gets its own id (`actIdOf`, 16 hex digits of `byte`), never taken for another.
pub fn act_args(k: &str, a: Value, byte: impl FnMut() -> u8) -> Value {
    let mut a = if a.is_object() { a } else { json!({}) };
    if gold_kind(k) {
        a["i"] = json!(crate::realm_session::new_mark(byte));
    }
    a
}

/// The words for a home's no (wordsOf, codeText): its own words when it gave a sentence, else the realm's line.
pub fn refusal_words(why: &str, gold: bool) -> String {
    if why.len() <= 200 && why.trim().contains(' ') {
        return why.to_string();
    }
    match why {
        "timeout" if gold => "The realm has not answered yet. Wait before you try again.".into(),
        "timeout" => "The realm has not answered yet.".into(),
        "offline" | "busy" | "unkept" => "The realm did not answer. Try again in a moment.".into(),
        "seat" => "You must be there to do that.".into(),
        _ => "The realm refused this change. Try again later.".into(),
    }
}

/// `lined`'s gold fix: what the page's half moved (`before` to `after`, coin and paper) is put back so only the home's
/// change (`placed`, when the session placed it) stands. Answers the change to place, or None.
pub fn lined_fix(placed: Option<(f64, f64)>, before: (f64, f64), after: (f64, f64)) -> Option<Value> {
    let (gc, gp) = placed.unwrap_or((0.0, 0.0));
    let (c, p) = (gc - (after.0 - before.0), gp - (after.1 - before.1));
    let mut fix = serde_json::Map::new();
    if c != 0.0 {
        fix.insert("c".into(), json!(c as i64));
    }
    if p != 0.0 {
        fix.insert("p".into(), json!(p as i64));
    }
    (!fix.is_empty()).then_some(Value::Object(fix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_money_act_carries_its_own_id() {
        let a = act_args("deposit", json!({"r": 3, "g": 100}), || 0xab);
        assert_eq!(crate::js::stringify(&a), r#"{"r":3,"g":100,"i":"abababababababab"}"#);
        assert_eq!(act_args("master", json!({"id": 4}), || 0), json!({"id": 4}));
    }

    #[test]
    fn only_the_homes_gold_stands() {
        // the half paid 50 itself, and the home's change was -50: the half's move is put back
        assert_eq!(lined_fix(Some((-50.0, 0.0)), (200.0, 0.0), (150.0, 0.0)), None);
        // the half moved nothing: the home's change stands as placed
        assert_eq!(lined_fix(Some((-50.0, 0.0)), (150.0, 0.0), (150.0, 0.0)), Some(json!({"c": -50})));
        assert_eq!(lined_fix(None, (10.0, 5.0), (10.0, 0.0)), Some(json!({"p": 5})));
    }
}
