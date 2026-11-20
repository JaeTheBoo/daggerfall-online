//! Holds the crafting writs' client rules to the JS: conformance/fixtures/economy/craft_writ.json, written by
//! conformance/economy/craft_writ.mjs.

mod common;

use common::{cases, check, f};
use dfo_economy::craft_writ::{self as k, CraftBook, CraftProduct, WritShown};
use serde_json::{json, Value};

fn data(name: &str) -> Value {
    cases("craft_writ.json").into_iter().find(|c| c[0] == name).map(|c| c[2].clone()).unwrap()
}

fn book() -> CraftBook {
    let products = data("products")
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let cp = CraftProduct {
                key: p["key"].as_str().unwrap().into(),
                kind: p["kind"].as_str().unwrap().into(),
                id: p["id"].as_str().unwrap().into(),
                name: p["name"].as_str().unwrap().into(),
                tier: f(&p["tier"]),
                faction: f(&p["faction"]),
                potion_key: p["potionKey"].as_f64(),
            };
            (cp.key.clone(), cp)
        })
        .collect();
    let dish_recipes =
        data("dishRecipes").as_array().unwrap().iter().map(|r| r.as_str().unwrap().to_string()).collect();
    let guild_names = data("guildNames")
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|r| Some((r[0].as_i64()?, r[1].as_str()?.to_string())))
        .collect();
    let track_names = data("trackNames")
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r[0].as_str().unwrap().to_string(), r[1].as_str().unwrap().to_string()))
        .collect();
    CraftBook { products, dish_recipes, guild_names, track_names }
}

fn shown(w: &Value) -> WritShown {
    WritShown {
        product: w.get("product").and_then(Value::as_str).unwrap_or("").into(),
        kind: w.get("kind").and_then(Value::as_str).unwrap_or("").into(),
        qty: w.get("qty").map_or(0.0, f),
        pay: w.get("pay").map_or(0.0, f),
        xp: w.get("xp").map_or(0.0, f),
        renown: w.get("renown").map_or(0.0, f),
        faction: w.get("faction").map_or(f64::NAN, f),
        track: w.get("track").and_then(Value::as_str).unwrap_or("").into(),
    }
}

#[test]
fn craft_writs_match_js() {
    let b = book();
    check("craft_writ.json", 500, |name, a| match name {
        "products" | "dishRecipes" | "guildNames" | "trackNames" => data(name),
        "constants" => json!({
            "CRAFT_WRITS_PER_DAY": k::CRAFT_WRITS_PER_DAY, "CRAFT_WRIT_SLOTS": k::CRAFT_WRIT_SLOTS,
            "CRAFT_PAY_PCT": k::CRAFT_PAY_PCT, "CRAFT_PAY_FLOOR": k::CRAFT_PAY_FLOOR,
            "CRAFT_WRIT_PAY_MAX": k::CRAFT_WRIT_PAY_MAX, "CRAFT_WRIT_QTY_MAX": k::CRAFT_WRIT_QTY_MAX,
        }),
        "craftGoodsHeld" => json!(b.craft_goods_held(a[0].as_array().unwrap(), a[1]["product"].as_str().unwrap())),
        "pieceAnswers" => json!(b.piece_answers(a[0].as_str().unwrap(), a[1].as_str())),
        "pieceOf" => json!(b.piece_of(&a[0], a[1].as_str().unwrap())),
        "craftGoodsPick" => {
            let w = &a[1];
            let pieces = a.get(2).and_then(Value::as_array).map(Vec::as_slice);
            let got =
                b.craft_goods_pick(a[0].as_array().unwrap(), w["product"].as_str().unwrap(), f(&w["qty"]), pieces);
            got.map_or(Value::Null, |l| {
                Value::Array(l.into_iter().map(|(at, n)| json!({ "at": at, "n": n })).collect())
            })
        }
        "craftCountText" => json!(b.count_text(a[0].as_str().unwrap(), f(&a[1]))),
        "craftMadeText" => json!(b.made_text(a[0].as_str().unwrap())),
        "craftNeedText" => json!(b.need_text(a[0]["product"].as_str().unwrap(), f(&a[0]["qty"]), f(&a[0]["faction"]))),
        "craftGuildName" => json!(b.guild_name(f(&a[0]))),
        "craftPayText" => json!(b.pay_text(&shown(&a[0]))),
        "craftFilledText" => json!(b.filled_text(&shown(&a[0]), &a[1])),
        "craftHeldText" => json!(k::held_text(a[0]["kind"].as_str().unwrap(), f(&a[1]["pack"]), f(&a[1]["made"]))),
        "craftShortText" => {
            json!(k::short_text(a[0]["kind"].as_str().unwrap(), f(&a[0]["qty"]), f(&a[1]["pack"]), f(&a[1]["made"])))
        }
        "craftWritId" => json!(k::craft_writ_id(f(&a[0]), a[1].as_str().unwrap(), f(&a[2]))),
        "craftWritIdOk" => json!(k::craft_writ_id_ok(a[0].as_str().unwrap())),
        other => panic!("no case {other}"),
    });
}
