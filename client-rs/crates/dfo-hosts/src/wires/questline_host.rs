//! Port of src/scenes/quest/questlineHost.js: questlines' seam with the page. A claim's answer carrying a purse is
//! said through the festival's doors (`+30 Soul Cakes`, dfo-trades' `cakes_found_text`) and the account's count is read
//! again. The account door itself is dfo-net's (`account_routes::account_questlines_claim`); the service is there
//! only on an online page with an account signed in.

use serde_json::Value;

/// `hearPurse(answer)`: the purse a claim's answer paid (`{ ok, data: { purse } }`), a safe whole number above
/// nought, else none. The host says `cakes_found_text(n)` and refreshes the festival's count.
pub fn hear_purse(answer: &Value) -> Option<f64> {
    if answer.get("ok").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    let n = answer.pointer("/data/purse").and_then(Value::as_f64)?;
    (n.fract() == 0.0 && n.abs() <= 9007199254740991.0 && n > 0.0).then_some(n)
}

/// `serviceReady(service)`: a line's service is there to ask - an online page with an account signed in.
pub fn service_ready(online_page: bool, signed_in: bool) -> bool {
    online_page && signed_in
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_a_whole_purse_is_heard() {
        assert_eq!(hear_purse(&json!({ "ok": true, "data": { "purse": 30 } })), Some(30.0));
        assert_eq!(hear_purse(&json!({ "ok": true, "data": { "purse": 0 } })), None);
        assert_eq!(hear_purse(&json!({ "ok": true, "data": { "purse": 2.5 } })), None);
        assert_eq!(hear_purse(&json!({ "ok": false, "data": { "purse": 30 } })), None);
        assert!(!service_ready(true, false));
    }
}
