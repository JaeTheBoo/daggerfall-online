//! A piece's marks and what they close: src/systems/item/itemLock.js (the player's lock), src/systems/item/itemJunk.js (the junk mark),
//! src/systems/item/itemBound.js (bound by nature or by the realm's lock) and src/systems/item/itemKinds.js (the template indices the
//! predicates name, isLightSource, isPotion).
//!
//! The realm's locked ledger keys are module state in the JS (setRealmLocked); here they are [`Binds`]'s, beside the
//! template book.
//!
//! Full paths of the JS this module ports: `src/systems/item/itemJunk.js`, `src/systems/item/itemKinds.js`.

use dfo_items::templates::TemplateBook;
use serde_json::Value;

// ---- src/systems/item/itemLock.js ----

/// `isLocked(item)`.
pub fn is_locked(item: &Value) -> bool {
    item.get("locked") == Some(&Value::Bool(true))
}

/// `setLocked(item, on)`: whether it could (an object to write on). Unlocked is the field absent.
pub fn set_locked(item: &mut Value, on: bool) -> bool {
    let Some(m) = item.as_object_mut() else { return false };
    if on {
        m.insert("locked".into(), Value::Bool(true));
    } else {
        m.shift_remove("locked");
    }
    true
}

/// `toggleLocked(item)`: the lock it now has.
pub fn toggle_locked(item: &mut Value) -> bool {
    let on = !is_locked(item);
    set_locked(item, on);
    is_locked(item)
}

/// `LOCK_CLOSES`: the ways out a lock closes.
pub const LOCK_CLOSES: [&str; 3] = ["drop", "sell", "trade"];

/// `lockRefuses(item, way)`.
pub fn lock_refuses(item: &Value, way: &str) -> bool {
    is_locked(item) && LOCK_CLOSES.contains(&way)
}

fn or_that(name: &str) -> &str {
    if name.is_empty() {
        "That"
    } else {
        name
    }
}

/// `lockedText(name)`.
pub fn locked_text(name: &str) -> String {
    format!("{} is locked. Unlock it first.", or_that(name))
}

/// `LOCKED_LINE`.
pub const LOCKED_LINE: &str = "Locked. It will not be dropped, sold or traded.";

// ---- src/systems/item/itemBound.js ----

/// What binds a piece beyond its own mark: the template rows and the realm's locked ledger keys (none offline).
pub struct Binds<'a> {
    pub book: &'a TemplateBook,
    pub realm_locked: &'a [String],
}

/// `BOUND_KEEPS`: the places a bound piece may be put.
pub const BOUND_KEEPS: [&str; 2] = ["wagon", "storage"];
/// `BOUND_TRADE_TEXT`.
pub const BOUND_TRADE_TEXT: &str = "Bound items cannot be traded.";
/// `BOUND_LINE`.
pub const BOUND_LINE: &str = "Bound. It cannot be dropped, traded or sold.";

impl Binds<'_> {
    fn row(&self, item: &Value) -> Option<&dfo_items::templates::Template> {
        self.book.of(item.get("templateIndex").and_then(Value::as_f64))
    }

    /// `isRealmLocked(item)`: its provenance or its id among the realm's locked keys.
    pub fn is_realm_locked(&self, item: &Value) -> bool {
        let has =
            |k: &str| item.get(k).and_then(Value::as_str).is_some_and(|s| self.realm_locked.iter().any(|l| l == s));
        !self.realm_locked.is_empty() && item.is_object() && (has("provenance") || has("uid"))
    }

    /// `isBoundByNature(item)`: its own mark, or its template row.
    pub fn is_bound_by_nature(&self, item: &Value) -> bool {
        item.get("bound") == Some(&Value::Bool(true)) || self.row(item).is_some_and(|t| t.bound == Some(true))
    }

    /// `isBound(item)`.
    pub fn is_bound(&self, item: &Value) -> bool {
        self.is_bound_by_nature(item) || self.is_realm_locked(item)
    }

    /// `isPackOnly(item)`: its template row keeps it in the pack.
    pub fn is_pack_only(&self, item: &Value) -> bool {
        self.row(item).is_some_and(|t| t.pack_only == Some(true))
    }

    /// `boundRefusesPut(item, kind)`: a bound piece may go only to the player's own places, a pack-only one nowhere.
    pub fn bound_refuses_put(&self, item: &Value, kind: &str) -> bool {
        self.is_bound(item) && (self.is_pack_only(item) || !BOUND_KEEPS.contains(&kind))
    }

    /// `unbound(list)`: a list without its bound pieces.
    pub fn unbound(&self, list: &[Value]) -> Vec<Value> {
        list.iter().filter(|it| !self.is_bound(it)).cloned().collect()
    }

    fn realm_locked_only(&self, item: Option<&Value>) -> bool {
        item.is_some_and(|it| !it.is_null() && self.is_realm_locked(it) && !self.is_bound_by_nature(it))
    }

    /// `boundTradeText(item)`.
    pub fn bound_trade_text(&self, item: Option<&Value>) -> &'static str {
        if self.realm_locked_only(item) {
            "A piece the realm locked cannot be traded."
        } else {
            BOUND_TRADE_TEXT
        }
    }

    /// `boundText(name, item)`.
    pub fn bound_text(&self, name: &str, item: Option<&Value>) -> String {
        if self.realm_locked_only(item) {
            realm_locked_text(name)
        } else {
            format!("{} is bound to you. It cannot be dropped, traded or sold.", or_that(name))
        }
    }

    /// `boundLine(item)`: the card's line, `None` for a piece bound by neither.
    pub fn bound_line(&self, item: &Value) -> Option<&'static str> {
        if !self.is_bound(item) {
            None
        } else if self.realm_locked_only(Some(item)) {
            Some("Locked by the realm. It stays with you and cannot be dropped, traded, sold or stored where others can take it.")
        } else {
            Some(BOUND_LINE)
        }
    }

    // ---- src/systems/item/itemJunk.js (junkable reads the binding) ----

    /// `junkable(item)`: gear, never a quest's item or a bound one.
    pub fn junkable(&self, item: &Value) -> bool {
        item.is_object()
            && item.get("group").and_then(Value::as_str).is_some_and(|g| JUNK_GROUPS.contains(&g))
            && !crate::js::truthy(item.get("questItem"))
            && !self.is_bound(item)
    }
}

/// `realmLockedText(name)`.
pub fn realm_locked_text(name: &str) -> String {
    format!(
        "{name} is locked by the realm because the same piece was found somewhere else too. It stays with you and cannot be dropped, traded, sold or stored where others can take it."
    )
}

/// `packOnlyText(name)`.
pub fn pack_only_text(name: &str) -> String {
    format!("{} stays in your pack.", or_that(name))
}

// ---- src/systems/item/itemJunk.js ----

/// `JUNK_GROUPS`: the groups the mark is for.
pub const JUNK_GROUPS: [&str; 5] = ["Weapons", "Armor", "Jewellery", "MensClothing", "WomensClothing"];
/// `JUNK_LINE`.
pub const JUNK_LINE: &str = "Junk. Sell junk at a shop puts it on the counter, and Take all leaves it behind.";

/// `isJunk(item)`.
pub fn is_junk(item: &Value) -> bool {
    item.get("junk") == Some(&Value::Bool(true))
}

/// `setJunk(item, on)`: whether it could. Marked, its lock is lifted; cleared is the field absent.
pub fn set_junk(item: &mut Value, on: bool) -> bool {
    let Some(m) = item.as_object_mut() else { return false };
    if on {
        m.insert("junk".into(), Value::Bool(true));
        m.shift_remove("locked");
    } else {
        m.shift_remove("junk");
    }
    true
}

/// `toggleJunk(item)`: the mark it now has.
pub fn toggle_junk(item: &mut Value) -> bool {
    let on = !is_junk(item);
    set_junk(item, on);
    is_junk(item)
}

/// `lockLiftsJunk(item)`: locked now, its mark is lifted.
pub fn lock_lifts_junk(item: &mut Value) {
    if is_locked(item) {
        set_junk(item, false);
    }
}

// ---- src/systems/item/itemKinds.js ----

/// `TEMPLATES`: the template indices the predicates name (ItemEnums.cs).
pub mod templates {
    pub const SPELLBOOK: f64 = 132.0;
    pub const SOUL_TRAP: f64 = 274.0;
    pub const LETTER_OF_CREDIT: f64 = 275.0;
    pub const POTION_RECIPE: f64 = 278.0;
    pub const HOUSE_DEED: f64 = 285.0;
    pub const SHIP_DEED: f64 = 286.0;
    pub const MAP: f64 = 287.0;
    pub const GLASS_BOTTLE: f64 = 83.0;
    pub const TORCH: f64 = 247.0;
    pub const LANTERN: f64 = 248.0;
    pub const BANDAGE: f64 = 249.0;
    pub const OIL: f64 = 252.0;
    pub const CANDLE: f64 = 253.0;
    pub const PARCHMENT: f64 = 279.0;
    pub const HOLY_CANDLE: f64 = 269.0;
    pub const ARROW: f64 = 131.0;
    pub const HELM: f64 = 107.0;
}

fn group_and_index(it: &Value) -> (Option<&str>, Option<f64>) {
    (it.get("group").and_then(Value::as_str), it.get("templateIndex").and_then(Value::as_f64))
}

/// `isLightSource(it)`: a Torch, Lantern or Candle, or the Holy candle (another group).
pub fn is_light_source(it: &Value) -> bool {
    use templates::*;
    match group_and_index(it) {
        (Some("UselessItems2"), Some(t)) => t == TORCH || t == LANTERN || t == CANDLE,
        (Some("ReligiousItems"), Some(t)) => t == HOLY_CANDLE,
        _ => false,
    }
}

/// `isPotion(it)`: a filled glass bottle.
pub fn is_potion(it: &Value) -> bool {
    group_and_index(it) == (Some("UselessItems1"), Some(templates::GLASS_BOTTLE))
}
