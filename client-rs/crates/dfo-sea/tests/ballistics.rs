//! Holds `dfo_sea::ballistics` and `dfo_sea::gunnery` to src/systems/naval/navalBallistics.js and src/systems/naval/navalGunnery.js, bit for bit
//! (`fixtures/sea/ballistics.json`, `guns.json`, `tables.json`).
mod common;

use common::*;
use dfo_sea::ballistics::*;
use dfo_sea::gunnery::*;
use dfo_sea::wire::Volley;
use serde_json::{json, Value};

fn opt3(v: &Value) -> Option<[f64; 3]> {
    (!v.is_null()).then(|| v3(v))
}

#[track_caller]
fn points(rust: &[[f64; 3]], js: &Value, what: &str) {
    let a = js.as_array().unwrap();
    assert_eq!(rust.len(), a.len(), "{what}");
    for (i, p) in rust.iter().enumerate() {
        bits3(*p, &a[i], &format!("{what}[{i}]"));
    }
}

#[test]
fn the_flight_matches_the_js() {
    for (i, c) in load("ballistics.json").as_array().unwrap().iter().enumerate() {
        let x = &c["in"];
        let w = |k: &str| &x[k];
        let (p0, dir, el, speed) = (v3(w("p0")), v3(w("dir")), dec(w("el")), dec(w("speed")));
        let (t, h, n) = (dec(w("t")), dec(w("h")), dec(w("n")));
        let v0 = launch_velocity(dir, el, speed, opt3(w("carry")));
        bits3(v0, &c["v0"], &format!("{i} v0"));
        bits3(shot_position(p0, v0, t, SHOT_GRAVITY), &c["pos"], "pos");
        bits3(shot_velocity(v0, t, SHOT_GRAVITY), &c["vel"], "vel");
        match time_to_height(p0[1], v0[1], h, SHOT_GRAVITY) {
            None => assert!(c["tth"].is_null(), "{i} tth"),
            Some(t) => bits(t, &c["tth"], "tth"),
        }
        match landing(p0, v0, h, SHOT_GRAVITY) {
            None => assert!(c["landing"].is_null()),
            Some((t, p)) => {
                bits(t, &c["landing"]["t"], "landing t");
                bits3(p, &c["landing"]["point"], "landing point");
            }
        }
        bits(range_at(el, speed, p0[1], SHOT_GRAVITY), &c["rangeAt"], "rangeAt");
        let (range, lo, hi) = (dec(w("range")), dec(w("lo")), dec(w("hi")));
        bits(elevation_for_range(range, speed, p0[1], lo, hi, SHOT_GRAVITY), &c["elev"], &format!("{i} elev"));
        bits(max_range(speed, p0[1], hi, SHOT_GRAVITY), &c["maxRange"], "maxRange");
        points(&arc_points(p0, v0, h, n, SHOT_GRAVITY), &c["arc"], "arc");
        let a = v3(w("a"));
        let b = v3(w("b"));
        points(&fall_arc(p0, a, n), &c["fall"], "fall");
        let m: [f64; 16] = nums(w("m")).try_into().unwrap();
        let bx = oriented_box(&m, v3(w("center")), v3(w("extent")));
        for (k, r) in [("c", bx.c), ("ax", bx.ax), ("ay", bx.ay), ("az", bx.az), ("h", bx.h)] {
            bits3(r, &c["box"][k], &format!("{i} box.{k}"));
        }
        bits3(to_box_local(&bx, a), &c["local"], "local");
        match segment_box_entry(a, b, &bx, dec(w("radius"))) {
            None => assert!(c["entry"].is_null(), "{i} entry"),
            Some((t, p, l)) => {
                bits(t, &c["entry"]["t"], "entry t");
                bits3(p, &c["entry"]["point"], "entry point");
                bits3(l, &c["entry"]["local"], "entry local");
            }
        }
        match segment_crosses_down(a, b, h / 10.0) {
            None => assert!(c["down"].is_null()),
            Some(t) => bits(t, &c["down"], "down"),
        }
        let mut rand = volley_random(dec(w("seed")));
        let (d, e) = scatter(flat_unit(dir).unwrap_or([0.0, 0.0, 1.0]), el, dec(w("ys")), dec(w("ps")), &mut rand);
        bits3(d, &c["scatter"]["dir"], &format!("{i} scatter dir"));
        bits(e, &c["scatter"]["elevation"], "scatter elevation");
        match flat_unit(dir) {
            None => assert!(c["flat"].is_null()),
            Some(u) => bits3(u, &c["flat"], "flat"),
        }
        match ray_sea_hit(p0, v3(w("rayD")), h) {
            None => assert!(c["ray"].is_null(), "{i} ray"),
            Some((s, p)) => {
                bits(s, &c["ray"]["distance"], "ray distance");
                bits3(p, &c["ray"]["point"], "ray point");
            }
        }
    }
}

#[test]
fn the_gun_tables_match_the_js() {
    let t = load("tables.json");
    let guns: Vec<Value> = GUNS
        .iter()
        .map(|(k, g)| {
            json!([
                k,
                [g.speed, g.min_el, g.max_el, g.reload, g.yaw_spread, g.pitch_spread, g.radius, g.hull, g.sail, g.crew]
            ])
        })
        .collect();
    assert_same(&json!(guns), &t["guns"], "GUNS");
    let shot: Vec<Value> =
        SHOT.iter().map(|(k, l)| json!([k, [l.speed, l.spread, l.sweep, l.reload, l.hull, l.sail, l.crew]])).collect();
    assert_same(&json!(shot), &t["shot"], "SHOT");
    for (h, b) in HULL_BUILDS.iter().enumerate() {
        let battery =
            |x: Option<(&str, &[[f64; 3]])>| x.map_or(Value::Null, |(g, m)| json!({ "gun": g, "muzzles": m }));
        let ours =
            json!([b.gun, b.broadside, battery(b.bow), battery(b.stern), b.bow_z, b.aft_z, b.half_width, b.sail_way]);
        assert_same(&ours, &t["builds"][h], &format!("HULL_BUILDS[{h}]"));
    }
}

fn check_launches(rust: &[Launch], js: &Value, what: &str) {
    let a = js.as_array().unwrap();
    assert_eq!(rust.len(), a.len(), "{what}");
    for (l, j) in rust.iter().zip(a) {
        bits(l.delay, &j["delay"], what);
        bits3(l.p0, &j["p0"], &format!("{what} p0"));
        bits3(l.v0, &j["v0"], &format!("{what} v0"));
        assert_eq!(json!(l.gun), j["gun"]);
        assert_eq!(json!(l.shot), j["shot"]);
        bits(l.weight, &j["weight"], what);
        assert_eq!(json!(l.index), j["index"]);
    }
}

#[test]
fn the_aim_and_the_volley_match_the_js() {
    let g = load("guns.json");
    for (i, c) in g["guns"].as_array().unwrap().iter().enumerate() {
        let p = &c["pose"];
        let pose = Pose {
            position: v3(&p["position"]),
            rotation: nums(&p["rotation"]).try_into().unwrap(),
            velocity: p.get("velocity").map(v3),
            hull: dec(&p["hull"]) as i64,
        };
        let l = &c["lay"];
        let lay = Lay {
            range: of(l, "range"),
            target: l.get("target").map(v3),
            target_y: of(l, "targetY"),
            shot: s(l, "shot"),
            at: l.get("at").map(v3),
            look: l.get("look").map(|k| Look { origin: v3(&k["origin"]), dir: v3(&k["dir"]) }),
        };
        let side = c["side"].as_str().unwrap();
        let sol = aim_solution(&pose, side, dec(&c["seaY"]), &lay);
        let js = &c["solution"];
        let Some(sol) = sol else {
            assert!(js.is_null(), "{i}: rust found no battery");
            continue;
        };
        let what = format!("aim {i}");
        assert_eq!(json!(sol.gun), js["gun"], "{what}");
        assert_eq!(json!(sol.barrel), js["barrel"]);
        assert_eq!(json!(sol.shot), js["shot"], "{what} shot");
        for (k, r) in
            [("elevation", sol.elevation), ("range", sol.range), ("maxRange", sol.max_range), ("width", sol.width)]
        {
            bits(r, &js[k], &format!("{what} {k}"));
        }
        bits3(sol.dir, &js["dir"], &format!("{what} dir"));
        points(&sol.muzzles, &js["muzzles"], &what);
        let ls = js["launches"].as_array().unwrap();
        assert_eq!(sol.launches.len(), ls.len());
        for (k, (p0, v0)) in sol.launches.iter().enumerate() {
            bits3(*p0, &ls[k]["p0"], &what);
            bits3(*v0, &ls[k]["v0"], &format!("{what} v0"));
        }
        for (k, land) in sol.landings.iter().enumerate() {
            let j = &js["landings"][k];
            match land {
                None => assert!(j.is_null()),
                Some((t, p)) => {
                    bits(*t, &j["t"], &what);
                    bits3(*p, &j["point"], &what);
                }
            }
        }
        match sol.look_point {
            None => assert!(js["lookPoint"].is_null()),
            Some(p) => bits3(p, &js["lookPoint"], &what),
        }
        let carry = (!c["carry"].is_null()).then(|| v3(&c["carry"]));
        let launches = volley_launches(&sol, dec(&c["seed"]), dec(&c["skill"]), carry, dec(&c["weight"]));
        check_launches(&launches, &c["launches"], &format!("volley {i}"));
    }
}

#[test]
fn a_peer_volley_flies_as_the_js_flies_it() {
    let g = load("guns.json");
    let flown = g["flown"].as_array().unwrap();
    assert!(flown.len() >= 10, "volleys flown: {}", flown.len());
    for (i, c) in flown.iter().enumerate() {
        let v = &c["volley"];
        let side = dfo_sea::wire::SIDE_CODES.iter().find(|s| v["side"] == **s).copied().unwrap();
        let shot = v
            .get("shot")
            .and_then(Value::as_str)
            .map(|s| *dfo_sea::tables::SHOT_ORDER.iter().find(|x| **x == s).unwrap());
        let volley = Volley {
            id: dec(&v["id"]) as i64,
            shooter: dec(&v["shooter"]) as i64,
            hull: dec(&v["hull"]) as i64,
            side,
            pos: v3(&v["pos"]),
            yaw: dec(&v["yaw"]),
            vel: v3(&v["vel"]),
            elevation: dec(&v["elevation"]),
            seed: dec(&v["seed"]) as i64,
            skill: dec(&v["skill"]),
            age: dec(&v["age"]) as i64,
            shot,
        };
        check_launches(&fly_from_word(&volley, 0.2, dec(&c["weight"])), &c["launches"], &format!("flown {i}"));
    }
}

#[test]
fn the_look_reach_and_bearing_match_the_js() {
    let g = load("guns.json");
    let looks = g["looks"].as_array().unwrap();
    assert!(looks.len() > 100);
    for (i, c) in looks.iter().enumerate() {
        bits(look_reach(dec(&c["pitch"]), dec(&c["h"])), &c["reach"], &format!("reach {i}"));
        let rotation: [f64; 4] = nums(&c["rotation"]).try_into().unwrap();
        let bearing = bearing_of(v3(&c["dir"]), rotation);
        bits(bearing, &c["bearing"], &format!("bearing {i}"));
        assert_eq!(json!(side_for_bearing(bearing)), c["side"], "side {i}");
    }
    let sea_looks = g["guns"].as_array().unwrap().iter().filter(|c| c["lay"].get("look").is_some()).count();
    assert!(sea_looks > 20, "aims laid on the sea: {sea_looks}");
}
