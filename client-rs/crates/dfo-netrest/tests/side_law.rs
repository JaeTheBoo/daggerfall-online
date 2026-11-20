//! The heraldry index, the blows' queue and the Lost and Found's law held to the JS: every case of
//! `conformance/fixtures/netrest/side_law.json`.

mod common;
use common::{check, f};

use dfo_netrest::side::{heraldry, hit_pend, lost};
use serde_json::{json, Value};

const MIN_CASES: usize = 190;

#[test]
fn side_law() {
    check("side_law.json", MIN_CASES, |name, args| match name {
        "herald.of" => heraldry::heraldry_of(Some(&args[0])).unwrap_or(Value::Null),
        "herald.index" => {
            let idx = heraldry::heraldry_index(args[0].as_array().unwrap());
            let rows: Vec<Value> = idx.iter().map(|(t, e)| json!([t, e.name, e.heraldry])).collect();
            let tags = ["AA", "BB", "CC", "EE", "FF", "II", "ZZ"];
            let named: Vec<Value> = tags
                .iter()
                .map(|t| {
                    json!([
                        heraldry::arms_named(&idx, t, None),
                        heraldry::arms_named(&idx, t, Some(Some("Alpha"))),
                        heraldry::arms_named(&idx, t, Some(None)),
                    ])
                })
                .collect();
            let by_tag: Vec<Value> = idx.iter().map(|(t, e)| json!([t, e.heraldry])).collect();
            json!([rows, named, by_tag])
        }
        "pend.run" => {
            let mut p = hit_pend::HitPend::new(f(&args[0]) as usize, f(&args[1]));
            let mut out = Vec::new();
            for op in args[2].as_array().unwrap() {
                let (o, now, room, open) = (&op[0], f(&op[1]), op[2].as_str(), op[3].as_bool().unwrap());
                let mut send = |_: &Value| open;
                let ret = match o[0].as_str().unwrap() {
                    "send" => json!(p.send(&o[1], o[2].as_f64().map(|x| x as u64), room, now, &mut send)),
                    "flush" => json!(p.flush(room, now, &mut send)),
                    _ => {
                        p.clear();
                        Value::Null
                    }
                };
                let settled: Vec<Value> = p.settled.drain(..).map(|s| json!([s.fate, s.sent])).collect();
                let warns: Vec<String> = p.warnings.drain(..).collect();
                out.push(json!([ret, p.held(), settled, warns]));
            }
            Value::Array(out)
        }
        "lost.consts" => json!([
            lost::LOST_BATCH,
            lost::LOST_INDEX_MAX,
            lost::LOST_ITEM_BYTES,
            lost::LOST_BODY_MAX,
            lost::LOST_WINDOW_S,
            lost::LOST_WAITING_MAX,
            lost::LOST_OWED_MAX_MS,
            lost::LOST_FINAL
        ]),
        "lost.kill" => {
            let k = lost::lost_kill_of(Some(&args[0]));
            let batch = k.as_ref().map(|k| lost::lost_batch_of(k["key"].as_str().unwrap(), 31.0));
            json!([k, batch])
        }
        "lost.isBatch" => json!(lost::is_lost_batch(Some(&args[0]))),
        "lost.pieces" => lost::lost_pieces_of(Some(&args[0])),
        _ => panic!("unknown case {name}"),
    });
}
