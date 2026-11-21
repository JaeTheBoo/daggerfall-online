//! src/systems/infection.js against the JS: conformance/fixtures/rulesf/d_infection.json.

mod common;

use dfo_rulesf::systems::infection::{self as inf, InfectionStep};
use serde_json::{json, Map, Value};

fn step_json(s: &InfectionStep) -> Value {
    match s.video() {
        Some(v) => json!({ "kind": s.kind(), "video": v }),
        None => json!({ "kind": s.kind() }),
    }
}

/// Where the JS throws the port reads no infection: `got` stands for the throw when it is that answer.
fn or_throw(want: &Value, got: Value, none: Value) -> Value {
    if want == "throw" && got == none {
        json!("throw")
    } else {
        got
    }
}

#[test]
fn infection_matches_js() {
    let wants: Vec<Value> =
        common::cases("d_infection.json").into_iter().filter(|c| c[0] == "entity").map(|c| c[2].clone()).collect();
    let mut at = 0;
    common::check("d_infection.json", 450, |name, a| match name {
        "consts" => {
            let clans: Map<String, Value> = inf::VAMPIRE_CLANS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
            json!([
                { "None": inf::LYCANTHROPY_NONE, "Werewolf": inf::LYCANTHROPY_WEREWOLF, "Wereboar": inf::LYCANTHROPY_WEREBOAR },
                clans,
                { "Vampirism": inf::INFECTION_VAMPIRISM, "Werewolf": inf::INFECTION_WEREWOLF, "Wereboar": inf::INFECTION_WEREBOAR },
                {
                    inf::INFECTION_WEREWOLF: inf::lycanthropy_of(inf::INFECTION_WEREWOLF),
                    inf::INFECTION_WEREBOAR: inf::lycanthropy_of(inf::INFECTION_WEREBOAR)
                },
                inf::LYCANTHROPY_DREAM_VIDEO,
                inf::VAMPIRE_DREAM_VIDEO,
                inf::VAMPIRE_DEATH_VIDEO,
                inf::DEATH_IS_NOT_ETERNAL_TEXT_ID,
                inf::DREAM_AFTER_DAYS,
                inf::TURN_AFTER_DAYS
            ])
        }
        "isLycanthropyInfection" => json!(inf::is_lycanthropy_infection(a[0].as_str().unwrap())),
        "vampireClanForFaction" => json!(inf::vampire_clan_for_faction(&a[0])),
        "vampireTurnRaiseSeconds" => json!(inf::vampire_turn_raise_seconds(common::f(&a[0]))),
        "entity" => {
            let (e, key) = (&a[0], a[1].as_str().unwrap());
            let want = &wants[at];
            at += 1;
            let keys = ["Vampirism-Infection", "Werewolf-Infection", "Wereboar-Infection", "toString", "Plague", ""];
            let accepted: Vec<Value> = keys
                .iter()
                .zip(want["accepted"].as_array().unwrap())
                .map(|(k, w)| or_throw(w, json!(inf::infection_accepted(e, k)), json!(false)))
                .collect();
            let mut c = e.clone();
            let started = inf::start_infection(&mut c, key, common::f(&a[2]), common::f(&a[3]));
            let started = or_throw(&want["started"], json!(started), Value::Null);
            let live = json!([inf::live_infection(e), inf::live_infections(e)]);
            let live = or_throw(&want["live"], live, json!([null, []]));
            json!({ "accepted": accepted, "started": started, "after": c, "live": live })
        }
        "step" => {
            let mut m = a[0].clone();
            inf::mark_dream_played(&mut m);
            json!([step_json(&inf::infection_step(&a[0], common::f(&a[1]))), m])
        }
        "step null" => step_json(&inf::infection_step(&Value::Null, 5.0)),
        "cemetery" => {
            let rolls: Vec<f64> = a[1].as_array().unwrap().iter().map(common::f).collect();
            let mut i = 0;
            let mut roll = || {
                i += 1;
                rolls[i - 1]
            };
            json!(inf::random_cemetery_location_index(&a[0], &mut roll))
        }
        _ => panic!("unknown case {name}"),
    });
}
