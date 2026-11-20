//! A passage against the JS: conformance/fixtures/sysb/naval_passage.json.

mod common;

use common::{check, f, num};
use dfo_sysb::naval::passage::*;
use serde_json::{json, Value};

fn pt(v: &Value) -> (f64, f64) {
    (f(&v[0]), f(&v[1]))
}
fn opt(v: &Value) -> Option<&str> {
    v.as_str()
}

#[test]
fn naval_passage_matches_js() {
    let w = dfo_society::guild_words::English;
    let ports: Vec<PassagePort> = [
        ("a", "Daggerfall", 207.0, 213.0),
        ("b", "Wayrest", 800.0, 180.0),
        ("c", "Sentinel", 300.0, 420.0),
        ("d", "windhelm", 1500.0, -300.0),
        ("e", "Windhelm", 1500.0, -300.0),
        ("f", "", 10.0, 10.0),
        ("g", "Anvil", 1200.0, 900.0),
        ("h", "Bravil", 1300.0, 1000.0),
        ("i", "Near", 209.0, 215.0),
    ]
    .iter()
    .map(|(k, n, x, y)| PassagePort { key: k.to_string(), name: n.to_string(), px: *x, py: *y })
    .collect();
    check("naval_passage.json", 700, |name, a| match name {
        "passagePixels" => num(passage_pixels(pt(&a[0]), pt(&a[1]))),
        "passageFare" => num(passage_fare(pt(&a[0]), pt(&a[1]))),
        "passageWind" => json!(passage_wind(pt(&a[0]), pt(&a[1]))),
        "voyageSails" => {
            let kinds: Option<Vec<String>> =
                a[2].as_array().map(|k| k.iter().map(|s| s.as_str().unwrap().to_string()).collect());
            json!(voyage_sails(pt(&a[0]), pt(&a[1]), kinds.as_deref()))
        }
        "passageDestinations" => {
            let set: Option<Vec<String>> =
                a[2].as_array().map(|k| k.iter().map(|s| s.as_str().unwrap().to_string()).collect());
            let known = |p: &PassagePort| set.as_ref().is_none_or(|s| s.contains(&p.key));
            let r = passage_destinations(&ports, pt(&a[0]), a[1].as_str(), &known);
            Value::Array(r.iter().map(|d| json!([d.port, num(d.fare), d.bearing, num(d.pixels)])).collect())
        }
        "charterRecord" => charter_record(&a[0]).unwrap_or(Value::Null),
        "hint" => json!(hint_text(&w, opt(&a[0]))),
        "ask" => json!(ask_text(&w, opt(&a[0]), "Wayrest", 120.0, 1234567.0)),
        "askWrit" => json!(ask_writ_text(&w, opt(&a[0]), "Wayrest")),
        "bookedWrit" => json!(booked_writ_text(&w, opt(&a[0]), "Wayrest")),
        "booked" => json!(booked_text(&w, opt(&a[0]), opt(&a[1]), 75.0, "Wayrest")),
        "comesIn" => json!(comes_in_text(&w, opt(&a[0]), "Anvil")),
        "madeFast" => json!(made_fast_text(&w, opt(&a[0]), "Anvil")),
        "ended" => json!(ended_text(&w, opt(&a[0]))),
        "row" => json!(row_text(&w, "Anvil", a[1].as_str().unwrap(), 1250.0, a[0].as_bool().unwrap())),
        "plain" => json!(plain_text(&w, a[0].as_str().unwrap())),
        "poor" => json!(poor_text(&w, 1500.0)),
        "helm" => json!(helm_text(&w, "Anvil")),
        "stuck" => json!(stuck_text(&w, "Anvil")),
        "holds" => json!(holds_text(&w, "Anvil")),
        _ => panic!("unknown case {name}"),
    });
}
