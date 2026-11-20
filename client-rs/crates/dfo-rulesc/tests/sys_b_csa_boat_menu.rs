//! A boat's one menu against the JS: conformance/fixtures/rulesc/b_csa_boat_menu.json. The made boat's nodes are the
//! conformance part's, in its walk's order.

mod common;

use common::{f, num};
use dfo_rulesc::systems::come_sail_away::boat_menu as m;
use serde_json::{json, Value};

const NAMES: [Option<&str>; 11] = [
    Some("root"),
    Some("hull#5"),
    Some("wheel#1"),
    Some("wheel2#1"),
    Some("plank#2"),
    Some("hold#3"),
    Some("door#7"),
    Some("door#7"),
    Some("x"),
    Some("status#4"),
    None,
];
const POS: [[f64; 3]; 11] = [
    [0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0],
    [0.0, 2.0, -3.0],
    [0.0, 2.0, 3.0],
    [2.0, 0.0, 0.0],
    [0.0, -1.0, 1.0],
    [1.0, 1.0, 1.0],
    [-1.0, 1.0, -1.0],
    [9.0, 9.0, 9.0],
    [0.0, 3.0, 0.0],
    [0.0, 0.0, 0.0],
];

fn children(n: &usize) -> Vec<usize> {
    match n {
        0 => vec![1, 5, 9, 10],
        1 => vec![2, 3, 4],
        5 => vec![6, 7, 8],
        _ => vec![],
    }
}

fn model_of(n: &usize) -> Option<f64> {
    NAMES[*n].and_then(|s| s.split_once('#')).map(|(_, id)| id.parse().unwrap())
}

fn models() -> Vec<(String, f64)> {
    [
        ("drive", 1.0),
        ("board", 2.0),
        ("cargo", 3.0),
        ("status", 4.0),
        ("position", 4.0),
        ("door", 7.0),
        ("variant", 9.0),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), *v))
    .collect()
}

fn state(v: &Value) -> m::MenuState {
    let b = |k: &str| v[k].as_bool().unwrap_or(false);
    m::MenuState {
        boxes: v["boxes"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect(),
        sailing_this: b("sailingThis"),
        aboard: b("aboard"),
        cabin: b("cabin"),
        cabin_why: v["cabinWhy"].as_str().map(str::to_string),
        packable: b("packable"),
        passengers: f(&v["passengers"]),
        no_deed: b("noDeed"),
        too_heavy: b("tooHeavy"),
        variants: b("variants"),
        sailing: b("sailing"),
        naval: b("naval"),
        crewed: b("crewed"),
        companions: v["companions"].as_bool(),
    }
}

fn row(r: &m::Row) -> Value {
    let mut o = json!({ "id": r.id, "label": r.label });
    if r.disabled {
        o["disabled"] = json!(true);
        o["why"] = json!(r.why);
    }
    o
}

#[test]
fn csa_boat_menu() {
    let mut states = Vec::new();
    for c in common::cases("b_csa_boat_menu.json") {
        if c[0] == "boatMenuRows" {
            states.push(state(&c[1][0]));
        }
    }
    let trig = m::boat_triggers(Some(0usize), &model_of, &children, &models());
    common::check("b_csa_boat_menu.json", 4000, |name, a| match name {
        "boatTriggers" if a.is_empty() => Value::Array(trig.iter().map(|(k, v)| json!([k, v])).collect()),
        "boatTriggers" => json!(m::boat_triggers(None::<usize>, &model_of, &children, &models())),
        "boatMenuRows" => {
            Value::Array(m::boat_menu_rows(&states[a[1].as_u64().unwrap() as usize]).iter().map(row).collect())
        }
        "boatMenuStart" => {
            let rows = m::boat_menu_rows(&states[a[0].as_u64().unwrap() as usize]);
            json!(m::boat_menu_start(a[1].as_str(), &rows, a[2].as_str()))
        }
        "pressBoatVerb" => {
            let rows = m::boat_menu_rows(&states[a[0].as_u64().unwrap() as usize]);
            let aimed = a[3].as_u64().map(|x| x as usize);
            let distance = f(&a[2]);
            let p = m::press_boat_verb(
                distance,
                3.0,
                &rows,
                a[1].as_str().unwrap(),
                &trig,
                [0.5, 1.0, 0.8],
                &|n: &usize| POS[*n],
                aimed.as_ref(),
                Some("grab"),
            );
            let (said, act) = match &p {
                m::Pressed::Refused(Some(l)) => (json!([l]), json!([])),
                m::Pressed::Pressed { bx, node, mode } => {
                    let model = models().iter().find(|x| x.0 == *bx).map(|x| x.1).unwrap();
                    (json!([]), json!([[num(model), node, num(distance), mode]]))
                }
                _ => (json!([]), json!([])),
            };
            json!([p.word(), said, act])
        }
        "boatMenuRefusal" => json!(m::boat_menu_refusal(a[0].as_str())),
        _ => panic!("unknown case {name}"),
    });
}
