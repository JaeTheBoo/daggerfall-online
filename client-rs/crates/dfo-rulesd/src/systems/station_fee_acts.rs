//! `src/systems/stationFeeActs.js`: a station's fee as a realm act (`stationFee`, `stationRefund`). The home works
//! both out itself (server/src/stationActs.js) and its change is the gold that stands; the page runs the same rule as
//! its half of the answer. The fee comes off the coin first, then the pack's letters. A refund moves nothing here.

use dfo_netrest::laws::station::station_fee;
use dfo_rulesc::net::realm::home_change::{count_gold, place_change};
use serde_json::{json, Map, Value};

use super::card::card_pack_acts::ActAnswer;

/// src/net/realm/homeChange.js `REALM_LETTER_TEMPLATE`: a letter of credit.
const LETTER_TEMPLATE: f64 = 275.0;

/// `feeShortText()`: the words for a fee the coin and the pack's letters cannot meet.
pub const FEE_SHORT_TEXT: &str = "You do not have enough gold for the fee.";

/// `packPaper(save)` (src/net/stationLaw.js): the worth of the pack's letters, each a positive safe integer.
fn pack_paper(save: &Value) -> f64 {
    let items = save.get("items").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    items
        .iter()
        .filter(|it| it.get("templateIndex").and_then(Value::as_f64) == Some(LETTER_TEMPLATE))
        .filter_map(|it| it.get("value").and_then(Value::as_f64))
        .filter(|v| *v > 0.0 && v.fract() == 0.0 && *v <= 9_007_199_254_740_991.0)
        .fold(0.0, |n, v| n + v)
}

/// `feeSplit(who, g)` (src/net/stationLaw.js): fee `g` as `(coin, paper)`, coin first; None when the coin and the pack's
/// letters together fall short.
pub fn fee_split(who: &Value, g: f64) -> Option<(f64, f64)> {
    let c = dfo_motor::jsmath::min(count_gold(who).0, g);
    let p = g - c;
    if p > pack_paper(who) {
        None
    } else {
        Some((c, p))
    }
}

/// `stationFeeRefusal(entity, a)`: why a fee at station `a.f` would be refused now, or None. A station that asks no
/// fee is not refused here.
pub fn station_fee_refusal(entity: &Value, a: &Value) -> Option<&'static str> {
    match a.get("f").and_then(Value::as_str).and_then(station_fee) {
        Some(g) if fee_split(entity, g).is_none() => Some(FEE_SHORT_TEXT),
        _ => None,
    }
}

/// `STATION_RULES.stationFee(entity, a)`: the fee of station `a.f` taken off the coin, then the letters.
pub fn station_fee_rule(entity: &mut Value, a: &Value) -> ActAnswer {
    let split = a.get("f").and_then(Value::as_str).and_then(station_fee).and_then(|g| fee_split(entity, g));
    let Some((c, p)) = split else { return ActAnswer { ok: false, text: FEE_SHORT_TEXT.into() } };
    let mut ch = Map::new();
    if c != 0.0 && !c.is_nan() {
        ch.insert("c".into(), json!(-c));
    }
    if p != 0.0 && !p.is_nan() {
        ch.insert("p".into(), json!(-p));
    }
    place_change(entity, Some(&Value::Object(ch)), None);
    ActAnswer { ok: true, text: String::new() }
}

/// `STATION_RULES.stationRefund()`: the home gives the fee back as its own change; the page's half moves nothing.
pub fn station_refund_rule() -> ActAnswer {
    ActAnswer { ok: true, text: String::new() }
}
