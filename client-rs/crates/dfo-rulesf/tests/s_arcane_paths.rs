//! src/systems/arcanePaths.js's choice and words against the JS: conformance/fixtures/rulesf/s_arcane_paths.json.

mod common;

use dfo_magic::power::paths;
use dfo_rulesf::systems::arcane_paths as ap;
use dfo_sheet::character::Character;
use serde_json::{json, Value};

fn path(id: &str) -> &'static dfo_magic::power::Path {
    paths().iter().find(|p| p.0 == id).unwrap()
}

fn words(w: Option<&ap::PathWords>) -> Value {
    w.map_or(Value::Null, |w| {
        json!({ "name": w.name, "spell": w.spell, "passiveName": w.passive_name, "passive": w.passive, "rider": w.rider })
    })
}

fn id_of(p: Option<&dfo_magic::power::Path>) -> Value {
    p.map_or(Value::Null, |p| json!(p.0))
}

#[test]
fn arcane_paths_match_js() {
    let ids: Vec<String> = common::cases("s_arcane_paths.json")
        .iter()
        .filter(|c| c[0] == "isPathId")
        .map(|c| c[1][0].as_str().unwrap().to_string())
        .collect();
    common::check("s_arcane_paths.json", 260, |name, a| match name {
        "pathWords" => words(ap::path_words(a[0].as_str().unwrap())),
        "isPathId" => json!(ap::is_path_id(a[0].as_str().unwrap())),
        "pathOfPair" => id_of(ap::path_of_pair(a[0].as_u64().unwrap() as usize, a[1].as_u64().unwrap() as usize)),
        "pathOfSignatureIndex" => id_of(ap::path_of_signature_index(common::f(&a[0]))),
        "pathSchoolsText" => json!(ap::path_schools_text(path(a[0].as_str().unwrap()))),
        "pathPowerRows" => json!(ap::path_power_rows(path(a[0].as_str().unwrap()))),
        "pathAboutRows" => json!(ap::path_about_rows(a[0].as_str().map(path))),
        "PATH_SPELL_MOST" => {
            Value::Object(ap::PATH_SPELL_MOST.iter().map(|(k, v)| (k.to_string(), json!(v))).collect())
        }
        "declined" => json!([ap::PATH_DECLINED_TEXT, ap::PATH_DECLINED_GROWTH_TEXT]),
        "entity" => {
            let e: Character = serde_json::from_value(a[0].clone()).unwrap();
            let held = a[0].get("arcanePath").and_then(Value::as_str);
            let prompted = a[0].get("pathPrompted") == Some(&json!(true));
            json!({
                "pathPossible": ap::path_possible(&e),
                "masteredSchools": ap::mastered_schools(&e),
                "pathOf": id_of(ap::path_of(held)),
                "pathChoices": ap::path_choices(&e, held).iter().map(|p| p.0.clone()).collect::<Vec<_>>(),
                "next": id_of(ap::next_path_choice(&e, held, prompted)),
                "refusals": ids.iter().map(|id| ap::path_refusal(&e, held, id)).collect::<Vec<_>>(),
                "rows": ids.iter().map(|id| json!([ap::path_choice_rows(&e, held, id, true), ap::path_choice_rows(&e, held, id, false)])).collect::<Vec<_>>(),
                "choose": ids.iter().map(|id| {
                    // a held path that is no path's (a number, an unknown id) is kept as the save holds it
                    let mut c = a[0].get("arcanePath").and_then(Value::as_str).map(String::from);
                    let (ok, text) = ap::choose_path(&e, &mut c, id);
                    let kept = if ok { json!(c) } else { a[0].get("arcanePath").cloned().unwrap_or(Value::Null) };
                    json!([ok, text, kept])
                }).collect::<Vec<_>>(),
            })
        }
        "pathsOpenRows" => {
            let open: Vec<_> = a[0].as_array().unwrap().iter().map(|v| path(v.as_str().unwrap())).collect();
            json!(ap::paths_open_rows(&open, a[1] == json!(true)))
        }
        "pathFindings" => json!(ap::path_findings(&a[0])),
        "pathWitnessed" => json!(ap::path_witnessed(&a[0], &a[1])),
        _ => panic!("unknown case {name}"),
    });
}
