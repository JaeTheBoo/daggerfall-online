//! src/scenes/caravanHost.js createCaravanHost `offers` and `nextStop` against the real host
//! (conformance/dfo-rulesl/d_caravan.mjs).
mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesl::caravan::{caravan_offer, next_stop, DoorRead};
use dfo_ui_world::caravan::caravan_rows;

#[test]
fn d_caravan() {
    check("d_caravan.json", 500, |name, a| match name {
        "offers" => {
            let i = &a[0];
            let b = |k: &str| i[k].as_bool().unwrap();
            let r = DoorRead {
                leads: b("leads"),
                keeps: b("keeps"),
                robbed: b("robbed"),
                contract: i["contract"].as_str(),
                trip: i["trip"].as_str().unwrap(),
                offer: b("offer"),
                pay: f(&i["pay"]),
                online: b("online"),
                door: b("door"),
                free: b("free"),
                t: f(&i["t"]),
                out_t1: f(&i["outT1"]),
            };
            let offer = caravan_offer(&r);
            let rows = offer.as_ref().map(caravan_rows).unwrap_or_default();
            let opened = !rows.is_empty();
            let until = offer
                .filter(|o| o.may_travel)
                .map(|_| next_stop(r.t, r.out_t1, if i["enc"].is_null() { None } else { Some(f(&i["enc"])) }));
            json!({
                "opened": opened,
                "rows": if opened { json!(rows.iter().map(|x| x.label.clone()).collect::<Vec<_>>()) } else { Value::Null },
                "until": until,
            })
        }
        _ => panic!("unknown case {name}"),
    });
}
