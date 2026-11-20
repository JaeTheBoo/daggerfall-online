//! The small sea rules against the JS: conformance/fixtures/sysb/naval_rules.json.

mod common;

use std::collections::{HashMap, HashSet};

use common::{check, f, num};
use dfo_items::item::Item;
use dfo_sea::ballistics::OrientedBox;
use dfo_sysb::naval::*;
use serde_json::{json, Value};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn obox(v: &Value) -> OrientedBox {
    OrientedBox { c: v3(&v["c"]), ax: v3(&v["ax"]), ay: v3(&v["ay"]), az: v3(&v["az"]), h: v3(&v["h"]) }
}
fn box_json(b: &OrientedBox) -> Value {
    let a = |x: [f64; 3]| json!([num(x[0]), num(x[1]), num(x[2])]);
    json!({ "c": a(b.c), "ax": a(b.ax), "ay": a(b.ay), "az": a(b.az), "h": a(b.h) })
}
fn opt_v3(v: &Value) -> Option<[f64; 3]> {
    v.is_array().then(|| v3(v))
}
fn items(v: &Value) -> Vec<Item> {
    v.as_array().map(|a| a.iter().filter_map(Item::from_value).collect()).unwrap_or_default()
}
fn opt_str(v: &Value) -> Option<&str> {
    v.as_str()
}
fn sea_a(x: f64, y: f64) -> bool {
    (((x * 31.0 + y * 17.0) % 11.0) + 11.0) % 11.0 > 1.0
}
fn sea_b(x: f64, _y: f64) -> bool {
    x > 1205.0 || _y < -3.0
}

#[test]
fn naval_rules_match_js() {
    let w = dfo_society::guild_words::English;
    check("naval_rules.json", 1500, |name, a| match name {
        "sharedSea" => {
            let peers: Vec<_> =
                a[0].as_array().unwrap().iter().map(|p| p.get("feet").filter(|x| x.is_array()).map(v3)).collect();
            json!(sea_clock::shared_sea(&peers, v3(&a[1]), f(&a[2])))
        }
        "seaSeconds" => num(sea_clock::sea_seconds(f(&a[0]), f(&a[1]), a[2].as_bool().unwrap())),
        "asleepHour" => json!(ship_watch::asleep_hour(f(&a[0]))),
        "runsDark" => json!(ship_watch::runs_dark(opt_str(&a[0]), opt_str(&a[1]), a[2].as_bool().unwrap())),
        "lampSize" => num(ship_watch::lamp_size(f(&a[0]))),
        "lampAlpha" => num(ship_watch::lamp_alpha(f(&a[0]))),
        "lampPoints" => json!(ship_watch::lamp_points(a[0].as_array().unwrap())),
        "jobDueDay" => num(sea_contracts::job_due_day(a[0].as_str().unwrap(), a[1].as_str().unwrap())),
        "taskInTerm" => json!(sea_contracts::task_in_term(a[0].as_array().unwrap(), f(&a[1]))),
        "contractsOpen" => {
            let rows =
                |v: &Value| v.as_array().unwrap().iter().map(|r| r.as_array().unwrap().clone()).collect::<Vec<_>>();
            json!(sea_contracts::contracts_open(&rows(&a[0]), &rows(&a[1]), f(&a[2])))
        }
        "contractsFull" => json!(sea_contracts::contracts_full_text(&w)),
        "ramContact" => {
            let b = &a[0];
            let rb = naval_ram::RamBox { c: v3(&b["c"]), ax: v3(&b["ax"]), az: v3(&b["az"]), h: v3(&b["h"]) };
            match naval_ram::ram_contact(&rb, v3(&a[1]), f(&a[2])) {
                None => Value::Null,
                Some((side, n)) => json!({ "side": side, "normal": [num(n[0]), num(n[1]), num(n[2])] }),
            }
        }
        "ramClosing" => {
            let ways: Vec<_> = a[0].as_array().unwrap().iter().map(v3).collect();
            num(naval_ram::ram_closing(&ways, v3(&a[1]), v3(&a[2])))
        }
        "ramBlow" => {
            num(naval_ram::ram_blow(f(&a[0]), a[1].as_bool().unwrap(), f(&a[2]), f(&a[3]), a[4].as_bool().unwrap()))
        }
        "ramRoom" => num(naval_ram::ram_room(f(&a[0]), f(&a[1]))),
        "recoilRoom" => num(naval_ram::recoil_room(f(&a[0]), f(&a[1]))),
        "ramLine" => num(naval_ram::ram_line(f(&a[0]))),
        "recoilShare" => num(naval_ram::recoil_share(a[0].as_bool().unwrap())),
        "ramPaid" => num(naval_ram::ram_paid(f(&a[0]), f(&a[1]), f(&a[2]))),
        "ramMenSaid" => num(naval_ram::ram_men_said(f(&a[0]))),
        "ramMen" => num(naval_ram::ram_men(f(&a[0]), f(&a[1]), f(&a[2]))),
        "ledHulls" => {
            Value::Array(sea_clearance::led_hulls(&obox(&a[0]), opt_v3(&a[1])).iter().map(box_json).collect())
        }
        "hullAlong" => {
            let bs: Vec<_> = a[4].as_array().unwrap().iter().map(obox).collect();
            num(sea_clearance::hull_along(v3(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), &bs, f(&a[5])))
        }
        "seaAlong" | "seaAhead" => {
            let hs: Vec<sea_clearance::SeaHull> =
                a[0].as_array().unwrap().iter().map(|h| (obox(&h[0]), opt_v3(&h[1]))).collect();
            // the JS host lists the sea's ships (under way) first, then my boats (lying still)
            let mut ordered: Vec<_> = hs.iter().filter(|h| h.1.is_some()).cloned().collect();
            ordered.extend(hs.iter().filter(|h| h.1.is_none()).cloned());
            let (p, dx, dz, far) = (v3(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]));
            if name == "seaAlong" {
                num(sea_clearance::sea_along(&ordered, p, dx, dz, far))
            } else {
                let (d, way) = sea_clearance::sea_ahead(&ordered, p, dx, dz, far);
                json!([num(d), num(way)])
            }
        }
        "raiderClassOf" => json!(naval_raiders::raider_class_of(f(&a[0]), f(&a[1]))),
        "raiderPlan" => {
            let raiders = [
                (11.0, [100.0, 0.0, 100.0]),
                (22.0, [1100.0, 0.0, 0.0]),
                (33.0, [0.0, 0.0, 1300.0]),
                (44.0, [-50.0, 0.0, 20.0]),
                (55.0, [900.0, 0.0, 900.0]),
            ]
            .iter()
            .enumerate()
            .map(|(i, (s, p))| naval_raiders::Raider { id: format!("r{}", i + 1), seed: *s, pos: *p })
            .collect::<Vec<_>>();
            let stood: Vec<_> = a[2]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| {
                    let s = &e[1];
                    (
                        e[0].as_str().unwrap().to_string(),
                        naval_raiders::Stood {
                            pos: v3(&s["pos"]),
                            engaged: s["engaged"].as_bool().unwrap_or(false),
                            boarding: s["boarding"].as_bool().unwrap_or(false),
                        },
                    )
                })
                .collect();
            let peers: Vec<f64> = a[3].as_array().unwrap().iter().map(f).collect();
            let spent: HashSet<String> = a[4].as_array().unwrap().iter().map(|s| s.as_str().unwrap().into()).collect();
            let held: HashMap<String, String> = a[5]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| (e[0].as_str().unwrap().into(), e[1].as_str().unwrap().into()))
                .collect();
            let (stand, drop) =
                naval_raiders::raider_plan(&raiders, v3(&a[0]), a[1].as_str().unwrap(), &stood, &peers, &spent, &held);
            json!({ "stand": stand, "drop": drop })
        }
        "chartAboard" => match treasure_charts::chart_aboard(
            opt_str(&a[0]),
            a[1].as_bool().unwrap(),
            f(&a[2]),
            a[3].as_bool().unwrap(),
        ) {
            Some(s) => json!(s),
            None => Value::Null,
        },
        "compassWords" => json!(treasure_charts::compass_words(f(&a[0]), f(&a[1]))),
        "leaguesWords" => json!(treasure_charts::leagues_words(f(&a[0]))),
        "chartSite" => {
            let ports: Vec<_> = a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| treasure_charts::ChartPort {
                    name: p["name"].as_str().unwrap().into(),
                    px: f(&p["px"]),
                    py: f(&p["py"]),
                })
                .collect();
            let sea: &dyn Fn(f64, f64) -> bool = match a[2].as_str().unwrap() {
                "A" => &sea_a,
                "B" => &sea_b,
                _ => &|_, _| false,
            };
            match treasure_charts::chart_site(f(&a[0]), &ports, sea) {
                None => Value::Null,
                Some(s) => {
                    json!({ "id": s.id, "seed": s.seed, "px": num(s.px), "py": num(s.py), "near": s.near, "words": s.words })
                }
            }
        }
        "isChart" => json!(treasure_charts::is_chart(a[0].as_f64())),
        "storesIn" => num(naval_stores::stores_in(&items(&a[0]))),
        "spendStore" => {
            let mut l = items(&a[0]);
            let had = naval_stores::spend_store(&mut l);
            json!([had, l])
        }
        "navalLootWorth" => {
            let l: Vec<Option<Item>> = a[0].as_array().unwrap().iter().map(Item::from_value).collect();
            num(naval_transfer::naval_loot_worth(&l, &|it| it.num_or_nan("value")))
        }
        "seaHolds" => {
            let mut h = sea_hold_guard::SeaHolds::load(None);
            let uid = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
            Value::Array(
                a[0].as_array()
                    .unwrap()
                    .iter()
                    .map(|op| match op[0].as_str().unwrap() {
                        "shut" => {
                            h.shut(uid(&op[1]), f(&op[2]));
                            Value::Null
                        }
                        "open" => {
                            h.open(uid(&op[1]));
                            Value::Null
                        }
                        _ => json!(h.is_shut(uid(&op[1]), f(&op[2]))),
                    })
                    .collect(),
            )
        }
        "seaHoldShutText" => json!(sea_hold_guard::sea_hold_shut_text(&w)),
        "shipNameBank" => match ship_name_bank::ship_name_bank(f(&a[0]), f(&a[1]), &|_| -7) {
            Some(b) => json!(b),
            None => Value::Null,
        },
        "seaWatersAt" => {
            let water = |x: f64, y: f64| (x * 3.0 + y * 5.0) % 7.0 != 0.0 && x > 20.0;
            let door = sea_waters::SeaDoor { ports: vec![(100.0, 100.0), (400.0, 50.0)], water: &water };
            let d = a[2].as_bool().unwrap().then_some(&door);
            match sea_waters::sea_waters_at(d, None, f(&a[0]), f(&a[1])) {
                None => Value::Null,
                Some(w) => json!({ "sea": w.sea, "w": num(w.w) }),
            }
        }
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn sea_holds_round_trip() {
    let mut h = sea_hold_guard::SeaHolds::load(Some(r#"{"5": 100, "x": 3, "6": "a", "7": 9}"#));
    assert!(h.is_shut(5.0, 50.0));
    assert_eq!(h.save(), r#"{"5":100,"7":9}"#);
}
