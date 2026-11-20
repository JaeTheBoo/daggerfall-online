//! Holds `dfo_sea::cargo` to src/systems/naval/tradeGoods.js and `dfo_sea::yard` to src/systems/naval/navalYard.js, bit for bit
//! (`fixtures/sea-cargo/`, written by `conformance/sea-cargo.fixture.mjs`).
mod common;

use common::*;
use dfo_items::{Item, ItemRules};
use dfo_sea::cargo::*;
use dfo_sea::yard::*;
use serde_json::{json, Value};

fn load_cargo(file: &str) -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/sea-cargo/").to_string() + file;
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e} (run `node conformance/sea-cargo.fixture.mjs` in client-rs first)"));
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A number as `enc` writes it.
fn enc(x: f64) -> Value {
    if x.is_nan() {
        json!("NaN")
    } else if x == f64::INFINITY {
        json!("Inf")
    } else if x == f64::NEG_INFINITY {
        json!("-Inf")
    } else if x == 0.0 && x.is_sign_negative() {
        json!("-0")
    } else {
        dfo_sea::js::num(x)
    }
}

fn port_of(v: &Value) -> Port {
    Port { key: s(v, "key").unwrap_or_default(), crown: s(v, "crown"), ether: b(v, "ether") }
}

fn strs(v: &[&str]) -> Value {
    json!(v)
}

#[test]
fn tables() {
    let t = load_cargo("tables.json");
    let book = ItemRules::default().book;
    let goods = t["goods"].as_array().unwrap();
    assert_eq!(goods.len(), GOODS.len());
    for (i, (g, js)) in GOODS.iter().zip(goods).enumerate() {
        let mut want = json!({ "id": g.id, "name": g.name, "unit": g.unit, "units": g.units, "base": g.base,
            "kg": g.kg, "icon": g.icon });
        if g.ether {
            want["ether"] = json!(true);
        }
        assert_same(&want, js, g.id);
        assert_eq!(good_template(g.id), Some(GOODS_TEMPLATE + i as i64));
        assert_eq!(good_of_template(Some((GOODS_TEMPLATE + i as i64) as f64)).map(|x| x.id), Some(g.id));
    }
    assert!(good_of_template(Some(GOODS_TEMPLATE as f64 + 11.0)).is_none());
    assert!(good_of_template(Some(GOODS_TEMPLATE as f64 + 0.5)).is_none());
    // the goods' rows are dfo-items' book's own: every field the JS registers, the same
    for row in t["rows"].as_array().unwrap() {
        let r = book.by_index(f(row, "index")).expect("a good's row in the book");
        assert_eq!(r.name.as_deref(), row["name"].as_str());
        assert_eq!(r.base_weight, f(row, "baseWeight"));
        assert_eq!(r.base_price, f(row, "basePrice"));
        assert_eq!(r.hit_points, f(row, "hitPoints"));
        assert_eq!(r.rarity, of(row, "rarity"));
        assert_eq!(r.world_texture_archive, of(row, "worldTextureArchive"));
        assert_eq!(r.world_texture_record, of(row, "worldTextureRecord"));
        assert_eq!(r.stackable, Some(true));
    }
    bits(store_price(), &t["storePrice"], "STORE_PRICE");
    bits(SAIL_WORK, &t["sailWork"], "SAIL_WORK");
    for id in YARD_ORDER {
        bits(yard_price(id).unwrap(), &t["yardPrice"][id], id);
    }
}

#[test]
fn exchange() {
    let t = load_cargo("exchange.json");
    for h in t["hashes"].as_array().unwrap() {
        assert_eq!(hash_key(h[0].as_str().unwrap()) as f64, dec(&h[1]), "hashKey {}", h[0]);
    }
    let ids: Vec<&str> = GOODS.iter().map(|g| g.id).chain(["crew", "nope"]).collect();
    for c in t["ports"].as_array().unwrap() {
        let p = port_of(&c["port"]);
        let (makes, wants) = port_trade(&p);
        assert_same(&strs(&makes), &c["makes"], "makes");
        assert_same(&strs(&wants), &c["wants"], "wants");
        assert_eq!(crew_stand_of(&p).as_str(), c["crew"], "crew {p:?}");
        assert_eq!(isle_good(&p), c["isle"], "isle {p:?}");
        let stands: Vec<&str> = ids.iter().map(|id| stand_of(&p, id).as_str()).collect();
        assert_same(&strs(&stands), &c["stands"], "stands");
    }
    for c in t["prices"].as_array().unwrap() {
        let p = port_of(&c["port"]);
        let id = c["id"].as_str().unwrap();
        let got = price_of(&p, id, dec(&c["day"]));
        let js = &c["price"];
        match got {
            None => assert!(js.is_null(), "{id}"),
            Some(r) => {
                assert_eq!(r.id, js["id"]);
                assert_eq!(r.stand.as_str(), js["stand"]);
                bits(r.mid, &js["mid"], "mid");
                bits(r.sell, &js["sell"], "sell");
                bits(r.buy, &js["buy"], "buy");
            }
        }
    }
    for c in t["boards"].as_array().unwrap() {
        let p = port_of(&c["port"]);
        let town = (!c["town"].is_null()).then(|| Town { ask: f(&c["town"], "ask"), pay: f(&c["town"], "pay") });
        let rows = exchange_of(&p, f(c, "day"), &c["dealt"], dec(&c["edge"]), town, b(c, "crew"));
        let rust: Vec<Value> = rows
            .iter()
            .map(|r| {
                json!({ "id": r.id, "name": r.name, "unit": r.unit, "units": r.units, "kg": enc(r.kg),
                    "stand": r.stand.as_str(), "sell": enc(r.sell), "buy": enc(r.buy), "exotic": r.exotic,
                    "sells": enc(r.sells), "buys": enc(r.buys) })
            })
            .collect();
        assert_same(&Value::Array(rust), &c["rows"], &format!("board {}", c["port"]));
    }
}

fn items_of(v: &Value) -> Vec<Item> {
    v.as_array().unwrap().iter().map(|x| Item::from_value(x).unwrap()).collect()
}

#[test]
fn hold() {
    let t = load_cargo("hold.json");
    let rules = ItemRules::default();
    for c in t["mints"].as_array().unwrap() {
        let got = mint_good(&rules, c["id"].as_str().unwrap(), f(c, "n"));
        match got {
            None => assert!(c["item"].is_null()),
            Some(it) => {
                assert_same(&it.to_value(), &c["item"], "mint");
                // the key order as the JS writes it
                let keys: Vec<&String> = it.0.keys().collect();
                let js: Vec<&String> = c["item"].as_object().unwrap().keys().collect();
                assert_eq!(keys, js);
            }
        }
    }
    for c in t["holds"].as_array().unwrap() {
        let mut items = items_of(&c["items"]);
        let id = c["id"].as_str().unwrap();
        bits(good_in(&items, id), &c["have"], "goodIn");
        bits(goods_weight(&items), &c["weight"], "goodsWeight");
        bits(take_good(&mut items, id, dec(&c["n"])), &c["took"], "takeGood");
        let after: Vec<Value> = items.iter().map(Item::to_value).collect();
        assert_same(&Value::Array(after), &c["after"], "after");
    }
}

fn damage_of(v: &Value) -> Damage {
    Damage {
        hull: f(v, "hull"),
        max_hull: f(v, "maxHull"),
        sail: f(v, "sail"),
        max_sail: f(v, "maxSail"),
        crew: f(v, "crew"),
        max_crew: f(v, "maxCrew"),
    }
}

#[test]
fn shipyard() {
    for c in load_cargo("yard.json").as_array().unwrap() {
        let d = damage_of(&c["d"]);
        let (barrels, gold, discount) = (f(c, "barrels"), f(c, "gold"), f(c, "discount"));
        let o = yard_offer(&d, barrels, gold, discount);
        let rows: Vec<Value> = o
            .rows
            .iter()
            .map(|r| {
                json!({ "id": r.id, "missing": enc(r.missing), "price": enc(r.price), "whole": enc(r.whole),
                    "afford": enc(r.afford), "cost": enc(r.cost) })
            })
            .collect();
        let offer = json!({ "rows": rows, "whole": enc(o.whole), "gold": enc(o.gold) });
        assert_same(&offer, &c["offer"], "yardOffer");
        let all: Vec<Value> = yard_all(&d, barrels, gold, discount)
            .iter()
            .map(|(id, n, cost)| json!({ "id": id, "n": enc(*n), "cost": enc(*cost) }))
            .collect();
        assert_same(&Value::Array(all), &c["all"], "yardAll");

        let (dt, crewed, share, scale) = (f(c, "dt"), b(c, "crewed"), f(c, "crewShare"), f(c, "scale"));
        let (hull, sail) = field_mend(&d, dt, crewed, share, scale);
        bits(hull, &c["mend"]["hull"], "mend hull");
        bits(sail, &c["mend"]["sail"], "mend sail");
        let r = sea_repair(&d, dt, crewed, share, scale, f(c, "budget"));
        bits(r.hull, &c["repair"]["hull"], "repair hull");
        bits(r.sail, &c["repair"]["sail"], "repair sail");
        bits(r.work, &c["repair"]["work"], "repair work");
        let p = paid_damage(&d, b(c, "free"));
        for (k, x) in [("hull", p.hull), ("maxHull", p.max_hull), ("sail", p.sail), ("maxSail", p.max_sail)] {
            bits(x, &c["paid"][k], &format!("paid {k}"));
        }
        assert_eq!(wants_repair(&d), b(c, "wants"));
        bits(work_to_whole(&d), &c["work"], "workToWhole");
        bits(stores_to_whole(&d), &c["stores"], "storesToWhole");
        bits(grog_price(d.crew), &c["grog"], "grogPrice");

        let pv = &c["prov"];
        let (rows, purse) = provision_offer(&Provisions {
            stores: f(pv, "stores"),
            stock: of(pv, "stock").unwrap_or(STORES_STOCK),
            morale: of(pv, "morale"),
            crew: f(pv, "crew"),
            crewed: b(pv, "crewed"),
            gold: f(pv, "gold"),
            grog_today: b(pv, "grogToday"),
        });
        let rows: Vec<Value> = rows
            .iter()
            .map(|r| {
                let mut v = json!({ "id": r.id, "missing": enc(r.missing), "price": enc(r.price),
                    "whole": enc(r.whole), "afford": enc(r.afford), "have": enc(r.have), "cost": enc(r.cost) });
                if let Some(d) = r.drunk {
                    v["drunk"] = json!(d);
                }
                v
            })
            .collect();
        assert_same(&json!({ "rows": rows, "gold": enc(purse) }), &c["provisions"], "provisionOffer");
    }
}
