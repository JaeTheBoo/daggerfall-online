//! The chain against the JS: conformance/fixtures/rulesc/net_chain.json.

mod common;
mod netkit;

use dfo_rulesc::net::chain_law::{self as cl, ChainWork};
use netkit::a;
use serde_json::{json, Value};

fn held(v: &Value) -> impl Fn(&str) -> f64 + '_ {
    move |k: &str| v.get(k).map_or(0.0, common::f)
}

#[test]
fn chain() {
    common::check("net_chain.json", 700, |name, args| {
        let args = &netkit::untag(args);
        let empty = json!({});
        let tracks = args.get(2).filter(|t| t.is_object()).unwrap_or(&empty).clone();
        let track = move |p: &str| tracks.get(p).filter(|t| !t.is_null()).cloned();
        let label = |k: &str| format!("N({k})");
        match name {
            "CHAIN_WORKS" => json!(cl::chain_works_all().map(|r| r.id.clone()).collect::<Vec<_>>()),
            "producersOf" => {
                json!(cl::producers_of(args[0].as_str().unwrap_or("")).iter().map(|r| r.id.clone()).collect::<Vec<_>>())
            }
            "chainPlan" => {
                let inputs = args[0].as_array().cloned().unwrap_or_default();
                let room = args[3].clone();
                let room_of = move |k: &str| room.get(k).map_or(f64::INFINITY, common::f);
                cl::chain_plan(&inputs, &held(&args[1]), &track, &room_of).to_json()
            }
            "chainNeeded" => {
                json!(cl::chain_needed(args[0].as_array().map_or(&[][..], Vec::as_slice), &held(&args[1])))
            }
            "refinedText" => {
                let tracks = args[1].clone();
                let track = move |p: &str| tracks.get(p).filter(|t| !t.is_null()).cloned();
                json!(cl::refined_text(a(args, 0), &label, &track))
            }
            "storesRoom" => json!(cl::stores_room(a(args, 0).filter(|v| !v.is_null()))),
            "chainStopText" => json!(cl::chain_stop_text(args[0].as_str(), args[1].as_str(), &label)),
            "chainWorks" => {
                let ws: Vec<ChainWork> = args[0]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|w| ChainWork {
                                id: w["id"].as_str().unwrap_or("").into(),
                                count: common::f(&w["count"]),
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                json!(cl::chain_works(&ws)
                    .unwrap_or_default()
                    .iter()
                    .map(|w| json!({ "id": w.id, "count": w.count }))
                    .collect::<Vec<_>>())
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
