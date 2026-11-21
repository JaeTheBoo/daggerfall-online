//! src/systems/travel/travelGovernor.js and src/systems/travel/travelPorts.js against the JS:
//! conformance/fixtures/rulesc/a_travel_governor.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::travel::governor as g;
use dfo_rulesc::systems::travel::ports as p;
use serde_json::{json, Value};

fn owed(v: &Value) -> Vec<[f64; 2]> {
    v.as_array().map_or(Vec::new(), |a| a.iter().map(|o| [f(&o[0]), f(&o[1])]).collect())
}

fn feet(v: &Value) -> Option<(f64, f64)> {
    (!v.is_null()).then(|| (f(&v["x"]), f(&v["z"])))
}

fn id(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

#[test]
fn travel_governor() {
    common::check("a_travel_governor.json", 100, |name, a| match name {
        "consts" => json!([
            g::TV_GOV_HOLD_S,
            g::TV_GOV_SETTLE_S,
            g::TV_GOV_CLEAR_S,
            g::TV_GOV_STEP,
            g::TV_GOV_FLOOR,
            g::TV_GOV_LEAD_S
        ]),
        "stepDown" => num(g::step_down(f(&a[0]))),
        "governor" => {
            let mut gov = g::LoadGovernor::new(f(&a[0]));
            let frames = common::cases("a_travel_governor.json")
                .into_iter()
                .find(|c| c[0] == "governor" && c[1] == Value::Array(a.to_vec()))
                .unwrap()[2]
                .clone();
            let mut out = Vec::new();
            for fr in frames.as_array().unwrap() {
                let q = &fr[0];
                if q == "reset" {
                    gov.reset();
                    out.push(json!(["reset", null, num(gov.ceiling)]));
                    continue;
                }
                let ow = (!q["owed"].is_null()).then(|| owed(&q["owed"]));
                let frame = g::GovFrame {
                    unbuilt: f(&q["unbuilt"]),
                    requested: f(&q["requested"]),
                    owed: ow.as_deref(),
                    feet: feet(&q["feet"]),
                    speed_mps: f(&q["speedMps"]),
                };
                let got = gov.step(f(&q["dt"]), &frame);
                out.push(json!([q, num(got), num(gov.ceiling)]));
            }
            Value::Array(out)
        }
        "governorDefault" => {
            let mut gov = g::LoadGovernor::new(100.0);
            let c = gov.ceiling;
            let a1 = gov.step(1.0, &g::GovFrame::default());
            let a2 = gov.step(1.0, &g::GovFrame::default());
            json!([num(c), num(a1), num(a2)])
        }
        "viewReach" => num(g::view_reach(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]))),
        "unbuiltAround" => {
            let mut out = vec![[9.0, 9.0]];
            let built = |x: f64, y: f64| (x as i64 * 3 + y as i64 * 5) % 4 != 0;
            let n = g::unbuilt_around((f(&a[0]), f(&a[1])), f(&a[2]), &built, Some(&mut out));
            json!([n, out.iter().map(|[x, y]| json!([num(*x), num(*y)])).collect::<Vec<_>>()])
        }
        "unbuiltCount" => json!({ "gen": -1, "x": "#num:NaN", "y": "#num:NaN", "r": -1, "n": 0, "owed": [] }),
        "owedMetres" => num(g::owed_metres(feet(&a[0]), &owed(&a[1]))),
        "leadCap" => num(g::lead_cap(f(&a[0]), f(&a[1]), f(&a[2]))),
        "travellerPace" => num(g::traveller_pace(id(&a[0]), f(&a[1]))),
        "portTables" => json!([p::PORT_LOCATION_IDS_MAIN.to_vec(), p::PORT_LOCATION_IDS_EXTRAS.to_vec()]),
        "maskMapId" => id(&a[0]).map_or(Value::Null, |m| json!(p::mask_map_id(m))),
        "hasPort" => json!(p::has_port(id(&a[0]))),
        "hasPortFor" => {
            let seat = |m: f64| m == 1.0 || m == 2f64.powi(31) + 443401.0 + 7.0;
            json!(p::has_port_for(id(&a[0]), Some(&seat)))
        }
        "hasPortForCleared" => json!(p::has_port_for(id(&a[0]), None)),
        _ => panic!("unknown case {name}"),
    });
}
