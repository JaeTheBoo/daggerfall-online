//! src/ui/statsCard.js resistanceRows and src/systems/spellcast.js savingChance against the JS:
//! conformance/fixtures/rulese/scenes_stats_resist.json.

mod common;

use dfo_rulese::scenes::stats_resist as s;
use serde_json::{json, Value};

fn tol(v: &Value) -> s::Tolerances {
    let n = |k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0);
    s::Tolerances {
        resistance: n("resistanceFlags"),
        immunity: n("immunityFlags"),
        low_tolerance: n("lowToleranceFlags"),
        critical_weakness: n("criticalWeaknessFlags"),
    }
}
fn target(v: &Value) -> s::SaveTarget {
    s::SaveTarget {
        is_player: v["isPlayer"].as_bool().unwrap(),
        race: (!v["race"].is_null()).then(|| tol(&v["race"])),
        career: tol(&v["career"]),
        bio_magic: common::f(&v["bio"][0]),
        bio_poison: common::f(&v["bio"][1]),
        bio_disease: common::f(&v["bio"][2]),
        resist: v["resist"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (r[0].as_str().unwrap().into(), common::f(&r[1])))
            .collect(),
        willpower: common::f(&v["willpower"]),
        active_effects: v["effects"].as_array().unwrap().clone(),
    }
}

#[test]
fn resistances() {
    common::check("scenes_stats_resist.json", 3500, |name, a| {
        let i = |k: usize| a[k].as_i64().unwrap();
        match name {
            "careerTolerance" => json!(s::career_tolerance(&tol(&a[0]), i(1))),
            "spellHasFlags" => json!(s::spell_has_flags(i(0), i(1), i(2))),
            "savingChance" => {
                let (immune, chance) = s::saving_chance(i(0), i(1), &target(&a[2]), common::f(&a[3]), common::f(&a[4]));
                json!({"immune": immune, "chance": common::num(chance)})
            }
            "resistanceRows" => Value::Array(
                s::resistance_rows(&target(&a[0]))
                    .into_iter()
                    .map(|r| json!({"label": r.label, "save": r.save, "ward": common::num(r.ward), "total": common::num(r.total), "immune": r.immune}))
                    .collect(),
            ),
            _ => panic!("unknown case {name}"),
        }
    });
}
