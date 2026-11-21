//! `src/systems/shipyards.js`: the shipyard's hulls, a ship's figures as the shipmaster gives them, her refits' gold,
//! her worth sold back, the counter's prices both ways and why a ship cannot be sold. The counter's law
//! (`src/systems/shopStock.js` calculateCost, `src/systems/tradeModes.js` getTradePrice and `src/systems/shopStock.js` calculateTradePrice) is ported
//! here for the shipyard's own quality and index; no other crate holds it yet.

use dfo_sea::boat::HULL_PRICES;
use dfo_sea::crew::player_crew_count;
use dfo_sea::gunnery::{battery_of, hull_build};
use dfo_sea::tables::HULL_NAMES;
use serde_json::Value;

use crate::decor::val::{en_us, fin, get, js_number};
use crate::js::{round, to_int32};

/// The hulls the shipyard sells, cheapest first.
pub const SHIPYARD_HULLS: [i64; 5] = [0, 1, 2, 4, 3];
/// The hulls sold as their parts.
pub const PARTS_HULLS: [i64; 1] = [0];
pub const SHIPYARD_QUALITY: f64 = super::merchant::YARD_QUALITY;
pub const SHIPYARD_PRICE_INDEX: f64 = super::merchant::YARD_PRICE_INDEX;
pub const REFIT_RESALE: f64 = 0.5;
pub const SALE_FLOOR: f64 = 0.6;
/// What the shipmaster says of each hull.
pub const HULL_LINES: [&str; 5] = [
    "A rowboat with a pair of oars and room for two. Sold as parts: launch it from your pack anywhere there is water.",
    "A single-masted boat with a small cabin. Quick and easy to handle, with no crew to feed. The deed goes to your Fleet ledger.",
    "A galleon with two decks, ten gunports, a full crew and a captain's cabin.",
    "A great war galley with sixty oars, a ram on the bow and a huge crew. Too big for any quay.",
    "A three-masted carrack with high castles fore and aft, a deep hold and guns along its sides.",
];
/// `src/systems/naval/navalShips.js` HULL_BUILDS' crew, hull and canvas points and ram, by hull (the figures `dfo-sea`'s build leaves out).
pub const HULL_CREW_HP: [(f64, f64, f64, bool); 5] = [
    (0.0, 96.0, 0.0, false),
    (0.0, 240.0, 96.0, false),
    (24.0, 672.0, 256.0, false),
    (60.0, 832.0, 144.0, true),
    (30.0, 896.0, 352.0, false),
];
fn crew_hp(hull: i64) -> (f64, f64, f64, bool) {
    usize::try_from(hull).ok().and_then(|h| HULL_CREW_HP.get(h)).copied().unwrap_or(HULL_CREW_HP[0])
}
/// A hull's whole crew (`hullBuild(h).crew`).
pub fn hull_build_crew(hull: i64) -> f64 {
    crew_hp(hull).0
}

/// `shipSpec(hull)`: a ship's figures.
#[derive(Debug, Clone, PartialEq)]
pub struct ShipSpec {
    pub hull: i64,
    pub name: &'static str,
    pub length: f64,
    pub beam: f64,
    pub crew: f64,
    pub hands: f64,
    pub guns: f64,
    pub barrels: bool,
    pub hull_hp: f64,
    pub sail_hp: f64,
    pub ram: bool,
    pub parts: bool,
    pub price: f64,
    pub line: &'static str,
}
/// `shipSpec(hull)`.
pub fn ship_spec(hull: i64) -> ShipSpec {
    let b = hull_build(hull);
    let (crew, hull_hp, sail_hp, ram) = crew_hp(hull);
    let mut guns = 0.0;
    let mut barrels = false;
    for side in ["starboard", "port", "bow", "stern"] {
        if let Some((gun, muzzles)) = battery_of(hull, side) {
            if gun == "barrel" {
                barrels = true;
            } else {
                guns += muzzles.len() as f64;
            }
        }
    }
    let at = usize::try_from(hull).ok();
    ShipSpec {
        hull,
        name: at.and_then(|h| HULL_NAMES.get(h)).copied().unwrap_or("Boat"),
        length: round((b.bow_z - b.aft_z) * 10.0) / 10.0,
        beam: round(b.half_width * 20.0) / 10.0,
        crew,
        hands: player_crew_count(hull as f64, crew),
        guns,
        barrels,
        hull_hp,
        sail_hp,
        ram,
        parts: PARTS_HULLS.contains(&hull),
        price: at.and_then(|h| HULL_PRICES.get(h)).copied().unwrap_or(0.0),
        line: at.and_then(|h| HULL_LINES.get(h)).copied().unwrap_or(""),
    }
}

/// `src/systems/fleet.js` UPGRADE_LINES' ids, BASE_TIERS, ORE_TIERS' gold, UPGRADE_TIERS, TIER_GOLD and HULL_UPGRADE_SCALE.
pub const UPGRADE_LINE_IDS: [&str; 4] = ["hold", "rigging", "hull", "guns"];
pub const BASE_TIERS: f64 = 3.0;
pub const ORE_TIER_GOLD: [f64; 9] = [6000.0, 9000.0, 13000.0, 18000.0, 24000.0, 32000.0, 42000.0, 55000.0, 70000.0];
pub const UPGRADE_TIERS: f64 = 12.0;
pub const TIER_GOLD: [f64; 3] = [600.0, 1500.0, 3500.0];
pub const HULL_UPGRADE_SCALE: [f64; 5] = [0.5, 0.75, 1.0, 1.75, 2.5];
/// `HULL_UPGRADE_SCALE[hull] ?? 1` by the property's spelling.
fn upgrade_scale(hull: Option<&Value>) -> f64 {
    let key = hull.map_or_else(|| "undefined".to_string(), crate::decor::val::js_to_string);
    key.parse::<usize>()
        .ok()
        .filter(|i| i.to_string() == key)
        .and_then(|i| HULL_UPGRADE_SCALE.get(i))
        .copied()
        .unwrap_or(1.0)
}
/// `upgradeCost(hull, id, tier)`'s gold, or None for no such line or tier.
pub fn upgrade_gold(hull: Option<&Value>, id: &str, tier: f64) -> Option<f64> {
    if !UPGRADE_LINE_IDS.contains(&id) || !(0.0..UPGRADE_TIERS).contains(&tier) {
        return None;
    }
    let k = upgrade_scale(hull);
    let g = if tier < BASE_TIERS {
        TIER_GOLD.get(tier as usize).copied().filter(|_| tier.fract() == 0.0)
    } else {
        ORE_TIER_GOLD.get((tier - BASE_TIERS) as usize).copied().filter(|_| tier.fract() == 0.0)
    };
    // an index the table lacks reads undefined: NaN gold, as the JS's arithmetic gives
    Some(round(g.unwrap_or(f64::NAN) * k / 10.0) * 10.0)
}
/// `refitGold(rec)`: the gold her refits cost (each tier she has of each line).
pub fn refit_gold(rec: Option<&Value>) -> f64 {
    let mut gold = 0.0;
    for l in UPGRADE_LINE_IDS {
        let have = f64::from(to_int32(js_number(get(get(rec, "upgrades"), l))));
        let tier = 0f64.max(UPGRADE_TIERS.min(have));
        let mut t = 0.0;
        while t < tier {
            gold += upgrade_gold(get(rec, "hull"), l, t).unwrap_or(0.0);
            t += 1.0;
        }
    }
    gold
}
/// `shipWorth(rec, hullShare)`: her worth sold back, before the haggle (`hull_share` her hull against its whole).
pub fn ship_worth(rec: Option<&Value>, hull_share: f64) -> f64 {
    let key = get(rec, "hull").map(crate::decor::val::js_to_string);
    let whole = key
        .and_then(|k| k.parse::<usize>().ok().filter(|i| i.to_string() == k))
        .and_then(|i| HULL_PRICES.get(i))
        .copied()
        .unwrap_or(0.0);
    let value = match fin(get(rec, "value")) {
        Some(v) => dfo_motor::jsmath::max(0.0, dfo_motor::jsmath::min(if whole != 0.0 { whole } else { v }, v)),
        None => whole,
    };
    let share = if hull_share.is_finite() { hull_share } else { 1.0 };
    let k = SALE_FLOOR + (1.0 - SALE_FLOOR) * 0f64.max(1f64.min(share));
    1f64.max(round((value + refit_gold(rec) * REFIT_RESALE) * k))
}

/// A buyer's or a seller's haggle: live Mercantile and Personality.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skills {
    pub mercantile: f64,
    pub personality: f64,
}
/// The counter's law's switches: online (the haggle's own range and the sale's half), and Roleplay Realism's
/// condition-based prices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CounterLaw {
    pub online: bool,
    pub condition_prices: bool,
}
/// `src/systems/shopStock.js` calculateCost(baseValue, shopQuality, priceAdjustment) for a whole piece (condition -1).
pub fn calculate_cost(base: f64, quality: f64, price_adjustment: f64, law: CounterLaw) -> f64 {
    let mut cost = if law.condition_prices {
        let c = base.trunc();
        if c < 1.0 {
            1.0
        } else {
            c
        }
    } else {
        base
    };
    if cost < 1.0 {
        cost = 1.0;
    }
    cost = ((cost * price_adjustment) / 1000.0).trunc();
    if cost < 1.0 {
        cost = 1.0;
    }
    2.0 * (((cost * (quality - 10.0)) / 100.0).trunc() + cost)
}
fn sh8(x: f64) -> f64 {
    f64::from(to_int32(x).wrapping_shl(8))
}
fn sar8(x: f64) -> f64 {
    f64::from(to_int32(x) >> 8)
}
fn shl6(x: f64) -> f64 {
    f64::from(to_int32(x).wrapping_shl(6))
}
/// `src/systems/shopStock.js` ONLINE_HAGGLE_MAX, ONLINE_SALE_SHARE and ONLINE_SALE_SKILL_WEIGHT.
pub const ONLINE_HAGGLE_MAX: f64 = 100.0;
pub const ONLINE_SALE_SHARE: f64 = 0.5;
pub const ONLINE_SALE_SKILL_WEIGHT: f64 = 0.5;
/// `calculateTradePrice(cost, shopQuality, skills, selling, { online })`: DFU's fixed-point haggle.
pub fn calculate_trade_price(cost: f64, quality: f64, skills: Skills, selling: bool, online: bool) -> f64 {
    let (mut merc, mut pers) = (skills.mercantile, skills.personality);
    if online {
        merc = dfo_motor::jsmath::min(dfo_motor::jsmath::max(merc, 0.0), ONLINE_HAGGLE_MAX);
        pers = dfo_motor::jsmath::min(dfo_motor::jsmath::max(pers, 0.0), ONLINE_HAGGLE_MAX);
    }
    let level = 5.0 * (quality - 10.0) + 50.0;
    if selling {
        let k = (sh8(100.0 - level) / 200.0).trunc() + 128.0;
        let dm = sar8(k * ((sh8(merc) / 200.0).trunc() + 128.0));
        let dp = sar8(k * ((sh8(pers) / 200.0).trunc() + 128.0));
        let sale = (((sar8(179.0 * dm) + sar8(51.0 * dp)) * cost) / 256.0).floor();
        if !online {
            return sale;
        }
        let best = Skills { mercantile: ONLINE_HAGGLE_MAX, personality: ONLINE_HAGGLE_MAX };
        let half = (calculate_trade_price(cost, quality, best, false, true) * ONLINE_SALE_SHARE).floor();
        let top = calculate_trade_price(cost, quality, best, true, false);
        let least = dfo_motor::jsmath::min(sale, half);
        if !(top > 0.0) {
            return least;
        }
        let slope = (half
            * (1.0 - ONLINE_SALE_SKILL_WEIGHT + (ONLINE_SALE_SKILL_WEIGHT * dfo_motor::jsmath::min(sale, top)) / top))
            .floor();
        return dfo_motor::jsmath::max(slope, dfo_motor::jsmath::min(least, 1.0));
    }
    let k = (sh8(level) / 200.0).trunc() + 128.0;
    let dm = sar8(k * ((sh8(100.0 - merc) / 200.0).trunc() + 128.0));
    let dp = shl6(sar8(k * ((sh8(100.0 - pers) / 200.0).trunc() + 128.0)));
    (((sar8(192.0 * dm) + sar8(dp)) * cost) / 256.0).floor()
}
/// `src/systems/tradeModes.js` MIN_PRICE_PER_PIECE.
pub const MIN_PRICE_PER_PIECE: f64 = 1.0;
/// `shipBuyPrice(value, skills)`: what the shipyard asks for a ship worth `value`.
pub fn ship_buy_price(value: f64, skills: Skills, law: CounterLaw) -> f64 {
    let cost = calculate_cost(dfo_motor::jsmath::max(0.0, value), SHIPYARD_QUALITY, SHIPYARD_PRICE_INDEX, law);
    dfo_motor::jsmath::max(
        MIN_PRICE_PER_PIECE,
        calculate_trade_price(cost, SHIPYARD_QUALITY, skills, false, law.online),
    )
}
/// `shipSalePrice(worth, skills)`: what the shipyard pays for a ship of `worth`.
pub fn ship_sale_price(worth: f64, skills: Skills, law: CounterLaw) -> f64 {
    let cost = calculate_cost(dfo_motor::jsmath::max(0.0, worth), SHIPYARD_QUALITY, SHIPYARD_PRICE_INDEX, law);
    dfo_motor::jsmath::max(0.0, calculate_trade_price(cost, SHIPYARD_QUALITY, skills, true, law.online))
}

/// `saleRefusal(o)`'s ask: where she is ('sailing', 'here', 'laidup', 'away', 'packed'), the goods in her hold, her
/// hands ashore, whether she fights, the players aboard, whether at a port, whether she came in through customs.
#[derive(Debug, Clone, PartialEq)]
pub struct SaleAsk {
    pub at: String,
    pub hold: f64,
    pub ashore: f64,
    pub fighting: bool,
    pub aboard: f64,
    pub at_port: bool,
    pub crossed: bool,
}
impl Default for SaleAsk {
    fn default() -> Self {
        SaleAsk {
            at: String::new(),
            hold: 0.0,
            ashore: 0.0,
            fighting: false,
            aboard: 0.0,
            at_port: true,
            crossed: false,
        }
    }
}
/// `saleRefusal(o)`: why a ship cannot be sold here, or None.
pub fn sale_refusal(o: &SaleAsk) -> Option<&'static str> {
    if !o.at_port {
        return Some(SHIPYARD_NOT_PORT);
    }
    if o.crossed {
        return Some(SHIPYARD_CROSSED);
    }
    Some(match o.at.as_str() {
        "sailing" => "Step away from the helm first.",
        "away" => "Bring the ship to this port first. The shipmaster buys only what he can see.",
        "here" | "laidup" | "packed" => {
            if o.fighting {
                "Not while the ship is in combat."
            } else if o.aboard > 0.0 {
                "Another player is aboard."
            } else if o.ashore > 0.0 {
                "Some of the crew are ashore with you. Send them back aboard first."
            } else if o.hold > 0.0 {
                "Empty the hold first. The shipmaster does not buy cargo."
            } else {
                return None;
            }
        }
        _ => "No such ship of yours here.",
    })
}

/// `SHIPYARD_TEXT`.
pub const SHIPYARD_CROSSED: &str = "This ship came in through customs, so the shipmaster won't buy it. It stays yours.";
pub const SHIPYARD_NOT_PORT: &str = "The shipmaster deals in ships at his own yard.";
pub const SHIPYARD_NO_SAIL: &str = "Turn on Come Sail Away in the mod settings and reload to buy a ship here.";
pub const SHIPYARD_STEAL: &str = "The shipmaster never takes an eye off his yard.";
/// `SHIPYARD_TEXT.bought(name, port)`.
pub fn shipyard_bought(name: &str, port: &str) -> String {
    let port = if port.is_empty() { "this port" } else { port };
    format!("{name} is yours, laid up at {port}. Press Bring here to have it brought to the quay.")
}
/// `SHIPYARD_TEXT.boughtParts(name)`.
pub fn shipyard_bought_parts(name: &str) -> String {
    format!("{name} are in your pack. Use them by the water to launch the ship.")
}
/// `SHIPYARD_TEXT.heavy(name)`.
pub fn shipyard_heavy(name: &str) -> String {
    format!("{name} weigh more than you can carry. Lighten your pack first.")
}
/// `SHIPYARD_TEXT.sold(name, gold)`.
pub fn shipyard_sold(name: &str, gold: f64) -> String {
    format!("The shipmaster buys {name} for {} gold.", en_us(round(gold)))
}
/// `SHIPYARD_TEXT.short(gold)`.
pub fn shipyard_short(gold: f64) -> String {
    format!("The shipmaster asks {} gold. You don't have enough.", en_us(round(gold)))
}
/// `src/scenes/shipyardHost.js` SHIPYARD_PAGES and AT_HAND.
pub const SHIPYARD_PAGES: [&str; 5] = ["ships", "fleet", "yard", "refits", "crew"];
pub const AT_HAND: [&str; 3] = ["here", "sailing", "laidup"];
