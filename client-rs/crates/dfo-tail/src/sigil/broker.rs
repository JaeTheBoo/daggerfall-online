//! The Sigil Broker's law (`src/systems/sigil/sigilBroker.js`): the day, the prices, the purse of Deadlands Embers
//! (Sigil Stones), what an offer asks, the record of what a character bought, the owed sales a save carries, the
//! dismantle and the Broker's words. A pack is the JS's item list, as JSON values; a stone is named by its index there.

use dfo_items::js::{max, min, strict_eq, to_number, truthy};
use dfo_items::sigils::set_by_id;
use serde_json::{json, Map, Value};

use crate::js::{js_len, num};

/// `BROKER_DAY_MS`: a day of the shared clock - the stock's life.
pub const BROKER_DAY_MS: f64 = 86_400_000.0;
/// `BROKER_PRICES`: a Rare set piece, a Legendary one, a set weapon, a piece of the Regalia, in Embers.
pub const BROKER_PRICES: [(&str, f64); 4] = [("rare", 4.0), ("legendary", 6.0), ("weapon", 6.0), ("regalia", 12.0)];
/// `BROKER_LEGENDARY_IN`: a Legendary among the four set pieces one time in this many.
pub const BROKER_LEGENDARY_IN: f64 = 4.0;
/// `BROKER_ARMOR_PLACES`: the seven body pieces' templates, then the shield's place (`None`).
pub const BROKER_ARMOR_PLACES: [Option<i64>; 8] =
    [Some(102), Some(103), Some(104), Some(105), Some(106), Some(107), Some(108), None];
/// `BROKER_SHIELDS`.
pub const BROKER_SHIELDS: [i64; 4] = [109, 110, 111, 112];
/// `BROKER_WEAPONS`: every classic blade, blunt and bow.
pub const BROKER_WEAPONS: [i64; 18] =
    [113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130];
/// `SIGIL_STONE_TEMPLATE`: the Deadlands Ember's template.
pub const SIGIL_STONE_TEMPLATE: f64 = 570.0;
/// `OWED_MAX`: the most owed sales a save carries.
pub const OWED_MAX: usize = 8;
/// `BROKER_OWED_VENDOR`, `BROKER_SAVE_VENDOR`: the save's slots.
pub const BROKER_OWED_VENDOR: &str = "SigilBrokerOwed";
pub const BROKER_SAVE_VENDOR: &str = "SigilBroker";
/// `BROKER_OWED_TEXT`: what the Broker says of a sale owed (English; `broker.owed` in the text tables).
pub const BROKER_OWED_TEXT: &str =
    "No answer from the account service. Your embers are held, and the Broker settles the sale on your next visit.";
/// `BROKER_DISMANTLE_SHARE`: the share of a ware's price its dismantle gives back.
pub const BROKER_DISMANTLE_SHARE: f64 = 0.5;
/// `EG_SINK_EMBERS`: a Panoply piece's price.
pub const EG_SINK_EMBERS: f64 = 20.0;
/// `EG_PANOPLY_IDS`: the Panoply's pieces.
pub const EG_PANOPLY_IDS: [&str; 9] = [
    "panoply-warhelm",
    "panoply-right-pauldron",
    "panoply-left-pauldron",
    "panoply-cuirass",
    "panoply-gauntlets",
    "panoply-greaves",
    "panoply-boots",
    "panoply-shield",
    "panoply-saber",
];
/// `INSIGNIA`'s ids and prices (`src/net/insignia.js`).
pub const INSIGNIA_PRICES: [(&str, f64); 7] = [
    ("title:gatebreaker", 30.0),
    ("aura:dagonfire", 50.0),
    ("armory:burningcrown", 75.0),
    ("armory:emberheart", 75.0),
    ("armory:ashbound", 75.0),
    ("armory:cinderstride", 75.0),
    ("armory:breachbrand", 75.0),
];
/// `BROKER_REFUSALS`: the words a refused offer wears.
pub const BROKER_REFUSALS: [(&str, &str); 4] = [
    ("bought", "You bought this one today. You can buy each piece once a day."),
    ("stones", "Not enough Deadlands Embers"),
    ("gone", "No longer in stock"),
    ("heavy", "Too heavy to carry"),
];

/// `brokerDay(nowMs)`: the day of the shared clock's time.
pub fn broker_day(now_ms: f64) -> f64 {
    (now_ms / BROKER_DAY_MS).floor()
}

/// `brokerTurnsIn(nowMs)`: the milliseconds until the stock turns over.
pub fn broker_turns_in(now_ms: f64) -> f64 {
    BROKER_DAY_MS - (((now_ms % BROKER_DAY_MS) + BROKER_DAY_MS) % BROKER_DAY_MS)
}

/// `isSigilStone(item)`.
pub fn is_sigil_stone(it: &Value) -> bool {
    it.get("templateIndex").and_then(Value::as_f64) == Some(SIGIL_STONE_TEMPLATE)
}

/// `isLocked(item)`: the player's own lock.
fn is_locked(it: &Value) -> bool {
    it.get("locked") == Some(&Value::Bool(true))
}

/// `Math.max(1, it.stackCount ?? 1)`: what a record holds.
fn held(it: &Value) -> f64 {
    match it.get("stackCount") {
        None | Some(Value::Null) => 1.0,
        v => max(1.0, to_number(v)),
    }
}

/// `stonesIn(items)`: the indices of the stones' records in a list.
pub fn stones_in(items: &Value) -> Vec<usize> {
    let Some(list) = items.as_array() else { return Vec::new() };
    list.iter().enumerate().filter(|(_, it)| is_sigil_stone(it)).map(|(i, _)| i).collect()
}

/// `spendableStonesIn(items)`, `lockedStonesIn(items)`: the unlocked stones, or the locked ones.
pub fn stones_locked(items: &Value, locked: bool) -> Vec<usize> {
    stones_in(items).into_iter().filter(|&i| is_locked(&items[i]) == locked).collect()
}

/// `stoneCount(items)` over the records `at` names: a stack counts whole.
pub fn stone_count_of(items: &Value, at: &[usize]) -> f64 {
    at.iter().fold(0.0, |n, &i| n + held(&items[i]))
}

/// `stoneCount(items)`.
pub fn stone_count(items: &Value) -> f64 {
    stone_count_of(items, &stones_in(items))
}

/// `stonesToTake(items, price)` over the records `at` names: `(index, count)`, first records first.
pub fn stones_to_take_of(items: &Value, at: &[usize], price: f64) -> Vec<(usize, f64)> {
    let mut take = Vec::new();
    let mut left = price;
    for &i in at {
        if left <= 0.0 {
            break;
        }
        let count = min(left, held(&items[i]));
        take.push((i, count));
        left -= count;
    }
    take
}

/// `stonesToTake(items, price)`.
pub fn stones_to_take(items: &Value, price: f64) -> Vec<(usize, f64)> {
    stones_to_take_of(items, &stones_in(items), price)
}

/// `takeFromPack(items, take)`: a stack the count empties gone, one it draws on at what it keeps.
fn take_from_pack(items: &mut Vec<Value>, take: &[(usize, f64)]) {
    let mut gone = Vec::new();
    for &(i, count) in take {
        let have = held(&items[i]);
        if count >= have {
            gone.push(i);
        } else if let Some(o) = items[i].as_object_mut() {
            o.insert("stackCount".into(), num(have - count));
        }
    }
    gone.sort_unstable();
    for i in gone.into_iter().rev() {
        items.remove(i);
    }
}

/// `spendStones(items, price)`: `price` unlocked stones out of the pack, first records first, all or none.
pub fn spend_stones(items: &mut Value, price: f64) -> bool {
    if !items.is_array() || !(price > 0.0) {
        return false;
    }
    let spendable = stones_locked(items, false);
    if stone_count_of(items, &spendable) < price {
        return false;
    }
    let take = stones_to_take_of(items, &spendable, price);
    if let Some(list) = items.as_array_mut() {
        take_from_pack(list, &take);
    }
    true
}

/// `brokerOfferState(offer, { items, bought, day })`: `{ ok, reason, price, have }` - reason `gone`, `bought`,
/// `stones`, or null. `day` is `None` for no day given.
pub fn broker_offer_state(offer: Option<&Value>, items: &Value, bought: &[String], day: Option<f64>) -> Value {
    let have = num(stone_count(items));
    let out = |ok: bool, reason: Option<&str>, price: Option<&Value>| {
        let mut m = Map::new();
        m.insert("ok".into(), Value::Bool(ok));
        m.insert("reason".into(), reason.map_or(Value::Null, |r| Value::String(r.into())));
        if let Some(p) = price {
            m.insert("price".into(), p.clone());
        }
        m.insert("have".into(), have.clone());
        Value::Object(m)
    };
    let Some(offer) = offer.filter(|o| truthy(Some(o))) else {
        return out(false, Some("gone"), Some(&json!(0)));
    };
    let price = offer.get("price");
    if let Some(d) = day {
        if offer.get("day").and_then(Value::as_f64) != Some(d) || d.is_nan() {
            return out(false, Some("gone"), price);
        }
    }
    let id = offer.get("id");
    if bought.iter().any(|b| strict_eq(id, Some(&Value::String(b.clone())))) {
        return out(false, Some("bought"), price);
    }
    if to_number(Some(&have)) < price.map_or(f64::NAN, |p| to_number(Some(p))) {
        return out(false, Some("stones"), price);
    }
    out(true, None, price)
}

/// `validBrokerRecord(r)`: a whole day and at most 32 offer ids (`day:slot`), deduplicated; or the empty record.
pub fn valid_broker_record(r: Option<&Value>) -> (f64, Vec<String>) {
    let none = (-1.0, Vec::new());
    let Some(r) = r.filter(|r| r.is_object() || r.is_array()) else { return none };
    let day = r.get("day").and_then(Value::as_f64).filter(|d| d.fract() == 0.0 && d.abs() <= 9_007_199_254_740_991.0);
    let ids = r.get("ids").and_then(Value::as_array);
    let (Some(day), Some(ids)) = (day, ids) else { return none };
    if ids.len() > 32 || !ids.iter().all(|x| x.as_str().is_some_and(offer_id_ok)) {
        return none;
    }
    let mut out: Vec<String> = Vec::new();
    for x in ids.iter().filter_map(Value::as_str) {
        if !out.iter().any(|o| o == x) {
            out.push(x.to_string());
        }
    }
    (day, out)
}

/// `/^-?\d+:\d+$/`.
fn offer_id_ok(s: &str) -> bool {
    let s = s.strip_prefix('-').unwrap_or(s);
    let Some((a, b)) = s.split_once(':') else { return false };
    let digits = |x: &str| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit());
    digits(a) && digits(b)
}

/// What a character bought, and the day it bought it (src/systems/sigil/sigilBroker.js's `_bought`, made explicit).
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerBought {
    pub day: f64,
    pub ids: Vec<String>,
}

impl Default for BrokerBought {
    fn default() -> Self {
        BrokerBought { day: -1.0, ids: Vec::new() }
    }
}

impl BrokerBought {
    /// The record a save restores.
    pub fn restore(r: Option<&Value>) -> Self {
        let (day, ids) = valid_broker_record(r);
        BrokerBought { day, ids }
    }

    /// `brokerBought(day)`: the offers bought on `day`, none for any other day.
    pub fn bought(&self, day: f64) -> Vec<String> {
        if self.day == day {
            self.ids.clone()
        } else {
            Vec::new()
        }
    }

    /// `markBrokerBought(offer)`: a new day starts a new record.
    pub fn mark(&mut self, id: &str, day: f64) {
        if self.day != day {
            *self = BrokerBought { day, ids: Vec::new() };
        }
        if !self.ids.iter().any(|x| x == id) {
            self.ids.push(id.to_string());
        }
    }
}

/// `BROKER_RID_RE`: `/^b[a-z0-9]{15,31}$/`.
pub fn broker_rid_ok(s: &str) -> bool {
    let Some(rest) = s.strip_prefix('b') else { return false };
    (15..=31).contains(&rest.len()) && rest.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// `owedPrice(kind, id)`: what an owed sale's embers must be.
fn owed_price(kind: &str, id: &str) -> f64 {
    if kind == "panoply" {
        return if EG_PANOPLY_IDS.contains(&id) { EG_SINK_EMBERS } else { 0.0 };
    }
    INSIGNIA_PRICES.iter().find(|(k, _)| *k == id).map_or(0.0, |(_, p)| *p)
}

fn valid_owed_row(o: &Value) -> bool {
    let s = |k: &str| o.get(k).and_then(Value::as_str);
    let (Some(kind), Some(id)) = (s("kind"), s("id")) else { return false };
    if kind != "insignia" && kind != "panoply" {
        return false;
    }
    let embers = o.get("embers").and_then(Value::as_f64);
    // `o.embers > 0` coerces, but the strict price check after it holds a number alone
    let priced = embers.is_some_and(|e| e > 0.0 && e == owed_price(kind, id));
    priced
        && s("rid").is_some_and(broker_rid_ok)
        && s("account").is_some_and(|a| !a.is_empty() && js_len(a) <= 64)
        && o.is_object()
}

/// `validOwed(r)`: a save's owed list - each row whole and priced as its sale is, one a request id, the last
/// `OWED_MAX`, each `{ kind, id, embers, rid, account }`.
pub fn valid_owed(r: Option<&Value>) -> Vec<Value> {
    let Some(list) = r.and_then(Value::as_array) else { return Vec::new() };
    let mut seen: Vec<&str> = Vec::new();
    let rows: Vec<&Value> = list
        .iter()
        .filter(|o| {
            if !valid_owed_row(o) {
                return false;
            }
            let rid = o["rid"].as_str().unwrap_or_default();
            if seen.contains(&rid) {
                return false;
            }
            seen.push(rid);
            true
        })
        .collect();
    let from = rows.len().saturating_sub(OWED_MAX);
    rows[from..]
        .iter()
        .map(|o| json!({ "kind": o["kind"], "id": o["id"], "embers": o["embers"], "rid": o["rid"], "account": o["account"] }))
        .collect()
}

/// `insigniaUnheard(r)`: an answer the account service may have written all the same - unreached, or failing (5xx).
pub fn insignia_unheard(r: Option<&Value>) -> bool {
    let r = r.filter(|r| r.is_object() || r.is_array());
    let ok = r.and_then(|r| r.get("ok"));
    let error = r.and_then(|r| r.get("error"));
    let status = r.and_then(|r| r.get("status")).and_then(Value::as_f64).filter(|s| s.is_finite());
    !truthy(ok) && error != Some(&Value::String("no-session".into())) && !status.is_some_and(|s| s < 500.0)
}

/// `dismantleStones(item)`: the Embers a bound ware dismantles into - half its price, at least one; 0 for a piece
/// the Broker never sold.
pub fn dismantle_stones(item: Option<&Value>) -> f64 {
    let Some(item) = item else { return 0.0 };
    let paid = item.get("stonesPaid").and_then(Value::as_f64);
    match paid {
        Some(p)
            if item.get("bound") == Some(&Value::Bool(true))
                && p.fract() == 0.0
                && p.abs() <= 9_007_199_254_740_991.0
                && p > 0.0 =>
        {
            (p * BROKER_DISMANTLE_SHARE).floor().max(1.0)
        }
        _ => 0.0,
    }
}

/// `dismantleRefusal(item)`: `not`, `worn`, `locked`, `realm` (a copy the realm locked: `realm_locked` holds its
/// provenances and uids), or none.
pub fn dismantle_refusal(item: &Value, realm_locked: &[String]) -> Option<&'static str> {
    if dismantle_stones(Some(item)) == 0.0 {
        return Some("not");
    }
    if !matches!(item.get("equipSlot"), None | Some(Value::Null)) {
        return Some("worn");
    }
    if is_locked(item) {
        return Some("locked");
    }
    let named = |k: &str| item.get(k).and_then(Value::as_str).is_some_and(|v| realm_locked.iter().any(|r| r == v));
    if !realm_locked.is_empty() && (named("provenance") || named("uid")) {
        return Some("realm");
    }
    None
}

/// `stonesText(n)`: "1 Deadlands Ember", "4 Deadlands Embers".
pub fn stones_text(n: f64) -> String {
    format!("{} Deadlands Ember{}", dfo_items::js::number_to_string(n), if n == 1.0 { "" } else { "s" })
}

/// `wareName(name, item)`: a ware by its name and its set's.
pub fn ware_name(name: &str, item: Option<&Value>) -> String {
    let set = item.and_then(|i| i.get("sigil")).and_then(|s| s.get("set")).and_then(Value::as_str).and_then(set_by_id);
    match set {
        Some(s) => format!("{name} ({})", s.name),
        None => name.to_string(),
    }
}

/// `dismantleAsk(name, n)`: the question, then the warning.
pub fn dismantle_ask(name: &str, n: f64) -> [String; 2] {
    [format!("Dismantle {name}?"), format!("You get {} back. This cannot be undone.", stones_text(n))]
}

/// `DISMANTLE_INSTEAD(n)`.
pub fn dismantle_instead(n: f64) -> String {
    format!("Dismantle it for {} instead?", stones_text(n))
}

/// `DISMANTLE_WORN(name)`.
pub fn dismantle_worn(name: &str) -> String {
    format!("Take off {name} before dismantling it.")
}

/// `DISMANTLED(name, n)`.
pub fn dismantled(name: &str, n: f64) -> String {
    format!("Dismantled: {name}, for {}.", stones_text(n))
}

/// `offerSetName(offer)`: the set an offer belongs to, by name, or "".
pub fn offer_set_name(offer: Option<&Value>) -> String {
    offer
        .and_then(|o| o.get("set"))
        .and_then(Value::as_str)
        .and_then(set_by_id)
        .map_or(String::new(), |s| s.name.clone())
}

/// `BROKER_REFUSALS[reason]`.
pub fn refusal_text(reason: &str) -> Option<&'static str> {
    BROKER_REFUSALS.iter().find(|(k, _)| *k == reason).map(|(_, t)| *t)
}
