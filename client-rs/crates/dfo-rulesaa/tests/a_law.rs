//! The watch's numbers and the indoor fan, against the JS (conformance/dfo-rulesaa/a_law.mjs).
mod common;

use common::{check, f, num};
use dfo_motor::jsmath::floor;
use dfo_rulesaa::law::*;
use serde_json::{json, Value};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

#[test]
fn law_matches_js() {
    check("a_law.json", 400, |name, a| match name {
        "consts" => json!([
            num(GUARD_INDOOR_DOOR_OFFSET),
            num(GUARD_INDOOR_INSET),
            num(GUARD_INDOOR_LANE),
            num(GUARD_NPC_SPAWN_RANGE),
            num(GUARD_BEHIND_ANGLE),
            num(GUARD_SEEN_ANGLE),
            num(GUARD_FALLBACK_MIN_DIST),
            num(GUARD_FALLBACK_MAX_DIST),
            GUARD_PLACE_ATTEMPTS,
            MAX_ACTIVE_GUARD_SPAWNS,
            GUARD_MOBILE_TYPE,
            num(FRIGHTENED_RUN_SECONDS),
            num(DEFENDER_LEAVE_LEG_SECONDS)
        ]),
        "spot" => {
            let mut ray = |o: [f64; 3], d: [f64; 3], max: f64| {
                let drop = o[1] - floor(o[0]) * 0.25;
                if d[1] < 0.0 && drop >= 0.0 && drop <= max {
                    drop
                } else {
                    f64::INFINITY
                }
            };
            let mut walk = |s: &mut [f64; 3], dx: f64, dz: f64, _h: f64| {
                s[0] += dx;
                s[2] += dz;
                if dz.abs() > 1.5 {
                    None
                } else {
                    Some(s[0] <= 3.0 || s[0].is_nan())
                }
            };
            let col = a[3] == true;
            let s = indoor_watch_spot(
                v3(&a[0]),
                v3(&a[1]),
                f(&a[2]) as usize,
                if col { Some(&mut ray) } else { None },
                if col { Some(&mut walk) } else { None },
            );
            json!([num(s[0]), num(s[1]), num(s[2])])
        }
        _ => unreachable!(),
    });
}
