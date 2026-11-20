//! A berth's geometry and the quays against the JS: conformance/fixtures/sysb/naval_harbour.json.

mod common;

use common::{check, f, num};
use dfo_sysb::naval::quays::*;
use dfo_sysb::naval::ship_life::*;
use serde_json::{json, Value};

fn p2(v: &Value) -> [f64; 2] {
    [f(&v[0]), f(&v[1])]
}

fn v2(p: [f64; 2]) -> Value {
    json!([num(p[0]), num(p[1])])
}

fn h(v: &Value) -> i64 {
    f(v) as i64
}

fn berth(v: &Value) -> Berth {
    Berth { pos: p2(&v["pos"]), yaw: f(&v["yaw"]), normal: p2(&v["normal"]) }
}

fn size_json(s: HullSize) -> Value {
    json!({ "length": num(s.length), "halfWidth": num(s.half_width), "bowZ": num(s.bow_z), "aftZ": num(s.aft_z) })
}

// JS `%` keeps the dividend's sign, as Rust's f64 `%` does.
fn water(x: f64, z: f64) -> bool {
    ((x / 7.0).floor() + (z / 5.0).floor()) % 9.0 != 0.0 && x < 140.0
}

fn docks() -> Vec<DockBerth> {
    let b = |pos, yaw| Berth { pos, yaw, normal: [0.6, -0.8] };
    vec![
        DockBerth {
            key: "a".into(),
            index: 0.0,
            berth: b([100.0, 50.0], 0.3),
            hull: Some(4),
            name: Some("Pier".into()),
            free: true,
        },
        DockBerth { key: "a".into(), index: 1.0, berth: b([110.0, 60.0], 0.3), hull: None, name: None, free: false },
        DockBerth {
            key: "b".into(),
            index: 2.0,
            berth: b([90.0, 45.0], 0.3 + std::f64::consts::PI),
            hull: Some(2),
            name: None,
            free: true, // the JS leaves it unset, and only `free === false` closes a berth
        },
    ]
}

fn dock_args(a: &[Value]) -> Option<Dock> {
    let pos = [f(&a[0][0]), f(&a[0][1]), f(&a[0][2])];
    dock_for(pos, f(&a[1]), h(&a[2]), &docks())
}

#[test]
fn naval_harbour_matches_js() {
    let keep = |x: f64, z: f64| x > 120.0 && z > 30.0;
    let ground = |x: f64, _z: f64| if x > 115.0 { 0.5 } else { -1.0 };
    check("naval_harbour.json", 700, |name, a| {
        match name {
        "hullSize" => size_json(hull_size(h(&a[0]))),
        "berthSize" => size_json(berth_size(h(&a[0]))),
        "reachOf" => num(reach_of(h(&a[0]))),
        "gridClearOf" => num(grid_clear_of(h(&a[0]), f(&a[1]))),
        "gangwaySide" => v2(gangway_side(h(&a[0]))),
        "draftOf" => num(draft_of(f(&a[0]))),
        "deepestBerther" => json!(deepest_berther()),
        "alongside" => {
            let b = berth(&a[0]);
            v2(alongside(b.pos, b.normal, h(&a[1]), h(&a[2])))
        }
        "footprintClear" => json!(footprint_clear(p2(&a[0]), f(&a[1]), h(&a[2]), &|x, z, _| water(x, z))),
        "quayBox" => json!(quay_box(p2(&a[0]), f(&a[1]), p2(&a[2]), h(&a[3])).map(v2).to_vec()),
        "waterplaneHalf" => num(waterplane_half(f(&a[0]), h(&a[1]))),
        "berthStands" => {
            let land = BerthLand {
                keep: a[4].as_bool().unwrap().then_some(&keep as &dyn Fn(f64, f64) -> bool),
                ground: a[5].as_bool().unwrap().then_some(&ground as &dyn Fn(f64, f64) -> f64),
                water: &water,
            };
            json!(berth_stands(p2(&a[0]), f(&a[1]), p2(&a[2]), h(&a[3]), &land, a[6].as_bool().unwrap()))
        }
        "boxesMeet" => {
            let q = |v: &Value| [p2(&v[0]), p2(&v[1]), p2(&v[2]), p2(&v[3])];
            json!(boxes_meet(&q(&a[0]), &q(&a[1])))
        }
        "ringOver" => {
            let ring: Vec<[f64; 2]> = a[0].as_array().unwrap().iter().map(p2).collect();
            let clr = |p: [f64; 2], q: [f64; 2]| !(p[0] > 0.0 && q[1] < 0.0);
            json!(ring_over(&ring, [0.0, 0.0], &clr).into_iter().map(v2).collect::<Vec<_>>())
        }
        "errandRng" => {
            let mut r = errand_rng(f(&a[0]));
            let (x, y) = (r(), r());
            json!([num(x), num(y), num(dwell_of(&mut r))])
        }
        "quayFrame" => {
            let q = quay_frame(&berth(&a[0]), h(&a[1]));
            json!({ "origin": v2(q.origin), "theta": num(q.theta), "zSign": num(q.z_sign),
                "halfWidth": num(q.half_width), "z0": num(q.z0), "z1": num(q.z1) })
        }
        "quayToScene" => v2(quay_to_scene(&quay_frame(&berth(&a[0]), h(&a[1])), f(&a[2]), f(&a[3]))),
        "sceneToQuay" => {
            v2(scene_to_quay(&quay_frame(&berth(&a[0]), h(&a[1])), f(&a[2]) + 100.0, f(&a[3]) - 3.0))
        }
        "keyHash" => json!(key_hash(a[0].as_str().unwrap())),
        "lanternHead" => json!(lantern_head(f(&a[0]), f(&a[1]), f(&a[2])).map(num).to_vec()),
        "jettyLanternHead" => json!(jetty_lantern_head(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3])).map(num).to_vec()),
        "dockFor" => dock_args(a).map_or(Value::Null, |d| {
            json!({ "key": d.key, "index": num(d.index), "name": d.name, "pos": v2(d.pos), "yaw": num(d.yaw), "d": num(d.d) })
        }),
        "madeFast" => json!(made_fast(f(&a[1]), dock_args(a).as_ref())),
        "warpStep" => {
            let d = dock_args(a).unwrap();
            let (pos, yaw) = warp_step([f(&a[0][0]), f(&a[0][2])], f(&a[1]), &d, f(&a[3]));
            json!({ "pos": v2(pos), "yaw": num(yaw) })
        }
        "quaySide" => num(quay_side(f(&a[0]), p2(&a[1]))),
        "gangwayFoot" => {
            let (x, y) = gangway_foot(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]));
            json!({ "x": num(x), "y": num(y) })
        }
        "landwardOf" => v2(landward_of(&berth(&a[0]))),
        _ => panic!("unknown case {name}"),
    }
    });
}
