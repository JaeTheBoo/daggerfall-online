//! src/systems/travel/travelThreat.js against the JS: conformance/fixtures/rulesf/b_travel_threat.json.

mod common;

use common::{f, num};
use dfo_rulesf::systems::travel::travel_threat as tt;
use serde_json::{json, Value};

fn heading(v: &Value) -> Option<(f64, f64)> {
    v.as_object().map(|o| (f(&o["x"]), f(&o["z"])))
}

#[test]
fn travel_threat_matches_js() {
    common::check("b_travel_threat.json", 400, |name, a| match name {
        "consts" => json!([tt::THREAT_WARN_S, tt::JOURNEY_FOE_PACE]),
        "reach" => num(tt::metres_to_reach(f(&a[0]), f(&a[1]), f(&a[2]), heading(&a[3]))),
        "step" => num(tt::threat_step(f(&a[0]))),
        "paced" => num(tt::foe_paced(f(&a[0]), f(&a[1]), None)),
        "rate" => num(tt::foe_rate(None, f(&a[1]), None)),
        "cap" => {
            let threats: Vec<tt::Threat> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| tt::Threat {
                    dx: f(&t["dx"]),
                    dz: f(&t["dz"]),
                    reach: f(&t["reach"]),
                    chasing: t["chasing"] == json!(true),
                    mps: f(&t["mps"]),
                    holds: f(&t["holds"]),
                })
                .collect();
            let c = tt::threat_cap(&threats, heading(&a[1]), f(&a[2]), f(&a[3]));
            json!([num(c.cap), c.threat, num(c.metres), c.held, num(tt::foe_rate(Some(&c), f(&a[4]), None))])
        }
        _ => panic!("{name}"),
    });
}
