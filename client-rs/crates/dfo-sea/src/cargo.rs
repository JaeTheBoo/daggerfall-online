//! The exchange's goods and prices (`src/systems/naval/tradeGoods.js`): the goods a ship's hold carries, how a port
//! stands to each, a good's price on a day, and the exchange's board.
//!
//! The client shows the board and asks for a deal at its price; where the server holds the fleet, the judge holds the
//! price between the day's least and most (`src/systems/yardActs.js`) and answers. The goods' item rows are `dfo-items`' book's
//! own (the book holds every row the client registers, these among them).

use dfo_items::{Item, ItemRules};
use dfo_motor::jsmath;
use serde_json::Value;

use crate::js::{round, to_int32, Mulberry32};

/// The goods' first template index (after the carpenter's stores).
pub const GOODS_TEMPLATE: i64 = 1331;
pub const GOODS_GROUP: &str = "UselessItems2";

/// A good the exchange deals in, or crew (`crew`: no item, no icon).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Good {
    pub id: &'static str,
    pub name: &'static str,
    pub unit: &'static str,
    pub units: &'static str,
    pub base: f64,
    pub kg: f64,
    /// `[archive, record]`; crew's is `[0, 0]` and never drawn.
    pub icon: [u32; 2],
    pub ether: bool,
    pub crew: bool,
}

const fn good(
    id: &'static str,
    name: &'static str,
    unit: &'static str,
    units: &'static str,
    base: f64,
    kg: f64,
    icon: [u32; 2],
) -> Good {
    Good { id, name, unit, units, base, kg, icon, ether: false, crew: false }
}

/// A good of the Eltheric Ocean's, made on its isles alone.
const fn ether(g: Good) -> Good {
    Good { ether: true, ..g }
}

/// The goods, in the exchange's order: the Bay's eight, then the Eltheric Ocean's three.
pub const GOODS: [Good; 11] = [
    good("wine", "Wine", "cask", "casks", 30.0, 10.0, [205, 11]),
    good("grain", "Grain", "sack", "sacks", 12.0, 10.0, [205, 17]),
    good("wool", "Wool", "bale", "bales", 18.0, 10.0, [205, 24]),
    good("iron", "Iron", "pig", "pigs", 24.0, 12.0, [254, 63]),
    good("spice", "Spices", "sack", "sacks", 60.0, 4.0, [205, 18]),
    good("silk", "Silk", "bolt", "bolts", 75.0, 4.0, [205, 21]),
    good("silver", "Silver", "bar", "bars", 90.0, 6.0, [254, 65]),
    good("ivory", "Ivory", "tusk", "tusks", 110.0, 8.0, [254, 70]),
    ether(good("etheramber", "Ether-amber", "lump", "lumps", 240.0, 2.0, [254, 8])),
    ether(good("starglass", "Starglass", "shard", "shards", 320.0, 1.0, [254, 4])),
    ether(good("voidsilk", "Voidsilk", "bolt", "bolts", 280.0, 2.0, [254, 6])),
];
const BAY: [&str; 8] = ["wine", "grain", "wool", "iron", "spice", "silk", "silver", "ivory"];
const ETHER: [&str; 3] = ["etheramber", "starglass", "voidsilk"];

/// `goodById`.
pub fn good_by_id(id: &str) -> Option<&'static Good> {
    GOODS.iter().find(|g| g.id == id)
}

/// `goodTemplate`: a good's template index.
pub fn good_template(id: &str) -> Option<i64> {
    GOODS.iter().position(|g| g.id == id).map(|i| GOODS_TEMPLATE + i as i64)
}

/// `goodOfTemplate`: the good a template index is (an integer in the goods' range), or none.
pub fn good_of_template(t: Option<f64>) -> Option<&'static Good> {
    let t = t?;
    if !(t.is_finite() && t.trunc() == t) || t < GOODS_TEMPLATE as f64 {
        return None;
    }
    GOODS.get((t - GOODS_TEMPLATE as f64) as usize)
}

/// `it?.templateIndex === t`: an unknown good's `null` matches only an item whose index is written `null`.
fn is_good(it: &Item, t: Option<i64>) -> bool {
    match (it.get("templateIndex"), t) {
        (Some(Value::Null), None) => true,
        (Some(v), Some(t)) => v.as_f64() == Some(t as f64),
        _ => false,
    }
}

/// `Math.max(1, it.stackCount | 0)`: a stack's count, at least one.
fn count(it: &Item) -> f64 {
    let n = it.get("stackCount").map_or(0, |v| match v {
        Value::Number(n) => to_int32(n.as_f64().unwrap_or(0.0)),
        Value::Bool(b) => *b as i32,
        // shortcut: a string count reads 0 (JS would parse it), upgrade if a wire ever carries one
        _ => 0,
    });
    n.max(1) as f64
}

/// `mintGood`: `n` of a good as one stack, its name, value and condition minted as `setItemFields` and
/// `mintCondition` mint them. None for an id that is no good (the JS mints a nameless stack of no template).
pub fn mint_good(rules: &ItemRules, id: &str, n: f64) -> Option<Item> {
    let t = good_template(id)?;
    let mut it = Item::new(GOODS_GROUP, t);
    for k in ["material", "flags", "variant", "message"] {
        it.set_num(k, 0.0);
    }
    it.set_num("stackCount", to_int32(n).max(1) as f64);
    if let Some(name) = rules.book.by_index(t as f64).and_then(|r| r.name.clone()) {
        it.set("name", Value::from(name));
    }
    let value = rules.item_value_of(&it);
    it.set_num("value", value);
    rules.mint_condition(&mut it);
    Some(it)
}

/// `goodIn`: how many of a good a list of items holds.
pub fn good_in(items: &[Item], id: &str) -> f64 {
    let t = good_template(id);
    items.iter().filter(|it| is_good(it, t)).fold(0.0, |n, it| n + count(it))
}

/// `takeGood`: `n` of a good taken from the list, last stack first (a spent stack gone). Answers how many.
pub fn take_good(items: &mut Vec<Item>, id: &str, n: f64) -> f64 {
    let t = good_template(id);
    let want = to_int32(n).max(0) as f64;
    let mut left = want;
    let mut i = items.len();
    while i > 0 && left > 0.0 {
        i -= 1;
        if !is_good(&items[i], t) {
            continue;
        }
        let have = count(&items[i]);
        if have > left {
            items[i].set_num("stackCount", have - left);
            left = 0.0;
        } else {
            items.remove(i);
            left -= have;
        }
    }
    want - left
}

/// `goodsWeight`: the weight of the goods in a list of items (kg).
pub fn goods_weight(items: &[Item]) -> f64 {
    items.iter().fold(0.0, |kg, it| match good_of_template(it.template_index()) {
        Some(g) => kg + g.kg * count(it),
        None => kg,
    })
}

/// A man at the exchange: half what the shipwright asks to find one.
pub const CREW_BASE: f64 = 15.0;
/// Crew, the exchange's row that is no item.
pub const CREW: Good = Good {
    id: "crew",
    name: "Crew",
    unit: "man",
    units: "men",
    base: CREW_BASE,
    kg: 0.0,
    icon: [0, 0],
    ether: false,
    crew: true,
};

pub const MADE_K: f64 = 0.6;
pub const WANT_K: f64 = 1.55;
pub const PRICE_DRIFT: f64 = 0.12;
pub const SPREAD: f64 = 0.08;
/// The most of SPREAD a captain's dealing closes.
pub const TRADE_MOST: f64 = 0.75;
pub const EXOTIC_K: f64 = 1.4;

/// `CROWN_TRADE`: what each crown's ports make and want.
pub fn crown_trade(crown: &str) -> Option<(&'static [&'static str], &'static [&'static str])> {
    match crown {
        "Daggerfall" => Some((&["grain", "iron", "wool"], &["wine", "spice", "silk"])),
        "Wayrest" => Some((&["wine", "silver"], &["iron", "ivory", "grain"])),
        "Sentinel" => Some((&["spice", "silk", "ivory"], &["wool", "iron", "silver"])),
        _ => None,
    }
}

/// How a port stands to a good.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stand {
    Makes,
    Wants,
    Neither,
}

impl Stand {
    pub fn as_str(self) -> &'static str {
        match self {
            Stand::Makes => "makes",
            Stand::Wants => "wants",
            Stand::Neither => "neither",
        }
    }
    /// `DAY_STOCK`: a day's dealing in one good, `(sell, buy)`.
    pub fn day_stock(self) -> (f64, f64) {
        match self {
            Stand::Makes => (30.0, 4.0),
            Stand::Wants => (2.0, 30.0),
            Stand::Neither => (10.0, 12.0),
        }
    }
}

/// A port as the exchange reads it: its key, its crown, and whether it is an Eltheric isle's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Port {
    pub key: String,
    pub crown: Option<String>,
    pub ether: bool,
}

/// `hashKey` (`src/net/wire.js`): FNV-1a over a string's UTF-16 code units.
pub fn hash_key(s: &str) -> u32 {
    s.encode_utf16().fold(0x811c9dc5u32, |h, c| (h ^ c as u32).wrapping_mul(0x01000193))
}

fn draw(port: &Port, salt: &str) -> f64 {
    Mulberry32::new(hash_key(&format!("{}:{salt}", port.key))).next_f64()
}

/// `crewStandOf`: a third of the Bay's ports each way off its key; every isle of the Veil short of men.
pub fn crew_stand_of(port: &Port) -> Stand {
    if port.ether {
        return Stand::Wants;
    }
    match (draw(port, "crew") * 3.0).floor() as u32 % 3 {
        0 => Stand::Makes,
        1 => Stand::Wants,
        _ => Stand::Neither,
    }
}

/// `isleGood`: the good of the Bay an Eltheric isle's freeport makes.
pub fn isle_good(port: &Port) -> &'static str {
    BAY[(draw(port, "isle") * 8.0).floor() as usize % 8]
}

/// `portTrade`: what a port makes and wants.
pub fn port_trade(port: &Port) -> (Vec<&'static str>, Vec<&'static str>) {
    if port.ether {
        let own = isle_good(port);
        let mut makes = ETHER.to_vec();
        makes.push(own);
        return (makes, BAY.iter().copied().filter(|g| *g != own).collect());
    }
    let (m, w) = port.crown.as_deref().and_then(crown_trade).unwrap_or((&[], &[]));
    let (mut makes, mut wants) = (m.to_vec(), w.to_vec());
    let free: Vec<&str> = BAY.iter().copied().filter(|g| !makes.contains(g) && !wants.contains(g)).collect();
    let h = hash_key(&format!("{}:trade", port.key));
    if !free.is_empty() {
        let pick = free[(h >> 1) as usize % free.len()];
        if h & 1 == 1 {
            makes.push(pick)
        } else {
            wants.push(pick)
        }
    }
    (makes, wants)
}

/// `standOf`: the Eltheric goods wanted in every port of the Bay; crew as `crewStandOf`.
pub fn stand_of(port: &Port, id: &str) -> Stand {
    if id == CREW.id {
        return crew_stand_of(port);
    }
    let Some(g) = good_by_id(id) else {
        return Stand::Neither;
    };
    let (makes, wants) = port_trade(port);
    if makes.contains(&id) {
        Stand::Makes
    } else if wants.contains(&id) || (g.ether && !port.ether) {
        Stand::Wants
    } else {
        Stand::Neither
    }
}

/// `priceOf`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Price {
    pub id: &'static str,
    pub stand: Stand,
    pub mid: f64,
    pub sell: f64,
    pub buy: f64,
}

/// `priceOf`: a good's price at a port on a day - none for an id that is no good or crew.
pub fn price_of(port: &Port, id: &str, day: f64) -> Option<Price> {
    let g = if id == CREW.id { &CREW } else { good_by_id(id)? };
    let stand = stand_of(port, id);
    let exotic = !g.crew && g.ether != port.ether;
    let mood = match stand {
        Stand::Makes => MADE_K,
        Stand::Wants if exotic => EXOTIC_K,
        Stand::Wants => WANT_K,
        Stand::Neither => 1.0,
    };
    let d = to_int32(day).wrapping_add(1).wrapping_mul(0x85ebca6bu32 as i32) as u32;
    let mut r = Mulberry32::new(hash_key(&format!("{}:{id}", port.key)) ^ d);
    let mid = g.base * mood * (1.0 - PRICE_DRIFT + 2.0 * PRICE_DRIFT * r.next_f64());
    Some(Price {
        id: g.id,
        stand,
        mid,
        sell: jsmath::max(1.0, round(mid * (1.0 + SPREAD))),
        buy: jsmath::max(1.0, round(mid * (1.0 - SPREAD))),
    })
}

/// The port town's factors on the exchange: `ask` on what it sells, `pay` on what it pays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Town {
    pub ask: f64,
    pub pay: f64,
}

/// One row of the exchange's board.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: &'static str,
    pub name: &'static str,
    pub unit: &'static str,
    pub units: &'static str,
    pub kg: f64,
    pub stand: Stand,
    pub sell: f64,
    pub buy: f64,
    pub exotic: bool,
    pub sells: f64,
    pub buys: f64,
}

/// `dealt.bought?.[id] | 0`: a count of the day's dealing, as a JSON value holds it.
fn dealt_n(dealt: &Value, side: &str, id: &str) -> f64 {
    match dealt.get(side).and_then(|s| s.get(id)) {
        Some(Value::Number(n)) => to_int32(n.as_f64().unwrap_or(0.0)) as f64,
        Some(Value::Bool(b)) => *b as i32 as f64,
        _ => 0.0,
    }
}

/// `exchangeOf`: the board at a port on a day. `dealt` the captain's dealing here today (`{ bought, sold }`), `edge`
/// the share of SPREAD the captain's dealing closes, `town` the port town's factors (none offline), `crew` crew's row
/// first.
pub fn exchange_of(port: &Port, day: f64, dealt: &Value, edge: f64, town: Option<Town>, crew: bool) -> Vec<Row> {
    let edge = if edge.is_nan() { 0.0 } else { edge };
    let k = SPREAD * (1.0 - jsmath::max(0.0, jsmath::min(TRADE_MOST, edge)));
    let ask = town.filter(|t| t.ask.is_finite() && t.ask > 0.0).map_or(1.0, |t| t.ask);
    let pay = town.filter(|t| t.pay.is_finite() && t.pay > 0.0).map_or(1.0, |t| jsmath::min(ask, t.pay));
    let crew_row = crew.then_some(&CREW);
    let mut rows = Vec::new();
    for g in crew_row.into_iter().chain(GOODS.iter()) {
        let stand = stand_of(port, g.id);
        let other = !g.crew && g.ether != port.ether;
        if other && stand == Stand::Neither {
            continue;
        }
        let Some(p) = price_of(port, g.id, day) else { continue };
        let (stock_sell, stock_buy) = stand.day_stock();
        let exotic = other && stand != Stand::Makes;
        // never buying at what it sells: the two prices of a cheap good at the tree's most must not round to one
        let sell = jsmath::max(2.0, round(p.mid * (1.0 + k) * ask));
        rows.push(Row {
            id: g.id,
            name: g.name,
            unit: g.unit,
            units: g.units,
            kg: g.kg,
            stand,
            sell,
            buy: jsmath::max(1.0, jsmath::min(sell - 1.0, round(p.mid * (1.0 - k) * pay))),
            exotic,
            sells: if exotic { 0.0 } else { jsmath::max(0.0, stock_sell - dealt_n(dealt, "bought", g.id)) },
            buys: jsmath::max(0.0, stock_buy - dealt_n(dealt, "sold", g.id)),
        });
    }
    rows
}
