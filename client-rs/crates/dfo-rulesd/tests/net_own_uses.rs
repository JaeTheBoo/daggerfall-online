//! skillUseGain, ownUses and applyOwn against the JS: conformance/fixtures/rulesd/net_own_uses.json.

mod common;

use dfo_rulesd::net::realm::own_uses as ou;
use dfo_rulesd::systems::skills::{self as sk, Odometer, UseTally};
use serde_json::{json, Map, Value};

fn gain_run(ent: &Value, steps: &[Value]) -> Value {
    let e: dfo_sheet::Character = serde_json::from_value(ent.clone()).unwrap();
    let mut t = UseTally::default();
    let mut out = Vec::new();
    for s in steps {
        let f = |i: usize| s[i].as_f64().unwrap_or(f64::NAN);
        if !s[4].is_null() {
            t.challenge = Some((sk::challenge_tier(f(4)), f(5)));
        }
        if let Some(o) = s[6].as_object() {
            let g = |k: &str| o[k].as_f64().unwrap();
            t.odometer = Some(Odometer { id: g("id") as u64, h: g("h"), v: g("v") });
        }
        out.push(common::num(sk::skill_use_gain(&e, &mut t, f(0) as usize, f(1), s[2].as_bool().unwrap(), f(3))));
    }
    let spam: Map<String, Value> =
        t.spam.iter().map(|(k, s)| (k.to_string(), json!({ "v": s.v, "at": s.at }))).collect();
    let marks: Map<String, Value> =
        t.marks.iter().map(|(k, m)| (k.to_string(), json!({ "src": m.src, "at": m.at, "credit": m.credit }))).collect();
    json!({ "out": out, "frac": t.frac, "pupil": t.pupil_frac, "spam": spam, "marks": marks })
}

#[test]
fn own_uses() {
    common::check("net_own_uses.json", 80, |name, args| match name {
        "skillUseGain" => gain_run(&args[0], args[1].as_array().unwrap()),
        "ownRun" => {
            let mut own = args[0].clone();
            let mut read = args[1].clone();
            let mut out = Vec::new();
            for (ev, now) in args[2].as_array().unwrap().iter().zip(args[3].as_array().unwrap()) {
                let now = now.as_f64().unwrap();
                if args[4] == json!(true) && ev["k"] == "use" {
                    out.push(Value::Object(ou::own_uses_of(&mut own, ev, now)));
                } else {
                    let r = if read.is_null() { None } else { Some(&mut read) };
                    out.push(json!(ou::apply_own(&mut own, ev, now, r)));
                }
            }
            json!({ "out": out, "own": own, "read": read })
        }
        "ownTallyOf" => {
            let mut o = args[0].clone();
            let t = ou::own_tally_of(&mut o).clone();
            json!([t, o])
        }
        _ => Value::String(format!("unported {name}")),
    });
}
