//! The law's acts asked of the home (`src/systems/lawHeld.js`): what the page does with the home's answer to a fine,
//! a temple's penance or pardon, and a first warning.
//!
//! The asking itself (`doAct`) and the standing book's writes are the host's; these say which writes an answer asks.

use serde_json::Value;

/// `whole(v)`: a safe whole number, not below 0.
pub fn whole(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64).is_some_and(|n| n >= 0.0 && n.fract() == 0.0 && n <= 9_007_199_254_740_991.0)
}

/// `recordOf(r, o)`: the answer's court record when it is outcome `o` with a whole price.
pub fn record_of<'a>(r: &'a Value, o: &str) -> Option<&'a Value> {
    if !r.get("ok").is_some_and(crate::js::truthy) {
        return None;
    }
    let cr = r.get("cr")?;
    (cr.get("o").and_then(Value::as_str) == Some(o) && whole(cr.get("f"))).then_some(cr)
}

/// `peopleBack`'s points: the People's half an answer mended, 0 when it says none.
fn people_points(cr: &Value) -> f64 {
    if whole(cr.get("x")) {
        crate::js::to_number(cr.get("x"))
    } else {
        0.0
    }
}

fn text_of(r: &Value) -> String {
    r.get("text").and_then(Value::as_str).unwrap_or("").to_string()
}

/// What the page does with the home's answer to a fine.
#[derive(Clone, Debug, PartialEq)]
pub enum FineAnswer {
    /// The refusal's words.
    Said(String),
    /// The People's half back, the grace of an answered law, then the fine paid.
    Paid { fine: f64, people_back: f64 },
}

/// `heldFine`'s answer.
pub fn fine_answer(r: &Value) -> FineAnswer {
    match record_of(r, "fined") {
        None => FineAnswer::Said(text_of(r)),
        Some(cr) => FineAnswer::Paid { fine: crate::js::to_number(cr.get("f")), people_back: people_points(cr) },
    }
}

/// What the page does with the home's answer to a penance or a pardon.
#[derive(Clone, Debug, PartialEq)]
pub enum TempleAnswer {
    /// One box with the refusal's words.
    Refused(String),
    /// A pardon lifts the banishment and gives its grace; a penance gives the People's half back. `count` is the
    /// home's count of pardons or penances in this region, when it is whole.
    Granted { pardon: bool, people_back: Option<f64>, count: Option<f64>, record: Value },
}

/// `heldTemple`'s answer to act `k` ('penance' or 'pardon').
pub fn temple_answer(k: &str, r: &Value) -> TempleAnswer {
    let pardon = k == "pardon";
    let Some(cr) = record_of(r, if pardon { "pardoned" } else { "penance" }) else {
        return TempleAnswer::Refused(text_of(r));
    };
    TempleAnswer::Granted {
        pardon,
        people_back: (!pardon).then(|| people_points(cr)),
        count: whole(cr.get("n")).then(|| crate::js::to_number(cr.get("n"))),
        record: cr.clone(),
    }
}

/// `heldWarning`'s answer: the home warned (the page notes it), or the watch's own box comes.
pub fn warning_answer(r: &Value) -> bool {
    r.get("ok").is_some_and(crate::js::truthy)
        && r.get("cr").and_then(|c| c.get("o")).and_then(Value::as_str) == Some("warned")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn answers_read_as_the_js() {
        assert_eq!(
            fine_answer(&json!({"ok": true, "cr": {"o": "fined", "f": 40, "x": 3}})),
            FineAnswer::Paid { fine: 40.0, people_back: 3.0 }
        );
        assert_eq!(
            fine_answer(&json!({"ok": true, "cr": {"o": "fined", "f": 40, "x": 1.5}})),
            FineAnswer::Paid { fine: 40.0, people_back: 0.0 }
        );
        assert_eq!(
            fine_answer(&json!({"ok": true, "cr": {"o": "fined", "f": -1}, "text": "no"})),
            FineAnswer::Said("no".into())
        );
        assert_eq!(fine_answer(&json!({"ok": false})), FineAnswer::Said(String::new()));
        assert_eq!(fine_answer(&json!({"ok": true, "cr": {"o": "fined", "f": "40"}})), FineAnswer::Said(String::new()));
        let p = temple_answer("pardon", &json!({"ok": 1, "cr": {"o": "pardoned", "f": 0, "n": 2}}));
        assert!(matches!(p, TempleAnswer::Granted { pardon: true, people_back: None, count: Some(c), .. } if c == 2.0));
        let q = temple_answer("penance", &json!({"ok": true, "cr": {"o": "penance", "f": 9, "x": 5, "n": 0.5}}));
        assert!(
            matches!(q, TempleAnswer::Granted { pardon: false, people_back: Some(x), count: None, .. } if x == 5.0)
        );
        assert_eq!(
            temple_answer("penance", &json!({"ok": true, "cr": {"o": "pardoned", "f": 9}, "text": "t"})),
            TempleAnswer::Refused("t".into())
        );
        assert!(warning_answer(&json!({"ok": true, "cr": {"o": "warned"}})));
        assert!(!warning_answer(&json!({"ok": false, "cr": {"o": "warned"}})));
        assert!(!whole(Some(&json!(9_007_199_254_740_992.0_f64))));
    }
}
