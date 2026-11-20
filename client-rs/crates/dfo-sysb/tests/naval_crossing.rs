//! The Veil crossing against the JS: conformance/fixtures/sysb/naval_crossing.json.

mod common;

use common::{check, f, num};
use dfo_sysb::naval::ether_crossing::*;
use serde_json::{json, Value};

fn sea_a(x: f64, y: f64) -> bool {
    (x - 100.0).powi(2) + (y - 300.0).powi(2) >= 400.0 && !(x > 150.0 && x < 160.0)
}
fn way_of(v: &Value) -> Option<Way> {
    match v.as_str() {
        Some("out") => Some(Way::Out),
        Some("home") => Some(Way::Home),
        _ => None,
    }
}
fn way_json(w: Option<Way>) -> Value {
    match w {
        Some(Way::Out) => json!("out"),
        Some(Way::Home) => json!("home"),
        None => Value::Null,
    }
}
fn at(v: &Value) -> Option<(f64, f64)> {
    v.as_array().map(|a| (f(&a[0]), f(&a[1])))
}

#[test]
fn naval_crossing_matches_js() {
    let w = dfo_society::guild_words::English;
    let sea: &dyn Fn(f64, f64) -> bool = &sea_a;
    let mut land = CrossLand::new(sea, 20.0);
    let ways = vec![vec![
        (50.0 * 32768.0, 210.0 * 32768.0),
        (120.0 * 32768.0, 240.0 * 32768.0),
        (120.0 * 32768.0, 240.0 * 32768.0),
    ]];
    check("naval_crossing.json", 200, |name, a| match name {
        "crossLand" => {
            if f(&a[2]) == 20.0 {
                num(land.distance(f(&a[0]), f(&a[1])))
            } else {
                num(CrossLand::new(sea, f(&a[2])).distance(f(&a[0]), f(&a[1])))
            }
        }
        "crossSea" => {
            let ring = a[2].as_object().map(|r| (f(&r["cx"]), f(&r["cy"]), f(&r["r"])));
            num(cross_sea_distance(f(&a[0]), f(&a[1]), ring, &ways, f(&a[3])))
        }
        "crossingWayAt" => {
            let land_px = a[2].as_f64().or_else(|| common::tagged(&a[2]));
            let sea_px = a[3].as_f64().or_else(|| common::tagged(&a[3]));
            match crossing_way_at(f(&a[0]), f(&a[1]), land_px, &mut || sea_px) {
                None => json!("#undef"),
                Some(w) => way_json(w),
            }
        }
        "gate" => {
            let mut g = CrossingGate::default();
            Value::Array(
                a[0].as_array()
                    .unwrap()
                    .iter()
                    .map(|s| {
                        let op = s[0].as_str().unwrap();
                        let wy = || if s[1] == "#undef" { None } else { Some(way_of(&s[1])) };
                        match op {
                            "pending" => way_json(g.pending()),
                            "offer" => {
                                let j = s[2].as_object().map(|o| Journey {
                                    active: o["isTravelActive"].as_bool().unwrap(),
                                    arrived: f(&o["arrived"]),
                                });
                                json!(g.offer(wy(), j))
                            }
                            "asked" => {
                                g.asked(way_of(&s[1]));
                                Value::Null
                            }
                            _ => json!(g.refused(way_of(&s[1]))),
                        }
                    })
                    .collect(),
            )
        }
        "crossingTarget" => {
            if way_of(&a[0]) == Some(Way::Out) {
                return Value::Null;
            }
            let from = a[1].as_object().map(|o| (f(&o["px"]), f(&o["py"])));
            let (x, y) = crossing_target(way_of(&a[0]), from, (0.0, 0.0));
            json!({ "px": num(x), "py": num(y) })
        }
        "questionRows" => json!(question_rows(a[0].as_str().unwrap(), f(&a[1]) as usize)),
        "crossingRows" => json!(crossing_rows(&w, way_of(&a[0]), f(&a[1]), a[2].as_bool().unwrap(), at(&a[3]))),
        "crossingWords" => json!(crossing_words(&w, way_of(&a[0]), at(&a[1]))),
        "passengers" => json!(refused_passengers_text(&w)),
        _ => panic!("unknown case {name}"),
    });
    assert_eq!(crossing_target(Some(Way::Out), None, (7.0, 8.0)), (7.0, 8.0));
}
