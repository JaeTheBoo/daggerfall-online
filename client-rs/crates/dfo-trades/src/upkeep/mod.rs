//! Horse care and wagon upkeep: the two switches' tiers (src/systems/upkeep/upkeepTiers.js, src/systems/upkeep/upkeepSwitch.js), the
//! upkeep's items (src/systems/upkeep/upkeepItemRows.js - their rows are the item crate's), horse care's law (src/systems/steedCare.js,
//! [`steed`]) and the frame machine that runs both over a pack and a clock (src/systems/upkeep/upkeepRuntime.js, [`runtime`]).
//!
//! Wagon upkeep's own law and its tiers' rules are the travel crate's (`dfo_travel::wagon`); this module reads them.
//!
//! Full paths of the JS this module ports: `src/systems/upkeep/upkeepItemRows.js`.
// The JS's NaN-aware comparisons are written as the JS writes them.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod item;
pub mod runtime;
pub mod steed;

use dfo_travel::wagon::{WagonUpkeepRules, WAGON_UPKEEP_BOONS, WAGON_UPKEEP_HARD};
use serde::Serialize;
use serde_json::Value;

pub use item::Item;

// ---- the tiers (src/systems/upkeep/upkeepTiers.js) ----

/// Horse care's Off: no rules run.
pub const HORSE_CARE_OFF: &str = "off";
/// The tiers in the Features bar's order.
pub const HORSE_CARE_TIER_IDS: [&str; 3] = [HORSE_CARE_OFF, "boons", "hard"];
pub const HORSE_CARE_DEFAULT: &str = "boons";
/// The old switch's On, stored (a hand-written `true`), and the tier it names.
pub const HORSE_CARE_OLD_ON_TIER: &str = "hard";

/// What a horse care tier charges.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HorseCareRules {
    pub id: &'static str,
    /// Hungry and Starving take their penalty off every stat and slow the breath.
    pub hunger_costs: bool,
    /// A starving horse's bond fades.
    pub bond_fades: bool,
    /// The ride's pace is never under DFU's.
    pub pace_floor: bool,
    /// A team's Strength drags a loaded wagon.
    pub draft_drags: bool,
    /// A gallop refused holds the horse to the walk.
    pub refused_run_walks: bool,
}
pub const HORSE_CARE_BOONS: HorseCareRules = HorseCareRules {
    id: "boons",
    hunger_costs: false,
    bond_fades: false,
    pace_floor: true,
    draft_drags: false,
    refused_run_walks: false,
};
/// The system as it stood: what a law runs when it is handed no rules.
pub const HORSE_CARE_HARD: HorseCareRules = HorseCareRules {
    id: "hard",
    hunger_costs: true,
    bond_fades: true,
    pace_floor: false,
    draft_drags: true,
    refused_run_walks: true,
};

/// The tier a stored value names: `false` Off, `"boons"`, `"hard"`; anything else the default (horseCareTierOfStored,
/// and wagonUpkeepTierOfStored, which stores alike).
pub fn tier_of_stored(v: &Value) -> &'static str {
    match v {
        Value::Bool(false) => "off",
        Value::String(s) if s == "boons" => "boons",
        Value::String(s) if s == "hard" => "hard",
        _ => HORSE_CARE_DEFAULT,
    }
}
/// Whether a stored value names a tier (isStoredHorseCare, isStoredWagonUpkeep).
pub fn is_stored_tier(v: &Value) -> bool {
    matches!(v, Value::Bool(false)) || matches!(v, Value::String(s) if s == "boons" || s == "hard")
}
/// What each tier is stored as: Off keeps the old switch's `false`, the others by name.
pub fn stored_of_tier(tier: &str) -> Option<Value> {
    match tier {
        "off" => Some(Value::Bool(false)),
        "boons" | "hard" => Some(Value::from(tier)),
        _ => None,
    }
}
/// A horse care tier's rules, or None for Off and anything that is not a tier.
pub fn horse_care_rules_for_tier(tier: &str) -> Option<HorseCareRules> {
    match tier {
        "boons" => Some(HORSE_CARE_BOONS),
        "hard" => Some(HORSE_CARE_HARD),
        _ => None,
    }
}
/// A wagon upkeep tier's rules, or None for Off and anything that is not a tier.
pub fn wagon_upkeep_rules_for_tier(tier: &str) -> Option<WagonUpkeepRules> {
    match tier {
        "boons" => Some(WAGON_UPKEEP_BOONS),
        "hard" => Some(WAGON_UPKEEP_HARD),
        _ => None,
    }
}

// ---- the switches (src/systems/upkeep/upkeepSwitch.js) ----

/// The prefs' keys.
pub const HORSE_CARE_PREF: &str = "horseCare";
pub const WAGON_UPKEEP_PREF: &str = "wagonUpkeep";

/// horseCareRules: the live tier's rules off the stored pref (`None` when nothing is stored); none on any skin but the
/// enhanced one (the classic skin's horse is DFU's).
pub fn horse_care_rules(enhanced: bool, stored: Option<&Value>) -> Option<HorseCareRules> {
    if !enhanced {
        return None;
    }
    horse_care_rules_for_tier(tier_of_stored(stored.unwrap_or(&Value::Null)))
}
/// wagonUpkeepRules: the same, for wagon upkeep.
pub fn wagon_upkeep_rules(enhanced: bool, stored: Option<&Value>) -> Option<WagonUpkeepRules> {
    if !enhanced {
        return None;
    }
    wagon_upkeep_rules_for_tier(tier_of_stored(stored.unwrap_or(&Value::Null)))
}

// ---- the upkeep's items (src/systems/upkeep/upkeepItemRows.js) ----

/// The block's templates: the Sack of Oats, the Wagon Repair Kit, Dwarven Oil.
pub const OATS: f64 = 1710.0;
pub const WAGON_KIT: f64 = 1711.0;
pub const DWARVEN_OIL: f64 = 1712.0;
pub const UPKEEP_ITEM_GROUP: &str = "UselessItems2";
/// The online sources' switches (both on).
pub const UPKEEP_ITEMS_ONLINE: bool = true;
pub const DWARVEN_OIL_ONLINE: bool = true;
/// Whether a yard may sell one here: offline always; online once the switch is on.
pub fn upkeep_items_available(online: bool) -> bool {
    !online || UPKEEP_ITEMS_ONLINE
}
pub fn dwarven_oil_available(online: bool) -> bool {
    !online || DWARVEN_OIL_ONLINE
}
/// One of the three, as a yard mints it (`stackCount` only past one).
pub fn new_upkeep_item(template: f64, stack_count: f64) -> Item {
    let mut m = serde_json::Map::new();
    m.insert("group".into(), UPKEEP_ITEM_GROUP.into());
    m.insert("templateIndex".into(), item::jnum(template));
    if stack_count > 1.0 {
        m.insert("stackCount".into(), item::jnum(stack_count));
    }
    Value::Object(m)
}
pub fn is_oats_item(it: &Item) -> bool {
    item::is_template(it, OATS)
}
pub fn is_wagon_kit_item(it: &Item) -> bool {
    item::is_template(it, WAGON_KIT)
}
pub fn is_dwarven_oil_item(it: &Item) -> bool {
    item::is_template(it, DWARVEN_OIL)
}
