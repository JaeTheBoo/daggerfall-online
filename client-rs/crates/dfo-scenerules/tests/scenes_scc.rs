//! Flagged-back gate and deep rules against the JS: conformance/fixtures/scenerules/scenes_scc.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::scenes::deep_water::{deep_max_live_near, stands_the_deep};
use dfo_scenerules::scenes::gate::stand_in::*;
use dfo_sea::wire::PeerFeet;
use serde_json::{json, Value};

fn v3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}

fn view(s: &StandIn) -> Value {
    let crystal = s.crystal.is_some();
    json!({
        "name": s.name, "armor": num(s.armor), "armorValues": vec![num(s.armor); 7], "whole": num(s.whole),
        "health": num(s.whole), "minMetalToHit": 0, "skills": if s.skills_none { json!(0) } else { Value::Null },
        "crystal": if crystal { json!(true) } else { Value::Null },
        "crystalC": s.crystal.flatten().map_or(Value::Null, num), "hostI": s.host_i.map_or(Value::Null, num),
        "pacifyImmune": true, "spareGear": true, "relayHealth": true,
    })
}

#[test]
fn scenes_scc_matches_js() {
    check("scenes_scc.json", 130, |name, a| match name {
        "wholes" => json!([num(stand_in_whole()), num(eg_stand_in_whole()), BOSS_ARMOR, CRYSTAL_ARMOR]),
        "blowCap" => {
            // the host's Number() of its owner's reader: none, a throw, null (0), a number, a numeric string
            let bx = match &a[0] {
                Value::Null => None,
                Value::String(s) if s == "throw" => None,
                Value::String(s) if s == "fn-null" => Some(0.0),
                v => Some(f(v)),
            };
            num(stand_in_blow_cap(bx, f(&a[1])))
        }
        "standIn" => {
            let name = a[1].as_str().unwrap_or("");
            let opt = |v: &Value| v.as_f64();
            view(&match a[0].as_str().unwrap() {
                "boss" => boss_stand_in(name),
                "crystal" => crystal_stand_in(opt(&a[2])),
                "host" => host_stand_in(name, opt(&a[2])),
                "breach" => breach_stand_in(boss_stand_in(name)),
                k => panic!("{k}"),
            })
        }
        "bossReach" => {
            let (p, d) = boss_reach(v3(&a[0]).unwrap(), v3(&a[1]).unwrap(), f(&a[2]), f(&a[3]));
            json!([p.map(num), num(d)])
        }
        "standsTheDeep" => {
            let peers: Vec<PeerFeet> = a[2]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| PeerFeet { id: p["id"].as_str().unwrap().into(), feet: v3(&p["feet"]).unwrap() })
                .collect();
            json!(stands_the_deep(a[0].as_str(), v3(&a[1]), &peers, a[3] == json!(true)))
        }
        "maxLiveNear" => num(deep_max_live_near(f(&a[0]), f(&a[1]))),
        k => panic!("unknown case {k}"),
    });
}
