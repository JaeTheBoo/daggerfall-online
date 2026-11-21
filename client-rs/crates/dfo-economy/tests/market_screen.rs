//! Holds the Market tab's rules to the JS: conformance/fixtures/economy/market_screen.json, written by
//! conformance/economy/market_screen.mjs.

mod common;

use common::{cases, check, f, num};
use dfo_economy::market::Recipe;
use dfo_economy::market_screen::{self as s, Row, Sift};
use serde_json::{json, Value};

fn recipes() -> Vec<Recipe> {
    let all = cases("market.json");
    let r = all.into_iter().find(|c| c[0] == "recipes").unwrap()[2].clone();
    r.as_array()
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

fn row(v: &Value) -> Row {
    Row {
        kind: v["kind"].as_str().unwrap().into(),
        region: f(&v["region"]),
        units: f(&v["units"]),
        left: f(&v["left"]),
        price: f(&v["price"]),
        currency: v["currency"].as_str().unwrap().into(),
        road: v["road"].as_object().map(|r| (f(&r["road"]), f(&r["seconds"]))),
    }
}

fn opt_num(v: Option<f64>) -> Value {
    v.map_or(Value::Null, num)
}

fn pairs(list: &[(&str, &str)]) -> Value {
    Value::Array(list.iter().map(|(a, b)| json!([a, b])).collect())
}

#[test]
fn market_tab_matches_js() {
    let recipes = recipes();
    check("market_screen.json", 1200, |name, a| match name {
        "constants" => json!({
            "LIST_KINDS": pairs(&s::LIST_KINDS), "SPOILED_DISH_WHY": s::SPOILED_DISH_WHY,
            "CHANGED_PIECE_WHY": s::CHANGED_PIECE_WHY,
            "MARKET_VIEW_ICONS": s::MARKET_VIEW_ICONS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
            "MARKET_VIEW_GROUPS": s::MARKET_VIEW_GROUPS.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
            "MARKET_WORDS": s::MARKET_WORDS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
            "MARK_WORTH_GOLD": s::MARK_WORTH_GOLD,
        }),
        "changedPieceWhy" => json!(s::CHANGED_PIECE_WHY),
        "priceText" => json!(s::price_text(f(&a[0]), a[1].as_str().unwrap())),
        "listableUnits" => num(s::listable_units(Some(&a[0]), a[1].as_str().unwrap())),
        "arrivalText" => json!(s::arrival_text(f(&a[0]), f(&a[1]))),
        "agoText" => json!(s::ago_text(f(&a[0]), f(&a[1]))),
        "sortWord" => json!(s::sort_word(a[0].as_str().unwrap())),
        "listKindWord" => json!(s::list_kind_word(a[0].as_str().unwrap())),
        "pickOf" => num(s::pick_of(&row(&a[0]))),
        "courierOf" => opt_num(s::courier_of(&row(&a[0]), f(&a[1]), f(&a[2]))),
        "landed" => num(s::landed(&row(&a[0]), f(&a[1]))),
        "roadText" => json!(s::road_text(&row(&a[0]), f(&a[1]))),
        "fillPay" => opt_num(s::fill_pay(&row(&a[0]), f(&a[1]), f(&a[2]))),
        "pagerPages" => {
            let d = &a[1];
            let total = d.get("total").map(f);
            opt_num(s::pager_pages(a[0].as_str().unwrap(), total, d.get("page").and_then(Value::as_f64)))
        }
        "pagerText" => json!(s::pager_text(f(&a[0]), f(&a[1]), f(&a[2]))),
        "pageAfterLoad" => opt_num(s::page_after_load(
            a[0].as_str().unwrap(),
            a[1] == true,
            a[2].as_f64(),
            a[3].as_u64().unwrap() as usize,
            f(&a[4]),
        )),
        "sifted" => {
            let st = &a[0];
            let sift = Sift {
                view: st["view"].as_str().unwrap().into(),
                family: st["family"].as_str().map(str::to_string),
                tier: None,
                page: f(&st["page"]),
                sort: st["sort"].as_str().map(str::to_string),
                find: st["find"].as_str().unwrap_or("").into(),
                quality: f(&st["quality"]),
            };
            Value::Object(s::sifted(&sift, &recipes, None))
        }
        other => panic!("no case {other}"),
    });
}
