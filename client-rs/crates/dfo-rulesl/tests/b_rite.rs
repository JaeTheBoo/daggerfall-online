//! src/scenes/riteHost.js createRiteHost's heart and the faithful stood there, against the real host
//! (conformance/dfo-rulesl/b_rite.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_events::gate::rite::rite_faithful_of;
use dfo_rulesl::rite_site::{faithful_spot, near_current, rite_heart_xz};

#[test]
fn b_rite() {
    check("b_rite.json", 100, |name, args| match name {
        "riteStand" => {
            let day = f(&args[0]);
            let tr = [f(&args[3][0]), f(&args[3][1]), f(&args[3][2])];
            let [x, z] = rite_heart_xz(day, tr);
            let roster = rite_faithful_of(day);
            let spawned: Vec<Value> = (0..roster.len())
                .map(|i| {
                    let ([sx, sz], yaw) = faithful_spot(day, [x, z], i).unwrap();
                    json!([roster[i].career, [num(sx), num(sz)], num(yaw)])
                })
                .collect();
            json!({ "heart": [num(x), args[4].clone(), num(z)], "spawned": spawned })
        }
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn near_current_falls_back_to_the_bay() {
    assert_eq!(near_current(&[0, 3], &[None, None], Some((5.0, 5.0)), 0), 0);
    assert_eq!(near_current(&[0, 3], &[Some((0.0, 0.0)), Some((6.0, 5.0))], Some((5.0, 5.0)), 0), 1);
}
