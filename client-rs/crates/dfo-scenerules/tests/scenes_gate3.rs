//! The Sundering's Flame against the JS: conformance/fixtures/scenerules/scenes_gate3.json.

mod common;

use common::{check, f, num, same};
use dfo_events::gate::brain::AtkWord;
use dfo_scenerules::scenes::gate::gate_flame::{flame_blow, half_name, GateFlame, SunderWord};
use serde_json::{json, Value};

fn atk_of(v: &Value) -> Option<AtkWord> {
    v.is_object().then(|| AtkWord {
        i: f(&v["i"]),
        a: f(&v["a"]),
        at: f(&v["at"]),
        x: f(&v["x"]),
        z: f(&v["z"]),
        yw: f(&v["yw"]),
        tg: v["tg"].as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect(),
        pk: None,
    })
}

fn scenario(ops: &[Value]) {
    let mut fl = GateFlame::default();
    for (n, o) in ops.iter().enumerate() {
        let (a, want) = (&o[0], &o[1]);
        if a[0] == "reset" {
            fl.reset();
            continue;
        }
        let sd = a[1].is_object().then(|| SunderWord {
            md: a[1]["md"].as_array().map(|m| m.iter().map(|s| s.as_str().unwrap().to_string()).collect()),
            atk: atk_of(&a[1]["atk"]),
            kn: [f(&a[1]["kn"][0]), f(&a[1]["kn"][1])],
            rj: f(&a[1]["rj"]),
        });
        let feet = a[4].as_array().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]);
        let got = fl.frame(sd.as_ref(), a[2] == json!(true), f(&a[3]), feet, a[5] == json!(true), "Lord Ruhn");
        let got = json!([got.said, got.landed]);
        assert!(same(&got, want), "op {n} {a}: rust {got}, js {want}");
    }
}

#[test]
fn scenes_gate3_matches_js() {
    check("scenes_gate3.json", 270, |name, a| match name {
        "halfName" => json!(half_name(f(&a[0]) as usize, a[1].as_str().unwrap(), a[2].as_str().unwrap())),
        "flameBlow" => {
            let b = |v: &Value| v == &json!(true);
            json!(flame_blow(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]), b(&a[5]), b(&a[6]), b(&a[7])).map(num))
        }
        "flameScenario" => {
            scenario(a[0].as_array().unwrap());
            Value::Null
        }
        k => panic!("unknown case {k}"),
    });
}
