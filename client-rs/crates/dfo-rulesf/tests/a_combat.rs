//! The combat files' fight rules against the JS: conformance/fixtures/rulesf/a_combat.json.

mod common;

use dfo_rulesf::combat::{pvp_armour_casting, pvp_evade, pvp_guard, pvp_potions};
use serde_json::{json, Value};

fn list(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

#[test]
fn combat_matches_js() {
    common::check("a_combat.json", 100, |name, a| match name {
        "pvpPotionKind" => json!(pvp_potions::pvp_potion_kind(&list(&a[0]))),
        "potionKindsOf" => json!(pvp_potions::potion_kinds_of(&list(&a[0]), a[1] == json!(true))),
        "pvpPotionBundle" => pvp_potions::pvp_potion_bundle(&a[0], a[1] == json!(true)),
        "pvpAbsorbChance" => json!(pvp_guard::pvp_absorb_chance(&list(&a[0]), common::f(&a[1]))),
        "pvpShielded" => json!(pvp_guard::pvp_shielded(&list(&a[0]))),
        "pvpReflectChance" | "pvpReflectChanceRaw" => json!(pvp_guard::pvp_reflect_chance(common::f(&a[0]))),
        "pvpWardKept" => {
            let els: Vec<pvp_guard::ElementGuard> = list(&a[2])
                .iter()
                .map(|g| pvp_guard::ElementGuard {
                    resisted: common::f(&g["resisted"]),
                    immune: g["immune"] == json!(true),
                    chance: common::f(&g["chance"]),
                })
                .collect();
            let els: [pvp_guard::ElementGuard; 5] = els.try_into().unwrap();
            json!(pvp_guard::pvp_ward_kept(pvp_guard::pvp_reflect_chance(common::f(&a[0])), common::f(&a[1]), &els))
        }
        "savingLands" => json!(pvp_guard::saving_lands(common::f(&a[0]))),
        "pvpArmourCastSpeed" => common::num(pvp_armour_casting::pvp_armour_cast_speed(
            a[0] == json!(true),
            a[1] == json!(true),
            common::f(&a[2]),
        )),
        "pvpArmourCastMod" => json!(pvp_armour_casting::PVP_ARMOUR_CAST_MOD),
        "pvpEvadeText" => match pvp_evade::pvp_evade_heard(false) {
            pvp_evade::EvadeHeard::Line(t) => {
                assert_eq!(pvp_evade::pvp_evade_heard(true), pvp_evade::EvadeHeard::Missed);
                json!(t)
            }
            pvp_evade::EvadeHeard::Missed => Value::Null,
        },
        _ => panic!("unknown case {name}"),
    });
}

/// src/combat/pvpPotions.js pvpPotionKind: `if (!e) return null` (no recipe in the table has a null first effect to record).
#[test]
fn a_falsy_first_effect_has_no_kind() {
    assert_eq!(pvp_potions::pvp_potion_kind(&[Value::Null, json!({ "key": "a" })]), None);
    assert_eq!(pvp_potions::pvp_potion_kind(&[json!(0)]), None);
    assert_eq!(pvp_potions::pvp_potion_kind(&[json!({ "key": "a" })]), Some("other"));
}
