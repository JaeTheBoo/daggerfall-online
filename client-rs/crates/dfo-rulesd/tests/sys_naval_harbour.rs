//! src/systems/naval/harbourBook.js: the ring's reach, the town order and a town's readiness, against the JS.

mod common;
mod netkit;

use dfo_motor::jsmath::floor;
use dfo_rulesd::systems::naval::harbour_book::{harbour_ready, harbour_town_order, port_ring_reach, Rect};
use netkit::f;
use serde_json::{json, Value};

fn rect(v: &Value) -> Rect {
    Rect {
        min_x: common::f(&v["minX"]),
        max_x: common::f(&v["maxX"]),
        min_z: common::f(&v["minZ"]),
        max_z: common::f(&v["maxZ"]),
    }
}

#[test]
fn naval_harbour() {
    common::check("sys_naval_harbour.json", 200, |name, args| match name {
        "order" => json!(harbour_town_order()),
        "reach" => common::num(port_ring_reach(&rect(&args[0]))),
        "ready" => {
            let mut built = |x: f64, z: f64| (floor(x / 300.0) * 7.0 + floor(z / 250.0) * 3.0) % 11.0 != 0.0;
            json!(harbour_ready(&rect(&args[0]), f(args, 1), &mut built))
        }
        _ => panic!("unknown case {name}"),
    });
}
