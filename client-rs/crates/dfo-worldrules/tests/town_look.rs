//! A town's building set past the Bay against the JS: conformance/fixtures/wrules/town_look.json.

mod common;

use common::{check, f, num};
use dfo_worldrules::town_look as t;
use serde_json::{json, Value};

fn opt_base(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

#[test]
fn town_look_matches_js() {
    check("town_look.json", 150, |name, a| match name {
        "tables" => json!([
            t::TOWN_LOOK.iter().map(|e| json!([e.0, num(e.1), e.2])).collect::<Vec<_>>(),
            t::TOWN_LOOK_ZONES.iter().map(|e| json!([e.0, num(e.1), e.2])).collect::<Vec<_>>()
        ]),
        "townLookBase" => t::town_look_base(a[0].as_str(), a[1].as_str()).map_or(Value::Null, num),
        "withTownLook" => t::with_town_look(&a[0], opt_base(&a[1])),
        "townClimateAt" => t::town_climate_at(&a[2], a[3].as_str(), a[4].as_str()),
        _ => panic!("unknown case {name}"),
    });
}
