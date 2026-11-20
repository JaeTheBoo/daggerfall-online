//! DFU's ground aligns (dfo_scene::ground_align) against src/world/groundAlign.js (conformance/assets/groundalign.mjs).

mod sdcommon;

use dfo_scene::ground_align::{align_billboard_to_ground, align_controller_to_ground};
use sdcommon::{f64s, fixture, same};
use serde_json::json;

#[test]
fn ground_align_matches_the_js() {
    let Some(fx) = fixture("groundalign") else { return };
    let hits = [
        None,
        Some(0.0),
        Some(0.35),
        Some(1.9),
        Some(2.0),
        Some(2.01),
        Some(2.9),
        Some(3.0),
        Some(3.5),
        Some(f64::NAN),
    ];
    let b: Vec<f64> = hits
        .iter()
        .flat_map(|&h| [align_billboard_to_ground(10.5, h, 1.7, 2.0), align_billboard_to_ground(-3.0, h, 0.4, 3.0)])
        .collect();
    let c: Vec<f64> = hits
        .iter()
        .flat_map(|&h| [align_controller_to_ground(10.5, h, 1.8, 3.0), align_controller_to_ground(2.0, h, 0.9, 1.0)])
        .collect();
    same("groundalign", &json!({ "billboard": f64s(&b), "controller": f64s(&c) }), &fx);
}
