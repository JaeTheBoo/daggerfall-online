//! The potion maker window's rules against the real PotionMakerWindow: conformance/fixtures/scenerules/ui_potion.json.

mod common;

use common::{check, f};
use dfo_scenerules::ui::top::potion_maker_window::{
    ingredients_left, mix_step, scroll_ingredients, BrewDoor, MixResult, MixStep, Pot, POTION_FAILED, POTION_MIXED,
};
use serde_json::{json, Value};

#[test]
fn ui_potion_matches_js() {
    check("ui_potion.json", 6, |name, a| match name {
        "run" => {
            let start = a[0].as_array().unwrap().clone();
            let recipes = a[2].as_array().unwrap();
            let cfg = &a[3];
            let (mut pot, mut scroll, mut potions) = (Pot::default(), 0.0, 0);
            let mut states = Vec::new();
            for op in a[1].as_array().unwrap() {
                let mut boxed: Option<Vec<String>> = None;
                let mut result = Value::Null;
                let left = ingredients_left(&start, &[], &pot.cauldron);
                match op[0].as_str().unwrap() {
                    "add" => {
                        if let Some(it) = left.get(f(&op[1]) as usize) {
                            pot.add(it);
                        }
                    }
                    "remove" => {
                        pot.remove(f(&op[1]) as usize);
                    }
                    "scroll" => scroll = scroll_ingredients(scroll, left.len(), f(&op[1])),
                    "fill" => {
                        let r = &recipes[f(&op[1]) as usize];
                        let ids: Vec<f64> = r[0].as_array().unwrap().iter().map(f).collect();
                        if let Err(why) = pot.fill_from(&ids, r[1].as_str().unwrap(), &left) {
                            boxed = Some(vec![why.to_string()]);
                        }
                    }
                    "mix" => {
                        let ids: Vec<f64> = pot.cauldron.iter().map(|i| f(&i["templateIndex"])).collect();
                        // the mix's law is the host's: the recipe key of the pot's templates, or none
                        let mixed = !ids.is_empty()
                            && dfo_magic::alchemy::recipes().iter().any(|r| {
                                dfo_magic::alchemy::potion_key_from_cauldron(&r.ingredients)
                                    == dfo_magic::alchemy::potion_key_from_cauldron(&ids)
                            });
                        if !ids.is_empty() {
                            result = json!(if mixed { "mixed" } else { "failed" });
                        }
                        let door = match cfg["door"].as_str() {
                            Some("refuse") => BrewDoor::Door,
                            Some("classic") => BrewDoor::Classic(Some("No XP offline.".into())),
                            _ => BrewDoor::None,
                        };
                        let r = if mixed { MixResult::Mixed } else { MixResult::Failed };
                        let spent = match mix_step(&pot, r, door, cfg["ask"] == json!(true)) {
                            MixStep::Nothing => false,
                            MixStep::ThroughDoor => {
                                boxed = Some(vec!["The station is cold.".into()]);
                                false
                            }
                            MixStep::Ask(_) => {
                                boxed = Some(vec!["Asking the realm.".into()]);
                                false
                            }
                            MixStep::Failed => {
                                boxed = Some(vec![POTION_FAILED.into()]);
                                true
                            }
                            MixStep::Mixed(word) => {
                                potions += 1;
                                boxed = Some(std::iter::once(POTION_MIXED.to_string()).chain(word).collect());
                                true
                            }
                        };
                        if spent && cfg["spend"] == json!(true) {
                            pot.cauldron.clear();
                        }
                    }
                    other => panic!("{other}"),
                }
                let left = ingredients_left(&start, &[], &pot.cauldron);
                states.push(json!({
                    "result": result,
                    "cauldron": pot.cauldron.iter().map(|i| i["templateIndex"].clone()).collect::<Vec<_>>(),
                    "label": pot.name_label,
                    "scroll": scroll,
                    "left": left.iter().map(|i| json!([i["templateIndex"], i.get("stackCount").cloned().unwrap_or(json!(1)), i.get("stores").cloned().unwrap_or(Value::Null)])).collect::<Vec<_>>(),
                    "box": boxed,
                    "potions": potions,
                }));
            }
            json!(states)
        }
        _ => panic!("unknown case {name}"),
    });
}
