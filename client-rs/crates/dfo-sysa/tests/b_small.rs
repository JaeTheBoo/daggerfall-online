//! Part b's small leaves against the real JS (conformance/sysa/b_small.mjs): every case bit for bit.

mod common;

use std::cell::Cell;
use std::rc::Rc;

use common::{check, f, num};
use dfo_items::templates::TemplateBook;
use dfo_sysa::door_roll::DoorRolls;
use dfo_sysa::effect_broker::SyntheticTime;
use dfo_sysa::facet_act::FacetAct;
use dfo_sysa::harm_mark::{HarmMark, HARM_MARK_SPELL_MS, HARM_MARK_STRUCK_MS};
use dfo_sysa::heat_act::HeatAct;
use dfo_sysa::held_waits::HeldWaits;
use dfo_sysa::hero_threat::{self as ht, hero_threat};
use dfo_sysa::*;
use serde_json::{json, Value};

fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn threat(t: ht::Threat) -> Value {
    json!({ "damage": num(t.damage), "health": num(t.health), "level": num(t.level), "renown": num(t.renown) })
}
fn opt_bool(v: Option<bool>) -> Value {
    v.map_or(Value::Null, Value::Bool)
}

#[test]
fn b_small() {
    let book = TemplateBook::embedded(false);
    check("b_small.json", 700, |name, a| match name {
        "gsWords" => {
            json!([gs_words::GS_UNSERVED_BODY_TEXT, gs_words::GS_BODY_AWAY_TEXT, gs_words::GS_BLOW_REFUSED_TEXT])
        }
        "doorRoll" => {
            let mut d = DoorRolls::default();
            if b(&a[0]) {
                let table = a[1].clone();
                d.set(Some(Box::new(move |n: &str| table.get(n).map_or(0.25, f))));
            }
            num(d.roll(s(&a[2]), || f(&a[3])))
        }
        "graphemesOf" => json!(graphemes::graphemes_of(s(&a[0]))),
        "conjuredLine" => json!(create_item_ask::conjured_line(s(&a[0]), f(&a[1]))),
        "foeReach" => {
            let sea = f(&a[1]);
            let mut g = a[0].clone();
            let water = foe_reach::foe_in_water(&g, sea);
            foe_reach::mark_foe_reach([&mut g], b(&a[2]), sea);
            json!([water, g.get("ai").map_or(Value::Null, |ai| ai["unreachable"].clone())])
        }
        "heldWaits" => {
            let mut w = HeldWaits::default();
            w.tell(&a[0], f(&a[1]));
            let nows = a[2].as_array().cloned().unwrap_or_default();
            json!(["night", "raise", "train", "other"]
                .iter()
                .zip(&nows)
                .map(|(k, n)| num(w.ms(k, f(n))))
                .collect::<Vec<_>>())
        }
        "enhancedSoundsKey" => json!(enhanced_sounds::ENHANCED_SOUNDS_KEY),
        "gravestonePhrases" => json!(gravestone_lore::GRAVESTONE_PHRASES),
        "randomEpitaph" => json!(gravestone_lore::random_epitaph(f(&a[0]))),
        "foeTitle" => json!(foe_title::foe_title(&a[0], a[1].as_str(), b(&a[2]))),
        "effectBroker" => {
            let mut broker = SyntheticTime::default();
            let ops = a[0].as_array().cloned().unwrap_or_default();
            json!(ops
                .iter()
                .map(|op| match s(op) {
                    "set" => json!(broker.set(true)),
                    "clear" => json!(broker.set(false)),
                    "claim" => json!(broker.claim()),
                    "read" => json!(broker.get()),
                    _ => {
                        broker.reset();
                        Value::Null
                    }
                })
                .collect::<Vec<_>>())
        }
        "HERO_THREAT" => json!({
            "level": { "from": ht::LEVEL.from, "to": ht::LEVEL.to, "damage": ht::LEVEL.damage, "health": ht::LEVEL.health },
            "renown": { "from": ht::RENOWN.from, "to": ht::RENOWN.to, "damage": ht::RENOWN.damage, "health": ht::RENOWN.health }
        }),
        "heroThreat" => threat(hero_threat(f(&a[0]), if a[1].is_null() { None } else { Some(f(&a[1])) })),
        "heatAct" => {
            let mut act = HeatAct::new(f(&a[0]), b(&a[1]));
            let mut steps = Vec::new();
            for st in a[2].as_array().into_iter().flatten() {
                match s(&st[0]) {
                    "tick" => {
                        act.tick(f(&st[1]));
                        steps.push(json!(["tick", st[1], num(act.glow()), act.in_band()]));
                    }
                    "strike" => steps.push(json!(["strike", st[1], opt_bool(act.strike(lead(&st[1])))])),
                    _ => {
                        act.cancel();
                        steps.push(json!(["cancel"]));
                    }
                }
            }
            let r = act.report();
            json!({ "steps": steps, "report": { "strikes": r.strikes, "hits": r.hits, "clean": r.clean } })
        }
        "facetAct" => {
            let draws: Vec<f64> = a[3].as_array().map(|d| d.iter().map(f).collect()).unwrap_or_default();
            let k = Rc::new(Cell::new(0usize));
            let kk = k.clone();
            let rng = Box::new(move || {
                let i = kk.get();
                kk.set(i + 1);
                draws[i % draws.len()]
            });
            let mut act = FacetAct::new(f(&a[0]), f(&a[1]), b(&a[2]), rng);
            let mut steps = Vec::new();
            for st in a[4].as_array().into_iter().flatten() {
                match s(&st[0]) {
                    "tick" => {
                        act.tick(f(&st[1]));
                        steps.push(json!(["tick", st[1], num(act.bearing()), act.in_window(), num(act.light)]));
                    }
                    "stop" => {
                        let r = act.stop(f(&st[1]));
                        steps.push(json!(["stop", st[1], opt_bool(r), num(act.light)]));
                    }
                    _ => {
                        act.cancel();
                        steps.push(json!(["cancel"]));
                    }
                }
            }
            let r = act.report();
            json!({ "steps": steps, "report": { "facets": r.facets, "hits": r.hits, "passed": r.passed, "clean": r.clean } })
        }
        "harmMark" => {
            let mut harm = HarmMark::default();
            let ops = a[0].as_array().cloned().unwrap_or_default();
            json!(ops.iter().map(|op| harm_op(&mut harm, op)).collect::<Vec<_>>())
        }
        "giftMarksOf" => Value::Object(gift_proofs::gift_marks_of(&a[0])),
        "heldGuildMemberships" => held_field_setters::held_guild_memberships(&a[0]),
        "heldLegalRep" => held_field_setters::held_legal_rep(&a[0]).unwrap_or(json!({ "keep": 1 })),
        "heldLegalRepInf" => {
            held_field_setters::held_legal_rep(&json!({ "a": "#num:Infinity", "b": "#num:NaN", "c": 2 }))
                .unwrap_or_default()
        }
        "HAND_WRAPS_TEMPLATES" => hand_wraps::hand_wraps_templates(),
        "FLETCH_TEMPLATES" => json!(fletching::FLETCH_TEMPLATES),
        "fletchYield" => num(fletching::fletch_yield(&book, a[0].as_f64())),
        "fletchYieldRri" => num(fletching::fletch_yield(&TemplateBook::embedded(true), a[0].as_f64())),
        other => panic!("unknown case {other}"),
    });
}

/// `Number(lead) || 0` as the fixture carries the lead (a string reads NaN).
fn lead(v: &Value) -> f64 {
    f(v)
}
/// One op of the harm mark's run: foes 0..2 are ids 1..3; 3 is the player (id 0), whose harm marks nothing.
fn harm_op(harm: &mut HarmMark, op: &Value) -> Value {
    let k = f(&op[1]) as u64;
    let now = f(&op[2]);
    let id = Some(if k == 3 { 0 } else { k + 1 });
    let foe = if k == 3 { None } else { id };
    match s(&op[0]) {
        "mark" => harm.mark(foe, HARM_MARK_SPELL_MS, now),
        "struck" => harm.mark(foe, HARM_MARK_STRUCK_MS, now),
        "since" => return harm.fight_since(id, now).map_or(Value::Null, num),
        "within" => return json!(harm.harmed_within(f(&op[3]), now)),
        "low" => harm.mark_low(now),
        "lowSince" => return json!(harm.low_since(op[3].as_f64())),
        "end" => harm.end_fights(),
        "mark?" => return harm.harm_mark(now).map_or(Value::Null, |i| json!(i)),
        "clear" => harm.clear(id),
        _ => harm.clear(None),
    }
    Value::Null
}
