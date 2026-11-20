//! `src/systems/containerPreview.js`: what an interior container's hover peek shows - the items already held there,
//! never a roll. Nothing for a shut house, a hall, a stock not yet born or one due a restock.

use serde_json::Value;

/// The house's state the peek reads.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PeekBag {
    pub owned: bool,
    pub shut: bool,
    pub hall: bool,
    pub unborn: bool,
}

/// `containerPreviewItems(key, containers, bag)`: `needs_restock(c)` is `src/systems/shopStock.js` needsRestock at today.
pub fn container_preview_items<'a>(
    key: &str,
    containers: &'a Value,
    bag: &PeekBag,
    needs_restock: impl Fn(&Value) -> bool,
) -> Option<&'a Vec<Value>> {
    let i = key.strip_prefix("container:")?;
    if bag.shut || bag.hall || bag.unborn {
        return None;
    }
    let c = match containers {
        Value::Array(a) => index_of(i).and_then(|n| a.get(n)),
        Value::Object(o) => o.get(&crate::js::num_str(crate::js::number(i))),
        _ => None,
    }?;
    let items = c.get("items")?.as_array()?;
    if !bag.owned && needs_restock(c) {
        return None;
    }
    Some(items)
}

/// `Number(s)` as an array index.
fn index_of(s: &str) -> Option<usize> {
    let n = crate::js::number(s);
    (crate::js::is_integer(n) && n >= 0.0).then_some(n as usize)
}

/// `decorPreviewItems(key, bag)`: `storage_of(id)` is whether the decor piece holds things; `items_of(id)` its items.
pub fn decor_preview_items(
    key: &str,
    bag: &PeekBag,
    storage_of: impl Fn(&str) -> bool,
    items_of: impl Fn(&str) -> Option<Vec<Value>>,
) -> Option<Vec<Value>> {
    let id = key.strip_prefix("decor:")?;
    if !storage_of(id) || bag.hall || bag.shut {
        return None;
    }
    items_of(id)
}
