//! The traders (src/scenes/vendorHost.js): a home's stall, the board's Vendors tab and the Vendor page's presses. A
//! press goes to the market as an intent; its answer is said in the JS's words. The page's region read and its
//! picker are dfo-net's acts (`acts::act_route`); the stall's window is the Notice Board's (dfo-ui-social).

use dfo_assets::maps::REGION_NAMES;
use dfo_economy::market::gold_text;
use dfo_net::account::account_refusal_text;
use dfo_seats::home::{home_may_enter, HomeDoor};
use serde_json::Value;

use super::{ask, WinOut};
use crate::panels::PanelId;

/// The window the presses name.
pub const SCREEN: &str = "vendor";

pub const UNPORTED: &[(&str, &str)] = &[(
    "vendor",
    "src/systems/tradePack.js:createMarketGoods (good, receive: the pack's take/restore/give, the world's pack)",
)];

/// A trader's row as the market reads it (`/v1/market/vendors`, `/v1/market/vendor-stock`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraderRow {
    pub id: String,
    pub region: i64,
    pub price: f64,
    pub item: Value,
    pub map: f64,
    pub building_key: f64,
    pub owner: Option<String>,
    /// The house's door as the service says it, None for an older service (the row is kept).
    pub home: Option<Value>,
}

/// The waypoint a row set on its trader's house (src/systems/vendorWaypoint.js).
#[derive(Clone, Debug, PartialEq)]
pub struct Waypoint {
    pub map: f64,
    pub building_key: f64,
    pub owner: String,
    pub town: String,
}

/// The stall's window heads (`openHomeVendorWindow`'s `traderOnly`).
#[derive(Clone, Debug, PartialEq)]
pub struct Stall {
    pub vendor: String,
    pub own: bool,
    pub title: String,
    pub sub: String,
}

#[derive(Default)]
pub struct VendorHost {
    pub waypoint: Option<Waypoint>,
    /// The stall open, if one is.
    pub stall: Option<Stall>,
    // pkg-winrows-drive
    /// src/scenes/vendorHost.js `marketHubs`: the hubs as they stand (dfo-realm's createMarketHubs).
    pub hubs: dfo_realm::region::market::MarketHubs,
    /// src/scenes/vendorHost.js `arrivals` (dfo-economy's createMarketArrivals clock), and the page time its timer
    /// fires at.
    pub arrivals: dfo_economy::market_book::Arrivals,
    pub arrivals_due: Option<f64>,
}

/// `vendorRegionHere`: the region the player stands in by its name, any of Tamriel's 0..70, or None.
pub fn region_here(region: &str) -> Option<i64> {
    REGION_NAMES.iter().position(|r| *r == region).map(|i| i as i64)
}

/// `vendorSaid`: the yes line, or the refusal's sentence.
pub fn said(r: &Value, ok: &str) -> String {
    if r.get("ok").and_then(Value::as_bool) == Some(true) {
        return ok.into();
    }
    account_refusal_text(r.get("error").and_then(Value::as_str).unwrap_or("server")).into()
}

/// The door the service said for a row's house (homeLaw.js's fields).
fn door_of(h: &Value) -> HomeDoor {
    let b = |k: &str| h.get(k).and_then(Value::as_bool) == Some(true);
    let s = |k: &str| h.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    HomeDoor {
        hall: b("hall"),
        member: b("member"),
        mine: b("mine"),
        entry: s("entry"),
        owner: s("owner"),
        tenant: h.get("tenant").and_then(Value::as_f64).unwrap_or(f64::NAN),
        guildmate: b("guildmate"),
    }
}

/// `vendorReachable`'s filter: the rows whose house door lets this character in (theirs, public, their party's owner,
/// their guild's, a room they rent); a row with no door said is kept.
pub fn reachable(rows: Vec<TraderRow>, party: &[String], now_s: f64) -> Vec<TraderRow> {
    rows.into_iter()
        .filter(|r| r.home.as_ref().is_none_or(|h| home_may_enter(Some(&door_of(h)), party, now_s)))
        .collect()
}

/// The press's own collect: done, or a piece the sweep collects on its own (`market-gone` is a collect another door
/// made first).
fn collected(r: &Value) -> bool {
    r.get("collected").and_then(Value::as_bool) != Some(false)
}

fn delivered(r: &Value) -> bool {
    r.get("ok").and_then(Value::as_bool) == Some(true)
        && r.pointer("/data/delivery/id").is_some_and(|v| !v.is_null())
        && !collected(r)
}

impl VendorHost {
    // pkg-winrows-drive
    /// src/scenes/vendorHost.js `vendorBuy`: the buy names the hub of the trader's region as the hubs stand now.
    pub fn buy_hubbed(
        &mut self,
        vendor: &str,
        row: &TraderRow,
        region_hubs: Option<&dfo_realm::region::hubs::RegionHubs>,
        seats: Option<&dfo_realm::region::market::SeatsBook>,
        places: Option<&[Value]>,
        generation: Option<f64>,
    ) -> WinOut {
        let hubs = self.hubs.get(region_hubs, seats, places, generation);
        let hub = hubs.get(row.region.to_string()).cloned().map_or_else(String::new, |h| h.to_string());
        let mut out = self.buy(vendor, row);
        if let Some(dfo_intent::Intent::Ui(a)) = out.intents.first_mut() {
            a.args.push(hub);
        }
        out
    }

    /// The buy's answer through the arrivals: a delivery the press did not collect asks a sweep soon
    /// (vendorHost.js `collectedAtPress`).
    pub fn bought_kept(&mut self, r: &Value, name: &str, price: f64) -> String {
        if delivered(r) {
            self.arrivals.soon();
            self.arrivals_due = None;
        }
        Self::bought(r, name, price)
    }

    /// The arrivals' timer, run off the page clock: when it fires and the market is `ready`, a sweep is asked of the
    /// world (marketArrivals.js `tick`).
    // shortcut: the timer is armed on the frame after it is set, a frame late at most; upgrade with a host timer queue.
    pub fn arrivals_frame(&mut self, now_ms: f64, ready: bool) -> WinOut {
        if self.arrivals_due.is_none() {
            self.arrivals_due = self.arrivals.timer.map(|ms| now_ms + ms);
        }
        match self.arrivals_due {
            Some(due) if now_ms >= due => {
                self.arrivals_due = None;
                match self.arrivals.tick(ready) {
                    dfo_economy::market_book::Tick::Sweep => {
                        WinOut { intents: vec![ask(SCREEN, "sweep", &[])], ..Default::default() }
                    }
                    dfo_economy::market_book::Tick::Idle => WinOut::default(),
                }
            }
            _ => WinOut::default(),
        }
    }

    /// The world's answer to a sweep (`{ road, settle, me }`): marketArrivals.js `mine` read off the road, then the
    /// clock set again (`swept`).
    pub fn sweep_answered(&mut self, data: &Value, now_ms: f64) {
        let road = data.get("road").cloned().unwrap_or_default();
        let settle = data.get("settle").cloned().unwrap_or_default();
        let on_road = road.pointer("/state/road").or_else(|| road.get("road")).and_then(Value::as_array);
        let mine = dfo_economy::market_book::mine_on_road(on_road.map_or(&[][..], Vec::as_slice), data.get("me"));
        self.swept(&road, &settle, &mine, now_ms);
    }

    /// A sweep's answer: the clock set again (marketArrivals.js `after`; the pack says what came).
    pub fn swept(&mut self, road: &Value, settle: &Value, mine: &[Value], now_ms: f64) {
        self.arrivals.swept(road, settle, mine, now_ms);
        self.arrivals_due = None;
    }

    /// A trader's piece bought at its stall, off the purse at its own price.
    pub fn buy(&self, vendor: &str, row: &TraderRow) -> WinOut {
        let (region, price) = (row.region.to_string(), row.price.to_string());
        WinOut { intents: vec![ask(SCREEN, "buy", &[vendor, &region, &row.id, &price])], ..Default::default() }
    }

    /// The buy's answer, in the JS's words; `name` the piece's (`vendorNameOf`).
    pub fn bought(r: &Value, name: &str, price: f64) -> String {
        if delivered(r) {
            return format!(
                "Bought {name} for {}. It is on its way to your pack and will reach it on its own.",
                gold_text(price)
            );
        }
        said(r, &format!("Bought {name} for {}.", gold_text(price)))
    }

    /// A piece taken back off my trader: the listing cancelled.
    pub fn take(&self, row: &TraderRow) -> WinOut {
        WinOut { intents: vec![ask(SCREEN, "take", &[&row.id])], ..Default::default() }
    }

    pub fn taken(r: &Value, name: &str) -> String {
        if delivered(r) {
            return format!("{name} is on its way back to your pack and will reach it on its own.");
        }
        said(r, &format!("{name} is back in your pack."))
    }

    /// The Vendor page's Collect: the takings into the account of the region the player stands in.
    pub fn collect(&self, region: Option<i64>) -> WinOut {
        match region {
            None => WinOut {
                says: vec!["You can only collect your takings in a region with a bank.".into()],
                ..Default::default()
            },
            Some(r) => WinOut { intents: vec![ask(SCREEN, "collectGold", &[&r.to_string()])], ..Default::default() },
        }
    }

    pub fn collected_gold(r: &Value, region: i64) -> String {
        let name = usize::try_from(region).ok().and_then(|i| REGION_NAMES.get(i)).copied().unwrap_or("this region");
        said(r, &format!("Your takings are in your account in {name}."))
    }

    /// A piece from the pack put up at my trader, for gold.
    pub fn put(&self, vendor: &str, item: u64, price: f64, region: Option<i64>) -> WinOut {
        let args = [vendor, &item.to_string(), &price.to_string(), &region.unwrap_or(0).to_string()];
        WinOut { intents: vec![ask(SCREEN, "put", &args)], ..Default::default() }
    }

    pub fn put_up(r: &Value, name: &str, price: f64) -> String {
        said(r, &format!("{name} is up for sale at {}.", gold_text(price)))
    }

    /// A row's waypoint set on its trader's house.
    pub fn waypoint_on(&mut self, row: &TraderRow, town: Option<&str>) -> WinOut {
        let town = town.unwrap_or("a town").to_string();
        let owner = row.owner.clone().unwrap_or_default();
        let line = format!(
            "Waypoint set: {}'s house in {town}. A gold coin marks it on your world map.",
            row.owner.as_deref().unwrap_or("a trader")
        );
        self.waypoint = Some(Waypoint { map: row.map, building_key: row.building_key, owner, town });
        WinOut { says: vec![line], ..Default::default() }
    }

    /// A trader pressed in its home: its stall in the Notice Board's window. Nothing where the market is shut.
    pub fn open_home_vendor(&mut self, market_open: bool, vendor: &str, own: bool, owner: &str) -> WinOut {
        if !market_open || vendor.is_empty() {
            return WinOut::default();
        }
        let title = if own {
            "Your trader".to_string()
        } else {
            format!("{}'s trader", if owner.is_empty() { "A" } else { owner })
        };
        let sub = if own {
            "What you have put up for sale here. Visitors buy it at this stall."
        } else {
            "Goods for sale, paid from your purse."
        };
        self.stall = Some(Stall { vendor: vendor.into(), own, title, sub: sub.into() });
        let mut intents = vec![ask(SCREEN, "stock", &[vendor])];
        // vendorHost.js the stall's `settle: () => arrivals.sweep()`: a kept buy's piece collected as the stall opens.
        if self.arrivals.begin() == dfo_economy::market_book::Tick::Sweep {
            intents.push(ask(SCREEN, "sweep", &[]));
        }
        WinOut { intents, opens: vec![PanelId::Notice], ..Default::default() }
    }

    /// The stall's stock read: the waypoint's work is done once its trader is reached.
    pub fn stocked(&mut self, r: &Value) {
        let v = r.pointer("/data/vendor");
        let at = |k| v.and_then(|v| v.get(k)).and_then(Value::as_f64);
        if let (Some(w), Some(map), Some(key)) = (&self.waypoint, at("map"), at("buildingKey")) {
            if w.map == map && w.building_key == key {
                self.waypoint = None;
            }
        }
    }
}

// pkg-winrows-smallports
/// One of the pack's pieces as the List form offers it: its index in the pack, its long name, why it may not go.
#[derive(Clone, Debug, PartialEq)]
pub struct Good {
    pub at: usize,
    pub name: String,
    pub why: Option<String>,
}

// pkg-winrows-smallports
/// src/systems/tradePack.js:createMarketGoods `goods()`: the pack's pieces, those a market piece keeps (`kept`, by
/// provenance) left out, each with why it may not go in the List form's words (dfo-economy goodRefusal /
/// GOOD_REFUSAL_WORDS; a piece the trade's wire will not carry is `shape`; the loaded wagon WAGON_LOADED_MARKET_WORDS).
/// `wire_ok` is the pack's `wire` (dfo-economy whole_lot) on the piece at its whole count, `refusal` packTradeRefusal at
/// an index, `name` itemLongName: the caller's item rules.
pub fn market_goods(
    items: &[dfo_items::Item],
    forms: &dfo_economy::market::StoresForms,
    kept: &dyn Fn(&str) -> bool,
    wire_ok: &dyn Fn(&dfo_items::Item) -> bool,
    refusal: &dyn Fn(usize) -> Option<&'static str>,
    name: &dyn Fn(&dfo_items::Item) -> String,
) -> Vec<Good> {
    use dfo_economy::{market as m, trade_modes as tm};
    let mut out = Vec::new();
    for (at, item) in items.iter().enumerate() {
        if item.0.get("provenance").and_then(Value::as_str).is_some_and(kept) {
            continue;
        }
        let rec = Value::Object(item.0.clone());
        let why = m::good_refusal(forms, &rec).or_else(|| (!wire_ok(item)).then_some("shape"));
        let loaded = why.is_none() && refusal(at) == Some(tm::WAGON_LOADED_TRADE_TEXT);
        let why = match why {
            Some(w) => Some(m::good_refusal_words(w).unwrap_or(w).to_string()),
            None if loaded => Some(tm::WAGON_LOADED_MARKET_WORDS.to_string()),
            None => None,
        };
        out.push(Good { at, name: name(item), why });
    }
    out
}

// pkg-winrows-smallports
/// createMarketGoods `goodName(rec)`: a record named as the pack names it (`item` the record through the wire's
/// clamp), else "a piece".
pub fn good_name(item: Option<&dfo_items::Item>, name: &dyn Fn(&dfo_items::Item) -> String) -> String {
    item.map_or_else(|| "a piece".to_string(), name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // pkg-winrows-drive
    #[test]
    fn a_stall_opened_sweeps_and_the_answer_ends_the_sweep() {
        let mut v = VendorHost::default();
        let out = v.open_home_vendor(true, "v1", false, "");
        assert!(out.intents.contains(&ask(SCREEN, "sweep", &[])));
        assert!(v.arrivals.sweeping);
        v.sweep_answered(&serde_json::json!({ "road": { "ok": true }, "settle": { "ok": true } }), 0.0);
        assert!(!v.arrivals.sweeping);
    }

    #[test]
    fn the_arrivals_clock_asks_a_sweep_when_it_fires() {
        let mut v = VendorHost::default();
        v.arrivals.start();
        assert!(v.arrivals_frame(0.0, true).intents.is_empty(), "armed");
        let due = v.arrivals_due.unwrap();
        assert_eq!(v.arrivals_frame(due, true).intents, vec![ask(SCREEN, "sweep", &[])]);
        v.swept(&json!({}), &json!({}), &[], due);
        assert!(!v.arrivals.sweeping);
    }

    #[test]
    fn a_hubbed_buy_carries_the_hub_slot() {
        let mut v = VendorHost::default();
        let out = v.buy_hubbed("t", &TraderRow::default(), None, None, None, None);
        let dfo_intent::Intent::Ui(a) = &out.intents[0] else { panic!() };
        assert_eq!(a.args.len(), 5);
    }

    #[test]
    fn a_buy_says_its_price_or_that_it_is_on_its_way() {
        let ok = json!({ "ok": true, "data": { "delivery": { "id": "d1" } } });
        assert_eq!(VendorHost::bought(&ok, "a Dagger", 1200.0), "Bought a Dagger for 1,200 gold.");
        let late = json!({ "ok": true, "data": { "delivery": { "id": "d1" } }, "collected": false });
        assert!(VendorHost::bought(&late, "a Dagger", 5.0).contains("on its way to your pack"));
        let no = json!({ "ok": false, "error": "market-good-gone" });
        assert_eq!(VendorHost::bought(&no, "x", 5.0), account_refusal_text("market-good-gone"));
    }

    #[test]
    fn collect_needs_a_bank_and_names_the_region_past_the_bay() {
        let h = VendorHost::default();
        assert!(h.collect(None).says[0].contains("region with a bank"));
        assert_eq!(h.collect(Some(3)).intents, vec![ask(SCREEN, "collectGold", &["3"])]);
        let sk = region_here("Skyrim").expect("Skyrim is a region");
        assert!(sk > 61, "past the Bay");
        assert!(VendorHost::collected_gold(&json!({ "ok": true }), sk).ends_with("in Skyrim."));
    }

    #[test]
    fn the_reachable_traders_are_the_doors_that_open() {
        let row = |home: Option<Value>| TraderRow { home, ..Default::default() };
        let rows = vec![
            row(None),
            row(Some(json!({ "entry": "private", "owner": "Bo" }))),
            row(Some(json!({ "entry": "party", "owner": "Bo" }))),
        ];
        assert_eq!(reachable(rows.clone(), &[], 0.0).len(), 1);
        assert_eq!(reachable(rows, &["bo".into()], 0.0).len(), 2);
    }

    #[test]
    fn the_stall_opens_the_notice_window_and_its_stock_ends_the_waypoint() {
        let mut h = VendorHost::default();
        assert_eq!(h.open_home_vendor(false, "v", true, ""), WinOut::default());
        let out = h.open_home_vendor(true, "v", false, "Bo");
        assert_eq!(out.opens, vec![PanelId::Notice]);
        assert_eq!(h.stall.as_ref().map(|s| s.title.as_str()), Some("Bo's trader"));
        let row = TraderRow { map: 7.0, building_key: 3.0, owner: Some("Bo".into()), ..Default::default() };
        assert!(h.waypoint_on(&row, Some("Wayrest")).says[0].starts_with("Waypoint set: Bo's house in Wayrest."));
        h.stocked(&json!({ "ok": true, "data": { "vendor": { "map": 7, "buildingKey": 3 } } }));
        assert!(h.waypoint.is_none());
    }

    // pkg-winrows-smallports
    #[test]
    fn the_goods_carry_the_js_words() {
        let it = |v: Value| dfo_items::Item(v.as_object().unwrap().clone());
        let items = vec![
            it(json!({ "itemGroup": "Weapons", "templateIndex": 1, "equipSlot": 3, "name": "Sword" })),
            it(json!({ "itemGroup": "Weapons", "templateIndex": 1, "name": "Kept", "provenance": "k1" })),
            it(json!({ "itemGroup": "Weapons", "templateIndex": 1, "name": "Wagon" })),
            it(json!({ "itemGroup": "Weapons", "templateIndex": 1, "name": "Axe" })),
            it(json!({ "itemGroup": "Weapons", "templateIndex": 1, "name": "Odd" })),
        ];
        let name = |i: &dfo_items::Item| i.0["name"].as_str().unwrap_or("").to_string();
        let g = market_goods(
            &items,
            &Default::default(),
            &|p| p == "k1",
            &|i| i.0["name"] != "Odd",
            &|at| (at == 2).then_some(dfo_economy::trade_modes::WAGON_LOADED_TRADE_TEXT),
            &name,
        );
        let whys: Vec<_> = g.iter().map(|g| (g.at, g.why.as_deref())).collect();
        assert_eq!(
            whys,
            vec![
                (0, Some("worn - take it off first")),
                (2, Some("your wagon. Empty it first")),
                (3, None),
                (4, Some("not an item the market knows")),
            ]
        );
        assert_eq!(good_name(None, &name), "a piece");
    }
}
