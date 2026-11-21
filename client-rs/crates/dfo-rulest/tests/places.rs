//! tamrielPlaces.js against the JS (conformance/dfo-rulest/places.mjs): CITIES, the snaps, a province's cells, the made
//! points and names, and makeTamrielPlaces on the authored trace and on one with its east erased, under three Bays.
use std::collections::HashSet;
use std::path::PathBuf;

use serde_json::{json, Value};

use dfo_rulesg::biomes::authored_province_at;
use dfo_rulesg::tamriel_people::province_name_bank;
use dfo_rulest::places::*;
use dfo_terrain::tamriel_land::{Trace, PROVINCE_OF_ID};

fn cases() -> Vec<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/dfo-rulest/places.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs dfo-rulest)", p.display()));
    serde_json::from_str::<Value>(&text).unwrap().as_array().unwrap().clone()
}

/// JSON equality with numbers compared as f64 (the JS writes 62 where the Rust holds 62.0).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(a, b)| same(a, b)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

fn check(name: &str, args: &Value, got: &Value, want: &Value) {
    assert!(same(got, want), "{name} {args}:\n got  {got}\n want {want}");
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn trace(erase_from: Option<usize>) -> Trace {
    let (w, h) = (320usize, 200usize);
    let (mut land, mut province) = (vec![0u8; w * h], vec![0u8; w * h]);
    for y in 0..h {
        for x in 0..w {
            let Some(p) = authored_province_at(x as f64 + 0.5, y as f64 + 0.5) else { continue };
            if erase_from.is_some_and(|e| x >= e) {
                continue;
            }
            land[y * w + x] = 1;
            province[y * w + x] = PROVINCE_OF_ID.iter().position(|k| *k == p).unwrap() as u8;
        }
    }
    Trace { w, h, land, province }
}

fn bay(v: &Value) -> BayRect {
    BayRect { x0: f(&v["x0"]), y0: f(&v["y0"]), x1: f(&v["x1"]), y1: f(&v["y1"]) }
}

fn place_json(p: &Place) -> Value {
    let mut o = json!({ "province": p.province, "provinceIndex": p.province_index, "id": p.id, "kind": p.kind.as_str(), "name": p.name });
    let m = o.as_object_mut().unwrap();
    if p.port {
        m.insert("port".into(), json!(true));
    }
    m.insert("px".into(), json!(p.px));
    m.insert("py".into(), json!(p.py));
    if let Some(s) = p.snapped {
        m.insert("snapped".into(), json!(s));
    }
    o
}

fn places_json(t: &TamrielPlaces) -> Value {
    json!({
        "provinces": t.provinces.iter().map(|p| json!({ "index": p.index, "key": p.key, "cells": p.cells })).collect::<Vec<_>>(),
        "places": t.places.iter().map(place_json).collect::<Vec<_>>(),
        "lost": t.lost.iter().map(place_json).collect::<Vec<_>>(),
    })
}

fn snap_json(s: Option<Snap>) -> Value {
    s.map_or(Value::Null, |s| json!({ "x": s.x, "y": s.y, "d": s.d }))
}

fn pt(v: &Value) -> (f64, f64) {
    (f(&v[0]), f(&v[1]))
}

#[test]
fn places_match_the_js() {
    let authored = trace(None);
    let erased = trace(Some(200));
    let mut seen = HashSet::new();
    for c in cases() {
        let (name, args, want) = (c[0].as_str().unwrap(), &c[1], &c[2]);
        seen.insert(name.to_string());
        let key = || {
            let k = args[0].as_str().unwrap();
            *PLACE_PROVINCES.iter().find(|p| **p == k).unwrap()
        };
        let got = match name {
            "consts" => json!({
                "PLACES_PER_PROVINCE": PLACES_PER_PROVINCE,
                "PLACE_PROVINCES": PLACE_PROVINCES,
                "PLACE_COUNTS": { "town": PLACE_COUNT_TOWN, "village": PLACE_COUNT_VILLAGE },
                "TOWN_SLOT": TOWN_SLOT, "VILLAGE_SLOT": VILLAGE_SLOT, "PLACE_TRIES": PLACE_TRIES,
                "SNAP_REACH": SNAP_REACH, "SNAP_INSET": SNAP_INSET, "BAY_MARGIN": BAY_MARGIN,
            }),
            "cities" => Value::Array(
                CITIES
                    .iter()
                    .map(|c| {
                        let mut o = json!({ "name": c.name, "province": c.province, "at": c.at });
                        if c.capital {
                            o["capital"] = json!(true);
                        }
                        if c.port {
                            o["port"] = json!(true);
                        }
                        o
                    })
                    .collect(),
            ),
            "trace" => {
                let t = if args[0].is_null() { &authored } else { &erased };
                let (mut n, mut s) = (0u32, 0u32);
                for i in 0..t.land.len() {
                    if t.land[i] != 0 {
                        n += 1;
                        s = s.wrapping_mul(31).wrapping_add(u32::from(t.province[i]) * 7).wrapping_add(i as u32);
                    }
                }
                json!([n, s])
            }
            "makeTamrielPlaces" => {
                let t = if args[0].is_null() { &authored } else { &erased };
                places_json(&make_tamriel_places(Some(t), &bay(&args[1])))
            }
            "makeTamrielPlaces.null" => places_json(&make_tamriel_places(None, &bay(&json!({})))),
            "snapToProvince" | "snapToProvince.reach" => {
                let own = province_land(&authored, key());
                let reach = if name == "snapToProvince" { SNAP_REACH } else { f(&args[2]) };
                let pts = args[1].as_array().unwrap();
                Value::Array(
                    pts.iter()
                        .map(|p| {
                            let (x, y) = pt(p);
                            snap_json(snap_to_province(x, y, &own, reach))
                        })
                        .collect(),
                )
            }
            "provinceCells" => {
                let own = province_land(&authored, key());
                json!(province_cells(&own, &bay(&args[1])))
            }
            "madePoint" => {
                let own = province_land(&authored, key());
                let cells = province_cells(&own, &bay(&args[1]));
                let mut taken: Vec<[f64; 2]> = Vec::new();
                let mut out = Vec::new();
                for slot in 16..40 {
                    let at = made_point(&cells, &taken, args[2].as_u64().unwrap() as u32, slot).unwrap();
                    out.push(json!({ "x": at[0], "y": at[1] }));
                    taken.push(at);
                }
                Value::Array(out)
            }
            "madePoint.none" => json!(made_point(&[], &[], 0, 16).map(|[x, y]| json!({ "x": x, "y": y }))),
            "countryName" => {
                let bank = args[1].as_u64().unwrap() as u8;
                Value::Array(
                    args[2]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|s| json!(town_name(bank, s.as_u64().unwrap() as u32)))
                        .collect(),
                )
            }
            "provinceNameBank" => json!(province_name_bank(args[0].as_str().unwrap())),
            "madeName" => {
                let (bank, p) = (args[1].as_u64().unwrap() as u8, args[2].as_u64().unwrap() as u32);
                let mut used = HashSet::new();
                let mut out = Vec::new();
                for slot in 16..60 {
                    let n = made_name(bank, p, slot, &used);
                    if !n.is_empty() {
                        used.insert(n.clone());
                    }
                    out.push(json!(n));
                }
                Value::Array(out)
            }
            other => panic!("unknown case {other}"),
        };
        check(name, args, &got, want);
    }
    assert!(seen.contains("makeTamrielPlaces") && seen.contains("countryName") && seen.len() >= 12, "{seen:?}");
}

#[test]
fn the_places_stand_past_the_bay() {
    let t = trace(None);
    let fit = dfo_terrain::tamriel_land::Fit { ox: 862.0, oy: 975.0, ppu: 18.75 };
    let bay = BayRect::of(&fit);
    let made = make_tamriel_places(Some(&t), &bay);
    let towns: Vec<_> = made.places.iter().filter(|p| p.kind != Kind::CityState).collect();
    assert_eq!(towns.len(), 9 * 24);
    for p in towns {
        let inside = p.px + 1.0 > bay.x0 && p.px - 1.0 < bay.x1 && p.py + 1.0 > bay.y0 && p.py - 1.0 < bay.y1;
        assert!(!inside, "{} stands on the Bay", p.name);
    }
}
