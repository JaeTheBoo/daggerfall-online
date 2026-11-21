//! ambientLifeHost.js's worlds against the JS (conformance/rulesv/e_ambient_world.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesv::ambient_world::*;

fn tile(v: &Value) -> Option<u8> {
    v.as_u64().map(|t| t as u8)
}

/// The stub collider: its hit within the reach, else none.
fn hit(dist: f64) -> f64 {
    if dist <= ROOF_REACH {
        dist
    } else {
        f64::INFINITY
    }
}

fn v3(a: &Value) -> [f64; 3] {
    [f(&a[0]), f(&a[1]), f(&a[2])]
}

#[test]
fn ambient_world() {
    check("e_ambient_world.json", 300, |name, a| match name {
        "streamed" => {
            let (g, sea, dist, top) = (f(&a[0]), f(&a[1]), f(&a[3]), f(&a[4]));
            // the stub's sample: none where the case wrote no tile
            let sample = (!a[2].is_null()).then(|| tile(&a[2]));
            let pixels: Vec<([f64; 3], Vec<SceneBox>)> = a[5]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| {
                    let t = [f(&p["px"]) * 100.0, 2.0, f(&p["py"]) * 100.0];
                    let b = p["buildings"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|b| (v3(&b["aabb"]["min"]), v3(&b["aabb"]["max"])))
                        .collect();
                    (t, b)
                })
                .collect();
            let boxes = built_boxes(pixels.iter().map(|(t, b)| (*t, b.as_slice())));
            json!({
                "ground": num(streamed_ground(g, sea)),
                "wet": streamed_wet(g, sea, sample),
                "roof": num(collider_roof(hit(dist), top)),
                "boxes": boxes.iter().map(|(mn, mx)| json!({ "min": mn.map(num), "max": mx.map(num) })).collect::<Vec<_>>(),
            })
        }
        "bench" => json!({
            "ground": num(f(&a[0])),
            "wet": bench_wet(tile(&a[1])),
            "roof": num(collider_roof(hit(f(&a[2])), f(&a[3]))),
        }),
        other => panic!("unknown case {other}"),
    });
}
