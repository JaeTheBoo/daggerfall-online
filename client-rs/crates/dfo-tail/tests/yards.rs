//! The yards held to the JS: `conformance/tail/yards.mjs` writes `fixtures/tail/yards.json`.

mod common;

use common::{dec, load, same_bits};
use dfo_tail::yards::{acts, cell, home, merchant, push, shipyard};
use serde_json::{json, Value};

fn fixture() -> Value {
    load("yards.json")
}
/// Equal as JSON text: the same values with the keys in the same order.
fn same(case: &str, got: &Value, want: &Value) {
    assert_eq!(got.to_string(), want.to_string(), "{case}");
}
fn num_eq(case: &str, got: f64, want: &Value) {
    assert!(same_bits(got, dec(want)), "{case}: got {got}, want {want}");
}
fn arr<'a>(v: &'a Value, k: &str) -> &'a Vec<Value> {
    v[k].as_array().unwrap_or_else(|| panic!("{k} is no list"))
}
fn opt_str(v: Option<&str>) -> Value {
    v.map_or(Value::Null, Value::from)
}

#[test]
fn yards_cell_law() {
    let f = fixture();
    let c = &f["cell"];
    for k in arr(c, "of") {
        num_eq(&format!("of {k}"), cell::yard_cell_of(dec(&k["in"])), &k["out"]);
    }
    for k in arr(c, "ok") {
        assert_eq!(cell::yard_cell_ok(Some(&k["in"])), k["out"], "ok {}", k["in"]);
    }
    for k in arr(c, "keys") {
        let [a, b] = cell::yard_cell_keys(dec(&k["in"]));
        num_eq("keys first", a, &k["out"][0]);
        num_eq("keys last", b, &k["out"][1]);
    }
    for k in arr(c, "ask") {
        let got = cell::yard_cell_ask_of(Some(&k["in"])).map_or(Value::Null, |a| {
            let cells: Vec<Value> = a.cells.iter().map(|(c, v)| json!([*c as i64, *v as i64])).collect();
            json!({ "mapId": a.map_id as i64, "cells": cells })
        });
        same(&format!("ask {}", k["in"]), &got, &k["out"]);
    }
    for k in arr(c, "range") {
        num_eq(&format!("range {}", k["in"]), cell::yard_range_of(Some(&k["in"])), &k["out"]);
    }
    for k in arr(c, "retry") {
        num_eq(&format!("retry {}", k["in"]), cell::yard_retry_ms(dec(&k["in"])), &k["out"]);
    }
    let k = &c["consts"];
    let pairs = [
        (cell::YARD_CELL_MAX, "max"),
        (cell::YARD_CELLS_ASK_MAX as f64, "askMax"),
        (cell::YARD_CELL_PIECES_MAX, "piecesMax"),
        (cell::YARD_DRAW_M, "drawM"),
        (cell::YARD_TOWN_TTL_MS, "ttl"),
        (cell::YARD_ASK_M, "askM"),
        (cell::YARD_KEEP_MARGIN_M, "keepMargin"),
        (cell::YARD_SLOW_POLL_MS, "slow"),
        (cell::YARD_SLOW_POLL_MAX_MS, "slowMax"),
        (cell::YARD_PUSH_WAIT_MS, "pushWait"),
        (cell::YARD_PUSH_RETRY_MS, "pushRetry"),
        (cell::YARD_PUSH_TRIES, "pushTries"),
        (cell::YARD_WRITE_HOLD_MS, "writeHold"),
        (push::YARD_SEND_MS, "sendMs"),
        (push::YARD_ORDER_KEEP_MS, "keepMs"),
    ];
    for (got, key) in pairs {
        num_eq(key, got, &k[key]);
    }
    for (i, t) in cell::YARD_RANGE_TIERS.iter().enumerate() {
        num_eq("tiers", *t, &k["tiers"][i]);
    }
}

#[test]
fn yards_push() {
    let f = fixture();
    for (n, script) in f["push"].as_array().expect("scripts").iter().enumerate() {
        let mut p = push::YardPush::default();
        let mut link_ok = false;
        for step in script.as_array().expect("steps") {
            let s = &step["step"];
            let case = format!("script {n} step {s}");
            let mut sent: Vec<String> = Vec::new();
            let op = s[0].as_str().unwrap_or_default();
            let got = match op {
                "welcome" => {
                    link_ok = s[4].as_bool().unwrap_or(false);
                    let ok = link_ok;
                    let welcome = (!s[2].is_null()).then_some(&s[2]);
                    p.welcomed(s[1].as_u64().expect("session"), welcome, dec(&s[3]), &mut |fr| {
                        sent.push(fr.to_string());
                        ok
                    });
                    Value::Null
                }
                "carry" => {
                    let ok = link_ok;
                    Value::from(p.carry(Some(&s[1]), dec(&s[2]), &mut |fr| {
                        sent.push(fr.to_string());
                        ok
                    }))
                }
                "flush" => {
                    let ok = link_ok;
                    Value::from(p.flush(dec(&s[1]), &mut |fr| {
                        sent.push(fr.to_string());
                        ok
                    }))
                }
                "closed" => {
                    p.closed(s[1].as_u64().expect("session"));
                    Value::Null
                }
                "hear" => {
                    let want = &step["got"];
                    let words = (!want["words"].is_null()).then(|| want["words"].clone());
                    let heard = p.hear(s[1].as_u64().expect("session"), words, dec(&s[3]));
                    json!({ "words": want["words"], "heard": heard.unwrap_or(Value::Null) })
                }
                _ => Value::Null,
            };
            same(&format!("{case} got"), &got, &step["got"]);
            same(&format!("{case} sent"), &json!(sent), &step["sent"]);
            let (healthy, epoch) = p.state();
            same(&format!("{case} state"), &json!({ "healthy": healthy, "epoch": epoch }), &step["state"]);
        }
    }
}

#[test]
fn yards_merchant() {
    let f = fixture();
    let m = &f["merchant"];
    for c in arr(m, "seeds") {
        let got = merchant::town_seed(dec(&c["m"]), dec(&c["salt"]));
        assert_eq!(Value::from(got), c["out"], "townSeed {c}");
    }
    for c in arr(m, "yardSeed") {
        assert_eq!(Value::from(merchant::yard_seed(dec(&c["m"]), Some(&c["k"]))), c["out"], "yardSeed {c}");
    }
    for c in arr(m, "named") {
        let t = c["t"].as_str().unwrap_or_default();
        assert_eq!(merchant::named_after(Some(&c["n"]), t), c["out"], "named {c}");
    }
    for c in arr(m, "yardName") {
        assert_eq!(merchant::yard_name(Some(&c["k"]), Some(&c["n"])), c["out"], "yardName {c}");
    }
    for c in arr(m, "counter") {
        let name = (!c["n"].is_null()).then_some(&c["n"]);
        same(&format!("counter {c}"), &merchant::yard_counter(Some(&c["k"]), Some(&c["r"]), name), &c["out"]);
    }
    for c in arr(m, "buys") {
        assert_eq!(merchant::yard_buys_item(Some(&c["k"]), Some(&c["it"])), c["out"], "buys {c}");
    }
    for c in arr(m, "rows") {
        let rows: Vec<Value> = merchant::yard_rows_for(Some(&c["k"]))
            .iter()
            .map(|(id, label)| json!({ "id": id, "label": label }))
            .collect();
        same(&format!("rows {c}"), &json!(rows), &c["out"]);
    }
    for c in arr(m, "key") {
        num_eq(&format!("key {c}"), merchant::yard_building_key(Some(&c["k"])), &c["out"]);
    }
    for (k, v) in m["groups"].as_object().expect("groups") {
        assert_eq!(merchant::yard_talk_group(k).map(Value::from), Some(v.clone()), "group {k}");
    }
    for c in arr(m, "directory") {
        same(&format!("directory {}", c["in"]), &json!(merchant::yard_directory_rows(Some(&c["in"]))), &c["out"]);
    }
    for c in arr(m, "valid") {
        assert_eq!(opt_str(merchant::valid_yard_kind(Some(&c["k"])).map(|k| k.key)), c["out"], "valid {c}");
    }
    let t = &m["text"];
    assert_eq!(merchant::YARD_TEXT_STEAL, t["steal"]);
    assert_eq!(merchant::YARD_TEXT_SHUT, t["shut"]);
    assert_eq!(merchant::yard_text_ask("Stable Master"), t["ask"]);
    assert_eq!(merchant::CARPENTER_STEAL_TEXT, t["carpenter"]);
}

#[test]
fn yards_shipyard() {
    let f = fixture();
    let s = &f["ship"];
    for c in arr(s, "spec") {
        let h = c["in"].as_i64().expect("hull");
        let g = shipyard::ship_spec(h);
        let w = &c["out"];
        let case = format!("spec {h}");
        assert_eq!(Value::from(g.hull), w["hull"], "{case}");
        assert_eq!(g.name, w["name"], "{case}");
        for (got, k) in [
            (g.length, "length"),
            (g.beam, "beam"),
            (g.crew, "crew"),
            (g.hands, "hands"),
            (g.guns, "guns"),
            (g.hull_hp, "hullHp"),
        ] {
            num_eq(&format!("{case} {k}"), got, &w[k]);
        }
        num_eq(&format!("{case} sailHp"), g.sail_hp, &w["sailHp"]);
        num_eq(&format!("{case} price"), g.price, &w["price"]);
        assert_eq!(g.barrels, w["barrels"], "{case}");
        assert_eq!(g.ram, w["ram"], "{case}");
        assert_eq!(g.parts, w["parts"], "{case}");
        assert_eq!(g.line, w["line"], "{case}");
    }
    for c in arr(s, "refit") {
        num_eq(&format!("refit {}", c["in"]), shipyard::refit_gold(Some(&c["in"])), &c["out"]);
    }
    for c in arr(s, "worth") {
        num_eq(&format!("worth {c}"), shipyard::ship_worth(Some(&c["in"]), dec(&c["share"])), &c["out"]);
    }
    for (key, online) in [("offline", false), ("online", true)] {
        let law = shipyard::CounterLaw { online, condition_prices: false };
        for c in arr(s, key) {
            let sk =
                shipyard::Skills { mercantile: dec(&c["s"]["mercantile"]), personality: dec(&c["s"]["personality"]) };
            let v = dec(&c["v"]);
            num_eq(&format!("{key} buy {c}"), shipyard::ship_buy_price(v, sk, law), &c["buy"]);
            num_eq(&format!("{key} sell {c}"), shipyard::ship_sale_price(v, sk, law), &c["sell"]);
        }
    }
    for c in arr(s, "refusal") {
        let i = &c["in"];
        let mut ask =
            shipyard::SaleAsk { at: i["where"].as_str().unwrap_or_default().to_string(), ..Default::default() };
        if let Some(b) = i["atPort"].as_bool() {
            ask.at_port = b;
        }
        if let Some(b) = i["crossed"].as_bool() {
            ask.crossed = b;
        }
        if let Some(b) = i["fighting"].as_bool() {
            ask.fighting = b;
        }
        ask.hold = i["hold"].as_f64().unwrap_or(0.0);
        ask.ashore = i["ashore"].as_f64().unwrap_or(0.0);
        ask.aboard = i["aboard"].as_f64().unwrap_or(0.0);
        assert_eq!(opt_str(shipyard::sale_refusal(&ask)), c["out"], "refusal {i}");
    }
    let t = &s["text"];
    assert_eq!(shipyard::shipyard_bought("The Gull", "Daggerfall"), t["bought"][0]);
    assert_eq!(shipyard::shipyard_bought("The Gull", ""), t["bought"][1]);
    assert_eq!(shipyard::shipyard_bought_parts("Rowboat parts"), t["parts"]);
    assert_eq!(shipyard::shipyard_heavy("Rowboat parts"), t["heavy"]);
    for (i, g) in [1_234_567.5, 0.0, 999.4].into_iter().enumerate() {
        assert_eq!(shipyard::shipyard_sold("The Gull", g), t["sold"][i]);
    }
    for (i, g) in [1_234_567.5, 12.0, 1000.0].into_iter().enumerate() {
        assert_eq!(shipyard::shipyard_short(g), t["short"][i]);
    }
    assert_eq!(shipyard::SHIPYARD_NOT_PORT, t["notPort"]);
    assert_eq!(shipyard::SHIPYARD_NO_SAIL, t["noSail"]);
    assert_eq!(shipyard::SHIPYARD_STEAL, t["steal"]);
    assert_eq!(shipyard::SHIPYARD_CROSSED, t["crossed"]);
    same("lines", &json!(shipyard::HULL_LINES), &s["lines"]);
}

#[test]
fn yards_records() {
    let f = fixture();
    let r = &f["records"];
    for c in arr(r, "ships") {
        same(&format!("ships {}", c["in"]), &json!(acts::yard_ships_of(Some(&c["in"]))), &c["ships"]);
        same(&format!("cargo {}", c["in"]), &Value::Object(acts::yard_cargo_of(Some(&c["in"]))), &c["cargo"]);
    }
    for c in arr(r, "shipOf") {
        let got = acts::yard_ship_of(Some(&c["in"]), Some(&c["u"])).unwrap_or(Value::Null);
        same(&format!("shipOf {c}"), &got, &c["out"]);
    }
    for c in arr(r, "crewOf") {
        num_eq(&format!("crewOf {}", c["in"]), acts::yard_crew_of(Some(&c["in"])), &c["out"]);
    }
    for c in arr(r, "recOf") {
        same(&format!("recOf {}", c["in"]), &acts::yard_rec_of(&c["in"]), &c["out"]);
    }
    for c in arr(r, "hullCrew") {
        num_eq(&format!("hullCrew {}", c["in"]), acts::hull_crew(Some(&c["in"])), &c["out"]);
    }
    for c in arr(r, "keyPixel") {
        let got = acts::key_pixel(Some(&c["in"]));
        match (got, c["out"].is_null()) {
            (None, true) => {}
            (Some((x, y)), false) => {
                num_eq(&format!("keyPixel x {}", c["in"]), x, &c["out"]["x"]);
                num_eq(&format!("keyPixel y {}", c["in"]), y, &c["out"]["y"]);
            }
            _ => panic!("keyPixel {}: got {got:?}, want {}", c["in"], c["out"]),
        }
    }
    for c in arr(r, "near") {
        let p = (dec(&c["p"]["x"]), dec(&c["p"]["y"]));
        assert_eq!(acts::port_near(Some(&c["place"]), p), c["out"], "near {c}");
    }
}

#[test]
fn yards_intents() {
    assert_eq!(acts::shipyard_buy_args(2.0).to_string(), r#"{"h":2}"#);
    assert_eq!(acts::shipyard_sell_args(7.0, 0.4567).to_string(), r#"{"u":7,"s":457}"#);
    assert_eq!(acts::shipyard_sell_args(7.0, f64::NAN).to_string(), r#"{"u":7,"s":1000}"#);
    assert_eq!(acts::shipyard_sell_args(7.0, -3.0).to_string(), r#"{"u":7,"s":0}"#);
    assert_eq!(acts::ship_refit_args(3.0, "guns").to_string(), r#"{"u":3,"l":"guns"}"#);
    let port = json!({ "key": "1200,600" });
    assert_eq!(
        acts::cargo_args(Some(&port), "fish", 4.0, 12.5).to_string(),
        r#"{"g":"fish","n":4,"p":12.5,"k":"1200,600"}"#
    );
    assert_eq!(acts::crew_args(None, 3.0, 2.0, 40.0).to_string(), r#"{"u":3,"n":2,"p":40,"k":""}"#);
    assert_eq!(
        acts::crew_args(Some(&json!({ "key": 5 })), 3.0, 2.0, 40.0).to_string(),
        r#"{"u":3,"n":2,"p":40,"k":"5"}"#
    );
}

#[test]
fn yards_home() {
    let f = fixture();
    for c in arr(&f, "lamps") {
        assert_eq!(Value::from(home::yard_lamp_slot(c["in"].as_str().unwrap_or_default())), c["out"], "lamp {c}");
    }
    let h = &f["home"];
    assert_eq!(home::yard_full(), h["full"]);
    assert_eq!(home::yard_hall_full(), h["hallFull"]);
    assert_eq!(home::YARD_TOO_HIGH, h["tooHigh"]);
    assert_eq!(home::YARD_OFF_LOT, h["offLot"]);
    assert_eq!(home::YARD_IN_HOUSE, h["inHouse"]);
    assert_eq!(home::YARD_ON_OTHER, h["onOther"]);
    assert_eq!(home::YARD_IN_HALL, h["inHall"]);
    assert_eq!(home::YARD_ON_ROAD, h["onRoad"]);
    for (i, r) in home::YARD_CANDLE_RECORDS.iter().enumerate() {
        num_eq("candles", *r, &h["candles"][i]);
    }
    assert_eq!(Value::from(home::YARD_LAMPS_MAX), h["lampsMax"]);
}
