//! Decor's realm acts in a room no online home holds (`src/systems/decor/decorActs.js`), the page's asks for them
//! (`src/scenes/decor/decorRoomPay.js` roomPay, roomBack) and a placed piece's priced change
//! (`src/scenes/decor/decorTool.js` decorEditPrice, decorEditText).
//!
//! The judge runs `decorPay` and `decorBack` on the server's copy of the character; the page runs the same rule as its
//! half of the answer. These answer the rule's outcome; the purse and the account move with the caller.

use serde_json::{json, Map, Value};

use super::law::{decor_gold_move, decor_is_figure, decor_refund_num, decor_rescale, Rescale, DECOR_STATIONS};
use super::val::{get, truthy};
use crate::js::num;

/// `src/net/realm/saveOwners.js` DECOR_PAID_MOST: the most refund units one room's row holds.
pub const DECOR_PAID_MOST: f64 = 600.0 * 200.0;
/// `src/net/realm/saveOwners.js` DECOR_PAID_ROWS_MOST: the most rooms the save keeps refund units for.
pub const DECOR_PAID_ROWS_MOST: usize = 64;

/// One row of a `decorPay`: the piece's price now, what it was, and the station it is made (if any).
#[derive(Debug, Clone, PartialEq)]
pub struct PayRow {
    pub now: f64,
    pub was: f64,
    pub station: Option<String>,
}

/// `decorPayOf(rows)`: what the rows cost (`gold`) and the refund units they add.
pub fn decor_pay_of(rows: &[PayRow]) -> (f64, f64) {
    let mut gold = 0.0;
    let mut units = 0.0;
    for r in rows {
        let was = (r.was > 0.0).then(|| json!({ "paid": num(r.was) }));
        let station = r.station.as_ref().map_or(Value::Null, |s| Value::String(s.clone()));
        let now = json!({ "paid": num(r.now), "station": station });
        gold -= decor_gold_move(was.as_ref(), Some(&now), Some(&num(r.was))).delta;
        units += decor_refund_num(r.now) - decor_refund_num(r.was);
    }
    (gold, units)
}

/// An act's refusal or its outcome.
#[derive(Debug, Clone, PartialEq)]
pub enum ActOutcome<T> {
    Done(T),
    Refused(&'static str),
}
/// The realm's refusal.
pub const REFUSED: &str = "The realm refused this change. Try again later.";
/// `decor.tool.short`.
pub const DECOR_SHORT: &str = "Not enough gold.";
/// `decor.act.none`.
pub const DECOR_BACK_NONE: &str = "This room's decor holds no gold to give back.";

/// What a granted `decorPay` does: `gold` to pay (purse first, then the Empire's account), and the room's new units
/// (None: the units stand).
#[derive(Debug, Clone, PartialEq)]
pub struct PayDone {
    pub gold: f64,
    pub units: Option<f64>,
}
/// `DECOR_RULES.decorPay(entity, { w, p })`: `units` the save's `sceneDecorPaid` rows, `room` the act's `w`, `funds`
/// the purse and the Empire's account together.
pub fn decor_pay_rule(units: &Map<String, Value>, room: &str, rows: &[PayRow], funds: f64) -> ActOutcome<PayDone> {
    if rows.iter().any(|r| r.station.as_deref().is_some_and(|s| !DECOR_STATIONS.contains(&s))) {
        return ActOutcome::Refused(REFUSED);
    }
    let (gold, add) = decor_pay_of(rows);
    let had = units.get(room).and_then(Value::as_f64);
    let held = had.unwrap_or(0.0) + add;
    let count = units.len() + usize::from(!units.contains_key(room));
    if gold <= 0.0 || held > DECOR_PAID_MOST || (add > 0.0 && count > DECOR_PAID_ROWS_MOST) {
        return ActOutcome::Refused(REFUSED);
    }
    if funds < gold {
        return ActOutcome::Refused(DECOR_SHORT);
    }
    ActOutcome::Done(PayDone { gold, units: (add > 0.0).then_some(held) })
}

/// What a granted `decorBack` does: `gold` to give (into the account for a sale), and the room's units left (None:
/// its row goes).
#[derive(Debug, Clone, PartialEq)]
pub struct BackDone {
    pub gold: f64,
    pub left: Option<f64>,
}
/// `DECOR_RULES.decorBack(entity, { w, g, s })`: never more than the room's units; `has_account` whether the save has
/// the Empire's account (a sale's gold goes there).
pub fn decor_back_rule(
    units: &Map<String, Value>,
    room: &str,
    g: f64,
    sale: bool,
    has_account: bool,
) -> ActOutcome<BackDone> {
    let held = units.get(room).map_or(0.0, |v| v.as_f64().unwrap_or(f64::NAN));
    if !(held > 0.0) {
        return ActOutcome::Refused(DECOR_BACK_NONE);
    }
    let gold = g.min(held);
    if sale && !has_account {
        return ActOutcome::Refused(REFUSED);
    }
    ActOutcome::Done(BackDone { gold, left: (held > gold).then_some(held - gold) })
}

/// `roomPay(r, rows)`'s act arguments: `{ w, p }`, each row `[now, was]` or `[now, was, station]`.
pub fn decor_pay_args(row: &str, rows: &[PayRow]) -> Value {
    let p: Vec<Value> = rows
        .iter()
        .map(|r| match &r.station {
            Some(s) => json!([num(r.now), num(r.was), s]),
            None => json!([num(r.now), num(r.was)]),
        })
        .collect();
    json!({ "w": row, "p": p })
}
/// `roomBack(row, g, sale)`'s act arguments, or None where nothing is asked (the record holds `held`).
pub fn decor_back_args(row: &str, g: f64, held: f64, sale: bool) -> Option<Value> {
    let ask = 0f64.max(g).min(held);
    if !(ask > 0.0) {
        return None;
    }
    let mut m = Map::new();
    m.insert("w".into(), Value::String(row.into()));
    m.insert("g".into(), num(ask));
    if sale {
        m.insert("s".into(), Value::from(1));
    }
    Some(Value::Object(m))
}

/// `decorEditPrice(radius, was, scale)`: a placed piece resized, priced (one's own item free; a figure grown, free).
pub fn decor_edit_price(radius: f64, was: &Value, scale: f64) -> Rescale {
    if truthy(get(Some(was), "item")) {
        return Rescale { pay: 0.0, refund: 0.0, paid: 0.0 };
    }
    let priced = decor_rescale(radius, get(Some(was), "paid"), scale);
    if decor_is_figure(Some(was)) && priced.pay > 0.0 {
        let paid = get(Some(was), "paid").and_then(Value::as_f64).unwrap_or(f64::NAN);
        return Rescale { pay: 0.0, refund: 0.0, paid };
    }
    priced
}
/// `decorEditText({ pay, refund })`: free, what it costs, or what comes back.
pub fn decor_edit_text(r: &Rescale) -> String {
    if r.pay > 0.0 {
        format!("{} gold", super::val::num_str(r.pay))
    } else if r.refund > 0.0 {
        format!("{} gold back", super::val::num_str(r.refund))
    } else {
        "free".into()
    }
}
