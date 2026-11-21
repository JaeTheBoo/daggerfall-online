//! src/scenes/bodyLootHost.js createBodyLoot's owner half against the JS (conformance/dfo-rulesm/c_body.mjs).
mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesm::body_owner::{BodyOwner, Heard, OwnBody, Word};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

#[test]
fn c_body() {
    check("c_body.json", 80, |name, args| {
        assert_eq!(name, "bodyOwner");
        let shape = args[0].as_array().unwrap();
        let room = args[2].as_str();
        let mut owner = BodyOwner::new(1000.0, f(&args[3]), f(&args[4]));
        let mut bodies: Vec<Option<OwnBody>> = shape
            .iter()
            .enumerate()
            .map(|(i, b)| {
                (b["corpse"].as_bool().unwrap() && !b["served"].as_bool().unwrap()).then(|| {
                    let recs = b["records"].as_array().unwrap();
                    let pieces: Vec<(Option<f64>, Option<Value>)> = b["items"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .zip(recs)
                        .map(|(n, r)| (n.as_f64(), (!r.is_null()).then(|| r.clone())))
                        .collect();
                    owner.mint(i as f64, &pieces)
                })
            })
            .collect();
        let mut gone = [false; 3];
        let mut peers: Vec<(String, [f64; 3], bool)> =
            args[1].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v3(v), true)).collect();
        let mut out = Vec::new();
        for op in args[5].as_array().unwrap() {
            let now = f(&op[1]);
            match op[0].as_str().unwrap() {
                "move" => {
                    let p = peers.iter_mut().find(|p| p.0 == op[2].as_str().unwrap()).unwrap();
                    p.1 = v3(&op[3]);
                    out.push(Value::Null);
                }
                "seen" => {
                    let p = peers.iter_mut().find(|p| p.0 == op[2].as_str().unwrap()).unwrap();
                    p.2 = op[3].as_bool().unwrap();
                    out.push(Value::Null);
                }
                "gone" => {
                    gone[op[2].as_u64().unwrap() as usize] = op[3].as_bool().unwrap();
                    out.push(Value::Null);
                }
                "fates" => {
                    for _ in 0..op[2].as_u64().unwrap() {
                        owner.frame_settled();
                    }
                    assert_eq!(owner.frames_in_flight(), 0);
                    out.push(Value::Null);
                }
                "ownTake" => {
                    let j = op[3].as_i64().unwrap();
                    if j >= 0 {
                        let st = bodies[op[2].as_u64().unwrap() as usize].as_mut().unwrap();
                        // the j-th piece of the list: a place not gone, else one of the owner's own
                        if let Some(&p) = st.present().get(j as usize) {
                            let k = st.count_of(p);
                            let g = owner.own_take(st, p, k);
                            assert_eq!(g, k, "no peer's grant comes between the owner's take and its judgment here");
                        }
                    }
                    out.push(Value::Null);
                }
                kind => {
                    let from = op[2].as_str().unwrap();
                    let data = &op[3];
                    let i = data["i"].as_f64().unwrap();
                    let exists = i.fract() == 0.0 && (0.0..3.0).contains(&i) && !gone[i as usize];
                    let idx = i as usize;
                    let served = exists && shape[idx]["served"].as_bool().unwrap();
                    let found = exists && shape[idx]["corpse"].as_bool().unwrap();
                    let asker = peers.iter().find(|p| p.0 == from && p.2).map(|p| p.1);
                    let at = exists.then(|| v3(&shape[idx]["feet"]));
                    let body = if found && !served { bodies[idx].as_mut() } else { None };
                    let w = Word { found, body, served, at, asker, room };
                    let heard =
                        if kind == "peek" { owner.peek(from, data, w, now) } else { owner.claims(from, data, w, now) };
                    out.push(match heard {
                        Heard::NotMine => json!([false, []]),
                        Heard::Silent => json!([true, []]),
                        Heard::Frame(fr) => json!([true, [fr]]),
                    });
                }
            }
        }
        Value::Array(out)
    });
}
