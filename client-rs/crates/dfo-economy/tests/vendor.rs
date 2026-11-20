//! Holds the house vendors' rules to the JS: conformance/fixtures/economy/vendor.json, written by
//! conformance/economy/vendor.mjs.

mod common;

use common::{cases, check, f, same};
use dfo_economy::vendor::{self as v, HouseAsk, HouseReply, VendorHouses, VendorWaypoint};
use serde_json::{json, Value};

fn steps(name: &str) -> Vec<Value> {
    cases("vendor_steps.json").into_iter().find(|c| c[0] == name).unwrap()[2].as_array().unwrap().clone()
}

#[test]
fn vendor_rules_match_js() {
    let refusals = [
        "vendor-only",
        "vendor-not-here",
        "vendor-gone",
        "vendor-not-yours",
        "vendor-stocked",
        "home-vendor-stocked",
        "bad-vendor",
        "vendor-full",
    ];
    let texts = [
        "boardEmpty",
        "searchEmpty",
        "stallEmpty",
        "ownEmpty",
        "reading",
        "cold",
        "boardTip",
        "noGold",
        "packEmpty",
        "stockTip",
    ];
    let page = ["noTraders", "noStock", "noSales", "noneFound", "noMatch", "cold", "reading", "look", "stays"];
    let map = |keys: &[&str], fun: fn(&str) -> Option<String>| -> Value {
        keys.iter().map(|k| (k.to_string(), json!(fun(k)))).collect::<serde_json::Map<_, _>>().into()
    };
    check("vendor.json", 70, |name, a| match name {
        "constants" => json!({
            "VENDOR_STATION": v::VENDOR_STATION, "VENDOR_LISTING_S": v::VENDOR_LISTING_S,
            "VENDOR_STOCK_SHOWN": v::VENDOR_STOCK_SHOWN, "VENDOR_STOCK_MAX": v::VENDOR_STOCK_MAX,
            "VENDOR_BOARD_SHOWN": v::VENDOR_BOARD_SHOWN, "VENDOR_QUERY_MAX": v::VENDOR_QUERY_MAX,
            "VENDOR_COLD_LINE": v::VENDOR_COLD_LINE, "VENDOR_REFUSAL_WORDS": map(&refusals, v::vendor_refusal_words),
            "VENDOR_HOUSES_READ_S": v::VENDOR_HOUSES_READ_S, "VENDOR_HOUSES_RETRY_S": v::VENDOR_HOUSES_RETRY_S,
            "VENDOR_HOUSES_HUNG_S": v::VENDOR_HOUSES_HUNG_S, "VENDOR_TEXT": map(&texts, v::vendor_text),
            "VENDOR_PAGE_TEXT": map(&page, v::vendor_page_text),
        }),
        "takings" => json!(v::vendor_page_takings(f(&a[0]))),
        "vendorOf" => v::vendor_of(&a[0]).map_or(Value::Null, |r| json!({ "map": r.map, "id": r.id })),
        "sameVendor" => {
            let (x, y) = (v::vendor_of(&a[0]), v::vendor_of(&a[1]));
            json!(v::same_vendor(x.as_ref(), y.as_ref()))
        }
        "vendorQuery" => json!(v::vendor_query(a[0].as_str())),
        "vendorSearch" => {
            let rows = a[0].as_array().unwrap();
            let name_of =
                |it: Option<&Value>| it.and_then(|i| i.get("name")).and_then(Value::as_str).unwrap_or("").to_string();
            let town_of = |m: f64| format!("Town{m}");
            json!(v::vendor_search(rows, a[1].as_str(), &name_of, &town_of))
        }
        "standsText" => json!(v::stands_text(f(&a[0]), f(&a[1]))),
        "pageLeftText" => json!(v::page_left_text(f(&a[0]), f(&a[1]))),
        "pageAgoText" => json!(v::page_ago_text(f(&a[0]), f(&a[1]))),
        other => panic!("no case {other}"),
    });
}

#[test]
fn waypoint_matches_js() {
    let mut w = VendorWaypoint::default();
    for (i, s) in steps("waypoint").iter().enumerate() {
        let op = s["op"].as_array().unwrap();
        let result = match op[0].as_str().unwrap() {
            "start" => Value::Null,
            "set" => json!(w.set(
                f(&op[1]),
                f(&op[2]),
                op.get(3).and_then(Value::as_str).unwrap_or(""),
                op.get(4).and_then(Value::as_str).unwrap_or("")
            )),
            _ => {
                w.clear();
                Value::Null
            }
        };
        let wp = w.wp.as_ref().map_or(
            Value::Null,
            |p| json!({ "map": p.map, "buildingKey": p.building_key, "owner": p.owner, "town": p.town }),
        );
        let probes = [(100.0, 7.0), (-4_294_967_196.0, 7.0), (100.0, 8.0), (100.0, 7.0), (200.0, 7.0)];
        let got = json!({
            "op": s["op"], "result": result, "wp": wp, "version": w.version, "key": w.key(),
            "is": probes.iter().map(|(m, k)| w.is_waypoint(*m, *k)).collect::<Vec<_>>(),
            "label": [w.label(""), w.label("Ann")],
        });
        assert!(same(&got, s), "step {i}\n  js:   {s}\n  rust: {got}");
    }
}

#[test]
fn houses_match_js() {
    let mut h = VendorHouses::default();
    let mut open = true;
    let mut pending: Vec<(u64, HouseAsk)> = Vec::new();
    let mut next = 0;
    let probes = [(100.0, 7.0), (200.0, 3.0), (4_294_967_396.0, 7.0), (100.0, 8.0), (5000.0, 1.0)];
    for (i, s) in steps("houses").iter().enumerate() {
        let op = s["op"].as_array().unwrap();
        match op[0].as_str().unwrap() {
            "ensure" => {
                if let Some(ask) = h.ensure(f(&op[1]), f(&op[2]), f(&op[3]), true) {
                    if ask.region == 66 {
                        // the JS reader throws for this region: a failed read
                        h.answer(ask, HouseReply::Failed);
                    } else {
                        pending.push((next, ask));
                        next += 1;
                    }
                }
            }
            "answer" => {
                let id = op[1].as_u64().unwrap();
                let at = pending.iter().position(|(n, _)| *n == id).unwrap();
                let (_, ask) = pending.remove(at);
                let reply = match (op[2].as_str().unwrap(), op.get(3)) {
                    ("reject", _) => HouseReply::Failed,
                    (_, Some(Value::Null)) | (_, None) => HouseReply::Shut,
                    (_, Some(r)) => HouseReply::Answer(r),
                };
                h.answer(ask, reply);
            }
            "open" => open = op[1] == true,
            _ => {}
        }
        let got = json!({
            "op": s["op"], "version": h.version,
            "asks": pending.iter().map(|(n, a)| json!([a.region, n])).collect::<Vec<_>>(),
            "is": probes.iter().map(|(m, k)| h.is_vendor_house(*m, *k, open)).collect::<Vec<_>>(),
        });
        assert!(same(&got, s), "step {i}\n  js:   {s}\n  rust: {got}");
    }
}
