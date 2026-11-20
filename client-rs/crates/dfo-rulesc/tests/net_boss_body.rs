//! The body counted against the JS: conformance/fixtures/rulesc/net_boss_body.json.

mod common;
mod netkit;

use dfo_rulesc::net::boss_body::{self as bb, BodySayer, CensusBody, Line, SaidOpts};
use netkit::{a, f};
use serde_json::{json, Value};

fn line(v: &Value) -> Line {
    Line { depth: common::f(&v["depth"]), per_s: common::f(&v["perS"]) }
}

fn opts(v: &Value) -> SaidOpts {
    SaidOpts {
        enforce: v["enforce"].as_bool().unwrap_or(false),
        up: v.get("up").map_or(0.0, common::f),
        hull: v["hull"].as_bool().unwrap_or(false),
    }
}

fn config(c: bb::BodyConfig) -> Value {
    json!({ "enforce": c.enforce, "body": { "depth": c.body.depth, "perS": c.body.per_s },
        "hull": { "depth": c.hull.depth, "perS": c.hull.per_s } })
}

/// Replays one seeded script; answers the first step that differs, or null.
fn script(l: Line, ops: &[Value]) -> Value {
    let mut fight = json!({ "players": { "a": { "stoodMs": 1200, "dealt": 30 }, "b": {}, "c": null } });
    for (i, step) in ops.iter().enumerate() {
        let (op, want, want_f) = (&step[0], &step[1], &step[2]);
        let kind = op[0].as_str().unwrap_or("");
        let who = op[1].as_str().unwrap_or("").to_string();
        let got = if kind == "census" {
            Value::Null
        } else {
            let p = &mut fight["players"][&who];
            match kind {
                "struck" => json!(bb::body_struck(p, common::f(&op[2]), common::f(&op[3]), l)),
                "said" => json!(bb::body_said(p, Some(&op[2]), common::f(&op[3]), l, opts(&op[4]))),
                "healed" => json!(bb::body_healed(p, common::f(&op[2]), common::f(&op[3]), l, opts(&op[4]))),
                "life" => {
                    bb::body_life(p, common::f(&op[2]), l);
                    Value::Null
                }
                "tell" => json!(bb::body_tell_owed(p, common::f(&op[2]), op[3].as_bool().unwrap_or(false))),
                "measure" => {
                    let kept = |q: &Value| q.get("stoodMs").map_or(0.0, common::f) >= 1000.0;
                    bb::body_measure(p, &kept).map_or(Value::Null, |m| json!(m))
                }
                _ => Value::Null,
            }
        };
        let got = if kind == "census" {
            let bodies: Vec<CensusBody> = op[1]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|b| CensusBody {
                            sub: b["sub"].as_str().unwrap_or("").into(),
                            dead: b["dead"].as_bool().unwrap_or(false),
                        })
                        .collect()
                })
                .unwrap_or_default();
            let lives = op[4].as_bool().unwrap_or(true);
            let out =
                bb::body_census(&mut fight, &bodies, common::f(&op[2]), l, op[3].as_bool().unwrap_or(false), &|_| {
                    lives
                });
            json!(out.iter().map(|b| json!({ "sub": b.sub, "dead": b.dead })).collect::<Vec<_>>())
        } else {
            got
        };
        if !common::same(&got, want) || !common::same(&fight, want_f) {
            return json!({ "step": i, "op": op, "got": got, "fight": fight });
        }
    }
    Value::Null
}

#[test]
fn boss_body() {
    common::check("net_boss_body.json", 130, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "bodyConfig" => config(bb::body_config(a(args, 0))),
            "script" => script(line(&args[0]), args[1].as_array().map_or(&[][..], Vec::as_slice)),
            "bodyStruck" => json!(bb::body_struck(&mut Value::Null, 0.5, 1.0, bb::BODY_DEFAULT.body)),
            "bodySaid" => json!(bb::body_said(
                &mut json!({}),
                Some(&json!(f64::NAN.to_string())),
                1.0,
                bb::BODY_DEFAULT.body,
                SaidOpts::default()
            )),
            "bodyMeasureValid" => json!(bb::body_measure_valid(a(args, 0))),
            "deepIn" => {
                let r = f(args, 0);
                let test = |x: f64, z: f64| x * x + z * z <= r * r;
                let x = if args[1].is_null() { f64::INFINITY } else { f(args, 1) };
                json!(bb::deep_in(&test, x, f(args, 2), f(args, 3)))
            }
            "sayer" => {
                let mut s = BodySayer::default();
                let mut oks: std::collections::VecDeque<bool> = args[2]
                    .as_array()
                    .map(|a| a.iter().map(|b| b.as_bool().unwrap_or(false)).collect())
                    .unwrap_or_default();
                let mut sent: Vec<Value> = Vec::new();
                for st in args[1].as_array().cloned().unwrap_or_default() {
                    let mut send = |v: f64| {
                        let ok = oks.pop_front().unwrap_or(false);
                        sent.push(json!([v, ok]));
                        ok
                    };
                    if json!(s.say(common::f(&st[0]), common::f(&st[1]), &mut send)) != st[2] {
                        return json!({ "differs at": st });
                    }
                }
                json!(sent)
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
