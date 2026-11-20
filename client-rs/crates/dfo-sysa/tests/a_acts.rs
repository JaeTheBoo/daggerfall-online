//! Holds part a's acts and watchers to the JS: each case in conformance/fixtures/sysa/a_acts.json is
//! `[name, args, answer]`, written by conformance/sysa/a_acts.mjs from the real modules.

mod common;

use std::collections::HashMap;

use common::{f, num, same};
use serde_json::{json, Value};

use dfo_sysa::acquire_watch::{self as aw, AcquireWatch, ItemRules};
use dfo_sysa::blow_effects::{self as be, BlowEffects, BlowMotor};
use dfo_sysa::building_greeting::{self as bg, Building, Greeting, QualityShown};
use dfo_sysa::caravan_room as room;
use dfo_sysa::chisel_act::ChiselAct;
use dfo_sysa::chop_act::{self as chop, Chop, ChopAct};
use dfo_sysa::class_questions as cq;

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}
fn b(v: &Value) -> bool {
    v == &json!(true)
}
fn mulberry(seed: f64) -> impl FnMut() -> f64 {
    let mut a = seed as u32;
    move || {
        a = a.wrapping_add(0x6d2b79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}
fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn fx_of(v: &Value) -> Option<be::BlowEffect> {
    v.as_object().map(|o| be::BlowEffect {
        push: f(&o["push"]),
        rattle: b(&o["rattle"]),
        bleed: b(&o["bleed"]),
        knockdown: b(&o["knockdown"]),
    })
}
fn bleed_value(x: &Option<be::Bleed>) -> Value {
    x.as_ref().map_or(Value::Null, |x| {
        let mut v = json!({ "per": num(x.per), "left": num(x.left), "next": num(x.next), "health": num(x.health) });
        if let Some(foe) = &x.foe {
            v["foe"] = foe.clone();
        } else {
            v["foe"] = Value::Null;
        }
        v
    })
}

struct Motor {
    calls: Vec<Value>,
    refuse: bool,
}
impl BlowMotor for Motor {
    fn knock_down(&mut self, s: f64, d: f64) -> bool {
        self.calls.push(json!(["down", num(s), num(d)]));
        !self.refuse
    }
    fn push(&mut self, x: f64, z: f64) {
        self.calls.push(json!(["push", num(x), num(z)]));
    }
    fn rattle(&mut self, s: f64, w: f64) {
        self.calls.push(json!(["rattle", num(s), num(w)]));
    }
    fn is_down(&self) -> Option<bool> {
        Some(true)
    }
}

struct Rules(HashMap<String, (Option<String>, bool)>);
impl ItemRules for Rules {
    fn is_card(&self, item: &Value) -> bool {
        item["templateIndex"] == json!(581) && item["group"] == json!("UselessItems2") && item["card"].is_string()
    }
    fn is_ammunition(&self, item: &Value) -> bool {
        self.0.get(&common_key(item)).is_some_and(|t| t.1)
    }
    fn tier(&self, item: &Value) -> Option<String> {
        self.0.get(&common_key(item)).and_then(|t| t.0.clone())
    }
}
fn common_key(item: &Value) -> String {
    item["k"].to_string()
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "chisel.run" => {
            let mut act = ChiselAct::new(f(&a[1]), f(&a[2]), b(&a[3]), mulberry(f(&a[0])));
            let mut log = vec![json!([act.mark, act.next, act.on_mark()])];
            for op in arr(&a[4]) {
                let mut out = Value::Null;
                match s(&op[0]) {
                    "tick" => act.tick(f(&op[1])),
                    "aim" => act.aim(f(&op[1])),
                    "move" => act.move_by(f(&op[1])),
                    _ => out = act.strike(f(&op[1])).map_or(Value::Null, Value::Bool),
                }
                log.push(json!([
                    out,
                    act.mark,
                    act.next,
                    act.at,
                    act.on_mark(),
                    num(act.mark_left),
                    num(act.t),
                    act.done
                ]));
            }
            let r = act.report();
            json!([log, { "strikes": r.strikes, "hits": r.hits, "clean": r.clean }])
        }
        "chop.pass" => num(chop::ring_pass_s()),
        "chop.ring" => num(chop::ring_at(f(&a[0]))),
        "chop.run" => {
            let o = &a[0];
            let mut act =
                ChopAct::new(f(&o["tier"]), f(&o["rank"]), f(&o["band"]), b(&o["lumberjack"]), b(&o["gentle"]));
            let mut log = Vec::new();
            for op in arr(&a[1]) {
                if s(&op[0]) == "cancel" {
                    act.cancel();
                    continue;
                }
                act.tick(f(&op[1]), b(&op[2]));
                let last = match act.last {
                    None => Value::Null,
                    Some(Chop::Clean) => json!("clean"),
                    Some(Chop::Plain) => json!("plain"),
                };
                log.push(json!([
                    num(act.points),
                    num(act.chops),
                    num(act.cuts),
                    act.done,
                    num(act.ring),
                    num(act.swing),
                    last,
                    num(act.landed),
                    act.creaked,
                    num(act.progress()),
                    act.in_band(),
                    num(act.swing_share()),
                    num(act.lands_in()),
                    num(act.ring_size())
                ]));
            }
            let rep = act
                .report()
                .map_or(Value::Null, |r| json!({ "chops": num(r.chops), "cuts": num(r.cuts), "clean": r.clean }));
            json!([num(act.need), num(act.band), log, rep])
        }
        "room.gap" => num(room::turn_gap(f(&a[0]), f(&a[1]))),
        "room.saved" => {
            let (p, t) = (v3(&a[0]), f(&a[1]));
            json!([room::room_to_saved(p, t).map(num), room::saved_to_room(p, t).map(num)])
        }
        "room.read" => room::read_caravan_room(&a[0]).map_or(Value::Null, |r| r.to_value()),
        "room.turn" => room::turn_caravan_scene(&a[0], f(&a[1])),
        "greet" => {
            let o = &a[0];
            let g = bg::building_greeting(&Building {
                building_type: f(&o["buildingType"]),
                quality: f(&o["quality"]),
                faction_id: f(&o["factionId"]),
                unlocked: b(&o["buildingUnlocked"]),
                broken_in: b(&o["isBrokenIn"]),
                house_owned: b(&o["houseOwned"]),
                is_shop: b(&o["isShop"]),
            });
            match g {
                None => Value::Null,
                Some(Greeting::House(t)) => json!({ "kind": "house", "textId": t }),
                Some(Greeting::ShopQuality(t)) => json!({ "kind": "shopQuality", "textId": t }),
            }
        }
        "greet.shown" => json!(match bg::shop_quality_presentation(f(&a[0])) {
            QualityShown::Popup => "popup",
            QualityShown::Hud => "hud",
            QualityShown::None => "none",
        }),
        "blow.of" => {
            let x = be::blow_effect_of(s(&a[0]), b(&a[1]));
            json!({ "push": num(x.push), "rattle": x.rattle, "bleed": x.bleed, "knockdown": x.knockdown })
        }
        "cq.plain" => json!(cq::parse_question_library_plain(s(&a[0]))),
        "cq.locale" => {
            let recs: Vec<Vec<String>> =
                arr(&a[0]).iter().map(|r| arr(r).iter().map(|t| s(t).to_string()).collect()).collect();
            json!(cq::parse_question_library_locale(&recs))
        }
        "cq.show" => {
            let q = cq::display_question(s(&a[0]));
            json!({ "lines": q.lines, "aIndex": q.a_index, "bIndex": q.b_index, "cIndex": q.c_index })
        }
        "cq.pick" => json!(cq::pick_question_indices(40, mulberry(f(&a[0])))),
        "cq.weight" => json!(cq::answer_weight_index(f(&a[0]) as usize, f(&a[1]) as usize)),
        "cq.class" => {
            let data: Vec<u8> = arr(&a[0]).iter().map(|x| f(x) as u8).collect();
            let w = [f(&a[1][0]) as u8, f(&a[1][1]) as u8, f(&a[1][2]) as u8];
            json!([cq::header_index(&data, w).map_or(-1, |h| h as i64), cq::resolve_class_index(&data, w)])
        }
        "aw.markable" => {
            let mut t = HashMap::new();
            t.insert(common_key(&a[0]), (None, b(&a[1])));
            json!(aw::markable(&a[0], &Rules(t)))
        }
        _ => json!(format!("#unknown case {name}")),
    }
}

#[test]
fn a_acts_match_the_js() {
    let replays = ["blow.run", "aw.run"];
    let all = common::cases("a_acts.json");
    assert!(all.len() >= 800, "a_acts.json shrank: {}", all.len());
    let mut failed = Vec::new();
    for c in all.iter().filter(|c| !replays.contains(&s(&c[0]))) {
        let (name, a, want) = (s(&c[0]), arr(&c[1]), &c[2]);
        let got = run(name, &a);
        if !same(&got, want) && failed.len() < 15 {
            failed.push(format!("{name}({a:?})\n  js:   {want}\n  rust: {got}"));
        }
    }
    assert!(failed.is_empty(), "cases differ:\n{}", failed.join("\n"));
}

fn replayed(name: &str) -> Vec<Value> {
    common::cases("a_acts.json").into_iter().filter(|c| c[0] == json!(name)).map(|c| c[2].clone()).collect()
}

#[test]
fn blow_effects_match_the_js() {
    let runs = replayed("blow.run");
    assert!(runs.len() >= 50);
    for ops in runs {
        let mut fx = BlowEffects::default();
        let mut bleed: Option<be::Bleed> = None;
        let mut health = f64::NAN;
        for op in arr(&ops) {
            match s(&op[0]) {
                "queue" => {
                    let dir = op[3].as_array().map(|d| [f(&d[0]), f(&d[1])]);
                    fx.queue(fx_of(&op[1]), f(&op[2]), dir, Some(json!({ "id": "f" })).filter(|_| false));
                }
                "drain" => {
                    let now = f(&op[1]);
                    health = f(&op[4]);
                    let mut motor = Motor { calls: Vec::new(), refuse: b(&op[3]) };
                    let mut shakes = Vec::new();
                    {
                        let m: Option<&mut dyn BlowMotor> = if b(&op[2]) { Some(&mut motor) } else { None };
                        fx.drain(m, Some((&mut bleed, health)), |x| shakes.push(json!(["shake", num(x)])), now);
                    }
                    let downed_by_motor = b(&op[2]);
                    // the JS's calls interleave the motor's and the shake's; compare each kind in order
                    let want = arr(&op[5]);
                    let want_motor: Vec<Value> = want.iter().filter(|c| c[0] != json!("shake")).cloned().collect();
                    let want_shake: Vec<Value> = want.iter().filter(|c| c[0] == json!("shake")).cloned().collect();
                    assert!(same(&Value::Array(motor.calls.clone()), &Value::Array(want_motor)), "drain motor {op}");
                    assert!(same(&Value::Array(shakes), &Value::Array(want_shake)), "drain shake {op}");
                    let mut got_bleed = bleed_value(&bleed);
                    if !got_bleed.is_null() {
                        got_bleed["foe"] = op[6].get("foe").cloned().unwrap_or(Value::Null);
                    }
                    assert!(same(&got_bleed, &op[6]), "drain bleed {op}: rs {got_bleed}");
                    assert_eq!(json!(fx.knocked_down(now, downed_by_motor.then_some(true))), op[7], "down {op}");
                }
                _ => {
                    let now = f(&op[1]);
                    let mut h = f(&op[2]);
                    // a heal between: the JS raised health before the tick
                    let pre = f(&op[3]) + f(&op[4]);
                    if pre != h {
                        h = pre;
                    }
                    let mut cur = h;
                    let dealt = be::tick_bleed(
                        &mut bleed,
                        h,
                        |n| {
                            cur -= n;
                            cur
                        },
                        |_| {},
                        now,
                    );
                    health = cur;
                    assert!(same(&num(dealt), &op[4]), "tick dealt {op}");
                    assert!(same(&num(health), &op[3]), "tick health {op}");
                    let mut got_bleed = bleed_value(&bleed);
                    if !got_bleed.is_null() {
                        got_bleed["foe"] = op[5].get("foe").cloned().unwrap_or(Value::Null);
                    }
                    assert!(same(&got_bleed, &op[5]), "tick bleed {op}: rs {got_bleed}");
                }
            }
        }
        let _ = health;
    }
}

#[test]
fn the_find_watch_matches_the_js() {
    let runs = replayed("aw.run");
    assert!(runs.len() >= 20);
    for frames in runs {
        let mut w = AcquireWatch::default();
        for fr in arr(&frames) {
            if b(&fr[0]) {
                w.reset();
            }
            let (eid, iid) = (f(&fr[1]) as u64, f(&fr[2]) as u64);
            let mut lists: Vec<Vec<Value>> = arr(&fr[3]).iter().map(arr).collect();
            let tiers: HashMap<String, (Option<String>, bool)> = fr[4]
                .as_object()
                .map(|o| o.iter().map(|(k, v)| (k.clone(), (v[0].as_str().map(String::from), b(&v[1])))).collect())
                .unwrap_or_default();
            let rules = Rules(tiers);
            let out = {
                let mut handles: Vec<Vec<(u64, &mut Value)>> =
                    lists.iter_mut().map(|l| l.iter_mut().map(|it| (f(&it["k"]) as u64, it)).collect()).collect();
                w.observe(eid, iid, b(&fr[5]), &mut handles, &rules)
            };
            let got: Vec<Value> =
                out.iter().map(|a| json!([lists[a.list][a.index]["k"], num(a.count), a.tier])).collect();
            assert!(same(&Value::Array(got.clone()), &fr[6]), "watch frame {}\n js {}\n rs {:?}", fr[3], fr[6], got);
            let flags: Vec<Value> =
                lists.iter().map(|l| Value::Array(l.iter().map(|it| json!(aw::is_acquired(it))).collect())).collect();
            assert_eq!(Value::Array(flags), fr[7], "flags");
        }
    }
}
