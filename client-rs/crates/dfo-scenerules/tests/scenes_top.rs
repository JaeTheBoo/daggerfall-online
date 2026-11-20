//! The rules of the files directly in src/scenes against the JS: conformance/fixtures/scenerules/scenes_top.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::scenes::top::{port_host::*, staff_view_host::*, travel_view::*, travel_view_marks::*};
use serde_json::{json, Value};

fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap()
}

#[test]
fn scenes_top_matches_js() {
    check("scenes_top.json", 250, |name, a| match name {
        "wheelNotches" => num(wheel_notches(f(&a[0]), f(&a[1]), f(&a[2]))),
        "shipPassageRows" => json!(ship_passage_rows(s(&a[0]), s(&a[1]), f(&a[2]), b(&a[3]), b(&a[4]))),
        "travelTripLine" => json!(travel_trip_line(s(&a[0]), f(&a[1]), b(&a[2]), b(&a[3]))),
        "travelWalkRate" => {
            let o = &a[0];
            let st = WalkState {
                view_up: b(&o["viewUp"]),
                journey: b(&o["journey"]),
                moving: b(&o["moving"]),
                on_foot: b(&o["onFoot"]),
                paused: b(&o["paused"]),
                travels: b(&o["travels"]),
                on_road: b(&o["onRoad"]),
            };
            let (off, on) = (f(&a[1]), f(&a[2]));
            num(travel_walk_rate(st, |road| if road { on } else { off }))
        }
        "routeDotClass" => json!(route_dot_class(f(&a[0]))),
        "questMarkWords" => {
            let (label, sub) = quest_mark_words(s(&a[0]), s(&a[1]), f(&a[2]) as usize, s(&a[3]), s(&a[4]));
            json!({ "label": label, "sub": sub })
        }
        "stairRefusal" => json!(stair_refusal(s(&a[0]), b(&a[1]), b(&a[2]), b(&a[3]), b(&a[4]))),
        "folkOf" => {
            let (sex, variant) = folk_of(s(&a[0]), s(&a[1]), s(&a[2]));
            json!({ "sex": sex, "variant": variant })
        }
        "staffTagWords" => json!(staff_tag_words(a[0].as_str(), b(&a[1]), f(&a[2]), b(&a[3]))),
        "crowded" => {
            let tags: Vec<StaffTag> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| StaffTag {
                    id: s(&t[0]).into(),
                    name: s(&t[1]).into(),
                    line: s(&t[2]).into(),
                    x: f(&t[3]),
                    y: f(&t[4]),
                })
                .collect();
            Value::Array(
                crowded(&tags)
                    .into_iter()
                    .map(|g| {
                        let ids: Vec<&str> = g.members.iter().map(|&i| tags[i].id.as_str()).collect();
                        json!({ "key": g.key, "x": num(g.x), "y": num(g.y), "members": ids })
                    })
                    .collect(),
            )
        }
        _ => panic!("unknown case {name}"),
    });
}
