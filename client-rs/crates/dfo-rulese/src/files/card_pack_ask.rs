//! A card pack asked of the realm (`src/systems/card/cardPackAsk.js`): where a home holds the purse, a pack bought
//! is the judge's (`cardPackBuy` with the counter's quality) and a pack opened is laid from its answer. What the
//! page sends and the cards it names from the answer are here; the price is dfo-rulesd's (`card_pack_price`), the
//! act's queue the host's, and an opening's list letter is dfo-rulesc's CRAFT_LISTS.

use serde_json::{json, Value};

/// The `cardPackBuy` act's arguments for a counter of `quality` (`Number(quality)`): `{ q }`, its quality rounded
/// into 0..20.
pub fn pack_buy_args(quality: f64) -> Value {
    let q = if quality.is_nan() { 0.0 } else { dfo_js::round(quality) };
    json!({ "q": q.clamp(0.0, 20.0) })
}

/// `cardsOf(pc)`: the cards an opening laid, by their catalog ids: each made piece's (`n`), then each stack's (`s`,
/// `[key, count, list, piece]`) as many times as its count.
pub fn cards_of(pc: Option<&Value>) -> Vec<String> {
    let card = |it: &Value| it.get("card").and_then(Value::as_str).map(str::to_owned);
    let mut out: Vec<String> =
        pc.and_then(|p| p.get("n")).and_then(Value::as_array).into_iter().flatten().filter_map(card).collect();
    for row in pc.and_then(|p| p.get("s")).and_then(Value::as_array).into_iter().flatten() {
        let n = row.get(1).and_then(Value::as_f64).unwrap_or(0.0);
        if let Some(c) = row.get(3).and_then(card).filter(|_| n > 0.0) {
            // the JS's `Array(n)` throws on a count that is no whole number; the answer's law allows none
            out.extend(std::iter::repeat_n(c, n as usize));
        }
    }
    out
}
