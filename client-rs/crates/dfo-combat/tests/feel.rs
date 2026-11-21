//! Replays conformance/fixtures/combat/feel/feel.json (conformance/combat_feel.fixture.mjs, the real src/net/combatFeel.js and
//! src/scenes/puppetLead.js) call by call and compares every answer, count and snapshot, numbers bit for bit.

use dfo_combat::feel::*;
use serde_json::Value;

fn fixture() -> Value {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/combat/feel/feel.json");
    serde_json::from_str(&std::fs::read_to_string(p).expect("run `node conformance/run-all.mjs` first")).unwrap()
}

/// A number as the fixture wrote it (NaN, the infinities and -0 as strings).
fn num(v: &Value) -> Option<f64> {
    match v.as_str() {
        Some("NaN") => Some(f64::NAN),
        Some("Infinity") => Some(f64::INFINITY),
        Some("-Infinity") => Some(f64::NEG_INFINITY),
        Some("-0") => Some(-0.0),
        Some(_) => None,
        None => v.as_f64(),
    }
}

/// The two values alike, numbers by their bits.
fn alike(rust: &Value, js: &Value, path: &str) {
    if let (Some(a), Some(b)) = (rust.as_f64(), num(js)) {
        assert!(a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()), "{path}: rust {a:?} js {b:?}");
        return;
    }
    match (rust, js) {
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: keys rust {:?} js {:?}", a.keys(), b.keys());
            for (k, v) in b {
                alike(a.get(k).unwrap_or_else(|| panic!("{path}.{k} missing")), v, &format!("{path}.{k}"));
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: length");
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                alike(x, y, &format!("{path}[{i}]"));
            }
        }
        _ => assert_eq!(rust, js, "{path}"),
    }
}

fn pos(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [0, 1, 2].map(|i| a[i].as_f64().unwrap()))
}

#[test]
fn a_scripted_fight_feels_the_same() {
    let f = fixture();
    for (r, run) in f["runs"].as_array().unwrap().iter().enumerate() {
        let mut feel = CombatFeel::new(
            num(&run["start"]).unwrap(),
            num(&run["windowMs"]).unwrap(),
            run["max"].as_u64().unwrap() as usize,
        );
        for (k, s) in run["steps"].as_array().unwrap().iter().enumerate() {
            let at = num(&s["at"]).unwrap();
            feel.rid = s["rid"].as_str().map(str::to_string);
            feel.pos = pos(&s["pos"]);
            let call = s["call"].as_array().unwrap();
            let what = format!("run {r} step {k} {}", call[0]);
            let res: Value = match call[0].as_str().unwrap() {
                "heard" => {
                    feel.heard(&call[1], at);
                    Value::Null
                }
                "said" => {
                    feel.said(&call[1], at);
                    Value::Null
                }
                "foesFrame" => {
                    feel.foes_frame(&call[1], at);
                    Value::Null
                }
                "blowLanded" => {
                    feel.blow_landed(
                        call[1].as_i64().unwrap(),
                        call[2].as_bool().unwrap(),
                        call[3].as_str().unwrap(),
                        at,
                    );
                    Value::Null
                }
                "due" => feel.due(at).unwrap_or(Value::Null),
                "roundTrip" => {
                    feel.round_trip(num(&call[1]).unwrap(), at);
                    Value::Null
                }
                "frame" => {
                    feel.frame(num(&call[1]).unwrap(), at);
                    Value::Null
                }
                "samples" => {
                    let m: serde_json::Map<String, Value> =
                        feel.samples(at).into_iter().map(|(n, v)| (n.to_string(), serde_json::json!(v))).collect();
                    Value::Object(m)
                }
                "reset" => {
                    feel.reset();
                    Value::Null
                }
                "snapshot" => feel.snapshot(at),
                other => panic!("unknown call {other}"),
            };
            alike(&res, &s["res"], &what);
            assert_eq!(feel.served(), s["served"].as_bool().unwrap(), "{what} served");
            assert_eq!(feel.fighting(at), s["fighting"].as_bool().unwrap(), "{what} fighting");
            if !s["counts"].is_null() {
                alike(&feel.counts().to_value(), &s["counts"], &format!("{what} counts"));
            }
        }
        let last = run["steps"].as_array().unwrap().last().unwrap();
        alike(&feel.snapshot(num(&last["at"]).unwrap()), &run["end"], &format!("run {r} end"));
    }
}

#[test]
fn the_puppet_leads_its_last_word() {
    let f = fixture();
    for (n, steps) in f["leads"].as_array().unwrap().iter().enumerate() {
        let mut p = Puppet::default();
        for (k, s) in steps.as_array().unwrap().iter().enumerate() {
            p.moving = s["moving"].as_bool().unwrap();
            p.tm = s["tm"].as_i64();
            let led = puppet_lead(&mut p, pos(&s["t"]).unwrap(), num(&s["now"]).unwrap());
            for i in 0..3 {
                let js = s["led"][i].as_f64().unwrap();
                assert_eq!(led[i].to_bits(), js.to_bits(), "lead {n} step {k} [{i}]: rust {} js {js}", led[i]);
            }
        }
    }
}

#[test]
fn spreads() {
    let f = fixture();
    for c in f["spreads"].as_array().unwrap() {
        let v: Vec<f64> = c["v"].as_array().unwrap().iter().map(|x| num(x).unwrap()).collect();
        let s = spread_of(&v);
        let o = &c["out"];
        assert_eq!(s.n as u64, o["n"].as_u64().unwrap());
        for (got, k) in [(s.p50, "p50"), (s.p95, "p95"), (s.p99, "p99")] {
            assert_eq!(got.map(f64::to_bits), num(&o[k]).map(f64::to_bits), "{k} of {v:?}");
        }
    }
}

#[test]
fn nan_reads_as_the_js_does() {
    // Math.ceil(NaN) indexes nothing; Float64Array sorts every NaN last, whatever its sign
    assert_eq!(percentile_of(&[1.0, 2.0], f64::NAN), None);
    assert_eq!(spread_of(&[-f64::NAN, 1.0]).p50, Some(1.0));
}
