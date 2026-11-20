//! The union floor against the JS: conformance/fixtures/rulesc/net_eg_floor.json.

mod common;
mod netkit;

use dfo_rulesc::net::elite_gates::eg_floor as ef;
use netkit::{a, f};
use serde_json::{json, Value};

/// The floor a case names: `['disc', r]` or `['box', halfX, halfZ]`, with an optional hole `[x, z, r]`.
fn floor_of(v: &Value) -> impl Fn(f64, f64) -> bool + '_ {
    move |x: f64, z: f64| {
        let g = |i: usize| common::f(&v[i]);
        let inside = if v[0] == "disc" { x.hypot(z) <= g(1) } else { x.abs() <= g(1) && z.abs() <= g(2) };
        let hole =
            v[3].as_array().is_some_and(|h| (x - common::f(&h[0])).hypot(z - common::f(&h[1])) <= common::f(&h[2]));
        inside && !hole
    }
}

fn list(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

#[test]
fn eg_floor() {
    common::check("net_eg_floor.json", 2000, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "consts" => json!([ef::EG_UNION_HOLD_TICKS, ef::EG_UNION_CELL, ef::EG_UNION_R, ef::EG_PLACE_STEP_MS]),
            "egUnionHolds" => {
                let fl = floor_of(&args[5]);
                json!(ef::eg_union_holds(
                    &list(&args[0]),
                    a(args, 1).filter(|v| !v.is_null()),
                    f(args, 2),
                    f(args, 3),
                    f(args, 4),
                    &fl,
                    &list(&args[6]),
                    &list(&args[7]),
                ))
            }
            "egZoneLandings" => json!(ef::eg_zone_landings(a(args, 0), f(args, 1), f(args, 2))),
            "egBurnsIn" => json!(ef::eg_burns_in(a(args, 0), f(args, 1), f(args, 2), f(args, 3))),
            "egFloorLess" => {
                let fl = floor_of(&args[0]);
                let less = ef::eg_floor_less(&fl, a(args, 1), f(args, 2), f(args, 3), f(args, 4));
                json!(list(&args[5]).iter().map(|p| less(common::f(&p[0]), common::f(&p[1]))).collect::<Vec<_>>())
            }
            "egHavenCheck" => json!(ef::eg_haven_check(a(args, 0))),
            "egBlowNear" => common::num(ef::eg_blow_near(a(args, 0), f(args, 1), f(args, 2))),
            "egStampDist" => {
                common::num(ef::eg_stamp_dist(a(args, 0).filter(|v| !v.is_null()), f(args, 1), f(args, 2)))
            }
            "egPlaceLandings" => {
                json!(ef::eg_place_landings(a(args, 0).filter(|v| !v.is_null()), f(args, 1), f(args, 2), f(args, 3)))
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
