//! A bundle's contents as the Aurum shop lists them (`src/ui/enhanced/enhancedShop.js` shopBundleRows) and whether the
//! account holds a ware (`shopHeldAny`): the card's word for a ware sold alone, else the wardrobe's.
//!
//! The wares and their closure are dfo-netrest `laws::shop`'s. A ware's name and a kind's word are the host's text
//! (the player's language), handed in.

use dfo_items::js::truthy;
use dfo_netrest::laws::shop::{shop_closure, shop_ware_by_id, Ware};
use serde_json::Value;

/// `rowOf(flow, id)`: the card's row for a ware.
fn row_of<'a>(flow: &'a Value, id: &str) -> Option<&'a Value> {
    flow.get("shop")?.get("wares")?.as_array()?.iter().find(|r| r.get("id").and_then(Value::as_str) == Some(id))
}

/// `shopHeldAny(flow, id)`: the card's row says held, or the wardrobe lists the ware's key under its kind.
pub fn shop_held_any(flow: &Value, id: &str) -> bool {
    if row_of(flow, id).is_some_and(|r| truthy(r.get("held"))) {
        return true;
    }
    let wd = flow.get("wardrobe");
    let (Some(w), true) = (shop_ware_by_id(Some(id)), truthy(wd)) else { return false };
    let wd = wd.unwrap_or(&Value::Null);
    let has = |list: Option<&Value>| {
        list.and_then(Value::as_array).is_some_and(|l| l.iter().any(|k| k.as_str() == Some(w.key)))
    };
    match w.kind {
        "title" => has(wd.get("titles")),
        "glyph" => has(wd.get("glyphs")),
        "aura" => has(wd.get("auras")),
        "armory" => has(wd.get("armoryHeld")),
        "kill" | "portal" | "mount" => has(wd.get("effectsHeld").and_then(|e| e.get(w.kind))),
        "icon" => has(wd.get("icons")),
        _ => false,
    }
}

/// One row of a bundle's contents.
#[derive(Clone, Debug, PartialEq)]
pub struct BundleRow {
    pub id: String,
    /// The ware's name, or its id where no ware has it.
    pub name: String,
    /// Its kind's word, or "" where no ware has the id.
    pub kind: String,
    /// The account holds it.
    pub held: bool,
    /// The account holds part of it (a giver inside, a piece of a set), which its price takes off.
    pub part: bool,
}

/// `shopBundleRows(flow, w)`: each ware `gives` lists, with its name (`name_of`, shopWareName), its kind's word
/// (`kind_of`, KIND_TEXT, the kind itself where it has none), whether it is held and whether part of it is.
pub fn shop_bundle_rows(
    flow: &Value,
    gives: &[&str],
    name_of: impl Fn(&Ware) -> String,
    kind_of: impl Fn(&str) -> Option<String>,
) -> Vec<BundleRow> {
    gives
        .iter()
        .map(|&id| {
            let g = shop_ware_by_id(Some(id));
            let held = shop_held_any(flow, id);
            BundleRow {
                id: id.to_string(),
                name: g.map_or_else(|| id.to_string(), &name_of),
                kind: g.map_or_else(String::new, |g| kind_of(g.kind).unwrap_or_else(|| g.kind.to_string())),
                held,
                part: !held && shop_closure(Some(id)).iter().any(|&x| x != id && shop_held_any(flow, x)),
            }
        })
        .collect()
}
