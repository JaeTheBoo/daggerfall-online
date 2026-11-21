//! src/world/arenaPlaces.js standArenaPixels and pastBayLakeAt, src/world/arenaLocations.js isArenaPlaceId and
//! arenaTemplateOf against the JS (conformance/dfo-ruleso/e_arena.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_ruleso::arena_places::{
    arena_road_towns, arena_template_pick, is_arena_place_id, stand_arena_pixels, Land, ModelPlace,
};
use dfo_terrain::tamriel_land::{picture_lakes, Fit, LandLaw, Trace};

/// The fixture's trace: land inside any land disc and no lake disc (`-1`), its province the first land disc's.
fn trace_of(discs: &[Value]) -> Trace {
    let (w, h) = (320usize, 200usize);
    let (mut land, mut province) = (vec![0u8; w * h], vec![0u8; w * h]);
    let d: Vec<[f64; 4]> = discs.iter().map(|d| [f(&d[0]), f(&d[1]), f(&d[2]), f(&d[3])]).collect();
    for y in 0..h {
        for x in 0..w {
            let inside = |d: &[f64; 4]| (x as f64 - d[0]).powi(2) + (y as f64 - d[1]).powi(2) <= d[2] * d[2];
            let lake = d.iter().any(|d| d[3] == -1.0 && inside(d));
            if let Some(own) = d.iter().find(|d| d[3] != -1.0 && inside(d)) {
                if !lake {
                    land[y * w + x] = 1;
                    province[y * w + x] = own[3] as u8;
                }
            }
        }
    }
    Trace { w, h, land, province }
}
fn fit_of(v: &Value) -> Fit {
    Fit { ox: f(&v["ox"]), oy: f(&v["oy"]), ppu: f(&v["ppu"]) }
}

#[test]
fn arena() {
    check("e_arena.json", 220, |name, a| match name {
        "standArenaPixels" => {
            let trace = trace_of(a[1].as_array().unwrap());
            let (law, lakes) = (LandLaw::new(&trace), picture_lakes(&trace));
            let land = Land::new(&trace, &law, &lakes, fit_of(&a[0]));
            let places: Vec<ModelPlace> = a[2]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| ModelPlace {
                    name: p["name"].as_str().unwrap().into(),
                    province: p["province"].as_str().unwrap().into(),
                    px: f(&p["px"]),
                    py: f(&p["py"]),
                    port: p["port"] == json!(true),
                })
                .collect();
            let pins: Option<Vec<(usize, f64, f64)>> = a[3]
                .as_array()
                .map(|l| l.iter().map(|q| (q[0].as_u64().unwrap() as usize, f(&q[1]), f(&q[2]))).collect());
            let pinned = |i: usize| pins.as_ref().unwrap().iter().find(|q| q.0 == i).map(|q| (q.1, q.2));
            let reserved = |bx: f64, by: f64| (bx as i64 * 31 + by as i64 * 17) % 11 == 0;
            let dry = |bx: f64, by: f64| ((bx as i64 * 13) ^ (by as i64 * 7)) % 4 != 0;
            let out = stand_arena_pixels(
                &places,
                &land,
                pins.is_some().then_some(&pinned as &dyn Fn(usize) -> Option<(f64, f64)>),
                (a[4] == json!(true)).then_some(&reserved as &dyn Fn(f64, f64) -> bool),
                (a[5] == json!(true)).then_some(&dry as &dyn Fn(f64, f64) -> bool),
            );
            json!({
                "stood": out.stood.iter().map(|s| json!([s.index, num(s.bx), num(s.by), s.pinned, s.port])).collect::<Vec<_>>(),
                "unstood": out.unstood,
            })
        }
        "pastBayLakeAt" => {
            let trace = trace_of(a[1].as_array().unwrap());
            let (law, lakes) = (LandLaw::new(&trace), picture_lakes(&trace));
            let land = Land::new(&trace, &law, &lakes, fit_of(&a[0]));
            Value::Array(
                a[2].as_array().unwrap().iter().map(|q| json!(land.past_bay_lake_at(f(&q[0]), f(&q[1])))).collect(),
            )
        }
        "arenaRoadTowns" => {
            let stood: Vec<(String, f64, f64)> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| (p["kind"].as_str().unwrap().into(), f(&p["bx"]), f(&p["by"])))
                .collect();
            let refs: Vec<(&str, f64, f64)> = stood.iter().map(|(k, x, y)| (k.as_str(), *x, *y)).collect();
            arena_road_towns(&refs).map_or(Value::Null, |l| {
                l.iter().map(|(x, y, t)| json!({"x": num(*x), "y": num(*y), "type": num(*t)})).collect()
            })
        }
        "arenaIds" => {
            let p = &a[1];
            json!({"isArena": is_arena_place_id(f(&a[0])),
                "template": arena_template_pick(f(&p["provinceIndex"]), f(&p["id"]), a[2].as_u64().unwrap() as usize)})
        }
        other => panic!("no case {other}"),
    });
}
