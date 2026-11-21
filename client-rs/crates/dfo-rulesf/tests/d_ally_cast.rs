//! src/systems/allyCast.js against the JS: conformance/fixtures/rulesf/d_ally_cast.json.

mod common;

use dfo_rulesf::systems::ally_cast::{self as ac, GiftFrom, GiftLineGate};
use serde_json::{json, Value};

#[test]
fn ally_cast_matches_js() {
    common::check("d_ally_cast.json", 300, |name, a| match name {
        "consts" => json!([
            ac::PERSON_RADIUS,
            ac::ALLY_TOUCH_REACH,
            ac::ALLY_RANGE_REACH,
            ac::ALLY_CAST_TYPES,
            ac::COMPANION_UNREAD_TYPES,
            ac::STRANGER_CAST_TYPES,
            ac::ALLY_ARM_RADIUS,
            ac::ALLY_ARMED_LINE,
            ac::COMPANION_ARMED_LINE,
            ac::GIFT_LINE_QUIET_S
        ]),
        "spell" => {
            let s = &a[0];
            let fx: Vec<Value> = s.get("effects").and_then(Value::as_array).map_or(Vec::new(), |l| {
                l.iter().map(|e| json!([ac::ally_effect(e), ac::companion_effect(e), ac::stranger_effect(e)])).collect()
            });
            let has_list = s.get("effects").is_some_and(Value::is_array);
            json!({
                "fx": fx,
                "castable": [ac::ally_castable(s), has_list.then(|| ac::companion_castable(s)), ac::stranger_castable(s)],
                "record": [ac::ally_cast_spell(s, GiftFrom::Mate), ac::ally_cast_spell(s, GiftFrom::Stranger),
                    ac::ally_cast_spell(s, GiftFrom::Companion)],
                "reach": ac::ally_reach_for(s.get("rangeType").unwrap_or(&Value::Null)),
                "frame": ac::ally_cast_frame(s, &a[1], &a[2]),
            })
        }
        "lines" => json!([
            ac::ally_cast_caster_line("Heal", "Bran"),
            ac::ally_cast_caster_line("", "Bran"),
            ac::ally_cast_target_line("Bran", "Heal"),
            ac::ally_cast_target_line("Bran", ""),
            ac::ally_cast_plaque_line("Heal", "Hilda"),
            ac::ally_cast_plaque_line("", "Hilda")
        ]),
        "many" => {
            let names: Vec<&str> = a[0].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
            json!(ac::ally_cast_caster_line_many("Heal", &names))
        }
        "gate" => {
            let mut g = GiftLineGate::default();
            for st in a[0].as_array().unwrap() {
                let got = g.pass(st[1].as_str().unwrap(), st[2] == json!(true), common::f(&st[0]));
                assert_eq!(json!(got), st[3], "gate step {st}");
            }
            Value::Null
        }
        _ => panic!("unknown case {name}"),
    });
}
