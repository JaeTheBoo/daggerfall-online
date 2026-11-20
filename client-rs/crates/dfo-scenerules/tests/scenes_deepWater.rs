//! The deep's scene rules against the JS: conformance/fixtures/scenerules/scenes_deepWater.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::scenes::deep_water::*;

#[test]
fn deep_water_matches_js() {
    check("scenes_deepWater.json", 90, |name, a| match name {
        "nearestEdgeDistanceSq" => {
            let p = [f(&a[0][0]), f(&a[0][1]), f(&a[0][2])];
            num(nearest_edge_distance_sq(p, f(&a[1]), f(&a[2]), f(&a[3])))
        }
        "clampAboveSeafloor" => num(clamp_above_seafloor(f(&a[0]), f(&a[1]), a[2].as_f64(), a[3].as_f64())),
        _ => panic!("unknown case {name}"),
    });
}
