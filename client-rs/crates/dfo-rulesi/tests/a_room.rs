//! The room's claim law and a building's shelf law against the JS (conformance/dfo-rulesi/a_room.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesi::interior_shelf::{
    apply_interior_loot, apply_interior_shared, compose_interior_shared, interior_action_records,
    interior_loot_records, valid_action_record, Building, ItemLaw, LandOpts, LootTarget,
};
use dfo_rulesi::room_claims::{
    carried_base, claim_word, compose_room_view, judge_room_claim, merge_room_word, room_claim_order, room_word,
    CarriedBase, Pending, RoomState, Seen,
};
use dfo_worldrules::interior::Carried;

fn strs(v: &Value) -> Vec<String> {
    v.as_array().map_or(vec![], |a| a.iter().map(|s| s.as_str().unwrap().to_string()).collect())
}
fn opt_f(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}
fn full_of(v: &Value) -> Vec<Option<f64>> {
    v.as_array().unwrap().iter().map(opt_f).collect()
}

fn base_json(b: &CarriedBase) -> Value {
    json!({
        "items": b.items,
        "full": b.full.iter().map(|x| x.map_or(Value::Null, num)).collect::<Vec<_>>(),
        "h": b.h,
        "records": b.records,
    })
}

fn state_json(st: &Option<RoomState>) -> Value {
    let Some(st) = st else { return Value::Null };
    let mut terms = json!({ "g": st.terms.g, "lv": st.terms.lv, "n": st.terms.n.unwrap_or(1.0), "tm": st.terms.tm });
    if let Some(h) = &st.terms.h {
        terms["h"] = json!(h);
    }
    json!({
        "terms": terms,
        "taken": st.taken,
        "counts": st.counts.iter().map(|(i, n)| json!([i, num(*n)])).collect::<Vec<_>>(),
        "stored": st.stored,
        "ids": st.ids,
        "answers": st.answers.iter().map(|(i, g)| json!([i, num(*g)])).collect::<Vec<_>>(),
        "claims": st.claims.iter().map(|(i, c)| json!([i, c])).collect::<Vec<_>>(),
        "base": st.base.as_ref().map_or(Value::Null, base_json),
    })
}

fn pairs(v: &[(String, f64)]) -> Value {
    json!(v.iter().map(|(i, g)| json!([i, num(*g)])).collect::<Vec<_>>())
}

fn admit(it: &Value) -> bool {
    it.get("bound") != Some(&Value::Bool(true))
}

fn claims(ops: &Value) -> Value {
    let mut st: Option<RoomState> = None;
    let mut out = vec![];
    for op in ops.as_array().unwrap() {
        match op[0].as_str().unwrap() {
            "merge" => {
                let (s, m) = merge_room_word(st.take(), &op[1]);
                st = s;
                out.push(json!({ "changed": m.changed, "answered": pairs(&m.answered), "st": state_json(&st) }));
            }
            "judge" => {
                let s = st.as_mut().unwrap();
                let g = judge_room_claim(s, f(&op[1]) as usize, &full_of(&op[2]), &op[3], &admit);
                out.push(json!({ "g": num(g), "st": state_json(&st) }));
            }
            "compose" => {
                let p = &op[4];
                let pending = Pending {
                    places: p["places"].as_array().unwrap().iter().map(|e| (f(&e[0]), f(&e[1]))).collect(),
                    stored: p["stored"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|e| (e[0].as_str().unwrap().into(), f(&e[1])))
                        .collect(),
                    puts: p["puts"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|e| (e["it"].clone(), e["id"].as_str().unwrap().into()))
                        .collect(),
                };
                let full = full_of(&op[2]);
                let personal = op[3].as_array().unwrap().clone();
                let s = st.as_mut().unwrap();
                let (list, seen) = if op[1].is_null() {
                    let mut base = s.base.take().unwrap();
                    let r = compose_room_view(&mut base.items, &full, s, &personal, Some(&pending));
                    s.base = Some(base);
                    r
                } else {
                    let mut base = op[1].as_array().unwrap().clone();
                    compose_room_view(&mut base, &full, s, &personal, Some(&pending))
                };
                let seen: Vec<Value> = seen
                    .iter()
                    .map(|s| match s {
                        Some(Seen::Place { p, n }) => json!({ "p": p, "n": num(*n) }),
                        Some(Seen::Stored { sp, n }) => json!({ "sp": sp, "n": num(*n) }),
                        None => Value::Null,
                    })
                    .collect();
                out.push(json!({ "list": list, "seen": seen, "st": state_json(&st) }));
            }
            "words" => {
                let s = st.as_ref().unwrap();
                let h = op[1].as_str();
                let t = opt_f(&op[2]);
                let recent = s.recent_answers();
                let records = s.base.as_ref().map(|b| b.records.as_slice());
                let room = room_word("loot:1", s, h, (&s.stored, &s.ids), t, &recent, records);
                let (a, q): (Vec<Value>, Vec<Value>) =
                    s.claims.iter().map(|(_, c)| c.clone()).partition(|c| c.get("it").is_some());
                let claim = claim_word("loot:1", s, h, &q, &a, t, None);
                out.push(json!({ "room": room, "claim": claim, "recent": pairs(&recent) }));
            }
            o => panic!("op {o}"),
        }
    }
    Value::Array(out)
}

fn building(v: &Value) -> Building {
    let side = |k: &str| -> Vec<Option<LootTarget>> {
        v[k].as_array()
            .unwrap()
            .iter()
            .map(|t| {
                (!t.is_null()).then(|| LootTarget {
                    items: t.get("items").and_then(Value::as_array).cloned(),
                    stocked_date: t.get("stockedDate").map(f),
                })
            })
            .collect()
    };
    Building { shelves: side("shelves"), containers: side("containers") }
}
fn building_json(b: &Building) -> Value {
    let side = |l: &[Option<LootTarget>]| -> Value {
        json!(l
            .iter()
            .map(|t| match t {
                None => Value::Null,
                Some(t) => {
                    let mut o = json!({ "items": t.items });
                    if let Some(d) = t.stocked_date {
                        o["stockedDate"] = num(d);
                    }
                    o
                }
            })
            .collect::<Vec<_>>())
    };
    json!({ "shelves": side(&b.shelves), "containers": side(&b.containers) })
}

fn named_never(never: &Value) -> impl Fn(&Value) -> bool + '_ {
    move |it: &Value| {
        let name = it.get("name").and_then(Value::as_str);
        never.as_array().is_some_and(|a| a.iter().any(|n| n.as_str() == name))
    }
}

fn no_project(_: &Value) -> Option<Vec<Value>> {
    unreachable!("records never project")
}

#[test]
fn room_conforms() {
    check("a_room.json", 180, |name, a| match name {
        "claims" => claims(&a[0]),
        "order" => {
            let mut c = a[0].as_array().unwrap().clone();
            c.sort_by(room_claim_order);
            json!(c.iter().map(|c| c["i"].clone()).collect::<Vec<_>>())
        }
        "carriedBase" => base_json(&carried_base(a[0].as_array().unwrap())),
        "lootRecords" => {
            let mut b = building(&a[0]);
            let mut too_big = strs(&a[2]);
            let never = named_never(&a[3]);
            let law = ItemLaw { project: &no_project, never_handed: &never };
            let recs = interior_loot_records(&mut b, &strs(&a[1]), &mut too_big, &law, None);
            json!({ "recs": recs, "tooBig": too_big })
        }
        "applyLoot" => {
            let mut b = building(&a[0]);
            let list = &a[1];
            let proj = a[2].as_array().unwrap();
            let project = |r: &Value| {
                let i = list.as_array().unwrap().iter().position(|rec| &rec["r"] == r).unwrap();
                proj[i].as_array().cloned()
            };
            let never = |_: &Value| false;
            let law = ItemLaw { project: &project, never_handed: &never };
            let key_of = |it: &Value| match (it.get("tag").and_then(Value::as_f64), it.get("group")) {
                (Some(70.0), _) => Some("k70".to_string()),
                (Some(71.0), _) => Some("k71".to_string()),
                (Some(72.0), Some(g)) if g == 2 => Some("k70".to_string()),
                _ => None,
            };
            let carried = Carried { keys: strs(&a[8]), stowed: strs(&a[9]), key_of: &key_of };
            let mut opts = LandOpts {
                seen: strs(&a[3]),
                open_key: a[5].as_str().map(String::from),
                today: opt_f(&a[6]),
                unreadable: (!a[4].is_null()).then(|| strs(&a[4])),
                carried: a[7].as_bool().unwrap().then_some(&carried),
                ..Default::default()
            };
            let n = apply_interior_loot(&mut b, list, &mut opts, &law, None);
            json!({ "n": num(n), "ctx": building_json(&b), "seen": opts.seen, "unreadable": opts.unreadable })
        }
        "composeShared" => {
            let mut b = building(&a[0]);
            let never = named_never(&a[6]);
            let law = ItemLaw { project: &no_project, never_handed: &never };
            let actions = a[1].as_array().unwrap();
            let r = compose_interior_shared(
                &mut b,
                actions,
                a[2].as_str(),
                a[3].as_str().unwrap(),
                &strs(&a[4]),
                &mut vec![],
                a[5].as_bool().unwrap(),
                &law,
                None,
            );
            r.unwrap_or(Value::Null)
        }
        "actionRecords" => {
            let mut b = building(&a[0]);
            let never = named_never(&a[5]);
            let law = ItemLaw { project: &no_project, never_handed: &never };
            let r = interior_action_records(
                &mut b,
                a[1].as_array().unwrap(),
                &strs(&a[2]),
                a[3].as_str(),
                &mut vec![],
                a[4].as_bool().unwrap(),
                &law,
                None,
            );
            r.unwrap_or(Value::Null)
        }
        "validAction" => valid_action_record(&a[0]).unwrap_or(Value::Null),
        "applyShared" => {
            let mut b = building(&a[0]);
            let loot = a[1]["world"]["loot"].as_array().unwrap();
            let proj = a[5].as_array().unwrap();
            let project = |r: &Value| {
                let i = loot.iter().position(|rec| &rec["r"] == r).unwrap();
                proj[i].as_array().cloned()
            };
            let never = |_: &Value| false;
            let law = ItemLaw { project: &project, never_handed: &never };
            let mut opts = LandOpts::default();
            let acts = apply_interior_shared(
                &mut b,
                &a[1],
                a[2].as_str(),
                a[3].as_str().unwrap(),
                a[4].as_bool().unwrap(),
                &mut opts,
                &law,
                None,
            );
            json!({ "ok": acts.is_some(), "acts": acts, "ctx": building_json(&b) })
        }
        o => panic!("unknown case {o}"),
    });
}
