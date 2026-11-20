//! What a spell costs in gold, from `src/systems/spell/spellPrices.js`: a shop's offer (DFU DaggerfallSpellBookWindow)
//! and the spell maker's price, each with the hall's chapter band. The pieces they lean on are ported beside them:
//! the shop's buying price (src/systems/shopStock.js calculateTradePrice, the buying arm), the chapter band (src/net/npcChapterLaw.js
//! chapterPriced) and the holiday calendar the Witches Festival halves prices on (src/systems/holidays.js getHolidayId).

use dfo_sheet::js;

/// The Witches Festival's holiday id.
pub const WITCHES_FESTIVAL: u32 = 43;
/// Online, the haggle's skills are held to 0..this (src/systems/shopStock.js ONLINE_HAGGLE_MAX).
pub const ONLINE_HAGGLE_MAX: f64 = 100.0;

const REGION_CELEBRATING_HOLIDAY: [u32; 53] = [
    0xff, 0x19, 0x01, 0xff, 0x1d, 0x05, 0x19, 0x06, 0x3c, 0xff, 0x29, 0x1a, 0xff, 0x02, 0x19, 0x01, 0x0e, 0x12, 0x14,
    0xff, 0xff, 0x1c, 0x21, 0x1f, 0x2c, 0xff, 0x12, 0x23, 0xff, 0x38, 0xff, 0x01, 0x30, 0x29, 0x0b, 0x16, 0xff, 0xff,
    0x11, 0x17, 0x14, 0x01, 0xff, 0x13, 0xff, 0x33, 0x3c, 0x2e, 0xff, 0xff, 0x01, 0x2d, 0x18,
];
const HOLIDAY_DAYS_OF_YEAR: [f64; 53] = [
    1.0, 2.0, 12.0, 15.0, 16.0, 18.0, 32.0, 35.0, 38.0, 46.0, 57.0, 58.0, 67.0, 69.0, 85.0, 86.0, 91.0, 103.0, 110.0,
    118.0, 127.0, 129.0, 140.0, 150.0, 151.0, 166.0, 173.0, 174.0, 190.0, 192.0, 200.0, 209.0, 212.0, 221.0, 224.0,
    231.0, 237.0, 243.0, 246.0, 252.0, 259.0, 275.0, 283.0, 293.0, 300.0, 303.0, 308.0, 318.0, 320.0, 345.0, 348.0,
    354.0, 355.0,
];
const HOLIDAY_LAST_DAY: f64 = 355.0;
const MINUTES_PER_DAY: f64 = 1440.0;
const DAYS_PER_YEAR: f64 = 360.0;

/// `dayOfYearFromMinutes`: 1-based, with JS's remainder (a negative minute gives a day of 0 or below).
pub fn day_of_year_from_minutes(minutes: f64) -> f64 {
    ((minutes % (DAYS_PER_YEAR * MINUTES_PER_DAY)) / MINUTES_PER_DAY).floor() + 1.0
}

/// `getHolidayId(gameMinutes, regionIndex)`: the holiday kept on that day in that region (0 for none).
pub fn holiday_id(minutes: f64, region_index: f64) -> u32 {
    let day = day_of_year_from_minutes(minutes);
    if day > HOLIDAY_LAST_DAY {
        return 0;
    }
    for (i, &d) in HOLIDAY_DAYS_OF_YEAR.iter().enumerate() {
        let region = REGION_CELEBRATING_HOLIDAY[i];
        if (region == 0xff || f64::from(region) == region_index + 1.0) && day == d {
            return i as u32 + 1;
        }
    }
    0
}

/// `presentedCost`: the cast cost times 4, halved on the Witches Festival with a floor of 1.
pub fn presented_cost(cast_cost: f64, minutes: f64) -> f64 {
    let mut cost = cast_cost * 4.0;
    if holiday_id(minutes, 0.0) == WITCHES_FESTIVAL {
        cost = f64::from(js::to_int32(cost) >> 1);
        if cost == 0.0 {
            cost = 1.0;
        }
    }
    cost
}

/// The haggler's two numbers (live Mercantile and live Personality; Personality 50 for a sheet with no stats).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Haggler {
    pub mercantile: f64,
    pub personality: f64,
}

impl Default for Haggler {
    fn default() -> Self {
        Haggler { mercantile: 0.0, personality: 50.0 }
    }
}

fn shl(x: f64, n: u32) -> f64 {
    f64::from(js::to_int32(x).wrapping_shl(n))
}
fn shr(x: f64, n: u32) -> f64 {
    f64::from(js::to_int32(x) >> n)
}

/// The haggler's numbers as the trade reads them: clamped to the haggle's own range online.
fn haggle(h: Haggler, online: bool) -> (f64, f64) {
    if online {
        let clamp = |x: f64| js::min(js::max(x, 0.0), ONLINE_HAGGLE_MAX);
        (clamp(h.mercantile), clamp(h.personality))
    } else {
        (h.mercantile, h.personality)
    }
}

/// The best haggler a counter can meet.
const BEST: Haggler = Haggler { mercantile: ONLINE_HAGGLE_MAX, personality: ONLINE_HAGGLE_MAX };
/// Online, a sale pays at most this share of the least the shop asks (src/systems/shopStock.js ONLINE_SALE_SHARE).
pub const ONLINE_SALE_SHARE: f64 = 0.5;
/// How strongly a seller's own skills move an online sale under that share (ONLINE_SALE_SKILL_WEIGHT).
pub const ONLINE_SALE_SKILL_WEIGHT: f64 = 0.5;

/// `calculateTradePrice(cost, quality, skills, true, { online })`: what a shop of this quality pays this seller.
/// Online the sale is held under half the least the shop asks, sloped by the seller's offer against the best's.
pub fn trade_sell_price(cost: f64, shop_quality: f64, h: Haggler, online: bool) -> f64 {
    let (m, p) = haggle(h, online);
    let merchant = 5.0 * (shop_quality - 10.0) + 50.0;
    let lead = (shl(100.0 - merchant, 8) / 200.0).trunc() + 128.0;
    let dm = shr(lead * ((shl(m, 8) / 200.0).trunc() + 128.0), 8);
    let dp = shr(lead * ((shl(p, 8) / 200.0).trunc() + 128.0), 8);
    let sale = ((shr(179.0 * dm, 8) + shr(51.0 * dp, 8)) * cost / 256.0).floor();
    if !online {
        return sale;
    }
    let half = (trade_buy_price(cost, shop_quality, BEST, false) * ONLINE_SALE_SHARE).floor();
    let top = trade_sell_price(cost, shop_quality, BEST, false);
    if top.is_nan() || top <= 0.0 {
        return js::min(sale, half);
    }
    let w = ONLINE_SALE_SKILL_WEIGHT;
    let slope = (half * (1.0 - w + (w * js::min(sale, top)) / top)).floor();
    js::max(slope, js::min(js::min(sale, half), 1.0))
}

/// `calculateTradePrice(cost, quality, skills, false, { online })`: what a shop of this quality asks this haggler.
pub fn trade_buy_price(cost: f64, shop_quality: f64, h: Haggler, online: bool) -> f64 {
    let (m, p) = haggle(h, online);
    let merchant = 5.0 * (shop_quality - 10.0) + 50.0;
    let lead = (shl(merchant, 8) / 200.0).trunc() + 128.0;
    let dm = shr(lead * ((shl(100.0 - m, 8) / 200.0).trunc() + 128.0), 8);
    let dp = shl(shr(lead * ((shl(100.0 - p, 8) / 200.0).trunc() + 128.0), 8), 6);
    (((shr(192.0 * dm, 8)) + shr(dp, 8)) * cost / 256.0).floor()
}

/// `chapterPriced`: a price moved by the hall's band, a gold at least; band 1 and a price not above 0 stay.
pub fn chapter_priced(price: f64, factor: f64) -> f64 {
    if factor == 1.0 || price.is_nan() || price <= 0.0 {
        price
    } else {
        js::max(1.0, js::round(price * factor))
    }
}

/// A shop: its quality (1..20) and its hall's band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shop {
    pub quality: f64,
    pub factor: f64,
}

/// `shopPrice`: a presented cost through the shop's quality against the haggler, then the hall's band.
pub fn shop_price(presented: f64, shop: Shop, h: Haggler, online: bool) -> f64 {
    chapter_priced(trade_buy_price(presented, shop.quality, h, online), shop.factor)
}

/// `offerPrice`: a shop's price of a spell from its cast cost and the calendar's minute. The cast cost a shop reads
/// online leaves the port's cost powers out (src/systems/spell/spellPrices.js offerCastCost: calculate_cast_cost with no player mods).
pub fn offer_price(cast_cost: f64, minutes: f64, shop: Shop, h: Haggler, online: bool) -> f64 {
    shop_price(presented_cost(cast_cost, minutes), shop, h, online)
}

/// `makerPrice`: the spell maker's price - the spell's gold cost, then the hall's band.
pub fn maker_price(gold: f64, factor: f64) -> f64 {
    chapter_priced(gold, factor)
}
