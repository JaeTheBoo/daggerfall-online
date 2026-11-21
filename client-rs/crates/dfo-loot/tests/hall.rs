//! The Elite hall law against the JS: the route, its proofs, the span solver and its bridges, the fair trail's support and
//! the Molten Rim, run on halls the JS laid (`conformance/loot/hall.mjs`).

mod common;

use common::{cases, check, f, num};
use dfo_loot::left::eg_hall::fair::{eg_support_at, eg_tube_edge_in, eg_void_step};
use dfo_loot::left::eg_hall::rim::eg_molten_rim;
use dfo_loot::left::eg_hall::route::{eg_route_in_hall, eg_route_road_at, Route};
use dfo_loot::left::eg_hall::route_proof::{eg_leg_refusal, eg_route_legs};
use dfo_loot::left::eg_hall::span::{
    builds_of, eg_bridge_ahead, eg_bridge_of, eg_course_of, eg_fast_cross, eg_fast_reach, eg_jump_reach,
    eg_pair_windows, eg_road_cross, eg_route_cross, eg_span_pairs_of, eg_span_proof, Cross, Pair,
};
use serde_json::{json, Value};

fn specs() -> Vec<Value> {
    cases("hall-specs.json").into_iter().map(|c| c[2].clone()).collect()
}

fn opt(x: Option<f64>) -> Value {
    x.map_or(Value::Null, num)
}

fn pair_out(p: &Pair) -> Value {
    json!({
        "a": p.a.as_ref().map(|s| num(s.i)), "b": p.b.as_ref().map(|s| num(s.i)), "edge": num(p.edge),
        "by": opt(p.by), "ay": opt(p.ay), "to": opt(p.to),
    })
}

fn cross_out(c: Cross) -> Value {
    json!({ "fast": num(c.fast), "median": num(c.median), "n": c.n })
}

fn p3(a: &Value) -> Option<[f64; 3]> {
    a.as_array().map(|v| [f(&v[0]), f(&v[1]), f(&v[2])])
}

#[test]
fn hall_law_matches_js() {
    let specs = specs();
    check("hall-law.json", 40_000, |name, a| {
        if name == "egJumpReach" {
            let h = f(&a[0]);
            let (r, ai) = eg_jump_reach(h);
            let (fr, fa) = eg_fast_reach(h);
            return json!([{ "reach": num(r), "air": num(ai) }, { "reach": num(fr), "air": num(fa) }]);
        }
        let spec = &specs[a[0].as_u64().unwrap() as usize];
        let n = |i: usize| f(&a[i]);
        match name {
            "egRouteOf" => {
                let r = Route::of(spec);
                json!({ "paths": r.paths, "ways": r.ways, "len": [num(r.len[0]), num(r.len[1])], "line": u8::from(r.line) })
            }
            "egRouteLen" => {
                let r = Route::of(spec);
                json!([num(r.len_of(0.0)), num(r.len_of(1.0))])
            }
            "egRouteAlongAt" => num(Route::of(spec).along_at(n(1), n(2), n(3), n(4))),
            "egRouteRoadAt" => json!(eg_route_road_at(spec, n(1), n(2), n(3))),
            "egRouteNear" => match Route::of(spec).near(n(1), n(2), n(3)) {
                Some((i, road, kind, p, d, along)) => json!({
                    "i": i, "road": road, "kind": kind, "x": num(p[0]), "y": num(p[1]), "z": num(p[2]), "d": num(d), "along": num(along)
                }),
                None => {
                    json!({ "i": -1, "road": 0, "kind": "", "x": num(f64::NAN), "y": num(f64::NAN), "z": num(f64::NAN), "d": num(f64::NAN), "along": num(f64::NAN) })
                }
            },
            "egRouteAhead" => {
                let o = Route::of(spec).ahead(n(1), n(2), n(3), n(4), n(5));
                json!([num(o[0]), num(o[1])])
            }
            "egRouteInHall" => json!(eg_route_in_hall(spec, n(1), n(2), n(3))),
            "egBridgeAhead" => json!(eg_bridge_ahead(spec, n(1), n(2))),
            "egSupportAt" => {
                json!(eg_support_at(spec, n(1), n(2), n(3), n(4), a[5].as_bool().unwrap(), n(6), &[], n(7)))
            }
            "egRouteAt" => {
                let o = Route::of(spec).at(n(1), n(2));
                json!([num(o[0]), num(o[1]), num(o[2])])
            }
            "egSpanPairs" => Value::Array(eg_span_pairs_of(spec).iter().map(pair_out).collect()),
            "egPairWindows" => {
                let p = eg_span_pairs_of(spec);
                let b = builds_of(f(&spec["v"]))[0];
                let w = eg_pair_windows(&p[a[1].as_u64().unwrap() as usize], b);
                json!({ "open": num(w.open), "worst12": num(w.worst12), "wait": num(w.wait), "clearRun": num(w.clear_run) })
            }
            "egBridgeOf" => {
                let p = eg_span_pairs_of(spec);
                match eg_bridge_of(spec, a[1].as_u64().unwrap() as usize, &p) {
                    Some(b) => {
                        json!({ "g": b.g, "road": num(b.road), "x": num(b.x), "w": num(b.w), "z0": num(b.z0), "z1": num(b.z1), "y0": num(b.y0), "y1": num(b.y1) })
                    }
                    None => Value::Null,
                }
            }
            "egSpanProof" => {
                let p = eg_span_proof(spec, a[1].as_bool().unwrap());
                json!({ "ok": p.ok, "why": p.why })
            }
            "egRouteCross" => cross_out(eg_route_cross(spec, n(1))),
            "egFastCross" => num(eg_fast_cross(spec, n(1))),
            "egRoadCross" => cross_out(eg_road_cross(spec, n(1), f64::NEG_INFINITY)),
            "egCourseOf" => match eg_course_of(spec, n(1)) {
                Some(c) => json!({
                    "road": num(c.road), "steps": c.steps.iter().map(|s| s["i"].clone()).collect::<Vec<_>>(),
                    "checkpoints": c.checkpoints.iter().map(|q| json!({ "x": num(q[0]), "y": num(q[1]), "z": num(q[2]), "r": num(q[3]) })).collect::<Vec<_>>(),
                    "end": num(c.end),
                }),
                None => Value::Null,
            },
            "egRouteLegs" => {
                let r = Route::of(spec);
                let legs = eg_route_legs(spec, &r);
                Value::Array(
                    legs[n(1) as usize]
                        .iter()
                        .map(|g| json!({
                            "i": g.i, "kind": g.kind, "road": g.road, "rise": num(g.rise), "plan": num(g.plan), "len": num(g.len),
                            "steps": g.steps.iter().map(|s| s["i"].clone()).collect::<Vec<_>>(), "z0": num(g.z0), "z1": num(g.z1),
                            "why": eg_leg_refusal(g),
                        }))
                        .collect(),
                )
            }
            "egMoltenRim" => eg_molten_rim(spec).to_json(),
            "egTubeEdgeIn" => num(eg_tube_edge_in(spec, n(1), n(2), n(3))),
            "egVoidStep" => {
                let from_y = n(1);
                let mut mem = None;
                let mut out = vec![];
                let mut prev: Option<[f64; 3]> = None;
                for (k, _) in (0..8).enumerate() {
                    let row = &a[2][k];
                    let b = p3(row).unwrap();
                    let hit = eg_void_step(&mut mem, spec, from_y, prev, b, k == 7);
                    out.push(json!([
                        prev.map(|p| json!([num(p[0]), num(p[1]), num(p[2])])),
                        [num(b[0]), num(b[1]), num(b[2])],
                        hit.map_or(-1, |h| h as i64)
                    ]));
                    prev = Some(b);
                }
                Value::Array(out)
            }
            _ => panic!("unknown case {name}"),
        }
    });
}
