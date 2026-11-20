//! The item generator against `src/systems/loot/loot.js` (conformance/loot/gen.mjs).
mod common;

use std::collections::HashMap;

use dfo_items::{Item, ItemRules, Rri};
use dfo_loot::generate::{
    artifact_texture_indices, legacy_artifact_index_bitfield_check, legacy_get_artifact_sub_type, shown_spell_name,
    unlevel_pile_gold, EnemyLootBasics, Gen, LootOpts, MagicTemplate, Shelf, Who, GEN_TABLES_JSON,
};
use dfo_loot::shared::seeded_rolls;
use dfo_loot::themes::themed_ingredient_pool;
use dfo_magic::record::SpellRecord;
use serde_json::{json, Value};

fn gen() -> Gen {
    let all = common::cases("gen.json");
    let state = &all.iter().find(|c| c[0] == "state").unwrap()[2];
    let mut g = Gen::new(ItemRules::new(Rri::default()));
    g.customs = serde_json::from_value(state["customs"].clone()).unwrap();
    g.magic = Some(serde_json::from_value::<Vec<MagicTemplate>>(state["magic"].clone()).unwrap());
    g.spells = state["spells"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e[0].as_i64().unwrap(), SpellRecord::from_value(&e[1])))
        .collect();
    let prices: HashMap<i64, f64> = state["bookPrices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e[0].as_i64().unwrap(), e[1].as_f64().unwrap()))
        .collect();
    g.shelf = Shelf { ids: state["bookIds"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect(), prices };
    g.loot_rebalance = true;
    g.condition_based_prices = true;
    g
}

fn items(v: &[Item]) -> Value {
    Value::Array(v.iter().map(Item::to_value).collect())
}

fn who(v: &Value) -> Who {
    Who { level: common::f(&v["level"]), female: v["gender"] == "female" }
}

#[test]
fn tables_are_the_js() {
    let all = common::cases("gen.json");
    let mut want = all.iter().find(|c| c[0] == "tables").unwrap()[2].clone();
    let t = want.as_object_mut().unwrap();
    for k in ["randomTreasureArchive", "randomTreasureIcons", "dropIconArchives", "dropIconIdxs"] {
        t.remove(k);
    }
    let have: Value = serde_json::from_str(GEN_TABLES_JSON).unwrap();
    assert!(common::same(&have, &want), "data/gen-tables.json differs from the fixture's dump: copy it again");
    let all_t = &all.iter().find(|c| c[0] == "tables").unwrap()[2];
    assert_eq!(all_t["randomTreasureArchive"], json!(dfo_loot::tables::RANDOM_TREASURE_ARCHIVE));
    assert_eq!(all_t["randomTreasureIcons"], json!(dfo_loot::tables::RANDOM_TREASURE_ICONS));
    let idxs: Vec<Value> = dfo_loot::tables::DROP_ICON_IDXS.iter().map(|(a, l)| json!([a, l])).collect();
    assert_eq!(all_t["dropIconIdxs"], Value::Array(idxs));
    for (k, a) in dfo_loot::tables::DROP_ICON_ARCHIVES {
        assert_eq!(all_t["dropIconArchives"][k], json!(a));
    }
    let theme: Value = all_t["creatureTheme"].clone();
    for (m, tiers) in dfo_loot::themes::CREATURE_INGREDIENT_THEME {
        let o = theme[m.to_string()].as_object().unwrap();
        assert_eq!(o.len(), tiers.len(), "{m}");
        for (t, l) in tiers {
            assert_eq!(o[*t], json!(l));
        }
    }
    assert_eq!(theme.as_object().unwrap().len(), dfo_loot::themes::CREATURE_INGREDIENT_THEME.len());
}

#[test]
fn rolls_match_the_js() {
    let mut g = gen();
    let mut setup = serde_json::Map::new();
    for c in common::cases("gen.json").iter().filter(|c| c[0] == "state" || c[0] == "tables") {
        setup.insert(c[0].as_str().unwrap().to_string(), c[2].clone());
    }
    common::check("gen.json", 5000, |name, a| {
        let out_of = |g: &mut Gen, run: &mut dyn FnMut(&Gen, &mut dyn FnMut() -> f64) -> Value| {
            let mut r = seeded_rolls(a[0].as_str().unwrap());
            let mut draws = 0u32;
            let mut d = || {
                draws += 1;
                r()
            };
            let out = run(g, &mut d);
            json!({ "out": out, "draws": draws })
        };
        let rebalance = |g: &mut Gen, on: &Value| {
            let on = on.as_bool().unwrap_or(true);
            g.loot_rebalance = on;
            g.condition_based_prices = on;
        };
        match name {
            "state" | "tables" => setup[name].clone(),
            "createRandomWeapon" => {
                rebalance(&mut g, &a[2]);
                out_of(&mut g, &mut |g, r| g.create_random_weapon(common::f(&a[1]), r).to_value())
            }
            "createRandomArmor" => {
                rebalance(&mut g, &a[2]);
                out_of(&mut g, &mut |g, r| g.create_random_armor(common::f(&a[1]), r).to_value())
            }
            "createRandomClothing" => {
                out_of(&mut g, &mut |g, r| g.create_random_clothing(a[1] == "female", r).to_value())
            }
            "createRandomOfGroup" => {
                out_of(&mut g, &mut |g, r| g.create_random_of_group(a[1].as_str().unwrap(), r).to_value())
            }
            "createRandomBook" => out_of(&mut g, &mut |g, r| g.create_random_book(r).to_value()),
            "createRandomPotion" => out_of(&mut g, &mut |g, r| g.create_random_potion(r).to_value()),
            "createPotion" => out_of(&mut g, &mut |g, _| g.create_potion(common::f(&a[1])).to_value()),
            "createRegularMagicItem" => out_of(&mut g, &mut |g, r| match g.create_regular_magic_item(
                common::f(&a[1]),
                a[2] == "female",
                r,
                a[3].as_i64().unwrap(),
            ) {
                Ok(it) => it.to_value(),
                Err(_) => json!({ "threw": true }),
            }),
            "createArtifact" => {
                out_of(&mut g, &mut |g, _| match g.create_artifact(a[1].as_i64().unwrap(), a[2] == "female") {
                    Ok(it) => it.to_value(),
                    Err(_) => json!({ "threw": true }),
                })
            }
            "generateItems" => {
                rebalance(&mut g, &a[5]);
                let opts = LootOpts { item_chance_scale: common::f(&a[3]), mobile_type: a[4].as_i64() };
                out_of(&mut g, &mut |g, r| items(&g.generate_items(a[1].as_str().unwrap(), who(&a[2]), r, opts)))
            }
            "enemyLootTableKey" => {
                rebalance(&mut g, &a[2]);
                json!(g.enemy_loot_table_key(a[0].as_i64().unwrap(), a[1].as_str().unwrap()))
            }
            "lootMatrix" => {
                rebalance(&mut g, &a[1]);
                let m = g.loot_matrix(a[0].as_str().unwrap());
                json!({"MinGold": m.MinGold, "MaxGold": m.MaxGold, "P1": m.P1, "P2": m.P2, "C1": m.C1, "C2": m.C2,
                    "C3": m.C3, "M1": m.M1, "AM": m.AM, "WP": m.WP, "MI": m.MI, "CL": m.CL, "BK": m.BK, "M2": m.M2,
                    "RL": m.RL})
            }
            "randomlyAddMap" | "randomlyAddPotion" | "randomlyAddPotionRecipe" => out_of(&mut g, &mut |g, r| {
                let mut list = Vec::new();
                let c = common::f(&a[1]);
                let it = match name {
                    "randomlyAddMap" => g.randomly_add_map(c, &mut list, r),
                    "randomlyAddPotion" => g.randomly_add_potion(c, &mut list, r),
                    _ => g.randomly_add_potion_recipe(c, &mut list, r),
                };
                it.map_or(Value::Null, |i| i.to_value())
            }),
            "addEnemyLootExtras" => out_of(&mut g, &mut |g, r| {
                let b = EnemyLootBasics {
                    map_chance: common::f(&a[1]["mapChance"]),
                    loot_table_key: a[1]["lootTableKey"].as_str().map(str::to_string),
                };
                let mut list = Vec::new();
                g.add_enemy_loot_extras(&mut list, &b, r, &mut []);
                items(&list)
            }),
            "pile" => {
                rebalance(&mut g, &a[4]);
                out_of(&mut g, &mut |g, r| {
                    let key = a[1].as_str().unwrap();
                    let level = common::f(&a[2]);
                    let mut list = g.generate_items(key, Who { level, female: false }, r, LootOpts::default());
                    g.add_pile_loot_extras(&mut list, key, r, level, a[3].as_bool().unwrap(), &mut []);
                    items(&list)
                })
            }
            "unlevelPileGold" => {
                let mut list: Vec<Item> = [
                    json!({"group": "Currency", "stackCount": 100}),
                    json!({"group": "Weapons"}),
                    json!({"group": "Currency"}),
                ]
                .iter()
                .map(|v| Item::from_value(v).unwrap())
                .collect();
                unlevel_pile_gold(&mut list, common::f(&a[0]));
                items(&list)
            }
            "themedIngredientPool" => {
                json!(themed_ingredient_pool(a[0].as_i64(), a[1].as_str().unwrap(), &[1, 2, 3]))
            }
            "legacyGetArtifactSubType" => json!(legacy_get_artifact_sub_type(a[0].as_str().unwrap())),
            "legacyArtifactIndexBitfieldCheck" => {
                let mut it = Item::from_value(&a[0]).unwrap();
                legacy_artifact_index_bitfield_check(&mut it);
                it.to_value()
            }
            "artifactTextureIndices" => {
                let (archive, record) = artifact_texture_indices(a[0].as_i64().unwrap(), a[1] == "female");
                json!({ "archive": archive, "record": record })
            }
            "shownSpellName" => {
                let s = shown_spell_name(&g, a[0]["name"].as_str(), a[0]["index"].as_f64(), &|_| None, &|_, n| {
                    n.to_string()
                });
                s.map_or(Value::Null, Value::String)
            }
            other => panic!("no case {other}"),
        }
    });
}

#[test]
fn abyss_matches_the_js() {
    let g = gen();
    common::check("gen-abyss.json", 300, |_, a| {
        let mut list: Vec<Item> = a[2].as_array().unwrap().iter().map(|v| Item::from_value(v).unwrap()).collect();
        let mut worn: Vec<Item> = a[3].as_array().unwrap().iter().map(|v| Item::from_value(v).unwrap()).collect();
        let mut r = seeded_rolls(a[0].as_str().unwrap());
        let mut draws = 0u32;
        let mut d = || {
            draws += 1;
            r()
        };
        g.upgrade_abyss_loot(a[1].as_str().unwrap(), &mut list, &mut worn, &mut d, who(&a[4]));
        json!({ "items": items(&list), "worn": items(&worn), "draws": draws })
    });
}
