//! The item maker window's rules (`src/ui/item/itemMakerWindow.js`, DFU's DaggerfallItemMakerWindow): which pieces each
//! tab lists, the enchanting share's bounds, the enchantment lists' row layout, the rows the realm's enchant takes
//! again, and the name an enchant writes. The enchanting law is dfo-magic's (`enchant`); the kept-enchantment and
//! refusal checks (`src/systems/enchanting.js`) are another worker's and come in from the host. The panel and the pickers
//! are the drawing thread's.

use serde_json::Value;

use crate::js::is_safe_integer;

/// DaggerfallInventoryWindow.TabPages, in the buttons' order.
pub const TAB_PAGES: [&str; 4] = ["WeaponsAndArmor", "MagicItems", "ClothingAndMisc", "Ingredients"];
/// The rename box's limit.
pub const MAX_ITEM_NAME: usize = 31;
pub const ENTER_NEW_NAME: &str = "Enter new name : ";
pub const ROW_H_PLAIN: f64 = 7.0;
pub const ROW_H_SECONDARY: f64 = 12.0;
pub const ROW_GAP: f64 = 5.0;
pub const ROW_START_Y: f64 = 2.0;
pub const ROWS_VISIBLE: usize = 7;

/// What the host's enchanting law says of a piece: it can be taken (`keptEnchantments` answers), and it is refused
/// (`itemMakerRefuses`, an Aetheric piece).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MakerLaw {
    pub kept: bool,
    pub refused: bool,
}

/// `itemMakerFilter(item, tab, selected)`: the selected piece, an enchanted piece the maker cannot take, a refused
/// one, a useless item and a potion are out of every tab; then weapons and armour (not arrows), nothing on the magic
/// tab, clothing and jewellery, gems.
pub fn item_maker_filter(item: &Value, tab: &str, is_selected: bool, law: MakerLaw) -> bool {
    if !item.is_object() || is_selected {
        return false;
    }
    let group = item.get("group").and_then(Value::as_str).unwrap_or("");
    if !law.kept || group == "UselessItems2" || law.refused {
        return false;
    }
    if item.get("potionRecipe").is_some_and(|v| !v.is_null()) {
        return false;
    }
    let arrow = group == "Weapons" && item.get("name").and_then(Value::as_str) == Some("Arrow");
    match tab {
        "WeaponsAndArmor" => (group == "Weapons" || group == "Armor") && !arrow,
        "Ingredients" => group == "Gems",
        "ClothingAndMisc" => matches!(group, "MensClothing" | "WomensClothing" | "Jewellery"),
        _ => false,
    }
}

/// `goldDiscountPct()`: the host's Enchanting share, a whole percent strictly between 0 and 100, else 0.
pub fn gold_discount_pct(v: Option<f64>) -> f64 {
    match v {
        Some(x) if is_safe_integer(x) && x > 0.0 && x < 100.0 => x,
        _ => 0.0,
    }
}

/// `rowLayout(list, scrollPx)` over each row's parameter count: `(y, h)`, twelve tall where the effect has a parameter
/// name under it, seven else, five apart, from ROW_START_Y less the scroll.
pub fn row_layout(param_counts: &[usize], scroll_px: f64) -> Vec<(f64, f64)> {
    let mut y = ROW_START_Y - scroll_px;
    param_counts
        .iter()
        .map(|&n| {
            let h = if n > 0 { ROW_H_SECONDARY } else { ROW_H_PLAIN };
            let at = (y, h);
            y += h + ROW_GAP;
            at
        })
        .collect()
}

/// `enchContentH(list)`: the scroller's total height.
pub fn ench_content_h(param_counts: &[usize]) -> f64 {
    row_layout(param_counts, 0.0).into_iter().fold(0.0, |a, (y, h)| crate::js::max(a, y + h + ROW_GAP))
}

/// `_picks()`: the rows the player chose that still stand, in the order picked, as `(index in chosen, list)` - list 0
/// the powers, 1 the side effects. Rows are compared by identity: the host's handles.
pub fn picks<T: PartialEq>(chosen: &[T], powers: &[T], side_effects: &[T]) -> Vec<(usize, u8)> {
    chosen
        .iter()
        .enumerate()
        .filter(|(_, s)| powers.contains(s) || side_effects.contains(s))
        .map(|(k, s)| (k, if powers.contains(s) { 0 } else { 1 }))
        .collect()
}

/// The name an enchant writes: the typed name where it is not the piece's shown name and the piece keeps no name of
/// its own (a Gilded piece's is its record's).
pub fn enchant_name(typed: &str, shown: Option<&str>, keeps_name: bool) -> Option<String> {
    (!typed.is_empty() && Some(typed) != shown && !keeps_name).then(|| typed.to_string())
}

/// "Only enchant one item from stack": a stack is split and the enchantment lands on one.
pub fn enchant_splits_stack(stack_count: Option<f64>) -> bool {
    stack_count.unwrap_or(1.0) > 1.0
}
