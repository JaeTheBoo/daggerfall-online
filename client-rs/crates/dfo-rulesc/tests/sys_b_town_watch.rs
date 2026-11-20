//! The town watch against the JS: conformance/fixtures/rulesc/b_town_watch.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::town::watch::{self as w, Act, TickIn, TownWatch};
use serde_json::{json, Value};

fn roller(v: &Value) -> impl FnMut() -> f64 {
    let list: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        i += 1;
        list[i - 1]
    }
}

fn act(a: Option<Act>) -> Value {
    match a {
        Some(Act::Summon) => json!("summon"),
        Some(Act::Dismiss) => json!("dismiss"),
        None => Value::Null,
    }
}

fn rect(f: &Value) -> bool {
    f["x"].as_f64().unwrap_or(0.0) > 0.0
}

fn foe(x: f64, hostile: bool) -> Value {
    json!({ "ai": { "isHostile": hostile, "target": { "isPlayer": true } }, "entity": { "team": "Monsters" }, "x": x })
}

#[test]
fn town_watch() {
    common::check("b_town_watch.json", 50, |name, a| match name {
        "isTownThreat" => {
            let mut fv = a[0].clone();
            if fv["ai"]["target"] == "#player" {
                fv["ai"]["target"] = json!({ "isPlayer": true });
            }
            let r: &dyn Fn(&Value) -> bool = &rect;
            json!(w::is_town_threat(Some(&fv), if a[1].as_bool().unwrap() { Some(r) } else { None }))
        }
        "tick" => {
            let mut roll = roller(&a[0]);
            let mut t = TownWatch::default();
            let out: Vec<Value> = a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| {
                    let o = TickIn {
                        enabled: s["enabled"].as_bool().unwrap(),
                        player_in_town: s["playerInTown"].as_bool().unwrap(),
                        crime: s["crime"].as_bool().unwrap(),
                        threats: s["threats"].as_u64().unwrap() as usize,
                        defenders: s["defenders"].as_u64().unwrap() as usize,
                        location_key: Some(s["locationKey"].clone()),
                    };
                    let r = t.tick(f(&s["dt"]), &o, &mut roll);
                    json!([act(r), num(t.countdown), t.waves])
                })
                .collect();
            Value::Array(out)
        }
        "runTownWatchFrame" => {
            let mut roll = roller(&a[0]);
            let mut t = TownWatch::default();
            let foes = [foe(3.0, true), foe(-2.0, true), foe(4.0, false), foe(5.0, true)];
            let mut out = Vec::new();
            let mut calls = Vec::new();
            for k in 0..20 {
                let r: &dyn Fn(&Value) -> bool = &rect;
                let (a, threats) = w::run_town_watch_frame(
                    &mut t,
                    1.0,
                    true,
                    k < 15,
                    false,
                    Some(json!("a")),
                    &foes,
                    Some(r),
                    0,
                    &mut roll,
                );
                match a {
                    Some(Act::Summon) => {
                        calls.push(json!(["summon", threats.iter().map(|i| foes[*i]["x"].clone()).collect::<Vec<_>>()]))
                    }
                    Some(Act::Dismiss) => calls.push(json!(["dismiss"])),
                    None => {}
                }
                out.push(act(a));
            }
            json!([out, calls])
        }
        _ => panic!("unknown case {name}"),
    });
}
