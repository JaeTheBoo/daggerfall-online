//! The render track's flag-backs against the JS (conformance/dfo-rulesj/c_flagbacks.mjs).
mod common;

use std::cell::RefCell;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesj::atlas::{block_kind_of, fill_atlas, Atlas, ATLAS_VERSION, PART_KINDS};
use dfo_rulesj::boot_start::{far_pixel_of, FarPlace};
use dfo_rulesj::spawn_stand::{spawn_past_bay, SpawnPastBay};
use dfo_rulesj::town_walk_host::{pace_of, town_pace};
use dfo_rulesj::warden_town::{warden_town_in, BuiltPixel, WardenTown};
use dfo_society::lw_town_paths::NavGrid;

struct Grid {
    width: usize,
    height: usize,
    weights: Vec<f64>,
}
impl NavGrid for Grid {
    fn width(&self) -> usize {
        self.width
    }
    fn height(&self) -> usize {
        self.height
    }
    fn weight_at(&self, x: i64, y: i64) -> f64 {
        self.weights[y as usize * self.width + x as usize]
    }
}

fn b(v: &Value) -> bool {
    v.as_bool().unwrap()
}

#[test]
fn flagbacks_match_js() {
    let mut grids: Vec<Grid> = Vec::new();
    let mut built: Vec<BuiltPixel> = Vec::new();
    let mut size = 0.0;
    let mut places: Vec<FarPlace> = Vec::new();
    let resolve = |n: &str| -> Option<String> {
        match n {
            "OLD.RMB" => Some("NEW.RMB".into()),
            "GONE.RMB" => Some(String::new()),
            "NULL.RDB" => None,
            _ => Some(n.to_string()),
        }
    };
    let atlas = RefCell::new(Atlas::new(resolve));
    check("c_flagbacks.json", 500, |name, a| match name {
        "grids" => {
            grids = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|g| Grid {
                    width: g["width"].as_u64().unwrap() as usize,
                    height: g["height"].as_u64().unwrap() as usize,
                    weights: g["weights"].as_array().unwrap().iter().map(f).collect(),
                })
                .collect();
            Value::Null
        }
        "paceAt" => json!(pace_of(None)),
        "townPace" => {
            let g = &grids[f(&a[0]) as usize];
            town_pace(g, [f(&a[1]) as i64, f(&a[2]) as i64], b(&a[3]), f(&a[4])).map_or(Value::Null, |p| json!(p))
        }
        "wardenBuilt" => {
            built = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| BuiltPixel {
                    px: f(&p["px"]) as i64,
                    py: f(&p["py"]) as i64,
                    town: p["town"].as_f64(),
                    loc_origin: p["origin"].as_array().map(|o| [f(&o[0]), f(&o[1]), f(&o[2])]),
                    nav: p["nav"].as_object().map(|n| (f(&n["width"]) as usize, f(&n["height"]) as usize)),
                })
                .collect();
            size = f(&a[1]);
            Value::Null
        }
        "wardenTownIn" => {
            let tr = |px: i64, py: i64| [px as f64 * size - 5000.0, 3.0, py as f64 * size - 9000.0];
            match warden_town_in(&built, tr, size, f(&a[0]), f(&a[1])) {
                WardenTown::Unbuilt => "undefined".into(),
                WardenTown::NoWatch => Value::Null,
                WardenTown::Town { town, local, origin, .. } => {
                    json!({ "town": town, "local": local, "scene": [1.5 + origin[0], -2.0 + origin[1]] })
                }
            }
        }
        "spawnPastBay" => {
            let (spawned, wild, inside, expired) = (b(&a[0]), b(&a[1]), b(&a[2]), b(&a[3]));
            // past the Bay with no road layer loaded, the JS's pathFreePixel finds no road
            let v = spawn_past_bay(spawned, wild, inside, || false, || expired);
            let loc = spawned || wild;
            match v {
                SpawnPastBay::Roll => json!({ "kept": false, "dropped": false, "gen": 0, "forgot": 0 }),
                SpawnPastBay::Keep => json!({ "kept": loc, "dropped": false, "gen": 0, "forgot": 0 }),
                SpawnPastBay::Drop { forget } => {
                    json!({ "kept": false, "dropped": true, "gen": 1, "forgot": u8::from(forget) })
                }
            }
        }
        "farPlaces" => {
            places = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| FarPlace {
                    map_id: f(&p["mapId"]) as i64,
                    px: f(&p["px"]) as i64,
                    py: f(&p["py"]) as i64,
                    name: p["name"].as_str().unwrap().into(),
                    region: f(&p["region"]) as usize,
                })
                .collect();
            Value::Null
        }
        "farPixelOf" => {
            let id = a[0].as_f64().map(|x| x as i64);
            let ps = if a.len() > 3 { None } else { Some(places.as_slice()) };
            far_pixel_of(id, a[1].as_str().unwrap(), a[2].as_str().unwrap(), ps, |_| None, |_| None)
                .map_or(Value::Null, |(x, y)| json!({ "x": x, "y": y }))
        }
        "atlasConsts" => {
            let kinds2: Vec<Option<&str>> =
                ["A.RMB", "b.rdb", "c.rmbx", "D", "X.Rdb"].iter().map(|n| block_kind_of(n)).collect();
            json!({ "version": ATLAS_VERSION, "kinds": PART_KINDS, "kinds2": kinds2 })
        }
        "atlasFill" => {
            let (ps, ls) = (a[0].as_array().unwrap(), a[1].as_array().unwrap());
            let mut at = 0;
            let (added, unlocated) = fill_atlas(&mut atlas.borrow_mut(), ps, |_| {
                at += 1;
                ls[at - 1].clone()
            });
            json!({ "added": added, "unlocated": unlocated })
        }
        "atlasParts" => {
            let at = atlas.borrow();
            let mut o = serde_json::Map::new();
            for k in PART_KINDS {
                o.insert(k.into(), Value::Array(at.parts(k).unwrap()));
            }
            Value::Object(o)
        }
        "atlasWords" => json!(atlas
            .borrow()
            .words()
            .iter()
            .map(|w| json!({ "name": w.name, "kind": w.kind, "uses": w.uses }))
            .collect::<Vec<_>>()),
        "atlasProblems" => json!(atlas
            .borrow()
            .problems()
            .iter()
            .map(|p| {
                let mut o = json!({ "place": p.place, "part": p.part, "name": p.name, "why": p.why });
                if let Some(s) = &p.as_name {
                    o["as"] = json!(s);
                }
                o
            })
            .collect::<Vec<_>>()),
        "atlasCounts" => atlas.borrow().counts(),
        "atlasRegion" => json!(atlas.borrow().in_region(f(&a[0])).iter().map(|b| b.id).collect::<Vec<_>>()),
        "atlasPlace" => atlas.borrow().place(f(&a[0])).map_or(Value::Null, |b| json!(b.id)),
        "atlasUsersOf" => json!(atlas.borrow_mut().users_of(a[0].as_str().unwrap())),
        "atlasUnused" => {
            let names: Vec<&str> = a[0].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
            json!(atlas.borrow().unused(&names, a[1].as_str().unwrap()))
        }
        "atlasBadKind" => json!(atlas.borrow().parts(a[0].as_str().unwrap()).unwrap_err()),
        _ => panic!("unknown case {name}"),
    });
}
