//! gsToldHost.js against the JS (conformance/dfo-rulesy/d_told.mjs): the causes a pool names and takes once, and
//! `tell` over every striker, foe, word of the blow, door, cause, asked swing and socket that refuses.
mod common;

use common::{cases, check};
use dfo_rulesg::gs_foe_casts::Companion;
use dfo_rulesy::gs_told::*;
use dfo_wire::gs::pure::How;
use serde_json::{json, Value};

fn at(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [0, 1, 2].map(|i| a[i].as_f64().unwrap()))
}

fn cause_of(v: &Value) -> Option<Cause> {
    match v.as_str()? {
        "fall" => Some(Cause::Fall),
        "quest" => Some(Cause::Quest),
        "charge" => Some(Cause::Charge),
        "power" => Some(Cause::Power),
        other => panic!("an unknown cause {other}"),
    }
}

fn name(c: Cause) -> &'static str {
    match c {
        Cause::Fall => "fall",
        Cause::Quest => "quest",
        Cause::Charge => "charge",
        Cause::Power => "power",
    }
}

/// A JS striker as ownCompanion and the ally frame read it.
fn companion(v: &Value) -> Option<Companion> {
    let num = |k: &str| v.get(k).and_then(Value::as_f64);
    let truthy = |k: &str| v.get(k).is_some_and(|x| !x.is_null() && x != &json!(false));
    (!v.is_null()).then(|| Companion {
        key: 0,
        companion: v.get("companion").is_some_and(|c| !c.is_null()),
        puppet: truthy("puppet"),
        own_from: v.get("_ownFrom").is_some_and(|c| !c.is_null()),
        dead: truthy("dead"),
        seq: num("seq"),
        own_seq: num("_ownSeq"),
        mobile_type: num("mobileType"),
        at: at(&v["at"]),
    })
}

#[test]
fn told_matches_js() {
    let all = cases("d_told");
    let state = &all.iter().find(|c| c[0] == "state").unwrap()[2];
    let mut seen = 0;
    for c in &all {
        let (n, args, want) = (c[0].as_str().unwrap(), &c[1], &c[2]);
        let got = match n {
            "state" => {
                seen += 1;
                continue;
            }
            "causes" => {
                let mut cs = Causes::default();
                let (a, b) = (1, 2);
                let mut got = Vec::new();
                cs.name(a, Cause::Fall);
                cs.name(b, Cause::Charge);
                got.extend([cs.take(a), cs.take(a), cs.take(b)]);
                cs.name(a, Cause::Quest);
                cs.name(a, Cause::Power);
                // toldCause(null): no foe, no cause
                got.extend([cs.take(a), None]);
                json!(got.into_iter().map(|c| c.map(name)).collect::<Vec<_>>())
            }
            "tell" => {
                let striker = companion(&state["strikers"][args[0].as_str().unwrap()]);
                let fv = &state["foes"][args[1].as_u64().unwrap() as usize];
                let foe = ToldFoe {
                    gs: fv["_gs"].as_u64().unwrap(),
                    at: at(&fv["at"]),
                    yaw: fv["ai"]["yaw"].as_f64().unwrap_or(0.0),
                };
                let h = &args[4];
                let how = (!h.is_null()).then(|| How {
                    round: h.get("round").is_some_and(|x| x == true),
                    peer: h.get("peer").is_some_and(|x| x == true),
                    from_player: h.get("fromPlayer").is_some_and(|x| x == true),
                });
                let ok = args[7].as_bool().unwrap();
                let mut frames = Vec::new();
                let answer = tell(
                    &foe,
                    args[2].as_str().unwrap(),
                    args[3].as_f64().unwrap(),
                    striker.as_ref(),
                    how,
                    cause_of(&args[5]),
                    args[6].as_bool().unwrap(),
                    &mut |fr| {
                        frames.push(fr);
                        ok
                    },
                );
                let answer = json!(answer.map(|t| match t {
                    Told::Ally => "ally",
                    Told::Charge => "charge",
                    Told::Hit => "hit",
                }));
                if frames.is_empty() {
                    answer
                } else {
                    json!({ "answer": answer, "frames": frames })
                }
            }
            other => panic!("unknown case {other}"),
        };
        check(n, args, &got, want);
        seen += 1;
    }
    assert_eq!(seen, all.len());
}
