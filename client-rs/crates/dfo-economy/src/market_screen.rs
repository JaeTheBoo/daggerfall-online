//! The Market tab's own rules (`src/ui/marketTab.js`): its views and words, the prices and couriers a row shows, what a
//! fill pays, the pager, the orders' names and the query a view reads with. The tab's closures are ported as plain
//! functions over the row and the board's region.

use serde_json::{json, Map, Value};

use crate::js::{ceil, floor, locale_en, max as js_max, min as js_min, round, safe_int};
use crate::market::{
    courier_fee, fill_tax_on, gold_text, market_query_of, market_sorts, marks_text, recipes_named, Recipe, ShownName,
    CRAFTED_FAMILIES, MARKET_PAGED_VIEWS, MARKET_PAGES_MAX, MARKET_SHOWN,
};

/// `src/net/marksLaw.js` MARK_WORTH_GOLD: a Drake's worth in gold.
pub const MARK_WORTH_GOLD: f64 = 10.0;
/// The units a picked row offers first.
pub const PICK_UNITS: f64 = 20.0;
/// The List form's kinds, each `[kind, icon]`.
pub const LIST_KINDS: [(&str, &str); 4] =
    [("item", "own"), ("material", "ore"), ("piece", "station"), ("auction", "gavel")];
/// Why a spoiled dish of your own make does not list.
pub const SPOILED_DISH_WHY: &str = "spoiled. Only fresh dishes you made can be sold";
/// Why a piece changed since its mint does not list.
pub const CHANGED_PIECE_WHY: &str = "changed since you made it. Trade it, or sell it at a counter";
/// Each view's picture.
pub const MARKET_VIEW_ICONS: [(&str, &str); 7] = [
    ("materials", "ore"),
    ("crafted", "station"),
    ("auctions", "gavel"),
    ("goods", "own"),
    ("orders", "list"),
    ("mine", "treasure"),
    ("history", "chart"),
];
/// The views in their parts: what is for sale, where to sell, and the record.
pub const MARKET_VIEW_GROUPS: [(&str, &[&str]); 3] =
    [("Buy", &["materials", "crafted", "auctions", "goods"]), ("Sell", &["orders", "mine"]), ("", &["history"])];
/// The views whose rows are in one currency.
pub const CURRENCY_VIEWS: [&str; 3] = ["materials", "crafted", "history"];
/// The views searched by the pieces' names.
pub const SEARCHED_VIEWS: [&str; 2] = ["crafted", "auctions"];
/// The market's fixed words.
pub const MARKET_WORDS: [(&str, &str); 13] = [
    ("reading", "Reading the market..."),
    ("slow", "The market did not load."),
    ("settled", "Your waiting trades are settled."),
    ("suppliers", "Suppliers: fixed prices, delivered straight into your Stores"),
    ("noMaterials", "Nothing like that is for sale."),
    ("noCrafted", "No crafted pieces like that are for sale."),
    ("noGoods", "Nobody is selling gear from their pack."),
    ("noGoodsKind", "Nothing like that is for sale."),
    ("noOrders", "No buy orders right now."),
    ("noHistory", "Nothing has sold this week."),
    ("noListings", "You have nothing on the market."),
    ("yourListings", "Your listings"),
    ("noStores", "You have no materials to sell."),
];

/// `listKindWord`: the List form's kind in words.
pub fn list_kind_word(kind: &str) -> &'static str {
    match kind {
        "item" => "From your pack",
        "material" => "From the Stores",
        "piece" => "A crafted piece",
        _ => "An auction (Masterworks)",
    }
}

/// `priceText`: "12 silver", "120 gold".
pub fn price_text(n: f64, currency: &str) -> String {
    if currency == "gold" {
        gold_text(n)
    } else {
        marks_text(n)
    }
}

/// `listableUnits`: the Stores units a listing in `currency` may take; `s` the Stores' row (`own`, `bought`, `gold`).
pub fn listable_units(s: Option<&Value>, currency: &str) -> f64 {
    let Some(s) = s.filter(|s| dfo_items::js::truthy(Some(s))) else { return 0.0 };
    let n = |k: &str| crate::js::number_of(s.get(k));
    let other = if currency == "gold" { f64::from(dfo_items::js::to_int32(n("gold"))) } else { n("bought") };
    n("own") + other
}

fn plural(n: f64, one: &str) -> String {
    format!("{} {one}{}", locale_en(n), if n == 1.0 { "" } else { "s" })
}

/// `arrivalText`: "32 minutes", "2 hours", "arrived".
pub fn arrival_text(at_s: f64, now_s: f64) -> String {
    let s = if at_s.is_nan() { 0.0 } else { at_s } - now_s;
    if s <= 0.0 {
        return "arrived".into();
    }
    let m = ceil(s / 60.0);
    if m < 90.0 {
        plural(m, "minute")
    } else {
        plural(round(m / 60.0), "hour")
    }
}

/// The tab's `agoText`: "2 days ago", "3 hours ago", "just now".
pub fn ago_text(at_s: f64, now_s: f64) -> String {
    let at = if at_s.is_nan() { 0.0 } else { at_s };
    let s = js_max(0.0, now_s - at);
    if s >= 86_400.0 {
        format!("{} ago", plural(floor(s / 86_400.0), "day"))
    } else if s >= 3600.0 {
        format!("{} ago", plural(floor(s / 3600.0), "hour"))
    } else {
        "just now".into()
    }
}

/// `sortWord`: an order's name.
pub fn sort_word(k: &str) -> &'static str {
    match k {
        "dear" => "Dearest first",
        "new" => "Newest first",
        "quality" => "Best quality first",
        "ending" => "Ending soonest",
        _ => "Cheapest first",
    }
}

/// A row of a view as the price rules read it: its kind, region, units (and units left of an order), unit price,
/// currency and the road to it (`{ road, seconds }`), if any courier knows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub kind: String,
    pub region: f64,
    pub units: f64,
    pub left: f64,
    pub price: f64,
    pub currency: String,
    pub road: Option<(f64, f64)>,
}

/// `pickOf`: the units a row's pick starts at, and its courier's quote is for.
pub fn pick_of(row: &Row) -> f64 {
    if matches!(row.kind.as_str(), "piece" | "auction" | "item") {
        1.0
    } else {
        js_max(1.0, js_min(row.units, PICK_UNITS))
    }
}

/// `courierOf`: the courier for `units` of a row to the board's region: none at home, a gold row's in gold; `None`
/// with no road.
pub fn courier_of(row: &Row, units: f64, region: f64) -> Option<f64> {
    if row.region == region {
        return Some(0.0);
    }
    let (road, _) = row.road?;
    Some(courier_fee(units, road) * if row.currency == "gold" { MARK_WORTH_GOLD } else { 1.0 })
}

/// `landed`: a unit's price landed here, its courier's share of the pick's; infinite with no road.
pub fn landed(row: &Row, region: f64) -> f64 {
    let n = pick_of(row);
    courier_of(row, n, region).map_or(f64::INFINITY, |c| row.price + c / n)
}

/// `fillPay`: what a fill of `n` units of an order pays this filler: its price less the tax on the order's running
/// total and the courier to the order's region; `None` with no road.
pub fn fill_pay(order: &Row, n: f64, region: f64) -> Option<f64> {
    let c = courier_of(order, n, region)?;
    let before = (order.units - order.left) * order.price;
    Some(n * order.price - fill_tax_on(before, n * order.price, c == 0.0 && n == order.left) - c)
}

/// `roadText`: the courier's words after a row's price ("" at home).
pub fn road_text(row: &Row, region: f64) -> String {
    if row.region == region {
        return String::new();
    }
    let Some((_, seconds)) = row.road else { return " no courier knows the road".into() };
    let n = pick_of(row);
    let c = courier_of(row, n, region).unwrap_or(0.0);
    let cost = if row.currency == "gold" { gold_text(c) } else { crate::js::num_text(c) };
    let units = if matches!(row.kind.as_str(), "piece" | "item") {
        String::new()
    } else {
        format!(" for {}", crate::js::num_text(n))
    };
    format!(" +{cost} courier{units}, {}", arrival_text(seconds, 0.0))
}

/// `pagerNode`'s count: the pages a paged view turns through (`total` the service's count, `page` the page drawn); `None`
/// where no pager is drawn (one page, or a view that is not paged).
pub fn pager_pages(view: &str, total: Option<f64>, page: Option<f64>) -> Option<f64> {
    let total = total.filter(|t| safe_int(*t))?;
    if !MARKET_PAGED_VIEWS.contains(&view) {
        return None;
    }
    let page = page.filter(|p| safe_int(*p)).unwrap_or(0.0);
    let pages = js_max(page + 1.0, js_min(MARKET_PAGES_MAX, ceil(total / MARKET_SHOWN)));
    (pages > 1.0).then_some(pages)
}

/// The pager's words: "Page 2 of 7 · 643 in all".
pub fn pager_text(page: f64, pages: f64, total: f64) -> String {
    format!("Page {} of {} · {} in all", locale_en(page + 1.0), locale_en(pages), locale_en(total))
}

/// `load`'s page an act emptied: the last page that stands, where a paged view's page is past it with no rows.
pub fn page_after_load(view: &str, ok: bool, total: Option<f64>, rows: usize, page: f64) -> Option<f64> {
    let total = total.filter(|t| safe_int(*t))?;
    let last = js_max(0.0, ceil(total / MARKET_SHOWN) - 1.0);
    (ok && MARKET_PAGED_VIEWS.contains(&view) && rows == 0 && page > last).then_some(last)
}

/// The tab's state a view's query reads.
#[derive(Clone, Debug, PartialEq)]
pub struct Sift {
    pub view: String,
    pub family: Option<String>,
    pub tier: Option<f64>,
    pub page: f64,
    pub sort: Option<String>,
    pub find: String,
    pub quality: f64,
}

/// `sifted`: what a paged view asks past its defaults - its page, its order, a search as recipes, the least quality.
pub fn sifted(st: &Sift, recipes: &[Recipe], shown: Option<ShownName<'_>>) -> Map<String, Value> {
    let mut out = Map::new();
    let find = if SEARCHED_VIEWS.contains(&st.view.as_str()) { market_query_of(Some(&st.find)) } else { String::new() };
    let sorts = market_sorts(&st.view);
    let crafted: Vec<&str> = CRAFTED_FAMILIES.iter().map(|(f, _)| *f).collect();
    let families: Option<Vec<&str>> = match &st.family {
        Some(f) if !f.is_empty() => Some(vec![f.as_str()]),
        _ if st.view == "crafted" => Some(crafted),
        _ => None,
    };
    if MARKET_PAGED_VIEWS.contains(&st.view.as_str()) && st.page > 0.0 {
        out.insert("page".into(), json!(st.page));
    }
    if let (Some(sorts), Some(sort)) = (sorts, st.sort.as_deref()) {
        if !sort.is_empty() && sort != sorts[0] {
            out.insert("sort".into(), json!(sort));
        }
    }
    if !find.is_empty() {
        out.insert("recipes".into(), json!(recipes_named(recipes, Some(&find), families.as_deref(), shown)));
    }
    if st.view == "crafted" && st.quality > 0.0 {
        out.insert("quality".into(), json!(st.quality));
    }
    out
}
