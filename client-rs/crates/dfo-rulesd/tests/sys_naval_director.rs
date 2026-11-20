//! src/systems/naval/navalDirector.js: the draws, weights, clocks, waters and scripted runs of the director, against the JS.

mod common;
mod netkit;

use dfo_motor::jsmath::floor;
use dfo_rulesd::systems::naval::director::{
    class_for, director_ships, encounter_classes, encounter_rng, faction_weights, seed_base_of, traffic_seconds,
    waters_of, weighted_pick, DirectorCtx, Ether, NavalDirector, SeaEntry, SeaShip,
};
use dfo_sea::js::Mulberry32;
use netkit::{b, f, st};
use serde_json::{json, Value};

fn p3(v: &Value) -> [f64; 3] {
    [common::f(&v[0]), common::f(&v[1]), common::f(&v[2])]
}
fn ship(v: &Value) -> SeaShip {
    SeaShip {
        id: v["id"].clone(),
        pos: p3(&v["pos"]),
        class_id: v["classId"].as_str().unwrap_or("").into(),
        engaged: v["engaged"].as_bool().unwrap_or(false),
        afloat: v["afloat"].as_bool(),
        theirs: v["theirs"].as_bool().unwrap_or(false),
        berthed: v["berthed"].as_bool().unwrap_or(false),
    }
}
fn ship_json(s: &SeaShip) -> Value {
    json!({ "id": s.id, "engaged": s.engaged, "theirs": s.theirs, "berthed": s.berthed })
}
fn open_water(x: f64, z: f64, hull: i64) -> bool {
    (floor(x / 97.0) + floor(z / 89.0) + hull as f64).abs() % 3.0 != 0.0
}
fn num_or(v: &Value, d: f64) -> f64 {
    if v.is_null() {
        d
    } else {
        common::f(v)
    }
}

fn run(seed: f64, steps: &[Value]) -> Value {
    let mut d = NavalDirector::new();
    let mut die = Mulberry32::new(seed as u32);
    let mut random = move || die.next_f64();
    let mut outs = Vec::new();
    for s in steps {
        let c = &s["ctx"];
        if c["reset"].as_bool() == Some(true) {
            d.reset();
        }
        let ether = c["ether"].as_object().map(|e| Ether {
            band_id: e["band"]["id"].as_str().unwrap().into(),
            band_level: e["band"]["level"].as_f64(),
            band_pirate: e["band"]["pirate"].as_f64(),
            legend: e["legend"]
                .as_object()
                .map(|l| (l["id"].as_str().unwrap().to_string(), l["classId"].as_str().unwrap().to_string())),
        });
        let ctx = DirectorCtx {
            density: num_or(&c["density"], 0.0),
            player: p3(&c["player"]),
            players: c["players"].as_array().map(|a| a.iter().map(p3).collect()).unwrap_or_default(),
            level: c["level"].as_f64(),
            ships: c["ships"].as_array().map(|a| a.iter().map(ship).collect()).unwrap_or_default(),
            is_open_water: &open_water,
            near_port: c["nearPort"].as_bool().unwrap_or(false),
            deep: c["deep"].as_bool().unwrap_or(false),
            notoriety: num_or(&c["notoriety"], 0.0),
            seed_base: common::f(&c["seedBase"]),
            sea_y: c["seaY"].as_f64(),
            distress: c["distress"].as_array().map(|_| p3(&c["distress"])),
            relieving: c["relieving"].as_bool().unwrap_or(false),
            relief_sure: c["reliefSure"].as_bool().unwrap_or(false),
            ether,
            legends: c["legends"].as_array().map(|a| a.iter().map(|v| v.to_string()).collect()).unwrap_or_default(),
            real: c["real"].as_f64().unwrap_or(f64::NAN),
        };
        outs.push(serde_json::to_value(d.step(common::f(&s["dt"]), &ctx, &mut random)).unwrap());
    }
    d.set_count(d.count() + 0.7);
    json!({ "outs": outs, "count": d.count() })
}

#[test]
fn naval_director() {
    common::check("sys_naval_director.json", 500, |name, args| match name {
        "classFor" => json!(class_for(st(args, 0), f(args, 1), f(args, 2)).map(|c| c.id)),
        "encounterClasses" => {
            let mut die = Mulberry32::new(f(args, 2) as u32);
            let mut r = move || die.next_f64();
            json!(encounter_classes(st(args, 0), f(args, 1), &mut r).map(|p| [p.hunter.id, p.quarry.id]))
        }
        "weightedPick" => {
            let w: Vec<(String, f64)> = args[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| (e[0].as_str().unwrap().to_string(), common::f(&e[1])))
                .collect();
            let w: Vec<(&str, f64)> = w.iter().map(|(k, v)| (k.as_str(), *v)).collect();
            json!(weighted_pick(&w, f(args, 1)))
        }
        "factionWeights" => {
            json!(faction_weights(b(args, 0), f(args, 1), b(args, 2))
                .iter()
                .map(|(k, w)| json!([k, w]))
                .collect::<Vec<_>>())
        }
        "trafficSeconds" => {
            let real = netkit::a(args, 1).map_or(f64::NAN, common::f);
            let last = if args[2].is_null() { f64::NAN } else { f(args, 2) };
            common::num(traffic_seconds(f(args, 0), real, last))
        }
        "watersOf" => json!(waters_of(b(args, 0), if args[1].is_null() { f64::NAN } else { f(args, 1) })),
        "seedBaseOf" => json!(seed_base_of(f(args, 0), f(args, 1), f(args, 2), f(args, 3))),
        "encounterRng" => {
            let mut r = encounter_rng(f(args, 0));
            json!([r.next_f64(), r.next_f64(), r.next_f64()])
        }
        "directorShips" => {
            let mut ships: Vec<SeaShip> = args[0].as_array().unwrap().iter().map(ship).collect();
            let entries = args[1].clone();
            let entry_of = |id: &Value| {
                let e = entries.get(id.as_str()?)?;
                Some(SeaEntry {
                    fisher_class: e["fisherClass"].as_bool().unwrap_or(false),
                    fisher: e["fisher"].as_bool().unwrap_or(false),
                    target: Some(e["target"].clone()).filter(|t| !t.is_null()),
                })
            };
            director_ships(&mut ships, &entry_of);
            // the JS answers its own objects, unknown fields and all: compare the ones it sets
            json!(ships.iter().map(ship_json).collect::<Vec<_>>())
        }
        "run" => run(f(args, 0), args[1].as_array().unwrap()),
        _ => panic!("unknown case {name}"),
    });
}
