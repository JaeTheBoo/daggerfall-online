//! The flagged-back gate and Elite Gates rules against the JS: conformance/fixtures/scenerules/scenes_gate2.json.

mod common;

use std::cell::Cell;
use std::rc::Rc;

use common::{check, f, num};
use dfo_scenerules::scenes::elite_gates::eg_arch::*;
use dfo_scenerules::scenes::gate::boss_blow_terms::{BossBlowTerms, ServedWord};
use dfo_scenerules::scenes::gate::gate_claim_waits;
use dfo_sysb::nr::portal_stone::Probe;
use serde_json::{json, Value};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn site_of(v: &Value) -> ArchSite {
    let g = |k: &str| f(&v[k]);
    ArchSite { px: g("px"), py: g("py"), x: g("x"), y: g("y"), z: g("z"), yaw: g("yaw") }
}
fn site_num(s: &ArchSite) -> Value {
    json!({ "px": num(s.px), "py": num(s.py), "x": num(s.x), "y": num(s.y), "z": num(s.z), "yaw": num(s.yaw) })
}
fn facts(v: &Value) -> KeyFacts {
    let b = |k: &str| v[k] == json!(true);
    let ob = |k: &str| v.get(k).and_then(Value::as_bool);
    let os = |k: &str| v.get(k).and_then(Value::as_str).map(String::from);
    KeyFacts {
        online: b("online"),
        guest: b("guest"),
        exterior: ob("exterior"),
        hold: os("hold"),
        water: b("water"),
        aboard: b("aboard"),
        within: os("within"),
        near_gate: b("nearGate"),
        near_arch: b("nearArch"),
        held: b("held"),
        opening: b("opening"),
        shut: b("shut"),
        room: ob("room"),
    }
}

/// The bossBlowTerms scenario, replayed op by op; each answer checked against the JS's.
fn boss_scenario(ops: &[Value]) {
    let flags = Rc::new(Cell::new([false; 3]));
    let word = |id: u64| {
        let fl = flags.clone();
        ServedWord { id, served: Box::new(move || fl.get()[id as usize]) }
    };
    let mut bt = BossBlowTerms::default();
    bt.boss_saves(true);
    for (n, o) in ops.iter().enumerate() {
        let (a, want) = (&o[0], &o[1]);
        let id = |v: &Value| v.as_u64();
        let got = match a[0].as_str().unwrap() {
            "flag" => {
                let mut fl = flags.get();
                fl[a[1].as_u64().unwrap() as usize] = a[2] == json!(true);
                flags.set(fl);
                Value::Null
            }
            "set" => {
                bt.set_boss_served(id(&a[1]).map(word), a[2].as_str().unwrap(), id(&a[3]));
                Value::Null
            }
            "served" => json!(bt.boss_served()),
            "terms" => {
                let how = (!a[3].is_null()).then_some(&a[3]);
                json!(bt.blow_terms(f(&a[1]), f(&a[2]), how, || a[4].clone()))
            }
            "swing" => {
                let hit = bt.boss_swing(a[1].clone(), || a[2].clone());
                json!(hit.get("how").is_some())
            }
            "miss" => json!(bt.served_miss(f(&a[1]))),
            "cast" => {
                bt.boss_item_cast(id(&a[1]), Some(a[2].clone()));
                Value::Null
            }
            "naming" => {
                let (r, d) = (f(&a[3][0]), f(&a[3][1]));
                let book = (!a[1].is_null()).then(|| a[1].clone());
                json!(bt.naming_spell(book, id(&a[2]), |b| b.blow_terms(r, d, None, || json!({}))))
            }
            "round" => {
                let (r, d) = (f(&a[1][0]), f(&a[1][1]));
                json!(bt.as_round(|b| b.blow_terms(r, d, None, || json!({}))))
            }
            k => panic!("unknown op {k}"),
        };
        assert!(common::same(&got, want), "op {n} {a}: rust {got}, js {want}");
    }
}

#[test]
fn scenes_gate2_matches_js() {
    check("scenes_gate2.json", 190, |name, a| match name {
        "gateClaimWaits" => json!(gate_claim_waits(f(&a[0]), a[1] == json!(true))),
        "bossScenario" => {
            boss_scenario(a[0].as_array().unwrap());
            Value::Null
        }
        "egKeyRefusal" => json!(eg_key_refusal(&facts(&a[0]))),
        "egArchPlace" => {
            let (wall, ground) = (a[2].as_f64(), a[3].as_f64());
            let wall_p = move |_: [f64; 3], _: [f64; 3], _: f64| wall;
            let ground_p = move |_: [f64; 3], _: [f64; 3], _: f64| ground;
            let w: Option<Probe> = if a[2].is_null() { None } else { Some(&wall_p) };
            let g: Option<Probe> = if a[3].is_null() { None } else { Some(&ground_p) };
            match eg_arch_place(v3(&a[0]), f(&a[1]), g, w) {
                Ok((at, yaw)) => json!({ "at": at.map(num), "yaw": num(yaw) }),
                Err(why) => json!({ "refused": why }),
            }
        }
        "egArchSite" => site_num(&eg_arch_site(v3(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), v3(&a[4]))),
        "egArchSceneAt" => json!(eg_arch_scene_at(&site_of(&a[0]), v3(&a[1])).map(num)),
        "egArchLandingFor" => {
            let t = v3(&a[1]);
            let height = |x: f64, z: f64| if x > 1e6 { f64::NAN } else { x * 0.01 + z };
            match eg_arch_landing_for(&site_of(&a[0]), &|_, _| t, &height) {
                Some((pos, normal)) => json!({ "pos": pos.map(num), "normal": normal.map(num) }),
                None => Value::Null,
            }
        }
        "validEgArchWord" => match valid_eg_arch_word(&a[0]) {
            Some(w) => json!({
                "b": w.b, "o": w.o, "os": w.os, "op": num(w.op), "ew": num(w.ew), "site": site_num(&w.site), "sg": w.sg,
            }),
            None => Value::Null,
        },
        "egArchLife" => {
            let o = |k: &str| a[0].get(k).map(f);
            match eg_arch_life(f(&a[0]["op"]), o("wk"), o("end"), f(&a[1])) {
                Some(l) => json!({
                    "phase": l.phase, "rise": num(l.rise), "open": l.open, "sinkAt": num(l.sink_at),
                    "openAt": num(l.open_at), "admitUntil": num(l.admit_until),
                }),
                None => Value::Null,
            }
        }
        _ => panic!("unknown case {name}"),
    });
}
