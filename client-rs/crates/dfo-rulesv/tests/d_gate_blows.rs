//! gateHost.js's blows on my feet against the JS (conformance/rulesv/d_gate_blows.mjs).
mod common;

use std::collections::HashMap;

use common::{cases, check, f, num};
use serde_json::{json, Value};

use dfo_events::gate::strike::HostAtk;
use dfo_rulesv::gate_blows::*;

#[test]
fn gate_blows() {
    let all = cases("d_gate_blows.json");
    let centre: Vec<f64> =
        all.iter().find(|c| c[0] == "centre").unwrap()[2].as_array().unwrap().iter().map(f).collect();
    let cue_table = all.iter().find(|c| c[0] == "cues").unwrap()[2].clone();
    check("d_gate_blows.json", 40, |name, a| match name {
        "centre" => json!(centre.iter().map(|x| num(*x)).collect::<Vec<_>>()),
        "cues" => cue_table.clone(),
        "court" => {
            let mut marks: HashMap<i64, BlowMarks> = HashMap::new();
            let mut out = Vec::new();
            for inp in a[0].as_array().unwrap() {
                let t = f(&inp["t"]);
                let feet = !inp["feet"].is_null();
                let health = (!inp["me"].is_null()).then(|| f(&inp["me"]["health"]));
                let me = standing(feet, health, inp["fell"] == true, !inp["wrath"].is_null())
                    .then(|| (f(&inp["feet"][0]) - centre[0], f(&inp["feet"][2]) - centre[2]));
                let mut cues = Vec::new();
                let mut lands = Vec::new();
                for ad in inp["ads"].as_array().unwrap() {
                    let k = f(&ad["k"]);
                    let atk = ad.get("atk").filter(|v| !v.is_null()).map(|v| HostAtk {
                        at: f(&v["at"]),
                        x: f(&v["x"]),
                        z: f(&v["z"]),
                    });
                    let step = marks.entry(f(&ad["i"]) as i64).or_default().step(atk.as_ref(), k, t, me);
                    let place = |a: &HostAtk| json!([num(centre[0] + a.x), num(centre[1] + 1.0), num(centre[2] + a.z)]);
                    let cue = |w: &str| cue_table[k as usize][w].clone();
                    if let Some(a) = &atk {
                        if step.windup {
                            cues.push(json!([cue("windup"), place(a)]));
                        }
                        if step.land {
                            cues.push(json!([cue("land"), place(a)]));
                        }
                    }
                    if step.hit {
                        lands.push(num(k));
                    }
                }
                out.push(json!({ "cues": cues, "lands": lands }));
            }
            Value::Array(out)
        }
        other => panic!("unknown case {other}"),
    });
}
