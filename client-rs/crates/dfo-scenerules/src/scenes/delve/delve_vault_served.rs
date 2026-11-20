//! A delve's vault share as the server rolls it (`src/scenes/delve/delveVaultServed.js`): the page's own vault as a spoils
//! list, and a served roll split into the gold paid now and the pieces left to lay.

use serde_json::{json, Value};

/// src/systems/inventory.js `isGoldPieces` over a JSON piece.
pub fn is_gold_value(it: &Value) -> bool {
    it.get("group").and_then(Value::as_str) == Some("Currency")
        && it.get("templateIndex").and_then(Value::as_f64) == Some(dfo_items::inventory::GOLD_TEMPLATE as f64)
}

/// `vaultAsSpoils(items)`: gold pieces as `{ kind: 'gold', gold }`, every other piece as `{ kind: 'item', item }`.
pub fn vault_as_spoils(items: &[Value]) -> Vec<Value> {
    items
        .iter()
        .map(|it| {
            if is_gold_value(it) {
                let gold = match it.get("stackCount") {
                    None | Some(Value::Null) => json!(0),
                    Some(v) => v.clone(),
                };
                json!({ "kind": "gold", "gold": gold })
            } else {
                json!({ "kind": "item", "item": it })
            }
        })
        .collect()
}

/// A roll split as `laid` does it: the gold entries to pay (each `{ kind: 'gold', gold }` with gold over 0, paid
/// with src/systems/spoilHome.js `spoilGold(p)`'s tag) and the pieces left to lay.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Laid {
    pub gold: Vec<Value>,
    pub items: Vec<Value>,
}

/// src/scenes/delve/delveVaultServed.js `laid`: the gold to pay and the pieces to lay, in the roll's order.
/// CLIENT-DECIDES: the page pays the gold itself (addGoldPieces); the server must pay it with the claimed slot.
pub fn vault_laid(roll: &[Value]) -> Laid {
    let mut out = Laid::default();
    for p in roll {
        match p.get("kind").and_then(Value::as_str) {
            Some("gold") if crate::js::gt(p.get("gold"), Some(&json!(0))) => out.gold.push(p.clone()),
            Some("item") if crate::js::truthy(p.get("item")) => out.items.push(p["item"].clone()),
            _ => {}
        }
    }
    out
}

/// What `openVaultShare` does next.
#[derive(Clone, Debug, PartialEq)]
pub enum VaultShare {
    /// No home serves spoils: show the page's own roll.
    Own,
    /// A served share with no receipt: show nothing.
    Empty,
    /// The home's answer is in hand: lay it (None: the home refused the share, show null).
    Lay(Option<Vec<Value>>),
    /// Ask the home (`servedSpoils('delve', receipt, local)`) and lay its answer when it comes.
    Ask,
}

/// `openVaultShare(receipt, own, entity, show)`'s step. `now` is src/systems/spoilHome.js `spoilsNow('delve', receipt, local)`:
/// None for undefined (not in hand), Some(None) for null, Some(Some(roll)) for a roll.
pub fn open_vault_share(served: bool, receipt: &str, now: impl FnOnce() -> Option<Option<Vec<Value>>>) -> VaultShare {
    if !served {
        return VaultShare::Own;
    }
    if receipt.is_empty() {
        return VaultShare::Empty;
    }
    match now() {
        Some(roll) => VaultShare::Lay(roll),
        None => VaultShare::Ask,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laid_pays_gold_over_zero_and_lays_items() {
        let roll = vec![
            json!({ "kind": "gold", "gold": 5 }),
            json!({ "kind": "gold", "gold": 0 }),
            json!({ "kind": "item", "item": { "n": 1 } }),
            json!({ "kind": "item", "item": null }),
            json!(null),
        ];
        let l = vault_laid(&roll);
        assert_eq!(l.gold, vec![json!({ "kind": "gold", "gold": 5 })]);
        assert_eq!(l.items, vec![json!({ "n": 1 })]);
    }

    #[test]
    fn share_steps() {
        assert_eq!(open_vault_share(false, "r", || None), VaultShare::Own);
        assert_eq!(open_vault_share(true, "", || None), VaultShare::Empty);
        assert_eq!(open_vault_share(true, "r", || None), VaultShare::Ask);
        assert_eq!(open_vault_share(true, "r", || Some(None)), VaultShare::Lay(None));
    }
}
