//! The patrons (src/net/patronLaw.js): the living world's townsfolk buying from a player's hired trader. Each listing's
//! hour is drawn on a hash of its id, so every end agrees which pieces a town buys and when; the town and each seller
//! are capped an hour and a day. The marks a counter writes are dfo-items' (inventory.rs). The page shows the patrons'
//! buys; the server settles the gold.

use std::collections::HashMap;

use dfo_items::Item;
use serde_json::Value;

/// The share of its worth a patron pays at most (`PATRON_PAY_SHARE`).
pub const PATRON_PAY_SHARE: f64 = 0.6;
/// A price's share of the cap, and the odds an hour it sells (`PATRON_ODDS`).
pub const PATRON_ODDS: [(f64, f64); 3] = [(0.5, 0.25), (0.75, 0.12), (1.0, 0.05)];
pub const PATRON_TOWN_HOUR: usize = 4;
pub const PATRON_SELLER_HOUR: usize = 2;
pub const PATRON_SELLER_DAY_GOLD: f64 = 20_000.0;
pub const PATRON_RECKON_HOURS: f64 = 48.0;
pub const PATRON_HOUR_S: f64 = 3600.0;
pub const PATRON_DAY_S: f64 = 86_400.0;
pub const PATRON_KEEPSAKE_TEMPLATE: f64 = 1800.0;
pub const COUNTER_PAID_MARK: &str = "counterPaid";
pub const COUNTER_VALUE_MARK: &str = "counterValue";

/// `patronMark(map, seed)`.
pub fn patron_mark(map: f64, seed: f64) -> String {
    format!("patron:{}:{}", dfo_rulesc::js::to_uint32(map), dfo_rulesc::js::to_uint32(seed))
}

fn fnv(s: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for u in s.encode_utf16() {
        h ^= u32::from(u);
        h = h.wrapping_mul(0x0100_0193);
    }
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h
}

/// `patronDraw(listing, hour, salt)`: the listing's draw in [0, 1) that hour.
pub fn patron_draw(listing: &str, hour: f64, salt: &str) -> f64 {
    f64::from(fnv(&format!("{salt}{listing}:{}:draw{salt}", dfo_rulesc::js::number_to_string(hour)))) / 4_294_967_296.0
}
/// `patronSeed(listing, hour)`.
pub fn patron_seed(listing: &str, hour: f64) -> u32 {
    fnv(&format!("{listing}:{}:seed", dfo_rulesc::js::number_to_string(hour)))
}
/// `patronMinute(listing, hour)`.
pub fn patron_minute(listing: &str, hour: f64) -> u32 {
    fnv(&format!("{listing}:{}:minute", dfo_rulesc::js::number_to_string(hour))) % 60
}

/// `patronOdds(r)`: the odds an hour for a price at share `r` of the cap.
pub fn patron_odds(r: f64) -> f64 {
    if !(r >= 0.0) {
        return 0.0;
    }
    PATRON_ODDS.iter().find(|(bound, _)| r <= *bound).map_or(0.0, |(_, o)| *o)
}

/// `patronCap(worth)`.
pub fn patron_cap(worth: f64) -> f64 {
    (dfo_motor::jsmath::max(0.0, worth) * PATRON_PAY_SHARE).floor()
}

/// `patronTakes(item)`: a piece a patron may buy.
pub fn patron_takes(item: &Value) -> bool {
    let Some(o) = item.as_object() else { return false };
    let t = |k: &str| dfo_rulesc::js::truthy(o.get(k));
    !t("questItem")
        && !t("livingKeepsake")
        && o.get("templateIndex").and_then(Value::as_f64) != Some(PATRON_KEEPSAKE_TEMPLATE)
        && o.get(dfo_items::inventory::PATRON_COUNTER_MARK) != Some(&Value::Bool(true))
        && o.get("stolen") != Some(&Value::Bool(true))
}

fn own_price(item: &Value) -> f64 {
    let Some(v) = item.get("value").and_then(Value::as_f64).filter(|v| v.is_finite() && *v > 0.0) else { return 0.0 };
    let n = item.get("stackCount").and_then(Value::as_f64).filter(|n| n.trunc() == *n && *n > 1.0);
    v * n.unwrap_or(1.0)
}

const CRAFT_MARKS: [&str; 6] = ["provenance", "quality", "hand", "kitMetal", "fieldKit", "potent"];
const CRAFT_ROLLED: [&str; 3] = ["rarity", "affixes", "enchantments"];

/// `patronWorth(item, worthOf)`: what a patron weighs a piece at - its plain worth, never past its own price, nor a
/// crafted piece's past the plain piece's - at the condition a counter's sale reads.
pub fn patron_worth(item: &Value, worth_of: &dyn Fn(&Value) -> f64) -> f64 {
    let mut zero = item.clone();
    if let Some(o) = zero.as_object_mut() {
        o.insert("value".into(), Value::from(0));
    }
    let mut worth = dfo_motor::jsmath::min(worth_of(&zero), own_price(item));
    if let Some(o) = item.as_object().filter(|o| CRAFT_MARKS.iter().any(|k| o.contains_key(*k))) {
        let mut plain = zero.as_object().cloned().unwrap_or_default();
        for k in CRAFT_MARKS {
            plain.remove(k);
        }
        if o.get("provenance").is_some_and(Value::is_string) {
            for k in CRAFT_ROLLED {
                plain.remove(k);
            }
        }
        worth = dfo_motor::jsmath::min(worth, worth_of(&Value::Object(plain)));
    }
    if worth > 0.0 {
        let it = Item(item.as_object().cloned().unwrap_or_default());
        dfo_realm::realism::rri::condition_cost_base(worth, dfo_items::value::found_sale_percentage(&it))
    } else {
        0.0
    }
}

/// A listing a patron may buy: its id, seller, price, worth and whether it takes patrons.
#[derive(Clone, Debug, PartialEq)]
pub struct Listing {
    pub id: String,
    pub seller: String,
    pub price: f64,
    pub worth: f64,
    pub takes: bool,
}

/// `patronCands(listings, hour, salt)`: the listings that sell this hour, by draw.
pub fn patron_cands<'a>(listings: &'a [Listing], hour: f64, salt: &str) -> Vec<(&'a Listing, f64)> {
    let mut c: Vec<(&Listing, f64)> = listings
        .iter()
        .filter(|l| l.takes && l.price >= 1.0)
        .map(|l| (l, patron_draw(&l.id, hour, salt)))
        .filter(|(l, d)| *d < patron_odds(l.price / patron_cap(l.worth)))
        .collect();
    c.sort_by(|a, b| {
        a.1.total_cmp(&b.1).then_with(|| {
            if a.0.id < b.0.id {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            }
        })
    });
    c
}

/// One patron's buy (`patronHour`'s rows).
#[derive(Clone, Debug, PartialEq)]
pub struct PatronBuy {
    pub id: String,
    pub seller: String,
    pub price: f64,
    pub hour: f64,
    pub minute: u32,
    pub seed: u32,
}

/// `patronHour(listings, hour, { sold, sellerHour, sellerDay, salt })`: the buys of one hour, under the town's and
/// each seller's caps.
pub fn patron_hour(
    listings: &[Listing],
    hour: f64,
    sold: usize,
    seller_hour: &HashMap<String, usize>,
    seller_day: &HashMap<String, f64>,
    salt: &str,
) -> Vec<PatronBuy> {
    let (mut hour_n, mut day_g) = (seller_hour.clone(), seller_day.clone());
    let mut n = sold;
    let mut out = Vec::new();
    for (l, _) in patron_cands(listings, hour, salt) {
        if n >= PATRON_TOWN_HOUR {
            break;
        }
        if hour_n.get(&l.seller).copied().unwrap_or(0) >= PATRON_SELLER_HOUR {
            continue;
        }
        if day_g.get(&l.seller).copied().unwrap_or(0.0) + l.price > PATRON_SELLER_DAY_GOLD {
            continue;
        }
        out.push(PatronBuy {
            id: l.id.clone(),
            seller: l.seller.clone(),
            price: l.price,
            hour,
            minute: patron_minute(&l.id, hour),
            seed: patron_seed(&l.id, hour),
        });
        *hour_n.entry(l.seller.clone()).or_insert(0) += 1;
        *day_g.entry(l.seller.clone()).or_insert(0.0) += l.price;
        n += 1;
    }
    out
}

/// `patronHours(last, fromS, nowS)`: the whole hours to reckon, at most PATRON_RECKON_HOURS back.
pub fn patron_hours(last: Option<f64>, from_s: f64, now_s: f64) -> Vec<f64> {
    let cur = (now_s / PATRON_HOUR_S).floor();
    let start = last.map_or((from_s / PATRON_HOUR_S).floor() + 1.0, |l| l + 1.0);
    let first = dfo_motor::jsmath::max(start, cur - PATRON_RECKON_HOURS);
    let mut out = Vec::new();
    let mut h = first;
    while h < cur {
        out.push(h);
        h += 1.0;
    }
    out
}
