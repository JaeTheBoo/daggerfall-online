//! THE ROUTE held to the JS: every case of `conformance/fixtures/netrest/elite_route.json`.

mod common;
use common::{check, f, num};

use dfo_netrest::elite::route::{self as r, Compiled};
use serde_json::{json, Value};

fn p3(v: &Value) -> (f64, f64, f64) {
    (f(&v[0]), if v[1].is_null() { f64::NAN } else { f(&v[1]) }, f(&v[2]))
}

#[test]
fn route_matches_js() {
    let mut specs: Vec<Compiled> = Vec::new();
    check("elite_route.json", 6000, |name, a| {
        if name == "spec" {
            specs.push(Compiled::of(&a[1]));
            return json!(specs.len() - 1);
        }
        let c = |a: &[Value]| -> &Compiled { &specs[a[0].as_u64().unwrap() as usize] };
        match name {
            "tables" => json!({
                "kinds": r::EG_ROUTE_KINDS,
                "roads": r::EG_ROUTE_ROADS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
                "w": r::EG_ROUTE_Y_WEIGHT, "u": r::EG_ROUTE_UNDER_X,
                "bound": {"x": r::EG_ROUTE_BOUND.x, "z0": r::EG_ROUTE_BOUND.z0, "z1": r::EG_ROUTE_BOUND.z1},
                "half": r::EG_LINE_HALF_X,
            }),
            "of" => {
                let c = c(a);
                json!({"paths": c.paths, "ways": c.ways, "len": [num(c.len[0]), num(c.len[1])], "line": u8::from(c.line)})
            }
            "len" => num(c(a).len_of(f(&a[1]))),
            "along" => {
                let (x, y, z) = p3(&a[1]);
                num(c(a).along_at(x, y, z, f(&a[2])))
            }
            "near" => {
                let (x, y, z) = p3(&a[1]);
                let q = c(a).near(x, y, z);
                json!({"i": q.i, "road": q.road, "kind": q.kind, "x": num(q.x), "y": num(q.y), "z": num(q.z), "d": num(q.d), "along": num(q.along)})
            }
            "road" => {
                let (x, y, z) = p3(&a[1]);
                json!(c(a).road_at(x, y, z))
            }
            "ahead" => {
                let (x, y, z) = p3(&a[1]);
                let o = c(a).ahead(x, y, z, f(&a[2]), f(&a[3]));
                json!([num(o[0]), num(o[1])])
            }
            "inhall" => json!(c(a).in_hall(f(&a[1]), f(&a[2]), f(&a[3]))),
            "at" => c(a).at(f(&a[1]), f(&a[2])).map_or(Value::Null, |p| json!([num(p[0]), num(p[1]), num(p[2])])),
            _ => panic!("unknown case {name}"),
        }
    });
}
