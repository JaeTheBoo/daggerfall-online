//! jungleRoadside.js against the JS (conformance/dfo-rulesr/c_roadside.mjs).
mod common;

use common::{check, f, num, samples_of};
use serde_json::{json, Value};

use dfo_rulesr::jungle_roadside::{
    highest_drawn, lowest_drawn, pair_record, stand_pairs, turn_xz, PairJob, EDGE_MIN, JUNGLE_PAIRS,
    JUNGLE_PAIR_MEASURES, JUNGLE_ROADSIDE, PAIR_MEASURE_STEP, UNDER_CELL, UNDER_TOP,
};
use dfo_terrain::pathdata::Paths;
use dfo_terrain::roads::RoadNet;

fn n(x: f64) -> Value {
    num(x)
}

fn table() -> Value {
    let r = JUNGLE_ROADSIDE;
    json!({
        "pairs": JUNGLE_PAIRS.iter().map(|p| json!({ "key": p.key, "file": p.file, "trees": p.trees })).collect::<Vec<_>>(),
        "measures": JUNGLE_PAIR_MEASURES.iter().map(|m| json!({
            "roots": m.roots, "base": m.base, "feet": m.feet, "height": m.height, "over": m.over, "reach": m.reach,
            "under": m.under })).collect::<Vec<_>>(),
        "roadside": { "first": r.first, "step": r.step, "end": r.end, "jitter": r.jitter, "chance": r.chance,
            "scale": r.scale, "sink": r.sink, "bury": r.bury, "headroom": r.headroom, "clear": r.clear, "salt": r.salt },
        "edge": EDGE_MIN, "step": PAIR_MEASURE_STEP, "top": UNDER_TOP, "cell": UNDER_CELL,
        "records": JUNGLE_PAIRS.iter().map(|p| [pair_record(p, 0), pair_record(p, 1)]).collect::<Vec<_>>(),
    })
}

/// c_roadside.mjs tileOk and trailOk.
fn tile_ok(tx: i32, ty: i32) -> bool {
    (tx * 31 + ty * 17) % 23 != 0
}
fn trail_ok(x: f64, z: f64, r: f64) -> bool {
    (x + z + r).floor() % 13.0 != 0.0
}

fn pairs_case(a: &[Value]) -> Value {
    let (px, py) = (f(&a[0]) as i32, f(&a[1]) as i32);
    let hm = samples_of(f(&a[2]) as u32, px, py, f(&a[3]), f(&a[4]));
    let mut net = RoadNet {
        roads: vec![0; 500_000],
        tracks: vec![0; 500_000],
        rivers: vec![0; 500_000],
        streams: vec![0; 500_000],
    };
    if let Some(cells) = a[5].as_array() {
        for c in cells {
            let i = f(&c[0]) as usize + f(&c[1]) as usize * 1000;
            net.roads[i] = f(&c[2]) as u8;
            net.tracks[i] = f(&c[3]) as u8;
        }
    }
    let paths = Paths { net: &net, past: None };
    let out = stand_pairs(&PairJob {
        px,
        py,
        net: (!a[5].is_null()).then_some(&paths),
        heightmap: &hm,
        tile_ok: &tile_ok,
        trail_ok: &trail_ok,
    });
    json!(out
        .iter()
        .map(|p| json!({
            "kind": p.kind, "js": n(p.js), "turn": n(p.turn), "ax": n(p.ax), "az": n(p.az), "y": n(p.y),
            "trees": p.trees.iter().map(|t| json!({ "species": t.species, "record": t.record, "x": n(t.x), "z": n(t.z),
                "y": n(t.y) })).collect::<Vec<_>>(),
        }))
        .collect::<Vec<_>>())
}

#[test]
fn roadside_pairs_match_the_js() {
    check("c_roadside.json", 150, |name, a| match name {
        "table" => table(),
        "turnXZ" => json!(turn_xz(f(&a[0]), f(&a[1]), f(&a[2])).map(n)),
        "drawn" => {
            let hm = samples_of(f(&a[0]) as u32, f(&a[1]) as i32, 20, f(&a[2]), f(&a[3]));
            let corners: Vec<[f64; 2]> = a[7].as_array().unwrap().iter().map(|c| [f(&c[0]), f(&c[1])]).collect();
            json!({ "lo": n(lowest_drawn(&hm, f(&a[4]), f(&a[5]), f(&a[6]))), "hi": n(highest_drawn(&hm, &corners)) })
        }
        "standPairs" => pairs_case(a),
        _ => panic!("unknown case {name}"),
    });
}
