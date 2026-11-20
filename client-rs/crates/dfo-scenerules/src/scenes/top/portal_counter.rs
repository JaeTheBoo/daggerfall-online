//! The Portal Stone's counter (`src/scenes/portalCounter.js` `createPortalCounter`): the question a keeper's Portal
//! Stone row asks and the line its sale says. The windows (the count field, the Yes/No box) are the drawing thread's;
//! the sale itself is dfo-sysb's `portal_stone` law.
//!
//! CLIENT-DECIDES: offline, the sale (`buyPortalsAsked`, src/systems/portalAsk.js, over `buyPortalStones`) spends the
//! shards and mints the stones on this machine. Online the character's home answers it.

use dfo_items::locale::format_text;
use dfo_items::Item;
use dfo_sysb::nr::portal_stone::{
    portal_stone_max, portal_stone_refusal, portal_stone_refusal_text, shards_held, text,
};

use crate::js::{is_js_space, number_to_string};

/// `SPLIT_INPUT_MAX` (src/systems/item/itemTransfer.js): the count field's most characters.
pub const SPLIT_INPUT_MAX: f64 = 8.0;

/// `portalCountField(max)`: the split popup's field, seeded with one - never the most.
#[derive(Clone, Debug, PartialEq)]
pub struct CountField {
    pub numeric: bool,
    pub max_characters: f64,
    pub initial: &'static str,
    pub label: String,
}

/// `HOW_MANY_ITEMS(max)` (src/systems/item/itemTransfer.js): the split popup's words.
pub fn how_many_items(max: f64) -> String {
    format_text("Pick how many items (max {0})?", &[&number_to_string(max)])
}

pub fn portal_count_field(max: f64) -> CountField {
    CountField { numeric: true, max_characters: SPLIT_INPUT_MAX, initial: "1", label: how_many_items(max) }
}

/// `parseSplitAmount(text, max)` (src/systems/item/itemTransfer.js): `int.TryParse`'s shape (a sign and digits inside white space),
/// then a whole count from 1 to `max`; else None, and nothing moves.
pub fn parse_split_amount(text: &str, max: f64) -> Option<f64> {
    let t = text.trim_matches(is_js_space);
    let digits = t.strip_prefix(['+', '-']).unwrap_or(t);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let count: f64 = t.parse().ok()?;
    // Number("-0") is -0, which is no count; parse gives the same
    (count.fract() == 0.0 && count >= 1.0 && count <= max).then_some(count)
}

/// What the row's press raises: why nothing can be had (said at once), the one-stone offer, or the count first.
#[derive(Clone, Debug, PartialEq)]
pub enum CounterAsk {
    Refused(String),
    Offer { n: f64, text: String },
    Count(CountField),
}

/// THE OFFER's words for `n` stones.
pub fn counter_offer(items: &[Item], n: f64) -> String {
    text::ask(n, shards_held(items))
}

/// `ask()`: `onto` is the count of the stack the stones land on (None: a fresh stack).
pub fn counter_ask(items: &[Item], onto: Option<f64>) -> CounterAsk {
    let held = shards_held(items);
    let max = portal_stone_max(held, onto);
    if max < 1.0 {
        let why = portal_stone_refusal(held, onto, 1.0).unwrap_or("shards");
        return CounterAsk::Refused(portal_stone_refusal_text(items, why));
    }
    if max == 1.0 {
        CounterAsk::Offer { n: 1.0, text: counter_offer(items, 1.0) }
    } else {
        CounterAsk::Count(portal_count_field(max))
    }
}

/// The count field's answer: the offer for a count the parse takes, else None (the chain ends, nothing taken).
pub fn counter_count(items: &[Item], text: &str, max: f64) -> Option<(f64, String)> {
    parse_split_amount(text, max).map(|n| (n, counter_offer(items, n)))
}

/// `buy`'s `done(sale)`: the line the sale says - its own words or the refusal's for its reason, or the bought line.
/// `items` the pack after the sale.
pub fn counter_sale_line(items: &[Item], n: f64, ok: bool, said: Option<&str>, reason: &str) -> String {
    if ok {
        text::bought(n)
    } else {
        said.map_or_else(|| portal_stone_refusal_text(items, reason), String::from)
    }
}
