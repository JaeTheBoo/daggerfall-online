//! src/scenes/overworldForecastHost.js wayAhead against the JS (conformance/dfo-rulesl/g_forecast.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesl::route_ahead::{way_ahead, Pace};
use dfo_travel::route::{way_still_to_walk, DrawPt, NativePt, RouteView, WayOf};

fn native(v: &Value) -> NativePt {
    NativePt { x: f(&v["x"]), z: f(&v["z"]) }
}
fn pair(v: &Value) -> [f64; 2] {
    [f(&v[0]), f(&v[1])]
}

#[test]
fn g_forecast() {
    check("g_forecast.json", 200, |name, a| match name {
        "wayAhead" => {
            let route = (!a[1].is_null()).then(|| RouteView {
                street: a[1]["street"]["pts"].as_array().map(|p| p.iter().map(native).collect()),
                join: (!a[1]["join"].is_null()).then(|| native(&a[1]["join"])),
                legs: a[1]["legs"].as_array().map(Vec::len),
                i: a[1]["i"].as_f64().map(|i| i as i64),
            });
            let natives: Vec<DrawPt> = a[3]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| DrawPt { p: pair(&n["p"]), via: n["via"].as_array().map(|v| v.iter().map(pair).collect()) })
                .collect();
            let w = way_still_to_walk(native(&a[0]), route.as_ref(), f(&a[2]), &natives);
            let paces = &a[4];
            let pace_of = |o: &WayOf| {
                let key = match o {
                    WayOf::Street => "street".to_string(),
                    WayOf::Join => "join".to_string(),
                    WayOf::Leg(k) => k.to_string(),
                };
                let p = &paces[key.as_str()];
                (!p.is_null()).then(|| Pace {
                    fwd: f(&p["fwd"]),
                    rate: f(&p["rate"]),
                    sea: p["sea"].as_bool().unwrap(),
                })
            };
            way_ahead(w, pace_of, a[5].as_bool().unwrap()).map_or(Value::Null, |w| {
                json!({
                    "points": w.points.iter().map(|p| json!([num(p[0]), num(p[1])])).collect::<Vec<_>>(),
                    "paces": w.paces.iter().map(|p| json!({ "fwd": p.fwd, "rate": p.rate, "sea": p.sea })).collect::<Vec<_>>(),
                    "whole": w.whole,
                    "dest": "Daggerfall",
                })
            })
        }
        _ => panic!("unknown case {name}"),
    });
}
