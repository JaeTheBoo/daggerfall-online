//! THE HALL'S CLAMP AND ITS ROOMS held to the JS: every case of `conformance/fixtures/netrest/elite_hall_*.json`.

mod common;
use common::{check, f, num, untag};

use dfo_netrest::elite::hall::{self as h, Zone};
use std::collections::HashMap;

use serde_json::{json, Value};

fn ns(a: &[f64]) -> Value {
    a.iter().map(|x| num(*x)).collect()
}
fn p3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn opt2(v: Option<[f64; 2]>) -> Value {
    v.map_or(Value::Null, |p| ns(&p))
}
fn index_of(list: Option<&Value>, x: &Value) -> Value {
    json!(list.and_then(Value::as_array).and_then(|a| a.iter().position(|v| std::ptr::eq(v, x))))
}

/// A zone as the fixture writes it: its climb and its hero by their index.
fn zone(spec: &Value, q: &Zone<'_>) -> Value {
    match *q {
        Zone::Climb { c, x0, z0, x1, z1, y, ceil } => json!({
            "t": "climb", "c": index_of(spec.get("climbs"), c), "x0": num(x0), "x1": num(x1), "z0": num(z0),
            "z1": num(z1), "y": num(y), "ceil": num(ceil),
        }),
        Zone::Passage { x, z0, z1, half_w, y, ceil, open, shaft, z_b, y_b } => json!({
            "t": "passage", "x": num(x), "z0": num(z0), "z1": num(z1), "halfW": num(half_w), "y": num(y),
            "ceil": num(ceil), "open": u8::from(open), "shaft": u8::from(shaft), "zB": num(z_b), "yB": num(y_b),
        }),
        Zone::Chamber { x, z, r, y, ceil } => {
            json!({ "t": "chamber", "x": num(x), "z": num(z), "r": num(r), "y": num(y), "ceil": num(ceil) })
        }
        Zone::Hero { h, bx, y, ceil, shaft, z_b, y_b } => json!({
            "t": "hero", "h": index_of(spec.get("heroes"), h), "bx": ns(&bx), "y": num(y), "ceil": num(ceil),
            "shaft": u8::from(shaft), "zB": num(z_b), "yB": num(y_b),
        }),
    }
}

fn run(file: &str, min: usize) {
    let mut specs: HashMap<u64, Value> = HashMap::new();
    check(file, min, |name, a| {
        if name == "spec" {
            specs.insert(a[0].as_u64().unwrap(), untag(&a[1]));
            return a[0].clone();
        }
        if name == "consts" {
            return json!([
                num(h::EG_CLAMP_SLACK_M),
                num(h::EG_HERO_GROUND_HAND_M),
                num(h::EG_HERO_DOOR_LOOK_M),
                num(h::EG_HERO_DOOR_UNDER_M),
                num(h::EG_SHAFT_LEDGE_M),
                ns(&h::EG_SHAFT_WAY)
            ]);
        }
        let spec = &specs[&a[0].as_u64().unwrap()];
        let hero = |i: &Value| &spec["heroes"][i.as_u64().unwrap() as usize];
        match name {
            "zones" => h::eg_frag_zones(spec).iter().map(|q| zone(spec, q)).collect(),
            "climbZones" => h::eg_climb_zones(spec).iter().map(|q| zone(spec, q)).collect(),
            "rooms" => h::eg_rooms_of(spec)
                .iter()
                .map(|r| {
                    let walls: Vec<Value> =
                        r.walls.iter().map(|(a, b, y0, y1, k)| json!([ns(a), ns(b), num(*y0), num(*y1), k])).collect();
                    json!({ "q": index_of(spec.get("heroes"), r.q), "walls": walls })
                })
                .collect(),
            "niches" => h::eg_niche_boxes(spec)
                .into_iter()
                .map(|mut n| {
                    let a = &n["a"];
                    let ai = spec["alcoves"].as_array().unwrap().iter().position(|x| x == a);
                    n["a"] = json!(ai);
                    n
                })
                .collect(),
            "door" => {
                h::eg_hero_door(spec, &a[1]).map_or(Value::Null, |d| json!({ "x": num(d.x), "along": ns(&d.along) }))
            }
            "centre" => ns(&h::eg_hall_centre(spec)),
            "bands" => json!([h::eg_tube_band(&a[1]), h::eg_wall_band(spec, &a[1])]),
            "isle" => json!(h::eg_isle_disc(spec, &a[1])),
            "at" => {
                let zones = h::eg_frag_zones(spec);
                let q = h::eg_frag_zone_at(&zones, f(&a[1]), f(&a[2]), f(&a[3]));
                json!(q.map_or(-1, |q| zones.iter().position(|z| std::ptr::eq(z, q)).unwrap() as i64))
            }
            "keep" => {
                let zones = h::eg_frag_zones(spec);
                let q = &zones[a[1].as_u64().unwrap() as usize];
                opt2(h::eg_frag_keep(q, f(&a[2]), f(&a[3]), f(&a[4]), Some(spec), f(&a[5])))
            }
            "floorAt" => json!(h::eg_hero_floor_at(hero(&a[1]), f(&a[2]), f(&a[3]), f(&a[4])).map_or(-1, |k| k as i64)),
            "ceilAt" => h::eg_hero_ceil_at(hero(&a[1]), f(&a[2]), f(&a[3]), f(&a[4])).map_or(Value::Null, num),
            "arena" => {
                let pos = p3(&a[1]);
                let Some(ar) = h::eg_frag_arena(spec, pos) else { return Value::Null };
                let zones = h::eg_frag_zones(spec);
                let want = zone(spec, &ar.zone);
                let zi = zones.iter().position(|q| zone(spec, q) == want).map_or(-1, |i| i as i64);
                let clamp: Vec<Value> = [[0.0, 0.0, 0.0], [0.3, 0.1, -0.2], [1.5, 0.0, 1.5], [-4.0, 0.5, 2.0]]
                    .iter()
                    .map(|d| opt2(ar.clamp(spec, [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]], 0.5)))
                    .collect();
                json!({ "centre": ns(&ar.centre), "radius": num(ar.radius), "ceilAbove": num(ar.ceil_above), "zone": zi, "clamp": clamp })
            }
            "ledge" => opt2(h::eg_shaft_ledge_at(spec, p3(&a[1]))),
            "from" => ns(&h::eg_from_dungeon(spec, p3(&a[1]))),
            _ => panic!("unknown case {name}"),
        }
    });
}

#[test]
fn hall_1_matches_js() {
    run("elite_hall_1.json", 8900);
}
#[test]
fn hall_2_matches_js() {
    run("elite_hall_2.json", 8000);
}
#[test]
fn hall_3_matches_js() {
    run("elite_hall_3.json", 6700);
}
