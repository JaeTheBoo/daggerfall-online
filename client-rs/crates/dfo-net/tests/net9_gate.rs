//! The Gate's fight and floor held to the JS: `conformance/net9gate.fixture.mjs` handed synthetic relay words (each
//! through src/net/wire.js validGateOut) to the real gate link and recorded its state after each, and the floor the court
//! host lays from it at a few instants (fixtures/net9gate/gate.json); [`dfo_net::gate_feed::GateBook`] reads the same
//! words to the same state, number for number, and lays the same shapes.

use dfo_hosts::events::gate_telegraph::TelegraphShape;
use dfo_net::gate_feed::{GateBook, GateFloorRow};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net9gate/gate.json");
    serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net9gate")).unwrap()
}

/// A number as JSON writes it: NaN and the infinities `null`.
fn n(v: f64) -> Value {
    serde_json::Number::from_f64(v).map_or(Value::Null, Value::Number)
}
fn pair(p: [f64; 2]) -> Value {
    json!([n(p[0]), n(p[1])])
}
fn shape_json(s: &TelegraphShape) -> Value {
    json!({
        "kind": s.kind, "origin": pair(s.origin), "yaw": n(s.yaw), "r": n(s.r), "halfArc": n(s.half_arc),
        "body": n(s.body), "end": pair(s.end), "halfW": n(s.half_w), "r0": n(s.r0), "r1": n(s.r1),
        "points": s.points.iter().map(|&p| pair(p)).collect::<Vec<_>>(), "n": n(s.n), "t": n(s.t),
        "flash": n(s.flash), "alpha": n(s.alpha), "color": s.color.map(n), "edge": s.edge.map(n), "runS": n(s.run_s),
        "pool": s.pool, "court": s.court, "style": s.style, "since": n(s.since), "span": n(s.span), "after": n(s.after),
    })
}
fn floor_json(f: &GateFloorRow) -> Value {
    json!({
        "centre": f.centre.map(n),
        "courts": f.courts.iter().map(|c| json!({"k": c.k, "centre": pair(c.centre), "r": n(c.r), "live": c.live})).collect::<Vec<_>>(),
        "shapes": f.shapes.iter().map(shape_json).collect::<Vec<_>>(),
    })
}

/// Where the JSON differs: numbers bit for bit (an integer and its float one number), keys as sets.
fn diff(path: &str, a: &Value, b: &Value) -> Option<String> {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            (x.to_bits() != y.to_bits() && !(x == 0.0 && y == 0.0)).then(|| format!("{path}: {x:?} != {y:?}"))
        }
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                return Some(format!("{path}: {} items != {}", x.len(), y.len()));
            }
            x.iter().zip(y).enumerate().find_map(|(i, (p, q))| diff(&format!("{path}[{i}]"), p, q))
        }
        (Value::Object(x), Value::Object(y)) => {
            let mut kx: Vec<_> = x.keys().collect();
            let mut ky: Vec<_> = y.keys().collect();
            kx.sort();
            ky.sort();
            if kx != ky {
                return Some(format!("{path}: keys {kx:?} != {ky:?}"));
            }
            x.iter().find_map(|(k, v)| diff(&format!("{path}.{k}"), v, &y[k]))
        }
        _ => (a != b).then(|| format!("{path}: {a} != {b}")),
    }
}

#[test]
fn the_gate_folds_and_lays_its_floor_as_the_js_does() {
    let fx = fixture();
    let mark_at = |k: usize| (k == 0).then_some([1.5, 2.5]);
    let mut book = GateBook::default();
    let steps = fx["steps"].as_array().unwrap();
    let mut floors = 0;
    for (i, step) in steps.iter().enumerate() {
        let now = step["now"].as_f64().unwrap();
        assert!(book.heard("onGate", &[step["word"].clone(), json!("gate:room")], now));
        if let Some(d) = diff("state", book.state(), &step["state"]) {
            panic!("step {i} ({}): {d}", step["word"]["k"]);
        }
        for look in step["floors"].as_array().unwrap() {
            let t = look["t"].as_f64().unwrap();
            let got = book.floor(t, &mark_at).map_or(Value::Null, |f| floor_json(&f));
            if let Some(d) = diff("floor", &got, &look["floor"]) {
                panic!("step {i} ({}) at +{}: {d}", step["word"]["k"], t - now);
            }
            floors += 1;
        }
    }
    assert!(steps.len() >= 50 && floors >= 60, "the fixture is whole: {} words, {floors} floors", steps.len());
}
