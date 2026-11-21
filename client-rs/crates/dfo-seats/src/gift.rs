//! A gift to the town (`src/net/seatGiftLaw.js`): a member's fortification materials put into its guild's stockpile or
//! Siege Camp. The account service moves the units (server-account/src/seatGifts.js); the Seat tab offers them.

use crate::fort::{FORT_MATERIALS, RAM_KIT_KEY};
use crate::js::{is_safe_int, max, min, or_zero};

/// `src/net/professionLaw.js` STORES_MAX: a whole Stores' material.
pub const STORES_MAX: f64 = 5000.0;
/// `GIFT_UNITS_MAX`: the most units one gift moves.
pub const GIFT_UNITS_MAX: f64 = STORES_MAX;
/// `GIFTS_SHOWN`: the gifts the board names under the stockpile.
pub const GIFTS_SHOWN: usize = 5;
/// `GIFT_PLACES`.
pub const GIFT_PLACES: [&str; 2] = ["stockpile", "camp"];

/// `giftUnitsOk`: a whole count a gift may move.
pub fn gift_units_ok(n: f64) -> bool {
    is_safe_int(n) && (1.0..=GIFT_UNITS_MAX).contains(&n)
}
/// `giftMaterialOk`: a fortification's material to either place, a Ram Kit to a Siege Camp alone.
pub fn gift_material_ok(key: &str, place: &str) -> bool {
    FORT_MATERIALS.contains(&key) || (place == "camp" && key == RAM_KIT_KEY)
}
/// `giftMaterials`: the materials a gift to `place` may carry, in the board's order.
pub fn gift_materials(place: &str) -> Vec<&'static str> {
    let mut out = FORT_MATERIALS.to_vec();
    if place == "camp" {
        out.push(RAM_KIT_KEY);
    }
    out
}
/// One row the board offers (`{ key, stores, bag, most }`).
#[derive(Debug, Clone, PartialEq)]
pub struct GiftChoice {
    pub key: &'static str,
    pub stores: f64,
    pub bag: f64,
    pub most: f64,
}
/// `giftChoices`: each material of `place` the giver holds any of - its spendable Stores, the bag's units, and the most
/// one gift may move.
pub fn gift_choices(place: &str, stores: impl Fn(&str) -> f64, bag: impl Fn(&str) -> f64) -> Vec<GiftChoice> {
    let mut out = Vec::new();
    for key in gift_materials(place) {
        let s = max(0.0, or_zero(stores(key)).floor());
        let b = max(0.0, or_zero(bag(key)).floor());
        if s + b > 0.0 {
            out.push(GiftChoice { key, stores: s, bag: b, most: min(GIFT_UNITS_MAX, s + b) });
        }
    }
    out
}
