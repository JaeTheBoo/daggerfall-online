//! The arena's rules against the JS: conformance/fixtures/wrules/arena.json (src/world/arena/arenaUndercroft.js, and
//! src/world/arena/arenaFloor.js's location and rail).

mod common;

use common::{check, f, num};
use dfo_worldrules::arena::{
    arena_floor_location, chain_tag, deep_foes_of, in_pit_ring, is_arena_floor, stands_rail, undercroft_foes,
    undercroft_hall_near, undercroft_population, LaidBlock, Marker, UndercroftHall,
};
use serde_json::{json, Value};

fn blocks_of(v: &Value) -> Vec<LaidBlock> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|b| LaidBlock {
            markers: b["layout"]["markers"]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| Marker {
                    archive: m.get("archive").filter(|a| !a.is_null()).map(f),
                    record: f(&m["record"]),
                    x: f(&m["x"]),
                    y: f(&m["y"]),
                    z: f(&m["z"]),
                })
                .collect(),
            origin_x: f(&b["originX"]),
            origin_z: f(&b["originZ"]),
        })
        .collect()
}
fn xyz(p: &[f64; 3]) -> Value {
    json!({ "x": num(p[0]), "y": num(p[1]), "z": num(p[2]) })
}
fn opt3(v: &Value) -> Option<[f64; 3]> {
    (!v.is_null()).then(|| [f(&v[0]), f(&v[1]), f(&v[2])])
}
fn hall_json(h: &UndercroftHall) -> Value {
    json!({
        "flats": h.flats.iter().map(|q| json!({ "block": q.block, "archive": num(q.archive), "record": num(q.record),
            "x": num(q.x), "y": num(q.y), "z": num(q.z), "action": null, "position": num(q.position),
            "flatPosition": num(q.position), "npc": q.npc, "role": q.role, "factionID": num(q.faction_id),
            "flags": num(q.flags), "rawX": num(q.raw_x), "rawY": num(q.raw_y), "rawZ": num(q.raw_z) })).collect::<Vec<_>>(),
        "beasts": h.beasts.iter().map(|b| json!({ "x": num(b.x), "y": num(b.y), "z": num(b.z),
            "mobileType": num(b.mobile_type) })).collect::<Vec<_>>(),
        "lights": h.lights.iter().map(|l| json!({ "x": num(l.x), "y": num(l.y), "z": num(l.z),
            "range": num(l.range) })).collect::<Vec<_>>(),
        "pit": h.pit.map(|p| p.map(num)),
        "pitAxis": h.pit_axis.map(|p| p.map(num)),
        "hall": h.hall.map(|p| p.map(num)),
        "quiet": h.quiet,
        "deep": h.deep.iter().map(xyz).collect::<Vec<_>>(),
        "near": h.near.iter().map(|p| p.map(num)).collect::<Vec<_>>(),
    })
}

#[test]
fn arena_matches_js() {
    let all = common::cases("arena.json");
    let layouts: Vec<Vec<LaidBlock>> =
        all.iter().find(|c| c[0] == "layouts").unwrap()[2].as_array().unwrap().iter().map(blocks_of).collect();
    let hall_of = |i: &Value| match i.as_i64().unwrap() {
        -1 => None,
        i => Some(undercroft_population(&layouts[i as usize])),
    };
    let place = |e: &Value| [f(&e["x"]), f(&e["y"]), f(&e["z"])];
    check("arena.json", 200, |name, a| match name {
        "layouts" => all.iter().find(|c| c[0] == "layouts").unwrap()[2].clone(),
        "undercroftPopulation" => hall_json(&hall_of(&a[0]).unwrap()),
        "undercroftFoes" => {
            let hall = hall_of(&a[0]).unwrap();
            let enemies = a[1].as_array().unwrap();
            let (beasts, deep) = undercroft_foes(&hall, enemies, place);
            let mut out: Vec<Value> = beasts
                .iter()
                .map(|b| {
                    json!({ "x": num(b.x), "y": num(b.y), "z": num(b.z), "mobileType": num(b.mobile_type),
                        "fixed": b.fixed, "reaction": b.reaction, "gender": b.gender,
                        "spawnDistanceType": num(b.spawn_distance_type), "loadID": num(b.load_id),
                        "blockIndex": num(b.block_index), "arenaChained": b.arena_chained })
                })
                .collect();
            out.extend(deep.into_iter().cloned());
            json!(out)
        }
        "nearAndPit" => {
            let hall = hall_of(&a[0]);
            let feet = opt3(&a[1]);
            let pit = hall.as_ref().and_then(|h| h.pit);
            let near = hall.as_ref().map(|h| h.near.clone()).unwrap_or_default();
            let feet0 = if hall.is_none() { Some([0.0; 3]) } else { feet };
            json!([in_pit_ring(pit, feet0), undercroft_hall_near(&near, feet0)])
        }
        "deepFoesOf" => {
            let deep: Vec<[f64; 3]> = a[1].as_array().unwrap().iter().map(place).collect();
            json!(deep_foes_of(a[0].as_array().unwrap(), place, &deep))
        }
        "chainTag" => {
            let t = chain_tag(f(&a[0]));
            json!({ "id": t.id, "side": num(t.side), "out": t.out, "hold": t.hold, "chained": t.chained })
        }
        "arenaFloorLocation" => {
            let city = (!a[1].is_null()).then_some(&a[1]);
            arena_floor_location(a[0].as_str().unwrap(), city, a[2].as_str())
        }
        "isArenaFloor" => json!(is_arena_floor(&a[0])),
        "standsRail" => {
            let rail = stands_rail(opt3(&a[0]), f(&a[1]), a[2].as_bool().unwrap());
            match rail {
                None => Value::Null,
                Some(r) => {
                    let pos = opt3(&a[3]).unwrap();
                    json!({ "radius": num(r.radius), "clamp": r.clamp(pos, f(&a[4])).map(|p| p.map(num)),
                        "at": r.clamp(r.centre, 0.0).map(|p| p.map(num)) })
                }
            }
        }
        _ => panic!("unknown case {name}"),
    });
}
