//! The pack's pages (`src/ui/packPages.js`): which page an item is listed on.

use dfo_items::inventory::{is_enchanted, LETTER_OF_CREDIT_TEMPLATE};
use dfo_items::item::Item;
use serde_json::{json, Value};

use crate::js::{ge, le};

/// `PACK_PAGES`: the pages, in the pack's order, with their words.
pub const PACK_PAGES: [(&str, &str); 9] = [
    ("weapons", "Weapons"),
    ("armor", "Armor"),
    ("clothing", "Clothing"),
    ("magic", "Magic"),
    ("potions", "Potions"),
    ("ingredients", "Ingredients"),
    ("books", "Books"),
    ("valuables", "Valuables"),
    ("misc", "Misc"),
];

const VALUABLES: [&str; 6] = ["Gems", "Jewellery", "Currency", "Paintings", "Deeds", "Artifacts"];

/// `isIngredientTemplate(i)` (src/ui/native/nativeInventory.js): templates 0 to 77 are ingredients, `i` compared as JS
/// does (null reads 0, a numeric string its number).
pub fn is_ingredient_template(i: Option<&Value>) -> bool {
    ge(i, Some(&json!(0))) && le(i, Some(&json!(77)))
}

/// `pageOf(it)`: the page an item is listed on (`misc` for none).
pub fn page_of(it: &Value) -> &'static str {
    let Some(item) = Item::from_value(it) else { return "misc" };
    let tpl = item.num("templateIndex");
    if is_enchanted(&item) || tpl == Some(dfo_magic::maker::SPELLBOOK_TEMPLATE_INDEX) {
        return "magic";
    }
    let g = it.get("group").and_then(Value::as_str).unwrap_or("\0");
    match g {
        "Weapons" => return "weapons",
        "Armor" => return "armor",
        "MensClothing" | "WomensClothing" => return "clothing",
        "UselessItems1" if tpl == Some(dfo_loot::generate::POTION_TEMPLATE_INDEX as f64) => return "potions",
        _ => {}
    }
    if VALUABLES.contains(&g)
        || dfo_sysb::sw::wallet_item::is_wallet_item(it)
        || (g == "MiscItems" && tpl == Some(LETTER_OF_CREDIT_TEMPLATE as f64))
    {
        return "valuables";
    }
    if is_ingredient_template(it.get("templateIndex")) {
        return "ingredients";
    }
    if g == "Books"
        || g == "Maps"
        || dfo_realm::iliac::items::is_card_binder(it)
        || dfo_realm::iliac::items::is_iliac_card(it)
    {
        return "books";
    }
    "misc"
}
