//! src/systems/customClass.js against the JS: conformance/fixtures/rulesf/c_custom_class.json.

mod common;

use dfo_rulesf::systems::custom_class::{self as c, CustomClass, Pick};
use serde_json::{json, Value};

fn slots(v: &Value) -> Vec<Option<usize>> {
    v.as_array().unwrap().iter().map(|s| s.as_u64().map(|n| n as usize)).collect()
}

fn ints(v: &Value) -> Vec<i64> {
    v.as_array().unwrap().iter().map(|s| s.as_i64().unwrap()).collect()
}

fn picks(v: &Value) -> Vec<Pick> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|p| Pick {
            primary: p["primary"].as_str().unwrap().into(),
            secondary: p["secondary"].as_str().unwrap_or("").into(),
            difficulty: p["difficulty"].as_i64().unwrap_or(0),
        })
        .collect()
}

fn pick_json(l: &[Pick]) -> Value {
    json!(l
        .iter()
        .map(|p| json!({ "primary": p.primary, "secondary": p.secondary, "difficulty": p.difficulty }))
        .collect::<Vec<_>>())
}

fn stats(v: &Value) -> [f64; 8] {
    let a = v.as_array().unwrap();
    std::array::from_fn(|i| common::f(&a[i]))
}

#[test]
fn custom_class_matches_js() {
    common::check("c_custom_class.json", 900, |name, a| match name {
        "difficulty" => {
            let p = c::difficulty_points(common::f(&a[0]), common::f(&a[1]), common::f(&a[2]));
            json!([common::num(p), common::num(c::advancement_multiplier(p)), common::num(c::dagger_fraction(p))])
        }
        "daggerFraction" => {
            let p = common::f(&a[0]);
            json!([common::num(c::dagger_fraction(p)), common::num(c::advancement_multiplier(p))])
        }
        "availableSkills" => json!(c::available_skills(&slots(&a[0]))),
        "buildCustomCareer" => c::build_custom_career(
            a[0].as_str().unwrap(),
            common::f(&a[1]),
            &slots(&a[2]),
            &stats(&a[3]),
            a[4].as_f64(),
        ),
        "classAffinityIndex" => {
            let custom: Vec<Option<i64>> = a[0].as_array().unwrap().iter().map(Value::as_i64).collect();
            let careers: Vec<Vec<i64>> = a[1].as_array().unwrap().iter().map(ints).collect();
            json!(c::class_affinity_index(&custom, &careers))
        }
        "HELP_TOPICS" => json!(c::HELP_TOPICS.iter().map(|(_, t, id)| json!([t, id])).collect::<Vec<_>>()),
        "rep" => {
            let r = ints(&a[0]);
            let reps: c::Reps = std::array::from_fn(|i| r[i]);
            json!([c::rep_step(&reps, a[1].as_str().unwrap(), common::f(&a[2])), c::rep_points_to_distribute(&reps)])
        }
        "roundNearestBarHeight" => common::num(c::round_nearest_bar_height(common::f(&a[0]))),
        "repClick" => c::rep_click(common::f(&a[0]), common::f(&a[1]))
            .map_or(Value::Null, |(g, v)| json!({ "group": g, "value": common::num(v) })),
        "adv" => {
            let p = a[0].as_str().unwrap();
            json!([c::secondary_list_for(p), c::adv_dis_adjustment(p, a[1].as_str().unwrap())])
        }
        "cannotAdd" => {
            let one = |v: &Value| picks(&json!([v])).remove(0);
            json!(c::cannot_add(&one(&a[0]), &picks(&a[1]), &picks(&a[2])))
        }
        "customClassDoc" => {
            let r = ints(&a[4]);
            let cc = CustomClass {
                name: a[0].as_str().unwrap().into(),
                hp: common::f(&a[1]),
                skills: slots(&a[2]),
                stats: stats(&a[3]),
                reps: std::array::from_fn(|i| r[i]),
                advantages: picks(&a[5]),
                disadvantages: picks(&a[6]),
            };
            c::custom_class_doc(&cc)
        }
        "parse" => match c::parse_custom_class_doc(&a[0]) {
            Err(e) => json!({ "ok": false, "error": e }),
            Ok((cc, skipped)) => json!({
                "ok": true,
                "value": {
                    "name": cc.name,
                    "hp": cc.hp,
                    "skills": cc.skills,
                    "stats": c::STAT_KEYS.iter().zip(cc.stats).map(|(k, v)| ((*k).to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
                    "reps": c::REP_GROUPS.iter().zip(cc.reps).map(|(k, v)| ((*k).to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
                    "advantages": pick_json(&cc.advantages),
                    "disadvantages": pick_json(&cc.disadvantages),
                },
                "skipped": skipped,
            }),
        },
        other => panic!("unknown case {other}"),
    });
}
