//! A knightly order's gifts (`src/systems/knightlyGifts.js`, DFU KnightlyOrder.cs): the armour a knight may take
//! once a rank, the house at rank nine, and the membership flags that remember both.
//!
//! The armour's pieces and the house are drawn on the page's own rolls here: the page decides a reward.

use crate::js::{t, to_int32, Arg};

/// KnightlyOrder's house bit.
pub const HOUSE_FLAG_MASK: i32 = 2;
/// The first per-rank armour bit.
pub const ARMOR_FLAG_START: i32 = 4;
/// The pre-0.11 boolean armour flag.
pub const LEGACY_ARMOR_FLAG_MASK: i32 = 1;
/// Every per-rank armour bit (bits 2..11).
pub const ARMOR_FLAG_ANY_MASK: i32 = 4092;
/// The smith's TEXT.RSC records.
pub const ARMOR_TEXT_ID: i64 = 463;
pub const NO_ARMOR_TEXT_ID: i64 = 461;
pub const NO_HOUSE_TEXT_ID: i64 = 460;
pub const SPYMASTER_GREETING_TEXT_ID: i64 = 402;
pub const HOUSE_TEXT_ID: i64 = 462;
/// ReceiveHouse's rank gate.
pub const RECEIVE_HOUSE_RANK: f64 = 9.0;
pub const ALREADY_GIVEN_HOUSE: &str = "You have already received your house.";
/// `SEAT_RANK` (src/net/npcChapterLaw.js): the chapter chairs online.
pub const SEAT_RANK_OFFICER: f64 = 8.0;
pub const SEAT_RANK_MASTER: f64 = 9.0;
/// `HOUSES_PER_REGION` (src/systems/banking.js, the home law's cap).
pub const HOUSES_PER_REGION: f64 = 3.0;
/// `ARMOR_MATERIAL.Iron`.
pub const ARMOR_MATERIAL_IRON: f64 = 512.0;
/// The seven body pieces the gift draws from: Cuirass through Boots, no shield.
pub const GIFT_ARMOR_PIECES: [i64; 7] = [102, 103, 104, 105, 106, 107, 108];

/// A guild membership row as far as the gifts read it: `rank` and `flags` (None where the row has none).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Membership {
    pub rank: Option<f64>,
    pub flags: Option<f64>,
}

impl Membership {
    fn flags_i(&self) -> i32 {
        to_int32(self.flags.unwrap_or(0.0))
    }
}

/// `x << n` as JS shifts: the count read mod 32.
fn shl(x: i32, n: f64) -> i32 {
    x.wrapping_shl(crate::js::to_uint32(n) & 31)
}

/// `restoreKnightlyOrderFlags(membership)`: a row with no per-rank armour bit gets one for every rank below its own,
/// and its own rank's where the legacy flag says the armour was taken.
pub fn restore_knightly_order_flags(m: &mut Membership) {
    let flags = m.flags.unwrap_or(0.0);
    if to_int32(flags) & ARMOR_FLAG_ANY_MASK != 0 {
        return;
    }
    let rank = m.rank.unwrap_or(0.0);
    let mut out = to_int32(flags);
    let mut i = 0.0;
    // past 32 ranks the shift wraps onto bits already set: the answer is the same, and a bad rank cannot spin
    while i < rank && i < 32.0 {
        out |= shl(ARMOR_FLAG_START, i);
        i += 1.0;
    }
    if out & LEGACY_ARMOR_FLAG_MASK > 0 {
        out |= shl(ARMOR_FLAG_START, rank);
    }
    m.flags = Some(f64::from(out));
}

/// `armorMaskForRank(rank)`.
pub fn armor_mask_for_rank(rank: f64) -> i32 {
    shl(ARMOR_FLAG_START, rank)
}

/// `hasClaimedArmor(membership, rank)`; `rank` None reads the row's own.
pub fn has_claimed_armor(m: Option<&Membership>, rank: Option<f64>) -> bool {
    let rank = rank.unwrap_or_else(|| m.and_then(|m| m.rank).unwrap_or(0.0));
    m.map_or(0, Membership::flags_i) & armor_mask_for_rank(rank) > 0
}

/// `giftArmorMaterial(rank)`: Iron plus the rank, held to DFU's ten.
pub fn gift_armor_material(rank: Option<f64>) -> f64 {
    ARMOR_MATERIAL_IRON + dfo_motor::jsmath::max(0.0, dfo_motor::jsmath::min(9.0, rank.unwrap_or(0.0)))
}

/// `receiveArmorDecision`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub enum ArmorDecision {
    Refuse {
        text_id: i64,
    },
    /// The choose-one list: `(template, material)` per piece, and the rank's bit the take sets.
    Offer {
        text_id: i64,
        pieces: Vec<(i64, f64)>,
        mask: i32,
    },
}

/// `receiveArmorDecision(membership, { rolls })`: three to six pieces, each drawn from the seven.
pub fn receive_armor_decision(m: Option<&Membership>, rolls: &mut dyn FnMut() -> f64) -> ArmorDecision {
    let rank = m.and_then(|m| m.rank).unwrap_or(0.0);
    let mask = armor_mask_for_rank(rank);
    if has_claimed_armor(m, Some(rank)) {
        return ArmorDecision::Refuse { text_id: NO_ARMOR_TEXT_ID };
    }
    let material = gift_armor_material(Some(rank));
    let count = 3.0 + (rolls() * 4.0).floor() + 1.0;
    let mut pieces = Vec::new();
    let mut i = 0.0;
    while i < count {
        let k = (rolls() * GIFT_ARMOR_PIECES.len() as f64).floor();
        // an index out of the table is `undefined` in the JS: no draw from the rolls reaches it
        let piece = GIFT_ARMOR_PIECES.get(k as usize).copied().unwrap_or(-1);
        pieces.push((piece, material));
        i += 1.0;
    }
    ArmorDecision::Offer { text_id: ARMOR_TEXT_ID, pieces, mask }
}

/// `alreadyGivenHouseText()`.
pub fn already_given_house_text() -> String {
    ALREADY_GIVEN_HOUSE.into()
}

/// `housesFullText()` (src/systems/banking.js).
pub fn houses_full_text() -> String {
    t(
        "You already own {max} houses in this region. You must sell one before we can sell you another.",
        &[("max", Arg::Num(HOUSES_PER_REGION))],
    )
}

/// `receiveHouseDecision`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub enum HouseDecision {
    /// A refusal by its words.
    RefuseLine(String),
    /// A refusal by its TEXT.RSC record.
    RefuseText(i64),
    /// The region's houses are full: the bank's result and words.
    RefuseFull(String),
    /// Nothing is for sale: the bank's result.
    RefuseNone,
    /// The grant: the index among the houses for sale, and the bit the claim sets.
    Grant { text_id: i64, house: usize, mask: i32 },
}

/// What the house ladder reads beside the membership.
#[derive(Clone, Copy, Debug, Default)]
pub struct HouseAsk {
    pub houses_full: bool,
    pub houses_for_sale: usize,
    /// The seat law's ceiling online (an integer), or None.
    pub rank_ceiling: Option<f64>,
}

/// `receiveHouseDecision(membership, opts)`: four refusals before a grant, in DFU's order; the grant uniform over
/// the houses for sale.
pub fn receive_house_decision(m: Option<&Membership>, a: HouseAsk, rolls: &mut dyn FnMut() -> f64) -> HouseDecision {
    let flags = m.map_or(0, Membership::flags_i);
    if let Some(c) = a.rank_ceiling.filter(|c| crate::js::is_integer(*c)) {
        if c < RECEIVE_HOUSE_RANK {
            return HouseDecision::RefuseLine(if flags & HOUSE_FLAG_MASK > 0 {
                already_given_house_text()
            } else {
                t(
                    "Online, ranks {officer} and {master} are the order's chapter chairs, held by winning Merit. A chair brings no house.",
                    &[("officer", Arg::Num(SEAT_RANK_OFFICER)), ("master", Arg::Num(SEAT_RANK_MASTER))],
                )
            });
        }
    }
    if m.and_then(|m| m.rank).unwrap_or(-1.0) < RECEIVE_HOUSE_RANK {
        return HouseDecision::RefuseText(NO_HOUSE_TEXT_ID);
    }
    if flags & HOUSE_FLAG_MASK > 0 {
        return HouseDecision::RefuseLine(already_given_house_text());
    }
    if a.houses_full {
        return HouseDecision::RefuseFull(houses_full_text());
    }
    if a.houses_for_sale == 0 {
        return HouseDecision::RefuseNone;
    }
    let house = (rolls() * a.houses_for_sale as f64).floor() as usize;
    HouseDecision::Grant { text_id: HOUSE_TEXT_ID, house, mask: HOUSE_FLAG_MASK }
}

/// `claimHouse(membership)`: the house bit set; answers the new flags.
pub fn claim_house(m: &mut Membership) -> f64 {
    claim_armor(m, HOUSE_FLAG_MASK)
}

/// `claimArmor(membership, mask)`: `flags |= mask`; answers the new flags.
pub fn claim_armor(m: &mut Membership, mask: i32) -> f64 {
    let f = f64::from(m.flags_i() | mask);
    m.flags = Some(f);
    f
}
