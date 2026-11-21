//! src/systems/quest/resourceBehaviour.js held to the JS (`conformance/rulesd/quest_resource_behaviour.mjs`).

mod common;

use dfo_rulesd::systems::quest::resource_behaviour::{
    do_click, update, BehaviourState, ClickView, Effect, EnemyView, FoeView, UpdateView,
};
use serde_json::{json, Value};

use common::f;

fn b(v: &Value, k: &str) -> bool {
    v[k].as_bool().unwrap()
}

fn run_update(v: &Value) -> Value {
    let kind = v["kind"].as_str().unwrap();
    let gone = b(v, "gone");
    let mut destroyed = b(v, "destroyed");
    let mut health = f(&v["health"]);
    let st = &v["state"];
    let mut state = BehaviourState {
        is_foe_dead: b(st, "dead"),
        spell_pos: f(&st["spellPos"]) as usize,
        item_pos: f(&st["itemPos"]) as usize,
        restraint_applied: b(st, "restraint"),
    };
    let mut ticks = Vec::new();
    for _ in 0..f(&v["ticks"]) as usize {
        let view = UpdateView {
            destroyed,
            shelved: b(v, "shelved"),
            quest_complete: b(v, "complete"),
            quest_gone: gone,
            individual_home: b(v, "individualHome"),
            questor_host: b(v, "questorHost"),
            is_questor: b(v, "isQuestor"),
            person: (kind == "person" && !gone).then(|| (b(v, "hidden"), b(v, "personDestroyed"))),
            enemy: b(v, "enemy").then(|| EnemyView {
                current_health: health,
                max_health: f(&v["maxHealth"]),
                has_effect_manager: b(v, "effectManager"),
                has_corpse: b(v, "corpse"),
            }),
            foe: (kind == "foe" && !gone).then(|| FoeView {
                hidden: b(v, "hidden"),
                restrained: b(v, "restrained"),
                injured_trigger: b(v, "injured"),
                death_trigger: b(v, "death"),
                kill_count: f(&v["kills"]),
                spawn_count: f(&v["spawns"]),
                spell_queue_len: v["spells"].as_f64().map(|n| n as usize),
                item_queue_count: f(&v["items"]) as usize,
            }),
        };
        let mut log: Vec<String> = Vec::new();
        for e in update(&view, &mut state) {
            match e {
                Effect::SetActive(a) => log.push(format!("active:{a}")),
                Effect::PersonOff => log.push("active:false".into()),
                Effect::Destroy => {
                    destroyed = true;
                    log.push("destroy".into());
                }
                Effect::CastSpells(a, z) => log.extend((a..z).map(|i| format!("spell:{i}"))),
                Effect::AddItems { corpse } => log.push(if corpse { "corpse" } else { "entity" }.into()),
                Effect::SetNonHostile => log.push("nonhostile".into()),
                Effect::SetInjured => log.push("injured".into()),
                Effect::ZeroHealth => {
                    health = 0.0;
                    log.push("health:0".into());
                }
                Effect::IncrementKills => log.push("kill".into()),
            }
        }
        ticks.push(log);
    }
    json!([ticks, [state.is_foe_dead, state.spell_pos, state.item_pos, state.restraint_applied]])
}

#[test]
fn resource_behaviour_matches_the_js() {
    common::check("quest_resource_behaviour.json", 600, |name, args| {
        let v = &args[0];
        match name {
            "update" => run_update(v),
            "click" => {
                let c = do_click(&ClickView {
                    destroyed: b(v, "destroyed"),
                    has_target: b(v, "target"),
                    shelved: b(v, "shelved"),
                    quest_complete: b(v, "complete"),
                    is_item: b(v, "item"),
                    individual_faction: v["faction"].as_f64().filter(|_| b(v, "individual")).map(|x| x as i32),
                });
                let mut log = Vec::new();
                if c.click_resource {
                    log.push("click");
                }
                if c.transfer_item {
                    log.push("give");
                }
                // no quest holds an individual Person here, so a broadcast answers false
                let found = if c.broadcast.is_some() { false } else { c.found };
                json!([found, log, c.transfer_item])
            }
            _ => panic!("unknown case {name}"),
        }
    });
}
