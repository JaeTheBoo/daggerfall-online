//! Delve II's pieces seen and heard, a Festival's lanterns and music, and a room's pieces kept out, against the JS
//! (conformance/assets/scb_windows.mjs: src/scenes/delve/delveProps.js, src/scenes/delve/delveLitany.js, src/scenes/seatFestival.js, src/scenes/decor/decorBase.js). Bit for
//! bit: nothing here passes through a transcendental. Skips when the fixture is missing.

use dfo_events::delve::law::DelveSite;
use dfo_hosts::banners::{festival_environment, festival_lanterns_of, Anchor};
use dfo_hosts::decor_base::BaseRoom;
use dfo_hosts::delve::litany::{chime, delve_sound, plate_looks, shown_plate, Wrong};
use dfo_hosts::delve::props::{piece_crystals, site_flames, source_look, weight_places, CrystalClock};
use dfo_hosts::delve::{DelveLook, WeightLook};
use serde_json::{json, Value};

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_windows.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-part.mjs scb_windows)");
            None
        }
    }
}

/// Numbers as f64 on both sides: JSON keeps 1 and 1.0 apart, the JS does not.
fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), norm(v))).collect()),
        other => other.clone(),
    }
}
macro_rules! same {
    ($a:expr, $b:expr $(, $m:expr)*) => { assert_eq!(norm(&$a), norm(&$b) $(, $m)*) };
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn site(v: &Value) -> DelveSite {
    DelveSite {
        i: f(&v["i"]),
        kind: v["kind"].as_str().unwrap().into(),
        x: f(&v["x"]),
        y: f(&v["y"]),
        z: f(&v["z"]),
        r: f(&v["r"]),
        tier: v["tier"].as_str().unwrap().into(),
        vault: v["vault"].as_array().map(|_| v3(&v["vault"])),
    }
}

fn look(v: &Value) -> Option<DelveLook> {
    if v.is_null() {
        return None;
    }
    let nums = |k: &str| v[k].as_array().map(|a| a.iter().map(f).collect::<Vec<_>>()).unwrap_or_default();
    Some(DelveLook {
        p: f(&v["p"]),
        k: v["k"].as_f64().unwrap_or(0.0),
        hp: nums("hp"),
        hx: v["hx"].as_f64().unwrap_or(0.0),
        lt: v["lt"].as_f64(),
        lb: v["lb"].as_u64().unwrap_or(0) as u32,
        fl: v["fl"].as_f64(),
        fx: v["fx"].as_array().filter(|a| a.len() == 3).map(|_| v3(&v["fx"])),
        wt: v["wt"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|w| WeightLook { s: f(&w["s"]), p: f(&w["p"]), x: f(&w["x"]), y: f(&w["y"]), z: f(&w["z"]) })
                    .collect()
            })
            .unwrap_or_default(),
        ec: v["ec"].as_f64().unwrap_or(0.0),
        sh: v["sh"].as_f64().unwrap_or(0.0),
        order: v["order"]
            .as_array()
            .map(|a| a.iter().map(|x| x.as_u64().unwrap() as usize).collect())
            .unwrap_or_default(),
        next: v["next"].as_u64().unwrap_or(0) as usize,
    })
}

#[test]
fn delve_pieces_match_the_js() {
    let Some(fx) = fixture() else { return };
    let d = &fx["delve"];
    let sites: Vec<DelveSite> = d["sites"].as_array().unwrap().iter().map(site).collect();
    let views: Vec<Option<DelveLook>> = d["views"].as_array().unwrap().iter().map(look).collect();
    let clocks = d["clocks"].as_array().unwrap();
    for c in d["crystals"].as_array().unwrap() {
        let s = &sites[c["site"].as_u64().unwrap() as usize];
        let v = views[c["view"].as_u64().unwrap() as usize].as_ref();
        let k = &clocks[c["clock"].as_u64().unwrap() as usize];
        let broke: Vec<f64> = k["broke"].as_array().unwrap().iter().map(f).collect();
        let clock = CrystalClock {
            look: k["look"].as_str().unwrap(),
            seed: f(&k["seed"]),
            s: f(&k["s"]),
            broke: &broke,
            rose: f(&k["rose"]),
            won: k["won"].as_bool().unwrap(),
        };
        let got: Vec<Value> = piece_crystals(s, v, &clock)
            .iter()
            .map(|q| {
                json!({"at": q.at, "yaw": q.yaw, "seed": q.seed, "grow": q.grow, "broke": q.broke, "hp": q.hp,
                    "flash": 0, "color": q.color, "scale": q.scale, "beam": null})
            })
            .collect();
        same!(Value::Array(got), c["out"], "crystals {c}");
    }
    for c in d["flames"].as_array().unwrap() {
        let s = &sites[c["site"].as_u64().unwrap() as usize];
        let v = views[c["view"].as_u64().unwrap() as usize].as_ref();
        let got: Vec<Value> =
            site_flames(s, v, c["won"].as_bool().unwrap()).into_iter().map(|(k, p)| json!([k, p])).collect();
        same!(Value::Array(got), c["out"], "flames {c}");
    }
    for c in d["weights"].as_array().unwrap() {
        let s = &sites[c["site"].as_u64().unwrap() as usize];
        let v = views[c["view"].as_u64().unwrap() as usize].as_ref();
        same!(json!(weight_places(s, v)), c["out"], "weights {c}");
    }
    let leds: Vec<Option<DelveLook>> = d["leds"].as_array().unwrap().iter().map(look).collect();
    let wrongs: Vec<Option<Wrong>> = d["wrongs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| (!w.is_null()).then(|| Wrong { j: w["j"].as_i64().unwrap(), at: f(&w["at"]) }))
        .collect();
    for c in d["looks"].as_array().unwrap() {
        let led = leds[c["led"].as_u64().unwrap() as usize].as_ref();
        let w = wrongs[c["wrong"].as_u64().unwrap() as usize];
        let got: Vec<u8> = plate_looks(led, 4, w, c["t"].as_f64()).iter().map(|l| *l as u8).collect();
        same!(json!(got), c["out"], "plates {c}");
        assert_eq!(shown_plate(led).map_or(-1, |p| p as i64), c["shown"].as_i64().unwrap());
    }
    let types: Vec<&str> = (0..20).map(source_look).collect();
    assert_eq!(json!(types), d["types"]);
    for c in d["sounds"]["chime"].as_array().unwrap() {
        let q = chime(c["n"].as_i64().unwrap());
        same!(json!({"n": c["n"], "rec": q.rec, "vol": q.vol, "pitch": q.pitch}), *c);
    }
    for (k, c) in d["sounds"]["named"].as_object().unwrap() {
        let q = delve_sound(k).unwrap();
        same!(json!({"rec": q.rec, "vol": q.vol, "pitch": q.pitch}), *c, "{k}");
    }
}

#[test]
fn festival_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let fe = &fx["festival"];
    let anchors: Vec<Anchor> = fe["anchors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| Anchor { top: v3(&a["top"]), right: v3(&a["right"]), out: v3(&a["out"]) })
        .collect();
    same!(json!(festival_lanterns_of(&anchors)), fe["lanterns"]);
    for c in fe["env"].as_array().unwrap() {
        // the JS's festival is `=== true`: the 1 row says no Festival
        let on = c["ff"] == json!(true);
        assert_eq!(festival_environment(c["e"].as_str().unwrap(), on), c["out"].as_str().unwrap(), "{c}");
    }
}

#[test]
fn base_room_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let mut r = BaseRoom::default();
    r.add_model("m1:74237", 74237.0, Some([0.0, 0.0, 0.0]), None);
    r.add_flat("f2:210.1", [210.0, 1.0], Some([1.0, 0.0, 1.0]));
    r.add_model("m3:60512", 60512.0, Some([2.0, 0.0, 2.0]), Some(([1.0, 0.0, 1.0], [3.0, 1.0, 3.0])));
    r.add_model("m4:100", 100.0, None, None);
    r.furnish("m3:60512", true);
    for s in fx["decor"]["steps"].as_array().unwrap() {
        assert_eq!(json!(r.set_hidden(&s["keys"])), s["ok"], "{s}");
        same!(json!(r.hidden()), s["hidden"], "{s}");
        let aims: Vec<Value> = r
            .aim_targets()
            .iter()
            .map(|a| json!({"key": a.key, "min": a.min, "max": a.max, "mesh": a.mesh_collider}))
            .collect();
        same!(Value::Array(aims), s["aims"], "{s}");
    }
}
