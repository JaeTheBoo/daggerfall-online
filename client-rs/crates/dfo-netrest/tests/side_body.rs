//! A body's digest, the body frames' projections and the owner's verdict ledger held to the JS: every case of
//! `conformance/fixtures/netrest/side_body.json`.

mod common;
use common::{check, f};

use dfo_netrest::side::body_loot::{self as bl, ItemSlot};
use serde_json::{json, Value};

const MIN_CASES: usize = 200;

fn fs(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(f).collect()
}
fn dv(d: Option<bl::Digest>) -> Value {
    d.map_or(Value::Null, |d| d.to_value())
}
fn slots(v: &Value) -> Vec<ItemSlot> {
    let of = |s: &Value| match s.as_str() {
        Some("b") => ItemSlot::Bad,
        Some("h") => ItemSlot::Hidden,
        Some("p") => ItemSlot::Piece,
        _ => ItemSlot::Missing,
    };
    v.as_array().unwrap().iter().map(of).collect()
}
fn pairs(v: Vec<(usize, Value)>) -> Value {
    Value::Array(v.into_iter().map(|(p, r)| json!([p, r])).collect())
}

#[test]
fn side_body() {
    check("side_body.json", MIN_CASES, |name, args| match name {
        "body.consts" => json!([
            bl::GRANT_FRAME_MAX,
            bl::RECORD_BYTES_MAX,
            bl::BODY_PEEK_REACH,
            bl::PEEK_RETRY_MS,
            bl::PEEK_PLACES_MAX,
            bl::BODY_ASKS_PER_S,
            bl::VERDICT_KEEP_MS,
            bl::VERDICTS_MAX,
            bl::TAKES_PER_S,
            bl::TAKE_WINDOW_MS,
            bl::GRANT_BACK_MS,
            bl::DIGEST_HEX_MAX,
            bl::GENERATION_SPACE,
            bl::BODY_KEYS
        ]),
        "body.hex" => json!(bl::hex_of_places(&fs(&args[0]))),
        "body.word" => {
            let counts: Vec<(f64, f64)> = args[3].as_array().unwrap().iter().map(|p| (f(&p[0]), f(&p[1]))).collect();
            let w = bl::digest_word(f(&args[0]), f(&args[1]), &fs(&args[2]), &counts);
            json!([w, bl::digest_entry(f(&args[4]), &w), bl::digest_key(&w)])
        }
        "body.valid" => dv(bl::valid_digest(&args[0])),
        "body.entry" => bl::valid_digest_entry(&args[0]).map_or(Value::Null, |(i, d)| json!([i, d.to_value()])),
        "body.merge" => {
            let mut a = bl::valid_digest(&args[0]).unwrap();
            let b = bl::valid_digest(&args[1]).unwrap();
            let changed = bl::merge_digest(&mut a, &b);
            let again = bl::merge_digest(&mut a, &b);
            let items = slots(&args[2]);
            let gone: Vec<bool> =
                [0.0, 1.0, 63.0, 64.0, 65.0, 254.0, 300.0].iter().map(|p| bl::place_gone(&a, *p)).collect();
            json!([
                changed,
                again,
                a.to_value(),
                bl::body_state_of(Some(&a), &items),
                bl::places_lacking(&a, &items, f(&args[3]) as usize),
                gone
            ])
        }
        "body.state" => json!(bl::body_state_of(None, &[])),
        "body.peek" => json!(bl::valid_peek(&args[0])),
        "body.claims" => json!(bl::valid_claims(&args[0], args[1].as_str().unwrap())
            .map(|cs| cs.into_iter().map(|c| json!({"id": c.id, "p": c.p, "n": c.n})).collect::<Vec<_>>())),
        "body.verdicts" => json!(bl::valid_verdicts(&args[0])
            .map(|vs| vs.into_iter().map(|(id, g, w)| json!({"id": id, "g": g, "withdrawn": w})).collect::<Vec<_>>())),
        "body.records" => bl::valid_records(&args[0]).map_or(Value::Null, pairs),
        "body.page" => {
            let places: Vec<usize> = fs(&args[0]).into_iter().map(|p| p as usize).collect();
            pairs(bl::page_of_records(&places, args[1].as_array().unwrap(), f(&args[2]) as usize))
        }
        "body.ledger" => {
            let mut l = bl::VerdictLedger::new(f(&args[0]), f(&args[1]) as usize);
            let mut out = Vec::new();
            for op in args[2].as_array().unwrap() {
                let id = op[1].as_str().unwrap();
                let ret = match op[0].as_str().unwrap() {
                    "set" => {
                        let v = &op[2];
                        l.set(id, (v[0].as_str().unwrap(), f(&v[1]), f(&v[2]), f(&v[3]), f(&v[4])), f(&op[3]));
                        Value::Null
                    }
                    "get" => match l.get(id, f(&op[2])) {
                        Some(e) => {
                            let r = json!({"to": e.to, "i": e.i, "bg": e.bg, "p": e.p, "g": e.g, "at": e.at,
                                "inFlight": e.in_flight, "flightAt": e.flight_at});
                            e.in_flight += 1;
                            r
                        }
                        None => Value::Null,
                    },
                    _ => {
                        l.clear();
                        Value::Null
                    }
                };
                out.push(json!([ret, l.size()]));
            }
            Value::Array(out)
        }
        _ => panic!("unknown case {name}"),
    });
}
