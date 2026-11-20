//! Holds `dfo_actors::player` to the JS: replays every case `conformance/actors/player.mjs` recorded (the loot stack,
//! the activation race, the body clamp, the seat and saddle requests, the foe's door test, class skins, travel and
//! tap picks, the move axes, the door landings and the cursor gate), numbers bit for bit.

mod common;
use common::*;
use dfo_actors::player::{axes, body, cursor, doors, enemy, loot, race, seat, skins, tap, travel};
use std::collections::HashMap;

fn v3(v: &Value) -> [f64; 3] {
    [n(&v[0]), n(&v[1]), n(&v[2])]
}
fn check3(what: &str, got: [f64; 3], want: &Value) {
    for k in 0..3 {
        check(what, got[k], &want[k]);
    }
}
fn opt_v3(what: &str, got: Option<[f64; 3]>, want: &Value) {
    match got {
        None => assert!(want.is_null(), "{what}: JS {want}"),
        Some(g) => check3(what, g, want),
    }
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

fn ray_pick(v: &Value) -> Option<loot::RayPick> {
    (!v.is_null()).then(|| loot::RayPick {
        key: s(&v["key"]).into(),
        distance: n(&v["distance"]),
        reach: n(&v["reach"]),
    })
}

fn race_pick(v: &Value) -> Option<race::Pick> {
    (!v.is_null()).then(|| race::Pick {
        key: s(&v["key"]).into(),
        distance: n(&v["distance"]),
        reach: n(&v["reach"]),
        yields: b(&v["yields"]),
        ally: b(&v["ally"]),
    })
}

fn rect(v: &Value) -> Option<tap::Rect> {
    (!v.is_null()).then(|| tap::Rect { x: n(&v["x"]), y: n(&v["y"]), w: n(&v["w"]), h: n(&v["h"]) })
}

fn mat(v: &Value) -> [f32; 16] {
    let mut m = [0f32; 16];
    for (k, x) in m.iter_mut().enumerate() {
        *x = n(&v[k]) as f32;
    }
    m
}

fn door(v: &Value) -> doors::Door {
    let mut matrix = [0.0; 16];
    for (k, x) in matrix.iter_mut().enumerate() {
        *x = n(&v["matrix"][k]);
    }
    doors::Door { matrix, centre: v3(&v["centre"]), normal: v3(&v["normal"]), size: v3(&v["size"]) }
}

fn door_pick(what: &str, got: Option<doors::DoorPick>, want: &Value) {
    match got {
        None => assert!(want.is_null(), "{what}: JS {want}"),
        Some(p) => {
            check3(what, p.pos, &want["pos"]);
            check3(what, p.normal, &want["normal"]);
            assert_eq!(p.index as f64, n(&want["index"]), "{what} index");
        }
    }
}

fn check_hand(what: &str, h: &seat::HandReq, w: &Value) {
    check3(what, h.at, &w["at"]);
    check3(what, h.fingers, &w["fingers"]);
    check3(what, h.palm, &w["palm"]);
    check3(what, h.pole, &w["pole"]);
    check(what, h.w, &w["w"]);
    check(what, h.curl, &w["curl"]);
}
fn check_foot(what: &str, f: &seat::FootReq, w: &Value) {
    check3(what, f.at, &w["at"]);
    check3(what, f.toe, &w["toe"]);
    check3(what, f.pole, &w["pole"]);
    check(what, f.w, &w["w"]);
}
fn check_seat(what: &str, g: &seat::SeatRequest, w: &Value) {
    check3(what, g.origin, &w["origin"]);
    check(what, g.yaw, &w["yaw"]);
    let q = &w["req"];
    check3(what, g.offset, &q["offset"]);
    match g.lean_pitch {
        None => assert!(q["lean"].is_null(), "{what} lean"),
        Some(p) => check(what, p, &q["lean"]["pitch"]),
    }
    check_hand(what, &g.hands[0], &q["hands"]["L"]);
    check_hand(what, &g.hands[1], &q["hands"]["R"]);
    check_foot(what, &g.feet[0], &q["feet"]["L"]);
    check_foot(what, &g.feet[1], &q["feet"]["R"]);
}

#[test]
fn player_matches_js() {
    let cases = load("player");
    let mut counts = std::collections::BTreeMap::new();
    let mut stack = loot::LootStack::default();
    let mut skin_table: Vec<skins::ClassSkin> = Vec::new();
    for (ci, c) in cases.iter().enumerate() {
        let (f, a, r) = (s(&c["f"]), &c["a"], &c["r"]);
        *counts.entry(f).or_insert(0) += 1;
        let what = format!("#{ci} {f}");
        match f {
            "loot" => {
                let targets: Vec<loot::StackTarget> = a["targets"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|t| loot::StackTarget { key: s(&t["key"]).into(), body: b(&t["body"]) })
                    .collect();
                let world: HashMap<String, (f64, f64)> = a["world"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(k, w)| (k.clone(), (n(&w["d"]), n(&w["reach"]))))
                    .collect();
                let mut nearest = |ts: &[loot::StackTarget]| {
                    let mut best: Option<loot::RayPick> = None;
                    for t in ts {
                        let Some(&(d, reach)) = world.get(&t.key) else { continue };
                        if best.as_ref().is_none_or(|b| d < b.distance) {
                            best = Some(loot::RayPick { key: t.key.clone(), distance: d, reach });
                        }
                    }
                    best
                };
                let first = ray_pick(&a["first"]);
                let ret = stack.note_body_stack(first.clone(), &targets, &mut nearest);
                match (ret, ray_pick(&r["ret"])) {
                    (None, None) => {}
                    (Some(g), Some(w)) => {
                        assert_eq!(g.key, w.key, "{what} ret");
                        assert!(same(g.distance, w.distance) && same(g.reach, w.reach), "{what} ret");
                    }
                    (g, w) => panic!("{what} ret: {g:?} vs JS {w:?}"),
                }
                let st: Vec<String> =
                    loot::body_stack(first.as_ref(), &targets, &mut nearest).into_iter().map(|h| h.key).collect();
                let want: Vec<String> = r["stack"].as_array().unwrap().iter().map(|k| s(k).to_string()).collect();
                assert_eq!(st, want, "{what} stack");
                let seen: Option<Vec<String>> =
                    r["seen"].as_array().map(|v| v.iter().map(|k| s(k).to_string()).collect());
                assert_eq!(stack.seen().map(<[String]>::to_vec), seen, "{what} seen");
                let describe: HashMap<String, loot::BodyWord> = a["describe"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(k, w)| (k.clone(), loot::BodyWord { name: s(&w["name"]).into(), count: n(&w["count"]) }))
                    .collect();
                let keys: Option<Vec<String>> =
                    a["keys"].as_array().map(|v| v.iter().map(|k| s(k).to_string()).collect());
                let mut opened = Vec::new();
                for k in 0..8 {
                    let key = format!("t{k}");
                    let pile: Vec<String> = r["piles"][k].as_array().unwrap().iter().map(|x| s(x).into()).collect();
                    assert_eq!(stack.body_pile(&key), pile, "{what} pile {key}");
                    let mark = r["marks"][k].as_f64().map(|m| m as usize);
                    assert_eq!(stack.body_stack_mark(&key), mark, "{what} mark {key}");
                    let got = stack.loot_pile(&key, keys.as_deref(), &mut |x| describe.get(x).cloned());
                    let w = &r["loot"][k];
                    match got {
                        None => assert!(w.is_null(), "{what} loot {key}"),
                        Some((bodies, _all)) => {
                            assert_eq!(s(&w["current"]), key);
                            let wb = w["bodies"].as_array().unwrap();
                            assert_eq!(bodies.len(), wb.len(), "{what} tabs {key}");
                            for (g, x) in bodies.iter().zip(wb) {
                                assert_eq!(g.key, s(&x["key"]));
                                assert_eq!(g.name, s(&x["name"]));
                                check(&what, g.count, &x["count"]);
                            }
                            for j in 0..8 {
                                let to = format!("t{j}");
                                if loot::pile_opens(&key, &bodies, &to) {
                                    opened.push((key.clone(), to));
                                }
                            }
                        }
                    }
                }
                let want: Vec<(String, String)> =
                    r["opened"].as_array().unwrap().iter().map(|p| (s(&p[0]).into(), s(&p[1]).into())).collect();
                assert_eq!(opened, want, "{what} opened");
                if b(&a["reset"]) {
                    stack.reset();
                }
            }
            "winner" => {
                let p = |k: &str| race_pick(&a[k]);
                let e = race::Entrants {
                    gate: p("gate"),
                    broker: p("broker"),
                    camp: p("camp"),
                    water: p("water"),
                    wagon: p("wagon"),
                    horse_cart: p("horseCart"),
                    dragon: p("dragon"),
                    boat: p("boat"),
                    torch: p("torch"),
                    corpse: p("corpse"),
                    pile: p("pile"),
                    ground: p("ground"),
                    person: p("person"),
                    peer: p("peer"),
                    foe: p("foe"),
                };
                let w = race::race_winner(&e);
                assert_eq!(w.as_ref().map(|w| w.1.key.as_str()), r["key"].as_str(), "{what}");
                assert_eq!(race::answers_press(w.as_ref().map(|w| &w.1)), b(&r["answers"]), "{what} answers");
            }
            "race" => {
                let p = |k: &str| race_pick(&a[k]);
                let i = race::RaceInput {
                    corpse: p("corpse"),
                    pile: p("pile"),
                    torch: p("torch"),
                    wagon: p("wagon"),
                    horse_cart: p("horseCart"),
                    dragon: p("dragon"),
                    camp: p("camp"),
                    water: p("water"),
                    gate: p("gate"),
                    broker: p("broker"),
                    boat: p("boat"),
                    door: p("door"),
                    door_distance: (!a["doorDistance"].is_null()).then(|| n(&a["doorDistance"])),
                    person_distances: a["personDistances"].as_array().unwrap().iter().map(n).collect(),
                };
                let g = race::race_activation(&i);
                assert_eq!(g.loot.as_ref().map(|p| p.key.as_str()), r["loot"].as_str(), "{what} loot");
                assert_eq!(g.drop.as_ref().map(|p| p.key.as_str()), r["drop"].as_str(), "{what} drop");
                for (got, k) in [
                    (g.torch_wins, "torchWins"),
                    (g.wagon_wins, "wagonWins"),
                    (g.horse_cart_wins, "horseCartWins"),
                    (g.dragon_wins, "dragonWins"),
                    (g.gate_wins, "gateWins"),
                    (g.broker_wins, "brokerWins"),
                    (g.boat_wins, "boatWins"),
                    (g.camp_wins, "campWins"),
                    (g.water_wins, "waterWins"),
                ] {
                    assert_eq!(got, b(&r[k]), "{what} {k}");
                }
                check(&what, g.non_person_rival, &r["nonPersonRival"]);
                check(&what, g.rival, &r["rival"]);
                check(&what, g.door_distance, &r["doorDistance"]);
                match g.next {
                    None => assert!(r["next"].is_null(), "{what} next"),
                    Some(p) => {
                        assert_eq!(p.key, s(&r["next"]["key"]), "{what} next");
                        check(&what, p.distance, &r["next"]["distance"]);
                    }
                }
            }
            "npcReach" => check(&what, race::MOBILE_NPC_ACTIVATION_DISTANCE, r),
            "keepOff" => {
                let bodies: Vec<body::PropBody> = a["bodies"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| body::PropBody {
                        r: n(&x["r"]),
                        h: n(&x["h"]),
                        cx: n(&x["cx"]),
                        cy: n(&x["cy"]),
                        cz: n(&x["cz"]),
                    })
                    .collect();
                let mut m = body::ClampBody {
                    pos: v3(&a["pos"]),
                    prev: v3(&a["prev"]),
                    height: n(&a["height"]),
                    snap: b(&a["snap"]),
                    air_vel_x: n(&a["air"][0]),
                    air_vel_z: n(&a["air"][1]),
                };
                let k = if b(&a["half"]) { 0.5 } else { 1.0 };
                let mut moves = Vec::new();
                body::keep_off_bodies(
                    &mut m,
                    n(&a["radius"]),
                    b(&a["held"]),
                    &bodies,
                    &mut |p, dx, dy, dz, _h, snap| {
                        p[0] += dx * k;
                        p[1] += dy * k;
                        p[2] += dz * k;
                        moves.push((dx, dz, snap));
                    },
                );
                check3(&what, m.pos, &r["pos"]);
                check(&what, m.air_vel_x, &r["air"][0]);
                check(&what, m.air_vel_z, &r["air"][1]);
                let wm = r["moves"].as_array().unwrap();
                assert_eq!(moves.len(), wm.len(), "{what} moves");
                for (g, w) in moves.iter().zip(wm) {
                    check(&what, g.0, &w[0]);
                    check(&what, g.1, &w[1]);
                    assert_eq!(g.2, b(&w[2]), "{what} snap");
                }
            }
            "seatTopByte" => check(&what, seat::seat_top_byte(n(&a[0])), r),
            "seatTopOf" => check(&what, seat::seat_top_of(n(&a[0])), r),
            "seat" => {
                let g = seat::seat_rig_input(
                    v3(&a["feet"]),
                    n(&a["yaw"]),
                    n(&a["top"]),
                    n(&a["race"]["weight"]),
                    n(&a["race"]["height"]),
                );
                check_seat(&what, &g, r);
            }
            "saddle" => {
                let sd = &a["saddle"];
                let lean = (!sd["lean"].is_null()).then(|| n(&sd["lean"]));
                let g = seat::saddle_rig_input(
                    v3(&a["feet"]),
                    v3(&sd["seat"]),
                    n(&sd["yaw"]),
                    lean,
                    n(&a["race"]["weight"]),
                    n(&a["race"]["height"]),
                );
                check_seat(&what, &g, r);
            }
            "youSee" => assert_eq!(enemy::you_see_enemy_text(s(&a[0])), s(r), "{what}"),
            "door" => {
                let foe = (!a["foe"].is_null()).then(|| enemy::FoeFlags {
                    companion: b(&a["foe"]["companion"]),
                    puppet: b(&a["foe"]["puppet"]),
                    pup_mine: b(&a["foe"]["pupMine"]),
                    hostile: b(&a["foe"]["hostile"]),
                });
                assert_eq!(
                    enemy::yields_to_door(foe.as_ref(), n(&a["behind"]), b(&a["steal"])),
                    b(&r["yields"]),
                    "{what}"
                );
                assert_eq!(enemy::hostile_to_me(foe.as_ref()), b(&r["hostile"]), "{what} hostile");
            }
            "skinsManifest" => {
                skin_table = serde_json::from_value(a.clone()).expect("skins");
                check(&what, skins::foot_skin_count(&skin_table), r);
            }
            "skinScale" => check(&what, skins::class_record_scale(&skin_table, n(&a[0]), n(&a[1])), r),
            "skinOf" => match skins::class_skin_of(&skin_table, n(&a[0])) {
                None => assert!(r.is_null(), "{what}"),
                Some(sk) => {
                    check(&what, sk.archive, &r["archive"]);
                    assert_eq!(skins::class_skin_label(sk), s(&r["label"]), "{what}");
                }
            },
            "skinFrame" => {
                let sk = &skin_table[n(&a["si"]) as usize];
                let rec = skins::class_record(sk, s(&a["table"]), n(&a["offset"]));
                assert_eq!(rec, r["record"].as_f64(), "{what} record");
                check(&what, skins::class_frame(sk, n(&a["rec"]), n(&a["frame"]), n(&a["tf"])), &r["frame"]);
            }
            "pick" => {
                let kind = match travel::classify_pick(
                    b(&a["hit"]),
                    b(&a["unbuilt"]),
                    b(&a["place"]).then_some(()),
                    b(&a["water"]),
                ) {
                    travel::PickKind::None => "none",
                    travel::PickKind::Far => "far",
                    travel::PickKind::Place(()) => "place",
                    travel::PickKind::Water => "water",
                    travel::PickKind::Ground => "ground",
                };
                assert_eq!(kind, s(&r["kind"]), "{what}");
                let rc = (!a["rect"].is_null()).then(|| (n(&a["rect"]["left"]), n(&a["rect"]["top"])));
                let cp = travel::canvas_point(n(&a["cx"]), n(&a["cy"]), rc);
                check(&what, cp[0], &r["cp"][0]);
                check(&what, cp[1], &r["cp"][1]);
            }
            "tap" => {
                let (sx, sy, w, h) = (n(&a["sx"]), n(&a["sy"]), n(&a["w"]), n(&a["h"]));
                let (proj, view, rc) = (mat(&a["proj"]), mat(&a["view"]), rect(&a["rect"]));
                match tap::ndc_from_screen(sx, sy, w, h, rc) {
                    None => assert!(r["ndc"].is_null(), "{what} ndc"),
                    Some(g) => {
                        check(&what, g[0], &r["ndc"][0]);
                        check(&what, g[1], &r["ndc"][1]);
                    }
                }
                opt_v3(&what, tap::ray_dir_from_screen(sx, sy, w, h, &proj, &view, v3(&a["eye"]), rc), &r["dir"]);
                let pv = b(&a["pv"]).then(|| dfo_motor::movers::multiply(&proj, &view));
                let g = tap::project_to_screen(v3(&a["p"]), w, h, &proj, &view, rc, b(&a["behind"]), pv.as_ref());
                let wp = &r["proj"];
                check(&what, g.x, &wp["x"]);
                check(&what, g.y, &wp["y"]);
                check(&what, g.depth, &wp["depth"]);
                assert_eq!(g.front, b(&wp["front"]), "{what} front");
            }
            "axes" => {
                let mut ax = axes::MoveAxes::default();
                for (st, w) in a.as_array().unwrap().iter().zip(r.as_array().unwrap()) {
                    let hv = &st["held"];
                    let held = axes::Held {
                        forwards: b(&hv["forwards"]),
                        backwards: b(&hv["backwards"]),
                        left: b(&hv["left"]),
                        right: b(&hv["right"]),
                        autorun: b(&hv["autorun"]),
                        analog: hv["analog"].as_array().map(|v| [n(&v[0]), n(&v[1])]),
                    };
                    let l = &st["limits"];
                    let opt = |v: &Value| (!v.is_null()).then(|| n(v));
                    let limits = (!l.is_null()).then(|| axes::AxisLimits {
                        neg_vertical: opt(&l["nv"]),
                        neg_horizontal: opt(&l["nh"]),
                        pos_horizontal: opt(&l["ph"]),
                    });
                    let g = ax.update(n(&st["dt"]), &held, b(&st["acc"]), limits);
                    check(&what, g.forward, &w[0]);
                    check(&what, g.strafe, &w[1]);
                    check(&what, ax.horizontal, &w[2]);
                    check(&what, ax.vertical, &w[3]);
                }
            }
            "capsule" => {
                for (g, w) in [
                    doors::CAPSULE_RADIUS,
                    doors::CAPSULE_HEIGHT,
                    doors::ENTER_DOOR_OFFSET,
                    doors::EXIT_DOOR_OFFSET,
                    doors::MARKER_UP_OFFSET,
                    doors::DUNGEON_EXIT_OFFSET,
                    doors::LADDER_HALF,
                    doors::LADDER_MODEL_ID,
                ]
                .iter()
                .zip(r.as_array().unwrap())
                {
                    check(&what, *g, w);
                }
            }
            "doors" => {
                let ds: Vec<doors::Door> = a["doors"].as_array().unwrap().iter().map(door).collect();
                let markers: Vec<[f64; 3]> = a["markers"].as_array().unwrap().iter().map(v3).collect();
                let ext = v3(&a["ext"]);
                for (k, d) in ds.iter().enumerate() {
                    check3(&what, doors::door_world_position(d), &r["pos"][k]);
                    check3(&what, doors::door_world_normal(d), &r["normal"][k]);
                    let (lo, hi) = doors::door_world_aabb(d);
                    check3(&what, lo, &r["aabb"][k]["min"]);
                    check3(&what, hi, &r["aabb"][k]["max"]);
                }
                opt_v3(&what, doors::interior_landing(ext, &markers, &ds, None), &r["interior"]);
                if b(&a["sorted"]) {
                    let thr = n(&a["thr"]);
                    let mut tried = Vec::new();
                    let mut stands = |at: [f64; 3]| {
                        tried.push(at);
                        at[1] > thr
                    };
                    opt_v3(&what, doors::interior_landing(ext, &markers, &ds, Some(&mut stands)), &r["stands"]);
                    let wt = r["tried"].as_array().unwrap();
                    assert_eq!(tried.len(), wt.len(), "{what} tried");
                    for (g, w) in tried.iter().zip(wt) {
                        check3(&what, *g, w);
                    }
                }
                door_pick(&what, doors::closest_door_to(ext, &ds), &r["closest"]);
                let origin = [n(&a["origin"][0]), 0.0, n(&a["origin"][1])];
                door_pick(&what, doors::find_lowest_outer_interior_door(&ds, origin), &r["lowest"]);
                match doors::dungeon_entrance_landing(&ds) {
                    None => assert!(r["dungeon"].is_null(), "{what} dungeon"),
                    Some((p, nm)) => {
                        check3(&what, p, &r["dungeon"]["pos"]);
                        check3(&what, nm, &r["dungeon"]["normal"]);
                    }
                }
                opt_v3(&what, doors::exterior_landing(ext, &ds), &r["exterior"]);
                let lm: Vec<doors::Marker> = a["ladderMarkers"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|m| doors::Marker { kind: n(&m["type"]), x: n(&m["x"]), y: n(&m["y"]), z: n(&m["z"]) })
                    .collect();
                let ladder = a["ladder"].as_array().map(|v| {
                    let mut l = [0.0; 16];
                    for (k, x) in l.iter_mut().enumerate() {
                        *x = n(&v[k]);
                    }
                    l
                });
                opt_v3(&what, doors::climb_ladder(ext, &lm, 1.0, 2.0, ladder.as_ref()), &r["ladder"]);
            }
            "feet" => check(&what, doors::reposition_feet_y(n(&a[0]), n(&a[1]), n(&a[2])), r),
            "cursorConsts" => {
                let w = r.as_array().unwrap();
                for (g, x) in [
                    cursor::PAGE_RELEASE_MS,
                    cursor::ESCAPE_DELIVERY_MS,
                    cursor::REAL_ESCAPE_MS,
                    cursor::TOUCH_UNLOCK_MS,
                    cursor::INPUT_BOX_TOGGLE_REFUSAL_MS,
                    cursor::SHELL_RELOCK_MS,
                    cursor::RELOCK_GRACE_MS,
                ]
                .iter()
                .zip(w)
                {
                    check(&what, *g, x);
                }
                assert_eq!(cursor::FREE_MOUSE_ACTION, s(&w[7]));
            }
            "cursor" => {
                let mut cur = cursor::Cursor::default();
                let mut holds = Vec::new();
                for (oi, op) in r.as_array().unwrap().iter().enumerate() {
                    let what = format!("{what} op {oi}");
                    match s(&op[0]) {
                        "close" => cur.note_input_box_closed(n(&op[1])),
                        "refused" => assert_eq!(cur.toggle_refused(n(&op[1])), b(&op[2]), "{what}"),
                        "toggle" => assert_eq!(cur.toggle(false).0, b(&op[2]), "{what}"),
                        "set" => {
                            cur.set_active(n(&op[1]) == 1.0);
                            assert_eq!(cur.active(), b(&op[2]), "{what}");
                        }
                        "hold" => {
                            holds.push(cur.hold());
                            assert_eq!(cur.held(), b(&op[2]), "{what}");
                        }
                        "release" => {
                            assert_eq!(cur.release(holds[n(&op[1]) as usize]), b(&op[2]), "{what}");
                            assert_eq!(cur.held(), b(&op[3]), "{what} held");
                        }
                        o => panic!("unknown op {o}"),
                    }
                }
            }
            _ => panic!("unknown case {f}"),
        }
    }
    eprintln!("player cases: {counts:?}");
}

/// Garbage in never panics: NaN and infinite numbers through every law that takes them.
#[test]
fn bad_inputs_never_panic() {
    let bad = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.0, 1e308];
    for &x in &bad {
        let _ = seat::seat_top_byte(x);
        let _ = seat::seat_top_of(x);
        let _ = seat::seat_rig_input([x; 3], x, x, x, x);
        let _ = seat::saddle_rig_input([x; 3], [x; 3], x, Some(x), x, x);
        let _ = tap::ndc_from_screen(x, x, x, x, None);
        let _ = tap::project_to_screen([x; 3], x, x, &[0.0; 16], &[0.0; 16], None, true, None);
        let d = doors::Door { matrix: [x; 16], centre: [x; 3], normal: [x; 3], size: [x; 3] };
        let ds = [d, d];
        let _ = doors::interior_landing([x; 3], &[[x; 3]], &ds, Some(&mut |_| false));
        let _ = doors::find_lowest_outer_interior_door(&ds, [x; 3]);
        let _ = skins::class_skin_of(&[], x);
        let mut ax = axes::MoveAxes::default();
        let _ = ax.update(x, &axes::Held { analog: Some([x, x]), ..Default::default() }, true, None);
        let mut m = body::ClampBody { pos: [x; 3], prev: [x; 3], height: x, snap: true, air_vel_x: x, air_vel_z: x };
        body::keep_off_bodies(
            &mut m,
            x,
            false,
            &[body::PropBody { r: x, h: x, cx: x, cy: x, cz: x }],
            &mut |_, _, _, _, _, _| {},
        );
    }
    // a ray pick that names a key outside the list stops rather than walking forever
    let ts = [loot::StackTarget { key: "a".into(), body: true }, loot::StackTarget { key: "b".into(), body: true }];
    let first = loot::RayPick { key: "a".into(), distance: 0.0, reach: 3.0 };
    let got = loot::body_stack(Some(&first), &ts, &mut |_| {
        Some(loot::RayPick { key: "z".into(), distance: 1.0, reach: 3.0 })
    });
    assert_eq!(got.len(), 2);
}
