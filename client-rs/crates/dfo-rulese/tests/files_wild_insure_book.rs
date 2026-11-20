//! src/net/wild/wildInsureBook.js against the JS: conformance/fixtures/rulese/files_wild_insure_book.json, one scenario
//! replayed step by step (each step's answer, the bodies sent, and every piece's policy, offer and refusal).

mod common;

use dfo_rulese::files::wild_insure_book::{InsureAsk, WildInsureBook};
use serde_json::{json, Value};

struct World {
    book: WildInsureBook,
    who: Option<String>,
    in_zone: bool,
    realm_on: bool,
    read_answer: Value,
}

fn scenario(a: &[Value]) -> Value {
    let law = a[1].as_array().unwrap().clone();
    let table = a[2].clone();
    let words = |k: &str| table[k].as_str().unwrap_or_default().to_owned();
    let words_opt = |k: &str| table.get(k).and_then(Value::as_str).map(str::to_owned);
    let want = common::cases("files_wild_insure_book.json")[0][2].clone();
    let mut w = World {
        book: WildInsureBook::default(),
        who: Some("c1".into()),
        in_zone: false,
        realm_on: true,
        read_answer: Value::Null,
    };
    let mut out_steps = Vec::new();
    for st in want.as_array().unwrap() {
        let (name, args, rec) = (st[0].as_str().unwrap(), st[1].as_array().unwrap(), &st[2]);
        let now = common::f(&rec["now"]);
        let mut sent: Vec<Value> = Vec::new();
        let mut reads = 0;
        let read = |w: &mut World, sent: &mut Vec<Value>, reads: &mut i32, body: Option<Value>| {
            if let Some(b) = body {
                *reads += 1;
                sent.push(json!(["policies", b]));
                let who = w.who.clone().unwrap_or_default();
                let ans = w.read_answer.clone();
                w.book.read_answered(&who, ans["ok"] == json!(true), ans.get("data").and_then(|d| d.get("policies")));
            }
        };
        let law_of = |i: usize| (law[i][0].as_str(), law[i][1] == json!(true), common::f(&law[i][2]));
        let ask = |w: &World, i: usize, gold: f64| {
            let (key, insurable, premium) = law_of(i);
            InsureAsk { online: w.realm_on && w.who.is_some(), insurable, key, in_zone: w.in_zone, gold, premium }
        };
        let out = match name {
            "read" => {
                w.read_answer = args[1].clone();
                let b = w.book.read(w.who.as_deref(), now);
                read(&mut w, &mut sent, &mut reads, b);
                Value::Null
            }
            "lines" => {
                let mut lines = Vec::new();
                let mut bodies = Vec::new();
                for i in 0..law.len() {
                    bodies.extend(w.book.fresh(w.who.as_deref(), now));
                    lines.push(json!(w.book.line_of(law_of(i).0, now)));
                }
                for b in bodies {
                    read(&mut w, &mut sent, &mut reads, Some(b));
                }
                Value::Array(lines)
            }
            "fresh" => {
                if let Some(c) = args[0].as_str() {
                    w.who = Some(c.into());
                }
                w.read_answer = args[1].clone();
                let b = w.book.fresh(w.who.as_deref(), now);
                read(&mut w, &mut sent, &mut reads, b);
                Value::Null
            }
            "spent" => json!(w.book.spent(&args[0])),
            "insure" | "offline" => {
                if name == "offline" {
                    w.realm_on = false;
                    w.who = None;
                }
                let i = args.first().and_then(Value::as_u64).unwrap_or(0) as usize;
                w.in_zone = args.get(1) == Some(&json!("zone"));
                let ok = rec["out"]["ok"] == json!(true);
                let premium = law_of(i).2;
                let gold = common::f(&rec["gold"]) + if ok { premium } else { 0.0 };
                let a = ask(&w, i, gold);
                match w.book.insure_begin(&a, a.key, &json!("realm-1"), 17.0, &words) {
                    Err(text) => json!({ "ok": false, "text": text }),
                    Ok(body) => {
                        sent.push(json!(["insure", body]));
                        let ans = &args[1];
                        let (ok, text) = w.book.insure_answered(
                            ans["ok"] == json!(true),
                            ans.get("error").and_then(Value::as_str),
                            ans.get("data"),
                            premium,
                            &words_opt,
                        );
                        if ok && !ans["data"].get("policies").is_some_and(Value::is_array) {
                            w.read_answer = args[2].clone();
                            let b = w.book.read(w.who.as_deref(), now);
                            read(&mut w, &mut sent, &mut reads, b);
                        }
                        json!({ "ok": ok, "text": text })
                    }
                }
            }
            _ => Value::String(format!("unported {name}")),
        };
        let gold = common::f(&rec["gold"]);
        let look: Vec<Value> = (0..law.len())
            .map(|i| {
                let a = ask(&w, i, gold);
                json!([
                    w.book.policy_of(a.key).map(|p| p.to_json()),
                    w.book.offers(a.online, a.insurable, a.key),
                    w.book.refusal(&a, &words)
                ])
            })
            .collect();
        w.in_zone = false;
        out_steps.push(json!([name, args, { "out": out, "reads": reads, "sent": sent, "look": look, "now": rec["now"], "gold": rec["gold"] }]));
    }
    Value::Array(out_steps)
}

#[test]
fn wild_insure_book() {
    common::check("files_wild_insure_book.json", 1, |name, a| match name {
        "scenario" => scenario(a),
        _ => Value::String(format!("unported {name}")),
    });
}
