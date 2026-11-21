//! The guard who sees the player, against the JS (conformance/dfo-rulesn/j_guard_sight.mjs).
mod common;

use std::cell::RefCell;

use common::{check, f};
use dfo_rulesn::guard_sight::{guard_sees_player, Watcher};
use serde_json::{json, Value};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

#[test]
fn guard_sight_matches_js() {
    check("j_guard_sight.json", 300, |_, a| {
        let pool: Vec<Watcher> = a[1]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| Watcher { guard: p["guard"] == true, pos: v3(&p["pos"]), fwd_yaw: f(&p["fwdYaw"]) })
            .collect();
        let asks = a[2].as_array().unwrap();
        let at = RefCell::new(0usize);
        // each ask must be the JS's own, in its order, with the same eye, direction and reach
        let ask = |kind: &str, eye: [f64; 3], dir: [f64; 3], dist: f64| {
            let mut i = at.borrow_mut();
            let want = &asks[*i];
            *i += 1;
            let same = |x: f64, w: &Value| x.to_bits() == f(w).to_bits() || (x.is_nan() && f(w).is_nan());
            assert!(want[0] == kind, "ask {i} kind");
            assert!((0..3).all(|k| same(eye[k], &want[1][k]) && same(dir[k], &want[2][k])) && same(dist, &want[3]));
            f(&want[4])
        };
        let got = guard_sees_player(v3(&a[0]), &pool, |e, d, m| ask("ray", e, d, m), |e, d, m| ask("cover", e, d, m));
        assert_eq!(*at.borrow(), asks.len(), "every ask made");
        got.map_or(Value::Null, |i| json!(i))
    });
}
