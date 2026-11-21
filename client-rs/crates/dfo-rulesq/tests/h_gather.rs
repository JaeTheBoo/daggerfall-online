//! src/scenes/gatherHost.js press, pressRow, rowLabel and a finished act's node going (finish, blowLanded, fallNow,
//! fell, answered) against the JS (conformance/dfo-rulesq/h_gather.mjs), the host's own functions run from its source.
mod common;

use common::check;
use dfo_rulesq::gather_press::{pick, press, ActFall, Answer, FallEvent, NodeNow, PressAsk, Pressed, Row};
use serde_json::{json, Value};

fn rows(v: &Value) -> Vec<Row> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| Row {
            id: r[0].as_str().unwrap().into(),
            verb: r[1].as_str().unwrap().into(),
            rest: r[2].as_str().map(Into::into),
            ready: r[3] == true,
            open: r[4] == true,
            loot: r[5] == true,
            need: r[6].as_str().unwrap().into(),
        })
        .collect()
}

fn pressed(p: Option<Pressed>, log: &mut Vec<Value>) {
    match p {
        Some(Pressed::Open(id)) => log.push(json!(["open", id])),
        Some(Pressed::Start { id, by_press }) => log.push(json!(["start", id, by_press])),
        None => {}
    }
}

fn events(ev: Vec<FallEvent>, key: &str) -> Vec<Value> {
    ev.into_iter()
        .map(|e| match e {
            FallEvent::Felled => json!(["felled", key]),
            FallEvent::Sound => json!(["sound"]),
            FallEvent::Restand => json!(["restand"]),
            FallEvent::Unwork => json!(["unwork"]),
            FallEvent::Stop => json!(["stop"]),
            FallEvent::Refused(e) => json!(["refused", key, e]),
            FallEvent::Hush => json!(["hush", key]),
            FallEvent::Feel => json!(["feel"]),
        })
        .collect()
}

fn replay(ops: &[Value]) -> Value {
    let mut out = Vec::new();
    let mut offered: Option<Vec<String>> = None;
    let mut a = ActFall::default();
    let (mut key, mut n) = (String::new(), 0);
    let mut node = NodeNow::default();
    for op in ops {
        match op[0].as_str().unwrap() {
            "press" => {
                let k = &op[1];
                let lit = k["lit"].as_str();
                let ask = PressAsk {
                    acting: k["acting"] == true,
                    click: k["click"] == true,
                    can: k["can"] == true,
                    yields: k["yields"] == true,
                    lit,
                };
                let mut log = Vec::new();
                let rs = rows(&op[2]);
                let opens = k["opens"] == true;
                let o = press(&ask, &rs, &mut |labels| {
                    log.push(json!(["choose", labels]));
                    opens
                });
                offered = o.offered;
                pressed(o.pressed, &mut log);
                out.push(json!([o.took, o.passed_on, o.passed_cast, log]));
            }
            "pick" => {
                let mut passed_on = String::new();
                let mut log = Vec::new();
                if let Some(ids) = &offered {
                    pressed(pick(ids, op[2].as_u64().unwrap() as usize, &rows(&op[3]), &mut passed_on), &mut log);
                }
                out.push(json!([passed_on, log]));
            }
            "finish" => {
                key = format!("node{n}");
                n += 1;
                a = ActFall::new(op[1] == true, op[2] == true);
                node = NodeNow { gone: op[4] == true, sound: op[5] == true, stood: op[6] == true };
                let ev = a.finish(op[3] == true, &node);
                out.push(json!([a.landing, a.fell, events(ev, &key)]));
            }
            "blow" => {
                node.gone = op[1] == true;
                let ev = a.blow_landed(&node);
                out.push(json!([a.landing, a.fell, a.whiff, events(ev, &key)]));
            }
            _ => {
                node.gone = op[2] == true;
                let r = match op[1].as_str().unwrap() {
                    "ok" => Answer::Ok,
                    "elsewhere" => Answer::Elsewhere,
                    "kept" => Answer::Kept,
                    "lapsed" => Answer::Lapsed,
                    e => Answer::Refused(Some(e.into())),
                };
                let ev = a.answered(&r, &node);
                out.push(json!([a.landing, a.fell, a.whiff, events(ev, &key)]));
            }
        }
    }
    Value::Array(out)
}

#[test]
fn h_gather() {
    check("h_gather.json", 100, |name, args| {
        assert_eq!(name, "script");
        replay(args[0].as_array().unwrap())
    });
}
