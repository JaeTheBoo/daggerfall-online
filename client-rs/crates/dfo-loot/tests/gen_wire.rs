//! The generator group's wire leaves against the JS (conformance/loot/gen-wire.mjs): src/systems/loot/grantUid.js, src/systems/loot/serverBodies.js,
//! src/systems/loot/lifeAdds.js and src/net/bodyLoot.js.
mod common;

use dfo_items::law::NoArena;
use dfo_items::{Item, ItemRules, Rri};
use dfo_loot::body_loot::{self as bl, Digest, PeerRules, Record, Verdict, VerdictLedger, WireClaim};
use dfo_loot::grant_uid::{grant_uid, grant_uid_key, Grant, Place};
use dfo_loot::life_adds::{life_adds_of, LootBuilt};
use dfo_loot::server_bodies::is_quest_piece;
use dfo_loot::shared::seeded_rolls;
use serde_json::{json, Value};

fn word(d: Option<&Digest>) -> Value {
    d.map_or(Value::Null, |d| {
        let c: Vec<Value> = d.c.iter().map(|(p, n)| json!([p, n])).collect();
        json!({ "g": d.g, "l": d.l, "x": d.x.hex(), "c": c })
    })
}

fn record_name(r: &Record) -> Value {
    match r {
        Record::Bad => "BAD".into(),
        Record::Hidden => "HIDDEN".into(),
        Record::Piece(it) => it.to_value(),
    }
}

fn slots(v: &Value) -> Vec<Option<Record>> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| match x.as_str() {
            Some("B") => Some(Record::Bad),
            Some("H") => Some(Record::Hidden),
            Some(_) => Some(Record::Piece(Item::default())),
            None => None,
        })
        .collect()
}

#[test]
fn wire_matches_the_js() {
    let rules = ItemRules::new(Rri::default());
    let unlocked = |_: &Item| false;
    let peer = PeerRules { rules: &rules, realm_locked: &unlocked };
    common::check("gen-wire.json", 700, |name, a| match name {
        "grantUid" => {
            let g = &a[0];
            let grant = Grant {
                room: g["room"].as_str().unwrap().into(),
                canon: g["canon"].as_str().unwrap().into(),
                g: common::f(&g["g"]),
                bonus: g["bonus"].as_bool().unwrap(),
                p: match &g["p"] {
                    Value::String(s) => Place::Stored(s.clone()),
                    v => Place::Base(common::f(v)),
                },
                ci: g["ci"].as_str().map(str::to_string),
                before: g["before"].as_f64(),
            };
            json!({ "key": grant_uid_key(&grant), "uid": grant_uid(&grant) })
        }
        "isQuestPiece" => json!(is_quest_piece(&Item::from_value(&a[0]).unwrap())),
        "lifeAddsOf" => {
            let built = a[0].as_array().map(|l| LootBuilt {
                list: 1,
                counts: l.iter().map(|e| (e[0].as_u64().unwrap(), common::f(&e[1]))).collect(),
            });
            let items: Vec<(u64, Item)> = a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| (v["id"].as_u64().unwrap(), Item::from_value(v).unwrap()))
                .collect();
            let list = if a[2].as_bool().unwrap() { 2 } else { 1 };
            Value::Array(life_adds_of(built.as_ref(), list, &items, &peer).iter().map(Item::to_value).collect())
        }
        "validDigest" => word(bl::valid_digest(&a[0]).as_ref()),
        "validDigestEntry" => {
            bl::valid_digest_entry(&a[0]).map_or(Value::Null, |(i, d)| json!({ "i": i, "digest": word(Some(&d)) }))
        }
        "digest" => {
            let mk = |o: &Value| {
                let taken: Vec<f64> = o["taken"].as_array().unwrap().iter().map(common::f).collect();
                let counts: Vec<(i64, f64)> = o["counts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|e| (e[0].as_i64().unwrap(), common::f(&e[1])))
                    .collect();
                // a Map keeps a key's first place and its last value
                let mut dedup: Vec<(i64, f64)> = Vec::new();
                for (p, n) in counts {
                    match dedup.iter_mut().find(|(q, _)| *q == p) {
                        Some(e) => e.1 = n,
                        None => dedup.push((p, n)),
                    }
                }
                bl::digest_word(7.0, common::f(&o["l"]), &taken, &dedup)
            };
            let (wa, wb) = (mk(&a[0]), mk(&a[1]));
            let (da, db) = (bl::valid_digest(&wa.to_value()), bl::valid_digest(&wb.to_value()));
            let merged = match (da, db) {
                (Some(mut da), Some(db)) => {
                    let ch = bl::merge_digest(&mut da, &db);
                    json!({ "changed": ch, "d": word(Some(&da)) })
                }
                _ => Value::Null,
            };
            json!({ "wa": wa.to_value(), "wb": wb.to_value(), "ea": bl::digest_entry(common::f(&a[2]), &wa),
                "ka": bl::digest_key(&wa), "kb": bl::digest_key(&wb), "merged": merged })
        }
        "hexOfPlaces" => json!(bl::hex_of_places(a[0].as_array().unwrap().iter().map(common::f))),
        "validPeek" => bl::valid_peek(&a[0]).map_or(Value::Null, |v| json!(v)),
        "validClaims" => bl::valid_claims(&a[0], a[1].as_str().unwrap()).map_or(Value::Null, |v| {
            Value::Array(v.iter().map(|c| json!({ "id": c.id, "p": c.p, "n": c.n })).collect())
        }),
        "validVerdicts" => bl::valid_verdicts(&a[0]).map_or(Value::Null, |v| {
            Value::Array(v.iter().map(|c| json!({ "id": c.id, "g": c.g, "withdrawn": c.withdrawn })).collect())
        }),
        "validRecords" => bl::valid_records(&a[0])
            .map_or(Value::Null, |v| Value::Array(v.iter().map(|(p, r)| json!([p, r])).collect())),
        "pageOfRecords" => {
            let places: Vec<usize> = a[0].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
            let recs: Vec<Option<Value>> =
                a[1].as_array().unwrap().iter().map(|v| (!v.is_null()).then(|| v.clone())).collect();
            Value::Array(bl::page_of_records(&places, &recs, 4000).iter().map(|(p, r)| json!([p, r])).collect())
        }
        "peekFrame" => bl::peek_frame("p1", None, 3.0, &[1, 2]),
        "claimsFrame" => {
            bl::claims_frame("p1", Some("k"), 3.0, 9.0, &[WireClaim { id: "me:s:1".into(), p: 2, n: 5.0 }])
        }
        "answerFrame" => {
            let d = bl::DigestWord { g: 1.0, l: 2.0, x: "1".into(), c: None };
            bl::answer_frame("p1", Some("k"), 3.0, &d, &[(1, json!({ "a": 1 }))])
        }
        "verdictFrame" => bl::verdict_frame("p1", Some("k"), 3.0, None, &[("me:s:1".into(), 2.0)]),
        "verdictFrame2" => {
            let d = bl::DigestWord { g: 1.0, l: 2.0, x: "1".into(), c: Some(vec![(1, 2.0)]) };
            bl::verdict_frame("p1", None, 3.0, Some(&d), &[("me:s:1".into(), 2.0)])
        }
        "readRecord" => record_name(&bl::read_record(&a[0], &peer, &NoArena)),
        "shareableRecord" => {
            let it = Item::from_value(&a[0]).unwrap();
            bl::shareable_record(&it, &peer, &NoArena).map_or(Value::Null, |i| i.to_value())
        }
        "bodyStateOf" => {
            let d = (!a[0].is_null()).then(|| bl::valid_digest(&a[0]).unwrap());
            let s = bl::body_state_of(d.as_ref(), &slots(&a[1]));
            json!(format!("{s:?}").to_lowercase())
        }
        "placesLacking" => json!(bl::places_lacking(&bl::valid_digest(&a[0]).unwrap(), &slots(&a[1]), 2)),
        "verdictLedger" => {
            let mut r = seeded_rolls(a[0].as_str().unwrap());
            let mut led = VerdictLedger::new(1000.0, 5);
            let mut steps = Vec::new();
            let mut now = 0.0;
            for k in 0..30 {
                now += (r() * 300.0).floor();
                let id = format!("p:s:{}", (r() * 8.0).floor());
                if r() < 0.5 {
                    let v = Verdict {
                        to: "x".into(),
                        i: k as f64,
                        bg: 1.0,
                        p: (k % 3) as f64,
                        g: (k % 2) as f64,
                        at: 0.0,
                        in_flight: 0.0,
                        flight_at: 0.0,
                    };
                    led.set(&id, v, now);
                    steps.push(json!(["set", id, k, now, led.size()]));
                } else {
                    let e = led.get(&id, now).map(|e| json!({ "i": e.i, "at": e.at }));
                    steps.push(json!(["get", id, now, e, led.size()]));
                }
            }
            Value::Array(steps)
        }
        other => panic!("no case {other}"),
    });
}
