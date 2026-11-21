//! The net's act and the cast's rules (src/systems/fishAct.js, src/scenes/fishHost.js) against the JS (conformance/fixtures/seats/fish.json):
//! seeded acts over scripted frames, the cast's point and words.
mod common;

use std::cell::Cell;
use std::rc::Rc;

use common::{check, f, num, untag};
use dfo_seats::fish::{self, FishAct, FishActOpts, HaulGoods};
use serde_json::{json, Value};

fn opt_f(v: &Value, k: &str, d: f64) -> f64 {
    v.get(k).map_or(d, f)
}
fn state_json(s: &fish::FishState) -> Value {
    json!({
        "phase": s.phase.word(), "t": num(s.t), "done": s.done, "cancelled": s.cancelled, "wind": num(s.wind),
        "windS": num(s.wind_s), "throwM": num(s.throw_m), "waitS": num(s.wait_s), "waitLeft": num(s.wait_left),
        "tugS": num(s.tug_s), "tugLeft": num(s.tug_left), "tugged": s.tugged, "weight": num(s.weight),
        "speed": num(s.speed), "bandAt": num(s.band_at), "bandW": num(s.band_w), "fill": num(s.fill),
        "slip": num(s.slip), "haulS": num(s.haul_s), "slipped": s.slipped, "school": s.school, "clean": s.clean,
        "why": s.why.map(|w| w.word()),
    })
}

fn fish_run(a: &[Value]) -> Value {
    let o = &a[0];
    let opts = FishActOpts {
        rank: opt_f(o, "rank", 0.0),
        band: opt_f(o, "band", 1.0),
        angler: o.get("angler") == Some(&Value::Bool(true)),
        hour: opt_f(o, "hour", 12.0),
        storm: o.get("storm") == Some(&Value::Bool(true)),
        gentle: o.get("gentle") == Some(&Value::Bool(true)),
        firm: 1.0,
    };
    let rolls: Vec<f64> = a[1].as_array().unwrap().iter().map(f).collect();
    let at = Rc::new(Cell::new(0usize));
    let next = at.clone();
    let rng = Box::new(move || {
        let i = next.get();
        next.set(i + 1);
        rolls.get(i).copied().unwrap_or(f64::NAN)
    });
    let school = Box::new(|m: f64| {
        if m > 9.0 {
            Some(1)
        } else if m > 6.0 {
            Some(0)
        } else {
            None
        }
    });
    let mut act = FishAct::new(opts, rng, Some(school));
    let mut trace = Vec::new();
    for step in a[2].as_array().unwrap() {
        if step[0] == "cancel" {
            act.cancel();
            break;
        }
        act.tick(f(&step[0]), step[1] == true, step[2] == true);
        trace.push(json!([act.state.phase.word(), num(act.progress())]));
    }
    let last = trace.len().saturating_sub(1);
    let trace: Vec<Value> =
        trace.into_iter().enumerate().filter(|(i, _)| i % 5 == 0 || *i == last).map(|(_, t)| t).collect();
    let report = act.report().map_or(Value::Null, |r| {
        let mut j =
            json!({ "clean": r.clean, "tugged": r.tugged, "slipped": r.slipped, "why": r.why.map(|w| w.word()) });
        if let Some(k) = r.school {
            j["school"] = k.into();
        }
        j["throwM"] = num(r.throw_m);
        j
    });
    json!({ "trace": trace, "report": report, "state": state_json(&act.state) })
}

fn run(name: &str, a: &[Value]) -> Value {
    let v3 = |v: &Value| [f(&v[0]), f(&v[1]), f(&v[2])];
    match name {
        "fishBand" => num(fish::fish_band(f(&a[0]))),
        "tugWindow" => num(fish::tug_window(a[0] == true)),
        "waitMult" => num(fish::wait_mult(f(&a[0]), a[1] == true)),
        "throwM" => num(fish::throw_m(f(&a[0]))),
        "fishRun" => fish_run(a),
        "castAt" => {
            let p = fish::cast_at(v3(&a[0]), v3(&a[1]));
            json!([num(p[0]), num(p[1]), num(p[2])])
        }
        "bearingWord" => fish::bearing_word(f(&a[0]), f(&a[1])).into(),
        "castOverWater" => json!(fish::cast_over_water(v3(&a[0]), (!a[1].is_null()).then(|| f(&a[1])))),
        "netWhereWords" => json!(fish::net_where_words(a[0].as_str().unwrap_or(""))),
        "fishPlan" => {
            let o = &a[0];
            let p = fish::fish_plan(
                o["taken"] == true,
                o["counting"] == true,
                f(&o["rank"]),
                o["storesFull"] == true,
                o["where"].as_str(),
                o["school"].as_str().unwrap_or(""),
                o["fullWords"].as_str().unwrap_or("Stores full"),
                a[1].as_str().unwrap(),
            );
            json!({ "harvest": p.harvest, "verb": p.verb, "rest": p.rest, "ready": p.ready })
        }
        "haulId" => {
            let seq: Vec<f64> = a[0].as_array().unwrap().iter().map(f).collect();
            let mut i = 0;
            fish::haul_id(|| {
                i += 1;
                seq[i - 1]
            })
            .into()
        }
        "haulLine" => {
            let d = &a[0];
            let goods = HaulGoods {
                qty: f(&d["qty"]),
                gem: d["gem"].as_str().map(str::to_string),
                extra: d["extra"].as_str().map(str::to_string),
                extra_qty: f(&d["extraQty"]),
            };
            let labels = &a[2];
            let label = |k: &str, _n: f64| {
                let which = if k == fish::FISH_KEY {
                    "fish"
                } else if Some(k) == d["gem"].as_str() {
                    "gem"
                } else {
                    "extra"
                };
                labels[which].as_str().unwrap_or("").to_string()
            };
            fish::haul_line(&goods, a[1].as_str(), label, a[3].as_str().unwrap_or("")).into()
        }
        other => panic!("no Rust for {other}"),
    }
}

#[test]
fn fishing_matches_the_js() {
    check("fish.json", 100, |n, a| run(n, &a.iter().map(untag).collect::<Vec<_>>()));
}
