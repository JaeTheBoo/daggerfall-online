//! dfo_travel::paths against the JS: the same fixture dfo-rulesc holds its copy to,
//! conformance/fixtures/rulesc/a_travel_paths.json.

mod common;

use common::{f, num};
use dfo_travel::paths as p;
use serde_json::{json, Value};

fn xy((x, y): (f64, f64), zk: &str) -> Value {
    let mut m = serde_json::Map::new();
    m.insert("x".into(), num(x));
    m.insert(zk.into(), num(y));
    Value::Object(m)
}

#[test]
fn travel_paths() {
    common::check("../rulesc/a_travel_paths.json", 900, |name, a| match name {
        "consts" => json!([
            p::N,
            p::NE,
            p::E,
            p::SE,
            p::S,
            p::SW,
            p::W,
            p::NW,
            p::MP_WORLD_UNITS,
            p::HALF_MP_WORLD_UNITS,
            p::T_SIZE,
            p::P_SIZE,
            p::MID_LO,
            p::MID_HI,
            p::ANG_UNIT,
            p::LOC_PAUSE_OFF,
            p::LOC_PAUSE_NEAR,
            p::LOC_PAUSE_ENTER,
            p::MAX_CIRCUMNAVIGATION_ACCEL,
            p::same_compass()
        ]),
        "mapPixelWorldOrigin" => xy(p::map_pixel_world_origin(f(&a[0]), f(&a[1])), "z"),
        "normalisedYaw" => num(p::normalised_yaw(f(&a[0]), a[1].as_bool().unwrap())),
        "directionOfYaw" => json!(p::direction_of_yaw(f(&a[0]))),
        "targetPixel" => xy(p::target_pixel(f(&a[0]), f(&a[1]), f(&a[2])), "y"),
        "countSetBits" => json!(p::count_set_bits(f(&a[0]))),
        "playerOnPath" => json!(p::player_on_path(f(&a[0]), f(&a[1]), f(&a[2]))),
        "playerOnPathAt" => json!(p::player_on_path_at(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]))),
        "nextPathDirection" => json!(p::next_path_direction(f(&a[0]), f(&a[1]), f(&a[2]))),
        _ => panic!("unknown case {name}"),
    });
}
