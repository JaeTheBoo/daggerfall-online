use std::collections::VecDeque;

use dfo_sea::boat::{Frame, Gale, Refit, Settings, Warp};
use serde_json::{json, Value};

use super::*;

fn dec(v: &Value) -> f64 {
    match v {
        Value::String(s) if s == "-0" => -0.0,
        Value::String(s) if s == "NaN" => f64::NAN,
        Value::String(s) if s == "Inf" => f64::INFINITY,
        Value::String(s) if s == "-Inf" => f64::NEG_INFINITY,
        _ => v.as_f64().unwrap_or_else(|| panic!("a number: {v}")),
    }
}
fn arr<const N: usize>(v: &Value) -> [f64; N] {
    std::array::from_fn(|i| dec(&v[i]))
}
fn opt<T>(v: &Value, f: impl Fn(&Value) -> T) -> Option<T> {
    (!v.is_null()).then(|| f(v))
}
fn same_bits(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// The fixture's frame (crates/dfo-sea/tests/boat.rs frame_of).
fn frame_of(v: &Value) -> Frame {
    let list = |k: &str| v[k].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let (held, press) = (list("held"), list("press"));
    let h = |k: &str| held.iter().any(|x| x == k);
    let p = |k: &str| press.iter().any(|x| x == k);
    Frame {
        dt: dec(&v["dt"]),
        time: dec(&v["t"]),
        move_right: h("MoveRight"),
        move_left: h("MoveLeft"),
        run: h("Run"),
        trim_right: h("BoatTrimRight"),
        trim_left: h("BoatTrimLeft"),
        trim_modifier: h("BoatTrimModifier"),
        up: p("MoveForwards") || p("BoatSailUp"),
        down: p("MoveBackwards") || p("BoatSailDown"),
        toggle_sail: p("BoatToggleSail"),
        horizontal: dec(&v["hz"]),
        autorun: v["ar"].as_bool().unwrap_or(false),
        peace: if v["peace"].is_null() { f64::NAN } else { dec(&v["peace"]) },
        way_scale: arr(&v["ws"]),
        brake: dec(&v["brake"]),
        gale: opt(&v["gale"], |g| Gale { wind: dec(&g[0]), turn: dec(&g[1]) }),
        drift: opt(&v["drift"], arr),
        warp: opt(&v["warp"], |w| Warp { pos: arr(&w["pos"]), rot: arr(&w["rot"]) }),
        refit: opt(&v["refit"], |r| Refit { speed: dec(&r[0]), oars: dec(&r[1]), turn: dec(&r[2]), cargo: dec(&r[3]) })
            .unwrap_or_default(),
        sail_refused: v["refused"].as_str().map(str::to_string),
        firm_sail: 0.0,
        ground_built: true,
    }
}

/// A helm case of `conformance/fixtures/sea-boat/helm.json` with no load or wind event: her rig spawned here off the
/// mod's prefab and placed as the JS placed her, the helm taken, every frame stepped through the runtime with the nodes
/// and sweeps the JS read, and her pose, way and turn the JS's bit for bit.
#[test]
fn the_helm_sails_her_as_the_js_does() {
    if !default_dir().join("prefabs.json").exists() {
        eprintln!("skip: no mod prefabs");
        return;
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/sea-boat/helm.json");
    let runs: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("the sea-boat fixture")).unwrap();
    let mut ran = 0;
    for run in runs.as_array().unwrap() {
        let c = &run["case"];
        let quiet = run["frames"].as_array().unwrap().iter().all(|f| f["ev"].as_array().unwrap().is_empty());
        // hull 2 is the new galleon in the JS, a prefab spawn does not load yet (dfo-hosts tests/helm_hull.rs)
        if !quiet || c["hull"].as_i64() == Some(2) {
            continue;
        }
        let mut csa = Csa::default();
        let s = &run["settings"];
        let num = |k: &str| s.get(k).map_or(1.0, dec);
        csa.set = Settings {
            waves: s["Waves.Enable"].as_bool().unwrap_or(true),
            auto_trimming: s.get("SailingAssist.AutoTrimming").and_then(Value::as_bool).unwrap_or(true),
            auto_stow_square: s.get("SailingAssist.AutoStowSquareSails").and_then(Value::as_bool).unwrap_or(true),
            oar_move_speed: num("Handling.OarMoveSpeed"),
            sail_move_speed: num("Handling.SailMoveSpeed"),
            oar_move_accel: num("Handling.OarMoveAcceleration"),
            sail_move_accel: num("Handling.SailMoveAcceleration"),
            oar_turn_speed: num("Handling.OarTurnSpeed"),
            sail_turn_speed: num("Handling.SailTurnSpeed"),
            oar_turn_accel: num("Handling.OarTurnAcceleration"),
            sail_turn_accel: num("Handling.SailTurnAcceleration"),
            ..Settings::default()
        };
        let i = csa.place(
            c["hull"].as_i64().unwrap(),
            c["variant"].as_i64().unwrap(),
            [100.0, 34.0, 200.0],
            arr(&c["dir"]),
        );
        let i = i.expect("her prefab");
        csa.start_sailing(i);
        // the world's wind and the helm's weighing at her start (the scene's, not the runtime's to make)
        let s0 = &run["start"]["state"];
        csa.st.wind_vector_current = arr(&s0["wc"]);
        csa.st.wind_vector_target = arr(&s0["wt"]);
        csa.st.boat_cargo_mod = dec(&s0["cm"]);
        csa.st.cargo_threshold = dec(&s0["ct"]);
        csa.st.last_weight = dec(&s0["lw"]);
        csa.st.responsive = s0["resp"].as_bool().unwrap();
        csa.st.collision_directions = s0["cd"].as_array().unwrap().iter().map(arr).collect();
        csa.st.collision_vector = arr(&s0["cv"]);
        csa.st.last_boat_position = arr(&s0["lp"]);
        csa.st.last_boat_direction = arr(&s0["ld"]);
        csa.boats[i].hull.nodes = arr(&run["start"]["hull"]["nodes"]);
        for (k, fr) in run["frames"].as_array().unwrap().iter().enumerate() {
            let what = format!("case {} frame {k}", c["n"]);
            let mut probes: VecDeque<Value> = fr["probes"].as_array().unwrap().iter().cloned().collect();
            let probes = std::cell::RefCell::new(&mut probes);
            let take = |kind: &str| {
                let p = probes.borrow_mut().pop_front().unwrap_or_else(|| panic!("{what}: no {kind} read in the JS"));
                assert_eq!(p[0], kind, "{what}");
                p[1].clone()
            };
            let out = csa
                .step_with(&frame_of(&fr["in"]), &mut |_| arr(&take("n")), &mut |_| {
                    take("c").as_array().unwrap().iter().map(arr).collect()
                })
                .expect("at the helm");
            assert!(probes.borrow().is_empty(), "{what}: the JS read more");
            let hud: Vec<Value> = out.said.iter().map(|s| json!(s)).collect();
            assert_eq!(json!(hud), fr["hud"], "{what} hud");
            let h = &csa.boats[i].hull;
            let pose = match fr.get("pose") {
                Some(p) => p.as_array().unwrap().iter().map(dec).collect::<Vec<_>>(),
                None => {
                    let (jh, js) = (&fr["hull"], &fr["state"]);
                    let mut p: Vec<f64> = arr::<3>(&jh["pos"]).to_vec();
                    p.extend(arr::<4>(&jh["rot"]));
                    p.extend(arr::<3>(&js["mvc"]));
                    p.push(dec(&js["tc"]));
                    p
                }
            };
            let rust: Vec<f64> = h
                .pos
                .iter()
                .chain(&h.rot)
                .chain(&csa.st.move_vector_current)
                .copied()
                .chain([csa.st.turn_current])
                .collect();
            for (n, (r, j)) in rust.iter().zip(&pose).enumerate() {
                assert!(same_bits(*r, *j), "{what} pose[{n}]: rust {r:e}, js {j:e}");
            }
        }
        ran += 1;
    }
    assert!(ran > 0, "no quiet case to replay");
}

fn record() -> Value {
    json!({
        "worldCompensation": { "x": 0, "y": 2, "z": 0 },
        "placedBoats": [
            { "UID": 7, "Hull": 0, "Variant": 0, "MapPixel": { "X": 210, "Y": 150 },
              "Position": { "x": 10, "y": 36, "z": 20 }, "Direction": { "x": 0, "y": 0, "z": 1 },
              "Items": [{ "templateIndex": 3 }], "lights": true, "inside": false, "Value": 900 },
            { "UID": 8, "Hull": 3, "Variant": 0, "MapPixel": null,
              "Position": { "x": -5, "y": 36, "z": 4 }, "Direction": { "x": 1, "y": 0, "z": 0 },
              "Items": [], "lights": false, "inside": false, "Charter": { "to": "Daggerfall" } }
        ],
        "placedMapMarkers": [], "currentBoat": 1, "TemporaryShip": false, "sailPosition": 0,
        "moveVectorCurrent": { "x": 0, "y": 0, "z": 0 }, "moveVectorTarget": { "x": 0, "y": 0, "z": 0 },
        "windVector": { "x": 0, "y": 0, "z": 1 }, "packedCargoes": {}
    })
}

#[test]
fn the_saves_boats_stand_and_go_back_as_read() {
    if !default_dir().join("prefabs.json").exists() {
        return;
    }
    let mut csa = Csa::default();
    let mut save = json!({ "modData": { VENDOR: record() } });
    csa.read_save(&save);
    assert_eq!(csa.boats.len(), 2);
    assert_eq!(csa.current, None, "a helm the record holds is let go");
    assert_eq!(csa.boats[0].hull.pos, [10.0, 34.0, 20.0], "her height carried by the record's compensation");
    assert_eq!((csa.boats[0].uid, csa.boats[0].pixel), (Some(7), Some((210, 150))));
    assert_eq!(csa.boats[1].charter, Some(json!({ "to": "Daggerfall" })));
    let back = csa.save_data();
    assert_eq!(back["placedBoats"][0]["Items"], json!([{ "templateIndex": 3 }]));
    assert_eq!(back["placedBoats"][0]["Value"], json!(900.0));
    let d = &back["placedBoats"][1]["Direction"];
    assert!((dec(&d["x"]) - 1.0).abs() < 1e-9 && dec(&d["z"]).abs() < 1e-9, "her bow kept: {d}");
    assert!(csa.lay_up(0), "laid up");
    assert_eq!(csa.packed["7"], json!([{ "templateIndex": 3 }]), "her cargo kept under her number");
    assert_eq!(csa.boats.len(), 1);
    csa.write_save(&mut save);
    assert_eq!(save["modData"][VENDOR]["placedBoats"].as_array().unwrap().len(), 1);
    assert_eq!(save["modData"][VENDOR]["packedCargoes"]["7"], json!([{ "templateIndex": 3 }]));
}

#[test]
fn activate_at_her_rudder_takes_her_helm_and_her_keys_sail_her() {
    if !default_dir().join("prefabs.json").exists() {
        return;
    }
    let mut csa = Csa::default();
    let i = csa.place(0, 0, [0.0, 34.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
    let mut said = Vec::new();
    let far = [50.0, 36.0, 50.0];
    let (out, at) = csa.take_press(vec![Intent::Activate], far, &mut said);
    assert_eq!((out, at), (vec![Intent::Activate], None), "out of reach: the press goes on");
    let drive = csa.boats[i].drive().expect("her DrivePosition");
    let (out, at) = csa.take_press(vec![Intent::Activate], drive, &mut said);
    assert!(out.is_empty() && at.map(|p| p.feet) == Some(drive) && csa.is_sailing(), "her helm taken");
    assert_eq!(said, vec![START_TEXT.to_string()]);
    let fwd = MoveKeys { forward: true, ..MoveKeys::default() };
    let (out, _) = csa.take_press(vec![Intent::Move(fwd)], drive, &mut said);
    assert_eq!(out, vec![Intent::Move(MoveKeys::default())], "the body does not walk at her helm");
    let mut moved = None;
    for k in 0..120 {
        let o = csa.frame(1.0 / 30.0, k as f64 / 30.0, &|_, _| true).expect("at the helm");
        moved = o.feet;
    }
    let p = csa.boats[i].hull.pos;
    assert!(p[2] > 0.5, "her oars pulled her ahead: {p:?}");
    assert_eq!(moved, csa.boats[i].drive(), "her helmsman rides her helm");
    let (_, at) = csa.take_press(vec![Intent::Activate], drive, &mut said);
    assert!(at.is_some() && !csa.is_sailing(), "the helm let go");
    assert_eq!(csa.st.move_vector_current, [0.0; 3]);
}
