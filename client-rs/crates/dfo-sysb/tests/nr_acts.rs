//! The nr group's rules, part two, against the JS: conformance/fixtures/sysb/nr_acts.json and nr_levels.json.

mod common;

use std::cell::RefCell;

use common::{check, f, num};
use dfo_items::Item;
use dfo_sysb::nr::oblivion_leveling as ol;
use dfo_sysb::nr::offline_copy::{days_between, sane_save_clock, shift_stock_date};
use dfo_sysb::nr::pan_act::{law as pan_law, pan_window, PanAct};
use dfo_sysb::nr::plane_act::{grain_at, plane_tolerance, PlaneAct};
use dfo_sysb::nr::poisons as poi;
use dfo_sysb::nr::quest_home as qh;
use dfo_sysb::nr::realm_customs::{customs_lines, reclaim_lines, Reclaimed, Settled};
use serde_json::{json, Value};

fn mulberry32(mut a: u32) -> impl FnMut() -> f64 {
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}
fn entry(e: Option<&poi::PoisonEntry>) -> Value {
    e.map_or(Value::Null, |e| {
        json!({
            "poison": e.poison, "state": e.state, "minutesToStart": num(e.minutes_to_start),
            "minutesRemaining": num(e.minutes_remaining), "lastMinute": e.last_minute,
            "statMods": e.stat_mods.iter().map(|(k, v)| json!([k, num(*v)])).collect::<Vec<_>>(),
            "positiveStatsRemoved": e.positive_stats_removed, "ended": e.ended,
        })
    })
}
fn opt_num(v: Option<f64>) -> Value {
    v.map_or(Value::Null, num)
}
fn s_of(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

fn pan(a: &[Value]) -> Value {
    let o = &a[0];
    let pans = o.get("pans").map_or(pan_law::PANS, f);
    let done = o.get("done").map_or([pan_law::LO, pan_law::LO + pan_law::W], |d| [f(&d[0]), f(&d[1])]);
    let gentle = o.get("gentle").and_then(Value::as_bool).unwrap_or(false);
    let mut act = PanAct::new(pans, done, gentle, mulberry32(f(&a[2]) as u32));
    let mut out = Vec::new();
    for st in a[1].as_array().unwrap() {
        let mut got = Value::Null;
        match st[0].as_str().unwrap() {
            "tick" => act.tick(f(&st[1])),
            "take" => got = act.take(f(&st[1])).map_or(Value::Null, Value::from),
            _ => act.cancel(),
        }
        let r = act.report();
        out.push(json!({
            "got": got, "heat": num(act.heat), "inWindow": act.in_window(),
            "report": { "pans": r.pans, "hits": r.hits, "burnt": r.burnt, "clean": r.clean },
        }));
    }
    Value::Array(out)
}

fn plane(a: &[Value]) -> Value {
    let mut act = PlaneAct::new(40.0, 1.2, a[2].as_bool().unwrap(), f(&a[1]));
    let mut out = Vec::new();
    for st in a[0].as_array().unwrap() {
        let mut got = Value::Null;
        match st[0].as_str().unwrap() {
            "press" => got = act.press(f(&st[1]), f(&st[2]), f(&st[3])).into(),
            "move" => act.move_to(f(&st[1]), f(&st[2]), f(&st[3])),
            "release" => act.release(),
            _ => act.cancel(),
        }
        let report = act.report().map_or(
            Value::Null,
            |r| json!({ "clean": r.clean, "deviation": num(r.deviation), "seconds": num(r.seconds), "slips": r.slips }),
        );
        out.push(json!({ "got": got, "progress": num(act.progress()), "report": report, "slips": act.slips }));
    }
    Value::Array(out)
}

fn course(a: &[Value]) -> Value {
    let mut r = mulberry32(f(&a[1]) as u32);
    let Some(mut e) = poi::start_poison(f(&a[0]), 0.0, &mut r, |_| false) else { return Value::Null };
    let wired = a[2].as_bool().unwrap();
    let alert = a[3].as_bool().unwrap();
    let calls = RefCell::new(Vec::<Value>::new());
    let mut out = Vec::new();
    for m in a[4].as_array().unwrap() {
        calls.borrow_mut().clear();
        let mut hurt = |v: f64| calls.borrow_mut().push(json!(["hurt", v]));
        let mut df = |v: f64| calls.borrow_mut().push(json!(["drainFatigue", v]));
        let mut dm = |v: f64| calls.borrow_mut().push(json!(["drainMagicka", v]));
        let mut rf = |v: f64| calls.borrow_mut().push(json!(["restoreFatigue", v]));
        let mut rm = |v: f64| calls.borrow_mut().push(json!(["restoreMagicka", v]));
        let mut al = |s: &str| calls.borrow_mut().push(json!(["alert", s]));
        let mut sinks = poi::Sinks::default();
        if wired {
            sinks.hurt = Some(&mut hurt);
            sinks.drain_fatigue = Some(&mut df);
            sinks.drain_magicka = Some(&mut dm);
            sinks.restore_fatigue = Some(&mut rf);
            sinks.restore_magicka = Some(&mut rm);
        }
        if alert {
            sinks.alert = Some(&mut al);
        }
        poi::update_poison_entry(&mut e, f(m), &mut sinks, &mut r);
        drop(sinks);
        out.push(json!({ "m": m, "entry": entry(Some(&e)), "calls": calls.borrow().clone() }));
    }
    Value::Array(out)
}

fn mint(a: &[Value]) -> Value {
    let mut items: Vec<Item> = Vec::new();
    let mut meta = Vec::new();
    for p in a[2].as_array().unwrap() {
        items.push(Item::from_value(&p["daggerfallUnityItem"]).unwrap_or_default());
        meta.push((
            p["isItem"].as_bool().unwrap_or(false),
            s_of(&p["symbol"]["original"]),
            p["goldPaid"].as_bool().unwrap_or(false),
        ));
    }
    let mut pieces: Vec<qh::QuestPiece> = items
        .iter_mut()
        .zip(&meta)
        .filter(|(_, m)| m.0)
        .map(|(item, m)| qh::QuestPiece { symbol: m.1.clone(), gold_paid: m.2, item })
        .collect();
    let roll = a[1].as_f64();
    let n = qh::quest_mint_laid(a[0].as_str(), roll, &mut pieces, &a[3], &a[4]);
    drop(pieces);
    json!({ "n": n, "after": items.iter().map(|i| Value::Object(i.0.clone())).collect::<Vec<_>>() })
}

fn adopted(a: &[Value]) -> Value {
    let home = qh::QuestHome::new(true, &json!({ "sd": "0123456789abcdef", "n": 11 })).unwrap();
    let mut items: Vec<Item> =
        a[1].as_array().unwrap().iter().map(|p| Item::from_value(&p["daggerfallUnityItem"]).unwrap()).collect();
    let syms: Vec<String> = a[1].as_array().unwrap().iter().map(|p| s_of(&p["symbol"]["original"])).collect();
    let mut pieces: Vec<qh::QuestPiece> = items
        .iter_mut()
        .zip(&syms)
        .map(|(item, s)| qh::QuestPiece { symbol: s.clone(), gold_paid: false, item })
        .collect();
    let roll = a[0].as_f64();
    let drawn = qh::quest_adopted(&home, "Late", roll, &mut pieces);
    drop(pieces);
    let mut h2 = home.clone();
    let frame = drawn.map_or(Value::Null, |r| h2.take_frame("Late", r, None, None, None));
    json!({
        "asked": drawn.is_some(),
        "roll": drawn.or(roll).map_or(Value::Null, Value::from),
        "keys": items.iter().map(|i| i.get("questKey").cloned().unwrap_or(Value::Null)).collect::<Vec<_>>(),
        "frame": frame,
    })
}

fn settled(v: &Value) -> Settled {
    let g = |k: &str| v.get(k).map_or(0.0, f);
    Settled {
        called: g("called"),
        owed: g("owed"),
        wealth: g("wealth"),
        allowance: g("allowance"),
        taken: g("taken"),
        crossed: v.get("crossed").and_then(Value::as_array).map_or(vec![], |a| a.iter().map(s_of).collect()),
        fleet: g("fleet"),
        rest_kept: g("restKept"),
        cards_kept: g("cardsKept"),
        card_worth: g("cardWorth"),
        card_allowance: g("cardAllowance"),
        decks_short: g("decksShort"),
    }
}

#[test]
fn nr_acts_match_js() {
    check("nr_acts.json", 800, |name, a| match name {
        "isDrugType" => poi::is_drug_type(f(&a[0])).into(),
        "startPoison" => {
            let mut r = mulberry32(f(&a[1]) as u32);
            let already = a[2].as_bool().unwrap();
            let t = f(&a[0]);
            let e = poi::start_poison(t, 1000.0, &mut r, |p| already && p == t);
            json!({ "entry": entry(e.as_ref()), "next": r() })
        }
        "poisonCourse" => course(a),
        "curePoisonEntry" => {
            let mut e = poi::start_poison(131.0, 0.0, &mut mulberry32(3), |_| false).unwrap();
            poi::cure_poison_entry(&mut e);
            entry(Some(&e))
        }
        "inflictPoison" => {
            let mut r = mulberry32(f(&a[3]) as u32);
            let mut st = |_: &mut dyn FnMut() -> f64| 0.0;
            let e =
                poi::inflict_poison(a[2].as_bool().unwrap(), f(&a[1]), f(&a[0]), true, 77.0, &mut r, &mut st, |_| {
                    false
                });
            json!({ "entry": entry(e.as_ref()), "next": r() })
        }
        "rollEnemyWeaponPoison" => {
            let mut r = mulberry32(f(&a[2]) as u32);
            let got = poi::roll_enemy_weapon_poison(f(&a[0]), f(&a[1]), &mut r);
            json!({ "got": opt_num(got), "next": r() })
        }
        "panWindow" => {
            let w = pan_window(f(&a[0]), f(&a[1]), a[2].as_bool().unwrap());
            json!([num(w[0]), num(w[1])])
        }
        "panAct" => pan(a),
        "panRate" => {
            let v = if a[0] == "NaN" { f64::NAN } else { 7.0 };
            num(PanAct::new(pan_law::PANS, [0.6, 0.72], false, move || v).rate)
        }
        "planeTolerance" => num(plane_tolerance(f(&a[0]), f(&a[1]))),
        "grainAt" => num(grain_at(f(&a[0]), f(&a[1]))),
        "planeAct" => plane(a),
        "questKeyOf" => qh::quest_key_of(&s_of(&a[0]), f(&a[1]), &s_of(&a[2])).into(),
        "questDiceName" => qh::quest_dice_name(&s_of(&a[0]), f(&a[1]), &s_of(&a[2]), &s_of(&a[3])).into(),
        "setQuestHome" => qh::QuestHome::new(a[0].as_bool().unwrap(), &a[1]).map_or(Value::Null, |h| num(h.n)),
        "questTook" => {
            let mut h = qh::QuestHome::new(true, &json!({ "sd": "0123456789abcdef", "n": 4 })).unwrap();
            let q = &a[0];
            let roll = f(&q["questRoll"]);
            if !dfo_sysb::js::is_safe_integer(roll) {
                return json!({ "ok": false, "frame": null, "next": h.n });
            }
            let faction = q.get("factionId");
            let guild = if faction.is_some_and(|v| dfo_sysb::js::truthy(Some(v))) { Some(&a[1]) } else { None };
            let frame = h.take_frame(q["questName"].as_str().unwrap(), roll, faction, Some(&a[2]), guild);
            let ok = h.took(&a[3]);
            json!({ "ok": ok, "frame": frame, "next": h.n })
        }
        "questMintLaid" => mint(a),
        "questAdopted" => adopted(a),
        "questOver" => qh::over_frame("Q", dfo_sysb::js::truthy(Some(&a[0])), a[1].as_str()),
        "questRegardTold" => qh::regard_frame("Q", &a[0], &a[1], &a[2]).unwrap_or(Value::Null),
        "questLawTold" => qh::law_frame("Q", &a[0]).unwrap_or(Value::Null),
        "reclaimLines" => {
            let back = (!a[0].is_null()).then(|| Reclaimed {
                houses: a[0]["houses"].as_array().unwrap().iter().map(s_of).collect(),
                ship: a[0]["ship"].as_bool().unwrap(),
                pieces: f(&a[0]["pieces"]),
            });
            json!(reclaim_lines(back.as_ref()))
        }
        "customsLines" => json!(customs_lines(&settled(&a[0]), a[1].as_bool().unwrap())),
        "saneSaveClock" => opt_num(sane_save_clock(a[0].as_f64().or_else(|| common::tagged(&a[0])))),
        "stockShift" => {
            let (own, world, d) = (f(&a[0]), f(&a[1]), f(&a[2]));
            // the copy moves its stock days only when the clocks differ and so do their days
            let days = days_between(own, world);
            let moved = if own.floor() - world.floor() == 0.0 || days == 0.0 { d } else { shift_stock_date(d, days) };
            if moved.is_finite() {
                num(moved)
            } else {
                Value::Null
            }
        }
        _ => panic!("no case {name}"),
    });
}

fn settings(i: usize) -> ol::Settings {
    let base = ol::Settings {
        attribute_points: 12.0,
        max_updatable_attribute: 3.0,
        allow_luck_increase: false,
        luck_increase_cost: 4.0,
        primary_skills_impact: 10.0,
        major_skills_impact: 7.0,
        minor_skills_impact: 3.0,
        misc_skills_impact: 1.0,
    };
    match i {
        1 => ol::Settings { allow_luck_increase: true, ..base },
        2 => ol::Settings {
            attribute_points: 60.0,
            max_updatable_attribute: 8.0,
            allow_luck_increase: true,
            luck_increase_cost: 3.0,
            ..base
        },
        3 => ol::Settings { misc_skills_impact: 0.0, attribute_points: 0.0, max_updatable_attribute: 0.0, ..base },
        4 => ol::Settings {
            attribute_points: 15.0,
            max_updatable_attribute: 2.0,
            allow_luck_increase: true,
            luck_increase_cost: 2.0,
            ..base
        },
        _ => base,
    }
}
fn eight(v: &Value) -> [f64; 8] {
    let a = v.as_array().unwrap();
    std::array::from_fn(|i| f(&a[i]))
}

#[test]
fn nr_levels_match_js() {
    let career = ol::CareerSkills { primary: vec![1.0, 2.0], major: vec![3.0, 4.0], minor: vec![5.0, 1.0] };
    check("nr_levels.json", 3000, |name, a| match name {
        "newCharacterLevelingSystem" => {
            ol::new_character_leveling_system(a[0].as_str(), a[1].as_bool().unwrap()).into()
        }
        "skillTier" => ol::skill_tier(a[1].as_bool().unwrap().then_some(&career), f(&a[0])).into(),
        "skillImpact" => num(ol::skill_impact(a[0].as_str().unwrap(), &settings(f(&a[1]) as usize))),
        "addSkillProgress" => {
            let s = settings(f(&a[0]) as usize);
            let id = f(&a[1]);
            let mut bar = ol::Bar { progress: f(&a[3]), roll_up: f(&a[4]) };
            let added = ol::add_skill_progress(&mut bar, f(&a[2]), ol::skill_tier(Some(&career), id), &s);
            let b = json!({ "p": num(bar.progress), "ru": num(bar.roll_up) });
            ol::roll_over_level_progress(&mut bar);
            json!({ "added": num(added), "bar": b, "rolled": { "p": num(bar.progress), "ru": num(bar.roll_up) } })
        }
        "levelBarProgress" => num(ol::level_bar_progress(f(&a[0]))),
        "modVirtuePurse" => num(ol::mod_virtue_purse(&eight(&a[1]), &settings(f(&a[0]) as usize))),
        "virtuePurse" => num(ol::virtue_purse(&eight(&a[1]), &settings(f(&a[0]) as usize))),
        "virtueSpendPlan" => {
            let d = (!a[3].is_null()).then(|| eight(&a[3]));
            let (cost, plan) = ol::virtue_spend_plan(&eight(&a[1]), &settings(f(&a[0]) as usize), f(&a[2]), d.as_ref());
            json!({ "cost": num(cost), "plan": plan.iter().map(|x| num(*x)).collect::<Vec<_>>() })
        }
        "canRaiseAttribute" => ol::can_raise_attribute(
            f(&a[4]) as usize,
            &eight(&a[1]),
            &eight(&a[2]),
            f(&a[3]),
            &settings(f(&a[0]) as usize),
        )
        .into(),
        "canLowerAttribute" => ol::can_lower_attribute(f(&a[1]) as usize, &eight(&a[0])).into(),
        "attributeOffset" => num(ol::attribute_offset(a[0].as_str().unwrap(), &settings(f(&a[1]) as usize))),
        "attributeIncreaseLimit" => {
            num(ol::attribute_increase_limit(a[0].as_str().unwrap(), &settings(f(&a[1]) as usize)))
        }
        _ => panic!("no case {name}"),
    });
}
