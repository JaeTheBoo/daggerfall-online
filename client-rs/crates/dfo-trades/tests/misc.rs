//! The misc group held to the JS: the lockpick, the Witches' Festival, the Battle Pass and its season
//! (`conformance/trades/misc.mjs`).

mod common;

use dfo_items::{Item, ItemRules};
use dfo_society::guild_words::English;
use dfo_trades::lockpick::host::{self as lh, Door, GraphCall, HostEvent, LockpickHost, Picker, Tail};
use dfo_trades::lockpick::item as li;
use dfo_trades::lockpick::{self as lp, LockSpec, LockpickAct};
use serde_json::{json, Value};

const G: &str = "misc";

/// A tagged number ("#num:NaN", ...), else the number.
fn tagged(v: &Value) -> Option<f64> {
    match v.as_str()?.strip_prefix("#num:")? {
        "NaN" => Some(f64::NAN),
        "Infinity" => Some(f64::INFINITY),
        "-Infinity" => Some(f64::NEG_INFINITY),
        "-0" => Some(-0.0),
        _ => None,
    }
}
/// A fixture's number as JS `Number()` reads it.
fn f(v: &Value) -> f64 {
    tagged(v).unwrap_or_else(|| match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::String(s) => s.trim().parse().unwrap_or(if s.trim().is_empty() { 0.0 } else { f64::NAN }),
        _ => f64::NAN,
    })
}
/// A Rust number as the fixture writes it.
fn num(x: f64) -> Value {
    if x.is_nan() {
        "#num:NaN".into()
    } else if x.is_infinite() {
        (if x > 0.0 { "#num:Infinity" } else { "#num:-Infinity" }).into()
    } else if x == 0.0 && x.is_sign_negative() {
        "#num:-0".into()
    } else if x.fract() == 0.0 && x.abs() < 9.0e15 {
        Value::from(x as i64)
    } else {
        Value::from(x)
    }
}
/// JSON equality with numbers compared as numbers and object keys in any order.
fn same(a: &Value, b: &Value) -> bool {
    let n = |v: &Value| v.as_f64().or_else(|| tagged(v));
    if let (Some(x), Some(y)) = (n(a), n(b)) {
        return (x == y && x.is_sign_negative() == y.is_sign_negative()) || (x.is_nan() && y.is_nan());
    }
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}
/// Every `[name, args, answer]` of a file through `run`; fails naming the first differences.
fn check(file: &str, min: usize, mut run: impl FnMut(&str, &[Value]) -> Option<Value>) -> usize {
    let all = common::fixture(G, file);
    let all = all.as_array().unwrap();
    let mut bad = Vec::new();
    let mut n = 0;
    for c in all {
        let (name, args, want) = (c[0].as_str().unwrap(), c[1].as_array().unwrap(), &c[2]);
        let Some(got) = run(name, args) else { continue };
        n += 1;
        if !same(&got, want) && bad.len() < 20 {
            bad.push(format!("{name}({args:?})\n  js:   {want}\n  rust: {got}"));
        }
    }
    assert!(bad.is_empty(), "{file}:\n{}", bad.join("\n"));
    assert!(n >= min, "{file}: only {n} cases checked");
    n
}
/// A list of draws handed out in order.
fn draws(v: &Value) -> impl FnMut() -> f64 {
    let list: Vec<f64> = v.as_array().map_or_else(Vec::new, |l| l.iter().map(f).collect());
    let mut i = 0;
    move || {
        let x = list.get(i).copied().unwrap_or(0.5);
        i += 1;
        x
    }
}
fn items(v: &Value) -> Vec<Item> {
    v.as_array().map_or_else(Vec::new, |l| l.iter().filter_map(Item::from_value).collect())
}
fn items_json(l: &[Item]) -> Value {
    Value::Array(l.iter().map(Item::to_value).collect())
}

// ═══ THE LOCKPICK ═══════════════════════════════════════════════════════════════════════════════════════════════════

#[test]
fn lockpick_law() {
    check("lockpick_law.json", 1200, |name, a| {
        Some(match name {
            "pinsFor" => num(lp::pins_for(f(&a[0]))),
            "spoolsFor" => num(lp::spools_for(f(&a[0]))),
            "slipBreakChance" => num(lp::slip_break_chance(f(&a[0]))),
            "lockBand" => num(lp::lock_band(f(&a[0]))),
            "sensesBinding" => json!(lp::senses_binding(f(&a[0]))),
            "setWindowS" => num(lp::set_window_s(f(&a[0]), Some(f(&a[1])))),
            "autoOpens" => json!(lp::auto_opens(f(&a[0]), f(&a[1]), a[2] == json!(true))),
            "lockSeed" => json!(lp::lock_seed(a[0].as_str().unwrap())),
            "bindingOrder" => json!(lp::binding_order(f(&a[0]), f(&a[1]))),
            "spoolPins" => json!(lp::spool_pins(f(&a[0]), f(&a[1]), f(&a[2]))),
            "LOCKPICK_ACT" => {
                let x = lp::LOCKPICK_ACT;
                json!({"riseS": x.rise_s, "riseJitter": x.rise_jitter, "fallS": x.fall_s, "springS": x.spring_s,
                    "graceS": x.grace_s, "windowMinS": x.window_min_s, "windowMaxS": x.window_max_s,
                    "breakScale": x.break_scale, "breakMin": x.break_min, "breakMax": x.break_max,
                    "freeRisk": x.free_risk, "senseSkill": x.sense_skill})
            }
            _ => panic!("no case {name}"),
        })
    });
}

fn act_snap(a: &LockpickAct) -> Value {
    json!({
        "pos": a.pos, "next": a.next, "open": a.open, "done": a.done, "broken": a.broken, "slips": a.slips,
        "sets": a.sets, "last": a.last, "lastPin": a.last_pin, "binding": a.binding(),
        "pins": a.pins.iter().map(|p| json!([p.phase.name(), num(p.t), num(p.y), num(p.rise), p.false_set])).collect::<Vec<_>>(),
    })
}

#[test]
fn lockpick_act_frame_by_frame() {
    let all = common::fixture(G, "lockpick_act.json");
    let mut steps = 0;
    for (si, sc) in all.as_array().unwrap().iter().enumerate() {
        let c = &sc["cfg"];
        let mut act = LockpickAct::new(LockSpec {
            lock: f(&c["lock"]),
            chance: f(&c["chance"]),
            seed: f(&c["seed"]),
            band: f(&c["band"]),
            skill: f(&c["skill"]),
            exterior: c["exterior"] == json!(true),
        });
        let head = json!({"n": act.n, "order": act.order, "spool": act.pins.iter().map(|p| p.spool).collect::<Vec<_>>(),
            "window": num(act.window), "breakChance": num(act.break_chance), "sense": act.sense});
        assert!(same(&head, &sc["head"]), "scenario {si} head: js {} rust {head}", sc["head"]);
        let mut rng = draws(&sc["draws"]);
        for (k, step) in sc["ops"].as_array().unwrap().iter().enumerate() {
            let op = step[0].as_array().unwrap();
            let got = match op[0].as_str().unwrap() {
                "tick" => {
                    act.tick(f(&op[1]));
                    json!(true)
                }
                "move" => json!(act.move_by(f(&op[1]))),
                "aim" => json!(act.aim(f(&op[1]))),
                "press" => json!(act.press(&mut rng)),
                "auto" => json!(act.auto(&mut rng)),
                _ => {
                    act.cancel();
                    json!(true)
                }
            };
            assert!(same(&got, &step[1]), "scenario {si} step {k} {op:?}: js {} rust {got}", step[1]);
            let snap = act_snap(&act);
            assert!(same(&snap, &step[2]), "scenario {si} step {k} {op:?}:\n js   {}\n rust {snap}", step[2]);
            steps += 1;
        }
        let r = act.report();
        assert!(same(&json!({"open": r.open, "broken": r.broken, "sets": r.sets, "slips": r.slips}), &sc["report"]));
    }
    assert!(steps >= 3000, "{steps} steps");
}

#[test]
fn lockpick_items() {
    let rules = ItemRules::default();
    check("lockpick_item.json", 150, |name, a| {
        Some(match name {
            "lockpicks" => {
                let n = if a[0].is_null() { 1.0 } else { f(&a[0]) };
                li::lockpicks(&rules, n).to_value()
            }
            "lockpickCount" => num(li::lockpick_count(&items(&a[0]))),
            "isLockpick" => json!(Item::from_value(&a[0]).is_some_and(|i| li::is_lockpick(&i))),
            "ensureEndlessLockpicks" => {
                let mut l = items(&a[0]);
                li::ensure_endless_lockpicks(&rules, &mut l);
                items_json(&l)
            }
            "restockLockpicks" => {
                let mut l = items(&a[0]);
                let c = li::restock_lockpicks(&rules, &mut l, f(&a[1]));
                json!([c, items_json(&l)])
            }
            "careerPicksLocks" => json!(li::career_picks_locks(&a[0])),
            "giveLockpickGift" => {
                let mut e = a[0].clone();
                let n = li::give_lockpick_gift(&rules, &mut e);
                json!([num(n), e])
            }
            "rogueLockpicks" => {
                let mut l =
                    vec![Item::from_value(&json!({"group": "UselessItems2", "templateIndex": 585, "stackCount": 4}))
                        .unwrap()];
                let mut r = draws(&a[1]);
                let n = li::rogue_lockpicks(&rules, &mut l, a[0].as_i64().unwrap(), &mut r);
                json!([num(n), items_json(&l)])
            }
            "constants" => {
                let want = &common::fixture(G, "lockpick_item.json");
                let want = &want.as_array().unwrap().iter().find(|c| c[0] == "constants").unwrap()[2];
                let row = li::LOCKPICK_LAW_ROW;
                let got = json!({
                    "template": li::LOCKPICK_TEMPLATE,
                    "row": {"index": row.index, "baseWeight": row.base_weight, "hitPoints": row.hit_points,
                        "basePrice": row.base_price, "rarity": row.rarity, "stackable": row.stackable},
                    "fullRow": want["fullRow"],
                    "endless": li::ENDLESS_LOCKPICK_STACK, "kit": li::LOCKPICK_KIT, "gift": li::LOCKPICK_GIFT,
                    "rogues": li::ROGUE_LOCKPICKS.iter().map(|r| json!([r.0, r.1, r.2])).collect::<Vec<_>>(),
                    "card": li::lockpick_card(&English), "use": li::lockpick_use(&English),
                    "openHoldMs": lh::OPEN_HOLD_MS,
                });
                got
            }
            _ => panic!("no case {name}"),
        })
    });
}

fn graph_calls(c: &[GraphCall]) -> Value {
    Value::Array(
        c.iter()
            .map(|g| match g {
                GraphCall::Attempt => json!(["attempt", 7]),
                GraphCall::Tally => json!(["tally"]),
                GraphCall::Result(b) => json!(["result", b]),
                GraphCall::Toggle => json!(["toggle", true]),
            })
            .collect(),
    )
}

/// The host driven as the fixture drove the JS's: its events written as the JS's fakes logged them (the window's
/// sounds are the second thread's and left out of both).
fn host_log(rules: &ItemRules, kind: &str, script: &[Value], picks: f64, si: usize) -> Value {
    let mut log: Vec<Value> = Vec::new();
    let mut pack = if picks > 0.0 { vec![li::lockpicks(rules, picks)] } else { vec![] };
    let mut host = LockpickHost::default();
    let (mut tallies, mut alive) = (0, true);
    let key = format!("door-{si}");
    let push = |log: &mut Vec<Value>, ev: Vec<HostEvent>, tallies: &mut i32, heard: &mut Vec<Value>| {
        for e in ev {
            match e {
                HostEvent::Say(l) => log.push(json!(["say", l])),
                HostEvent::Overlay { what, seed, skill, difficulty, picks } => {
                    log.push(json!(["overlay", what, seed, skill, difficulty, picks]))
                }
                HostEvent::Mount => log.push(json!(["mount"])),
                HostEvent::Tally => *tallies += 1,
                HostEvent::Changed => log.push(json!(["changed"])),
                HostEvent::Out => log.push(json!(["out"])),
                HostEvent::Heard(o) => heard.push(json!({"key": o.key, "snaps": o.snaps})),
                HostEvent::OnOpen => log.push(json!(["onOpen"])),
                // the JS's fixture has no game clock, so its guild tally stays unmoved
                HostEvent::CrimeTally => {}
                HostEvent::Line(l) => log.push(json!(["line", l])),
                HostEvent::Sound(s) => log.push(json!(["sound", s, 1])),
                HostEvent::Enter => log.push(json!(["enter"])),
                HostEvent::Lockpicked => log.push(json!(["lockpicked"])),
                HostEvent::Result(b) => log.push(json!(["result", b])),
                HostEvent::Dispose => log.push(json!(["dispose"])),
                HostEvent::Spent | HostEvent::ShutAfter(_) => {}
            }
        }
    };
    let mut heard = Vec::new();
    let has_result = si.is_multiple_of(2);
    let start = |host: &mut LockpickHost, pack: &mut Vec<Item>| {
        let p = Picker { items: pack, level: 4.0, skill: 31.0, agility: 63.0 };
        match kind {
            "begin" => host.begin(
                &English,
                &p,
                lh::LockAsk {
                    lock: 7.0,
                    chance: 40.0,
                    key: key.clone(),
                    what: None,
                    exterior: false,
                    tail: Tail::Plain,
                },
            ),
            "frontDoor" => host.front_door(&English, &p, 4.0, 50.0, &key),
            "inside" => host.inside(&English, &p, 9.0, &key, Some("the chest".into()), Tail::Plain),
            _ => host.graph_door(&English, &p, "crypt", "3", 6.0, has_result),
        }
    };
    let ev = start(&mut host, &mut pack);
    push(&mut log, ev, &mut tallies, &mut heard);
    log.push(json!(["begun", true]));
    log.push(json!(["busy", host.busy()]));
    let opened_window = host.busy();
    if opened_window {
        let ev = start(&mut host, &mut pack);
        assert!(ev.is_empty());
        log.push(json!(["again", true]));
    }
    for a in script {
        if !opened_window {
            break;
        }
        let a = a.as_str().unwrap();
        let mut h = Vec::new();
        let mut yes = || true;
        let ev = match a {
            "close-other" => host.close(false, alive, &mut yes),
            "close-self-early" => host.close(true, alive, &mut yes),
            "dead" => {
                alive = false;
                host.close(true, alive, &mut yes)
            }
            "dispose" => {
                let mut ev = host.dispose();
                ev.extend(host.close(true, alive, &mut yes));
                ev
            }
            _ => {
                let mut ev = host.answer(&mut pack, a);
                if a == "open" {
                    ev.extend(host.close(true, alive, &mut yes));
                }
                ev
            }
        };
        push(&mut log, ev, &mut tallies, &mut h);
        log.push(json!(["step", a, li::lockpick_count(&pack), tallies, 0, h, host.busy()]));
    }
    Value::Array(log)
}

#[test]
fn lockpick_host() {
    let rules = ItemRules::default();
    let mut host_i = 0usize;
    let mut last_script = Value::Null;
    check("lockpick_host.json", 1900, |name, a| {
        Some(match name {
            "interiorLockpickingChance" => num(lh::interior_lockpicking_chance(f(&a[0]), f(&a[1]), f(&a[2]))),
            "exteriorLockpickingChance" => num(lh::exterior_lockpicking_chance(f(&a[0]), f(&a[1]))),
            "lookAtLockText" => json!(lh::look_at_lock_text(&English, f(&a[0]), f(&a[1]), f(&a[2]))),
            "attemptLockpicking" => {
                let mut d = Door {
                    state: a[0].as_str().unwrap().into(),
                    current_lock_value: f(&a[1]),
                    failed_skill_level: f(&a[2]),
                };
                let (ok, calls) = lh::attempt_lockpicking(&mut d, a[3] == json!(true), 22.0, 6.0, f(&a[4]));
                json!([ok, graph_calls(&calls), {"currentLockValue": d.current_lock_value, "failedSkillLevel": d.failed_skill_level}])
            }
            "lockpicked" => {
                let mut d = Door {
                    state: a[0].as_str().unwrap().into(),
                    current_lock_value: f(&a[1]),
                    failed_skill_level: 0.0,
                };
                let ok = lh::lockpicked(&mut d);
                json!([ok, if ok { json!([["toggle", true]]) } else { json!([]) }, num(d.current_lock_value)])
            }
            "host" => {
                if a[1] != last_script {
                    last_script = a[1].clone();
                    host_i += 1;
                }
                host_log(&rules, a[0].as_str().unwrap(), a[1].as_array().unwrap(), f(&a[2]), host_i - 1)
            }
            _ => panic!("no case {name}"),
        })
    });
}

// ═══ THE WITCHES' FESTIVAL ══════════════════════════════════════════════════════════════════════════════════════════

use dfo_trades::festival::cake as fcake;
use dfo_trades::festival::client::{FestivalClient, FestivalDoors, Session};
use dfo_trades::festival::{self as fest, words as fwords};
use std::collections::VecDeque;

fn ware_json(w: &fest::Ware) -> Value {
    json!({"id": w.id, "kind": w.kind, "key": w.key, "price": w.price})
}

#[test]
fn festival_law() {
    let rules = ItemRules::default();
    let o = |x: Option<&fest::Festival>| x.map_or(Value::Null, |f| json!(f.id));
    check("festival.json", 1200, |name, a| {
        Some(match name {
            "festivalAt" => o(fest::festival_at(f(&a[0]))),
            "festivalNext" => o(fest::festival_next(f(&a[0]))),
            "festivalOpen" => json!(fest::festival_open(f(&a[0]))),
            "festivalEve" => json!(fest::festival_eve(f(&a[0]))),
            "deadWalk" => json!(fest::dead_walk(f(&a[0]), f(&a[1]))),
            "findCount" => num(fest::find_count(a[0].as_str().unwrap(), f(&a[1]), f(&a[2]))),
            "festivalNight" => json!(fest::festival_night(f(&a[0]))),
            "FESTIVALS" => Value::Array(
                fest::FESTIVALS
                    .iter()
                    .map(|x| json!({"id": x.id, "fromMs": x.from_ms, "toMs": x.to_ms, "eveFromMs": x.eve_from_ms, "eveToMs": x.eve_to_ms}))
                    .collect(),
            ),
            "FIND_SOURCES" => Value::Object(fest::FIND_SOURCES.iter().map(|(k, p, n)| (k.to_string(), json!({"p": p, "n": n}))).collect()),
            "FESTIVAL_WARES" => Value::Array(fest::festival_wares().iter().map(ware_json).collect()),
            "constants" => {
                let row = |r: fest::FaceRow| {
                    json!({"index": r.index, "baseWeight": r.base_weight, "hitPoints": r.hit_points, "basePrice": r.base_price,
                        "rarity": r.rarity, "bound": true, "stackable": true, "packOnly": true})
                };
                use dfo_trades::festival::client as fc;
                use dfo_trades::festival::rest as fr;
                json!({"cake": fest::SOUL_CAKE_TEMPLATE, "offering": fest::HEARTH_OFFERING_TEMPLATE,
                    "asks": fest::FIND_ASKS_PER_DAY, "cakes": fest::FIND_CAKES_PER_DAY, "stockMax": fest::OFFERING_STOCK_MAX,
                    "fill": fest::OFFERING_FILL, "take": fest::OFFERING_TAKE, "given": fest::HEARTHKEEPER_GIVEN,
                    "taken": fest::SOULCAKE_TAKEN, "starwarden": fest::QL_STARWARDEN_CAKES, "icons": fest::FESTIVAL_ICONS,
                    "cakeRow": row(fest::SOUL_CAKE_LAW_ROW), "offeringRow": row(fest::HEARTH_OFFERING_LAW_ROW),
                    "saveVendor": fc::FESTIVAL_SAVE_VENDOR, "saleFinal": fc::SALE_FINAL, "discardFinal": fc::DISCARD_FINAL,
                    "rest": {"brief": fr::ASK_REST_BRIEF_MS, "long": fr::ASK_REST_LONG_MS}})
            }
            "wareById" => fest::ware_by_id(a[0].as_str().unwrap()).as_ref().map_or(Value::Null, ware_json),
            "bowlWare" => json!(fest::bowl_ware(fest::ware_by_id(a[0].as_str().unwrap()).as_ref())),
            "accountWare" => json!(fest::account_ware(fest::ware_by_id(a[0].as_str().unwrap()).as_ref())),
            "festivalWaresHeld" => json!(fest::festival_wares_held(a[0].as_str().unwrap())),
            "saleRid" => json!(fest::sale_rid_ok(a[0].as_str().unwrap())),
            "foeFindSource" => json!(fest::foe_find_source(&a[0])),
            "hallowedFoe" => json!(fest::hallowed_foe(&a[0])),
            "soulCakes" => fcake::soul_cakes(&rules, f(&a[0])).to_value(),
            "hearthOffering" => fcake::hearth_offering(&rules, f(&a[0])).to_value(),
            "soulCakesHeld" => num(fcake::soul_cakes_held(&items(&a[0]))),
            "restackSoulCakes" | "restackHearthOfferings" => {
                let mut l = items(&a[0]);
                let c = if name == "restackSoulCakes" {
                    fcake::restack_soul_cakes(&rules, &mut l, f(&a[1]))
                } else {
                    fcake::restack_hearth_offerings(&rules, &mut l, f(&a[1]))
                };
                json!([c, items_json(&l)])
            }
            "foldStrayFaces" => {
                let mut lists: Vec<Vec<Item>> = a[0].as_array().unwrap().iter().map(items).collect();
                let mut recs: Vec<serde_json::Map<String, Value>> =
                    a[1].as_array().unwrap().iter().map(|r| r.as_object().unwrap().clone()).collect();
                let n = fcake::fold_stray_faces(&mut lists, &mut recs);
                let lists: Vec<Value> = lists.iter().map(|l| items_json(l)).collect();
                json!([num(n), lists, recs])
            }
            "words" => {
                let w = &English;
                let refusals: Vec<String> = ["ware", "rid", "owned", "cakes", "closed", "rate", "guest", "offline", "empty", "taken", "own",
                    "full", "home", "set", "room", "none", "item", "gone", "held", "capped", "count", "nope"]
                    .iter()
                    .map(|c| fwords::festival_refusal_text(w, Some(c)))
                    .chain([fwords::festival_refusal_text(w, None)])
                    .collect();
                let cakes: Vec<String> = [0.0, 1.0, 2.0, 12.0, 1000.0].iter().map(|n| fwords::cakes_text(w, *n)).collect();
                let found: Vec<String> = [1.0, 2.0, 3.0].iter().map(|n| fwords::cakes_found_text(w, *n)).collect();
                json!({
                    "name": fwords::festival_name(w), "office": fwords::vendor_office(w),
                    "cakes": cakes,
                    "found": found,
                    "refusals": refusals,
                    "full": fwords::finds_full_text(w, 1200.0, "TIME"),
                    "today": fwords::finds_today_text(w, 37.0, 1200.0),
                    "todayFull": fwords::finds_today_full_text(w, 1200.0, "TIME"),
                    "last": fwords::last_day_text(Some(&fest::FESTIVALS[0])),
                    "notice": fwords::festival_notice(w, "November 7"),
                    "night": fwords::festival_night_text(w),
                    "harvest": [fwords::harvest_name(w), fwords::harvest_proc(w, 15.0), fwords::harvest_ready(w)],
                    "cards": [fcake::cake_card(w), fcake::offering_card(w), vec![fcake::offering_cold(w)]],
                })
            }
            _ => panic!("no case {name}"),
        })
    });
}

/// The fake service and host the fixture drove the JS with: every ask answered with the JS's recorded answer.
struct Fake {
    now: f64,
    online: bool,
    me: Option<String>,
    session: Option<Session>,
    pack: Vec<Item>,
    says: Vec<String>,
    saved: u32,
    calls: Vec<Value>,
    answers: VecDeque<Value>,
    rids: VecDeque<String>,
    ware_items: Value,
    clocks: Value,
    refusals: Value,
}
impl FestivalDoors for Fake {
    fn online(&self) -> bool {
        self.online
    }
    fn now_ms(&self) -> f64 {
        self.now
    }
    fn session(&self) -> Option<Session> {
        self.session.clone()
    }
    fn me(&self) -> Option<String> {
        self.me.clone()
    }
    fn items(&mut self) -> Option<&mut Vec<Item>> {
        Some(&mut self.pack)
    }
    fn say(&mut self, line: String) {
        self.says.push(line);
    }
    fn saved(&mut self) {
        self.saved += 1;
    }
    fn call(&mut self, method: &str, args: Vec<Value>) -> Option<Value> {
        let a = self.answers.pop_front().unwrap_or_else(|| json!({"throw": true}));
        self.calls.push(json!([method, args, a]));
        if a.get("throw").is_some() {
            None
        } else {
            Some(a["value"].clone())
        }
    }
    fn rid(&mut self) -> String {
        self.rids.pop_front().unwrap_or_default()
    }
    fn mint(&mut self, ware: &fest::Ware) -> Option<Item> {
        Item::from_value(&self.ware_items[&ware.id])
    }
    fn clock_text(&self, ms: f64) -> String {
        self.clocks[&dfo_travel::js::num_str(ms)].as_str().unwrap_or("").to_string()
    }
    fn account_refusal_text(&self, code: &str) -> String {
        self.refusals[code]
            .as_str()
            .map_or_else(|| self.refusals["server"].as_str().unwrap().to_string(), str::to_string)
    }
}

fn session_of(v: &Value) -> Option<Session> {
    v.as_object().map(|o| Session {
        id: o.get("id").and_then(Value::as_str).map(str::to_string),
        kind: o.get("kind").and_then(Value::as_str).map(str::to_string),
    })
}
fn opt_num(x: Option<f64>) -> Value {
    x.map_or(Value::Null, num)
}
fn said(s: &dfo_trades::festival::client::Said, with_data: bool) -> Value {
    if with_data && s.ok {
        json!({"ok": s.ok, "data": s.data, "text": s.text})
    } else if with_data {
        json!({"ok": s.ok, "data": s.data, "text": s.text, "error": s.error})
    } else {
        json!({"ok": s.ok, "text": s.text})
    }
}

#[test]
fn festival_client_scenarios() {
    let fx = common::fixture(G, "festival_client.json");
    let w = &English;
    let mut steps = 0;
    for (si, sc) in fx["scenarios"].as_array().unwrap().iter().enumerate() {
        let st = &sc["start"];
        let answers: VecDeque<Value> = sc["steps"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| s["calls"].as_array().unwrap().iter().map(|c| c[2].clone()))
            .collect();
        let fake = Fake {
            now: f(&st["now"]),
            online: st["online"] == json!(true),
            me: st["me"].as_str().map(str::to_string),
            session: session_of(&st["session"]),
            pack: items(&st["pack"]),
            says: vec![],
            saved: 0,
            calls: vec![],
            answers,
            rids: sc["rids"].as_array().unwrap().iter().map(|r| r.as_str().unwrap().to_string()).collect(),
            ware_items: fx["wareItems"].clone(),
            clocks: fx["clocks"].clone(),
            refusals: fx["refusals"].clone(),
        };
        let mut c = FestivalClient::new(ItemRules::default(), fake);
        for (k, step) in sc["steps"].as_array().unwrap().iter().enumerate() {
            let op = step["op"].as_array().unwrap();
            let (c0, s0) = (c.doors.calls.len(), c.doors.says.len());
            let s = |i: usize| op[i].as_str().unwrap_or("");
            let res = match s(0) {
                "bind" => {
                    c.bind(w);
                    Value::Null
                }
                "unbind" => {
                    c.unbind();
                    Value::Null
                }
                "refresh" => json!(c.refresh(w)),
                "find" => num(c.ask_find(w, s(1))),
                "kill" => {
                    c.player_kill(w, op[1].as_u64().unwrap(), &op[2]);
                    Value::Null
                }
                "acts" => {
                    let kinds: Vec<&str> = op[1].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
                    c.hear_acts(w, &kinds);
                    Value::Null
                }
                "quest" => {
                    c.quest_ended(w, op[1] == json!(true));
                    Value::Null
                }
                "bounty" => num(c.bounty_paid(w)),
                "buy" => said(&c.buy_ware(w, s(1)), false),
                "move" => said(&c.offering_move(w, s(1), &op[2]), true),
                "discard" => said(&c.discard_faces(w, s(1), f(&op[2])), false),
                "town" => c.town_offerings(&op[1]).unwrap_or(Value::Null),
                "save" => c.save_data(),
                "restore" => {
                    c.restore_save_data(&op[1]);
                    Value::Null
                }
                "set" => {
                    let o = op[1].as_object().unwrap();
                    if let Some(v) = o.get("now") {
                        c.doors.now = f(v);
                    }
                    if let Some(v) = o.get("online") {
                        c.doors.online = *v == json!(true);
                    }
                    if let Some(v) = o.get("session") {
                        c.doors.session = session_of(v);
                    }
                    if let Some(v) = o.get("me") {
                        c.doors.me = v.as_str().map(str::to_string);
                    }
                    Value::Null
                }
                other => panic!("no op {other}"),
            };
            let here = format!("scenario {si} step {k} {op:?}");
            let calls = Value::Array(c.doors.calls[c0..].to_vec());
            assert!(same(&calls, &step["calls"]), "{here} calls:\n js   {}\n rust {calls}", step["calls"]);
            assert!(same(&res, &step["res"]), "{here} answer:\n js   {}\n rust {res}", step["res"]);
            let says = json!(c.doors.says[s0..]);
            assert!(same(&says, &step["says"]), "{here} says:\n js   {}\n rust {says}", step["says"]);
            assert_eq!(json!(c.doors.saved), step["saved"], "{here} saved");
            let x = c.state();
            let state = json!({"cakes": opt_num(x.cakes), "bowls": opt_num(x.bowls), "wares": x.wares, "given": opt_num(x.given),
                "taken": opt_num(x.taken), "offerings": x.offerings, "open": x.open, "today": opt_num(x.today),
                "todayDay": opt_num(x.today_day), "fullDay": opt_num(x.full_day)});
            assert!(same(&state, &step["state"]), "{here} state:\n js   {}\n rust {state}", step["state"]);
            assert_eq!(json!(c.shut()), step["shut"], "{here} shut");
            // unbound, the JS reads the device's own clock: its day is not the scenario's
            if c.bound() {
                let t = c.finds_today();
                let today = json!({"found": opt_num(t.found), "max": t.max, "full": t.full, "resetMs": t.reset_ms});
                assert!(same(&today, &step["today"]), "{here} today:\n js   {}\n rust {today}", step["today"]);
            }
            let pending =
                c.pending().map_or(Value::Null, |p| json!({"rid": p.rid, "ware": p.ware, "account": p.account}));
            assert!(same(&pending, &step["pending"]), "{here} pending:\n js   {}\n rust {pending}", step["pending"]);
            let pack: Vec<Value> = c
                .doors
                .pack
                .iter()
                .map(|it| {
                    json!([
                        it.get("group"),
                        it.get("templateIndex"),
                        it.get("stackCount").cloned().unwrap_or(Value::Null),
                        it.get("bound").cloned().unwrap_or(Value::Null)
                    ])
                })
                .collect();
            assert!(same(&json!(pack), &step["pack"]), "{here} pack:\n js   {}\n rust {}", step["pack"], json!(pack));
            steps += 1;
        }
    }
    assert!(steps >= 1500, "{steps} steps");
}

// ═══ THE BATTLE PASS ════════════════════════════════════════════════════════════════════════════════════════════════

use dfo_trades::pass::client::{pass_foe_source, PassClient, PassDoors, PassEvent};
use dfo_trades::pass::{self as bp, host as ph, maul as pm, words as pw, world as sw};
use std::collections::HashMap;

fn strs(v: &Value) -> Vec<String> {
    v.as_array().map_or_else(Vec::new, |l| l.iter().filter_map(|s| s.as_str().map(str::to_string)).collect())
}
fn season_json(s: &bp::Season) -> Value {
    let stages: Vec<Value> =
        s.stages.iter().map(|g| json!({"key": g.key, "fromMs": num(g.from_ms), "toMs": num(g.to_ms)})).collect();
    json!({"id": s.id, "fromMs": num(s.from_ms), "toMs": num(s.to_ms), "tracksFromMs": num(s.tracks_from_ms), "stages": stages})
}
fn challenge_json(c: &bp::Challenge) -> Value {
    json!({"stage": c.stage, "key": c.key, "sources": c.sources, "n": num(c.n), "aurum": num(c.aurum)})
}
fn panels_json(season: &str, track: &str) -> Value {
    let p: Vec<Value> = bp::pass_panels_of(season, track)
        .iter()
        .map(|p| {
            let items: Vec<Value> = p.items.iter().map(|x| json!({"grant": x.grant, "aurum": num(x.aurum)})).collect();
            json!({"open": num(p.open), "items": items})
        })
        .collect();
    Value::Array(p)
}

#[test]
fn pass_law() {
    let s1 = Some(&bp::PASS_SEASONS[0]);
    let id = |s: Option<&bp::Season>| s.map_or(Value::Null, |s| json!(s.id));
    check("pass.json", 1700, |name, a| {
        let t = || f(&a[0]);
        Some(match name {
            "passSeasonAt" => id(bp::pass_season_at(t())),
            "passSeasonShown" => id(bp::pass_season_shown(t())),
            "passStageAt" if a.len() == 2 => json!(bp::pass_stage_at(None, f(&a[1]))),
            "passStageAt" => json!(bp::pass_stage_at(s1, t())),
            "passOpen" => json!(bp::pass_open(s1, t())),
            "passTracksOpen" => json!(bp::pass_tracks_open(s1, t())),
            "PASS_SEASONS" => Value::Array(bp::PASS_SEASONS.iter().map(season_json).collect()),
            "passSeasonById" => id(bp::pass_season_by_id(a[0].as_str().unwrap())),
            "passFindAurum" => num(bp::pass_find_aurum(a[0].as_str().unwrap(), f(&a[1]))),
            "PASS_CHALLENGES" => Value::Array(bp::PASS_CHALLENGES.iter().map(challenge_json).collect()),
            "passChallengeOf" => bp::pass_challenge_of(a[0].as_str().unwrap()).map_or(Value::Null, challenge_json),
            "PASS_PANELS" => json!({"s1": {"free": panels_json("s1", "free"), "premium": panels_json("s1", "premium")}}),
            "constants" => json!({
                "premium": bp::PASS_PREMIUM_AURUM.iter().map(|(k, v)| (k.to_string(), num(*v))).collect::<serde_json::Map<_, _>>(),
                "tracks": bp::PASS_TRACKS, "asks": num(bp::PASS_DAY_ASKS), "aurum": num(bp::PASS_DAY_AURUM),
                "findsFrom": num(bp::PASS_FINDS_FROM_MS), "constructs": bp::PASS_CONSTRUCT_MOBILES, "grants": bp::pass_all_grants(),
                "retry": [num(dfo_trades::pass::client::PASS_FIND_RETRY_MS), num(dfo_trades::pass::client::PASS_FIND_RETRY_MAX_MS),
                    dfo_trades::pass::client::PASS_FINDS_STORE, num(dfo_trades::pass::client::PASS_FIND_KEEP_MS)],
            }),
            "passItemOf" => bp::pass_item_of(a[0].as_str().unwrap(), a[1].as_str().unwrap()).map_or(Value::Null, |x| {
                json!({"season": x.season, "track": x.track, "panel": x.panel, "open": num(x.open), "aurum": num(x.aurum)})
            }),
            "passSpentOn" => num(bp::pass_spent_on(a[0].as_str().unwrap(), a[1].as_str().unwrap(), &strs(&a[2]))),
            "passPanelOpen" => json!(bp::pass_panel_open(a[0].as_str().unwrap(), a[1].as_str().unwrap(), f(&a[2]), &strs(&a[3]))),
            "passBuyBlock" => {
                let b = bp::pass_buy_block(a[0].as_str().unwrap(), a[1].as_str().unwrap(), a[2] == json!(true), &strs(&a[3]), f(&a[4]));
                b.map_or(Value::Null, |b| json!(b))
            }
            "passItemsOf" => json!(bp::pass_items_of(a[0].as_str().unwrap_or(""))),
            "passKeysOf" => json!(bp::pass_keys_of(&strs(&a[0]), a[1].as_str().unwrap())),
            "passCardOf" => bp::pass_card_of(&a[0]).unwrap_or(Value::Null),
            "passFoeSource" => pass_foe_source(&a[0]).map_or(Value::Null, |s| json!(s)),
            other => panic!("no case {other}"),
        })
    });
}

fn bay_scan(v: &Value) -> sw::BayScan {
    sw::BayScan {
        by_region: v["byRegion"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (r[0].as_i64().unwrap(), r[1].as_array().unwrap().iter().filter_map(Value::as_i64).collect()))
            .collect(),
        towns: v["towns"].as_array().unwrap().clone(),
        town_at: v["townAt"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, i)| (k.parse().unwrap(), i.as_u64().unwrap() as usize))
            .collect(),
    }
}
fn theatre_scan(v: &Value) -> sw::TheatreScan {
    let pairs = |k: &str| v[k].as_array().cloned().unwrap_or_default();
    sw::TheatreScan {
        theatre: v["theatre"].as_i64().unwrap(),
        by_area: pairs("byArea")
            .iter()
            .map(|r| (r[0].as_i64().unwrap(), r[1].as_array().unwrap().iter().filter_map(Value::as_i64).collect()))
            .collect(),
        towns: v["towns"].as_array().cloned().unwrap_or_default(),
        town_of: pairs("townOf")
            .iter()
            .map(|r| (r[0].as_i64().unwrap(), r[1].as_u64().unwrap() as usize))
            .collect::<HashMap<_, _>>(),
    }
}
fn fissure_json(x: &sw::Fissure) -> Value {
    json!({"key": x.key, "n": x.n, "stage": x.stage, "region": x.region, "area": x.area, "theatre": x.theatre, "k": x.k,
        "heart": x.heart, "px": x.px, "py": x.py, "town": x.town, "near": x.near, "regionName": x.region_name,
        "spot": [num(x.spot[0]), num(x.spot[1])], "yaw": num(x.yaw), "site": x.site, "hSite": x.h_site})
}
fn fissure_of(v: &Value) -> sw::Fissure {
    let i = |k: &str| v[k].as_i64().unwrap();
    let s = |k: &str| v[k].as_str().unwrap().to_string();
    sw::Fissure {
        key: s("key"),
        n: i("n"),
        stage: i("stage"),
        region: i("region"),
        area: i("area"),
        theatre: i("theatre"),
        k: v["k"].as_u64().unwrap() as usize,
        heart: v["heart"] == json!(true),
        px: i("px"),
        py: i("py"),
        town: Some(v["town"].clone()).filter(|t| !t.is_null()),
        near: s("near"),
        region_name: s("regionName"),
        spot: [f(&v["spot"][0]), f(&v["spot"][1])],
        yaw: f(&v["yaw"]),
        site: s("site"),
        h_site: v["hSite"].as_str().map(str::to_string),
    }
}
fn fissures_json(l: &[sw::Fissure]) -> Value {
    Value::Array(l.iter().map(fissure_json).collect())
}

#[test]
fn season_world() {
    let w = &English;
    let n = check("season.json", 2600, |name, a| {
        let i = |k: usize| a[k].as_i64().unwrap();
        Some(match name {
            "seasonStageAt" => sw::season_stage_at(f(&a[0])).map_or(Value::Null, |s| json!({"season": s.season.id, "n": s.n, "stage": s.stage})),
            "tremorAt" => sw::tremor_at(f(&a[0])).map_or(Value::Null, |t| {
                json!({"hour": num(t.hour), "since": num(t.since), "stage": t.stage, "share": num(t.share), "kick": num(t.kick)})
            }),
            "fissureRoll" => json!(sw::fissure_roll(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]))),
            "fissureSpotLocal" => {
                let s = sw::fissure_spot_local(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]));
                json!([num(s[0]), num(s[1])])
            }
            "areaName" => json!(sw::area_name(i(0))),
            "stageFissures" => fissures_json(&sw::stage_fissures(i(0), i(1), &bay_scan(&a[2]), None)),
            "theatreFissures" => fissures_json(&sw::theatre_fissures(i(0), i(1), &theatre_scan(&a[2]), None, &|a| a >= 0)),
            "areaBox" => sw::area_box(&theatre_scan(&a[0]), i(1)).map_or(Value::Null, |b| json!(b)),
            "areaFissures" if a[0] == json!("bay-theatre") => {
                let sc = sw::TheatreScan { theatre: 0, by_area: vec![(5, vec![1])], ..Default::default() };
                fissures_json(&sw::area_fissures(i(1), i(2), i(3), &sc, None))
            }
            "areaFissures" => fissures_json(&sw::area_fissures(i(0), i(1), i(2), &theatre_scan(&a[3]), None)),
            "fissureUnderGate" => {
                let g = a[1].as_object().map(|g| (g["px"].as_i64().unwrap(), g["py"].as_i64().unwrap()));
                json!(sw::fissure_under_gate(&fissure_of(&a[0]), g))
            }
            "fissureRoster" => json!(sw::fissure_roster(&fissure_of(&a[0]))),
            "constants" => json!({
                "salt": num(sw::SEASON_SALT), "every": num(sw::TREMOR_EVERY_MS), "ms": num(sw::TREMOR_MS), "kick": sw::TREMOR_KICK,
                "by": sw::FISSURES_BY_STAGE, "heart": sw::HEART_STAGE, "apart": sw::FISSURE_APART_PX, "draws": sw::FISSURE_DRAWS,
                "gate": sw::FISSURE_GATE_PX, "road": num(sw::FISSURE_ROAD_M), "roster": sw::FISSURE_ROSTER, "escort": sw::HEART_ESCORT,
                "colossus": sw::COLOSSUS_MOBILE,
                "host": [num(ph::SEASON_BUILD_M), num(ph::SEASON_STEAM_M), num(ph::SEASON_STEAM_MS), num(ph::SEASON_HUM_M),
                    num(ph::SEASON_HUM_MS), num(ph::SEASON_SPRING_M), [num(ph::SEASON_RING_M[0]), num(ph::SEASON_RING_M[1])],
                    num(ph::SEASON_LEAVE_M), num(ph::SEASON_QUIET_MS), num(ph::SEASON_ORPHAN_MS), num(ph::SEASON_RESTAND_MS),
                    num(ph::SEASON_ALERT_M), ph::COLOSSUS_TRAITS, num(ph::COLOSSUS_BAR_M), num(ph::TREMOR_KICK_MS),
                    num(ph::TREMOR_DUST_MS), ph::SEASON_QUIET_STORE, ph::SEASON_MAUL_ASKS, num(ph::SEASON_MAUL_ASK_MS),
                    ph::SEASON_MAUL_HELD_STORE, num(ph::SEASON_MAUL_REASK_MS), ph::fissure_bucket("1.2.3.0")],
                "maul": {"record": pm::resonant_maul(), "template": pm::RESONANT_MAUL_TEMPLATE, "material": pm::RESONANT_MAUL_MATERIAL},
            }),
            "words" => json!({
                "tremor": (0..3).map(|s| pw::tremor_text(w, s).unwrap_or_default()).collect::<Vec<_>>(),
                "fissure": {"name": pw::fissure_name(w), "heart": pw::fissure_heart(w), "near": pw::fissure_near(w, "Wayrest"),
                    "guards": pw::fissure_guards(w), "wakes": pw::fissure_wakes(w), "quiet": pw::fissure_quiet(w), "legend": pw::fissure_legend(w)},
                "colossus": {"name": pw::colossus_name(w), "wakes": pw::colossus_wakes(w, "Wayrest"), "falls": pw::colossus_falls(w),
                    "maul": pw::colossus_maul(w)},
            }),
            other => panic!("no case {other}"),
        })
    });
    assert!(n > 0);
}

/// The fake service and host the fixture drove the JS's client with, every ask answered as the JS's was.
struct PassFake {
    now: f64,
    online: bool,
    me: Option<String>,
    guest: bool,
    flip: i64,
    store: Option<String>,
    calls: Vec<Value>,
    answers: VecDeque<Value>,
    events: Vec<Value>,
    waits: Vec<f64>,
    rid: u64,
}
impl PassDoors for PassFake {
    fn online(&self) -> bool {
        self.online
    }
    fn now_ms(&self) -> f64 {
        self.now
    }
    fn me(&self) -> Option<String> {
        self.me.clone()
    }
    fn guest(&self) -> bool {
        self.guest
    }
    fn call(&mut self, method: &str, args: Vec<Value>) -> Option<Value> {
        let a = self.answers.pop_front().unwrap_or_else(|| json!({"throw": true}));
        self.calls.push(json!([method, args, a]));
        if a.get("throw").is_some() {
            None
        } else {
            Some(a["value"].clone())
        }
    }
    fn on_event(&mut self, e: PassEvent) {
        self.events.push(match e {
            PassEvent::Challenge { key, aurum } => json!({"kind": "challenge", "key": key, "aurum": num(aurum)}),
            PassEvent::Full => json!({"kind": "full"}),
        });
    }
    fn wait(&mut self, ms: f64) {
        self.waits.push(ms);
        self.flip -= 1;
        if self.flip <= 0 {
            self.online = false;
        }
    }
    fn rid(&mut self) -> String {
        self.rid += 1;
        format!("{:016x}", self.rid)
    }
    fn storage_get(&self, key: &str) -> Option<String> {
        (key == dfo_trades::pass::client::PASS_FINDS_STORE).then(|| self.store.clone()).flatten()
    }
    fn storage_set(&mut self, key: &str, value: String) {
        if key == dfo_trades::pass::client::PASS_FINDS_STORE {
            self.store = Some(value);
        }
    }
}

#[test]
fn pass_client_scenarios() {
    let fx = common::fixture(G, "pass_client.json");
    let mut steps = 0;
    for (si, sc) in fx.as_array().unwrap().iter().enumerate() {
        let st = &sc["start"];
        let answers: VecDeque<Value> = sc["steps"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| s["calls"].as_array().unwrap().iter().map(|c| c[2].clone()))
            .collect();
        let fake = PassFake {
            now: f(&st["now"]),
            online: st["online"] == json!(true),
            me: st["me"].as_str().map(str::to_string),
            guest: st["guest"] == json!(true),
            flip: st["flip"].as_i64().unwrap(),
            store: st["store"].as_str().map(str::to_string),
            calls: vec![],
            answers,
            events: vec![],
            waits: vec![],
            rid: 0,
        };
        let mut c = PassClient::new(fake);
        for (k, step) in sc["steps"].as_array().unwrap().iter().enumerate() {
            let op = step["op"].as_array().unwrap();
            let (c0, e0, w0) = (c.doors.calls.len(), c.doors.events.len(), c.doors.waits.len());
            let s = |i: usize| op[i].as_str().unwrap_or("");
            let res = match s(0) {
                "bind" => {
                    c.bind();
                    Value::Null
                }
                "unbind" => {
                    c.unbind();
                    Value::Null
                }
                "refresh" => json!(c.refresh()),
                "find" => num(c.ask_pass_find(s(1))),
                "kill" => {
                    c.player_kill(op[1].as_u64().unwrap(), &op[2]);
                    Value::Null
                }
                "acts" => {
                    let kinds: Vec<&str> = op[1].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
                    c.hear_acts(&kinds);
                    Value::Null
                }
                "quest" => {
                    c.quest_ended(op[1] == json!(true));
                    Value::Null
                }
                "bounty" => num(c.bounty_paid()),
                "set" => {
                    let o = op[1].as_object().unwrap();
                    if let Some(v) = o.get("now") {
                        c.doors.now = f(v);
                    }
                    if let Some(v) = o.get("online") {
                        c.doors.online = *v == json!(true);
                    }
                    if let Some(v) = o.get("me") {
                        c.doors.me = v.as_str().map(str::to_string);
                    }
                    if let Some(v) = o.get("guest") {
                        c.doors.guest = *v == json!(true);
                    }
                    if let Some(v) = o.get("flip") {
                        c.doors.flip = v.as_i64().unwrap();
                    }
                    Value::Null
                }
                other => panic!("no op {other}"),
            };
            let here = format!("scenario {si} step {k} {op:?}");
            let calls = Value::Array(c.doors.calls[c0..].to_vec());
            assert!(same(&calls, &step["calls"]), "{here} calls:\n js   {}\n rust {calls}", step["calls"]);
            assert!(same(&res, &step["res"]), "{here} answer:\n js   {}\n rust {res}", step["res"]);
            let events = Value::Array(c.doors.events[e0..].to_vec());
            assert!(same(&events, &step["events"]), "{here} events:\n js   {}\n rust {events}", step["events"]);
            let waits: Vec<Value> = c.doors.waits[w0..].iter().map(|w| num(*w)).collect();
            assert!(same(&json!(waits), &step["waits"]), "{here} waits:\n js   {}\n rust {waits:?}", step["waits"]);
            let state = c.state().cloned().unwrap_or(Value::Null);
            assert!(same(&state, &step["state"]), "{here} state:\n js   {}\n rust {state}", step["state"]);
            assert_eq!(json!(c.live()), step["live"], "{here} live");
            let store =
                c.doors.store.as_deref().map_or(Value::Null, |s| serde_json::from_str(s).unwrap_or_else(|_| json!(s)));
            assert!(same(&store, &step["store"]), "{here} store:\n js   {}\n rust {store}", step["store"]);
            assert_eq!(json!(c.doors.online), step["online"], "{here} online");
            steps += 1;
        }
    }
    assert!(steps >= 1500, "{steps} steps");
}

// The season host's rule parts live in closures the JS cannot reach from outside; held to the JS's lines here.
#[test]
fn season_host_parts() {
    use ph::{camp_reach, presence, should_stand, CampReach, Presence, StandAsk, StandWord};
    assert_eq!(presence(false, 700.0), Presence::Keep);
    assert_eq!(presence(false, 700.1), Presence::Skip);
    assert_eq!(presence(true, 840.0), Presence::Keep);
    assert_eq!(presence(true, 840.1), Presence::Leave);
    assert_eq!(camp_reach(90.0), CampReach::MaybeStand);
    assert_eq!(camp_reach(150.0), CampReach::Hold);
    assert_eq!(camp_reach(260.1), CampReach::GiveUp);
    let t = 1.0e6;
    let a = StandAsk {
        pending: 0,
        own_live: 0,
        pup_live: 0,
        stand_at: t - 5000.0,
        quiet_at: None,
        peer_sprang: false,
        peer_held_ago: 0.0,
    };
    assert_eq!(should_stand(&a, t), StandWord::Stand);
    assert_eq!(should_stand(&StandAsk { stand_at: t - 4999.0, ..a }, t), StandWord::No);
    assert_eq!(should_stand(&StandAsk { pending: 1, ..a }, t), StandWord::No);
    assert_eq!(should_stand(&StandAsk { quiet_at: Some(t - 1000.0), ..a }, t), StandWord::No);
    assert_eq!(should_stand(&StandAsk { quiet_at: Some(t - ph::SEASON_QUIET_MS), ..a }, t), StandWord::Stand);
    assert_eq!(should_stand(&StandAsk { peer_sprang: true, peer_held_ago: 9999.0, ..a }, t), StandWord::No);
    assert_eq!(should_stand(&StandAsk { peer_sprang: true, peer_held_ago: f64::NAN, ..a }, t), StandWord::No);
    assert_eq!(
        should_stand(&StandAsk { peer_sprang: true, peer_held_ago: 10_000.0, ..a }, t),
        StandWord::ForgetPeerThenStand
    );

    let mut q = ph::QuietBook::read(Some(r#"{"a|1":5,"b|2":"x","c|3":null}"#));
    assert_eq!(q.0.len(), 1);
    assert!(ph::QuietBook::read(Some("nope")).0.is_empty());
    let text = q.keep(ph::QuietBook::key("me", "1.0.5.0"), ph::SEASON_QUIET_MS + 10.0);
    assert_eq!(text, r#"{"me|1.0.5.0":1200010}"#);
    assert_eq!(q.at("me|1.0.5.0"), Some(1_200_010.0));

    // the tremor's first frames of Season One's first hour
    let s0 = bp::PASS_SEASONS[0].from_ms;
    let mut beat = ph::TremorBeat::default();
    let q1 = beat.frame(&English, s0, true);
    assert_eq!(q1.say.as_deref(), Some("The ground shudders. Far below, brass grinds on brass."));
    assert_eq!((q1.kick, q1.dust), (Some(0.0), true));
    let q2 = beat.frame(&English, s0 + 349.0, true);
    assert_eq!(q2, ph::Quake::default());
    let q3 = beat.frame(&English, s0 + 350.0, false);
    assert_eq!((q3.say.is_none(), q3.kick.is_some(), q3.dust), (true, true, false));
    assert_eq!(beat.frame(&English, s0 + 7000.0, true), ph::Quake::default());

    let mut asks = vec![
        json!({"ok": false, "error": "offline"}),
        json!({"ok": false, "status": 503}),
        json!({"ok": true, "data": {"day": 7}}),
    ]
    .into_iter();
    let mut waits = vec![];
    let got = ph::claim_maul(&mut || asks.next(), &mut |ms| waits.push(ms), &mut || {});
    assert_eq!((got, waits), (ph::MaulClaim::Yes { day: json!(7) }, vec![4000.0, 4000.0]));
    let mut taken = 0;
    let got = ph::claim_maul(&mut || Some(json!({"ok": false, "error": "taken"})), &mut |_| {}, &mut || taken += 1);
    assert_eq!((got, taken), (ph::MaulClaim::Refused, 1));
    assert_eq!(
        ph::claim_maul(&mut || Some(json!({"ok": false, "error": "server"})), &mut |_| {}, &mut || {}),
        ph::MaulClaim::NoAnswer
    );
    assert_eq!(ph::claim_maul(&mut || None, &mut |_| {}, &mut || {}), ph::MaulClaim::Thrown);

    let held = ph::read_held(Some(
        r#"{"0123456789abcdef":{"who":"me","day":3},"0123456789ABCDEF":{"who":"me"},"0123456789abcdee":{"day":1},"x":1}"#,
    ));
    assert_eq!(held.len(), 1);
    assert_eq!((held[0].1.day.clone(), held[0].1.who.as_str()), (json!(3), "me"));
    assert!(ph::read_held(Some("[1]")).is_empty());
}
