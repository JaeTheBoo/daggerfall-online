//! `src/systems/actPlace.js` and src/systems/court.js's purse: where an act with a place is asked, as its rule reads it, and the
//! gold a rule tests and takes (`totalGoldAmount`, `deductGold`, letters of credit and all).
//!
//! Through a home the act carries the seat the home read (`a.at`), and the judge answers what stands there from the
//! game's files (game-server/src/judgePlaces.js sets the reader). The page's own run carries no seat, and the client
//! sets no reader: a seated act reads as a place no reader can place, so its rule refuses it.

use serde_json::Value;

use crate::js;

/// What `actPlaceOf(a)` answers.
#[derive(Clone, Debug, PartialEq)]
pub enum Seat {
    /// The act carries no seat (null): the page's own run.
    Unseated,
    /// A seat no reader can place (false): the rule refuses it.
    Unknown,
    /// The place the reader answered: `kind`, `regionIndex`, `building` ... as src/systems/actPlace.js's ActPlace.
    At(Value),
}

impl Seat {
    /// The place, when there is one.
    pub fn place(&self) -> Option<&Value> {
        match self {
            Seat::At(p) => Some(p),
            _ => None,
        }
    }
}

/// `actSeated(a)`: the act carries a seat, a non-empty string.
pub fn act_seated(a: &Value) -> bool {
    a.get("at").and_then(Value::as_str).is_some_and(|s| !s.is_empty())
}

/// The judge's reader of a seat's place (`setActPlaces`): None for none.
pub type PlaceReader<'a> = &'a dyn Fn(&str) -> Option<Value>;

/// `actPlaceOf(a)` with the judge's reader; the client passes None.
pub fn act_place_of(a: &Value, reader: Option<PlaceReader>) -> Seat {
    if !act_seated(a) {
        return Seat::Unseated;
    }
    match reader.and_then(|r| r(a["at"].as_str().unwrap_or_default())) {
        Some(p) if !p.is_null() => Seat::At(p),
        _ => Seat::Unknown,
    }
}

/// src/systems/inventory.js `LETTER_OF_CREDIT_TEMPLATE`.
pub const LETTER_OF_CREDIT_TEMPLATE: f64 = 275.0;

/// `goldPiecesOf(entity)`: `goldPieces ?? 0`.
fn gold_pieces_of(entity: &Value) -> f64 {
    match entity.get("goldPieces") {
        None | Some(Value::Null) => 0.0,
        v => js::to_number(v),
    }
}

fn is_letter(it: &Value) -> bool {
    it.get("templateIndex").and_then(Value::as_f64) == Some(LETTER_OF_CREDIT_TEMPLATE)
}

/// `value ?? 0`.
fn value_of(it: &Value) -> f64 {
    match it.get("value") {
        None | Some(Value::Null) => 0.0,
        v => js::to_number(v),
    }
}

/// src/systems/court.js `totalGoldAmount(player)`: the coins and every letter of credit in the pack, by value.
pub fn total_gold_amount(entity: &Value) -> f64 {
    let items = entity.get("items").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    gold_pieces_of(entity) + items.iter().filter(|it| is_letter(it)).fold(0.0, |s, it| s + value_of(it))
}

/// src/systems/court.js `deductGold(player, amount)` (PlayerEntity.DeductGoldAmount): the purse when it covers it all, else the
/// letters first and the purse for the rest. Answers the shortfall; nothing is taken for an amount not above 0.
pub fn deduct_gold(entity: &mut Value, amount: f64) -> f64 {
    if !(amount > 0.0) {
        return 0.0;
    }
    if !entity.is_object() {
        return amount;
    }
    let purse = gold_pieces_of(entity);
    if amount <= purse {
        entity["goldPieces"] = js_num(purse - amount);
        return 0.0;
    }
    let mut owed = amount;
    if let Some(items) = entity.get_mut("items").and_then(Value::as_array_mut) {
        while let Some(at) = items.iter().position(is_letter) {
            let v = value_of(&items[at]);
            if owed < v {
                items[at]["value"] = js_num(v - owed);
                owed = 0.0;
                break;
            }
            owed -= v;
            items.remove(at);
        }
    }
    if owed > 0.0 {
        if owed <= purse {
            entity["goldPieces"] = js_num(purse - owed);
            return 0.0;
        }
        owed -= purse;
        entity["goldPieces"] = js_num(0.0);
        return owed;
    }
    0.0
}

/// A number as serde holds a JS number: whole numbers as integers, so the JSON reads as the JS writes it.
pub(crate) fn js_num(x: f64) -> Value {
    if x.fract() == 0.0 && x.abs() < 9_007_199_254_740_992.0 {
        Value::from(x as i64)
    } else {
        Value::from(x)
    }
}
