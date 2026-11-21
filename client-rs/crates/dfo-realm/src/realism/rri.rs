//! Roleplay & Realism: Items' shop and loot rules (`src/systems/roleplayRealismItems/rriRealism.js`): the loot
//! matrices, a found item's condition, condition prices, a store's stock by its quality, an alchemist's potions, the
//! bandage's heal. The weapon tables, the bandage stack and the class virtuals are dfo-items' (rri.rs); the swing time
//! is dfo-combat's.
//!
//! CLIENT-DECIDES: a found item's condition (`randomConditionLootItems`, src/systems/roleplayRealismItems/rriRealism.js:524), a shelf's stock
//! (`storeQualityItemCondition` :569, `alchemistPotionCount` :586, `shelfBandageStack` :509) and the repair and
//! condition prices (:541, :551) are rolled and priced on the page; the server would roll the loot and the shelves.

use super::ModSwitches;

/// `REPAIR_COST_FACTOR`, `INSTANT_REPAIR_COST_FACTOR`.
pub const REPAIR_COST_FACTOR: f64 = 0.6;
/// One of the table above, as the JS names it.
pub const INSTANT_REPAIR_COST_FACTOR: f64 = 0.9;

/// One loot matrix row: MinGold, MaxGold, P1, P2, C1, C2, C3, M1, AM, WP, MI, CL, BK, M2, RL.
pub type LootMatrix = [f64; 15];
/// The matrix columns' names.
pub const LOOT_COLUMNS: [&str; 15] =
    ["MinGold", "MaxGold", "P1", "P2", "C1", "C2", "C3", "M1", "AM", "WP", "MI", "CL", "BK", "M2", "RL"];

/// `RRI_LOOT_MATRICES`.
pub const RRI_LOOT_MATRICES: &[(&str, LootMatrix)] = &[
    ("-", [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("A", [0.0, 5.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 5.0, 1.0, 5.0, 0.0, 1.0, 0.0]),
    ("B", [0.0, 0.0, 5.0, 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("C", [0.0, 10.0, 5.0, 5.0, 3.0, 3.0, 3.0, 3.0, 10.0, 20.0, 1.0, 50.0, 2.0, 2.0, 1.0]),
    ("D", [0.0, 0.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("E", [0.0, 10.0, 2.0, 2.0, 5.0, 5.0, 5.0, 2.0, 0.0, 5.0, 0.0, 0.0, 0.0, 1.0, 2.0]),
    ("F", [2.0, 15.0, 2.0, 2.0, 5.0, 5.0, 5.0, 2.0, 80.0, 70.0, 2.0, 0.0, 0.0, 3.0, 10.0]),
    ("G", [0.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0, 1.0, 1.0, 10.0, 0.0, 3.0, 5.0]),
    ("H", [0.0, 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 5.0, 30.0, 1.0, 2.0, 1.0, 0.0, 5.0]),
    ("I", [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 5.0]),
    ("J", [10.0, 40.0, 3.0, 3.0, 3.0, 3.0, 3.0, 5.0, 1.0, 1.0, 5.0, 5.0, 5.0, 2.0, 10.0]),
    ("K", [10.0, 20.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 70.0, 50.0, 3.0, 0.0, 2.0, 2.0, 80.0]),
    ("L", [0.0, 10.0, 0.0, 0.0, 3.0, 3.0, 3.0, 3.0, 70.0, 50.0, 2.0, 20.0, 0.0, 3.0, 3.0]),
    ("M", [0.0, 7.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 80.0, 40.0, 2.0, 15.0, 2.0, 3.0, 1.0]),
    ("N", [1.0, 40.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 90.0, 60.0, 2.0, 20.0, 5.0, 2.0, 5.0]),
    ("O", [0.0, 30.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 5.0, 10.0, 1.0, 60.0, 0.0, 0.0, 0.0]),
    ("P", [2.0, 10.0, 5.0, 2.0, 2.0, 2.0, 2.0, 2.0, 10.0, 10.0, 2.0, 50.0, 9.0, 2.0, 0.0]),
    ("Q", [10.0, 40.0, 2.0, 2.0, 4.0, 4.0, 4.0, 2.0, 0.0, 0.0, 2.0, 70.0, 5.0, 3.0, 5.0]),
    ("R", [2.0, 10.0, 0.0, 0.0, 3.0, 3.0, 3.0, 5.0, 0.0, 0.0, 1.0, 0.0, 0.0, 2.0, 0.0]),
    ("S", [30.0, 70.0, 5.0, 5.0, 5.0, 5.0, 5.0, 15.0, 0.0, 0.0, 8.0, 5.0, 5.0, 2.0, 10.0]),
    ("T", [10.0, 50.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 60.0, 40.0, 0.0, 50.0, 10.0, 0.0, 10.0]),
    ("U", [0.0, 40.0, 5.0, 5.0, 5.0, 5.0, 5.0, 10.0, 20.0, 20.0, 4.0, 20.0, 90.0, 5.0, 70.0]),
    ("LR1", [0.0, 20.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 40.0, 50.0, 1.0, 50.0, 0.0, 0.0, 5.0]),
    ("LR2", [0.0, 5.0, 3.0, 3.0, 1.0, 1.0, 3.0, 3.0, 0.0, 20.0, 1.0, 60.0, 10.0, 3.0, 0.0]),
    ("LR3", [0.0, 30.0, 3.0, 3.0, 1.0, 1.0, 1.0, 2.0, 0.0, 20.0, 1.0, 95.0, 45.0, 2.0, 10.0]),
];

/// `RRI_MOB_LOOT_KEYS`: the key a mobile rolls with, by mobile id.
pub const RRI_MOB_LOOT_KEYS: &[(i64, &str)] = &[
    (16, "E"),
    (10, "B"),
    (19, "J"),
    (21, "LR2"),
    (32, "J"),
    (26, "S"),
    (27, "S"),
    (29, "S"),
    (128, "LR3"),
    (130, "LR3"),
    (131, "LR3"),
    (132, "LR2"),
    (133, "LR3"),
    (140, "O"),
    (143, "LR1"),
    (144, "LR1"),
];

/// `rriLootMatrix(key)`: the matrix while lootRebalance is on (`-` for an unknown key), `None` off.
pub fn rri_loot_matrix(rri: &ModSwitches, key: &str) -> Option<&'static LootMatrix> {
    if !rri.module("lootRebalance") {
        return None;
    }
    let row = |k: &str| RRI_LOOT_MATRICES.iter().find(|(n, _)| *n == k).map(|(_, m)| m);
    row(key).or_else(|| row("-"))
}

/// `rriEnemyLootTableKey(mobileType, key)`.
pub fn rri_enemy_loot_table_key<'a>(rri: &ModSwitches, mobile_type: f64, key: &'a str) -> &'a str {
    if !rri.module("lootRebalance") {
        return key;
    }
    RRI_MOB_LOOT_KEYS.iter().find(|(m, _)| *m as f64 == mobile_type).map_or(key, |(_, k)| *k)
}

/// `bandageHeal(medical, maxHealth)`: `Min(medical / 3, MaxHealth * 0.4)`, truncated.
pub fn bandage_heal(medical: f64, max_health: f64) -> f64 {
    (medical / 3.0).trunc().min(max_health * 0.4).trunc()
}

/// `shelfBandageStack(quality, rolls)`: `Clamp(Range(1, Quality / 2), 1, 8)`.
pub fn shelf_bandage_stack(quality: f64, rolls: &mut dyn FnMut() -> f64) -> f64 {
    let max = (quality / 2.0).trunc();
    let roll = if max <= 1.0 { 1.0 } else { 1.0 + (rolls() * (max - 1.0)).floor() };
    1f64.max(8f64.min(roll))
}

/// An item's parts the condition rolls read and write.
#[derive(Clone, Debug, PartialEq)]
pub struct CondItem {
    /// The JS record's `group`.
    pub group: String,
    /// The JS record's `artifact`.
    pub artifact: bool,
    /// The JS record's `maxCondition`.
    pub max_condition: Option<f64>,
    /// The JS record's `currentCondition`.
    pub current_condition: Option<f64>,
    /// The JS record's `foundCondition`.
    pub found_condition: Option<f64>,
}

/// `randomConditionLootItems(items, rolls)`: armor, weapons and books not artifacts land at 20-75% of their max.
pub fn random_condition_loot_items(items: &mut [CondItem], rolls: &mut dyn FnMut() -> f64) {
    for it in items.iter_mut() {
        if matches!(it.group.as_str(), "Armor" | "Weapons" | "Books") && !it.artifact {
            let m = 0.2 + rolls() * (0.75 - 0.2);
            let c = (it.max_condition.unwrap_or(0.0) * m).trunc();
            it.current_condition = Some(c);
            it.found_condition = Some(c);
        }
    }
}

/// `conditionCostBase(baseValue, conditionPercentage)`: the price by condition, floored at 1.
pub fn condition_cost_base(base_value: f64, condition_percentage: f64) -> f64 {
    let m = if condition_percentage == -1.0 { 1.0 } else { dfo_motor::jsmath::max(condition_percentage / 100.0, 0.2) };
    let c = (base_value * m).trunc();
    if c < 1.0 {
        1.0
    } else {
        c
    }
}

/// `conditionRepairCostBase(baseItemValue, condition, max, instantRepairs)`.
pub fn condition_repair_cost_base(base: f64, condition: f64, max: f64, instant: bool) -> f64 {
    let f = if instant { INSTANT_REPAIR_COST_FACTOR } else { REPAIR_COST_FACTOR };
    let factor = if max > 0.0 { (f * (max - condition)) / max } else { 0.0 };
    dfo_motor::jsmath::max((base * factor).trunc(), 1.0)
}

/// `conditionBasedPricesOn()`.
pub fn condition_based_prices_on(rri: &ModSwitches) -> bool {
    rri.module("conditionBasedPrices")
}

/// `storeQualityLow(quality)`: the condition roll's low end; `None` at 18+.
pub fn store_quality_low(quality: f64) -> Option<f64> {
    if quality <= 3.0 {
        Some(0.25)
    } else if quality <= 7.0 {
        Some(0.4)
    } else if quality <= 13.0 {
        Some(0.6)
    } else if quality <= 17.0 {
        Some(0.75)
    } else {
        None
    }
}

/// `storeQualityItemCondition(items, quality, rolls)`: armor and weapons, not artifacts, from the low end to new.
pub fn store_quality_item_condition(items: &mut [CondItem], quality: f64, rolls: &mut dyn FnMut() -> f64) {
    let Some(low) = store_quality_low(quality) else { return };
    for it in items.iter_mut() {
        if matches!(it.group.as_str(), "Armor" | "Weapons") && !it.artifact {
            let m = low + rolls() * (1.0 - low);
            let c = (it.max_condition.unwrap_or(0.0) * m).trunc();
            it.current_condition = Some(c);
            it.found_condition = Some(c);
        }
    }
}

/// `storeQualityOn()`.
pub fn store_quality_on(rri: &ModSwitches) -> bool {
    condition_based_prices_on(rri) && rri.module("storeQualityItemCondition")
}

/// `alchemistPotionCount(quality, rolls)`: `Clamp(Range(0, Quality), 1, 12)`.
pub fn alchemist_potion_count(quality: f64, rolls: &mut dyn FnMut() -> f64) -> f64 {
    let roll = if quality <= 0.0 { 0.0 } else { (rolls() * quality).floor() };
    1f64.max(12f64.min(roll))
}

/// `alchemistPotionsOn()`.
pub fn alchemist_potions_on(rri: &ModSwitches) -> bool {
    rri.module("alchemistPotions")
}

/// `lootRebalanceOn()`, `weaponBalanceOn()`.
pub fn loot_rebalance_on(rri: &ModSwitches) -> bool {
    rri.module("lootRebalance")
}
