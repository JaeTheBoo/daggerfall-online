//! The small world rules against the JS: conformance/fixtures/wrules/places.json (arrivals, made places' ids, the
//! ground aligns, the kernel sea's line, standing horses, a dungeon's end and label, the deep water's clock, doors).

mod common;

use common::{check, f, num};
use dfo_worldrules::deep_water::DeepWaterRuntime;
use dfo_worldrules::doors::{door_sides_floored, doors_to_nowhere, DoorLeaf, SEALED_DOOR_TEXT};
use dfo_worldrules::dungeon_end::{dungeon_end_of, reachable_end_of};
use dfo_worldrules::dungeon_label::{dungeon_size_class, dungeon_tier_label, made_dungeon};
use dfo_worldrules::entrance::{self as e, BlockFlat, BlockFlats};
use dfo_worldrules::ground_align::{align_billboard_to_ground, align_controller_to_ground};
use dfo_worldrules::horses;
use dfo_worldrules::kernel_line::{kernel_line, KernelLine, KERNEL_SEA_STEP};
use dfo_worldrules::place_ids as p;
use serde_json::{json, Value};

fn pair(v: &Value) -> Option<(f64, f64)> {
    v.as_array().map(|a| (f(&a[0]), f(&a[1])))
}

fn triples(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|m| [f(&m[0]), f(&m[1]), f(&m[2])]).collect()
}

fn replay(v: &Value) -> impl FnMut() -> f64 {
    let rolls: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        let r = rolls[i];
        i += 1;
        r
    }
}

fn landing(l: &e::Landing) -> Value {
    json!({ "pos": l.pos, "yaw": num(l.yaw), "side": l.side, "usedStartMarker": l.used_start_marker, "edge": l.edge })
}

/// The fixture's made-up sea: land in bands.
fn sea(x: f64, z: f64) -> bool {
    !((x / 3000.0).floor() % 5.0 == 2.0 && (z / 7000.0).floor() % 3.0 != 1.0)
}

/// The fixture's made-up floors under a door.
fn floors(o: [f64; 3]) -> f64 {
    if o[2] > 0.0 && o[2] < 30.0 && o[0] > -20.0 && o[0] < 20.0 {
        o[1] + 0.25
    } else if o[0] > 5.0 && o[0] < 8.0 {
        4.0
    } else {
        f64::INFINITY
    }
}

fn ray(o: [f64; 3], _d: [f64; 3], max: f64, _skip: &str) -> f64 {
    let h = floors(o);
    if h <= max {
        h
    } else {
        f64::INFINITY
    }
}

fn leaf(key: &Value, positions: &Value, base: &Value) -> DoorLeaf {
    let b: Vec<f64> = base.as_array().unwrap().iter().map(f).collect();
    DoorLeaf {
        key: key.as_str().unwrap().into(),
        positions: positions.as_array().unwrap().iter().map(f).collect(),
        base: std::array::from_fn(|i| b[i]),
    }
}

fn deep_water(script: &[Value]) -> Value {
    let mut d = DeepWaterRuntime::new();
    let out: Vec<Value> = script
        .iter()
        .map(|step| {
            let a = step.as_array().unwrap();
            let x = |i: usize| a.get(i).map_or(f64::NAN, f);
            let playing = |i: usize| a.get(i).is_none_or(|v| v.as_bool().unwrap_or_else(|| f(v) != 0.0));
            let (v, resets, refreshes) = match a[0].as_str().unwrap() {
                "loadGraceActive" => (json!(d.load_grace_active(x(1), playing(2))), 0, 0),
                "loadStarted" => (Value::Null, u8::from(d.load_started()), 0),
                "loadFinished" => {
                    d.load_finished(x(1));
                    (Value::Null, 0, 0)
                }
                "teleported" => (Value::Null, u8::from(d.teleported(x(1))), 0),
                "locationLoadBegan" => {
                    d.location_load_began(x(1));
                    (Value::Null, 0, 0)
                }
                "locationLoadEnded" => {
                    d.location_load_ended();
                    (Value::Null, 0, 0)
                }
                "terrainUpdateBegan" => {
                    d.terrain_update_began();
                    (Value::Null, 0, 0)
                }
                "terrainUpdateEnded" => {
                    d.terrain_update_ended();
                    (Value::Null, 0, 0)
                }
                "canRunLightRuntimeWork" => (json!(d.can_run_light_runtime_work(playing(1))), 0, 0),
                "canRunHeavyRuntimeWork" => (json!(d.can_run_heavy_runtime_work(x(1), playing(2))), 0, 0),
                "canMutateTerrainData" => (json!(d.can_mutate_terrain_data(x(1), playing(2))), 0, 0),
                "pump" => (Value::Null, 0, u8::from(d.pump(x(1), playing(2)))),
                "pending" => (json!(d.post_transition_refresh_pending()), 0, 0),
                op => panic!("unknown deep water op {op}"),
            };
            json!([v, resets, refreshes])
        })
        .collect();
    Value::Array(out)
}

#[test]
fn places_match_js() {
    check("places.json", 800, |name, a| match name {
        "locationStartMarkers" => {
            let blocks: Vec<BlockFlats> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| BlockFlats {
                    origin_x: f(&b["originX"]),
                    origin_z: f(&b["originZ"]),
                    flats: b["flats"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|q| BlockFlat {
                            archive: f(&q["archive"]) as u32,
                            record: f(&q["record"]) as u32,
                            x: f(&q["x"]),
                            y: f(&q["y"]),
                            z: f(&q["z"]),
                        })
                        .collect(),
                })
                .collect();
            json!(e::location_start_markers(&blocks))
        }
        "pickLocationSide" => json!(e::pick_location_side(pair(&a[0]), pair(&a[1]), &mut replay(&a[2]))),
        "locationArrivalLanding" => {
            let got = e::location_arrival_landing(
                pair(&a[0]),
                f(&a[1]) as i64,
                {
                    let o = triples(&json!([a[2]]));
                    o[0]
                },
                triples(&a[3]),
                pair(&a[4]),
                pair(&a[5]),
                &mut replay(&a[6]),
            );
            got.map_or(Value::Null, |(l, grounded)| {
                let mut v = landing(&l);
                v["grounded"] = json!(grounded);
                v
            })
        }
        "entranceOptionsForLocationType" => {
            let (n, g) = e::entrance_options_for_location_type(f(&a[0]) as i64);
            json!({ "useNearestStartMarker": n, "grounded": g })
        }
        "entranceConsts" => json!([e::RMB_TILE_SIDE, e::EXTRA_DISTANCE]),
        "placeIds" => {
            let id = f(&a[0]);
            json!([p::is_made_place_id(id), p::is_ether_place_id(id)])
        }
        "etherPlace" => {
            let (cx, cy) = (f(&a[0]) as u32, f(&a[1]) as u32);
            let id = p::ether_place_id(cx, cy);
            assert_eq!(p::ether_place_cell_of_id(f64::from(id)), Some((cx, cy)));
            json!([id, p::ether_location_index(cx, cy)])
        }
        "alignBillboardToGround" => {
            let hit = (!a[1].is_null()).then(|| f(&a[1]));
            num(align_billboard_to_ground(f(&a[0]), hit, f(&a[2]), f(&a[3])))
        }
        "alignControllerToGround" => {
            let hit = (!a[1].is_null()).then(|| f(&a[1]));
            num(align_controller_to_ground(f(&a[0]), hit, f(&a[2]), f(&a[3])))
        }
        "kernelLine" => {
            let (sa, sb) = (pair(&a[0]).unwrap(), pair(&a[1]).unwrap());
            let mut s = sea;
            let skip = |i: usize| a.get(i).and_then(Value::as_bool).unwrap_or(false);
            match kernel_line(sa, sb, Some(&mut s), skip(2), skip(3)) {
                KernelLine::Clear => json!(true),
                KernelLine::Blocked { x, z } => json!({ "x": x, "z": z }),
            }
        }
        "kernelLineNoSea" => json!(kernel_line((0.0, 0.0), (9000.0, 0.0), None, false, false) == KernelLine::Clear),
        "kernelSeaStep" => num(KERNEL_SEA_STEP),
        "standingHorse" => {
            let k = a[0].as_str().unwrap();
            json!([num(horses::standing_horse_yaw(k)), horses::standing_horse_seed(k)])
        }
        "isStandingHorseFlat" => json!(horses::is_standing_horse_flat(f(&a[0]) as u32, f(&a[1]) as u32)),
        "dungeonEnd" => {
            let marks: Vec<(f64, f64)> = a[1].as_array().unwrap().iter().map(|m| pair(m).unwrap()).collect();
            let mask: Vec<bool> = a[2].as_array().unwrap().iter().map(|b| b.as_bool().unwrap()).collect();
            let from = pair(&a[0]);
            let mut reaches = |i: usize| mask[i];
            json!([dungeon_end_of(from, &marks), reachable_end_of(from, &marks, Some(&mut reaches))])
        }
        "dungeonSizeClass" => json!(dungeon_size_class(f(&a[0]) as usize)),
        "madeDungeon" => json!(made_dungeon(&a[0])),
        "dungeonTierLabel" => dungeon_tier_label(&a[0], None)
            .map_or(Value::Null, |l| json!({ "tier": l.tier, "text": l.text, "size": l.size })),
        "deepWater" => deep_water(a[0].as_array().unwrap()),
        "doorSidesFloored" => json!(door_sides_floored(&mut ray, &leaf(&a[0], &a[1], &a[2]))),
        "sealDoorsToNowhere" => {
            let doors: Vec<DoorLeaf> = a[0].as_array().unwrap().iter().map(|d| leaf(&d[0], &d[1], &d[2])).collect();
            json!(doors_to_nowhere(&mut ray, &doors))
        }
        "sealedDoorText" => json!(SEALED_DOOR_TEXT),
        _ => panic!("unknown case {name}"),
    });
}
