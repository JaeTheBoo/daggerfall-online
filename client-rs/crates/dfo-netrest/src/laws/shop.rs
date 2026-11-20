//! `src/net/shopLaw.js`: the shop's wares, what a row holds, a ware's price for a row, the sale and the featured schedule, and
//! the shop's card as the account read carries it. The tables are the JS's own, pinned by the fixture; the vocabulary
//! check (`shopVocabularyOk`) reads the identity token's tables and is the JS's start-up pin, not ported.
//!
//! Full paths of the JS this module ports: `src/net/shopLaw.js`.

use serde_json::Value;

use super::util::{js_len, number};
use crate::js::{is_safe_integer, jsmath, round, to_int32};

/// One ware: `src/net/shopLaw.js`'s `ware(kind, key, price, o)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ware {
    /// `kind:key`.
    pub id: &'static str,
    /// Its kind (`title`, `glyph`, `icon`, `aura`, `armory`, `kill`, `portal`, `mount`, `bundle`, `aurum`).
    pub kind: &'static str,
    /// Its key.
    pub key: &'static str,
    /// The section it is sold in.
    pub category: &'static str,
    /// Its price in Aurum (0 for a pack).
    pub price: f64,
    /// A pack's price in US cents (0 for any other).
    pub cents: f64,
    /// Its bit on `players.shop_wares`, or 0.
    pub bit: i32,
    /// One of the pre-alpha nine.
    pub pre_alpha: bool,
    /// Its tier, or None.
    pub tier: Option<&'static str>,
    /// What it holds for its holder.
    pub gives: &'static [&'static str],
    /// Whether it is sold alone.
    pub alone: bool,
    /// A pack, sold for money.
    pub cash: bool,
    /// The Aurum a pack gives.
    pub aurum: f64,
}

/// `src/net/shopLaw.js` SHOP_CURRENCY.
pub const SHOP_CURRENCY: &str = "usd";
/// `src/net/shopLaw.js` SHOP_MIN_CENTS.
pub const SHOP_MIN_CENTS: f64 = 50.0;
/// `src/net/shopLaw.js` SHOP_CHECKOUT_MS.
pub const SHOP_CHECKOUT_MS: f64 = 31.0 * 60_000.0;
/// `src/net/shopLaw.js` SHOP_CATEGORIES, in the window's order.
pub const SHOP_CATEGORIES: [&str; 10] =
    ["pass", "kills", "portals", "mounts", "names", "icons", "auras", "armory", "bundles", "aurum"];
/// `src/net/shopLaw.js` SHOP_TIERS.
pub const SHOP_TIERS: [&str; 3] = ["standard", "premium", "exclusive"];
/// `src/net/shopLaw.js` SHOP_PRICE_CAP: US cents.
pub const SHOP_PRICE_CAP: f64 = 3000.0;
/// `src/net/shopLaw.js` SHOP_AURUM_PER_DOLLAR.
pub const SHOP_AURUM_PER_DOLLAR: f64 = 100.0;
/// `src/net/shopLaw.js` SHOP_AURUM_CAP.
pub const SHOP_AURUM_CAP: f64 = (SHOP_PRICE_CAP / 100.0) * SHOP_AURUM_PER_DOLLAR;
/// `src/net/shopLaw.js` SHOP_MIN_PRICE: the least a giver's share costs, in Aurum.
pub const SHOP_MIN_PRICE: f64 = 50.0;
/// `src/net/shopLaw.js` SHOP_KIND_NAME.
pub const SHOP_KIND_NAME: [(&str, &str); 10] = [
    ("title", "title"),
    ("glyph", "glyph"),
    ("icon", "profile icon"),
    ("aura", "aura"),
    ("armory", "Aura Armory"),
    ("kill", "kill effect"),
    ("portal", "portal skin"),
    ("mount", "mount look"),
    ("bundle", "bundle"),
    ("aurum", "Aurum"),
];

/// `src/net/shopLaw.js` SHOP_WARES, in the window's order within each section.
pub const SHOP_WARES: [Ware; 39] = [
    Ware {
        id: "kill:ashen",
        kind: "kill",
        key: "ashen",
        category: "kills",
        price: 500.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("standard"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "kill:voidrend",
        kind: "kill",
        key: "voidrend",
        category: "kills",
        price: 1000.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("premium"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "kill:pyre",
        kind: "kill",
        key: "pyre",
        category: "kills",
        price: 1500.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("exclusive"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "portal:runic",
        kind: "portal",
        key: "runic",
        category: "portals",
        price: 800.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("standard"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "portal:daedric",
        kind: "portal",
        key: "daedric",
        category: "portals",
        price: 1300.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("premium"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "portal:aetheric",
        kind: "portal",
        key: "aetheric",
        category: "portals",
        price: 2000.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("exclusive"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "mount:spectral",
        kind: "mount",
        key: "spectral",
        category: "mounts",
        price: 1000.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("standard"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "mount:dawnfire",
        kind: "mount",
        key: "dawnfire",
        category: "mounts",
        price: 1500.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("premium"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "mount:warhorse",
        kind: "mount",
        key: "warhorse",
        category: "mounts",
        price: 2500.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("exclusive"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "title:genesis",
        kind: "title",
        key: "genesis",
        category: "names",
        price: 500.0,
        cents: 0.0,
        bit: 1,
        pre_alpha: true,
        tier: None,
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "glyph:origin",
        kind: "glyph",
        key: "origin",
        category: "names",
        price: 200.0,
        cents: 0.0,
        bit: 2,
        pre_alpha: true,
        tier: None,
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "title:dawnbringer",
        kind: "title",
        key: "dawnbringer",
        category: "names",
        price: 400.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("standard"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "title:voidwalker",
        kind: "title",
        key: "voidwalker",
        category: "names",
        price: 700.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("premium"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "title:eternalchampion",
        kind: "title",
        key: "eternalchampion",
        category: "names",
        price: 1000.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("exclusive"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "glyph:oblivion",
        kind: "glyph",
        key: "oblivion",
        category: "names",
        price: 300.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: None,
        gives: &[],
        alone: false,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "glyph:gatesigil",
        kind: "glyph",
        key: "gatesigil",
        category: "names",
        price: 300.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: None,
        gives: &[],
        alone: false,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "aura:eternal",
        kind: "aura",
        key: "eternal",
        category: "auras",
        price: 2000.0,
        cents: 0.0,
        bit: 4,
        pre_alpha: true,
        tier: None,
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "aura:dominion",
        kind: "aura",
        key: "dominion",
        category: "auras",
        price: 1500.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: None,
        gives: &[],
        alone: false,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "armory:eternalset",
        kind: "armory",
        key: "eternalset",
        category: "armory",
        price: 2000.0,
        cents: 0.0,
        bit: 256,
        pre_alpha: true,
        tier: None,
        gives: &[
            "armory:eternalhalo",
            "armory:eternalsigil",
            "armory:eternalarmlets",
            "armory:eternalgreaves",
            "armory:eternaledge",
        ],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "armory:eternalhalo",
        kind: "armory",
        key: "eternalhalo",
        category: "armory",
        price: 600.0,
        cents: 0.0,
        bit: 8,
        pre_alpha: true,
        tier: None,
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "armory:eternalsigil",
        kind: "armory",
        key: "eternalsigil",
        category: "armory",
        price: 600.0,
        cents: 0.0,
        bit: 16,
        pre_alpha: true,
        tier: None,
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "armory:eternalarmlets",
        kind: "armory",
        key: "eternalarmlets",
        category: "armory",
        price: 600.0,
        cents: 0.0,
        bit: 32,
        pre_alpha: true,
        tier: None,
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "armory:eternalgreaves",
        kind: "armory",
        key: "eternalgreaves",
        category: "armory",
        price: 600.0,
        cents: 0.0,
        bit: 64,
        pre_alpha: true,
        tier: None,
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "armory:eternaledge",
        kind: "armory",
        key: "eternaledge",
        category: "armory",
        price: 600.0,
        cents: 0.0,
        bit: 128,
        pre_alpha: true,
        tier: None,
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "bundle:daedricchampion",
        kind: "bundle",
        key: "daedricchampion",
        category: "bundles",
        price: 2800.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("exclusive"),
        gives: &["aura:dominion", "kill:pyre", "title:eternalchampion", "glyph:oblivion"],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "bundle:portalmaster",
        kind: "bundle",
        key: "portalmaster",
        category: "bundles",
        price: 2000.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("premium"),
        gives: &["portal:daedric", "aura:dominion", "glyph:gatesigil"],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "bundle:lordofoblivion",
        kind: "bundle",
        key: "lordofoblivion",
        category: "bundles",
        price: 3000.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("exclusive"),
        gives: &["mount:warhorse", "portal:daedric", "aura:dominion", "kill:pyre"],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "icon:gatefire",
        kind: "icon",
        key: "gatefire",
        category: "icons",
        price: 300.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("premium"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "icon:aurbis",
        kind: "icon",
        key: "aurbis",
        category: "icons",
        price: 400.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("exclusive"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "icon:elderscroll",
        kind: "icon",
        key: "elderscroll",
        category: "icons",
        price: 300.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("premium"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "icon:azurastar",
        kind: "icon",
        key: "azurastar",
        category: "icons",
        price: 300.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("premium"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "icon:redmountain",
        kind: "icon",
        key: "redmountain",
        category: "icons",
        price: 400.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("exclusive"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "icon:hourglass",
        kind: "icon",
        key: "hourglass",
        category: "icons",
        price: 300.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("standard"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "icon:sanguinerose",
        kind: "icon",
        key: "sanguinerose",
        category: "icons",
        price: 200.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("standard"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "icon:whitegold",
        kind: "icon",
        key: "whitegold",
        category: "icons",
        price: 200.0,
        cents: 0.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("standard"),
        gives: &[],
        alone: true,
        cash: false,
        aurum: 0.0,
    },
    Ware {
        id: "aurum:500",
        kind: "aurum",
        key: "500",
        category: "aurum",
        price: 0.0,
        cents: 499.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("standard"),
        gives: &[],
        alone: true,
        cash: true,
        aurum: 500.0,
    },
    Ware {
        id: "aurum:1100",
        kind: "aurum",
        key: "1100",
        category: "aurum",
        price: 0.0,
        cents: 999.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("standard"),
        gives: &[],
        alone: true,
        cash: true,
        aurum: 1100.0,
    },
    Ware {
        id: "aurum:2400",
        kind: "aurum",
        key: "2400",
        category: "aurum",
        price: 0.0,
        cents: 1999.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("premium"),
        gives: &[],
        alone: true,
        cash: true,
        aurum: 2400.0,
    },
    Ware {
        id: "aurum:3900",
        kind: "aurum",
        key: "3900",
        category: "aurum",
        price: 0.0,
        cents: 2999.0,
        bit: 0,
        pre_alpha: false,
        tier: Some("exclusive"),
        gives: &[],
        alone: true,
        cash: true,
        aurum: 3900.0,
    },
];
/// `src/net/shopLaw.js` SHOP_WARE_NAME: a ware's English name, for the pages, the checkout line and the receipt.
pub const SHOP_WARE_NAME: [(&str, &str); 34] = [
    ("title:genesis", "Genesis"),
    ("glyph:origin", "Origin"),
    ("aura:eternal", "Eternal"),
    ("armory:eternalhalo", "Eternal Halo"),
    ("armory:eternalsigil", "Eternal Sigil"),
    ("armory:eternalarmlets", "Eternal Armlets"),
    ("armory:eternalgreaves", "Eternal Greaves"),
    ("armory:eternaledge", "Eternal Edge"),
    ("armory:eternalset", "The Eternal Set"),
    ("kill:ashen", "Ashen Shatter"),
    ("kill:voidrend", "Voidrend"),
    ("kill:pyre", "Daedric Pyre"),
    ("kill:tonal", "Tonal Shatter"),
    ("portal:runic", "Runic Stone"),
    ("portal:daedric", "Daedric Stone"),
    ("portal:aetheric", "Aetheric Stone"),
    ("portal:brass", "Brass Gate"),
    ("mount:warhorse", "Daedric Warhorse"),
    ("mount:spectral", "Spectral Steed"),
    ("mount:dawnfire", "Dawnfire Charger"),
    ("mount:automaton", "Brass Automaton"),
    ("title:dawnbringer", "Dawnbringer"),
    ("title:voidwalker", "Voidwalker"),
    ("title:eternalchampion", "Eternal Champion"),
    ("glyph:oblivion", "Oblivion Sigil"),
    ("glyph:gatesigil", "Gate Sigil"),
    ("aura:dominion", "Daedric Dominion"),
    ("bundle:daedricchampion", "Daedric Champion"),
    ("bundle:portalmaster", "Portal Master"),
    ("bundle:lordofoblivion", "Lord of Oblivion"),
    ("aurum:500", "500 Aurum"),
    ("aurum:1100", "1,100 Aurum"),
    ("aurum:2400", "2,400 Aurum"),
    ("aurum:3900", "3,900 Aurum"),
];

/// `src/net/shopLaw.js` SHOP_BITS_ALL: every bit once.
pub fn shop_bits_all() -> i32 {
    SHOP_WARES.iter().fold(0, |a, w| a | w.bit)
}

/// `src/net/shopLaw.js` SHOP_HELD_ID_RE: `^[a-z]{3,8}:[a-z0-9]{2,24}$`.
pub fn shop_held_id_ok(id: &str) -> bool {
    let Some((k, v)) = id.split_once(':') else { return false };
    (3..=8).contains(&k.len())
        && k.bytes().all(|b| b.is_ascii_lowercase())
        && (2..=24).contains(&v.len())
        && v.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// `src/net/shopLaw.js` `shopWareById(id)`.
pub fn shop_ware_by_id(id: Option<&str>) -> Option<&'static Ware> {
    let id = id?;
    SHOP_WARES.iter().find(|w| w.id == id)
}

/// `src/net/shopLaw.js` `shopRepeatable(w)`: an Aurum pack.
pub fn shop_repeatable(w: Option<&Ware>) -> bool {
    w.is_some_and(|w| w.kind == "aurum")
}

fn in_order(has: impl Fn(&str) -> bool) -> Vec<&'static str> {
    SHOP_WARES.iter().filter(|w| has(w.id)).map(|w| w.id).collect()
}

/// `src/net/shopLaw.js` `shopHeldOf(bits)`: the ware ids a row's bits hold (`bits` already `Number()`).
pub fn shop_held_of(bits: f64) -> Vec<&'static str> {
    if !is_safe_integer(bits) || bits <= 0.0 {
        return Vec::new();
    }
    let b = to_int32(bits);
    SHOP_WARES.iter().filter(|w| w.bit != 0 && (b & w.bit) != 0).map(|w| w.id).collect()
}

fn held_text(row: &Value) -> Option<&str> {
    row.as_object().and_then(|o| o.get("shop_held")).and_then(Value::as_str)
}

/// `src/net/shopLaw.js` `shopHeldDirect(row)`: a row's bits and its held ids (a number is the bits alone).
pub fn shop_held_direct(row: &Value) -> Vec<&'static str> {
    let bits = match row {
        Value::Object(o) => number(o.get("shop_wares")),
        Value::Array(_) => f64::NAN,
        v => number(Some(v)),
    };
    let mut ids = shop_held_of(bits);
    if let Some(text) = held_text(row) {
        for id in text.split(' ') {
            if shop_held_id_ok(id) && shop_ware_by_id(Some(id)).is_some() {
                ids.push(SHOP_WARES.iter().find(|w| w.id == id).map_or("", |w| w.id));
            }
        }
    }
    in_order(|x| ids.contains(&x))
}

/// `src/net/shopLaw.js` `shopLostOf(row)`: the wares a row's givers no longer give (`-<id>` in `shop_held`).
pub fn shop_lost_of(row: &Value) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for t in held_text(row).unwrap_or("").split(' ') {
        if let Some(id) = t.strip_prefix('-') {
            if let Some(w) = shop_ware_by_id(Some(id)).filter(|_| shop_held_id_ok(id)) {
                if !out.contains(&w.id) {
                    out.push(w.id);
                }
            }
        }
    }
    out
}

/// `src/net/shopLaw.js` `shopHeldIds(row)`: everything a row holds, through every giver, but a ware it lost.
pub fn shop_held_ids(row: &Value) -> Vec<&'static str> {
    let mut out = shop_held_direct(row);
    let lost = shop_lost_of(row);
    let mut stack = out.clone();
    while let Some(x) = stack.pop() {
        for g in shop_ware_by_id(Some(x)).map_or(&[][..], |w| w.gives) {
            if !out.contains(g) && !lost.contains(g) {
                out.push(g);
                stack.push(g);
            }
        }
    }
    in_order(|x| out.contains(&x))
}

/// `src/net/shopLaw.js` `shopClosure(id)`: a ware and every ware it gives.
pub fn shop_closure(id: Option<&str>) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    let mut stack: Vec<&'static str> = shop_ware_by_id(id).map(|w| vec![w.id]).unwrap_or_default();
    while let Some(x) = stack.pop() {
        if out.contains(&x) {
            continue;
        }
        out.push(x);
        stack.extend(shop_ware_by_id(Some(x)).map_or(&[][..], |w| w.gives));
    }
    in_order(|x| out.contains(&x))
}

/// `src/net/shopLaw.js` `shopCreditOf(row, id)`: what of a giver a row holds already.
pub fn shop_credit_of(row: &Value, id: Option<&str>) -> Vec<&'static str> {
    let held = shop_held_ids(row);
    shop_closure(id).into_iter().filter(|x| Some(*x) != id && held.contains(x)).collect()
}

/// `src/net/shopLaw.js` `shopKeysOf(row, kind)`: the keys of one kind a row holds, a giver's never.
pub fn shop_keys_of(row: &Value, kind: &str) -> Vec<&'static str> {
    let held = shop_held_ids(row);
    SHOP_WARES.iter().filter(|w| w.kind == kind && w.gives.is_empty() && held.contains(&w.id)).map(|w| w.key).collect()
}

/// `src/net/shopLaw.js` `shopWorth(id)`: a ware's worth in Aurum.
pub fn shop_worth(id: Option<&str>) -> f64 {
    let Some(w) = shop_ware_by_id(id) else { return 0.0 };
    if w.gives.is_empty() {
        w.price
    } else {
        w.gives.iter().fold(0.0, |a, g| a + shop_worth(Some(g)))
    }
}

fn worth_left(w: Option<&Ware>, held: &[&str]) -> f64 {
    let Some(w) = w.filter(|w| !held.contains(&w.id)) else { return 0.0 };
    if w.gives.is_empty() {
        w.price
    } else {
        w.gives.iter().fold(0.0, |a, g| a + worth_left(shop_ware_by_id(Some(g)), held))
    }
}

/// `src/net/shopLaw.js` `shopOwns(row, id)`: a row holds what a ware gives (a pack never).
pub fn shop_owns(row: &Value, id: Option<&str>) -> bool {
    let w = shop_ware_by_id(id);
    w.is_some() && !shop_repeatable(w) && worth_left(w, &shop_held_ids(row)) == 0.0
}

/// `src/net/shopLaw.js` `shopPriceFor(row, id)`: a ware's price for a row in Aurum, None when owned and for a pack.
pub fn shop_price_for(row: &Value, id: Option<&str>) -> Option<f64> {
    let w = shop_ware_by_id(id).filter(|w| !shop_repeatable(Some(w)))?;
    let left = worth_left(Some(w), &shop_held_ids(row));
    if left == 0.0 {
        return None;
    }
    if w.gives.is_empty() {
        return Some(w.price);
    }
    Some(jsmath::max(SHOP_MIN_PRICE, jsmath::min(w.price, round((w.price * left) / shop_worth(Some(w.id))))))
}

/// `src/net/shopLaw.js` `shopOnSaleOf(raw)`: the wares the config names on sale, sold alone, in the wares' order.
pub fn shop_on_sale_of(raw: Option<&str>) -> Vec<&'static str> {
    let named: Vec<&str> = raw.unwrap_or("").split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
    SHOP_WARES.iter().filter(|w| w.alone && named.contains(&w.id)).map(|w| w.id).collect()
}

/// Days from 1970-01-01 to a proleptic Gregorian date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// `src/net/shopLaw.js` `shopWhenOf(s, end)`: a day (`2026-11-10`, `end` its last moment) or an exact UTC time
/// (`2026-11-10T18:00Z`) as epoch ms; NaN for anything else.
pub fn shop_when_of(s: Option<&str>, end: bool) -> f64 {
    let Some(s) = s else { return f64::NAN };
    let b = s.as_bytes();
    let digits = |r: std::ops::Range<usize>| -> Option<i64> {
        let p = b.get(r)?;
        p.iter().all(u8::is_ascii_digit).then(|| p.iter().fold(0, |a, c| a * 10 + i64::from(c - b'0')))
    };
    let (Some(y), Some(mo), Some(d)) = (digits(0..4), digits(5..7), digits(8..10)) else { return f64::NAN };
    if b.get(4) != Some(&b'-') || b.get(7) != Some(&b'-') {
        return f64::NAN;
    }
    let (h, mi, se, timed) = match b.len() {
        10 => (0, 0, 0, false),
        17 | 20 if b[10] == b'T' && b[13] == b':' && b[b.len() - 1] == b'Z' => {
            let (Some(h), Some(mi)) = (digits(11..13), digits(14..16)) else { return f64::NAN };
            let se = if b.len() == 20 {
                if b[16] != b':' {
                    return f64::NAN;
                }
                match digits(17..19) {
                    Some(x) => x,
                    None => return f64::NAN,
                }
            } else {
                0
            };
            (h, mi, se, true)
        }
        _ => return f64::NAN,
    };
    // Date.UTC reads a year 0..99 as 1900 + it, so such a year never reads back whole
    if y <= 99 || !(1..=12).contains(&mo) || d < 1 || d > days_in_month(y, mo) || h > 23 || mi > 59 || se > 59 {
        return f64::NAN;
    }
    let ms = ((days_from_civil(y, mo, d) * 24 + h) * 60 + mi) * 60_000 + se * 1000;
    ms as f64 + if end && !timed { 86_400_000.0 } else { 0.0 }
}

/// One entry of the featured schedule: `src/net/shopLaw.js` `shopFeaturedOf`'s rows.
#[derive(Clone, Debug, PartialEq)]
pub struct Featured {
    /// The ware's id.
    pub id: &'static str,
    /// Its window, epoch ms (NaN on a bad line).
    pub from_ms: f64,
    /// Its window's end, epoch ms (NaN on a bad line).
    pub to_ms: f64,
    /// Whether the window limits its sale.
    pub limited: bool,
    /// A line that does not read whole: it shuts the ware's sale.
    pub bad: bool,
}

/// `src/net/shopLaw.js` `shopFeaturedOf(raw)`: an entry a line (or `;`), `<ware> <from> <to> [limited]`.
pub fn shop_featured_of(raw: Option<&str>) -> Vec<Featured> {
    let mut out = Vec::new();
    for line in raw.unwrap_or("").split([';', '\n']) {
        let mut parts = line.split(crate::js::js_space).filter(|p| !p.is_empty());
        let (id, from, to, mark) = (parts.next(), parts.next(), parts.next(), parts.next());
        let rest = parts.next().is_some();
        let Some(w) = shop_ware_by_id(id) else { continue };
        let (from_ms, to_ms) = (shop_when_of(from, false), shop_when_of(to, true));
        let ok = w.alone && !rest && (mark.is_none() || mark == Some("limited")) && to_ms > from_ms;
        out.push(if ok {
            Featured { id: w.id, from_ms, to_ms, limited: mark == Some("limited"), bad: false }
        } else {
            Featured { id: w.id, from_ms: f64::NAN, to_ms: f64::NAN, limited: false, bad: true }
        });
    }
    out
}

/// `src/net/shopLaw.js` `shopFeaturedNow(list, nowMs)`: the entries featured now, a ware once.
pub fn shop_featured_now(list: &[Featured], now_ms: f64) -> Vec<Featured> {
    let mut out: Vec<Featured> = Vec::new();
    for e in list {
        if now_ms >= e.from_ms && now_ms < e.to_ms && !out.iter().any(|o| o.id == e.id) {
            out.push(e.clone());
        }
    }
    out
}

/// `src/net/shopLaw.js` `shopSellable(w, onSale, featured, nowMs)`: sold alone, on sale, and inside a limited window if limited.
pub fn shop_sellable(w: Option<&Ware>, on_sale: &[&str], featured: &[Featured], now_ms: f64) -> bool {
    let Some(w) = w.filter(|w| w.alone && on_sale.contains(&w.id)) else { return false };
    let mine: Vec<&Featured> = featured.iter().filter(|e| e.id == w.id).collect();
    if mine.iter().any(|e| e.bad) {
        return false;
    }
    let limits: Vec<&&Featured> = mine.iter().filter(|e| e.limited).collect();
    limits.is_empty() || limits.iter().any(|e| now_ms >= e.from_ms && now_ms < e.to_ms)
}

/// `src/net/shopLaw.js` `shopDropped(w, featured, nowMs)`: whether a ware may be told now.
pub fn shop_dropped(w: Option<&Ware>, featured: &[Featured], now_ms: f64) -> bool {
    let Some(w) = w.filter(|w| w.alone) else { return false };
    let mine: Vec<&Featured> = featured.iter().filter(|e| e.id == w.id).collect();
    let limits: Vec<f64> = mine.iter().filter(|e| e.limited).map(|e| e.from_ms).collect();
    !mine.iter().any(|e| e.bad)
        && (limits.is_empty() || now_ms >= limits.iter().fold(f64::INFINITY, |a, b| jsmath::min(a, *b)))
}

/// `src/net/shopLaw.js` `shopPriceText(cents)` in en-US: "$5.00", "$1,234.56".
pub fn shop_price_text(cents: f64) -> String {
    let n = if is_safe_integer(cents) && cents >= 0.0 { cents } else { 0.0 };
    // Intl rounds the double's shortest digits (not its exact value) to two places, half away from zero
    let fixed = round_digits(&format!("{}", n / 100.0), 2);
    let (int, frac) = fixed.split_once('.').unwrap_or((&fixed, "00"));
    let mut g = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            g.push(',');
        }
        g.push(c);
    }
    format!("${g}.{frac}")
}

/// A non-negative decimal string rounded half up to `places` decimals, zeros kept.
fn round_digits(s: &str, places: usize) -> String {
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    let mut digits: Vec<u8> = int.bytes().chain(frac.bytes().chain(std::iter::repeat(b'0')).take(places)).collect();
    if frac.as_bytes().get(places).is_some_and(|d| *d >= b'5') {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, b'1');
                break;
            }
            i -= 1;
            if digits[i] == b'9' {
                digits[i] = b'0';
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let cut = digits.len() - places;
    let text = String::from_utf8_lossy(&digits).into_owned();
    format!("{}.{}", &text[..cut], &text[cut..])
}

/// `src/net/shopLaw.js` SHOP_ORDER_ID_RE: 24 lower-case hex.
pub fn shop_order_id_ok(id: &str) -> bool {
    id.len() == 24 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `src/net/shopLaw.js` `shopReceiptBatch(orderId)`.
pub fn shop_receipt_batch(order_id: &str) -> String {
    format!("shop-{order_id}")
}

/// A ware on the shop's card: `src/net/shopLaw.js` `shopCardOf`'s rows.
#[derive(Clone, Debug, PartialEq)]
pub struct CardWare {
    /// The ware's id.
    pub id: &'static str,
    /// On sale.
    pub sale: bool,
    /// Held by this account.
    pub held: bool,
    /// A pack's checkout link, while the shop takes payments and it is on sale and not held.
    pub buy: Option<String>,
    /// A pack's money price in cents.
    pub cents: f64,
    /// This account's price in Aurum.
    pub price: f64,
    /// Today's deal.
    pub deal: bool,
    /// The end of its featured window now.
    pub until: Option<f64>,
    /// Whether that window limits its sale.
    pub limited: bool,
}

/// The shop's card: `src/net/shopLaw.js` `shopCardOf`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct ShopCard {
    /// Whether the service takes payments.
    pub on: bool,
    /// The wares, each once.
    pub wares: Vec<CardWare>,
    /// The carousel's ware ids, in order.
    pub featured: Vec<&'static str>,
}

/// `src/net/shopLaw.js` `shopCardOf(card)`: the account read's `shop`, checked on the way in, or None.
pub fn shop_card_of(card: &Value) -> Option<ShopCard> {
    let on = card.as_object()?.get("on")?.as_bool()?;
    let mut wares: Vec<CardWare> = Vec::new();
    for r in card["wares"].as_array().into_iter().flatten() {
        let Some(w) = shop_ware_by_id(r["id"].as_str()) else { continue };
        if wares.iter().any(|x| x.id == w.id) {
            continue;
        }
        let si = |k: &str| r[k].as_f64().filter(|x| is_safe_integer(*x));
        let buy = r["buy"].as_str().filter(|b| w.cash && b.starts_with("https://") && js_len(b) <= 2048);
        let cents = si("cents").filter(|c| w.cash && *c >= SHOP_MIN_CENTS && *c <= w.cents).unwrap_or(w.cents);
        let price = si("price").filter(|p| !w.cash && *p > 0.0 && *p <= w.price).unwrap_or(w.price);
        let until = si("until").filter(|u| *u > 0.0);
        let (sale, held) = (r["sale"] == true, r["held"] == true);
        wares.push(CardWare {
            id: w.id,
            sale,
            held,
            buy: if on && sale && !held { buy.map(str::to_string) } else { None },
            cents,
            price,
            deal: !w.cash && r["deal"] == true,
            until,
            limited: until.is_some() && r["limited"] == true,
        });
    }
    let mut featured: Vec<&'static str> = Vec::new();
    for id in card["featured"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        if let Some(x) = wares.iter().find(|x| x.id == id) {
            if !featured.contains(&x.id) {
                featured.push(x.id);
            }
        }
    }
    Some(ShopCard { on, wares, featured })
}
