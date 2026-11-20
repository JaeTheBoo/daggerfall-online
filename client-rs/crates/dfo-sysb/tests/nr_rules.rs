//! The nr group's rules, part one, against the JS: conformance/fixtures/sysb/nr_rules.json.

mod common;

use common::{check, f, num};
use dfo_items::Item;
use dfo_sysb::nr::peer_menu_bind::{peer_menu_bind, set_peer_menu_bind, Bind, PeerMenuReader};
use dfo_sysb::nr::port_places as port;
use dfo_sysb::nr::quick_loot::{container_emptied, quick_loot_left, take_all_leaves};
use dfo_sysb::nr::raise_act::{raise_wait_line, told_pass};
use dfo_sysb::nr::realm_acts::{refusal_text, text, ActQueue, Ask};
use dfo_sysb::nr::rite_chest::{rite_chest_items, RiteChest, RiteChestDay, RiteDay};
use serde_json::{json, Value};

fn mulberry32(mut a: u32) -> impl FnMut() -> f64 {
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}
fn opt_f(v: &Value) -> Option<f64> {
    v.as_f64()
}
fn chest(r: RiteChest) -> Value {
    json!({
        "gold": r.gold,
        "reagents": r.reagents.iter().map(|(t, g)| json!([t, g])).collect::<Vec<_>>(),
        "brand": r.brand,
    })
}
fn rite_day(d: &RiteDay) -> Value {
    json!({ "d": num(d.d), "slain": d.slain, "fell": d.fell, "struck": d.struck, "passed": d.passed, "saidBroken": d.said_broken })
}
fn bind(v: &Value) -> Bind {
    Bind { code: v["code"].as_str().map(String::from), hold: v["hold"].as_bool().unwrap_or(false) }
}
fn lv(v: &Value) -> f64 {
    // the chest reads `Number(level) || 1`
    match v {
        Value::Null => 1.0,
        v => f(v),
    }
}

#[test]
fn nr_rules_match_js() {
    let mut queue_done = false;
    check("nr_rules.json", 700, |name, a| match name {
        "validPortPlace" => port::valid_port_place(a[0].as_str()).map_or(Value::Null, |p| p.key.into()),
        "validPortSite" => port::valid_port_site(a[0].as_str()).map_or(Value::Null, Value::from),
        "foundBuildingKey" => num(a[0].as_str().map_or(-1.0, port::found_building_key)),
        "foundTalkGroup" => a[0].as_str().and_then(port::found_talk_group).map_or(Value::Null, Value::from),
        "foundKindOrder" => json!(port::found_kind_order()),
        "isPortTown" => port::is_port_town(
            opt_f(&a[0]).or(if a[0].is_string() { Some(f64::NAN) } else { None }),
            a[1].as_bool().unwrap(),
        )
        .into(),
        "portTownByData" => port::port_town_by_data(a[0].as_bool().unwrap(), opt_f(&a[1])).into(),
        "lettersOnMap" => port::letters_on_map(f(&a[0])).into(),
        "portKeeperSeed" => json!(port::port_keeper_seed(f(&a[0]), a[1].as_str())),
        "portPlaceName" => port::port_place_name(a[0].as_str(), a.get(1), a.get(2)).into(),
        "portDirectoryRows" => Value::Array(port::port_directory_rows(a[0].as_array().unwrap())),
        "peerMenuBind" => {
            let b = peer_menu_bind(a[0].as_str().unwrap(), Some(&a[1]));
            json!({ "code": b.code, "hold": b.hold })
        }
        "setPeerMenuBind" => {
            let kind = a[0].as_str().unwrap();
            let now = peer_menu_bind(kind, Some(&a[1]));
            let p = &a[2];
            let code = p.get("code").map(|c| c.as_str().map(String::from));
            let out = set_peer_menu_bind(kind, &now, code, p.get("hold").cloned());
            let known = dfo_sysb::nr::peer_menu_bind::pref_key(kind).is_some();
            match out {
                Some(v) => json!({ "refused": false, "now": v }),
                None => json!({ "refused": true, "now": if known { a[1].clone() } else { Value::Null } }),
            }
        }
        "peerMenuReader" => {
            let binds = [("key", bind(&a[0]["key"])), ("pad", bind(&a[0]["pad"]))];
            let mut r = PeerMenuReader::default();
            let mut en = true;
            let mut out = Vec::new();
            for st in a[1].as_array().unwrap() {
                let fired: Vec<String> = match st[0].as_str().unwrap() {
                    "down" => r
                        .down(st[1].as_str().unwrap(), st[2].as_bool().unwrap(), en, f(&st[3]), &binds)
                        .into_iter()
                        .collect(),
                    "frame" => r.frame(en, f(&st[1]), &binds),
                    "up" => {
                        r.up(st[1].as_str().unwrap());
                        vec![]
                    }
                    "off" => {
                        en = false;
                        vec![]
                    }
                    "on" => {
                        en = true;
                        vec![]
                    }
                    _ => {
                        r.reset();
                        vec![]
                    }
                };
                out.push(json!(fired));
            }
            Value::Array(out)
        }
        "toldPass" => {
            let prim: Vec<f64> = a[2].as_array().unwrap().iter().map(f).collect();
            let mut said = Vec::new();
            for r in told_pass(a[0].as_array().unwrap(), a[1].as_array().unwrap(), &prim) {
                said.push(json!(["raise", r.id]));
                if let Some(m) = r.milestone {
                    said.push(json!(["milestone", r.id, m.at]));
                } else if r.mastery {
                    said.push(json!(["mastery", r.id]));
                }
            }
            Value::Array(said)
        }
        "raiseWaitLine" => raise_wait_line(f(&a[0])).into(),
        "takeAllLeaves" => {
            let it = Item::from_value(&a[0]);
            take_all_leaves(it.as_ref(), a[1].as_str(), a[2].as_bool().unwrap()).into()
        }
        "quickLootLeft" => quick_loot_left(f(&a[0])).into(),
        "containerEmptied" => container_emptied(a[0].as_array().unwrap()).into(),
        "riteChestItems" => {
            let mut r = mulberry32(f(&a[1]) as u32);
            let level = if a[0].is_string() && f(&a[0]).is_nan() { f64::NAN } else { lv(&a[0]) };
            chest(rite_chest_items(level, &mut r))
        }
        "riteChestFixed" => {
            let fixed: Vec<f64> = a[0].as_array().unwrap().iter().map(f).collect();
            let mut i = 0;
            let mut r = || {
                i += 1;
                fixed.get(i - 1).copied().unwrap_or(0.5)
            };
            chest(rite_chest_items(3.0, &mut r))
        }
        "markRiteChest" => {
            let mut d = RiteChestDay(9.0);
            // a string or null is never a day the JS keeps or matches
            let day = if a[0].is_number() || common::tagged(&a[0]).is_some() { f(&a[0]) } else { f64::NAN };
            d.mark(day);
            json!({ "opened9": d.opened(9.0), "openedD": d.opened(day), "save": { "day": d.0 } })
        }
        "riteChestRestore" => num(RiteChestDay::restore(&a[0]).0),
        "riteDayRestore" => {
            let d = RiteDay::restore(&a[0]);
            json!({
                "save": rite_day(&d),
                "seen7": d.seen(7.0).map_or(Value::Null, rite_day),
                "seen3": d.seen(3.0).map_or(Value::Null, rite_day),
            })
        }
        "riteMemory" => {
            let mut d = RiteDay::restore(&json!({ "d": 7, "slain": { "4": 2 }, "fell": 1 }));
            d.memory(7.0).struck = 1.0;
            rite_day(d.memory(f(&a[1])))
        }
        "actRefusal" => {
            let k = a[0].as_str().unwrap();
            refusal_text(None, a[1].as_str(), k != "curseSpells").into()
        }
        "actAskingText" => text::ASKING.into(),
        "actQueue" => {
            // the JS script, step by step
            let mut q = ActQueue::default();
            let mut log = Vec::new();
            let k1 = match q.ask("curseSpells", "{\"x\":1}") {
                Ask::Send(k) => k,
                _ => String::new(),
            };
            log.push(json!(["waiting", q.waiting(false)]));
            log.push(json!(["same", q.ask("curseSpells", "{\"x\":1}") == Ask::Same(k1.clone())]));
            let one = |a: Ask| if a == Ask::One { text::ONE.to_string() } else { String::new() };
            log.push(json!(["other", one(q.ask("curseSpells", "{\"x\":2}"))]));
            let ticket = q.settled(&k1, true);
            log.push(json!(["first", refusal_text(None, Some("timeout"), false)]));
            log.push(json!(["waiting", q.waiting(false)]));
            log.push(json!(["held", one(q.ask("curseSpells", "{\"x\":3}"))]));
            if let Some(t) = ticket {
                q.late(t);
            }
            log.push(json!(["waiting", q.waiting(false)]));
            let k4 = match q.ask("curseSpells", "{\"x\":4}") {
                Ask::Send(k) => k,
                _ => String::new(),
            };
            log.push(json!(["sent", 2]));
            q.settled(&k4, false);
            log.push(json!(["fourth", refusal_text(None, Some("nope"), false)]));
            log.push(json!(["waiting", q.waiting(false)]));
            q.ask("curseSpells", "{\"x\":5}");
            log.push(json!(["waiting", q.waiting(false)]));
            q.clear();
            log.push(json!(["cleared", q.waiting(false)]));
            queue_done = true;
            Value::Array(log)
        }
        _ => panic!("no case {name}"),
    });
    assert!(queue_done);
}
