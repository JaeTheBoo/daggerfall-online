//! src/systems/item/itemDiscard.js: why a piece may not be destroyed, the destroy made on a pack, and its words.
//!
//! A counted face (a Soul Cake, a Hearth Offering) is let go through the account service's door, which is the host's:
//! [`destroy_piece`] answers [`Destroy::AskService`] for it, and the host asks the service and restacks the pack.

use serde_json::Value;

use super::marks::{is_locked, locked_text, Binds};
use crate::js::{to_number, truthy, value_to_string};

/// `SOUL_CAKE_TEMPLATE` (src/net/festivalLaw.js).
pub const SOUL_CAKE_TEMPLATE: f64 = 2000.0;
/// `HEARTH_OFFERING_TEMPLATE` (src/net/festivalLaw.js).
pub const HEARTH_OFFERING_TEMPLATE: f64 = 2001.0;

/// `countedKind(item)`: the count a piece is a face of ('cakes', 'bowls'), or none.
pub fn counted_kind(item: &Value) -> Option<&'static str> {
    if item.get("group").and_then(Value::as_str) != Some("UselessItems2") {
        return None;
    }
    match item.get("templateIndex").map(value_to_string).as_deref() {
        Some("2000") => Some("cakes"),
        Some("2001") => Some("bowls"),
        _ => None,
    }
}

/// `discardRefusal(item)`: 'not' (no mark binds it), 'kept' (its row binds it), 'dismantle' (the Broker pays for it),
/// 'quest', 'worn' or 'locked'; `None` when it may be destroyed.
pub fn discard_refusal(b: &Binds, item: &Value) -> Option<&'static str> {
    if !(item.is_object() || item.is_array()) {
        return Some("not");
    }
    if counted_kind(item).is_none() {
        if b.book.of(item.get("templateIndex").and_then(Value::as_f64)).is_some_and(|t| t.bound == Some(true)) {
            return Some("kept");
        }
        if item.get("bound") != Some(&Value::Bool(true)) {
            return Some("not");
        }
        if dfo_tail::sigil::broker::dismantle_stones(Some(item)) > 0.0 && !b.is_realm_locked(item) {
            return Some("dismantle");
        }
    }
    if truthy(item.get("questItem")) {
        return Some("quest");
    }
    if !matches!(item.get("equipSlot"), None | Some(Value::Null)) {
        return Some("worn");
    }
    if is_locked(item) {
        return Some("locked");
    }
    None
}

/// `discardable(item)`.
pub fn discardable(b: &Binds, item: &Value) -> bool {
    discard_refusal(b, item).is_none()
}

/// `Math.max(1, item.stackCount ?? 1)`.
fn count_of(item: &Value) -> f64 {
    match item.get("stackCount") {
        None | Some(Value::Null) => 1.0,
        Some(v) => crate::js::max(1.0, to_number(Some(v))),
    }
}

/// A destroy's answer.
#[derive(Clone, Debug, PartialEq)]
pub enum Destroy {
    /// Done: the piece or its whole stack out of the pack.
    Done { count: f64 },
    /// Refused, nothing moved: a refusal's reason, 'gone' (not in the pack) or 'counted' (a face; discardItem only).
    Refused(&'static str),
    /// A counted face: the host asks the service to let `n` of `kind` go.
    AskService { kind: &'static str, n: f64 },
}

/// `discardItem(item, { items })`: the piece at `at` in the pack (`None` for one the pack does not hold) out, all of
/// its stack or none.
pub fn discard_item(b: &Binds, items: &mut Vec<Value>, at: Option<usize>) -> Destroy {
    let Some(i) = at.filter(|i| *i < items.len()) else { return Destroy::Refused("gone") };
    let item = &items[i];
    if let Some(why) = discard_refusal(b, item).or(counted_kind(item).map(|_| "counted")) {
        return Destroy::Refused(why);
    }
    let count = count_of(item);
    items.remove(i);
    Destroy::Done { count }
}

/// `destroyPiece(item, { items })`: gear through [`discard_item`]; a counted face refused as the discard refuses,
/// else asked of the service. With no service door the host answers 'offline' ([`OFFLINE_TEXT`]).
pub fn destroy_piece(b: &Binds, items: &mut Vec<Value>, at: Option<usize>) -> Destroy {
    let Some(kind) = at.and_then(|i| items.get(i)).and_then(counted_kind) else { return discard_item(b, items, at) };
    let item = &items[at.unwrap_or_default()];
    match discard_refusal(b, item) {
        Some(why) => Destroy::Refused(why),
        None => Destroy::AskService { kind, n: count_of(item) },
    }
}

/// The festival's refusal when the service cannot be heard (festivalRefusalText('offline')).
pub const OFFLINE_TEXT: &str = "The Wyrd cannot hear you right now.";

/// `destroyAct()`.
pub const DESTROY_ACT: &str = "Destroy";

/// `destroyAsk(name, n)`: the question and its warning.
pub fn destroy_ask(name: &str, n: f64) -> [String; 2] {
    let gone = if n == 1.0 {
        "It is gone for good. This cannot be undone.".to_string()
    } else {
        format!("All {} are gone for good. This cannot be undone.", crate::js::number_to_string(n))
    };
    [format!("Destroy {name}?"), gone]
}

/// `destroyInstead(n)`: the classic offer under a refusal.
pub fn destroy_instead(n: f64) -> String {
    if n == 1.0 {
        "Destroy it instead? It is gone for good.".into()
    } else {
        format!("Destroy all {} instead? They are gone for good.", crate::js::number_to_string(n))
    }
}

/// `destroyedText(name)`.
pub fn destroyed_text(name: &str) -> String {
    format!("Destroyed: {name}.")
}

/// `destroyRefusalText(name, why)`: the lock's, the worn piece's and the moved piece's words; `None` elsewhere.
pub fn destroy_refusal_text(name: &str, why: Option<&str>) -> Option<String> {
    match why? {
        "locked" => Some(locked_text(name)),
        "worn" => Some(format!("Take off {name} before destroying it.")),
        "gone" => Some(format!("{name} has moved in your pack. Nothing was destroyed.")),
        _ => None,
    }
}
