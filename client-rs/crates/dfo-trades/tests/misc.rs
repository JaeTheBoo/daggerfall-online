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
                let mut l = vec![Item::from_value(&json!({"group": "UselessItems2", "templateIndex": 585, "stackCount": 4})).unwrap()];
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
    let has_result = si % 2 == 0;
    let start = |host: &mut LockpickHost, pack: &mut Vec<Item>| {
        let p = Picker { items: pack, level: 4.0, skill: 31.0, agility: 63.0 };
        match kind {
            "begin" => host.begin(
                &English,
                &p,
                lh::LockAsk { lock: 7.0, chance: 40.0, key: key.clone(), what: None, exterior: false, tail: Tail::Plain },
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
                let mut d = Door { state: a[0].as_str().unwrap().into(), current_lock_value: f(&a[1]), failed_skill_level: f(&a[2]) };
                let (ok, calls) = lh::attempt_lockpicking(&mut d, a[3] == json!(true), 22.0, 6.0, f(&a[4]));
                json!([ok, graph_calls(&calls), {"currentLockValue": d.current_lock_value, "failedSkillLevel": d.failed_skill_level}])
            }
            "lockpicked" => {
                let mut d = Door { state: a[0].as_str().unwrap().into(), current_lock_value: f(&a[1]), failed_skill_level: 0.0 };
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
