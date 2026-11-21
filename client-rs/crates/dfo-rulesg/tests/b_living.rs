//! The living world's rule files against the JS (conformance/rulesg/b_living.mjs).
mod common;

use std::collections::HashMap;

use common::{cases, check, f};
use serde_json::{json, Value};

use dfo_items::{Item, ItemRules, Rri};
use dfo_loot::generate::{Gen, Shelf};
use dfo_rulesg::living_watch::{watch_step, Resident, Turned, WatchDeed, WatchGuard};
use dfo_rulesg::remains_goods::{remains_goods, FallenResident};
use dfo_rulesg::road_strike::{strike_road, RoadStrike};
use dfo_rulesg::trouble_foes::{trouble_foes, TroubleAsk};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

fn resident(id: &str) -> Resident {
    Resident { id: id.into(), guard: id != "r2" }
}

fn watch(a: &[Value]) -> Value {
    let (script, plan, homes) = (a[0].as_array().unwrap(), &a[1], &a[2]);
    let waits = f(&a[3]) as usize;
    let home = |r: &str| homes[r].as_str().map(String::from);
    let mut known: Vec<WatchGuard<String>> = Vec::new();
    let mut turned: Vec<Turned<String>> = Vec::new();
    let mut beats = Vec::new();
    let mut step = |standing: &[u64], deaths: &Value, resolvable: &[String], known: &mut Vec<WatchGuard<String>>| {
        for (id, d) in deaths.as_object().unwrap() {
            let g = known.iter_mut().find(|g| g.id.to_string() == *id).unwrap();
            g.dead = true;
            g.corpse = d[0].as_bool().unwrap();
            g.killed_by_player = d[1] == "player";
        }
        for &id in standing {
            if !known.iter().any(|g| g.id == id) {
                let p = &plan[id.to_string()];
                let r = p[0].as_str().unwrap();
                let from = if p[1].as_bool().unwrap() {
                    (r.to_string(), Some(resident(r)), home(r))
                } else {
                    (r.to_string(), None, None)
                };
                let feet = [id as f64 * 10.0, 1.0, -(id as f64) * 1000.0];
                known.push(WatchGuard {
                    id,
                    standing: true,
                    living_from: Some(from),
                    followed: false,
                    dead: false,
                    corpse: false,
                    killed_by_player: false,
                    feet: Some(feet),
                });
            }
        }
        // the standing guards in the host's order, then the gone ones
        let mut guards: Vec<WatchGuard<String>> = standing
            .iter()
            .map(|id| {
                let mut g = known.iter().find(|g| g.id == *id).unwrap().clone();
                g.standing = true;
                g
            })
            .collect();
        guards.extend(known.iter().filter(|g| !standing.contains(&g.id)).cloned().map(|mut g| {
            g.standing = false;
            g
        }));
        let deeds = watch_step(
            &mut turned,
            &mut guards,
            |id| resolvable.iter().any(|r| r == id).then(|| (home(id).unwrap(), resident(id))),
            |t, feet| feet.map(|ft| [ft[0] - if t == "A" { 100.0 } else { 200.0 }, ft[1], ft[2]]),
        );
        for g in guards {
            let k = known.iter_mut().find(|k| k.id == g.id).unwrap();
            k.followed = g.followed;
        }
        beats.push(Value::Array(
            deeds
                .into_iter()
                .map(|d| match d {
                    WatchDeed::Lend { town, res } => json!(["lend", town, res.id]),
                    WatchDeed::Slain { town, res, pos } => json!(["slain", town, res.id, pos]),
                    WatchDeed::Killed { town, res, pos } => json!(["killed", town, res.id, pos]),
                    WatchDeed::Back { town, res } => json!(["back", town, res.id]),
                })
                .collect(),
        ));
    };
    for b in script {
        let standing: Vec<u64> = b[0].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
        let res: Vec<String> = b[2].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
        step(&standing, &b[1], &res, &mut known);
    }
    for _ in 0..waits {
        step(&[4, 7], &json!({}), &[], &mut known);
    }
    json!({ "beats": beats, "left": turned.iter().map(|w| w.guard).collect::<Vec<_>>() })
}

fn road(a: &[Value]) -> Value {
    let seats: Vec<([f64; 3], &Value)> = a[3].as_array().unwrap().iter().map(|s| (v3(&s[0]), &s[1])).collect();
    let feet: Vec<[f64; 3]> = seats.iter().map(|s| s.0).collect();
    let wall = f(&a[4]);
    let got = strike_road(
        a[0].as_bool().unwrap(),
        v3(&a[1]),
        v3(&a[2]),
        &feet,
        |_, _, _| wall,
        |i| seats[i].1["spared"].as_bool().unwrap(),
        |i| seats[i].1["ok"].as_bool().unwrap(),
    );
    match got {
        RoadStrike::Missed => json!({ "got": "missed", "blood": [] }),
        RoadStrike::Spared => json!({ "got": "spared", "blood": [] }),
        RoadStrike::Struck { at, .. } => json!({ "got": "struck", "blood": [at] }),
    }
}

fn trouble(a: &[Value]) -> Value {
    let q = &a[0];
    let ask = TroubleAsk {
        climate_index: f(&q["climateIndex"]),
        px: opt(&q["px"]),
        py: opt(&q["py"]),
        dungeon_type: opt(&q["dungeonType"]),
        minute: f(&q["minute"]),
        level: f(&q["level"]),
        size: f(&q["size"]),
    };
    let bands = &cases("b_living.json").into_iter().find(|c| c[0] == "faunaBands").unwrap()[2];
    let fauna_at = |px: f64, py: f64| {
        bands
            .as_array()
            .unwrap()
            .iter()
            .find(|b| opt(&b[0]) == Some(px) && opt(&b[1]) == Some(py))
            .and_then(|b| b[2].as_array().map(|x| [0, 1, 2].map(|i| x[i].as_i64().unwrap())))
    };
    let rolls: Vec<f64> = a[1].as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    let mut roll = || {
        i += 1;
        rolls.get(i - 1).copied().unwrap_or(0.0)
    };
    json!(trouble_foes(&ask, fauna_at, &mut roll))
}

fn gen(on: bool) -> Gen {
    let state = &cases("b_living.json").into_iter().find(|c| c[0] == "lootState").unwrap()[2];
    let mut g = Gen::new(ItemRules::new(Rri::default()));
    g.customs = serde_json::from_value::<HashMap<String, Vec<i64>>>(state["customs"].clone()).unwrap();
    g.shelf = Shelf { ids: state["bookIds"].as_array().unwrap().iter().map(f).collect(), prices: HashMap::new() };
    g.loot_rebalance = on;
    g.condition_based_prices = on;
    g
}

fn remains(a: &[Value], gens: &[Gen; 2]) -> Value {
    if !a[4].as_bool().unwrap() {
        return Value::Null; // no corpse picture: nothing is laid
    }
    let r = &a[1];
    let res = FallenResident {
        id: r["id"].as_str().unwrap().into(),
        name: r["name"].as_str().unwrap().into(),
        cls: r["cls"].as_i64().unwrap(),
        level: f(&r["level"]),
        female: r["sex"] == "female",
        town: f(&r["town"]),
        home: opt(&r["home"]),
    };
    let g = &gens[usize::from(!a[0].as_bool().unwrap())];
    Value::Array(remains_goods(g, &res, a[2].as_str(), a[3].as_str().unwrap()).iter().map(Item::to_value).collect())
}

#[test]
fn living_rules_match_the_js() {
    let gens = [gen(true), gen(false)];
    check("b_living.json", 340, |name, a| match name {
        "watchStep" => watch(a),
        "strikeRoad" => road(a),
        "troubleFoes" => trouble(a),
        "remainsGoods" => remains(a, &gens),
        "faunaBands" | "lootState" => cases("b_living.json").into_iter().find(|c| c[0] == name).unwrap()[2].clone(),
        _ => panic!("unknown case {name}"),
    });
}
