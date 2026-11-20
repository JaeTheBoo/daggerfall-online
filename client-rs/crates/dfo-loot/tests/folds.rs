//! The folds group: the gate's link fold, the Elite Gate's link folds and the delve folds, each driven through word
//! sequences the JS recorded (conformance/loot/folds-*.mjs), the state compared after every word.

mod common;

use dfo_loot::left::gate_link::{boss_at, fold_gate, gate_state_empty, GateLink, GateLinkSays};
use serde_json::{json, Value};

fn says_json(says: &[GateLinkSays]) -> Value {
    Value::Array(
        says.iter()
            .map(|s| match s {
                GateLinkSays::Say(t) => json!(["say", t]),
                GateLinkSays::Fell(d, f) => json!(["fell", d, f]),
                GateLinkSays::Receipt(r) => json!(["rcpt", r]),
                GateLinkSays::Refused(m) => json!(["refused", m]),
            })
            .collect(),
    )
}

fn drive_gate(ops: &[Value]) -> Value {
    let mut link = GateLink::new();
    let mut out = Vec::new();
    for op in ops {
        let now = op["now"].as_f64().unwrap();
        let mut says = Vec::new();
        if op.get("leave").is_some() {
            link.leave();
        } else if let Some(seat) = op.get("seat") {
            link.seat_for(seat);
        } else {
            says = link.word(&op["g"], now, op["watches"].as_bool().unwrap(), &boss_at);
        }
        let mut rec = json!({ "s": link.state(), "says": says_json(&says), "w": link.watching(), "sv": link.served() });
        if let Some(ask) = op.get("ask").and_then(Value::as_array) {
            let m = rec.as_object_mut().unwrap();
            m.insert("fa".into(), ask.iter().map(|d| link.fell_at(d)).collect());
            m.insert("rc".into(), ask.iter().map(|d| link.receipt(d).map_or(Value::Null, Value::from)).collect());
            m.insert("rm".into(), ask.iter().map(|d| Value::from(link.room(d.as_f64().unwrap()))).collect());
            m.insert("wc".into(), ask.iter().map(|d| link.with_court(&json!({ "day": d, "x": 1 }))).collect());
        }
        out.push(rec);
    }
    Value::Array(out)
}

/// Runs every case; a sequence that differs is reported at its first differing step.
fn check_steps(file: &str, min_cases: usize, mut run: impl FnMut(&str, &[Value]) -> Value) {
    let all = common::cases(file);
    let mut failed = Vec::new();
    for (n, c) in all.iter().enumerate() {
        let (name, args, want) = (c[0].as_str().unwrap(), c[1].as_array().unwrap(), &c[2]);
        let got = run(name, args);
        if common::same(&got, want) {
            continue;
        }
        let (g, w) = (got.as_array().unwrap(), want.as_array().unwrap());
        let i = (0..g.len().max(w.len())).find(|&i| !g.get(i).zip(w.get(i)).is_some_and(|(a, b)| common::same(a, b)));
        let i = i.unwrap_or(0);
        let op = args[0].get(i).cloned().unwrap_or(Value::Null);
        failed.push(format!(
            "case {n} {name} step {i} of {}\n  op:   {op}\n  js:   {}\n  rust: {}",
            w.len(),
            w.get(i).unwrap_or(&Value::Null),
            g.get(i).unwrap_or(&Value::Null)
        ));
        if failed.len() >= 4 {
            break;
        }
    }
    assert!(failed.is_empty(), "{file}:\n{}", failed.join("\n"));
    assert!(all.len() >= min_cases, "{file} shrank: {} cases", all.len());
}

#[test]
fn gate_link_folds_as_the_js() {
    check_steps("folds-gate.json", 60, |name, args| match name {
        "gate.brain" | "gate.forged" => drive_gate(args[0].as_array().unwrap()),
        "gate.fold" => {
            let mut s = gate_state_empty();
            let mut out = Vec::new();
            for (g, now) in args[0].as_array().unwrap().iter().zip(args[1].as_array().unwrap()) {
                s = fold_gate(&s, g, now.as_f64().unwrap(), &boss_at);
                out.push(s.clone());
            }
            Value::Array(out)
        }
        _ => panic!("unknown case {name}"),
    });
}
