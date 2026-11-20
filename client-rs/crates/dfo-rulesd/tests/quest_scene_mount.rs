//! src/systems/quest/sceneMount.js held to the JS (`conformance/rulesd/quest_scene_mount.mjs`).

mod common;
mod quest_kit;

use dfo_quest::bind::Faction;
use dfo_quest::quest::SiteLink;
use dfo_quest::resource::{Marker, ResourceKind, Site};
use dfo_quest::{Quest, Symbol};
use dfo_rulesd::systems::quest::scene_mount::*;
use serde_json::{json, Value};

use common::{f, num};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn n3(p: [f64; 3]) -> Value {
    json!([num(p[0]), num(p[1]), num(p[2])])
}

fn opt_bool(v: &Value) -> Option<bool> {
    v.as_bool()
}

fn width(v: &Value) -> f64 {
    if v.is_null() {
        f64::NAN
    } else {
        f(v)
    }
}

fn crowd(v: &Value) -> Crowd {
    Crowd {
        stood: v["stood"].as_bool().unwrap_or(false),
        active: opt_bool(&v["active"]),
        x: f(&v["x"]),
        y: f(&v["y"]),
        z: f(&v["z"]),
        width: width(&v["width"]),
    }
}

fn crowds(v: &Value) -> Vec<Crowd> {
    v.as_array().map(|a| a.iter().map(crowd).collect()).unwrap_or_default()
}

fn stand(v: &Value) -> QuestStand {
    QuestStand {
        x: f(&v["x"]),
        y: f(&v["y"]),
        z: f(&v["z"]),
        width: width(&v["width"]),
        height: f(&v["height"]),
        active: opt_bool(&v["active"]),
        dead: v["dead"].as_bool().unwrap(),
        drawn: v["batch"].as_bool().unwrap(),
        person: v["person"].as_bool().unwrap(),
        off: (!v["off"].is_null()).then(|| v3(&v["off"])),
    }
}

fn stands(v: &Value) -> Vec<QuestStand> {
    v.as_array().map(|a| a.iter().map(stand).collect()).unwrap_or_default()
}

fn marker_at(p: [f64; 3]) -> Marker {
    Marker { pos: p, ..Marker::default() }
}

/// The rays a replay was asked.
type Asked = std::rc::Rc<std::cell::RefCell<Vec<Value>>>;

/// A ray that answers the JS's recorded stream, logging what it was asked.
fn replay(answers: &[Value]) -> (impl FnMut([f64; 3], [f64; 3], f64) -> f64 + '_, Asked) {
    let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let l = log.clone();
    let mut i = 0;
    let ray = move |o: [f64; 3], d: [f64; 3], max: f64| {
        l.borrow_mut().push(json!([n3(o), n3(d), num(max)]));
        let a = answers.get(i).cloned().unwrap_or(Value::Null);
        i += 1;
        if a.is_null() {
            f64::NAN
        } else {
            f(&a)
        }
    };
    (ray, log)
}

struct Host {
    map_id: i64,
    load: bool,
    standing: Vec<Standing>,
    log: Vec<Value>,
    stands: Vec<Stand>,
}

impl MountHost for Host {
    fn current_map_id(&self) -> i64 {
        self.map_id
    }
    fn behaviours(&mut self) -> Vec<Standing> {
        self.standing.clone()
    }
    fn load_in_progress(&self) -> bool {
        self.load
    }
    fn stand(&mut self, s: Stand) {
        let extra = match &s.kind {
            StandKind::Person { flat } => json!([flat.0, flat.1]),
            StandKind::Foe { female } => json!(if *female { "female" } else { "male" }),
            StandKind::Item => Value::Null,
        };
        let kind = match s.kind {
            StandKind::Person { .. } => "npc",
            StandKind::Foe { .. } => "foe",
            StandKind::Item => "item",
        };
        self.log.push(json!([kind, s.quest_uid, s.symbol, n3(s.position), extra]));
        self.standing.push(Standing { quest_uid: s.quest_uid, symbol: s.symbol.clone(), destroyed: false });
        self.stands.push(s);
    }
}

fn js_marker(q: &mut Quest, m: &Value) -> Marker {
    let targets = m["targets"].as_array().map(|t| {
        q.marker_lists.push(t.iter().map(|n| Symbol::new(n.as_str().unwrap())).collect());
        q.marker_lists.len() - 1
    });
    Marker {
        targets,
        pos: v3(&m["pos"]),
        dungeon_x: f(&m["dx"]) as i32,
        dungeon_z: f(&m["dz"]) as i32,
        ..Marker::default()
    }
}

fn walk(r: &Value) -> Value {
    let name = r["name"].as_str().unwrap();
    let mut quests: Vec<Quest> = Vec::new();
    for qr in r["quests"].as_array().unwrap() {
        let mut q = quest_kit::parse(name).unwrap();
        q.uid = f(&qr["uid"]) as u64;
        if qr["shelved"].as_bool().unwrap() {
            q.shelved_at = Some(1000);
        }
        for i in 0..q.resources.len() {
            let rname = q.resources[i].symbol.name.clone();
            let v = &qr["res"][&rname];
            match &mut q.resources[i].kind {
                ResourceKind::Person(p) => {
                    p.is_individual = v["ind"].as_bool().unwrap();
                    p.is_questor = v["questor"].as_bool().unwrap();
                    p.gender = f(&v["gender"]) as i32;
                    p.faction = Some(Faction {
                        flat1: f(&v["flat1"]) as i32,
                        flat2: f(&v["flat2"]) as i32,
                        ..Faction::default()
                    });
                    p.questor_data.extra.insert("billboardArchiveIndex".into(), v["arch"].clone());
                    p.questor_data.extra.insert("billboardRecordIndex".into(), v["rec"].clone());
                }
                ResourceKind::Foe(fo) => {
                    fo.kill_count = f(&v["kills"]) as i32;
                    fo.spawn_count = f(&v["spawns"]) as i32;
                    fo.humanoid_gender = f(&v["gender"]) as i32;
                    fo.injured = true;
                }
                ResourceKind::Place(_) => {
                    let pv = qr["places"][&rname].clone();
                    let selected = js_marker(&mut q, &pv["selected"]);
                    let spawn_markers = pv["spawns"]
                        .as_array()
                        .map(|a| a.iter().map(|m| js_marker(&mut q, m)).collect())
                        .unwrap_or_default();
                    if let ResourceKind::Place(p) = &mut q.resources[i].kind {
                        p.site = Some(Site { selected, spawn_markers, ..Site::default() });
                    }
                }
                _ => {}
            }
        }
        quests.push(q);
    }
    for (seq, l) in r["links"].as_array().unwrap().iter().enumerate() {
        let uid = f(&l[0]) as u64;
        let q = quests.iter_mut().find(|q| q.uid == uid).unwrap();
        q.site_links.push(SiteLink {
            place: Symbol::new(l[1].as_str().unwrap()),
            site: Some((f(&l[2]) as i32, f(&l[3]) as i64, f(&l[4]) as i64, 0)),
            seq: seq as u64,
        });
    }
    let mut host = Host {
        map_id: f(&r["mapId"]) as i64,
        load: r["load"].as_bool().unwrap(),
        standing: r["behaviours"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| Standing {
                quest_uid: f(&b[0]) as u64,
                symbol: b[1].as_str().unwrap().into(),
                destroyed: b[2].as_bool().unwrap(),
            })
            .collect(),
        log: Vec::new(),
        stands: Vec::new(),
    };
    let on = MountSwitches { npcs: r["npcs"].as_bool().unwrap(), foes: r["foes"].as_bool().unwrap() };
    let res = add_quest_resource_objects(&quests, &mut host, f(&r["siteType"]) as i32, f(&r["buildingKey"]) as i64, on);
    let error = match res {
        Ok(()) => Value::Null,
        Err(MountError::NoPlace(_)) => json!("place"),
        Err(e) => json!(format!("{e:?}")),
    };
    for s in &host.stands {
        if matches!(s.kind, StandKind::Foe { .. }) {
            let q = quests.iter_mut().find(|q| q.uid == s.quest_uid).unwrap();
            let i = q.resource_index(&s.symbol).unwrap();
            if let ResourceKind::Foe(fo) = &mut q.resources[i].kind {
                fo.injured = false;
            }
        }
    }
    let injured: Vec<Vec<bool>> =
        quests.iter().map(|q| q.resources.iter().filter_map(|r| r.foe()).map(|fo| fo.injured).collect()).collect();
    json!({ "log": host.log, "error": error, "injured": injured })
}

#[test]
fn scene_mount_matches_js() {
    common::check("quest_scene_mount.json", 900, |name, args| {
        let null = Value::Null;
        let a = args.first().unwrap_or(&null);
        match name {
            "getFlatData" => {
                let (x, y) = get_flat_data(f(a) as i64 as i32);
                json!({ "archive": x, "record": y })
            }
            "questNpcFlatData" => {
                let mut p = dfo_quest::resource::Person {
                    is_individual: a["individual"].as_bool().unwrap(),
                    is_questor: a["questor"].as_bool().unwrap(),
                    gender: f(&a["gender"]) as i32,
                    faction: Some(Faction {
                        flat1: f(&a["flat1"]) as i32,
                        flat2: f(&a["flat2"]) as i32,
                        ..Faction::default()
                    }),
                    ..Default::default()
                };
                p.questor_data.extra.insert("billboardArchiveIndex".into(), a["arch"].clone());
                p.questor_data.extra.insert("billboardRecordIndex".into(), a["rec"].clone());
                let (x, y) = quest_npc_flat_data(&p).unwrap();
                json!({ "archive": x, "record": y })
            }
            "markerScenePosition" => {
                let m = Marker {
                    pos: v3(&a["pos"]),
                    dungeon_x: f(&a["dx"]) as i32,
                    dungeon_z: f(&a["dz"]) as i32,
                    ..Marker::default()
                };
                n3(marker_scene_position(&m))
            }
            "walk" => walk(a),
            "sceneMarkerOf" => {
                let blocks: Vec<Vec<LayoutMarker>> = a
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|bl| {
                        bl.as_array()
                            .unwrap()
                            .iter()
                            .map(|m| LayoutMarker {
                                record: f(&m[0]) as i32,
                                load_id: Some(f(&m[1]) as i64),
                                position: f(&m[2]) as i64,
                            })
                            .collect()
                    })
                    .collect();
                match scene_marker_of(&blocks, f(&args[1]) as i64) {
                    Some((i, m)) => json!([i, m.position]),
                    None => Value::Null,
                }
            }
            "questStandBox" => {
                let (lo, hi) = quest_stand_box(&stand(a));
                json!([n3(lo), n3(hi)])
            }
            "questFlatTargets" => {
                let list: Vec<QuestStand> = args.iter().map(stand).collect();
                Value::Array(
                    quest_flat_targets(&list)
                        .into_iter()
                        .map(|t| json!([t.key, n3(t.min), n3(t.max), num(t.distance)]))
                        .collect(),
                )
            }
            "siteMarkerSpots" => {
                let ms =
                    |k: &str| -> Vec<Marker> { a[k].as_array().unwrap().iter().map(|p| marker_at(v3(p))).collect() };
                let site = Site { spawn_markers: ms("spawns"), item_markers: ms("items"), ..Site::default() };
                let out = site_marker_spots(&site, &marker_at(v3(&a["own"])), a["withItems"].as_bool().unwrap());
                Value::Array(out.into_iter().map(n3).collect())
            }
            "standSpot" => {
                let floors: Vec<bool> = a["floors"].as_array().unwrap().iter().map(|b| b.as_bool().unwrap()).collect();
                let spots: Vec<[f64; 3]> = a["spots"].as_array().unwrap().iter().map(v3).collect();
                let mut i = 0;
                let mut has = |_: &[f64; 3]| {
                    i += 1;
                    floors[i - 1]
                };
                n3(stand_spot(v3(&a["own"]), &spots, &mut has))
            }
            "crowdingPerson" => match crowding_person(&v3(&a["p"]), f(&a["w"]), &crowds(&a["people"])) {
                Some(i) => json!(i),
                None => Value::Null,
            },
            "crowdOf" => {
                let self_at = a["self"].as_u64().map(|i| i as usize);
                let out = crowd_of(&crowds(&a["people"]), &stands(&a["stands"]), self_at);
                if a["people"].is_null() && out.is_empty() {
                    // the JS answers its own `people` (null) when no quest Person stands
                    return Value::Null;
                }
                Value::Array(
                    out.into_iter()
                        .map(|c| json!([c.stood, c.active, num(c.x), num(c.y), num(c.z), num(c.width)]))
                        .collect(),
                )
            }
            "buildingStandSpot" => {
                let answers = a["rays"].as_array().unwrap().clone();
                let (mut ray, log) = replay(&answers);
                let spots: Vec<[f64; 3]> = a["spots"].as_array().unwrap().iter().map(v3).collect();
                let spawns: Vec<[f64; 3]> = a["spawns"].as_array().unwrap().iter().map(v3).collect();
                let at = building_stand_spot(
                    v3(&a["own"]),
                    &spots,
                    &spawns,
                    &mut ray,
                    f(&a["lift"]),
                    (!a["w"].is_null()).then(|| f(&a["w"])),
                    &crowds(&a["people"]),
                    &stands(&a["stands"]),
                    None,
                );
                let calls = log.borrow().clone();
                json!([n3(at), calls])
            }
            "besideSpot" => {
                let answers = a["rays"].as_array().unwrap().clone();
                let (mut ray, log) = replay(&answers);
                let out = beside_spot(v3(&a["at"]), &mut ray, f(&a["lift"]), f(&a["w"]), &crowds(&a["crowd"]));
                let calls = log.borrow().clone();
                json!([out.map(n3), calls])
            }
            "placeFoeFreely" => place_foe(a),
            "freeQuestStand" => n3(free_quest_stand(None, v3(a), f(&args[1]))),
            _ => panic!("unknown case {name}"),
        }
    });
}

fn xyz(v: &Value) -> [f64; 3] {
    [f(&v["x"]), f(&v["y"]), f(&v["z"])]
}

fn oxyz(p: [f64; 3]) -> Value {
    json!({ "x": num(p[0]), "y": num(p[1]), "z": num(p[2]) })
}

fn place_foe(a: &Value) -> Value {
    let rolls: Vec<f64> = a["rolls"].as_array().unwrap().iter().map(f).collect();
    let rays = a["rays"].as_array().unwrap().clone();
    let overlaps = a["overlaps"].as_array().unwrap().clone();
    let calls = std::cell::RefCell::new(Vec::new());
    let (mut ri, mut yi, mut oi) = (0, 0, 0);
    let mut roll = || {
        ri += 1;
        rolls.get(ri - 1).copied().unwrap_or(0.0)
    };
    let mut raycast = |o: [f64; 3], d: [f64; 3], max: f64| {
        calls.borrow_mut().push(json!([oxyz(o), oxyz(d), num(max)]));
        yi += 1;
        let h = rays.get(yi - 1).cloned().unwrap_or(Value::Null);
        (!h.is_null()).then(|| RingHit {
            point: xyz(&h["point"]),
            normal: xyz(&h["normal"]),
            distance: f(&h["distance"]),
        })
    };
    let mut overlap = |p: [f64; 3], r: f64| {
        calls.borrow_mut().push(json!(["sphere", oxyz(p), num(r)]));
        oi += 1;
        overlaps.get(oi - 1).and_then(Value::as_bool).unwrap_or(false)
    };
    let mut env = RingEnv {
        player: xyz(&a["player"]),
        yaw: f(&a["yaw"]),
        fov_degrees: f(&a["fov"]),
        rolls: &mut roll,
        raycast: &mut raycast,
        overlap: &mut overlap,
    };
    let o = &a["opts"];
    let d = PLACE_FOE_DEFAULTS;
    let out = place_foe_freely(
        &mut env,
        if o["minDistance"].is_null() { d.min_distance } else { f(&o["minDistance"]) },
        if o["maxDistance"].is_null() { d.max_distance } else { f(&o["maxDistance"]) },
        o["lineOfSightCheck"].as_bool().unwrap_or(true),
    );
    let calls = calls.into_inner();
    json!([out.map(oxyz), calls])
}

#[test]
fn a_lodged_person_is_freed_and_lifted() {
    let mut free = |f: &mut [f64; 3], h: f64| {
        assert_eq!(h, 2.0);
        f[0] += 1.0;
        true
    };
    assert_eq!(free_quest_stand(Some(&mut free), [0.0, 1.0, 0.0], 2.0), [1.0, 1.04, 0.0]);
    let mut stuck = |_: &mut [f64; 3], _: f64| false;
    assert_eq!(free_quest_stand(Some(&mut stuck), [0.0, 1.0, 0.0], 2.0), [0.0, 1.0, 0.0]);
}
