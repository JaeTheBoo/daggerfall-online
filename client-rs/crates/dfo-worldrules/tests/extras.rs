//! src/world/staticBuildings.js, src/world/capitalCastles.js's seats and src/world/pastBayPlaces.js against the JS:
//! conformance/fixtures/wrules/extras.json.

mod common;

use common::{check, f};
use dfo_worldrules::castle_seats::castle_seated;
use dfo_worldrules::past_bay::{PastBayPlace, PastBayPlaces};
use dfo_worldrules::static_buildings::{
    static_building_box, static_building_world_aabb, static_buildings_has_hit, Aabb,
};
use serde_json::{json, Value};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn places(v: &Value) -> Vec<PastBayPlace> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|p| PastBayPlace { x: f(&p["x"]), y: f(&p["y"]), kind: f(&p["type"]) as u8 })
        .collect()
}

fn place_json(p: &PastBayPlace) -> Value {
    json!({ "x": p.x, "y": p.y, "type": p.kind })
}

#[test]
fn extras_match_js() {
    check("extras.json", 250, |name, a| match name {
        "staticBuilding" => {
            let m: Vec<f64> = a[1].as_array().unwrap().iter().map(f).collect();
            let b = static_building_box(v3(&a[0]));
            let w = static_building_world_aabb(&b, &std::array::from_fn(|i| m[i]));
            json!({ "box": { "size": b.size, "centre": b.centre }, "aabb": { "min": w.min, "max": w.max } })
        }
        "staticBuildingBox" => {
            let b = static_building_box([0.0; 3]);
            json!({ "size": b.size, "centre": b.centre })
        }
        "staticBuildingsHasHit" => {
            let boxes: Vec<Aabb> =
                a[0].as_array().unwrap().iter().map(|b| Aabb { min: v3(&b[0]), max: v3(&b[1]) }).collect();
            json!(static_buildings_has_hit(&boxes, v3(&a[1])))
        }
        "castleSeated" => castle_seated(f(&a[0]) as u32, f(&a[1]) as u32).map_or(Value::Null, |s| {
            let (arch, rec) = s.flat.unwrap_or((183, 1));
            json!([s.faction, s.faction, s.magnitude, s.sound_index, [arch, rec]])
        }),
        "pastBayPlaces" => {
            let mut pb = PastBayPlaces::new();
            let out: Vec<Value> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|op| match op[0].as_str().unwrap() {
                    "add" => {
                        pb.add(&places(&op[1]));
                        Value::Null
                    }
                    "reset" => {
                        pb.reset();
                        Value::Null
                    }
                    "in" => json!(pb
                        .places_in(f(&op[1]), f(&op[2]), f(&op[3]), f(&op[4]))
                        .iter()
                        .map(place_json)
                        .collect::<Vec<_>>()),
                    "stamp" => json!(pb.stamp(f(&op[1]), f(&op[2]))),
                    "version" => json!(pb.version()),
                    o => panic!("unknown op {o}"),
                })
                .collect();
            Value::Array(out)
        }
        _ => panic!("unknown case {name}"),
    });
}
