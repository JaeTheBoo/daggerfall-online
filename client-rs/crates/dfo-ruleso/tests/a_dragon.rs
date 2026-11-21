//! src/systems/dragon/dragonSite.js dragonSiteOf and createDragonSites against the JS (conformance/dfo-ruleso/a_dragon.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_events::dragon::law::Omen;
use dfo_events::dragon::site::{dragon_site_of, DragonSite, SiteAnswer};
use dfo_ruleso::dragon_sites::{bay_ground, theatre_ground, DragonSites};
use dfo_trades::pass::world::{BayScan, TheatreScan};

fn pairs(v: &Value) -> Vec<(i64, Vec<i64>)> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| (r[0].as_i64().unwrap(), r[1].as_array().unwrap().iter().filter_map(Value::as_i64).collect()))
        .collect()
}
fn bay_scan(v: &Value) -> Option<BayScan> {
    v.as_object()?;
    Some(BayScan {
        by_region: pairs(&v["byRegion"]),
        towns: v["towns"].as_array().unwrap().clone(),
        town_at: v["townAt"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, i)| (k.parse().unwrap(), i.as_u64().unwrap() as usize))
            .collect(),
    })
}
fn theatre_scan(v: &Value) -> Option<TheatreScan> {
    v.as_object()?;
    Some(TheatreScan {
        theatre: 0,
        by_area: pairs(&v["byArea"]),
        towns: v["towns"].as_array().unwrap().clone(),
        town_of: v["townOf"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (r[0].as_i64().unwrap(), r[1].as_u64().unwrap() as usize))
            .collect(),
    })
}
fn omen(v: &Value) -> Omen {
    Omen { w: f(&v["w"]), s: f(&v["s"]) }
}
fn site_json(s: &DragonSite) -> Value {
    json!({"w": num(s.w), "px": num(s.px), "py": num(s.py), "sx": num(s.sx), "sz": num(s.sz), "near": s.near})
}

#[test]
fn dragon_sites() {
    check("a_dragon.json", 300, |name, a| match name {
        "dragonSiteOf" => {
            let (bay, g) = (bay_scan(&a[1]), theatre_scan(&a[2]));
            let mut asked = Value::Null;
            let site = dragon_site_of(omen(&a[0]), &mut || bay.as_ref().map(bay_ground), &mut |x0, y0, side| {
                asked = json!([num(x0), num(y0), num(side)]);
                g.as_ref().map(theatre_ground)
            });
            let site = match site {
                SiteAnswer::Site(s) => site_json(&s),
                SiteAnswer::NotYet => Value::Null,
                SiteAnswer::NoGround => json!(false),
            };
            json!({"site": site, "asked": asked})
        }
        "createDragonSites" => {
            let pool: Vec<Omen> = a[0].as_array().unwrap().iter().map(omen).collect();
            let scans: Vec<(BayScan, TheatreScan)> = a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| (bay_scan(&s["bay"]).unwrap(), theatre_scan(&s["ground"]).unwrap()))
                .collect();
            let mut sites = DragonSites::new(5000.0);
            let mut now = 1000.0;
            let mut out = Vec::new();
            for op in a[2].as_array().unwrap() {
                now += f(&op["dt"]);
                let (bay_on, ground_on, pick) =
                    (op["bayOn"] == json!(true), op["groundOn"] == json!(true), op["pick"].as_u64().unwrap() as usize);
                let asks = std::cell::Cell::new(0);
                let got = sites.of(
                    pool[pick],
                    now,
                    &mut || {
                        asks.set(asks.get() + 1);
                        bay_on.then(|| scans[pick].0.clone())
                    },
                    &mut |_, _, _| {
                        asks.set(asks.get() + 1);
                        ground_on.then(|| scans[pick].1.clone())
                    },
                );
                out.push(json!({"got": got.as_ref().map_or(Value::Null, site_json), "asked": asks.get()}));
            }
            Value::Array(out)
        }
        other => panic!("no case {other}"),
    });
}
