//! The Wagon Yard's mend for its price (src/systems/wagon/wagonMendAct.js, src/systems/wagon/yardMend.js): the realm act's judge over the
//! server's copy of the character, and the page's choice between paying at once and asking the home.
//!
//! Full paths of the JS this module ports: `src/systems/wagon/yardMend.js`.

use dfo_travel::wagon::{is_wagon_item, mend_price};
use serde_json::Value;

use crate::upkeep::item::{carried, Item};

pub const REFUSED_TEXT: &str = "The realm refused this change. Try again later.";
pub const UNHELD_TEXT: &str = "The realm does not hold one of those pieces yet. Try again in a moment.";
pub const CHEAP_TEXT: &str = "The realm refused that price for this work.";
pub const POOR_TEXT: &str = "You do not have enough gold.";

/// The judge's answer: Ok with the gold to take off the save (src/systems/court.js deductGold, the host's), or the refusal said.
pub type Verdict = Result<f64, &'static str>;

/// wagonMendRule: the wagon named by `u` in the save's pack, its want of mending (the yard's price for it is the
/// floor), then the gold (`total_gold`, totalGoldAmount). `place_ok` is false when the act carries a seat no reader
/// can place.
pub fn wagon_mend_rule(items: &[Item], u: &Value, g: f64, total_gold: f64, place_ok: bool) -> Verdict {
    if !place_ok {
        return Err(REFUSED_TEXT);
    }
    let w = items.iter().find(|it| it.get("uid").and_then(Value::as_str).is_some_and(|s| Some(s) == u.as_str()));
    let Some(w) = w else { return Err(UNHELD_TEXT) };
    let c = carried(w);
    let floor = if is_wagon_item(&c) { mend_price(&c, false) } else { 0.0 };
    if !(floor > 0.0) {
        return Err(REFUSED_TEXT);
    }
    if g < floor {
        return Err(CHEAP_TEXT);
    }
    if total_gold < g {
        return Err(POOR_TEXT);
    }
    Ok(g)
}

/// How the page mends a wagon for a price.
#[derive(Clone, Debug, PartialEq)]
pub enum YardMend {
    /// No home holds the purse: pay and mend at once.
    Local { price: f64 },
    /// Through the home: the `wagonMend` act `{ u, g }`; the wagon is mended on its yes.
    Act { u: String, g: f64 },
    /// A wagon with no piece id the realm holds.
    Unheld,
}
/// yardMend's choice. `through_home` is actThroughHome() && deathHomeHeld().
pub fn yard_mend(w: &Item, price: f64, through_home: bool) -> YardMend {
    if !through_home {
        return YardMend::Local { price };
    }
    match w.get("uid").and_then(Value::as_str) {
        Some(u) if piece_uid_ok(u) => YardMend::Act { u: u.into(), g: price },
        _ => YardMend::Unheld,
    }
}
/// PIECE_UID_RE: sixteen lower-case hex digits.
pub fn piece_uid_ok(u: &str) -> bool {
    u.len() == 16 && u.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
