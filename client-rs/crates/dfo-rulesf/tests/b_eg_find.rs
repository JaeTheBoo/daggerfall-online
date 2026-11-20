//! src/systems/eliteGates/egFind.js's find and src/systems/eliteGates/weirKey.js's faces against the JS: conformance/fixtures/rulesf/b_eg_find.json.

mod common;

use dfo_events::elite::spire::EG_FIND_FOUND;
use dfo_rulesf::systems::elite_gates::eg_find::{self as ef, EgFind, WeirKeyFaces};
use serde_json::{json, Value};

/// The place door: the tier and the visit.
fn place(v: &Value) -> (Option<String>, i64) {
    (v[0].as_str().or(v["tier"].as_str()).map(String::from), v[1].as_i64().or(v["visit"].as_i64()).unwrap())
}

fn find(a: &[Value]) -> Value {
    let elite: Vec<bool> = a[1].as_array().unwrap().iter().map(|v| v == &json!(true)).collect();
    let (mut at, mut online) = (place(&a[2]), true);
    let mut f: EgFind<usize> = EgFind::default();
    let mut out = Vec::new();
    for s in a[0].as_array().unwrap() {
        let mut log = Vec::new();
        let mut got = Value::Null;
        match s[0].as_str().unwrap() {
            "offline" => online = false,
            "online" => online = true,
            "place" => at = place(&s[1]),
            kind => {
                let e = s[1].as_u64().unwrap() as usize;
                let (mine, room) = if kind == "death" {
                    (ef::death_is_mine(s[2].as_str(), Some("me")), false)
                } else {
                    (true, s[2] == json!(true))
                };
                got = json!(false);
                if mine {
                    if let Some(tier) = f.ask_for(&e, elite[e], at.0.as_deref(), online) {
                        log.push(json!(["ask", tier]));
                        let asked_in = at.1;
                        if let Some(m) = s[3].get("move") {
                            at = place(m);
                        }
                        let ans = if s[3].get("throw").is_some() { None } else { s[3].get("a") };
                        if let Some((on_body, keys)) = ef::eg_find_answered(ans, room, Some(&asked_in), Some(&at.1)) {
                            log.push(json!(["throw", if on_body { json!(e) } else { Value::Null }, keys]));
                            log.push(json!(["say", EG_FIND_FOUND]));
                            got = json!(true);
                        }
                    }
                }
            }
        }
        out.push(json!([got, log]));
    }
    json!(out)
}

fn faces(a: &[Value]) -> Value {
    let mut bodies: Vec<Vec<u64>> = vec![Vec::new(); 5];
    let mut ledger: WeirKeyFaces<usize, i64> = WeirKeyFaces::default();
    let (mut here, mut next) = (Some(1), 0u64);
    let mut out = Vec::new();
    for s in a[0].as_array().unwrap() {
        let mut got = Value::Null;
        match s[0].as_str().unwrap() {
            "here" => here = s[1].as_i64(),
            "throw" => {
                let b = s[1].as_u64().unwrap() as usize;
                next += 1;
                bodies[b].push(next);
                ledger.throw(b, next, here);
            }
            "loot" => {
                let b = s[1].as_u64().unwrap() as usize;
                if !bodies[b].is_empty() {
                    bodies[b].remove(0);
                }
            }
            _ => {
                let snapshot = bodies.clone();
                let mut taken: Vec<(usize, u64)> = Vec::new();
                got = json!(ledger.lying(here.as_ref(), |b, f| snapshot[*b].contains(&f), |b, f| taken.push((*b, f))));
                for (b, f) in taken {
                    bodies[b].retain(|x| *x != f);
                }
            }
        }
        out.push(json!([got, bodies.iter().map(Vec::len).collect::<Vec<_>>()]));
    }
    json!(out)
}

#[test]
fn eg_find_matches_js() {
    common::check("b_eg_find.json", 7, |name, a| match name {
        "handler" => json!(ef::EG_FIND_HANDLER),
        "place" => {
            json!(ef::eg_find_place(a[0].as_str(), a[1].as_bool().unwrap().then_some((None::<String>, 0))).is_some())
        }
        "find" => find(a),
        "faces" => faces(a),
        _ => panic!("{name}"),
    });
}
