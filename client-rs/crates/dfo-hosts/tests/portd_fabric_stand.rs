//! dfo_hosts::land::town_fabric_stand's planning against src/world/urban/townFabricStand.js
//! (conformance/portd-world/townplan.mjs): the capitals as the fabric reads them and their ends, a wall's gates, and a
//! city planned through fabricEnds and the ported planner.

use dfo_hosts::land::town_fabric_stand::*;
use dfo_scene::makers::town_plan::{FabricBlock, FabricRecord};
use dfo_scene::makers::townwall::{Piece, TownWall, GATE};
use serde_json::{json, Value};

fn fixture(name: &str) -> Value {
    let path = format!("{}/../../conformance/fixtures/portd-world/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let Ok(text) = std::fs::read_to_string(&path) else {
        panic!("{path} missing: run node conformance/run-all.mjs portd-world");
    };
    serde_json::from_str(&text).unwrap()
}
fn fnv(b: &[u8]) -> String {
    let h = b.iter().fold(0x811c9dc5u32, |h, &x| (h ^ x as u32).wrapping_mul(0x01000193));
    format!("{h:08x}")
}
/// Every number as an f64, so the JS's 100 and Rust's 100.0 compare.
fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), norm(v))).collect()),
        _ => v.clone(),
    }
}
fn bytes(v: &Value) -> Vec<u8> {
    serde_json::from_value(v.clone()).unwrap()
}

#[test]
fn capitals_gates_and_a_city_match_js() {
    let js = fixture("townstand");
    let caps: Vec<Value> = CAPITAL_FABRIC
        .iter()
        .map(|(a, rows, gates)| json!([a, rows, gates.iter().map(|c| c.to_string()).collect::<Vec<_>>()]))
        .collect();
    assert_eq!(norm(&json!(caps)), norm(&js["capitals"]));
    for (k, want) in js["capitalEnds"].as_array().unwrap().iter().enumerate() {
        let e = fabric_ends(&capital_fabric_town(k as u32 + 1).unwrap(), 512.0, 512.0);
        assert_eq!(
            norm(&json!({"mains": e.mains, "ends": e.ends, "centre": e.centre})),
            norm(want),
            "capital {}",
            k + 1
        );
    }
    let piece = |at: [f64; 2], out: [f64; 2], stretch: f64| Piece { model: GATE, at, out, stretch, thick: 1.0 };
    let wall = TownWall {
        line: Vec::new(),
        middle: [0.0; 2],
        gates: Vec::new(),
        frames: Vec::new(),
        pieces: vec![
            piece([10.0, 20.0], [0.0, 1.0], 1.0),
            Piece { model: 445, ..piece([0.0; 2], [1.0, 0.0], 1.0) },
            piece([-4.5, 7.0], [0.6, -0.8], 1.25),
        ],
        markers: Vec::new(),
    };
    let gates: Vec<Value> = wall_gates(&wall).iter().map(|g| json!({"at": g.at, "out": g.out})).collect();
    assert_eq!(norm(&json!(gates)), norm(&js["gates"]));

    let plan = fixture("townplan");
    let blocks: Vec<FabricBlock> = plan[0]["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| FabricBlock {
            automap: bytes(&b["automap"]),
            ground: bytes(&b["ground"]),
            records: b["records"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| FabricRecord {
                    x: r["x"].as_f64().unwrap(),
                    z: r["z"].as_f64().unwrap(),
                    id: r["id"].as_u64().map(|v| v as u32),
                    plate: (!r["plate"].is_null()).then(|| serde_json::from_value(r["plate"].clone()).unwrap()),
                })
                .collect(),
        })
        .collect();
    let city = FabricTown::Arena { walled_gates: None, location_type: TOWN_CITY };
    let p = plan_fabric(&city, 2, 2, |bx, by| blocks.get((by * 2 + bx) as usize), None, None, [0, 0], None, 4242);
    let c = &js["city"];
    assert_eq!(fnv(&p.plan.kind), c["kind"]);
    assert_eq!(fnv(&p.shut), c["shut"]);
    assert_eq!(json!(p.ends), c["ends"]);
    assert_eq!(json!(p.counts.yards), c["counts"]["yards"]);
}
