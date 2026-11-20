//! The glass against the JS: conformance/fixtures/sysb/naval_glass.json.

mod common;

use common::{check, f, num};
use dfo_sysb::naval::ship_knowledge::*;
use serde_json::{json, Value};

fn s(v: &Value) -> Option<String> {
    v.as_str().map(Into::into)
}
fn reach_of(v: &Value) -> Reach {
    Reach { far: f(&v["far"]), near: f(&v["near"]), eye: f(&v["eye"]), lookout: f(&v["lookout"]) }
}
fn facts(v: &Value) -> ShipFacts {
    let g = |k: &str| v.get(k).cloned().unwrap_or(Value::Null);
    ShipFacts {
        hull: f(&g("hull")),
        name: s(&g("name")).unwrap_or_default(),
        class_line: s(&g("classLine")).unwrap_or_default(),
        faction: s(&g("faction")),
        flag: s(&g("flag")),
        false_flag: s(&g("falseFlag")),
        false_name: s(&g("falseName")),
        false_line: s(&g("falseLine")),
        temper: s(&g("temper")),
        mode: s(&g("mode")),
        hostile: g("hostile").as_bool().unwrap_or(false),
        friendly: g("friendly").as_bool().unwrap_or(false),
        bound: s(&g("bound")).unwrap_or_default(),
        distance: f(&g("distance")),
        speed: f(&g("speed")),
        crew: f(&g("crew")),
        hull_share: f(&g("hullShare")),
        sail_share: g("sailShare").as_f64(),
        fire: g("fire").as_bool().unwrap_or(false),
        cargo: f(&g("cargo")),
        bounty: s(&g("bounty")),
        lore: s(&g("lore")),
    }
}

#[test]
fn naval_glass_matches_js() {
    check("naval_glass.json", 2000, |name, a| match name {
        "hullWord" => json!(hull_word(f(&a[0]))),
        "aHull" => json!(a_hull(f(&a[0]))),
        "unknownName" => json!(unknown_name(f(&a[0]))),
        "merchantOfHull" => json!(merchant_of_hull(f(&a[0]))),
        "gunsWords" => json!(guns_words(f(&a[0]))),
        "falseFlagOf" => json!(false_flag_of(
            a[0].as_str().unwrap(),
            a[1].as_bool().unwrap(),
            f(&a[2]),
            f(&a[3]),
            a[4].as_str().unwrap(),
            a[5].as_bool().unwrap()
        )),
        "glassReach" => {
            let r = glass_reach(a[0].as_bool().unwrap(), a[1].as_bool().unwrap(), f(&a[2]), a[3].as_bool().unwrap());
            json!({ "far": num(r.far), "near": num(r.near), "eye": num(r.eye), "lookout": num(r.lookout) })
        }
        "knowledgeOf" => num(knowledge_of(
            f(&a[0]),
            f(&a[1]),
            &reach_of(&a[2]),
            f(&a[3]),
            a[4].as_bool().unwrap(),
            a[5].as_bool().unwrap(),
        )),
        "glassHolds" => json!(glass_holds(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]))),
        "coloursWords" => json!(colours_words(a[0].as_str(), a[1].as_str())),
        "cargoWords" => json!(cargo_words(f(&a[0]))),
        "handsWords" => json!(hands_words(f(&a[0]))),
        "mindWords" => json!(mind_words(
            a[0].as_bool().unwrap(),
            a[1].as_str(),
            a[2].as_str(),
            a[3].as_str(),
            a[4].as_str().unwrap()
        )),
        "glassCard" => {
            let c = glass_card(&facts(&a[0]), f(&a[1]), f(&a[2]), a[3].as_f64());
            json!({ "title": c.title, "sub": c.sub, "rows": c.rows.iter().map(|(x, y)| json!([x, y])).collect::<Vec<_>>(), "tone": c.tone, "study": num(c.study), "hint": c.hint })
        }
        _ => panic!("unknown case {name}"),
    });
}
