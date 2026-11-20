//! src/systems/searchables.js against the JS: conformance/fixtures/rulesf/s_searchables.json.

mod common;

use dfo_rulesf::systems::searchables::{self as s, Aabb, SearchKind, SearchLedger, SearchOutcome};
use serde_json::{json, Value};

fn v3(v: &Value) -> [f64; 3] {
    [common::f(&v[0]), common::f(&v[1]), common::f(&v[2])]
}

fn aabb(v: &Value) -> Option<Aabb> {
    v.is_object().then(|| Aabb { min: v3(&v["min"]), max: v3(&v["max"]) })
}

/// The recorded dice, replayed in order.
fn replay(v: &Value) -> impl FnMut() -> f64 {
    let rolls: Vec<f64> = v.as_array().unwrap().iter().map(common::f).collect();
    let mut i = 0;
    move || {
        i += 1;
        rolls[i - 1]
    }
}

fn kind(v: &Value) -> Option<SearchKind> {
    v.as_str().and_then(SearchKind::of)
}

fn key_of(k: Option<SearchKind>) -> Value {
    k.map_or(Value::Null, |k| json!(k.key()))
}

#[test]
fn searchables_match_js() {
    common::check("s_searchables.json", 800, |name, a| match name {
        "searchBodyDistance" => {
            common::num(s::search_body_distance(&aabb(&a[0]).unwrap(), v3(&a[1]), common::f(&a[2])))
        }
        "searchReachFor" => {
            let feet = v3(&a[1]);
            common::num(s::search_reach_for(aabb(&a[0]).as_ref(), Some(feet), a[2].as_f64()))
        }
        "searchableKind" => {
            let m = common::f(&a[0]);
            json!([key_of(s::searchable_kind(m)), s::is_tombstone_model(m)])
        }
        "searchName" => json!(s::search_name(kind(&a[0]), a[1] == json!(true))),
        "rollSearchOutcome" => {
            json!(s::roll_search_outcome(a[0] == json!(true), &mut replay(&a[1]), None).key())
        }
        "rollSearchOutcome served" => {
            let served = a[1]["o"].as_str().and_then(SearchOutcome::of);
            assert!(served.is_some(), "served {}", a[1]);
            json!(s::roll_search_outcome(a[0] == json!(true), &mut || 0.9, served).key())
        }
        "pickSearchUndead" => {
            let mut n = 0;
            let mut r = replay(&a[1]);
            let mut counted = || {
                n += 1;
                r()
            };
            let t = s::pick_search_undead(common::f(&a[0]), &mut counted);
            json!([t, n])
        }
        "pickRosterFoe" => {
            let roster = a[0].as_array().cloned().unwrap_or_default();
            json!(s::pick_roster_foe(&roster, common::f(&a[1]), &mut replay(&a[2])))
        }
        "rollSearchLoot" => {
            let mut mint = |good: &str, lv: f64, r: &mut dyn FnMut() -> f64| {
                let x = r();
                (good != "book" || x >= 0.3).then(|| json!({ "good": good, "lv": lv, "x": x }))
            };
            let gold = |n: f64| json!({ "stackCount": n, "group": "Currency" });
            json!(s::roll_search_loot(kind(&a[0]), common::f(&a[1]), &mut mint, &gold, &mut replay(&a[2])))
        }
        "searchLockValue" => {
            json!(s::search_lock_value(kind(&a[0]), a[1].as_str().unwrap(), a[2].as_str().unwrap()))
        }
        "ledger" => {
            let mut l = SearchLedger::default();
            let mut log = Vec::new();
            for st in a[0].as_array().unwrap() {
                let k = st[1].as_str().unwrap_or("");
                log.push(match st[0].as_str().unwrap() {
                    "mark" => {
                        l.mark_searched(k, common::f(&st[2]), st[3].as_str());
                        Value::Null
                    }
                    "pick" => {
                        l.mark_picked(k);
                        Value::Null
                    }
                    "restore" => {
                        l.restore(&st[1]);
                        Value::Null
                    }
                    "left" => common::num(l.cooldown_left(k, common::f(&st[2]))),
                    "text" => json!([l.searched_text(k), l.searched_by(k)]),
                    "rec" => l.record(st[1].as_f64()),
                    "picked" => json!(l.is_picked(k)),
                    other => panic!("step {other}"),
                });
            }
            Value::Array(log)
        }
        "searchKey" => json!(s::search_key(a[0].as_str().unwrap(), a[1].as_str().unwrap())),
        "searchMessage" => json!(s::search_message(
            kind(&a[0]),
            a[1].as_str().unwrap(),
            a[2].as_str().unwrap(),
            a[3] == json!(true),
            common::f(&a[4]),
            &mut replay(&a[5]),
        )),
        _ => panic!("unknown case {name}"),
    });
}
