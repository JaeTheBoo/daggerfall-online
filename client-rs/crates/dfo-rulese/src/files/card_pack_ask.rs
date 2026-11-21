//! A card pack asked of the realm (`src/systems/card/cardPackAsk.js`): where a home holds the purse, a pack bought
//! is the judge's (`cardPackBuy` with the counter's quality) and a pack opened is laid from its answer. What the
//! page sends and the cards it names from the answer are here; the price is dfo-rulesd's (`card_pack_price`), the
//! act's queue the host's, and an opening's list letter is dfo-rulesc's CRAFT_LISTS.

use serde_json::{json, Value};

/// The `cardPackBuy` act's arguments for a counter of `quality` (`Number(quality)`): `{ q }`, its quality rounded
/// into 0..20 (`Math.max(0, -0)` is +0, so a -0 is sent as 0).
pub fn pack_buy_args(quality: f64) -> Value {
    let q = if quality.is_nan() { 0.0 } else { dfo_js::round(quality) };
    json!({ "q": q.clamp(0.0, 20.0) + 0.0 })
}

/// `cardsOf(pc)`: the cards an opening laid, by their catalog ids: each made piece's (`n`), then each stack's (`s`,
/// `[key, count, list, piece]`) as many times as its count. None where the JS throws: `Array(n)` of a count that is no
/// whole number or past 2**32-1. A count that is no number is one card (`Array("2")` holds one).
pub fn cards_of(pc: Option<&Value>) -> Option<Vec<String>> {
    // shortcut: a count past this answers None (the JS would fill it); the realm's answer never sends one
    const MAX_COUNT: f64 = 65_536.0;
    let card = |it: &Value| it.get("card").and_then(Value::as_str).map(str::to_owned);
    let mut out: Vec<String> =
        pc.and_then(|p| p.get("n")).and_then(Value::as_array).into_iter().flatten().filter_map(card).collect();
    for row in pc.and_then(|p| p.get("s")).and_then(Value::as_array).into_iter().flatten() {
        let raw = row.get(1).unwrap_or(&Value::Null);
        let Some(c) = row.get(3).and_then(card).filter(|_| dfo_items::js::to_number(Some(raw)) > 0.0) else { continue };
        let n = match raw.as_f64() {
            Some(n) if n.fract() != 0.0 || n > MAX_COUNT => return None,
            Some(n) => n as usize,
            None => 1,
        };
        out.extend(std::iter::repeat_n(c, n));
    }
    Some(out)
}
