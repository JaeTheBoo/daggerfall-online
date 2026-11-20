//! Brewing at a cauldron against the JS: conformance/fixtures/rulesc/b_potions.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::potions as p;
use serde_json::{json, Value};

fn list(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(f).collect()
}

fn key(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}

#[test]
fn potions() {
    let book = p::Potions::default();
    common::check("b_potions.json", 100, |name, a| match name {
        "potionRecipeKeys" => json!(p::potion_recipe_keys()),
        "potionRecipeByKey" => json!(book.recipe_by_key(key(&a[0])).map(|r| &r.display_name)),
        "potionBundle" => book.potion_bundle(key(&a[0])).unwrap_or(Value::Null),
        "mixCauldron" => book.mix_cauldron(&list(&a[0])).map_or(Value::Null, |(k, r)| json!([k, r.display_name])),
        "gatherRecipe" => {
            let (found, missing) = p::gather_recipe(&list(&a[0]), &list(&a[1]));
            json!({ "found": found.into_iter().map(num).collect::<Vec<_>>(), "missing": missing.into_iter().map(num).collect::<Vec<_>>() })
        }
        "knownRecipes" => {
            let ks: Vec<i32> = a[0].as_array().unwrap().iter().map(key).collect();
            json!(book.known_recipes(&ks).iter().map(|r| &r.display_name).collect::<Vec<_>>())
        }
        "cauldronAccepts" => json!(p::cauldron_accepts(a[0].as_u64().unwrap() as usize)),
        "consumeCauldron" => {
            let c: Vec<(f64, Value)> = list(&a[0]).into_iter().map(|t| (t, json!("Ingredients"))).collect();
            let (pack, wagon) = (list(&a[1]), list(&a[2]));
            match p::consume_cauldron(&c, &mut |t, _| pack.contains(&t), &mut |t, _| wagon.contains(&t)) {
                Ok(()) => json!({ "kind": "spent" }),
                Err(at) => json!({ "kind": "broke", "at": at }),
            }
        }
        "override" => {
            let mut b = p::Potions::default();
            let mut r = dfo_magic_recipe_first();
            r.display_name = "Realm Brew".into();
            r.settings.insert("chanceBase".into(), 9.0);
            b.override_recipes(vec![r]);
            let k = p::potion_recipe_keys()[0];
            json!([b.recipe_by_key(k).map(|r| &r.display_name), b.potion_bundle(k)])
        }
        _ => panic!("unknown case {name}"),
    });
}

fn dfo_magic_recipe_first() -> dfo_magic::alchemy::Recipe {
    dfo_magic::alchemy::recipes()[0].clone()
}
