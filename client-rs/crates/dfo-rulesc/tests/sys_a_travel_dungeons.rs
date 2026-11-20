//! travel/travelDungeons.js and travel/travelFarPlaces.js against the JS:
//! conformance/fixtures/rulesc/a_travel_dungeons.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::travel::dungeons as d;
use dfo_rulesc::systems::travel::far_places as fp;
use serde_json::{json, Value};

fn i(x: f64) -> i64 {
    x as i64
}

fn loc_at(x: f64, y: f64) -> Value {
    if (i(x) + i(y)) % 5 == 0 {
        Value::Null
    } else {
        json!({ "name": format!("D{x}"), "spawned": (i(x) * i(y)) % 7 == 0 })
    }
}

fn pl(p: &fp::PixelLoc) -> Value {
    json!({ "x": num(p.x), "y": num(p.y), "loc": p.loc })
}

fn nd(g: &d::NearDungeon) -> Value {
    json!({ "key": g.key, "x": num(g.x), "y": num(g.y), "loc": g.loc, "row": g.row, "d": num(g.d), "found": g.found,
            "spawn": g.spawn })
}

fn nd_of(v: &Value) -> d::NearDungeon {
    d::NearDungeon {
        key: v["key"].as_str().unwrap().into(),
        x: f(&v["x"]),
        y: f(&v["y"]),
        loc: v["loc"].clone(),
        row: v["row"].clone(),
        d: f(&v["d"]),
        found: v["found"].as_bool().unwrap(),
        spawn: v["spawn"].as_bool().unwrap(),
    }
}

fn index(v: &Value) -> Vec<(String, Value)> {
    v.as_array().unwrap().iter().map(|e| (e[0].as_str().unwrap().to_string(), e[1].clone())).collect()
}

fn at(v: &Value) -> (f64, f64) {
    (f(&v["x"]), f(&v["y"]))
}

fn rows_of() -> Vec<d::DungeonRow> {
    let rows = common::cases("a_travel_dungeons.json").into_iter().find(|c| c[0] == "dungeonRows").unwrap();
    d::dungeon_rows(rows[1][0].as_array().unwrap())
}

fn near(a: &[Value], rows: &[d::DungeonRow], grid: f64, range: f64, max: usize) -> Vec<d::NearDungeon> {
    let spawns: Vec<fp::PixelLoc> = a
        .get(1)
        .and_then(Value::as_array)
        .map(|s| s.iter().map(|s| fp::PixelLoc { x: f(&s["x"]), y: f(&s["y"]), loc: s["loc"].clone() }).collect())
        .unwrap_or_default();
    let defaults = a.len() == 1;
    let known = move |s: &fp::PixelLoc| !defaults && i(s.x) % 3 != 0;
    let q = d::NearAsk {
        at: at(&a[0]),
        dungeons: rows,
        loc_at: &loc_at,
        is_found: &|x, y| (i(x) * 3 + i(y)) % 4 == 0,
        spawns: &spawns,
        spawn_known: &known,
        spawn_found: &|s| i(s.y) % 2 == 0,
        spawn_gone: &|s| (i(s.x) + i(s.y)) % 11 == 0,
        grid,
        range,
        max,
    };
    d::near_dungeons(&q)
}

#[test]
fn travel_dungeons() {
    let rows = rows_of();
    common::check("a_travel_dungeons.json", 150, |name, a| match name {
        "consts" => json!([
            d::TV_DUNGEON_TYPES,
            d::TV_DUNGEON_MAX,
            d::TV_DUNGEON_FIND_M,
            d::NATIVE_PER_M,
            fp::TV_FAR_RANGE,
            fp::TV_FAR_MAX,
            fp::PIXEL_KM,
            fp::TV_FAR_TYPES
        ]),
        "dungeonFoundText" => json!(d::dungeon_found_text(a[0].as_str().unwrap())),
        "farDistanceText" => json!(fp::far_distance_text(f(&a[0]))),
        "dungeonRows" => Value::Array(
            rows.iter().map(|r| json!({ "x": num(r.x), "y": num(r.y), "row": r.row })).collect(),
        ),
        "spawnedPixels" => Value::Array(d::spawned_pixels(&index(&a[0])).iter().map(pl).collect()),
        "settlementPixels" => Value::Array(fp::settlement_pixels(&index(&a[0])).iter().map(pl).collect()),
        "nearDungeons" => {
            Value::Array(near(a, &rows, f(&a[2]), f(&a[3]), f(&a[4]) as usize).iter().map(nd).collect())
        }
        "nearDungeonsDefaults" => Value::Array(
            near(a, &rows, -1.0, d::TV_DUNGEON_RANGE, d::TV_DUNGEON_MAX).iter().map(nd).collect(),
        ),
        "dungeonToFind" => {
            let feet = (f(&a[0]["x"]), f(&a[0]["z"]));
            let list: Vec<d::NearDungeon> = a[1].as_array().unwrap().iter().map(nd_of).collect();
            let mid = |g: &d::NearDungeon| {
                (i(g.x) % 6 != 0).then(|| (g.x * 32768.0 + 16384.0, (499.0 - g.y) * 32768.0 + 16384.0))
            };
            d::dungeon_to_find(feet, &list, &mid).map_or(Value::Null, nd)
        }
        "farPlaces" => {
            let settle: Vec<(f64, f64)> = a[2].as_array().unwrap().iter().map(|s| (f(&s["x"]), f(&s["y"]))).collect();
            let summary = |x: f64, y: f64| {
                ((i(x) + 2 * i(y)) % 3 != 0).then(|| json!({ "mapId": i(x) * 7 + i(y) }))
            };
            let got = fp::far_places(at(&a[0]), f(&a[1]), &settle, &summary, f(&a[3]), f(&a[4]) as usize);
            Value::Array(
                got.iter()
                    .map(|p| json!({ "key": p.key, "summary": p.summary, "x": num(p.x), "y": num(p.y), "d": num(p.d) }))
                    .collect(),
            )
        }
        "filedSpawns" => {
            let got = d::filed_spawns(
                at(&a[0]),
                &|x, y| (i(x) * 5 + i(y) * 3) % 7 == 0,
                &|x, _| i(x) % 2 == 0,
                &|x, y| (i(x) + i(y)) % 9 == 0,
                &|x, _| (i(x) % 4 != 0).then(|| json!({ "name": format!("S{x}") })),
                f(&a[1]),
            );
            Value::Array(got.iter().map(pl).collect())
        }
        "lastLegStart" => {
            let legs: Vec<d::LegAim> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| d::LegAim {
                    x: f(&l["x"]),
                    y: f(&l["y"]),
                    at: l.get("at").map(|p| (f(&p["x"]), f(&p["z"]))),
                })
                .collect();
            let (x, z) =
                d::last_leg_start(&legs, (f(&a[1]["x"]), f(&a[1]["z"])), &|l| (l.x * 10.0 + 1.0, l.y * 10.0 + 2.0));
            json!({ "x": num(x), "z": num(z) })
        }
        "dungeonApproach" => {
            let rect = |v: &Value| d::Rect {
                min_x: f(&v["minX"]),
                max_x: f(&v["maxX"]),
                min_z: f(&v["minZ"]),
                max_z: f(&v["maxZ"]),
            };
            let within = (!a[3].is_null()).then(|| rect(&a[3]));
            let (x, z) = d::dungeon_approach(rect(&a[0]), (f(&a[1]["x"]), f(&a[1]["z"])), f(&a[2]), within);
            json!({ "x": num(x), "z": num(z) })
        }
        "pixelBox" => {
            let b = d::pixel_box(f(&a[0]), f(&a[1]), f(&a[2]));
            json!({ "minX": num(b.min_x), "maxX": num(b.max_x), "minZ": num(b.min_z), "maxZ": num(b.max_z) })
        }
        _ => panic!("unknown case {name}"),
    });
}
