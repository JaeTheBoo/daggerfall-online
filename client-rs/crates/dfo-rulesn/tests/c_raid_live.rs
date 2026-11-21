//! The raid foes this session stood, against the JS (conformance/dfo-rulesn/c_raid_live.mjs).
mod common;

use std::cell::RefCell;
use std::collections::HashMap;

use common::{check, f};
use dfo_rulesn::raid_live::{FoeNow, OwnFoe, RaidLive};
use serde_json::{json, Value};

#[test]
fn raid_live_matches_js() {
    check("c_raid_live.json", 60, |_, a| {
        let mut live = RaidLive::default();
        let mut own: Vec<OwnFoe> = Vec::new();
        let foes: RefCell<HashMap<u64, FoeNow>> = RefCell::default();
        let mut pilot: Option<String> = None;
        let mut out = Vec::new();
        for op in a[0].as_array().unwrap() {
            let id = || op[1].as_u64().unwrap();
            let now = |u: u64| foes.borrow().get(&u).copied().unwrap_or_default();
            match op[0].as_str().unwrap() {
                "own" => {
                    foes.borrow_mut().insert(id(), FoeNow::default());
                    own.push(OwnFoe {
                        foe: id(),
                        key: op[2].as_str().map(String::from),
                        staff_boss: op[3] == true,
                        raid_leader: op[4] == true,
                    });
                }
                "drop" => own.retain(|o| o.foe != id()),
                "fall" => {
                    foes.borrow_mut().insert(id(), FoeNow { dead: true, corpse: op[2] == true });
                }
                "frame" => {
                    live.frame(
                        f(&op[1]),
                        &own,
                        now,
                        |_| true,
                        |u| {
                            foes.borrow_mut().entry(u).or_default().dead = true;
                        },
                    );
                }
                "cleared" => live.pool_cleared(now),
                "pilot" => pilot = op[1].as_str().map(String::from),
                _ => pilot = None,
            }
            let list: Vec<Value> = live
                .live
                .iter()
                .map(|e| json!([e.foe, e.key, e.kind, e.boss, e.leader, e.routed, e.counted]))
                .collect();
            let now = |u: u64| foes.borrow().get(&u).copied().unwrap_or_default();
            out.push(json!([list, live.staff_pilot_boss(pilot.as_deref(), now)]));
        }
        Value::Array(out)
    });
}
