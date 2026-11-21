//! src/systems/travel/regionChase.js, src/systems/travel/freePull.js, src/systems/travel/pastBayTravel.js, src/systems/travel/journeyLine.js and src/systems/travel/seaAsk.js against the JS:
//! conformance/fixtures/rulesc/a_travel_bits.json.

mod common;

use std::collections::{BTreeSet, HashMap};

use common::{f, num};
use dfo_rulesc::systems::travel::free_pull::{self as fp, PullGround};
use dfo_rulesc::systems::travel::journey_bits as jb;
use dfo_rulesc::systems::travel::region_chase as rc;
use serde_json::{json, Value};

struct Ground;

impl PullGround for Ground {
    fn is_water(&self, x: i64, y: i64) -> bool {
        (x * 7 + y * 3) % 17 == 0
    }
    fn open_blocked(&self, ax: i64, _ay: i64, _bx: i64, by: i64, peak: bool) -> bool {
        ((ax + by) % 13 == 0) != peak
    }
    fn peak_at(&self, x: i64, y: i64) -> bool {
        (x + y) % 5 == 0
    }
}

fn list(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

#[test]
fn travel_bits() {
    common::check("a_travel_bits.json", 110, |name, a| match name {
        "consts" => json!([rc::TRAV_BAND_HOLD_MS, rc::REGION_BANDS_NEAR_PX, rc::REGION_RAIDERS_NEAR_PX]),
        "regionChaseWords" => rc::region_chase_words(&list(&a[0]), &list(&a[1]), f(&a[2]), f(&a[3])),
        "regionChaseHeard" => {
            let me = (!a[1].is_null()).then(|| (f(&a[1]["x"]), f(&a[1]["y"])));
            rc::region_chase_heard(&a[0], me).unwrap_or(Value::Null)
        }
        "regionChaseWithdraw" => {
            let mut peers: HashMap<String, rc::PeerChase> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| {
                    let p = rc::PeerChase { from: e[1]["from"].as_str().unwrap().into(), hold: f(&e[1]["hold"]) };
                    (e[0].as_str().unwrap().to_string(), p)
                })
                .collect();
            let keep: Option<BTreeSet<String>> =
                a[2].as_array().map(|k| k.iter().map(|s| s.as_str().unwrap().to_string()).collect());
            rc::region_chase_withdraw(&mut peers, a[1].as_str().unwrap(), keep.as_ref());
            let order: Vec<&str> = a[0].as_array().unwrap().iter().map(|e| e[0].as_str().unwrap()).collect();
            json!(order.into_iter().filter(|k| peers.contains_key(*k)).collect::<Vec<_>>())
        }
        "freePull" => {
            let px: Vec<fp::Px> =
                a[0].as_array().unwrap().iter().map(|p| (f(&p["x"]) as i64, f(&p["y"]) as i64)).collect();
            let kinds: Vec<&str> = a[1].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
            fp::free_pull(&px, &kinds, &Ground)
                .map_or(Value::Null, |k| Value::Array(k.iter().map(|(x, y)| json!({ "x": x, "y": y })).collect()))
        }
        "pastBay" => json!([jb::past_bay_journey(&json!({ "ok": false, "text": "no" })), jb::teleport_journey()]),
        "journeyLineNow" => {
            let ap = (!a[0].is_null()).then_some(&a[0]);
            jb::journey_line_now(ap, f(&a[1]) as usize).map_or(Value::Null, |v| json!(v))
        }
        "journeyLineNowThrows" => Value::Null,
        "tvMooredDry" => {
            let m = (!a[0].is_null()).then_some(&a[0]);
            let kinds: Option<Vec<&str>> = a[1].as_array().map(|k| k.iter().map(|s| s.as_str().unwrap()).collect());
            match jb::tv_moored_dry(m, kinds.as_deref()) {
                jb::MooredDry::Replan => json!("replan"),
                jb::MooredDry::Keep => Value::Null,
            }
        }
        "tvSeaAsk" => jb::tv_sea_ask((!a[0].is_null()).then_some(&a[0]), &a[1]),
        _ => {
            let _ = num(0.0);
            panic!("unknown case {name}")
        }
    });
}
