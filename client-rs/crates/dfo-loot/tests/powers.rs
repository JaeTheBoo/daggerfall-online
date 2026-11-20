//! The Legendary powers against the JS (`conformance/loot/powers.mjs`): the pure laws, and whole scenarios of a wearer,
//! a kit, a scene of foes and a run of ops on one clock, each op's answer and side effects compared, the powers' own
//! chance seeded alike and its draws counted.
mod common;

use std::cell::Cell;
use std::collections::HashMap;

use common::{check, f, num};
use dfo_items::{Item, ItemRules};
use dfo_loot::powers::ceiling::Ceiling;
use dfo_loot::powers::{
    career_tolerance, element_share, foe_group, haste_bundle, BlowInfo, Ctx, Door, DoorFoe, Foe, Held, Key, Me, Out,
    PowersState, Refund, Tolerance,
};
use dfo_loot::rarity::{Ladder, LadderData};
use dfo_loot::shared::seeded_rolls;
use dfo_magic::record::SpellEffect;
use serde_json::{json, Value};

const PELLET: f64 = 561.0;
const ARROW: f64 = 131.0;

fn opt_f(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

fn tolerance(v: &Value) -> Tolerance {
    let g = |k: &str| v.get(k).map_or(0.0, f);
    Tolerance {
        resistance: g("resistanceFlags"),
        immunity: g("immunityFlags"),
        low_tolerance: g("lowToleranceFlags"),
        critical_weakness: g("criticalWeaknessFlags"),
    }
}

fn foe_of(v: &Value, key: Key) -> Foe {
    Foe {
        key,
        is_player: v["isPlayer"].as_bool().unwrap_or(false),
        warded: v["warded"].as_bool().unwrap_or(false),
        human: v["human"].as_bool().unwrap_or(false),
        career_index: f(&v["careerIndex"]),
        career: tolerance(&v["career"]),
        share: opt_f(&v["share"]),
        level: f(&v["level"]),
        mobile_type: f(&v["mobileType"]),
        team_ally: v["teamAlly"].as_bool().unwrap_or(false),
        mobile_team_ally: v["mobileTeamAlly"].as_bool().unwrap_or(false),
    }
}

fn ladder(rules: &ItemRules) -> Ladder<'_> {
    let mut l = Ladder::new(rules);
    l.hooks.gilded_power =
        Some(Box::new(|id: &str| LadderData::get().gilded.iter().find(|g| g.id == id).and_then(|g| g.power.clone())));
    l
}

#[test]
fn powers_match_the_js() {
    let rules = ItemRules::default();
    let l = ladder(&rules);
    let wants: HashMap<u64, Value> = common::cases("powers.json")
        .into_iter()
        .filter(|c| c[0] == "scenario")
        .map(|c| (c[1][0].as_u64().unwrap_or(0), c[2].clone()))
        .collect();
    check("powers.json", 2600, |name, a| match name {
        "foeGroup" => {
            let foe = Foe {
                career_index: f(&a[0]),
                human: a[1].as_bool().unwrap_or(false),
                is_player: a[2].as_bool().unwrap_or(false),
                ..Foe::default()
            };
            json!(foe_group(Some(&foe)))
        }
        "elementShare" => {
            let foe = Foe { career: tolerance(&a[0]), ..Foe::default() };
            num(element_share(Some(&foe), a[1].as_str()))
        }
        "careerTolerance" => json!(career_tolerance(&tolerance(&a[0]), f(&a[1]) as i32)),
        "hasteBundle" => haste_bundle(&a[0]),
        "ceiling" => {
            let mut c = Ceiling::default();
            if a[0].as_bool() == Some(true) {
                c.open_blow();
                c.open_guard();
            }
            let out: Vec<Value> = a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| {
                    let reg = s[1].as_str();
                    let pct = f(&s[2]);
                    num(if s[0] == "blow" { c.blow_room(pct, reg) } else { c.guard_room(pct, reg) })
                })
                .collect();
            let prod = json!({
                "blow": c.blow.as_ref().map(|h| num(h.k)),
                "guard": c.guard.as_ref().map(|h| num(h.k)),
            });
            json!({ "out": out, "prod": prod })
        }
        "scenario" => {
            let got = run_scenario(&l, a[0].as_u64().unwrap_or(0), &a[1]);
            if let Some(want) = wants.get(&a[0].as_u64().unwrap_or(0)) {
                first_difference(&a[1], want, &got);
            }
            got
        }
        _ => panic!("unknown case {name}"),
    });
}

/// Prints the first op whose answer differs, with the op, so a failing scenario reads at a glance.
fn first_difference(s: &Value, want: &Value, got: &Value) {
    let (Some(w), Some(g)) = (want.as_array(), got.as_array()) else { return };
    if let Some(i) = (0..w.len().min(g.len())).find(|&i| !common::same(&w[i], &g[i])) {
        eprintln!("op {i}: {}\n  js:   {}\n  rust: {}", s["ops"][i], w[i], g[i]);
    }
}

/// The pack as `addItem` stacks it: one entry a template, first seen first, with its count.
fn stacks(pack: &[f64]) -> Vec<Value> {
    let mut out: Vec<(f64, u64)> = Vec::new();
    for &t in pack {
        match out.iter_mut().find(|(x, _)| *x == t) {
            Some(e) => e.1 += 1,
            None => out.push((t, 1)),
        }
    }
    out.into_iter().map(|(t, n)| json!([num(t), n])).collect()
}

fn run_scenario(base: &Ladder, i: u64, s: &Value) -> Value {
    let rules = base.rules;
    let mut l = ladder(rules);
    l.on = s["on"].as_bool().unwrap_or(true);
    let items = |v: &Value| -> Vec<Item> {
        v.as_array().map(|a| a.iter().filter_map(Item::from_value).collect()).unwrap_or_default()
    };
    let kit = items(&s["kit"]);
    let spares = items(&s["spares"]);
    let slots: Vec<usize> =
        s["slots"].as_array().unwrap().iter().filter_map(|v| v.as_u64().map(|x| x as usize)).collect();
    let worn: Vec<Item> = slots.iter().map(|&k| kit[k].clone()).collect();
    let worn_keys: Vec<Key> = slots.iter().map(|&k| 1000 + k as Key).collect();
    let mut by_key: HashMap<Key, &Item> = HashMap::new();
    for (k, it) in kit.iter().enumerate() {
        by_key.insert(1000 + k as Key, it);
    }
    for (k, it) in spares.iter().enumerate() {
        by_key.insert(2000 + k as Key, it);
    }
    let held =
        |v: &Value| -> Option<Held> { v.as_u64().and_then(|k| by_key.get(&k).map(|it| Held { key: k, item: it })) };

    let m = &s["me"];
    let peer = m["peer"].as_bool().unwrap_or(false);
    let served_player = m["servedPlayer"].as_bool().unwrap_or(false);
    let mut me = Me {
        key: 1,
        own: !peer || served_player,
        served: served_player,
        worn: &worn,
        worn_keys: &worn_keys,
        health: f(&m["health"]),
        max_health: f(&m["maxHealth"]),
        magicka: f(&m["magicka"]),
        max_magicka: f(&m["maxMagicka"]),
        has_items: m["items"].is_array(),
        no_regen: s["noRegen"].as_bool().unwrap_or(false),
    };
    let foes: Vec<Foe> =
        s["foes"].as_array().unwrap().iter().enumerate().map(|(k, v)| foe_of(v, 100 + k as Key)).collect();
    let clear_k = f(&s["clearK"]);
    let clear = move |a: [f64; 3], b: [f64; 3]| (a[0] + b[2]).floor() % clear_k != 0.0;
    let door = Door {
        foes: s["recs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| DoorFoe {
                foe: foes[r["foe"].as_u64().unwrap() as usize].clone(),
                dead: r["dead"].as_bool().unwrap_or(false),
                feet: r["feet"].as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])]),
                hostile: r["hostile"].as_bool(),
                health: opt_f(&r["health"]).unwrap_or(f64::NAN),
            })
            .collect(),
        clear: if clear_k > 0.0 { Some(&clear) } else { None },
        cast_on_player: s["cast"].as_bool().unwrap_or(false),
    };
    let has_door = s["hasDoor"].as_bool().unwrap_or(false);
    let foe_at = |v: &Value| v.as_u64().map(|k| &foes[k as usize]);

    let draws = Cell::new(0u64);
    let mut seeded = seeded_rolls(&format!("powers rand {i}"));
    let mut rolls = || {
        draws.set(draws.get() + 1);
        seeded()
    };
    let mut st = PowersState::default();
    let mut gold = 0.0;
    let mut pack: Vec<f64> = Vec::new();
    let mut answers = Vec::new();
    for op in s["ops"].as_array().unwrap() {
        let kind = op["kind"].as_str().unwrap();
        let ctx = Ctx {
            ladder: &l,
            now: f(&op["at"]),
            dueling: s["dueling"].as_bool().unwrap_or(false),
            night: s["night"].as_bool().unwrap_or(false),
            spire_room: op["spire"].as_str(),
            tribute_served: s["served"].as_bool().unwrap_or(false),
            door: has_door.then_some(&door),
        };
        let info_of = |v: &Value| BlowInfo {
            wraps: held(&v["wraps"]),
            estimate: v["estimate"].as_bool().unwrap_or(false),
            unaware: v["unaware"].as_bool().unwrap_or(false),
            blow: v["blow"].as_bool(),
        };
        let pre = |c: &mut Ceiling, guard: bool| {
            if let Some(steps) = op["ceil"].as_array() {
                if guard {
                    c.open_guard();
                } else {
                    c.open_blow();
                }
                for p in steps {
                    if guard {
                        c.guard_room(f(&p[1]), p[0].as_str());
                    } else {
                        c.blow_room(f(&p[1]), p[0].as_str());
                    }
                }
            }
        };
        let mut out: Vec<Out> = Vec::new();
        let mut res = Value::Null;
        let mut ceiling = Ceiling::default();
        match kind {
            "blow" => {
                pre(&mut ceiling, false);
                let info = info_of(&op["info"]);
                let attacker =
                    if op["asFoe"].as_bool() == Some(true) { Me { own: false, ..me.clone() } } else { me.clone() };
                let r = st.blow(&ctx, &mut ceiling, held(&op["w"]), f(&op["dmg"]), &attacker, foe_at(&op["t"]), &info);
                res = num(r);
            }
            "strike" => {
                let info = info_of(&op["info"]);
                st.strike(&ctx, &mut me, foe_at(&op["t"]), f(&op["dmg"]), held(&op["w"]), &info, &mut rolls, &mut out);
            }
            "follow" => {
                let info = info_of(&op["info"]);
                st.follow_ups(&ctx, &me, foe_at(&op["t"]), f(&op["dmg"]), held(&op["w"]), &info, &mut rolls, &mut out);
            }
            "landed" => {
                let took = f(&op["took"]);
                st.landed(&ctx, &me, foe_at(&op["a"]), took, op["served"].as_bool().unwrap_or(false), &mut out);
            }
            "thorns" => dfo_loot::powers::thorns(&ctx, &me, foe_at(&op["a"]), &mut out),
            "dmg" => {
                pre(&mut ceiling, true);
                let blow = foe_at(&op["a"]).map(|a| a.key);
                res = num(st.damage_mod(&ctx, &mut ceiling, &me, f(&op["dmg"]), blow, &mut rolls, &mut out));
            }
            "save" => res = json!(st.death_save(&ctx, &me, &mut out)),
            "hurt" => {
                me.health = f(&op["after"]);
                let saved = op["saved"].as_bool().unwrap_or(false);
                st.hurt(&ctx, &mut me, f(&op["before"]), f(&op["after"]), saved, &mut out);
            }
            "kill" => st.kill(&ctx, &mut me, foe_at(&op["f"]), &mut out),
            "cost" => {
                let fx: Option<Vec<SpellEffect>> = op["fx"].as_array().map(|a| {
                    a.iter()
                        .map(|e| SpellEffect { kind: f(&e[0]), sub_type: f(&e[1]), ..SpellEffect::default() })
                        .collect()
                });
                res = num(dfo_loot::powers::cast_cost(&ctx, &me, f(&op["sp"]), fx.as_deref()));
            }
            "power" => res = num(dfo_loot::powers::spell_power(&ctx, &me, foe_at(&op["t"]))),
            "pierce" => res = num(dfo_loot::powers::spell_pierce(&ctx, &me, foe_at(&op["t"]))),
            "speed" => res = num(dfo_loot::powers::cast_speed(&ctx, &me)),
            "absorb" => res = num(st.absorb_chance(&ctx, &me)),
            "find" => res = num(dfo_loot::powers::find(&ctx, &me)),
            "fold" => res = dfo_loot::powers::wardrobe_fold(&ctx, &me),
            "chips" => res = Value::Array(st.hud_chips(&ctx, &me, ctx.now)),
            "round" => st.round(&ctx, &mut me, &mut |x| x, &mut out),
            "redoubt" => st.redoubt_taken(),
            "heal" => {
                me.health = f(&op["health"]);
                me.magicka = f(&op["magicka"]);
            }
            _ => panic!("unknown op {kind}"),
        }
        let mut log = Vec::new();
        let mut owed = vec![0.0; foes.len()];
        let mut says = Vec::new();
        for o in out {
            match o {
                Out::Hurt { foe, n, word } => log.push(json!(["hurt", foe - 100, num(n), word])),
                Out::Cast(b) => log.push(json!(["cast", b])),
                Out::Owe { foe, n } => owed[(foe - 100) as usize] += n,
                Out::Say(line) => says.push(line),
                Out::Gold(g) => gold += g,
                Out::Give(r) => pack.push(if r == Refund::Pellet { PELLET } else { ARROW }),
                Out::Shown { .. } => {}
            }
        }
        answers.push(json!({
            "res": res,
            "log": log,
            "owed": owed.into_iter().map(num).collect::<Vec<_>>(),
            "says": says,
            "gold": num(gold),
            "items": me.has_items.then(|| stacks(&pack)),
            "health": num(me.health),
            "magicka": num(me.magicka),
            "draws": draws.get(),
        }));
    }
    Value::Array(answers)
}
