//! src/world/tamrielRoadsClient.js roadsWorkerCount and `near` against the JS (conformance/dfo-rulesl/l_roads.mjs).
mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesl::roads_client::{near_order, roads_worker_count, LAND_BUDGET_MS, WORKER_DEATHS};

#[test]
fn l_roads() {
    check("l_roads.json", 70, |name, a| match name {
        "consts" => json!([LAND_BUDGET_MS, WORKER_DEATHS]),
        "workers" => json!(roads_worker_count(a[0].as_f64())),
        "near" => {
            let cores: Vec<[f64; 4]> =
                a[0].as_array().unwrap().iter().map(|c| [f(&c[0]), f(&c[1]), f(&c[2]), f(&c[3])]).collect();
            let mut queue: Vec<usize> = (0..cores.len()).collect();
            near_order(&mut queue, |&i| cores[i], f(&a[1]), f(&a[2]));
            Value::from(queue)
        }
        _ => panic!("{name}"),
    });
}
