//! `src/systems/giftProofs.js`: the page's half of the load gifts. Each piece a gift put in the pack is told by the
//! gift's name, so the pack watch asks the home for it under the kind `gift` while the gift is owed.

use serde_json::{Map, Value};

/// `src/net/realm/giftBook.js` GIFT_KIND, GIFT_GROUP and the gifts' marks, in their order.
pub const GIFT_KIND: &str = "gift";
pub const GIFT_GROUP: &str = "UselessItems2";
pub const GIFTS: [(&str, &str); 5] = [
    ("wallet", "walletGift"),
    ("binder", "binderGift"),
    ("picks", "lockpickGift"),
    ("stones", "portalGift"),
    ("book", "portalBookGift"),
];

/// The templates each gift's pieces are of (`GIFT_TEMPLATES`).
pub fn gift_pieces(name: &str) -> &'static [f64] {
    match name {
        "wallet" => &[580.0],
        "binder" => &[582.0, 581.0],
        "picks" => &[584.0],
        "stones" => &[572.0],
        "book" => &[577.0],
        _ => &[],
    }
}

/// `giftMarksOf(entity)`: each gift's mark as the entity holds it, 0 where it is not a safe integer.
pub fn gift_marks_of(entity: &Value) -> Map<String, Value> {
    GIFTS
        .iter()
        .map(|(name, mark)| {
            let v = entity.get(*mark).and_then(Value::as_f64).filter(|x| crate::js::is_safe_integer(*x));
            (name.to_string(), Value::from(v.unwrap_or(0.0)))
        })
        .collect()
}

/// `giftsTold(entity, before)`: the `(pack index, gift name)` pairs to tell (`proofTold(item, GIFT_KIND, name)`), for
/// every gift whose mark rose since `before`.
pub fn gifts_told(entity: &Value, before: &Map<String, Value>) -> Vec<(usize, &'static str)> {
    let now = gift_marks_of(entity);
    let items = entity.get("items").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    let mut out = Vec::new();
    for (name, _) in GIFTS {
        let n = now.get(name).and_then(Value::as_f64).unwrap_or(0.0);
        let b = before.get(name).and_then(Value::as_f64).unwrap_or(0.0);
        // a mark that did not rise (NaN never does)
        if n.partial_cmp(&b) != Some(std::cmp::Ordering::Greater) {
            continue;
        }
        for (i, it) in items.iter().enumerate() {
            let in_group = it.get("group").and_then(Value::as_str) == Some(GIFT_GROUP);
            let t = it.get("templateIndex").and_then(Value::as_f64);
            if in_group && t.is_some_and(|t| gift_pieces(name).contains(&t)) {
                out.push((i, name));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn told_by_rise() {
        let e = json!({ "binderGift": 1, "items": [
            { "group": "UselessItems2", "templateIndex": 581 },
            { "group": "UselessItems2", "templateIndex": 580 },
            { "group": "Other", "templateIndex": 582 } ] });
        assert_eq!(gifts_told(&e, &Map::new()), vec![(0, "binder")]);
        assert!(gifts_told(&e, &gift_marks_of(&e)).is_empty());
    }
}
