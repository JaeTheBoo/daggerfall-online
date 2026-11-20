#![recursion_limit = "512"]
//! Holds the market's law to the JS: conformance/fixtures/economy/market.json, written by conformance/economy/market.mjs.

mod common;

use common::{cases, check, f, num};
use dfo_economy::market::{self as m, PriceRow, Recipe, StoresForms, WitnessRow};
use serde_json::{json, Value};

fn data(name: &str) -> Value {
    cases("market.json").into_iter().find(|c| c[0] == name).map(|c| c[2].clone()).unwrap()
}

fn recipes() -> Vec<Recipe> {
    data("recipes")
        .as_array()
        .unwrap()
        .iter()
        .map(|r| Recipe {
            id: r[0].as_str().unwrap().into(),
            name: r[1].as_str().unwrap().into(),
            family: r[2].as_str().unwrap().into(),
            kind: r[3].as_str().unwrap().into(),
        })
        .collect()
}

fn forms() -> StoresForms {
    data("storesForms").as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect()
}

fn opt(v: Option<f64>) -> Value {
    v.map_or(Value::Null, num)
}

fn s(v: &Value) -> Option<&str> {
    v.as_str()
}

fn pair(v: &Value) -> (f64, f64) {
    (f(&v["x"]), f(&v["y"]))
}

fn price_rows(v: &Value) -> Vec<PriceRow> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| PriceRow { day: r.get("day").map_or(f64::NAN, f), price: f(&r["price"]), units: f(&r["units"]) })
        .collect()
}

fn hub(h: Option<m::HubPixel>) -> Value {
    h.map_or(Value::Null, |h| json!({ "x": num(h.x), "y": num(h.y), "confirmed": h.confirmed }))
}

fn pairs(list: &[(&str, &str)]) -> Value {
    Value::Array(list.iter().map(|(a, b)| json!([a, b])).collect())
}

#[test]
fn market_law_matches_js() {
    let recipes = recipes();
    let forms = forms();
    let sorts = json!({
        "crafted": m::market_sorts("crafted"),
        "goods": m::market_sorts("goods"),
        "auctions": m::market_sorts("auctions"),
    });
    let words: Value = [
        "shape", "worn", "locked", "quest", "summoned", "bound", "gold", "letter", "boat", "arrows", "stores", "large",
    ]
    .iter()
    .map(|k| (k.to_string(), json!(m::good_refusal_words(k))))
    .collect::<serde_json::Map<_, _>>()
    .into();
    check("market.json", 9000, |name, a| match name {
        "recipes" | "materials" | "storesForms" => data(name),
        "marketCatalogue" => Value::Array(
            m::market_catalogue(data("materials").as_array().unwrap().clone())
                .into_iter()
                .map(|v| v["key"].clone())
                .collect(),
        ),
        "constants" => json!({
            "MARKET_LISTING_S": m::MARKET_LISTING_S, "MARKET_ORDER_S": m::MARKET_ORDER_S,
            "MARKET_LISTINGS_MAX": m::MARKET_LISTINGS_MAX, "MARKET_ORDERS_MAX": m::MARKET_ORDERS_MAX,
            "MARKET_WORTH_MAX": m::MARKET_WORTH_MAX, "MARKET_UNITS_MAX": m::MARKET_UNITS_MAX,
            "MARKET_PRICE_MAX": m::MARKET_PRICE_MAX, "MARKET_POSTS_MAX": m::MARKET_POSTS_MAX,
            "MARKET_OPS_MAX": m::MARKET_OPS_MAX, "MARKET_WINDOW_S": m::MARKET_WINDOW_S,
            "MARKET_TAX_PCT": m::MARKET_TAX_PCT, "MARKET_TITHE_PCT": m::MARKET_TITHE_PCT,
            "MARKET_SHOWN": m::MARKET_SHOWN, "MARKET_HISTORY_SHOWN": m::MARKET_HISTORY_SHOWN,
            "MARKET_TRADES_SHOWN": m::MARKET_TRADES_SHOWN, "MARKET_REPORT_MEDIANS": m::MARKET_REPORT_MEDIANS,
            "MARKET_MEDIAN_DAYS": m::MARKET_MEDIAN_DAYS, "MARKET_KEEP_DAYS": m::MARKET_KEEP_DAYS,
            "WEAR_WHOLE": m::WEAR_WHOLE, "MARKET_PAGES_MAX": m::MARKET_PAGES_MAX, "MARKET_QUERY_MAX": m::MARKET_QUERY_MAX,
            "GOOD_RECORD_MAX": m::GOOD_RECORD_MAX, "MARKET_HELD_MAX": m::MARKET_HELD_MAX,
            "GOOD_ARROW_TEMPLATE": m::GOOD_ARROW_TEMPLATE, "MARKET_GOLD_HELD_MAX": m::MARKET_GOLD_HELD_MAX,
            "AUCTION_S": m::AUCTION_S, "AUCTION_RAISE_PCT": m::AUCTION_RAISE_PCT, "AUCTION_LATE_S": m::AUCTION_LATE_S,
            "AUCTION_ADD_S": m::AUCTION_ADD_S, "AUCTION_BID_MAX": m::AUCTION_BID_MAX, "AUCTION_GRACE_S": m::AUCTION_GRACE_S,
            "COURIER": { "load": m::COURIER.load, "pixelsAMark": m::COURIER.pixels_a_mark, "least": m::COURIER.least,
                "baseS": m::COURIER.base_s, "pixelsAMinute": m::COURIER.pixels_a_minute },
            "MARKET_VIEWS": pairs(&m::MARKET_VIEWS), "CRAFTED_FAMILIES": pairs(&m::CRAFTED_FAMILIES),
            "MARKET_FAMILIES": pairs(&m::MARKET_FAMILIES), "MARKET_PAGED_VIEWS": m::MARKET_PAGED_VIEWS,
            "MARKET_SORTS": sorts, "MARKET_CURRENCIES": m::MARKET_CURRENCIES, "STORE_ORIGINS": m::STORE_ORIGINS,
            "UNYIELDED": m::UNYIELDED, "GOODS_FAMILIES": pairs(&m::GOODS_FAMILIES),
            "GOOD_GROUP_FAMILIES": pairs(&m::GOOD_GROUP_FAMILIES), "GOOD_REFUSAL_WORDS": words,
        }),
        "marketPageOf" => num(m::market_page_of(f(&a[0]))),
        "marketQualityOf" => num(m::market_quality_of(f(&a[0]))),
        "unitsOk" => json!(m::units_ok(f(&a[0]), a.get(1).map_or(m::MARKET_UNITS_MAX, f))),
        "priceOk" => json!(m::price_ok(f(&a[0]))),
        "wearOk" => json!(m::wear_ok(f(&a[0]))),
        "bidOk" => json!(m::bid_ok(f(&a[0]))),
        "listingFee" => num(m::listing_fee(f(&a[0]))),
        "saleTax" => num(m::sale_tax(f(&a[0]))),
        "saleTithe" => num(m::sale_tithe(f(&a[0]), a.get(1).map_or(m::MARKET_TITHE_PCT, f))),
        "sellerGets" => num(m::seller_gets(f(&a[0]), a.get(1).map_or(m::MARKET_TITHE_PCT, f))),
        "courierSeconds" => num(m::courier_seconds(f(&a[0]))),
        "wearText" => json!(m::wear_text(f(&a[0]))),
        "medianText" => json!(m::median_text((!a[0].is_null()).then(|| f(&a[0])))),
        "goldText" => json!(m::gold_text(f(&a[0]))),
        "wearCondition" => num(m::wear_condition(f(&a[0]), f(&a[1]))),
        "auctionNext" => num(m::auction_next((!a[0].is_null()).then(|| f(&a[0])), f(&a[1]))),
        "auctionEnd" => num(m::auction_end(f(&a[0]), f(&a[1]))),
        "saleTaxOn" => num(m::sale_tax_on(f(&a[0]), f(&a[1]))),
        "fillTaxOn" => num(m::fill_tax_on(f(&a[0]), f(&a[1]), a[2] == true)),
        "saleTitheOn" => num(m::sale_tithe_on(f(&a[0]), f(&a[1]), f(&a[2]))),
        "goldSaleOf" => {
            let g = m::gold_sale_of(f(&a[0]), f(&a[1]));
            json!({ "tax": num(g.tax), "fee": num(g.fee), "tithe": num(g.tithe), "gets": num(g.gets) })
        }
        "courierFee" => num(m::courier_fee(f(&a[0]), f(&a[1]))),
        "marketSortOf" => json!(m::market_sort_of(s(&a[0]).unwrap(), s(&a[1]))),
        "currencyOk" => json!(m::currency_ok(s(&a[0]).unwrap())),
        "listableOrigins" => json!(m::listable_origins(s(&a[0]).unwrap())),
        "marketQueryOf" => json!(m::market_query_of(s(&a[0]))),
        "searchWords" => json!(m::search_words(s(&a[0]))),
        "wordsIn" => {
            let w: Vec<String> = a[0].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
            json!(m::words_in(&w, s(&a[1]).unwrap()))
        }
        "recipesNamed" => {
            let fam: Option<Vec<&str>> =
                a.get(1).and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_str).collect());
            let shown = |r: &Recipe| (r.id.encode_utf16().count() % 2 == 1).then(|| "Ebony Dagger".to_string());
            let shown_ref: Option<&dyn Fn(&Recipe) -> Option<String>> = (a.get(2).is_some()).then_some(&shown);
            json!(m::recipes_named(&recipes, s(&a[0]), fam.as_deref(), shown_ref))
        }
        "marketRecipesOf" => json!(m::market_recipes_of(&recipes, a[0].as_array().map(Vec::as_slice))),
        "pieceListable" => json!(m::piece_listable(&recipes, s(&a[0]).unwrap())),
        "auctionable" => json!(m::auctionable(&recipes, s(&a[0]).unwrap(), f(&a[1]))),
        "marketRidOk" => json!(m::market_rid_ok(s(&a[0]).unwrap())),
        "marketIdOk" => json!(m::market_id_ok(s(&a[0]).unwrap())),
        "provenanceOk" => json!(s(&a[0]).is_some_and(m::provenance_ok)),
        "hubReport" => json!(m::hub_report(f(&a[0]), f(&a[1]))),
        "hubPixelOk" => json!(m::pixel_ok(f(&a[0]), f(&a[1]))),
        "parseHubReport" => {
            s(&a[0]).and_then(m::parse_hub_report).map_or(Value::Null, |(x, y)| json!({ "x": num(x), "y": num(y) }))
        }
        "hubPixel" => {
            let rows: Vec<WitnessRow> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| WitnessRow {
                    account: r["account"].as_str().unwrap().into(),
                    report: r["report"].as_str().unwrap().into(),
                    at: f(&r["at"]),
                })
                .collect();
            hub(m::hub_pixel(&rows, (!a[1].is_null()).then(|| pair(&a[1]))))
        }
        "roadPixels" => num(m::road_pixels(pair(&a[0]), pair(&a[1]))),
        "wearOf" => num(m::wear_of(&a[0])),
        "medianOf" => opt(m::median_of(&price_rows(&a[0]))),
        "medianLine" => Value::Array(
            m::median_line(&price_rows(&a[0]), f(&a[1]), a.get(2).map_or(m::MARKET_MEDIAN_DAYS, f))
                .into_iter()
                .map(opt)
                .collect(),
        ),
        "marketOpen" => json!(m::market_open(a[0] == true, a[1] == true, a[2] == true)),
        "goodFamily" => json!(m::good_family(&a[0])),
        "goodRefusal" => json!(m::good_refusal(&forms, &a[0])),
        other => panic!("no case {other}"),
    });
}
