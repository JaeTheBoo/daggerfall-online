//! The welcome gifts (`src/net/realm/giftBook.js`): what the page reads of them, their kind, group, templates and the
//! save marks that say each was given.

/// `GIFT_KIND`.
pub const GIFT_KIND: &str = "gift";
/// `GIFT_GROUP`: the item group every gift is of.
pub const GIFT_GROUP: &str = "UselessItems2";
/// `GIFT_TEMPLATES`: each gift's template index.
pub const GIFT_TEMPLATES: [(&str, i64); 6] =
    [("wallet", 580), ("binder", 582), ("card", 581), ("picks", 584), ("stones", 572), ("book", 577)];

/// One gift of `GIFTS`: the save mark that says it was given, the mark's value then, and whether it is the picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gift {
    pub name: &'static str,
    pub mark: &'static str,
    pub at: i64,
    pub picks: bool,
}

/// `GIFTS`, in their order.
pub const GIFTS: [Gift; 5] = [
    Gift { name: "wallet", mark: "walletGift", at: 1, picks: false },
    Gift { name: "binder", mark: "binderGift", at: 1, picks: false },
    Gift { name: "picks", mark: "lockpickGift", at: 1, picks: true },
    Gift { name: "stones", mark: "portalGift", at: 1, picks: false },
    Gift { name: "book", mark: "portalBookGift", at: 1, picks: false },
];
