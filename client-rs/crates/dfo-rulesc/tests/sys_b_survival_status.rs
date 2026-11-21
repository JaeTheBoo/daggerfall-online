//! What survival shows against the JS: conformance/fixtures/rulesc/b_survival_status.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::survival::status as s;
use dfo_travel::felt::SurvivalEnv;
use serde_json::{json, Value};

const NOW: f64 = 10_000_000.0;

fn rules(v: &Value) -> Option<dfo_travel::survival::SurvivalRules> {
    v.as_str().and_then(s::rules_of)
}

fn fire() -> SurvivalEnv {
    SurvivalEnv { by_fire: true, ..Default::default() }
}

#[test]
fn survival_status() {
    common::check("b_survival_status.json", 2900, |name, a| match name {
        "needLevel" => {
            let at = s::LevelAt {
                felt: a[3].get("felt").map_or(0.0, f),
                warmed: a[3].get("warmed").and_then(Value::as_bool).unwrap_or(false),
                held: a[3].get("held").and_then(Value::as_bool).unwrap_or(false),
            };
            json!(s::need_level(a[0].as_str().unwrap(), a[1].as_str().unwrap(), rules(&a[2]).as_ref(), at))
        }
        "levelSaid" => json!(s::level_said(a[0].as_str().unwrap(), a[1].as_str().unwrap())),
        "survivalHudChips" => {
            let o = s::ChipsAt {
                vampire: a[2].as_bool().unwrap(),
                endurance: 40.0,
                rules: rules(&a[1]),
                live: a[3].as_array().map(|l| (f(&l[0]), fire())),
            };
            json!(s::survival_hud_chips(Some(&a[0]), NOW, &o))
        }
        "survivalStatusLines" => {
            json!(s::survival_status_lines(&a[0], NOW, a[2].as_bool().unwrap(), 40.0, rules(&a[1]).as_ref()))
        }
        "temperatureReadout" => {
            let env = a[3].as_bool().map(|_| fire());
            let felt = if a[1].is_null() { None } else { Some(f(&a[1])) };
            s::temperature_readout(Some(&a[0]), felt, rules(&a[2]).as_ref(), env.as_ref()).map_or(
                Value::Null,
                |mut r| {
                    for k in ["felt", "at"] {
                        r[k] = num(r[k].as_f64().unwrap_or(f64::NAN));
                    }
                    r
                },
            )
        }
        "boonEffect" => json!(s::boon_effect(a[0].as_str().unwrap())),
        "boonLine" => json!(s::boon_line(a[0].as_str().unwrap())),
        "restedLeft" => json!(s::rested_left(a[0].as_f64())),
        "signedDegrees" => json!(s::signed_degrees(f(&a[0]))),
        _ => panic!("unknown case {name}"),
    });
}
