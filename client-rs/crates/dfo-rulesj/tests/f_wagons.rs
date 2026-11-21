//! The wagons' rules beside their geometry against the JS (conformance/dfo-rulesj/f_wagons.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesj::wagon_models::{
    cargo_for, door_for, driver_seat_for, measured, pitched_point, rig_grow_of, rig_length_of, seats_for,
    team_sides_of, trace_roots_of, Seat, CART_TRACE, DRIVER_HANDS_TOP, LIFT, POLE_TIP, RIG_READ_M, SHELL_CLEAR_M,
    TEAM_BIT, TEAM_COLLAR, TEAM_SIDE, TREE_BACK, TREE_HALF, TREE_Y, YOKE_Y,
};
use dfo_scene::wagons::model::cart_rest_pitch_deg;

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn nums(v: &[f64]) -> Value {
    v.iter().map(|x| num(*x)).collect()
}
fn seat(s: &Seat) -> Value {
    json!({ "feet": nums(&s.feet), "yaw": num(s.yaw) })
}
fn hitch(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

fn measured_json(kind: &str) -> Value {
    let m = measured(kind).unwrap();
    let mut o = json!({ "axleY": m.axle_y, "floorY": m.floor_y, "innerX": m.inner_x, "sideX": m.side_x,
        "bedZ": m.bed_z, "frontZ": m.front_z });
    if let Some((front, back)) = m.bottom {
        o["bottomFront"] = json!(front);
        o["bottomBack"] = json!(back);
    }
    if let Some(a) = m.front_axle {
        o["frontAxle"] = json!(a);
    }
    if let Some(z) = m.rear_z {
        o["rearZ"] = json!(z);
    }
    if let Some(y) = m.end_top_y {
        o["endTopY"] = json!(y);
    }
    if let Some([y, z]) = m.bench {
        o["bench"] = json!({ "y": y, "z": z });
    }
    o
}

#[test]
fn f_wagons() {
    check("f_wagons.json", 230, |name, a| {
        let kind = || a[0].as_str().unwrap();
        match name {
            "consts" => json!({ "lift": LIFT, "pitch": num(cart_rest_pitch_deg()),
                "team": { "side": TEAM_SIDE, "collar": TEAM_COLLAR, "bit": TEAM_BIT,
                    "tree": { "back": TREE_BACK, "y": TREE_Y, "half": TREE_HALF }, "cartTrace": CART_TRACE,
                    "poleTip": POLE_TIP, "yokeY": YOKE_Y },
                "hands": num(DRIVER_HANDS_TOP), "shell": SHELL_CLEAR_M, "read": RIG_READ_M,
                "measured": { "cart": measured_json("cart"), "openWagon": measured_json("openWagon"),
                    "caravan": measured_json("caravan") } }),
            "teamSides" => nums(&team_sides_of(kind())),
            "driverSeat" => driver_seat_for(kind()).map_or(Value::Null, |s| {
                let mut v = seat(&s);
                v["top"] = num(DRIVER_HANDS_TOP);
                v
            }),
            "traceRoots" => trace_roots_of(kind())
                .iter()
                .map(|t| json!([t.horse, num(t.side), nums(&t.point), t.on_bogie]))
                .collect(),
            "seats" => seats_for(kind()).iter().map(seat).collect(),
            "door" => door_for(kind()).map_or(Value::Null, |s| json!({ "step": nums(&s.feet), "yaw": num(s.yaw) })),
            "cargo" => cargo_for(kind())
                .iter()
                .map(|c| {
                    json!({ "threshold": c.threshold, "modelId": c.model_id, "scale": nums(&c.scale),
                        "position": nums(&c.position), "rotation": nums(&c.rotation) })
                })
                .collect(),
            "rigLength" => num(rig_length_of(kind(), hitch(&a[1]))),
            "rigGrow" => num(rig_grow_of(f(&a[0]), a[1].as_str().unwrap(), hitch(&a[2]))),
            "pitched" => nums(&pitched_point(v3(&a[0]), v3(&a[1]), f(&a[2]))),
            _ => panic!("unknown case {name}"),
        }
    });
}
