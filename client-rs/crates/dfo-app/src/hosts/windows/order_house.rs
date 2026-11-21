//! A knightly order's granted house (src/scenes/orderHouseHost.js): the deed held through the realm, and what the bank
//! says of a deed the realm holds. Claiming the house, dropping a refused deed and forgetting its scene are the save's
//! and the realm's; the host asks and says the refusal.

use dfo_net::account::account_refusal_text;
use serde_json::Value;

use super::{ask, WinOut};

pub const SCREEN: &str = "orderHouse";

pub const UNPORTED: &[(&str, &str)] = &[(
    "orderHouse",
    "src/systems/knightlyGifts.js:claimHouse (the order's gift, its flag: the save's, through the realm)",
)];

// shortcut: the bank's offer row waits on the bank ledger's feed; read it there.
/// The bank's offer on a deed the realm holds (`heldDeedOffer`): it sells for nothing.
#[allow(dead_code)]
pub fn held_deed_offer(through_home: bool, realm_holds: bool) -> Option<(f64, Vec<String>)> {
    (through_home && realm_holds).then(|| (0.0, vec!["The realm holds this deed. It sells for nothing.".to_string()]))
}

#[derive(Default)]
pub struct OrderHouseHold;

impl OrderHouseHold {
    /// `holdGrantedHouse(region, membership, slot, location)`: the deed asked of the realm.
    pub fn hold(&self, region: i64, map: f64, key: f64, location: &str) -> WinOut {
        let args = [region.to_string(), map.to_string(), key.to_string()];
        WinOut { intents: vec![ask(SCREEN, "hold", &[&args[0], &args[1], &args[2], location])], ..Default::default() }
    }

    /// The hold's answer: a refusal the house is let go on (said), else nothing (`lent` the deed is the record's).
    pub fn held(r: &Value, lent: bool) -> Option<String> {
        let ok = r.get("ok").and_then(Value::as_bool) == Some(true);
        let error = r.get("error").and_then(Value::as_str).unwrap_or("server");
        let unknown = r.get("unknown").and_then(Value::as_bool) == Some(true);
        if ok || unknown || (!lent && error != "home-taken" && error != "home-layout") {
            return None;
        }
        Some(account_refusal_text(error).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_a_taken_house_or_a_lent_deed_s_refusal_is_said() {
        assert_eq!(OrderHouseHold::held(&json!({ "ok": true }), true), None);
        assert_eq!(OrderHouseHold::held(&json!({ "ok": false, "error": "server" }), false), None);
        assert!(OrderHouseHold::held(&json!({ "ok": false, "error": "home-taken" }), false).is_some());
        assert!(held_deed_offer(true, true).is_some() && held_deed_offer(false, true).is_none());
    }
}
