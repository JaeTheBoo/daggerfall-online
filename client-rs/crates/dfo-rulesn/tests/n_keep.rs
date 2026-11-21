//! The keep of a port's town, against the JS (conformance/dfo-rulesn/n_keep.mjs).
mod common;

use common::{check, f};
use dfo_rulesn::capital_keep::{capital_law, harbour_keep, KeepLoc, Rect};
use serde_json::{json, Value};

fn pts(v: &Value) -> Vec<(f64, f64)> {
    v.as_array().unwrap().iter().map(|p| (f(&p[0]), f(&p[1]))).collect()
}

#[test]
fn keep_matches_js() {
    check("n_keep.json", 129, |name, a| match name {
        "law" => {
            let key = a[0].as_str().unwrap();
            json!(pts(&a[1]).into_iter().map(|(x, z)| capital_law(key, x, z).unwrap()).collect::<Vec<_>>())
        }
        "keep" => {
            let c = &a[0];
            let loc = KeepLoc::Capital {
                key: c["key"].as_str().unwrap(),
                k: c["k"].as_u64().unwrap() as usize,
                s: c.get("s").map(f),
            };
            let r = &a[1];
            let rect = Rect { min_x: f(&r["minX"]), max_x: f(&r["maxX"]), min_z: f(&r["minZ"]), max_z: f(&r["maxZ"]) };
            harbour_keep(&loc, rect)
                .map_or(Value::Null, |k| json!(pts(&a[2]).into_iter().map(|(x, z)| k.kept(x, z)).collect::<Vec<_>>()))
        }
        other => panic!("{other}"),
    });
}
