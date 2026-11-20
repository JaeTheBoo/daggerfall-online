//! The sea's rule files against the JS (conformance/rulesg/c_naval.mjs).
mod common;

use std::cell::RefCell;
use std::collections::HashMap;

use common::{cases, check, f};
use serde_json::{json, Value};

use dfo_rulesg::naval_pvp::{pvp_captain_near, pvp_helm, pvp_struck, pvp_take_hold, pvp_wreck, PvpBoat};
use dfo_rulesg::naval_rams::{peer_ram_floor, GalleyRam, MyBoat, NavalRams, RamHurt, RamShip, STRUCK_GRACE_S};
use dfo_rulesg::peer_hulls::{
    hull_local_box, hull_plan, peer_hull_sweep_keeps, pose_point, HullBoat, HullLatch, HullPlan,
};
use dfo_rulesg::ship_damage::{ShipDamage, ShipState};
use dfo_sysb::naval::naval_ram::RamBox;

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn ram_box(v: &Value) -> Option<RamBox> {
    (!v.is_null()).then(|| RamBox { c: v3(&v["c"]), ax: v3(&v["ax"]), az: v3(&v["az"]), h: v3(&v["h"]) })
}

fn dmg(v: &Value, player: bool) -> ShipDamage {
    ShipDamage {
        state: ShipState::parse(v["state"].as_str().unwrap()).unwrap(),
        hull: f(&v["hull"]),
        max_hull: f(&v["maxHull"]),
        crew: f(&v["crew"]),
        max_crew: f(&v["maxCrew"]),
        player,
    }
}

fn dmg_json(d: &ShipDamage) -> Value {
    json!({ "state": d.state.as_str(), "hull": d.hull, "maxHull": d.max_hull, "crew": d.crew, "maxCrew": d.max_crew })
}

fn my_boat(v: &Value) -> MyBoat {
    let p = &v["pose"];
    MyBoat {
        charter: v["charter"].as_bool().unwrap(),
        hull: v["hull"].as_i64().unwrap(),
        mod_build: v["modBuild"].as_bool().unwrap(),
        position: v3(&p["position"]),
        rotation: [0, 1, 2, 3].map(|i| f(&p["rotation"][i])),
        velocity: v3(&p["velocity"]),
        damage: dmg(&v["damage"], true),
        braced: v["braced"].as_bool().unwrap(),
        boat_box: ram_box(&v["box"]),
    }
}

fn ship(v: &Value) -> RamShip {
    RamShip {
        id: v["id"].as_str().unwrap().into(),
        owner: v["owner"].as_str().map(String::from),
        n: f(&v["n"]),
        boat_box: ram_box(&v["box"]),
        hull: v["hull"].as_i64().unwrap(),
        damage: dmg(&v["damage"], false),
        boarded: v["boarded"].as_bool().unwrap(),
        speed: f(&v["speed"]),
        yaw: f(&v["yaw"]),
        pos: v3(&v["pos"]),
        mode: v["mode"].as_str().unwrap().into(),
        target: v["target"].as_str().unwrap().into(),
        fair: v["fair"].as_bool().unwrap(),
        struck: (!v["struck"].is_null()).then(|| (v["struck"]["by"].as_str().unwrap().into(), f(&v["struck"]["at"]))),
    }
}

/// One hull of grace where `by` made her strike within STRUCK_GRACE_S.
fn grace(e: &RamShip, by: &str, now: f64) -> f64 {
    match &e.struck {
        Some((b, at)) if b == by && now - at <= STRUCK_GRACE_S => 1.0,
        _ => 0.0,
    }
}

/// A host's strike on a ship of my sea, as navalHost.js lays it: the ram's floor, or one hull in the strike's grace.
fn strike(e: &mut RamShip, hurt: &RamHurt, by: &str, now: f64, log: &mut Vec<Value>) -> Option<ShipState> {
    let floor = hurt.floor.max(grace(e, by, now));
    log.push(json!([e.id, hurt.hull, hurt.crew, floor]));
    e.damage.apply(hurt.hull, hurt.crew, floor)
}

fn me_name(boat: usize) -> &'static str {
    if boat == 0 {
        "me"
    } else {
        "me2"
    }
}

fn rams(a: &[Value]) -> Value {
    let due = f(&a[0]);
    let rolls: Vec<f64> = a[1].as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    let mut random = || {
        i += 1;
        rolls[i - 1]
    };
    let frames = &cases("c_naval_rams.json").into_iter().find(|c| c[1] == Value::Array(a.to_vec())).unwrap()[2];
    let mut r = NavalRams::new();
    let mut out = Vec::new();
    for fr in frames.as_array().unwrap() {
        let now = f(&fr["now"]);
        for id in fr["renew"].as_array().unwrap() {
            r.forget(id.as_str().unwrap());
        }
        let mut mine: Vec<MyBoat> = fr["myBoats"].as_array().unwrap().iter().map(my_boat).collect();
        let mut ships: Vec<RamShip> = fr["ships"].as_array().unwrap().iter().map(ship).collect();
        let boarding = Some("s3");
        // the helm's boat is the first of mine, as Come Sail Away's own
        let mut helm_log = Vec::new();
        let struck = r.helm(mine.first(), &ships, boarding, now, due, &mut random);
        if let Some(h) = &struck {
            helm_log.push(json!(["charge", ships[h.ship].id]));
            if let Some(s) = h.strike {
                let change = strike(&mut ships[h.ship], &s, "me", now, &mut helm_log);
                helm_log.push(json!([
                    "strike",
                    ships[h.ship].id,
                    s.hull,
                    s.crew,
                    s.floor,
                    "me",
                    change.map(ShipState::as_str)
                ]));
            }
            if let Some(hit) = &h.hit {
                helm_log.push(json!(["hit", hit]));
            }
            helm_log.push(json!(["me", h.recoil, 0, null]));
            mine[0].damage.apply(h.recoil, 0.0, 0.0);
        }
        let mut log = Vec::new();
        for g in r.galleys(&mut ships, &mut mine, boarding, now, "me", 0.5, due, &mut random) {
            match g {
                GalleyRam::Mine { galley, boat, hull, crew, floor, recoil, .. } => {
                    log.push(json!([me_name(boat), hull, crew, floor]));
                    log.push(json!([ships[galley].id, recoil, 0, null]));
                }
                GalleyRam::Ship { galley, ship, hurt, change, recoil, .. } => {
                    let floor = hurt.floor.max(grace(&ships[ship], &ships[galley].id, now));
                    log.push(json!([ships[ship].id, hurt.hull, hurt.crew, floor]));
                    log.push(json!([
                        "strike",
                        ships[ship].id,
                        hurt.hull,
                        hurt.crew,
                        hurt.floor,
                        ships[galley].id,
                        change.map(ShipState::as_str)
                    ]));
                    log.push(json!([ships[galley].id, recoil, 0, null]));
                }
            }
        }
        let peer: Vec<Option<f64>> = ships.iter().map(|e| peer_ram_floor(e, boarding)).collect();
        if fr["clear"].as_bool().unwrap() {
            r.clear();
        }
        let mut want = fr.clone();
        let o = want.as_object_mut().unwrap();
        o.insert("struck".into(), json!(struck.map(|h| ships[h.ship].id.clone())));
        o.insert("helmLog".into(), Value::Array(helm_log));
        o.insert("galleyLog".into(), Value::Array(log));
        o.insert("peer".into(), json!(peer));
        o.insert(
            "after".into(),
            json!({
                "ships": ships.iter().map(|e| dmg_json(&e.damage)).collect::<Vec<_>>(),
                "mine": mine.iter().map(|b| dmg_json(&b.damage)).collect::<Vec<_>>(),
            }),
        );
        out.push(want);
    }
    Value::Array(out)
}

fn pvp(a: &[Value]) -> Value {
    let c = f(&a[0]);
    let info = &a[1];
    let boat = (!info.is_null()).then(|| PvpBoat {
        uid: f(&info["uid"]),
        hull: f(&info["hull"]),
        refit_hull_hp: 500.0 + c * 7.0,
        hull_share: f(&info["hullShare"]),
        wrecked: info["wrecked"].as_bool().unwrap(),
        pos: [c * 3.0, 0.0, -c * 3.0],
    });
    let due = if c % 8.0 == 0.0 { 0.0 } else { 0.9 };
    let helm = pvp_helm(c % 10.0 != 9.0, boat.as_ref(), due);
    let hull = 30.0 + c * 13.0;
    let mut struck = Vec::new();
    for w in [
        json!({ "frac": 0.5, "sail": 0.2, "fire": true, "left": 0.3 }),
        json!({ "frac": 0, "left": -1 }),
        json!({ "sail": -2, "left": 2 }),
        json!({}),
    ] {
        let g = |k: &str, d: f64| w.get(k).map_or(d, f);
        let log = boat.as_ref().map_or(vec![], |_| {
            let h = pvp_struck(hull, 900.0, 80.0, g("frac", 0.0), g("sail", 0.0), w["fire"] == true, g("left", 1.0));
            vec![json!(["me", h.hull, 0, null])]
        });
        struck.push(json!([w, log]));
    }
    let wreck: Vec<Value> = boat
        .as_ref()
        .and_then(|b| pvp_wreck(b.wrecked, 900.0))
        .map(|h| json!(["me", h.hull, 0, null]))
        .into_iter()
        .collect();
    let mut boats: Vec<(f64, Option<Vec<Value>>)> =
        boat.as_ref().map(|b| (b.uid, a[2].as_array().cloned())).into_iter().collect();
    let took = json!([{ "f": "hold", "u": "b" }, { "f": "hold", "p": "p1" }, { "f": "bag", "u": "a" }, { "f": "hold", "u": "zz" }]);
    let taken = pvp_take_hold(&mut boats, boat.as_ref().map_or(0.0, |b| b.uid), &took);
    let peers: Vec<(String, Option<[f64; 3]>)> = a[3]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["id"].as_str().unwrap().to_string(), p["pos"].as_array().map(|_| v3(&p["pos"]))))
        .collect();
    let live = a[4].get("live").and_then(Value::as_bool).unwrap_or(false);
    let near = pvp_captain_near(live, helm.as_ref(), &peers, |id| id != "x");
    let helm = helm.map(|h| json!({ "hl": h.hl, "u": h.u, "t": h.t, "h": h.h, "wrecked": h.wrecked, "pos": h.pos }));
    json!({ "helm": helm, "struck": struck, "wreck": wreck, "taken": taken, "near": near })
}

fn peer_hulls(a: &[Value]) -> Value {
    let names: Vec<(String, Option<String>)> = a[0]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| (b[0].as_str().unwrap().to_string(), b[1].as_str().map(String::from)))
        .collect();
    let id_of = |n: &str| -> Option<u64> {
        match n {
            "gone" => Some(98),
            _ => names.iter().position(|b| b.0 == n).map(|i| i as u64),
        }
    };
    let boat = |i: usize| HullBoat { id: i as u64, peer_key: names[i].1.clone() };
    let mine: Vec<HullBoat> = (0..2).map(boat).collect();
    // the last boat is a peer's gone from the pool's lists (the deck may still name her)
    let peers: Vec<HullBoat> = (2..names.len() - 1).map(boat).collect();
    let others = [boat(names.len() - 1)];
    let frames = &cases("c_naval.json").into_iter().find(|c| c[0] == "peerHulls").unwrap()[2];
    let cache: RefCell<HashMap<u64, Option<[f64; 4]>>> = RefCell::new(HashMap::new());
    let mut latch = HullLatch::new();
    let mut out = Vec::new();
    for fr in frames.as_array().unwrap() {
        let poses = fr["poses"].as_array().unwrap();
        let plan_of = |b: u64| -> Option<HullPlan> {
            let p = poses.get(b as usize)?;
            if p["on"] != true {
                return None;
            }
            let m: [f64; 16] = std::array::from_fn(|i| f(&p["m"][i]));
            let local = *cache.borrow_mut().entry(b).or_insert_with(|| {
                let inv: [f64; 16] = std::array::from_fn(|i| f(&p["inv"][i]));
                let mut pts = Vec::new();
                for c in p["box"].as_array().unwrap() {
                    if c[0] == true {
                        continue;
                    }
                    let (ce, sz) = (&c[1], &c[2]);
                    let h = [f(&sz["x"]).abs() / 2.0, f(&sz["y"]).abs() / 2.0, f(&sz["z"]).abs() / 2.0];
                    for i in 0..8 {
                        let corner = [
                            f(&ce["x"]) + if i & 1 != 0 { h[0] } else { -h[0] },
                            f(&ce["y"]) + if i & 2 != 0 { h[1] } else { -h[1] },
                            f(&ce["z"]) + if i & 4 != 0 { h[2] } else { -h[2] },
                        ];
                        pts.push(pose_point(&m, corner));
                    }
                }
                hull_local_box(&inv, &pts)
            });
            local.map(|l| hull_plan(&l, &m))
        };
        let meet = fr["meet"].as_bool().unwrap();
        if let Some(p) = fr["press"].as_str() {
            latch.deck_pressed(id_of(p));
        } else if fr["press"].is_null() {
            latch.deck_pressed(None);
        }
        let deck = fr["deck"].as_str().and_then(id_of);
        let feet = fr["feet"].as_array().map(|_| v3(&fr["feet"]));
        let mut boats: Vec<u64> = (0..names.len() as u64).collect();
        boats.push(99);
        let stood = latch.hulls_stood(&boats, deck, feet, &mine, &peers, &others, &plan_of, meet);
        let name = |b: u64| if b == 99 { "sea0".to_string() } else { names[b as usize].0.clone() };
        let passes: Vec<String> = (0..names.len() as u64).filter(|b| latch.hull_passes_my_deck(*b)).map(name).collect();
        let peer_ids: Vec<u64> = peers.iter().map(|p| p.id).collect();
        let sweep: Vec<Value> = [Some(1u64), Some(2), None]
            .into_iter()
            .filter(|r| peer_hull_sweep_keeps(meet, *r, &peer_ids))
            .map(|r| json!(r.map(name)))
            .collect();
        let mut want = fr.clone();
        let o = want.as_object_mut().unwrap();
        o.insert("stood".into(), json!(stood.into_iter().map(name).collect::<Vec<_>>()));
        o.insert("passes".into(), json!(passes));
        o.insert("sweep".into(), json!(sweep));
        out.push(want);
    }
    Value::Array(out)
}

#[test]
fn rams_match_the_js() {
    check("c_naval_rams.json", 6, |name, a| match name {
        "navalRams" => rams(a),
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn pvp_and_hulls_match_the_js() {
    check("c_naval.json", 61, |name, a| match name {
        "navalPvp" => pvp(a),
        "peerHulls" => peer_hulls(a),
        _ => panic!("unknown case {name}"),
    });
}
