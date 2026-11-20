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
        let (Some(g), Some(w)) = (got.as_array(), want.as_array()) else {
            failed.push(format!("case {n} {name} {args:?}\n  js:   {want}\n  rust: {got}"));
            continue;
        };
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

fn site_of(v: &Value) -> dfo_events::delve::law::DelveSite {
    let v3 = v["vault"].as_array().map(|a| [common::f(&a[0]), common::f(&a[1]), common::f(&a[2])]);
    dfo_events::delve::law::DelveSite {
        i: common::f(&v["i"]),
        kind: v["kind"].as_str().unwrap().into(),
        x: common::f(&v["x"]),
        y: common::f(&v["y"]),
        z: common::f(&v["z"]),
        r: common::f(&v["r"]),
        tier: v["tier"].as_str().unwrap().into(),
        vault: v3,
    }
}
fn ctx_of(v: &Value) -> dfo_loot::left::delve_fold::DelveCtx {
    dfo_loot::left::delve_fold::DelveCtx {
        party: v["party"].as_bool().unwrap(),
        in_ward: v["inWard"].as_bool().unwrap(),
        plate: v.get("plate").map(common::f),
        pose: v.get("pose").and_then(Value::as_array).map(|p| p.iter().map(common::f).collect()),
        now_ms: common::f(&v["nowMs"]),
    }
}

#[test]
fn delve_folds_as_the_js() {
    use dfo_loot::left::delve_fold::{fold_delve_act, fold_delve_hit, fold_delve_word};
    let all = common::cases("folds-delve.json");
    assert!(all.len() >= 110, "folds-delve.json shrank: {}", all.len());
    let mut failed = Vec::new();
    for (n, c) in all.iter().enumerate() {
        let args = c[1].as_array().unwrap();
        let site = site_of(&args[0]);
        let mut led = dfo_events::delve::law::new_delve_ledger(
            &site,
            args[1].as_str().unwrap(),
            common::f(&args[2]),
            common::f(&args[3]),
        );
        if !common::same(&led, &c[2][0]) {
            failed.push(format!("case {n}: new ledger\n  js:   {}\n  rust: {led}", c[2][0]));
            continue;
        }
        for (i, (op, want)) in args[4].as_array().unwrap().iter().zip(c[2][1].as_array().unwrap()).enumerate() {
            let acct = op["acct"].as_str().unwrap();
            let ctx = ctx_of(&op["ctx"]);
            if op.get("fresh").is_some() {
                led = dfo_events::delve::law::new_delve_ledger(
                    &site,
                    args[1].as_str().unwrap(),
                    common::f(&args[2]),
                    ctx.now_ms,
                );
            }
            let ev = match op["t"].as_str().unwrap() {
                "word" => fold_delve_word(&mut led, acct, &op["name"], &op["w"], &ctx),
                "hit" => fold_delve_hit(&mut led, &site, acct, &op["hit"], &ctx),
                _ => fold_delve_act(&mut led, &site, acct, &op["act"], &ctx),
            };
            let got = json!([ev, led]);
            if !common::same(&got, want) {
                failed.push(format!(
                    "case {n} {} step {i}\n  op:   {op}\n  js:   {want}\n  rust: {got}",
                    args[0]["kind"]
                ));
                break;
            }
        }
        if failed.len() >= 4 {
            break;
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn eg_link_folds_as_the_js() {
    use dfo_loot::left::eg_link::{
        eg_body_height, eg_body_of, eg_body_place, eg_state_empty, fold_eg, EgLink, EgLinkSays,
    };
    check_steps("folds-eg.json", 60, |name, args| match name {
        "eg.forged" => {
            let mut link = EgLink::new();
            let mut out = Vec::new();
            for op in args[0].as_array().unwrap() {
                let now = common::f(&op["now"]);
                let refused = op["ref"].as_bool().unwrap();
                let mut says = Vec::new();
                if op.get("clear").is_some() {
                    link.clear();
                } else if op.get("forget").is_some() {
                    link.forget();
                } else {
                    says = link.word(&op["g"], now, &mut |_| refused);
                }
                let s = link.state();
                let pl: Vec<Value> = s["fight"]["bodies"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|b| {
                        let [x, z] = eg_body_place(b, now + 700.0);
                        json!([common::num(x), common::num(z), common::num(eg_body_height(b, now + 700.0))])
                    })
                    .collect();
                let says: Vec<Value> = says
                    .iter()
                    .map(|x| match x {
                        EgLinkSays::Say(t) => json!(["say", t]),
                        EgLinkSays::Receipt(r) => json!(["rcpt", r]),
                    })
                    .collect();
                out.push(json!({ "s": s, "says": says, "sv": link.served(), "pl": pl }));
            }
            Value::Array(out)
        }
        "eg.fold" => {
            let mut s = eg_state_empty();
            let mut out = Vec::new();
            for (j, w) in args[0].as_array().unwrap().iter().enumerate() {
                s = fold_eg(&s, w, 1000.0 + j as f64);
                out.push(s.clone());
            }
            Value::Array(out)
        }
        "eg.bodyOf" => {
            let had = Some(&args[2]).filter(|h| !h.is_null());
            eg_body_of(&args[0], common::f(&args[1]), had, common::f(&args[3]), common::f(&args[4]))
        }
        "eg.place" => {
            let now = common::f(&args[1]);
            let [x, z] = eg_body_place(&args[0], now);
            json!([common::num(x), common::num(z), common::num(eg_body_height(&args[0], now))])
        }
        _ => panic!("unknown case {name}"),
    });
}
