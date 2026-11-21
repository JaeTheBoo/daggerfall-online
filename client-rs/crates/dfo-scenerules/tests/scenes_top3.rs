//! The Festival's lanterns and music and the Roll's standing words against the JS:
//! conformance/fixtures/scenerules/scenes_top3.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::scenes::top::{roll_notice_host::*, seat_festival::*};
use serde_json::{json, Value};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn opt_int(v: &Value) -> Option<i64> {
    v.as_i64()
}

#[test]
fn scenes_top3_matches_js() {
    check("scenes_top3.json", 90, |name, a| match name {
        "festivalLanternsOf" => {
            let anchors: Vec<BannerAnchor> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| BannerAnchor { top: v3(&x["top"]), out: v3(&x["out"]) })
                .collect();
            json!(festival_lanterns_of(&anchors).iter().map(|p| p.map(num)).collect::<Vec<_>>())
        }
        "festivalEnvironment" => json!(festival_environment(a[0].as_str().unwrap(), a[1] == json!(true))),
        "standingName" => json!(standing_name(f(&a[0]) as i64)),
        "standingLine" => {
            let mine: Vec<i64> = a[0].as_array().unwrap().iter().map(|x| f(x) as i64).collect();
            let moves: Vec<StandingMove> = a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| StandingMove {
                    f: f(&c["f"]) as i64,
                    delta: opt_int(&c["delta"]),
                    paid: opt_int(&c["paid"]),
                    now: f(&c["now"]) as i64,
                    owed: f(&c["owed"]) as i64,
                })
                .collect();
            json!(standing_line(&mine, &moves))
        }
        _ => panic!("unknown case {name}"),
    });
}
