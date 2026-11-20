//! The item maker's ladder as the window shows it, from `src/systems/enchanting.js` (DFU DaggerfallItemMakerWindow):
//! an item's enchantment power, the points and gold the chosen rows cost, and the two decisions (open a picker,
//! enchant). The rows' costs come from the enchantment catalogue (dfo-items' item law); a home decides the enchant.

/// The rows a list holds before the picker buttons refuse (SetEnchantments' maxEnchantments).
pub const MAX_ENCHANTMENTS: usize = 10;
/// GetTotalGoldCost's scale.
pub const GOLD_PER_ENCHANTMENT_POINT: f64 = 10.0;

pub const NOT_ENOUGH_GOLD_TO_ENCHANT: &str = "You do not have the gold to properly pay the enchanter.";
pub const BEYOND_ITEM_LIMIT: &str = "You cannot enchant this item beyond its limit.";
pub const ITEM_ENCHANTED: &str = "The item has been enchanted.";
pub const ITEM_MUST_BE_SELECTED: &str = "An item must be selected to be enchanted.";
pub const NO_ENCHANTMENTS_PREPARED: &str = "You have not prepared enchantments for this item.";
pub const CANNOT_ENCHANT_MORE_POWERS: &str = "You cannot enchant this item with any more powers.";
pub const NO_MORE_SIDE_EFFECTS: &str = "No further side-effects may be enchanted in this item.";
pub const AETHERIC_TAKES_NO_ENCHANTMENT: &str = "An Aetheric piece takes no enchantment.";
pub const SOUL_GONE: &str = "That soul is no longer in your pack.";

/// `weaponEnchantmentMultiplier(material)`: Steel's 0 for a material the switch does not name.
pub fn weapon_enchantment_multiplier(material: f64) -> f64 {
    match material {
        0.0 => -0.25,
        2.0 | 6.0 => 0.75,
        3.0 | 5.0 => 0.25,
        4.0 => 0.5,
        7.0 => 1.0,
        8.0 => 1.5,
        9.0 => 2.0,
        _ => 0.0,
    }
}

/// `armorEnchantmentMultiplier(material)`: the base set (Leather, Chain, Chain2, Steel) and anything unnamed 0.
pub fn armor_enchantment_multiplier(material: f64) -> f64 {
    match material {
        512.0 => -0.25,
        514.0 | 518.0 => 0.75,
        515.0 | 517.0 => 0.25,
        516.0 => 0.5,
        519.0 => 1.0,
        520.0 => 1.5,
        521.0 => 2.0,
        _ => 0.0,
    }
}

/// `itemEnchantmentPower`: the item's base points (its template's, or a crafted jewel's own) plus the material's
/// share, floored, for a weapon or armour. `group` is the item's ItemGroups name.
/// shortcut: a custom item class's own power (customItemClass enchantmentPower) is the caller's to apply.
pub fn item_enchantment_power(base_power: f64, group: &str, material: f64) -> f64 {
    let m = match group {
        "Weapons" => weapon_enchantment_multiplier(material),
        "Armor" => armor_enchantment_multiplier(material),
        _ => 0.0,
    };
    base_power + (base_power * m).floor()
}

/// One chosen row as the maker's lists hold it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    /// The catalogue's point cost; None reads 0.
    pub enchant_cost: Option<f64>,
    /// A forced row (one a chosen row dragged in) has a parent.
    pub forced: bool,
    /// A Soul Bound row's soul.
    pub soul: Option<String>,
}

/// `enchantmentListCost`: the rows' points, forced rows left out unless `count_forced`.
pub fn enchantment_list_cost(list: &[Row], count_forced: bool) -> f64 {
    list.iter().filter(|r| count_forced || !r.forced).fold(0.0, |s, r| s + r.enchant_cost.unwrap_or(0.0))
}

/// `totalEnchantmentCost`: both lists' points, forced rows left out.
pub fn total_enchantment_cost(powers: &[Row], sides: &[Row]) -> f64 {
    enchantment_list_cost(powers, false) + enchantment_list_cost(sides, false)
}

/// `totalGoldCost`: the powers alone, forced rows in, times ten.
pub fn total_gold_cost(powers: &[Row]) -> f64 {
    enchantment_list_cost(powers, true) * GOLD_PER_ENCHANTMENT_POINT
}

/// `openPickerDecision`: None to open the picker, else the refusal line.
pub fn open_picker_decision(
    selecting_powers: bool,
    has_item: bool,
    powers: usize,
    sides: usize,
) -> Option<&'static str> {
    if !has_item {
        return Some(ITEM_MUST_BE_SELECTED);
    }
    if powers + sides == MAX_ENCHANTMENTS {
        return Some(if selecting_powers { CANNOT_ENCHANT_MORE_POWERS } else { NO_MORE_SIDE_EFFECTS });
    }
    None
}

/// The item maker's answer to Enchant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Enchant {
    NoItem,
    /// An Aetheric piece.
    Refused,
    NoEnchantments,
    /// A Soul Bound row names a soul the pack no longer holds.
    SoulGone,
    NoGold {
        gold_cost: f64,
    },
    OverLimit {
        cost: f64,
        power: f64,
    },
    Enchant {
        gold_cost: f64,
        cost: f64,
        power: f64,
    },
}

impl Enchant {
    /// The line the maker says.
    pub fn text(&self) -> &'static str {
        match self {
            Enchant::NoItem => ITEM_MUST_BE_SELECTED,
            Enchant::Refused => AETHERIC_TAKES_NO_ENCHANTMENT,
            Enchant::NoEnchantments => NO_ENCHANTMENTS_PREPARED,
            Enchant::SoulGone => SOUL_GONE,
            Enchant::NoGold { .. } => NOT_ENOUGH_GOLD_TO_ENCHANT,
            Enchant::OverLimit { .. } => BEYOND_ITEM_LIMIT,
            Enchant::Enchant { .. } => ITEM_ENCHANTED,
        }
    }
}

/// The item the maker holds, as the ladder reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MakerItem {
    /// An Aetheric piece (the maker refuses it).
    pub aetheric: bool,
    /// [`item_enchantment_power`].
    pub power: f64,
    /// The points its kept rows already cost (a crafted jewel's, a Rare's, a Gilded's).
    pub kept_cost: f64,
}

/// `enchantDecision`, in DFU's order: the item, the maker's refusal, nothing prepared, a soul gone, the gold (with
/// the enchanter's share off, alchemy.rs enchant_gold), then the item's power. `souls` the filled gems the pack holds,
/// when the caller checks them.
pub fn enchant_decision(
    item: Option<MakerItem>,
    powers: &[Row],
    sides: &[Row],
    gold: f64,
    discount_pct: f64,
    souls: Option<&[String]>,
) -> Enchant {
    let Some(item) = item else { return Enchant::NoItem };
    if item.aetheric {
        return Enchant::Refused;
    }
    if powers.is_empty() && sides.is_empty() {
        return Enchant::NoEnchantments;
    }
    if let Some(held) = souls {
        if powers.iter().chain(sides).any(|r| r.soul.as_ref().is_some_and(|s| !held.contains(s))) {
            return Enchant::SoulGone;
        }
    }
    let cost = total_enchantment_cost(powers, sides) + item.kept_cost;
    let gold_cost = crate::alchemy::enchant_gold(total_gold_cost(powers), discount_pct);
    if gold < gold_cost {
        return Enchant::NoGold { gold_cost };
    }
    if item.power < cost {
        return Enchant::OverLimit { cost, power: item.power };
    }
    Enchant::Enchant { gold_cost, cost, power: item.power }
}
