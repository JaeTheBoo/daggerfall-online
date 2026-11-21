//! src/world/actionSystem.js ActionSystem against the JS (conformance/dfo-rulesq/a_action.mjs): each case's script
//! replayed on the Rust graph. Each step answers its return, the collider's calls and the scene's events (two streams,
//! each in its own order).
mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{check, f, mulberry32, num};
use dfo_motor::movers::{trs, Mat4};
use dfo_rulesq::action_graph::{
    Aabb, ActEvent, ActRecord, ActionGraph, Buckets, DoorSpell, MagicDoors, Mesh, Place, SaveRec, Seams, St,
};
use serde_json::{json, Value};

struct Rec(Rc<RefCell<Vec<Value>>>);

fn m16(m: &Mat4) -> Value {
    json!(m.iter().map(|&v| v as f64).collect::<Vec<_>>())
}

impl Buckets for Rec {
    fn add_mesh(&mut self, key: &str, _mesh: &Mesh, m: &Mat4) {
        self.0.borrow_mut().push(json!(["add", key, m16(m)]));
    }
    fn remove_bucket(&mut self, key: &str) {
        self.0.borrow_mut().push(json!(["rm", key]));
    }
    fn restand(&mut self, key: &str, _mesh: &Mesh, m: Option<&Mat4>) {
        self.0.borrow_mut().push(json!(["stand", key, m.map_or(Value::Null, m16)]));
    }
}

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn xyz(v: &Value) -> [f64; 3] {
    [f(&v["x"]), f(&v["y"]), f(&v["z"])]
}

fn record(a: &Value) -> Option<ActRecord> {
    if a.is_null() {
        return None;
    }
    Some(ActRecord {
        action_flag: a["actionFlag"].as_u64().unwrap() as u32,
        trigger_flag: a["triggerFlag"].as_u64().unwrap() as u32,
        index: f(&a["index"]),
        magnitude: f(&a["magnitude"]),
        axis_raw: f(&a["axisRaw"]),
        is_flat: a["isFlat"].as_bool().unwrap(),
        duration: f(&a["duration"]),
        rotation: xyz(&a["rotation"]),
        translation: xyz(&a["translation"]),
        next_object: a["nextObject"].as_i64(),
    })
}

fn aabb(v: &Value) -> Option<Aabb> {
    (!v.is_null()).then(|| Aabb { min: v3(&v["min"]), max: v3(&v["max"]) })
}

fn place(p: &Place) -> Value {
    json!({ "pos": p.pos, "yawDeg": p.yaw_deg })
}

fn ns_of(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        n => format!("{}", n.as_i64().unwrap()),
    }
}

/// A local save's record, as the script hands it.
fn save_rec(r: &Value) -> SaveRec {
    let n = |k: &str| r.get(k).filter(|v| !v.is_null()).map(f);
    SaveRec {
        key: r["key"].as_str().unwrap().into(),
        state: St::parse(r["state"].as_str().unwrap()).unwrap(),
        t: f(&r["t"]),
        lock: n("lock"),
        failed_skill_level: n("failedSkillLevel"),
        move_state: r.get("moveState").and_then(Value::as_str).and_then(St::parse),
        move_t: n("moveT"),
    }
}

/// A record as the fixture writes it (NaN tagged).
fn rec_json(r: &SaveRec) -> Value {
    let mut v = r.to_json();
    for (k, x) in [("t", Some(r.t)), ("lock", r.lock), ("failedSkillLevel", r.failed_skill_level), ("moveT", r.move_t)]
    {
        if let Some(x) = x {
            v[k] = num(x);
        }
    }
    v
}

fn event(e: &ActEvent, asks: &mut Vec<String>) -> Value {
    match e {
        ActEvent::Damage(d) => json!(["dmg", d]),
        ActEvent::Drain(d) => json!(["drain", d]),
        ActEvent::CastSpell { index, origin } => json!(["cast", index, origin]),
        ActEvent::SetGlobalVar(i) => json!(["gvar", i, true]),
        ActEvent::Teleport(p) => json!(["tp", place(p)]),
        ActEvent::TeleportPortal(a, b) => json!(["portal", place(a), place(b)]),
        ActEvent::LockedDoor(k) => json!(["locked", k]),
        ActEvent::SealedDoor(k) => json!(["sealed", k]),
        ActEvent::Sound(k) => json!(["sound", k]),
        ActEvent::Played(k, t) => json!(["played", k, t]),
        ActEvent::ShowText(id) => json!(["text", id]),
        ActEvent::ShowTextInput { text_id, key } => {
            asks.push(key.clone());
            json!(["ask", text_id])
        }
        ActEvent::DoorText(id) => json!(["dtext", id]),
        ActEvent::Trespass => json!(["trespass"]),
        ActEvent::DoorState(k, b) => json!(["door", k, b]),
        ActEvent::DoorBash(k) => json!(["bash", k]),
        ActEvent::MakeEnemiesHostile => json!(["hostile"]),
        ActEvent::LockpickTally => json!(["tally"]),
        ActEvent::LockpickResult(k, ok) => json!(["pickres", k, ok]),
        ActEvent::LockpickAttempt(k) => json!(["tumbler", k]),
        ActEvent::Relock(k) => json!(["relock", k]),
        ActEvent::FlatMoved { key, pos, aabb } => {
            json!(["flat", key, pos, aabb.map(|b| json!([b.min, b.max]))])
        }
        ActEvent::DoorSpell { key, open, opened, closed } => {
            json!(["spell", key, if *open { "open" } else { "lock" }, opened, closed])
        }
        ActEvent::Changed(recs) => json!(["changed", recs.iter().map(SaveRec::to_json).collect::<Vec<_>>()]),
    }
}

fn run(seed: u64, ops: &[Value]) -> Value {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut c = Rec(log.clone());
    let rolls = mulberry32((seed as u32) ^ 0x5bd1e995);
    let seams = Seams {
        rolls: Box::new(rolls),
        resolve_position: Some(Box::new(|ns: &str, k: Option<i64>| match k {
            Some(k) if k % 3 != 0 => {
                Some(Place { pos: [k as f64, ns.chars().count() as f64, 0.5], yaw_deg: k as f64 * 10.0 })
            }
            _ => None,
        })),
        on_changed: true,
        ..Seams::default()
    };
    let mut g = ActionGraph::new(seams);
    let mesh = Mesh { positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0], indices: vec![0, 1, 2] };
    let mut asks: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for op in ops {
        log.borrow_mut().clear();
        let key = op[1].as_str().unwrap_or("").to_string();
        let kind = g.get(&key).map(|o| o.kind);
        let is_door = kind == Some(dfo_rulesq::action_graph::Kind::Door);
        let ret: Value = match op[0].as_str().unwrap() {
            "add" => {
                let s = &op[1];
                let b = &s["base"];
                let m = trs(f(&b[0]), f(&b[1]), f(&b[2]), f(&b[3]), f(&b[4]), f(&b[5]));
                let (ns, pos) = (ns_of(&s["ns"]), s["pos"].as_i64().unwrap());
                let a = record(&s["action"]);
                let origin = s.get("origin").filter(|v| !v.is_null()).map(v3);
                let bx = s.get("aabb").and_then(aabb);
                let k = match s["kind"].as_str().unwrap() {
                    "action" => g.add_action(&mut c, &ns, pos, mesh.clone(), m, &a.unwrap()),
                    "flat" => g.add_move_flat(&ns, pos, &a.unwrap(), origin.unwrap(), bx),
                    "effect" => g.add_effect(&ns, pos, &a.unwrap(), origin),
                    "relay" => g.add_relay(&ns, pos, &a.unwrap(), bx, origin),
                    "door" => {
                        g.add_door(&mut c, mesh.clone(), m, &ns, Some(pos), a.as_ref(), f(&s["lock"]), f(&s["loadID"]))
                    }
                    _ => g.add_special_door(&mut c, &ns, pos, mesh.clone(), m, &a.unwrap()),
                };
                json!(k)
            }
            "activate" => {
                let sp = (!op[3].is_null()).then(|| DoorSpell {
                    open: op[3]["kind"] == "open",
                    holder_level: f(&op[3]["holderLevel"]),
                    skeleton_key: op[3]["skeletonKey"] == true,
                });
                json!(g.activate(&mut c, &key, op[2] == true, sp))
            }
            "receive" => {
                if kind.is_some() {
                    let t: &'static str = match op[2].as_str().unwrap() {
                        "ActionObject" => "ActionObject",
                        "Direct" => "Direct",
                        "WalkOn" => "WalkOn",
                        "WalkInto" => "WalkInto",
                        "Attack" => "Attack",
                        _ => "Door",
                    };
                    g.receive(&mut c, &key, t);
                }
                Value::Null
            }
            "toggle" if is_door => json!(g.toggle_door(&mut c, &key, op[2] == true)),
            "bash" if kind.is_some() => {
                let roll = (!op[2].is_null()).then(|| f(&op[2]));
                json!(g.attempt_bash(&mut c, &key, roll, op[3] == true))
            }
            "pick" if is_door => json!(g.attempt_lockpicking(&mut c, &key)),
            "picked" if is_door => json!(g.lockpicked(&mut c, &key)),
            "update" => {
                g.update(&mut c, f(&op[1]), None);
                Value::Null
            }
            "remote" => json!(g.apply_remote(&mut c, &op[1])),
            "restore" => {
                let list: Vec<SaveRec> = op[1].as_array().unwrap().iter().map(save_rec).collect();
                let level = (!op[3].is_null()).then(|| f(&op[3]));
                g.restore_save_data(&mut c, &list, op[2] == true, level);
                Value::Null
            }
            "answer" => {
                if let Some(k) = asks.get(op[1].as_u64().unwrap() as usize).cloned() {
                    g.answer_text_input(&mut c, &k, op[2].as_str().unwrap());
                }
                Value::Null
            }
            "remove" => json!(g.remove_door(&mut c, &key)),
            "shut" => {
                let l = log.clone();
                json!(g.with_doors_shut(&mut c, |_| {
                    l.borrow_mut().push(json!(["fn"]));
                    7
                }))
            }
            "targets" => json!(g.chain_targets()),
            "next" => g.next_of(&key).map_or(Value::Null, |o| json!(o.key)),
            "save" => json!(g.collect_save_data().iter().map(rec_json).collect::<Vec<_>>()),
            "ctx" => {
                let x = &op[1];
                g.seams.magic_doors = (!x.is_null()).then(|| MagicDoors {
                    player_teleported_into_dungeon: x["playerTeleportedIntoDungeon"] == true,
                    is_player_inside_dungeon: x["isPlayerInsideDungeon"] == true,
                    current_map_id: f(&x["currentMapId"]),
                });
                Value::Null
            }
            "level" => {
                g.seams.player_level = f(&op[1]);
                Value::Null
            }
            "skill" => {
                g.seams.lockpick_skill = f(&op[1]);
                Value::Null
            }
            "castle" => {
                g.seams.inside_dungeon_castle = op[1] == true;
                Value::Null
            }
            "seal" => {
                if is_door {
                    g.get_mut(&key).unwrap().sealed = true;
                }
                Value::Null
            }
            "tumblers" => {
                g.seams.lockpick_host = op[1] == true;
                Value::Null
            }
            "changes" => {
                g.seams.on_changed = op[1] == true;
                Value::Null
            }
            _ => Value::Null,
        };
        let events: Vec<Value> = g.take_events().iter().map(|e| event(e, &mut asks)).collect();
        out.push(json!([ret, plain(Value::Array(log.borrow().clone())), plain(Value::Array(events))]));
    }
    Value::Array(out)
}

/// The log as the JS writes it, through JSON text: -0 is 0, NaN null.
fn plain(v: Value) -> Value {
    match v {
        Value::Number(n) => n.as_f64().map_or(Value::Number(n), |x| if x == 0.0 { json!(0) } else { json!(x) }),
        Value::Array(a) => Value::Array(a.into_iter().map(plain).collect()),
        Value::Object(m) => Value::Object(m.into_iter().map(|(k, x)| (k, plain(x))).collect()),
        x => x,
    }
}

#[test]
fn a_action() {
    check("a_action.json", 100, |name, args| {
        assert_eq!(name, "script");
        let got = run(args[0].as_u64().unwrap(), args[1].as_array().unwrap());
        if let Ok(dir) = std::env::var("RULESQ_DUMP") {
            std::fs::write(format!("{dir}/{}.json", args[0]), got.to_string()).unwrap();
        }
        got
    });
}
