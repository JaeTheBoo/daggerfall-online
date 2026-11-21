//! retroMode.js's arithmetic against the JS (conformance/rulesz/a_retro.mjs).
mod common;

use common::{check, f};
use dfo_rulesz::retro_screen::{
    retro_aspect_viewport_rect, retro_screen_rect, retro_target_size, retro_world_aspect, Rect,
};
use serde_json::{json, Value};

fn rect(r: Rect) -> Value {
    json!({ "x": r.x, "y": r.y, "w": r.w, "h": r.h })
}

#[test]
fn the_retro_rects_are_the_js_ones() {
    check("a_retro.json", 2000, |name, a| {
        let i = |k: usize| f(&a[k]) as i32;
        match name {
            "screenRect" => retro_screen_rect(i(0), i(1), f(&a[2]), f(&a[3])).map_or(Value::Null, rect),
            "viewportRect" => rect(retro_aspect_viewport_rect(f(&a[0]), f(&a[1]), i(2), f(&a[3]))),
            "targetSize" => json!(retro_target_size(i(0), a[1] == true)),
            "worldAspect" => json!(retro_world_aspect(i(0), a[1] == true)),
            _ => panic!("unknown case {name}"),
        }
    });
}
