//! The Portal Stone's pool against the JS, one replayed scenario: conformance/fixtures/scenerules/scenes_portal.json.

mod common;

use std::cell::RefCell;

use common::{check, f, same};
use dfo_scenerules::scenes::top::portal_gates::{PortalGates, PortalStep, PortalWorld};
use serde_json::{json, Value};

struct World {
    event: RefCell<Option<Vec<[f64; 3]>>>,
}
impl PortalWorld for World {
    fn to_scene(&self, p: [f64; 3]) -> [f64; 3] {
        [p[0] - 100.0, p[1], p[2] + 50.0]
    }
    fn to_wire(&self, p: [f64; 3]) -> [f64; 3] {
        [p[0] + 100.0, p[1], p[2] - 50.0]
    }
    fn dest_of(&self, x: f64, y: f64) -> Option<Value> {
        (x >= 0.0).then(|| json!({ "pixel": { "x": x, "y": y }, "name": format!("P{x}") }))
    }
    fn ground_at(&self, p: [f64; 3]) -> Option<f64> {
        (p[0] > 0.0).then_some(p[1] + 1.0)
    }
    fn off_ground(&self, p: [f64; 3]) -> bool {
        self.event.borrow().as_ref().is_some_and(|fs| fs.iter().any(|q| (q[0] - p[0]).hypot(q[2] - p[2]) <= 40.0))
    }
}

fn v3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}

fn scenario(ops: &[Value]) {
    let w = World { event: RefCell::new(None) };
    let mut pool = PortalGates::default();
    let mut now = 1000.0;
    for (n, o) in ops.iter().enumerate() {
        let (a, want) = (&o[0], &o[1]);
        let got = match a[0].as_str().unwrap() {
            "now" => {
                now = f(&a[1]);
                Value::Null
            }
            "open" => json!(pool.open(&w, now, v3(&a[1]).unwrap(), a[2].clone()).id),
            "mine" => json!(pool.mine(now).map(|g| g.id.clone())),
            "wire" => json!(pool.wire_record(&w, now, v3(&a[1]))),
            "apply" => json!(pool.apply_owner(&w, now, a[1].as_str().unwrap(), &a[2], v3(&a[3]))),
            "forget" => {
                pool.forget_steps();
                Value::Null
            }
            "event" => {
                *w.event.borrow_mut() = a[1].as_array().map(|fs| fs.iter().filter_map(v3).collect());
                Value::Null
            }
            "tick" => {
                let hold = a[2].as_str().map(String::from);
                match pool.tick(&w, now, v3(&a[1]), || hold) {
                    PortalStep::None => Value::Null,
                    PortalStep::Entered(id) => json!(["entered", id]),
                    PortalStep::Refused(h, id) => json!(["refused", h, id]),
                }
            }
            "gates" => json!(pool
                .gates
                .iter()
                .map(|g| json!([g.id, g.owner, g.native, g.until, g.was, g.grounded, g.dest]))
                .collect::<Vec<_>>()),
            k => panic!("unknown op {k}"),
        };
        assert!(same(&got, want), "op {n} {a}: rust {got}, js {want}");
    }
}

#[test]
fn scenes_portal_matches_js() {
    check("scenes_portal.json", 1, |name, a| match name {
        "portalScenario" => {
            scenario(a[0].as_array().unwrap());
            Value::Null
        }
        _ => panic!("unknown case {name}"),
    });
}
