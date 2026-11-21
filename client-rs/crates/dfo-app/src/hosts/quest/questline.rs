//! The questlines' seam with the page (src/scenes/quest/questlineHost.js): a claim's answer that paid a purse is said
//! as the Soul Cakes found, and the festival's count is read again. The claim itself is the account's
//! (dfo-net account_routes); the service stands only on an online page with an account signed in.

use dfo_hosts::wires::questline_host::{hear_purse, service_ready};
use dfo_society::guild_words::English;
use dfo_trades::festival::words::cakes_found_text;
use serde_json::Value;

/// `hearPurse(answer)`: the line a claim's purse says ("+30 Soul Cakes"), None where it paid none. The caller reads
/// the festival's count again when it says one.
pub fn claim_heard(answer: &Value) -> Option<String> {
    hear_purse(answer).map(|n| cakes_found_text(&English, n))
}

/// `serviceReady`: the questlines' service is there to ask.
pub fn ready(online_page: bool, signed_in: bool) -> bool {
    service_ready(online_page, signed_in)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_paid_claim_says_its_cakes() {
        assert_eq!(claim_heard(&json!({ "ok": true, "data": { "purse": 30 } })).as_deref(), Some("+30 Soul Cakes"));
        assert_eq!(claim_heard(&json!({ "ok": true, "data": { "purse": 1 } })).as_deref(), Some("+1 Soul Cake"));
        assert_eq!(claim_heard(&json!({ "ok": false })), None);
        assert!(ready(true, true) && !ready(false, true));
    }
}
