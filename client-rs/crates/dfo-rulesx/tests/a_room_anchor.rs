//! A dungeon room's layout word and a Recall anchor's landing against the JS (conformance/dfo-rulesx/a_room_anchor.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesx::anchor_landing::{anchor_landing, Anchor};
use dfo_rulesx::dungeon_room::dungeon_room_size;

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

#[test]
fn room_and_anchor_match_the_js() {
    check("a_room_anchor.json", 110, |name, a| match name {
        "dungeonRoomSize" => json!(dungeon_room_size(a[0] == true, a[1] == true, opt(&a[2]))),
        "anchorLanding" => {
            let local = a[1].as_array().map(|l| [f(&l[0]), f(&l[1]), f(&l[2])]);
            let anchor = Anchor {
                inside_dungeon: a[0] == true,
                local,
                native_x: f(&a[2]),
                native_z: f(&a[3]),
                y: opt(&a[4]),
                terrain_scale: f(&a[5]),
                ground_frame: opt(&a[6]),
            };
            // the fixture's stubs: world.js's floating origin and restandHeight
            let out = anchor_landing(
                &anchor,
                |x, z| (x * 0.5 - 1000.0, z * 0.25 + 300.0),
                |y, x, z, was, frame| y + x * 0.001 - z * 0.002 + was * 10.0 + frame.unwrap_or(-1.0) * 3.0,
                -37.25,
            );
            json!(out.map(num))
        }
        _ => panic!("unknown case {name}"),
    });
}
