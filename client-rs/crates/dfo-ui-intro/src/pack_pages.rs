//! The pack's pages, ported from `src/ui/packPages.js`: the nine pages the spine shows, and the one page each item
//! lives on (`pageOf`). A worn item leaves the list (`filterByPage`).

/// `PACK_PAGES`: (id, label), in spine order.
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

/// `LETTER_OF_CREDIT_TEMPLATE`, `SPELLBOOK_TEMPLATE_INDEX`, `POTION_TEMPLATE_INDEX`, `WALLET_TEMPLATE`,
/// `ILIAC_CARD_TEMPLATE`, `CARD_BINDER_TEMPLATE`.
pub const LETTER_OF_CREDIT: i32 = 275;
pub const SPELLBOOK: i32 = 132;
pub const POTION: i32 = 83;
pub const WALLET: i32 = 580;
pub const ILIAC_CARD: i32 = 581;
pub const CARD_BINDER: i32 = 582;

/// What `pageOf` reads of an item.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PageItem<'a> {
    pub group: &'a str,
    pub template_index: i32,
    /// Enchantments or custom enchantments.
    pub enchanted: bool,
    /// An Iliac card carries its card id.
    pub has_card: bool,
    pub equipped: bool,
}

/// `pageOf`: the page an item lives on (total).
pub fn page_of(it: &PageItem) -> &'static str {
    let (g, t) = (it.group, it.template_index);
    if it.enchanted || t == SPELLBOOK {
        return "magic";
    }
    match g {
        "Weapons" => return "weapons",
        "Armor" => return "armor",
        "MensClothing" | "WomensClothing" => return "clothing",
        "UselessItems1" if t == POTION => return "potions",
        _ => {}
    }
    let wallet = t == WALLET && g == "UselessItems2";
    let valuable = matches!(g, "Gems" | "Jewellery" | "Currency" | "Paintings" | "Deeds" | "Artifacts");
    if valuable || wallet || (g == "MiscItems" && t == LETTER_OF_CREDIT) {
        return "valuables";
    }
    if (0..=77).contains(&t) {
        return "ingredients";
    }
    let binder = t == CARD_BINDER && g == "UselessItems2";
    let card = t == ILIAC_CARD && g == "UselessItems2" && it.has_card;
    if g == "Books" || g == "Maps" || binder || card {
        return "books";
    }
    "misc"
}

/// `filterByPage`: the unworn items on a page, as indices into `items`.
pub fn filter_by_page(items: &[PageItem], page: &str) -> Vec<usize> {
    (0..items.len()).filter(|&i| !items[i].equipped && page_of(&items[i]) == page).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gem_is_a_valuable_before_an_ingredient() {
        let gem = PageItem { group: "Gems", template_index: 0, ..Default::default() };
        assert_eq!(page_of(&gem), "valuables");
        let herb = PageItem { group: "PlantIngredients1", template_index: 5, ..Default::default() };
        assert_eq!(page_of(&herb), "ingredients");
        let potion = PageItem { group: "UselessItems1", template_index: POTION, ..Default::default() };
        assert_eq!(page_of(&potion), "potions");
        let worn = PageItem { group: "Weapons", equipped: true, ..Default::default() };
        assert!(filter_by_page(&[worn], "weapons").is_empty());
    }
}
