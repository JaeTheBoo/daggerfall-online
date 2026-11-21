//! Zone insurance, the client's side, ported from `src/systems/wild/wildInsureLaw.js`: the numbers and the policy
//! key's form. Which pieces may be insured, their premium and their keys lean on the item law (`src/systems/item/itemIds.js`,
//! `src/systems/item/itemLaw.js`, `src/systems/enchanting.js`), which this crate does not hold; the account service writes and settles policies.

/// `WILD_INSURE_DIVISOR`: the premium is a piece's worth over this, rounded up.
pub const WILD_INSURE_DIVISOR: f64 = 5.0;
/// `WILD_INSURE_SETTLE_S`: seconds before a policy is in force.
pub const WILD_INSURE_SETTLE_S: f64 = 120.0;
/// `WILD_INSURE_MAX`: policies a character holds.
pub const WILD_INSURE_MAX: usize = 32;
/// `WILD_INSURE_ASK_MAX`: policies one ask writes.
pub const WILD_INSURE_ASK_MAX: usize = 8;
/// `WILD_GEAR_GROUPS`: the gear a policy may be written on.
pub const WILD_GEAR_GROUPS: [&str; 5] = ["Weapons", "Armor", "Jewellery", "MensClothing", "WomensClothing"];

/// `wildPolicyKeyOk`: an item id or a provenance - sixteen lowercase hex digits (`ITEM_UID_RE`, `PROVENANCE_RE`).
pub fn wild_policy_key_ok(k: Option<&str>) -> bool {
    k.is_some_and(|k| k.len() == 16 && k.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// `wildPremium`'s rule over a piece's worth and its maker's gold: at least 1, a fifth rounded up.
pub fn wild_premium_of(worth: f64, maker_gold: f64) -> f64 {
    dfo_motor::jsmath::max(1.0, dfo_motor::jsmath::ceil((worth + maker_gold) / WILD_INSURE_DIVISOR))
}
