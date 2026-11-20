//! src/systems/item/itemIds.js: which pieces earn a ledger id, a piece's key in the ledger, the keys a character carries, the
//! pieces a set of keys names, and stamping fresh ids on the character's own lists.
//!
//! Left out: `tradeHeldNotice` and its words (the trade hold's notice: the player's language and the realm trade
//! law's notices) and `setStowedKeys` / `carriedPieces` (a registered host callback; the host keeps the stowed keys).

use std::collections::BTreeSet;

use serde_json::Value;

/// The Letter of Credit's template: always valuable.
pub const LETTER_OF_CREDIT_TEMPLATE: f64 = 275.0;
/// The tiers a piece wears that make it valuable.
pub const VALUABLE_TIERS: [&str; 5] = ["magic", "rare", "legendary", "aetheric", "gilded"];

/// `ITEM_UID_RE` / `PROVENANCE_RE`: sixteen lowercase hex.
pub fn hex16(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `valuablePiece(it)`: whether a piece earns an id - never a bound or quest piece, nor a stack.
pub fn valuable_piece(it: &Value) -> bool {
    let Some(o) = it.as_object() else { return false };
    if o.get("bound") == Some(&Value::Bool(true)) || o.get("questItem") == Some(&Value::Bool(true)) {
        return false;
    }
    if let Some(n) = o.get("stackCount").and_then(Value::as_f64) {
        if n.fract() == 0.0 && n.is_finite() && n > 1.0 {
            return false;
        }
    }
    if o.get("templateIndex").and_then(Value::as_f64) == Some(LETTER_OF_CREDIT_TEMPLATE) {
        return true;
    }
    o.get("rarity").and_then(Value::as_str).is_some_and(|r| VALUABLE_TIERS.contains(&r))
        || o.get("magic") == Some(&Value::Bool(true))
        || o.get("artifact") == Some(&Value::Bool(true))
        || o.get("provenance").is_some_and(Value::is_string)
}

/// `ledgerKeyOf(it)`: a crafted piece's provenance, any other valuable piece's id, or `None` (a piece the ledger does
/// not follow).
pub fn ledger_key_of(it: &Value) -> Option<String> {
    if !valuable_piece(it) {
        return None;
    }
    if let Some(p) = it.get("provenance").and_then(Value::as_str) {
        if hex16(p) {
            return Some(p.to_string());
        }
    }
    it.get("uid").and_then(Value::as_str).filter(|u| hex16(u)).map(String::from)
}

/// The character's own five lists: the pack, the wagon, the Materials Bag, the furnisher's and the repairer's.
pub const OWN_LISTS: [&str; 5] = ["items", "wagonItems", "bagItems", "furnishings", "otherItems"];

fn own_lists(entity: &Value) -> impl Iterator<Item = &Vec<Value>> {
    OWN_LISTS.iter().filter_map(move |k| entity.get(*k).and_then(Value::as_array))
}

/// `carriedLedgerKeys(entity)`: the ledger keys the character carries in its own lists.
pub fn carried_ledger_keys(entity: &Value) -> BTreeSet<String> {
    own_lists(entity).flatten().filter_map(ledger_key_of).collect()
}

/// `lockedPiecesOf(entity, keys)`: every piece in the character's own lists that `keys` name, and how many keys named
/// none there.
pub fn locked_pieces_of<'a>(entity: &'a Value, keys: &[String]) -> (Vec<&'a Value>, usize) {
    let want: BTreeSet<&str> = keys.iter().map(String::as_str).collect();
    let mut found = BTreeSet::new();
    let mut pieces = Vec::new();
    for it in own_lists(entity).flatten() {
        if let Some(k) = ledger_key_of(it) {
            if want.contains(k.as_str()) {
                pieces.push(it);
                found.insert(k);
            }
        }
    }
    (pieces, want.len() - found.len())
}

/// `mintItemId(rand)`: sixteen hex from eight bytes (the platform's CSPRNG's, handed in).
pub fn mint_item_id(bytes: [u8; 8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `stampItemIds(entity, rand)`: every valuable piece of the character's own lists without a well-formed id is given
/// one (`rand` fills each id's eight bytes), in place. Answers how many were stamped.
pub fn stamp_item_ids(entity: &mut Value, rand: &mut dyn FnMut() -> [u8; 8]) -> usize {
    let mut n = 0;
    for k in OWN_LISTS {
        let Some(list) = entity.get_mut(k).and_then(Value::as_array_mut) else { continue };
        for it in list.iter_mut() {
            if !valuable_piece(it) || it.get("uid").and_then(Value::as_str).is_some_and(hex16) {
                continue;
            }
            if let Some(o) = it.as_object_mut() {
                o.insert("uid".into(), Value::String(mint_item_id(rand())));
                n += 1;
            }
        }
    }
    n
}
