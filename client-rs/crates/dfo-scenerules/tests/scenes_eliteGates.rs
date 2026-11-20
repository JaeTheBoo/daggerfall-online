//! The Elite Gates' scene rules against the JS: conformance/fixtures/scenerules/scenes_eliteGates.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::scenes::elite_gates::*;
use serde_json::{json, Value};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

#[test]
fn elite_gates_matches_js() {
    check("scenes_eliteGates.json", 450, |name, a| match name {
        "egBackOf" => eg_back_of(&a[0]).map_or(Value::Null, |b| {
            json!({ "b": b.b, "seed": b.seed, "op": num(b.op), "geo": num(b.geo), "ew": num(b.ew), "rh": b.rh,
                "h": num(b.h), "in": b.inside, "li": b.li.map(|l| l.map(num).to_vec()), "wf": num(b.wf) })
        }),
        "egRestVitals" => {
            let (m, fa) = eg_rest_vitals(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]));
            json!([num(m), num(fa)])
        }
        "egWitnessDamp" => {
            let cur = a[0].as_object().map(|o| EgWitness {
                p: v3(&o["p"]),
                v: v3(&o["v"]),
                who: o["who"].as_str().unwrap().to_string(),
            });
            let e = eg_witness_damp(cur, v3(&a[1]), f(&a[2]), a[3].as_str().unwrap());
            json!({ "p": e.p.map(num).to_vec(), "v": e.v.map(num).to_vec(), "who": e.who })
        }
        "egLifelineOf" => {
            let subs: Vec<&str> = a[2].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect();
            num(eg_lifeline_of(&a[0], a[1].as_str().unwrap(), &subs))
        }
        "egShieldBreach" => eg_shield_breach(&a[0], a[1].as_str(), &a[2], Some(&a[3])),
        "egToldAt" => {
            let feet = a[1].as_array().map(|p| [f(&p[0]), f(&p[1])]);
            eg_told_at(&a[0], feet).map_or(Value::Null, |p| json!([num(p[0]), num(p[1])]))
        }
        "egPlateY" => num(eg_plate_y(&a[0], [f(&a[1][0]), f(&a[1][1])])),
        "egPresenceOf" => num(eg_presence_of(a[0].as_str().unwrap())),
        "egGivenAt" => json!(eg_given_at(&a[0], v3(&a[1]), f(&a[2]), f(&a[3])).map(num).to_vec()),
        "egTouchedX" => num(eg_touched_x(&a[0], &a[1], a[2].as_str(), f(&a[3]))),
        "egChainMates" => json!(eg_chain_mates(&a[0], a[1].as_str().unwrap())),
        "egPhaseCard" => eg_phase_card(a[0].as_str().unwrap(), f(&a[1]), f(&a[2])).map_or(Value::Null, |p| {
            let mut o = json!({ "main": p.main, "sub": p.sub });
            if let Some(k) = p.kicker {
                o["kicker"] = k.into();
            }
            o
        }),
        _ => panic!("unknown case {name}"),
    });
}
