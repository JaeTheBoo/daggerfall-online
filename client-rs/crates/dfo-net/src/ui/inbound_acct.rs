//! pkg-panels-acct: the account-side windows' state, read from what dfo-net already receives (the character record
//! the account service and the relay hand over). Each reader names the JS rule it ports.

use serde_json::Value;

/// src/systems/court.js `totalGoldAmount`: the purse and the letters of credit.
pub fn total_gold(record: &Value) -> f64 {
    dfo_rulesd::systems::act_place::total_gold_amount(record)
}

/// The pack's items, in the record's order.
pub fn pack_items(record: &Value) -> impl Iterator<Item = &Value> {
    record.get("items").and_then(Value::as_array).into_iter().flatten()
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}

/// src/ui/item/itemMakerWindow.js `itemMakerFilter`: whether `item` is listed on `tab` (the tab's JS name).
// shortcut: keptEnchantments is read as "no enchantments, not legendary"; a crafted jewel, an identified Rare and a
// Gilded piece (enchanting.js craftedJewelRecipe/rareKeeps/gildedKeeps) are refused here. Upgrade when those three
// are ported to Rust.
pub fn item_maker_filter(item: &Value, tab: &str) -> bool {
    if s(item, "rarity") == "legendary" || s(item, "rarity") == "aetheric" {
        return false;
    }
    if item.get("enchantments").and_then(Value::as_array).is_some_and(|l| !l.is_empty()) {
        return false;
    }
    let group = s(item, "group");
    if group == "UselessItems2" || item.get("potionRecipe").is_some_and(|p| !p.is_null()) {
        return false;
    }
    let weapon_or_armor =
        (group == "Weapons" || group == "Armor") && !(group == "Weapons" && s(item, "name") == "Arrow");
    match tab {
        "WeaponsAndArmor" => weapon_or_armor,
        "Ingredients" => group == "Gems",
        "ClothingAndMisc" => matches!(group, "MensClothing" | "WomensClothing" | "Jewellery"),
        _ => false,
    }
}

/// An item's stack (`stackCount`, 1 when absent).
pub fn stack_count(item: &Value) -> u32 {
    item.get("stackCount").and_then(Value::as_u64).unwrap_or(1) as u32
}

/// src/ui/holdingsPages.js `stableProviderFor`'s `hasHorse`/`hasCart` over the record's pack (inventory_session's
/// has_horse/has_cart, as pane_feed's transport rows read them).
pub fn stable_owned(record: &Value) -> (bool, bool) {
    let items = record.get("items").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    let o = crate::pane_feed::transport_owned(items, false);
    (o.horse, o.cart)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maker_lists_plain_weapons_not_arrows_or_enchanted() {
        let sword = json!({"group": "Weapons", "name": "Longsword"});
        assert!(item_maker_filter(&sword, "WeaponsAndArmor"));
        assert!(!item_maker_filter(&json!({"group": "Weapons", "name": "Arrow"}), "WeaponsAndArmor"));
        assert!(!item_maker_filter(&json!({"group": "Armor", "enchantments": [{"type": 1}]}), "WeaponsAndArmor"));
        assert!(item_maker_filter(&json!({"group": "Gems"}), "Ingredients"));
        assert!(!item_maker_filter(&sword, "MagicItems"));
    }
}
