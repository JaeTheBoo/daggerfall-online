//! Holds `dfo_sea::helm` to src/systems/helmWay.js, src/systems/naval/navalAI.js (helm, moveShip, drift) and src/scenes/comeSailAway/comeSailAwayPeers.js, bit for bit
//! (`fixtures/sea/helm.json`).
mod common;

use common::*;
use dfo_sea::helm::*;
use serde_json::Value;

/// The fixture's land: the same checkerboard of rocks the JS sounds.
fn is_water(x: f64, z: f64) -> bool {
    let k = (x / 40.0).floor() * 7.0 + (z / 40.0).floor() * 3.0;
    k % 11.0 != 0.0
}

fn turn_way(v: &Value) -> Option<(bool, f64)> {
    let a = v.as_array()?;
    Some(if a[0] == "tack" { (true, dec(&a[1])) } else { (false, 0.0) })
}

#[track_caller]
fn check(ship: &SeaShip, js: &Value, what: &str) {
    bits3(ship.pos, &js["pos"], &format!("{what} pos"));
    for (k, r) in [
        ("yaw", ship.yaw),
        ("speed", ship.speed),
        ("turnNow", ship.turn_now),
        ("heel", ship.heel),
        ("yawRate", ship.yaw_rate),
        ("heelVel", ship.heel_vel),
        ("aground", ship.aground),
        ("avoidDir", ship.avoid_dir),
        ("avoidAt", ship.avoid_at),
    ] {
        bits(r, &js[k], &format!("{what} {k}"));
    }
    match (ship.turn_way, turn_way(&js["turnWay"])) {
        (None, None) => {}
        (Some((a, r)), Some((b, s))) => {
            assert_eq!(a, b, "{what} turnWay");
            if a {
                assert!(same_bits(r, s), "{what} tack rate");
            }
        }
        (r, j) => panic!("{what} turnWay: rust {r:?}, js {j:?}"),
    }
}

#[test]
fn the_helm_matches_the_js() {
    let h = load("helm.json");
    for (i, c) in h["helms"].as_array().unwrap().iter().enumerate() {
        let st = &c["start"];
        let mut ship = SeaShip {
            hull: dec(&st["hull"]) as i64,
            cls_speed: dec(&st["clsSpeed"]),
            cls_turn: dec(&st["clsTurn"]),
            pos: v3(&st["pos"]),
            yaw: dec(&st["yaw"]),
            speed: dec(&st["speed"]),
            turn_now: dec(&st["turnNow"]),
            sails: dec(&st["sails"]),
            heel: dec(&st["heel"]),
            yaw_rate: dec(&st["yawRate"]),
            heel_vel: dec(&st["heelVel"]),
            sweeps: dec(&st["sweeps"]),
            aground: dec(&st["aground"]),
            turn_way: turn_way(&st["turnWay"]),
            avoid_heading: of(st, "avoidHeading"),
            avoid_dir: dec(&st["avoidDir"]),
            avoid_at: dec(&st["avoidAt"]),
            way_share: dec(&st["wayShare"]),
        };
        check(&ship, st, &format!("ship {i} start"));
        for (k, step) in c["steps"].as_array().unwrap().iter().enumerate() {
            let wind = (!step["wind"].is_null()).then(|| v3(&step["wind"]));
            let dt = dec(&step["dt"]);
            match step["op"].as_str().unwrap() {
                "helm" => helm(&mut ship, dec(&step["want"]), dt, wind, dec(&step["power"]), dec(&step["lead"])),
                "move" => {
                    let land: &dyn Fn(f64, f64) -> bool = &is_water;
                    move_ship(&mut ship, dt * 10.0, step["land"].as_bool().unwrap().then_some(land));
                }
                _ => drift(&mut ship, dt * 10.0, wind, &is_water),
            }
            check(&ship, &step["after"], &format!("ship {i} step {k} ({})", step["op"]));
        }
    }
}

#[test]
fn the_laws_match_the_js() {
    let h = load("helm.json");
    for (i, c) in h["laws"].as_array().unwrap().iter().enumerate() {
        let x = &c["in"];
        let v = dec(&x["v"]);
        let what = format!("law {i}");
        bits(steerage(v), &c["steerage"], &format!("{what} steerage"));
        bits(wind_share(v), &c["windShare"], &what);
        bits(sea_wind(v), &c["seaWind"], &what);
        bits(point_of_sail(dec(&x["deg"])), &c["pointOfSail"], &format!("{what} pointOfSail"));
        bits(wind_factor(dec(&x["off"])), &c["windFactor"], &format!("{what} windFactor"));
        bits(off_run_of(dec(&x["yaw"]), Some(v3(&x["wind"]))), &c["offRun"], &format!("{what} offRun"));
        bits3(forward_of_yaw(dec(&x["a"])), &c["forward"], &what);
        bits(wrap_angle(dec(&x["a"])), &c["wrap"], &format!("{what} wrap"));
        let sv = v3(&x["sv"]);
        bits(peer_snap_m(Some(sv)), &c["snap"], &what);
        bits3(glide_toward(v3(&x["shown"]), sv, dec(&x["dt"]), dec(&x["way"])), &c["glide"], &format!("{what} glide"));
        let w = way_over(sv, dec(&x["turn"]), dec(&x["t"]));
        let j = c["wayOver"].as_array().unwrap();
        bits(w[0], &j[0], &what);
        bits(w[1], &j[1], &what);
    }
    for c in h["turns"].as_array().unwrap() {
        let id = c[0].as_str().unwrap();
        let row = dfo_sea::tables::class_row(id).unwrap();
        let t = load("tables.json");
        let cls = &t["classes"][row];
        let ship = SeaShip {
            hull: dec(&cls[1]) as i64,
            cls_speed: dec(&cls[2]),
            cls_turn: dec(&cls[3]),
            pos: [0.0; 3],
            yaw: 0.0,
            speed: 0.0,
            turn_now: 0.0,
            sails: 1.0,
            heel: 0.0,
            yaw_rate: 0.0,
            heel_vel: 0.0,
            sweeps: 0.0,
            aground: 0.0,
            turn_way: None,
            avoid_heading: None,
            avoid_dir: 0.0,
            avoid_at: f64::NEG_INFINITY,
            way_share: 1.0,
        };
        bits(max_turn_rate(&ship), &c[1], id);
        bits(turn_radius(&ship), &c[2], id);
        bits(hull_length(ship.hull), &c[3], id);
        for (k, v) in [0.0, 2.0, 5.0, 9.0].iter().enumerate() {
            bits(turn_rate_at(&ship, *v), &c[4][k], id);
        }
    }
}

#[test]
fn the_helm_tables_match_the_js() {
    let t = load("tables.json");
    assert_same(&serde_json::json!(HULL_HELM), &t["hullHelm"], "HULL_HELM");
    assert_same(&serde_json::json!(TURN_TAU), &t["turnTau"], "TURN_TAU");
}
