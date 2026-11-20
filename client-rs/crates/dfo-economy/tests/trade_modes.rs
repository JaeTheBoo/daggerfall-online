//! `src/systems/tradeModes.js`, `src/systems/tradeActs.js` and `src/systems/tradePack.js` against the JS's answers
//! (`conformance/economy/trade_modes.mjs`).

mod common;
use common::{check, f, num};

use dfo_economy::trade_modes::*;
use dfo_items::law::NoArena;
use dfo_items::{Item, ItemRules};
use serde_json::{json, Value};

fn item(v: &Value) -> Item {
    Item::from_value(v).unwrap_or_default()
}
fn items(v: &Value) -> Vec<Item> {
    v.as_array().map(|a| a.iter().map(item).collect()).unwrap_or_default()
}
fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}
fn texts(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_default()
}
fn counter<'a>(rules: &'a ItemRules, e: &Value) -> Counter<'a> {
    Counter {
        rules,
        online: e["online"] == true,
        condition_prices: e["cond"] == true,
        wagon_wear_prices: e["wear"] == true,
    }
}
fn skills(v: &Value) -> Skills {
    Skills { mercantile: f(&v["mercantile"]), personality: f(&v["personality"]) }
}
fn resale(v: &Value) -> Option<Resale> {
    (!v.is_null()).then(|| Resale { cost: f(&v["cost"]), paid: f(&v["paid"]) })
}
fn fighters(c: f64) -> f64 {
    (c * 0.85).trunc()
}
fn half(c: f64) -> f64 {
    f64::from(dfo_items::js::to_int32(c) >> 1)
}
fn reduced(name: &Value) -> Option<&'static dyn Fn(f64) -> f64> {
    match name.as_str() {
        Some("fighters") => Some(&fighters),
        Some("half") => Some(&half),
        _ => None,
    }
}
fn being_repaired(it: &Item) -> bool {
    !matches!(it.get("repairData"), None | Some(Value::Null))
}
fn tc_json(t: &TradeCost) -> Value {
    let mut v = json!({ "cost": num(t.cost), "modeActionEnabled": t.mode_action_enabled, "pieces": num(t.pieces) });
    if let Some(r) = t.resale {
        v["resale"] = json!({ "cost": num(r.cost), "paid": num(r.paid) });
    }
    v
}
fn decision_json(d: &Decision) -> Value {
    match d {
        Decision::NotEnoughGold { text_ids, price } => {
            json!({ "kind": "notEnoughGold", "textIds": [num(text_ids[0]), num(text_ids[1])], "price": num(*price) })
        }
        Decision::Offer { text_id, price } => json!({ "kind": "offer", "textId": num(*text_id), "price": num(*price) }),
    }
}
fn click_json(c: Click) -> Value {
    match c {
        Click::Stage => json!({ "kind": "stage" }),
        Click::Unstage => json!({ "kind": "unstage" }),
        Click::Ignore => json!({ "kind": "ignore" }),
        Click::Refuse(r) => json!({ "kind": "refuse", "refusal": r }),
    }
}
fn price_json(p: Option<f64>) -> Value {
    p.map_or(json!("throw"), num)
}

#[test]
fn trade_modes_match_the_js() {
    let rules = ItemRules::default();
    let modes = ["Buy", "Sell", "SellMagic", "Repair", "Identify", "Inventory"];
    check("trade_modes.json", 2000, |name, a| match name {
        "counter" => {
            let c = counter(&rules, &a[0]);
            let mode = a[1].as_str().unwrap_or("");
            let o = &a[3];
            let opts = CostOptions {
                quality: f(&o["quality"]),
                price_adjustment: Some(f(&o["priceAdjustment"])),
                holiday: f(&o["holidayId"]),
                guild: opt(&o["guildFactionId"]),
                reduced_repair_cost: reduced(&o["reducedRepair"]),
                reduced_identify_cost: reduced(&o["reducedIdentify"]),
                using_identify_spell: o["usingIdentifySpell"] == true,
                is_being_repaired: Some(&being_repaired),
            };
            let tc = c.trade_cost(mode, &items(&a[2]), &opts);
            let price = c.get_trade_price(mode, tc.cost, opts.quality, skills(&a[4]), Some(tc.pieces), tc.resale);
            let decision = price.map(|p| decision_json(&trade_decision(mode, tc.cost, p, f(&a[5]))));
            json!({ "tc": tc_json(&tc), "price": price_json(price), "decision": decision })
        }
        "price" => {
            let c = counter(&rules, &a[0]);
            let p = c.get_trade_price(
                a[1].as_str().unwrap_or(""),
                f(&a[2]),
                f(&a[3]),
                skills(&a[4]),
                opt(&a[5]),
                resale(&a[6]),
            );
            price_json(p)
        }
        "tradePrice" => num(calculate_trade_price(f(&a[0]), f(&a[1]), skills(&a[2]), a[3] == true, a[4] == true)),
        "piece" => {
            let c = counter(&rules, &a[0]);
            let it = item(&a[1]);
            let (holiday, guild) = (f(&a[4]), opt(&a[5]));
            let all = ClickOptions { in_basket: true, wagon_loaded: true, bag_loaded: true, ..Default::default() };
            let click: serde_json::Map<String, Value> =
                modes.iter().map(|m| (m.to_string(), click_json(local_click_decision(&rules, m, &it, all)))).collect();
            json!({
                "buy": num(c.buy_item_price(&it, f(&a[2]), f(&a[3]), holiday, guild)),
                "halves": buy_holiday_halves_price(&it, holiday, guild),
                "value": num(c.counter_value_of(&it)),
                "daedric": c.is_daedric_gear(&it),
                "cond": num(c.sale_condition_percentage(&it, c.online)),
                "click": click,
                "refusal": trade_refusal(&rules, Some(&it), &[]),
            })
        }
        "click" => {
            let list = items(&a[1]);
            let at = f(&a[2]) as usize;
            let o = &a[3];
            let guard =
                sell_guard_of(&list, usize::from(o["wagonLoaded"] == true), usize::from(o["bagLoaded"] == true));
            let opts = ClickOptions {
                in_basket: o["inBasket"] == true,
                allow_magic_repairs: o["allowMagicRepairs"] == true,
                using_identify_spell: o["usingIdentifySpell"] == true,
                wagon_loaded: guard.wagon_loaded,
                is_used_wagon: guard.used_wagon == Some(at),
                bag_loaded: guard.bag_loaded,
            };
            let mode = a[0].as_str().unwrap_or("");
            let accepts =
                local_list_accepts(mode, &list[at], &|x| x.in_group("Weapons"), &|x| x.truthy("enchantments"));
            json!({
                "ans": click_json(local_click_decision(&rules, mode, &list[at], opts)),
                "guard": { "wagonLoaded": guard.wagon_loaded, "bagLoaded": guard.bag_loaded, "usedWagon": guard.used_wagon },
                "accepts": accepts,
            })
        }
        "identifyCost" => {
            let v = if a[0].is_null() { f64::NAN } else { f(&a[0]) };
            num(calculate_item_identify_cost(v, f(&a[1]), reduced(&a[2])))
        }
        "spell" => {
            let rolls: Vec<f64> = a[2].as_array().map(|r| r.iter().map(f).collect()).unwrap_or_default();
            let p = identify_spell_pass(&items(&a[0]), f(&a[1]), &rolls);
            json!({
                "successCount": p.success_count,
                "total": p.total,
                "spendMagicka": p.spend_magicka,
                "identified": p.identified,
                "text": identified_tally_text(p.success_count as f64, p.total as f64),
            })
        }
        "decision" => {
            let mode = a[0].as_str().unwrap_or("");
            json!({
                "offset": num(trade_message_offset(mode, f(&a[1]), f(&a[2]))),
                "d": decision_json(&trade_decision(mode, f(&a[1]), f(&a[2]), f(&a[3]))),
            })
        }
        "proceeds" => {
            let max = if a[2].is_null() { f64::INFINITY } else { f(&a[2]) };
            match sell_proceeds(f(&a[0]), f(&a[1]), max) {
                Proceeds::Gold(x) => json!({ "kind": "gold", "amount": num(x) }),
                Proceeds::LetterOfCredit(x) => json!({ "kind": "letterOfCredit", "amount": num(x) }),
            }
        }
        "art" => json!(mode_action_art(a[0].as_str().unwrap_or(""))),
        "words" => {
            let modes: Vec<Value> = WINDOW_MODES.iter().map(|(k, v)| json!([k, v])).collect();
            json!({
                "spell": NOT_ENOUGH_SPELL_POINTS_TEXT,
                "credit": LETTER_OF_CREDIT_TEXT,
                "identify": DOESNT_NEED_IDENTIFY,
                "bag": BAG_TRADE_TEXT,
                "wagon": WAGON_LOADED_TRADE_TEXT,
                "market": WAGON_LOADED_MARKET_WORDS,
                "art": SELL_GOLD_ART,
                "modes": Value::Object(modes.iter().map(|p| (p[0].as_str().unwrap().into(), p[1].clone())).collect()),
            })
        }
        "mark" => {
            let c = counter(&rules, &a[0]);
            let mut lot = items(&a[1]);
            let road: Vec<bool> = a[5].as_array().map(|r| r.iter().map(|b| b == true).collect()).unwrap_or_default();
            let price = if a[2].is_null() { None } else { Some(f(&a[2])) };
            let marked = c.mark_counter_bought(&mut lot, price, f(&a[3]), opt(&a[4]), &|i| road[i]);
            json!({ "marked": marked, "lot": lot.iter().map(Item::to_value).collect::<Vec<_>>() })
        }
        "floor" => {
            let c = counter(&rules, &a[0]);
            num(c.service_floor(a[1].as_str().unwrap_or(""), &items(&a[2]), f(&a[3]), f(&a[4]), f(&a[5])))
        }
        "verdict" => {
            let c = counter(&rules, &a[0]);
            let place = match &a[2] {
                Value::Null => ServicePlace::Unseated,
                Value::Bool(false) => ServicePlace::Unplaceable,
                p => ServicePlace::At {
                    interior: p["kind"] == "interior",
                    quality: p["building"]["quality"].as_f64(),
                    region: p["regionIndex"].as_f64().unwrap_or(0.0),
                },
            };
            match c.service_verdict(
                a[1].as_str().unwrap_or(""),
                place,
                &items(&a[3]),
                &a[4],
                f(&a[5]),
                f(&a[6]),
                f(&a[7]),
            ) {
                Ok(_) => json!({ "ok": true, "text": "" }),
                Err(t) => json!({ "ok": false, "text": t }),
            }
        }
        "sweep" => {
            let c = counter(&rules, &a[0]);
            let it = vec![item(&a[1])];
            let at10 = CostOptions { quality: 10.0, ..Default::default() };
            json!({
                "value": num(c.counter_value_of(&it[0])),
                "sell": num(c.trade_cost("Sell", &it, &at10).cost),
                "buy": num(c.buy_item_price(&it[0], 10.0, 1000.0, 0.0, None)),
                "repair": num(c.trade_cost("Repair", &it, &at10).cost),
            })
        }
        "holiday" => num(holiday_id(f(&a[0]), f(&a[1]))),
        "pack" => {
            let list = items(&a[0]);
            let at = f(&a[1]) as usize;
            let locked = texts(&a[3]);
            let wagon = f(&a[2]) as usize;
            json!({
                "pack": if list.is_empty() { trade_refusal(&rules, None, &locked) } else { pack_trade_refusal(&rules, &list, at, wagon, &locked) },
                "held": wagon_loaded_held(&list, at, wagon),
                "one": trade_refusal(&rules, list.get(at), &locked),
            })
        }
        "weight" => {
            let entries: Vec<(Item, f64)> = a[0]
                .as_array()
                .map(|l| l.iter().map(|e| (item(&e["item"]), f(&e["count"]))).collect())
                .unwrap_or_default();
            let refs: Vec<(&Item, f64)> = entries.iter().map(|(i, n)| (i, *n)).collect();
            num(offer_weight(&rules, &refs, f(&a[1])))
        }
        "unwire" => match unwire_lot(&rules, &a[0], &NoArena, &texts(&a[1])) {
            Some(l) => Value::Array(l.iter().map(Item::to_value).collect()),
            None => Value::Null,
        },
        other => panic!("unknown case {other}"),
    });
}
