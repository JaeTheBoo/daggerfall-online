//! A crown city's castle (`src/net/castleLaw.js`): its price, who may buy and give it up, the regions that keep one,
//! the city it stands in and the castles a guild may buy. The account service sells it (server-account/src/castles.js);
//! the Guild window shows it.

use crate::home::HOME_SALE_SHARE;
use crate::js::{max, or_zero};
use crate::kingdom::kingdom_seat_name;
use crate::seat_law::crown_of_region;

/// `CASTLE_PRICE`: silver from the guild's treasury, burnt.
pub const CASTLE_PRICE: f64 = 120_000.0;
/// `CASTLE_SALE_SHARE`: a hall's share back when given up while the region is held.
pub const CASTLE_SALE_SHARE: f64 = HOME_SALE_SHARE;
/// `CASTLE_LOST_SHARE`: the share back when the region's Charter leaves the guild.
pub const CASTLE_LOST_SHARE: f64 = 0.5;
/// `src/net/guild/guildLaw.js` GUILD_RANK_MASTER.
pub const GUILD_RANK_MASTER: f64 = 0.0;
/// `castleMay`: the Guildmaster buys (`buy`) and gives up (`sell`) a castle.
pub fn castle_may(rank: f64, power: &str) -> bool {
    matches!(power, "buy" | "sell") && rank == GUILD_RANK_MASTER
}
/// `castleRegionOk`: a crown's region keeps a castle.
pub fn castle_region_ok(r: f64) -> bool {
    crate::js::is_safe_int(r) && crown_of_region(r as i64).is_some()
}
/// `src/net/instanceRoom.js` CASTLE_MAP_IDS: the Bay's three crown cities and each province's capital but Cyrodiil's.
pub const CASTLE_MAP_IDS: [f64; 9] = [
    6634853.0,
    630439035.0,
    1291010263.0,
    ((0x341u32 << 20) | 0x80000 | 1) as f64,
    ((0x341u32 << 20) | 0x80000 | 2) as f64,
    ((0x341u32 << 20) | 0x80000 | 3) as f64,
    ((0x341u32 << 20) | 0x80000 | 4) as f64,
    ((0x341u32 << 20) | 0x80000 | 5) as f64,
    ((0x341u32 << 20) | 0x80000 | 6) as f64,
];
/// `castleKeyOk`: a castle the relay admits a guild to.
pub fn castle_key_ok(key: f64) -> bool {
    CASTLE_MAP_IDS.contains(&key)
}
/// `castleCityOf`: the city a region's castle stands in - its crown's seat.
pub fn castle_city_of(r: f64) -> Option<&'static str> {
    if !castle_region_ok(r) {
        return None;
    }
    crown_of_region(r as i64).and_then(kingdom_seat_name)
}
/// `CASTLE_REGIONS`: the regions that keep a castle, in order.
pub fn castle_regions() -> Vec<i64> {
    let mut r: Vec<i64> = crate::seat_law::CROWN_SEAT_REGIONS.iter().map(|(r, _)| *r).collect();
    r.sort_unstable();
    r
}
/// `castleSaleRefund`: what comes home of `paid` when the castle is given up, rounded down.
pub fn castle_sale_refund(paid: f64) -> f64 {
    (max(0.0, or_zero(paid)) * CASTLE_SALE_SHARE).floor()
}
/// `castleLostRefund`: what comes home of `paid` when the region is lost, rounded down.
pub fn castle_lost_refund(paid: f64) -> f64 {
    (max(0.0, or_zero(paid)) * CASTLE_LOST_SHARE).floor()
}
/// A Charter a guild holds (`{ key, region, tier }`).
#[derive(Debug, Clone, PartialEq)]
pub struct Hold {
    pub key: f64,
    pub region: f64,
    pub tier: String,
}
/// `castleOffers`: the castles a guild may buy - `(region, key)` of each crown it holds whose castle nobody keeps and
/// the relay admits, in region order.
pub fn castle_offers(holds: &[Hold], kept: &[f64]) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = holds
        .iter()
        .filter(|h| {
            h.tier == "crown" && castle_region_ok(h.region) && castle_key_ok(h.key) && !kept.contains(&h.region)
        })
        .map(|h| (h.region, h.key))
        .collect();
    dfo_js::sort_by(&mut out, |a, b| a.0 - b.0);
    out
}
