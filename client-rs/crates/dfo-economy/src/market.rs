//! The market's law as both ends read it (`src/net/marketLaw.js`): what a listing, a sale, a courier, a buy order and
//! an auction are, and every bound. The account service decides each act; the client reads this law to show prices,
//! fees and the courier's road before it asks, and to say why a piece may not list.
//!
//! The recipes, the Stores' material registry and the witnesses' rows belong to the professions' and the world's
//! rules; the functions here that read them take them as arguments ([`Recipe`], [`StoresForms`], [`WitnessRow`]).

use std::collections::HashSet;

use serde_json::Value;

use crate::js::{ceil, floor, hypot2, js_slice, locale_en, num_text, number_of, round, safe_int};

/// A listing stands this long (72 hours).
pub const MARKET_LISTING_S: f64 = 72.0 * 3600.0;
/// A buy order stands this long (7 days).
pub const MARKET_ORDER_S: f64 = 7.0 * 86_400.0;
/// Live listings an account may hold.
pub const MARKET_LISTINGS_MAX: f64 = 30.0;
/// Live buy orders an account may hold.
pub const MARKET_ORDERS_MAX: f64 = 20.0;
/// `src/net/marksLaw.js` MARKS_MAX: what one balance holds.
pub const MARKS_MAX: f64 = 10_000_000.0;
/// `src/net/professionLaw.js` STORES_MAX: what one Stores holds of a material.
pub const STORES_MAX: f64 = 5000.0;
/// A listing's or an order's whole worth, at most.
pub const MARKET_WORTH_MAX: f64 = MARKS_MAX;
/// A listing's or an order's units, at most.
pub const MARKET_UNITS_MAX: f64 = STORES_MAX;
/// A price, at most (a material's a unit, a piece's whole).
pub const MARKET_PRICE_MAX: f64 = 1_000_000.0;
/// Postings an account may make an hour.
pub const MARKET_POSTS_MAX: f64 = 60.0;
/// Every other market act an account may make an hour.
pub const MARKET_OPS_MAX: f64 = 120.0;
/// The window both rates count in, in seconds.
pub const MARKET_WINDOW_S: f64 = 3600.0;
/// The sales tax, in hundredths, burnt from the seller's proceeds.
pub const MARKET_TAX_PCT: f64 = 5.0;
/// The Tithe's default, in hundredths: nought where no seat holds the board.
pub const MARKET_TITHE_PCT: f64 = 0.0;
/// Rows a view shows.
pub const MARKET_SHOWN: f64 = 100.0;
/// The History's materials shown.
pub const MARKET_HISTORY_SHOWN: f64 = 30.0;
/// "Your trades" shown.
pub const MARKET_TRADES_SHOWN: f64 = 20.0;
/// The weekly report's medians.
pub const MARKET_REPORT_MEDIANS: f64 = 20.0;
/// The History's span in days.
pub const MARKET_MEDIAN_DAYS: f64 = 7.0;
/// How long sales and prices are kept, in days.
pub const MARKET_KEEP_DAYS: f64 = 90.0;
/// A piece's wear when whole, in thousandths.
pub const WEAR_WHOLE: f64 = 1000.0;
/// The pages a view turns through, at most.
pub const MARKET_PAGES_MAX: f64 = 500.0;
/// A search of the pieces, at most this many UTF-16 units.
pub const MARKET_QUERY_MAX: usize = 40;
/// A piece's record on a listing, at most this many JSON characters.
pub const GOOD_RECORD_MAX: usize = 2048;
/// The crafted pieces a tab names in its "My listings" read, at most.
pub const MARKET_HELD_MAX: f64 = 64.0;
/// DFU's arrow template: a quiver's stack, never a board's.
pub const GOOD_ARROW_TEMPLATE: i64 = 131;
/// The most gold a character's sales hold for it uncollected.
pub const MARKET_GOLD_HELD_MAX: f64 = 10.0 * MARKS_MAX;
/// `src/net/recipeLaw.js` MASTERWORK: the best quality.
pub const MASTERWORK: f64 = 4.0;

/// An auction stands this long (24 hours).
pub const AUCTION_S: f64 = 24.0 * 3600.0;
/// The least raise over the standing bid, in hundredths.
pub const AUCTION_RAISE_PCT: f64 = 5.0;
/// A bid this near the end moves the end on.
pub const AUCTION_LATE_S: f64 = 120.0;
/// How far a late bid moves the end.
pub const AUCTION_ADD_S: f64 = 120.0;
/// A bid, at most.
pub const AUCTION_BID_MAX: f64 = MARKS_MAX;
/// How long past its end a won auction waits for its seller's cap.
pub const AUCTION_GRACE_S: f64 = 7.0 * 86_400.0;

/// The courier: a load of `load` units a trip, `pixels_a_mark` pixels of road a Mark, at least `least` Marks; its time
/// `base_s` plus a minute every `pixels_a_minute` pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Courier {
    pub load: f64,
    pub pixels_a_mark: f64,
    pub least: f64,
    pub base_s: f64,
    pub pixels_a_minute: f64,
}
/// `COURIER`.
pub const COURIER: Courier =
    Courier { load: 20.0, pixels_a_mark: 25.0, least: 2.0, base_s: 900.0, pixels_a_minute: 10.0 };

/// The Market tab's views, in its row's order: `[key, label]`.
pub const MARKET_VIEWS: [(&str, &str); 7] = [
    ("materials", "Materials"),
    ("crafted", "Crafted"),
    ("auctions", "Auctions"),
    ("goods", "Goods"),
    ("mine", "My listings"),
    ("orders", "Orders"),
    ("history", "History"),
];
/// The crafted families that list.
pub const CRAFTED_FAMILIES: [(&str, &str); 13] = [
    ("weapons", "Weapons"),
    ("armour", "Armour"),
    ("staves", "Staves"),
    ("bows", "Bows"),
    ("tools", "Tools"),
    ("kits", "Repair Kits"),
    ("furniture", "Furniture"),
    ("leather", "Leather Armor"),
    ("clothing", "Clothing"),
    ("furnishings", "Furnishings"),
    ("stonework", "Stonework"),
    ("dishes", "Dishes"),
    ("jewellery", "Jewellery"),
];
/// The Materials view's families: the Stores' own (`src/net/professionLaw.js` MATERIAL_FAMILIES).
pub const MARKET_FAMILIES: [(&str, &str); 10] = [
    ("metals", "Ores and Metals"),
    ("wood", "Wood"),
    ("herbs", "Herbs"),
    ("hides", "Hides and Cloth"),
    ("food", "Food"),
    ("stone", "Stone"),
    ("gems", "Gems"),
    ("essences", "Essences"),
    ("spoils", "Spoils of War"),
    ("siege", "Siege Works"),
];
/// The views read a page at a time.
pub const MARKET_PAGED_VIEWS: [&str; 4] = ["crafted", "goods", "auctions", "orders"];
/// The two currencies a listing may name, the Drakes first.
pub const MARKET_CURRENCIES: [&str; 2] = ["marks", "gold"];
/// The Stores' three origins.
pub const STORE_ORIGINS: [&str; 3] = ["own", "bought", "gold"];
/// The materials nothing yields yet (none today).
pub const UNYIELDED: [&str; 0] = [];
/// The Goods view's families, by DFU's item groups.
pub const GOODS_FAMILIES: [(&str, &str); 5] = [
    ("weapons", "Weapons"),
    ("armour", "Armour"),
    ("clothing", "Clothing"),
    ("jewellery", "Jewelry and gems"),
    ("other", "Everything else"),
];
/// The group-to-family table of the Goods view.
pub const GOOD_GROUP_FAMILIES: [(&str, &str); 6] = [
    ("Weapons", "weapons"),
    ("Armor", "armour"),
    ("MensClothing", "clothing"),
    ("WomensClothing", "clothing"),
    ("Jewellery", "jewellery"),
    ("Gems", "jewellery"),
];

/// The orders a view of pieces is read in, its own first; `None` for a view with none.
pub fn market_sorts(view: &str) -> Option<&'static [&'static str]> {
    match view {
        "crafted" => Some(&["cheap", "dear", "new", "quality"]),
        "goods" => Some(&["cheap", "dear", "new"]),
        "auctions" => Some(&["ending", "cheap", "dear", "new"]),
        _ => None,
    }
}

/// `marketPageOf`: a page as the service reads it, its first for anything but a whole number in range.
pub fn market_page_of(n: f64) -> f64 {
    if safe_int(n) && (0.0..MARKET_PAGES_MAX).contains(&n) {
        n
    } else {
        0.0
    }
}

/// `marketSortOf`: a view's order, its first for anything it does not offer; `None` for a view with none.
pub fn market_sort_of(view: &str, sort: Option<&str>) -> Option<&'static str> {
    let sorts = market_sorts(view)?;
    Some(sorts.iter().find(|s| Some(**s) == sort).copied().unwrap_or(sorts[0]))
}

pub use dfo_items::js::{is_js_space, trim as js_trim};

/// `marketQueryOf`: a search trimmed, lower-cased, at most MARKET_QUERY_MAX; `""` for none.
pub fn market_query_of(q: Option<&str>) -> String {
    match q {
        Some(q) => js_slice(&js_trim(q).to_lowercase(), MARKET_QUERY_MAX),
        None => String::new(),
    }
}

/// `searchWords`: a search's words.
pub fn search_words(q: Option<&str>) -> Vec<String> {
    market_query_of(q).split(is_js_space).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

/// The text with its spaces, hyphens and apostrophes taken out.
fn tight(s: &str) -> String {
    s.chars().filter(|c| !(is_js_space(*c) || *c == '-' || *c == '\'' || *c == '’')).collect()
}

/// `wordsIn`: whether every word stands in `text`, or in it read without its spaces, hyphens and apostrophes.
pub fn words_in(words: &[String], text: &str) -> bool {
    let hay = text.to_lowercase();
    let close = tight(&hay);
    words.iter().all(|w| hay.contains(w.as_str()) || close.contains(tight(w).as_str()))
}

/// `marketQualityOf`: the least quality a Crafted read asks, 0 (any) for anything else.
pub fn market_quality_of(n: f64) -> f64 {
    if safe_int(n) && n > 0.0 && n <= MASTERWORK {
        n
    } else {
        0.0
    }
}

/// A recipe as the market reads it (`src/net/recipeLaw.js` RECIPES): its id, its name, its family and its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub id: String,
    pub name: String,
    pub family: String,
    pub kind: String,
}

impl Recipe {
    /// `src/net/recipeLaw.js` takesQuality: every piece but a kit, arrows, a siege work or a dish takes a quality.
    pub fn takes_quality(&self) -> bool {
        !matches!(self.kind.as_str(), "kit" | "arrows" | "siege" | "dish")
    }
}

/// The name a recipe's piece wears on the board's rows (`recipeShownName`), or `None`.
pub type ShownName<'a> = &'a dyn Fn(&Recipe) -> Option<String>;

/// `recipesNamed`: the ids of the recipes of `families` (None: every family) whose name, or the name their piece wears
/// (`shown`), holds every word of the search.
pub fn recipes_named(
    recipes: &[Recipe],
    query: Option<&str>,
    families: Option<&[&str]>,
    shown: Option<ShownName<'_>>,
) -> Vec<String> {
    let words = search_words(query);
    recipes
        .iter()
        .filter(|r| families.is_none_or(|f| f.contains(&r.family.as_str())))
        .filter(|r| match shown {
            Some(s) => words_in(&words, &format!("{} {}", r.name, s(r).unwrap_or_default())),
            None => words_in(&words, &r.name),
        })
        .map(|r| r.id.clone())
        .collect()
}

/// `marketRecipesOf`: a search's recipes as the service reads them, known ids each once; `None` for no list.
pub fn market_recipes_of(recipes: &[Recipe], list: Option<&[Value]>) -> Option<Vec<String>> {
    let list = list?;
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for v in list.iter().take(2 * recipes.len()) {
        if let Some(id) = v.as_str() {
            if recipes.iter().any(|r| r.id == id) && seen.insert(id.to_string()) {
                out.push(id.to_string());
            }
        }
    }
    Some(out)
}

fn id_chars(s: &str, lo: usize, hi: usize) -> bool {
    (lo..=hi).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `MARKET_RID_RE`: a request id, 8-40 of `[A-Za-z0-9_-]`.
pub fn market_rid_ok(s: &str) -> bool {
    id_chars(s, 8, 40)
}

/// `MARKET_ID_RE`: a listing's or an order's id, 4-40 of `[A-Za-z0-9_-]`.
pub fn market_id_ok(s: &str) -> bool {
    id_chars(s, 4, 40)
}

/// `unitsOk`: a whole number of units, 1 up to `max` (MARKET_UNITS_MAX by default).
pub fn units_ok(n: f64, max: f64) -> bool {
    safe_int(n) && n >= 1.0 && n <= max
}

/// `priceOk`: a price in Marks, 1 to 1,000,000.
pub fn price_ok(n: f64) -> bool {
    safe_int(n) && (1.0..=MARKET_PRICE_MAX).contains(&n)
}

/// `wearOk`: a piece's wear, 1 to 1,000 thousandths.
pub fn wear_ok(n: f64) -> bool {
    safe_int(n) && (1.0..=WEAR_WHOLE).contains(&n)
}

/// `provenanceOk` (`src/net/recipeLaw.js` PROVENANCE_RE): sixteen lower-case hex digits.
pub fn provenance_ok(p: &str) -> bool {
    p.len() == 16 && p.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `listingFee`: 1% of the listing's worth, rounded up, at least 1 Mark.
pub fn listing_fee(worth: f64) -> f64 {
    crate::js::max(1.0, ceil(worth / 100.0))
}

/// `saleTax`: 5% of a sale, rounded down.
pub fn sale_tax(total: f64) -> f64 {
    floor((total * MARKET_TAX_PCT) / 100.0)
}

/// `saleTaxOn`: the tax on a sale of `total` out of a listing that has sold `before`.
pub fn sale_tax_on(before: f64, total: f64) -> f64 {
    sale_tax(before + total) - sale_tax(before)
}

/// `fillTaxOn`: saleTaxOn's, except an order's last units pay their filler at least a Mark.
pub fn fill_tax_on(before: f64, total: f64, last: bool) -> f64 {
    let t = sale_tax_on(before, total);
    if last && total >= 1.0 && total - t < 1.0 {
        total - 1.0
    } else {
        t
    }
}

/// `saleTithe`: the Tithe on a sale at `pct` hundredths, rounded down; a negative rate or total none.
pub fn sale_tithe(total: f64, pct: f64) -> f64 {
    floor((crate::js::max(0.0, total) * crate::js::max(0.0, pct)) / 100.0)
}

/// `saleTitheOn`: the Tithe on a sale of `total` out of a listing that has sold `before`.
pub fn sale_tithe_on(before: f64, total: f64, pct: f64) -> f64 {
    sale_tithe(before + total, pct) - sale_tithe(before, pct)
}

/// `sellerGets`: the price less the tax and the Tithe.
pub fn seller_gets(total: f64, tithe_pct: f64) -> f64 {
    total - sale_tax(total) - sale_tithe(total, tithe_pct)
}

/// `currencyOk`.
pub fn currency_ok(c: &str) -> bool {
    MARKET_CURRENCIES.contains(&c)
}

/// `listableOrigins`: the Stores origins a listing of `currency` may take units of.
pub fn listable_origins(currency: &str) -> [&'static str; 2] {
    if currency == "gold" {
        ["own", "gold"]
    } else {
        ["own", "bought"]
    }
}

/// A gold sale's lines (`goldSaleOf`): the tax, the listing fee, the Tithe (at the default rate) and what is held
/// for the seller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoldSale {
    pub tax: f64,
    pub fee: f64,
    pub tithe: f64,
    pub gets: f64,
}

/// `goldSaleOf`.
pub fn gold_sale_of(before: f64, total: f64) -> GoldSale {
    let tax = sale_tax_on(before, total);
    let fee = listing_fee(total);
    let tithe = sale_tithe_on(before, total, MARKET_TITHE_PCT);
    GoldSale { tax, fee, tithe, gets: crate::js::max(0.0, total - tax - fee - tithe) }
}

/// `goldText`: "1,234 gold".
pub fn gold_text(n: f64) -> String {
    format!("{} gold", locale_en(n))
}

/// `src/net/marksLaw.js` marksText: "1,234 silver".
pub fn marks_text(n: f64) -> String {
    format!("{} silver", locale_en(n))
}

/// `src/net/wire.js` WORLD_PIXEL_BOUND: one axis of the world's grid is under this, either side of nought.
pub const WORLD_PIXEL_BOUND: f64 = 8192.0;

/// `src/net/nodeLaw.js` pixelOk: a pixel of the world's grid (the Bay's and past it).
pub fn pixel_ok(x: f64, y: f64) -> bool {
    safe_int(x) && safe_int(y) && x.abs() < WORLD_PIXEL_BOUND && y.abs() < WORLD_PIXEL_BOUND
}

/// `hubReport`: a hub pixel as a witness writes it, "x,y".
pub fn hub_report(x: f64, y: f64) -> String {
    format!("{},{}", num_text(x), num_text(y))
}

/// `parseHubReport`: "x,y" of up to four digits each, on the world's grid; `None` for anything else.
pub fn parse_hub_report(s: &str) -> Option<(f64, f64)> {
    let (a, b) = s.split_once(',')?;
    let part = |p: &str| {
        let d = p.strip_prefix('-').unwrap_or(p);
        ((1..=4).contains(&d.len()) && d.bytes().all(|c| c.is_ascii_digit())).then(|| p.parse::<f64>().ok()).flatten()
    };
    // Rust parses "-0" as -0, as `Number` does
    let (x, y) = (part(a)?, part(b)?);
    pixel_ok(x, y).then_some((x, y))
}

/// A witness's report on a fact (`world_witness`'s row): who, what, when.
#[derive(Clone, Debug, PartialEq)]
pub struct WitnessRow {
    pub account: String,
    pub report: String,
    pub at: f64,
}

/// `src/net/nodeLaw.js` WITNESS.confirm: the accounts that confirm an answer.
pub const WITNESS_CONFIRM: usize = 3;

/// A hub's pixel as the witnesses say it is (`hubPixel`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HubPixel {
    pub x: f64,
    pub y: f64,
    pub confirmed: bool,
}

/// `src/net/nodeLaw.js` witnessedFact over hub reports: the confirmed report, else the one most accounts give; `None` with no
/// readable report. A dispute after the confirmation is not read: `factConfirmed` holds a disputed fact confirmed.
fn witnessed_hub(rows: &[WitnessRow]) -> Option<((f64, f64), bool)> {
    let mut sorted: Vec<&WitnessRow> = rows.iter().filter(|r| parse_hub_report(&r.report).is_some()).collect();
    dfo_js::sort_by(&mut sorted, |a, b| {
        ({
            let d = a.at - b.at;
            if d < 0.0 {
                std::cmp::Ordering::Less
            } else if d > 0.0 {
                std::cmp::Ordering::Greater
            } else {
                js_cmp(&a.account, &b.account)
            }
        }) as i8 as f64
    });
    if sorted.is_empty() {
        return None;
    }
    let mut by_report: Vec<(&str, HashSet<&str>)> = Vec::new();
    let mut confirmed: Option<&str> = None;
    for r in &sorted {
        let i = by_report.iter().position(|(rep, _)| *rep == r.report).unwrap_or_else(|| {
            by_report.push((r.report.as_str(), HashSet::new()));
            by_report.len() - 1
        });
        by_report[i].1.insert(r.account.as_str());
        if by_report[i].1.len() >= WITNESS_CONFIRM {
            confirmed = Some(r.report.as_str());
            break;
        }
    }
    if let Some(c) = confirmed {
        return parse_hub_report(c).map(|p| (p, true));
    }
    let mut best: Option<&str> = None;
    let mut best_n = 0;
    for (rep, seen) in &by_report {
        if seen.len() > best_n {
            best = Some(rep);
            best_n = seen.len();
        }
    }
    best.and_then(parse_hub_report).map(|p| (p, false))
}

/// JS `<` on two strings: by UTF-16 code units.
fn js_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// `hubPixel`: the confirmed answer, else the answer most give, else the asking client's own (unconfirmed); `None`
/// with neither.
pub fn hub_pixel(rows: &[WitnessRow], own: Option<(f64, f64)>) -> Option<HubPixel> {
    if let Some(((x, y), confirmed)) = witnessed_hub(rows) {
        return Some(HubPixel { x, y, confirmed });
    }
    own.filter(|&(x, y)| pixel_ok(x, y)).map(|(x, y)| HubPixel { x, y, confirmed: false })
}

/// `roadPixels`: the road between two hubs in whole map pixels (the straight line, rounded).
pub fn road_pixels(a: (f64, f64), b: (f64, f64)) -> f64 {
    round(hypot2(a.0 - b.0, a.1 - b.1))
}

/// `courierFee`: ceil(ceil(units / 20) x (1 + pixels / 25)) Marks, at least 2.
pub fn courier_fee(units: f64, pixels: f64) -> f64 {
    let loads = ceil(units / COURIER.load);
    crate::js::max(COURIER.least, ceil((loads * (COURIER.pixels_a_mark + pixels)) / COURIER.pixels_a_mark))
}

/// `courierSeconds`: 15 minutes and a minute for every 10 pixels begun.
pub fn courier_seconds(pixels: f64) -> f64 {
    COURIER.base_s + 60.0 * ceil(pixels / COURIER.pixels_a_minute)
}

/// JS `Number(v) || 0`.
fn num_or_zero(v: Option<&Value>) -> f64 {
    let n = number_of(v);
    if n.is_nan() || n == 0.0 {
        0.0
    } else {
        n
    }
}

/// `wearOf`: a piece's condition over its most, in thousandths: whole only when it is, at least 1.
pub fn wear_of(item: &Value) -> f64 {
    let max = num_or_zero(item.get("maxCondition"));
    if max <= 0.0 {
        return WEAR_WHOLE;
    }
    let cur = crate::js::max(0.0, num_or_zero(item.get("currentCondition")));
    if cur >= max {
        return WEAR_WHOLE;
    }
    crate::js::max(1.0, crate::js::min(WEAR_WHOLE - 1.0, round((cur * WEAR_WHOLE) / max)))
}

/// `wearCondition`: the condition a piece minted at `wear` takes, at least 1.
pub fn wear_condition(max_condition: f64, wear: f64) -> f64 {
    // NaN and nought both come back as given
    if max_condition.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return max_condition;
    }
    crate::js::max(1.0, crate::js::min(max_condition, round((max_condition * wear) / WEAR_WHOLE)))
}

/// `wearText`: "worn to 62%"; `None` for a whole piece.
pub fn wear_text(wear: f64) -> Option<String> {
    if wear >= WEAR_WHOLE {
        return None;
    }
    Some(format!("worn to {}%", num_text(crate::js::max(1.0, crate::js::min(99.0, round(wear / 10.0))))))
}

/// A day's sale (the price table's row): its day, its unit price and its units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceRow {
    pub day: f64,
    pub price: f64,
    pub units: f64,
}

/// `medianOf`: the unit price the middle unit sold at, weighted by units; an even count's the mean of its two middle
/// units'. `None` with no sale.
pub fn median_of(rows: &[PriceRow]) -> Option<f64> {
    let mut sorted: Vec<&PriceRow> = rows.iter().filter(|r| r.units > 0.0 && r.price > 0.0).collect();
    dfo_js::sort_by(&mut sorted, |a, b| a.price - b.price);
    let n: f64 = sorted.iter().map(|r| r.units).sum();
    if n == 0.0 {
        return None;
    }
    let at = |k: f64| {
        let mut seen = 0.0;
        for r in &sorted {
            seen += r.units;
            if seen >= k {
                return r.price;
            }
        }
        sorted[sorted.len() - 1].price
    };
    Some(if n % 2.0 != 0.0 { at((n + 1.0) / 2.0) } else { (at(n / 2.0) + at(n / 2.0 + 1.0)) / 2.0 })
}

/// `medianLine`: the daily medians over the `days` days ending `today`, oldest first.
pub fn median_line(rows: &[PriceRow], today: f64, days: f64) -> Vec<Option<f64>> {
    let mut out = Vec::new();
    let mut d = today - days + 1.0;
    while d <= today {
        let day: Vec<PriceRow> = rows.iter().filter(|r| r.day == d).copied().collect();
        out.push(median_of(&day));
        d += 1.0;
    }
    out
}

/// `medianText`: "8", "8.5", or a dash with no sale.
pub fn median_text(m: Option<f64>) -> String {
    match m {
        None => "-".into(),
        Some(m) if crate::js::is_int(m) => num_text(m),
        Some(m) => crate::js::to_fixed(m, 1),
    }
}

/// `pieceListable`: a crafted piece lists only of a family the market lists.
pub fn piece_listable(recipes: &[Recipe], recipe_id: &str) -> bool {
    recipes.iter().find(|r| r.id == recipe_id).is_some_and(|r| CRAFTED_FAMILIES.iter().any(|(f, _)| *f == r.family))
}

/// `auctionable`: a Masterwork of a family the market lists, of a recipe that takes a quality.
pub fn auctionable(recipes: &[Recipe], recipe_id: &str, quality: f64) -> bool {
    quality == MASTERWORK
        && piece_listable(recipes, recipe_id)
        && recipes.iter().find(|r| r.id == recipe_id).is_some_and(Recipe::takes_quality)
}

/// `marketCatalogue`'s order over the materials the registry names (`src/net/nodeLaw.js` material, each a JSON row with
/// `family` and `tier`): by the families' order, then by tier, stable.
pub fn market_catalogue(mut materials: Vec<Value>) -> Vec<Value> {
    let family = |m: &Value| {
        let f = m.get("family").and_then(Value::as_str).unwrap_or("");
        MARKET_FAMILIES.iter().position(|(k, _)| *k == f).map_or(-1.0, |i| i as f64)
    };
    dfo_js::sort_by(&mut materials, |a, b| {
        let d = family(a) - family(b);
        if d != 0.0 {
            d
        } else {
            number_of(a.get("tier")) - number_of(b.get("tier"))
        }
    });
    materials
}

/// `marketOpen`: the board, the professions and the Marks all on.
pub fn market_open(board: bool, prof: bool, marks: bool) -> bool {
    board && prof && marks
}

/// `bidOk`: a bid in whole Marks, 1 up to AUCTION_BID_MAX.
pub fn bid_ok(n: f64) -> bool {
    safe_int(n) && (1.0..=AUCTION_BID_MAX).contains(&n)
}

/// `auctionNext`: the least next bid, the opening while none stands, else the standing bid and its 5% (at least 1).
pub fn auction_next(high: Option<f64>, opening: f64) -> f64 {
    match high {
        None => opening,
        Some(h) => h + crate::js::max(1.0, ceil((h * AUCTION_RAISE_PCT) / 100.0)),
    }
}

/// `auctionEnd`: an auction's end after a bid at `at_s`, moved on for a late bid.
pub fn auction_end(ends_at: f64, at_s: f64) -> f64 {
    if ends_at - at_s < AUCTION_LATE_S {
        ends_at + AUCTION_ADD_S
    } else {
        ends_at
    }
}

/// `goodFamily`: a piece's family in the Goods view, by its DFU group.
pub fn good_family(rec: &Value) -> &'static str {
    let g = rec.get("group").and_then(Value::as_str);
    GOOD_GROUP_FAMILIES.iter().find(|(group, _)| Some(*group) == g).map_or("other", |(_, f)| f)
}

/// The Stores' own materials as the pack holds them (`storesForm`'s set): `group:index`, or `*:index` for the custom
/// rows. The professions' registry makes it; the caller hands it over.
pub type StoresForms = HashSet<String>;

/// `storesForm`: whether a record is one of the Stores' own materials.
pub fn stores_form(forms: &StoresForms, rec: &Value) -> bool {
    let part = |k: &str| rec.get(k).map_or("undefined".to_string(), |v| dfo_items::js::template_string(Some(v)));
    let (g, t) = (part("group"), part("templateIndex"));
    forms.contains(&format!("{g}:{t}")) || forms.contains(&format!("*:{t}"))
}

/// `src/net/realm/realmTradeLaw.js` BOUND_TEMPLATES: the rows that bind every piece of their kind.
pub const BOUND_TEMPLATES: [i64; 10] = [570, 571, 572, 575, 577, 580, 582, 1820, 2000, 2001];
/// `src/net/realm/realmTradeLaw.js` GOLD_PIECES_TEMPLATE.
pub const GOLD_PIECES_TEMPLATE: i64 = 276;
/// `src/net/realm/realmTradeLaw.js` VALUE_IS_IDENTITY_TEMPLATES: the letter of credit.
pub const VALUE_IS_IDENTITY_TEMPLATES: [i64; 1] = [275];
/// `src/net/realm/realmTradeLaw.js` BOAT_TEMPLATES: a boat's parts and deed.
pub const BOAT_TEMPLATES: [i64; 2] = [1320, 1321];
/// `src/net/bagLaw.js` BAG_TEMPLATE: the Materials Bag.
pub const BAG_TEMPLATE: i64 = 600;

fn template_of(rec: &Value) -> Option<i64> {
    let t = rec.get("templateIndex")?.as_f64()?;
    (safe_int(t)).then_some(t as i64)
}

/// `src/net/realm/realmTradeLaw.js` boundRecord: its own mark, or its row's.
pub fn bound_record(rec: &Value) -> bool {
    rec.get("bound") == Some(&Value::Bool(true)) || template_of(rec).is_some_and(|t| BOUND_TEMPLATES.contains(&t))
}

/// JS `(rec.timeForItemToDisappear ?? 0) !== 0`: a summoned piece.
fn summoned(rec: &Value) -> bool {
    match rec.get("timeForItemToDisappear") {
        None | Some(Value::Null) => false,
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(_) => true,
    }
}

fn group_is(rec: &Value, g: &str) -> bool {
    rec.get("group").and_then(Value::as_str) == Some(g)
}

// shortcut: private copy of src/net/realm/realmTradeLaw.js:tradeableRecord (and src/net/bagLaw.js isBagItem), dedupe when a
// realm-trade crate ports it
/// `src/net/realm/realmTradeLaw.js` tradeableRecord: may this record leave in a trade.
pub fn tradeable_record(rec: &Value) -> bool {
    if !rec.is_object() {
        return false;
    }
    let t = template_of(rec);
    let t_is = |n: i64| rec.get("templateIndex").and_then(Value::as_f64) == Some(n as f64);
    !(rec.get("equipSlot").is_some_and(|v| !v.is_null())
        || dfo_items::js::truthy(rec.get("questItem"))
        || summoned(rec)
        || bound_record(rec)
        || (group_is(rec, "Currency") && t_is(GOLD_PIECES_TEMPLATE))
        || t.is_some_and(|t| BOAT_TEMPLATES.contains(&t))
        || (t_is(BAG_TEMPLATE) && group_is(rec, "UselessItems2")))
}

/// `goodRefusal`: why a piece of the pack may not list, as a word (GOOD_REFUSAL_WORDS' key), or `None`.
pub fn good_refusal(forms: &StoresForms, rec: &Value) -> Option<&'static str> {
    let Some(t) = rec.as_object().and(template_of(rec)) else { return Some("shape") };
    if rec.get("equipSlot").is_some_and(|v| !v.is_null()) {
        return Some("worn");
    }
    if rec.get("locked") == Some(&Value::Bool(true)) {
        return Some("locked");
    }
    if dfo_items::js::truthy(rec.get("questItem")) {
        return Some("quest");
    }
    if summoned(rec) {
        return Some("summoned");
    }
    if bound_record(rec) {
        return Some("bound");
    }
    if t == GOLD_PIECES_TEMPLATE && group_is(rec, "Currency") {
        return Some("gold");
    }
    if VALUE_IS_IDENTITY_TEMPLATES.contains(&t) {
        return Some("letter");
    }
    if BOAT_TEMPLATES.contains(&t) {
        return Some("boat");
    }
    if t == GOOD_ARROW_TEMPLATE {
        return Some("arrows");
    }
    if stores_form(forms, rec) {
        return Some("stores");
    }
    if !tradeable_record(rec) {
        return Some("shape");
    }
    (crate::js::js_len(&dfo_items::js::stringify(rec)) > GOOD_RECORD_MAX).then_some("large")
}

/// `GOOD_REFUSAL_WORDS`: each refusal in the List form's words (the piece's name before it).
pub fn good_refusal_words(why: &str) -> Option<&'static str> {
    Some(match why {
        "shape" => "not an item the market knows",
        "worn" => "worn - take it off first",
        "locked" => "locked - unlock it first",
        "quest" => "a quest's",
        "summoned" => "summoned",
        "bound" => "bound to you",
        "gold" => "gold sells as gold",
        "letter" => "a letter of credit is gold",
        "boat" => "a boat's",
        "arrows" => "arrows go in a quiver",
        "stores" => "a Stores material, sold only from your Stores",
        "large" => "too much to write on a board",
        _ => return None,
    })
}
