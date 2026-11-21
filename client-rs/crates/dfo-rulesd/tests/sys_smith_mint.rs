//! src/systems/smithItems.js's mint and temper, against the JS.

mod common;

use common::f;
use dfo_items::{Item, ItemRules};
use dfo_loot::generate::Gen;
use dfo_loot::rarity::Ladder;
use dfo_rulesd::systems::smith_mint::*;
use serde_json::{json, Value};

fn item(v: &Value) -> Item {
    Item::from_value(v).unwrap_or_default()
}
fn opt(it: Option<Item>) -> Value {
    it.map_or(Value::Null, |i| i.to_value())
}

#[test]
fn smith_mint_matches_the_js() {
    let gen = Gen::new(ItemRules::default());
    let mut ladder = Ladder::new(&gen.rules);
    ladder.hooks.recipe = Some(recipe_hook());
    let smith = Smith { gen: &gen, ladder: &ladder };
    common::check("sys_smith_mint.json", 1200, |name, a| match name {
        "mint" => opt(smith.mint_piece(&Made::of(&a[0]), &a[1])),
        "market" => opt(smith.mint_market_piece(&a[0])),
        "ofRecipe" => json!(smith.piece_of_recipe(Some(&item(&a[0])), &a[1])),
        "asMinted" => json!(as_minted(&item(&a[0]))),
        "essence" => {
            let mut x = item(&a[0]);
            let idx = f(&a[1]);
            let why = essence_reforge_refusal(&ladder, &x, idx);
            let line = reforge_item(&ladder, &mut x, idx, &a[2]);
            json!({ "why": why, "line": line, "item": x.to_value() })
        }
        "temper" => {
            let mut x = item(&a[0]);
            let took = smith.temper_item(&mut x, &a[1], &a[2]);
            json!({ "took": took, "item": x.to_value() })
        }
        _ => panic!("no case {name}"),
    });
}
