//! The Eltheric Ocean's ships and legends against the JS: conformance/fixtures/rulesc/b_ether_ships.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::naval::ether_ships as s;
use serde_json::{json, Value};

fn legend(v: &Value) -> &'static s::Legend {
    s::legend_by_id(v.as_str().unwrap()).unwrap()
}

fn opt(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(f(v))
    }
}

#[test]
fn ether_ships() {
    common::check("b_ether_ships.json", 390, |name, a| match name {
        "etherShipNames" => {
            let (n, c) = s::ether_ship_names(a[0].as_str(), a[1].as_str(), f(&a[2]), a[3].as_str().unwrap_or(""));
            json!([n, c])
        }
        "etherFlagOf" => json!(s::ether_flag_of(a[0].as_str())),
        "etherFactionWeights" => {
            let (p, m) = s::ether_faction_weights(a[0].as_f64(), a[1].as_bool().unwrap());
            json!([num(p), num(m)])
        }
        "hauntOf" => {
            let (x, y) = s::haunt_of(legend(&a[0]));
            json!([num(x), num(y)])
        }
        "legendByIdOfClass" => json!([
            s::legend_by_id(a[0].as_str().unwrap()).map(|l| l.id),
            s::legend_of_class(a[1].as_str()).map(|l| l.id)
        ]),
        "legendAt" => json!(s::legend_at(f(&a[0]), f(&a[1])).map(|l| l.id)),
        "legendAbroad" => json!(s::legend_abroad(Some(legend(&a[0])), a[1].as_bool().unwrap())),
        "rumourOf" => {
            let from = (f(&a[1][0]), f(&a[1][1]));
            json!(s::rumour_of(legend(&a[0]), from, opt(&a[2]), f(&a[3])))
        }
        "legendSails" => json!(s::legend_sails(opt(&a[0]), f(&a[1]))),
        "compassPoint" => json!(s::compass_point(f(&a[0]), f(&a[1]))),
        _ => panic!("unknown case {name}"),
    });
}
