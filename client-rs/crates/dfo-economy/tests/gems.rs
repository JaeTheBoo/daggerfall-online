//! The graded gems held to `src/systems/gems.js` (`conformance/economy/gems.mjs`).

mod common;
use common::{check, f, num};

use dfo_economy::gems::*;
use dfo_items::{Item, ItemRules};
use serde_json::{json, Map, Value};

fn source(v: &Value) -> GemSource<'_> {
    GemSource {
        kind: v["kind"].as_str().unwrap(),
        tier: f(&v["tier"]),
        boss: v["boss"] == json!(true),
        luck: f(&v["luck"]),
    }
}
/// The case's draws, then `undefined` (NaN) past them; and how many were taken.
fn draws(v: &Value) -> (Vec<f64>, usize) {
    (v.as_array().unwrap().iter().map(f).collect(), 0)
}
fn rolled(d: &mut (Vec<f64>, usize)) -> impl FnMut() -> f64 + '_ {
    move || {
        let x = d.0.get(d.1).copied().unwrap_or(f64::NAN);
        d.1 += 1;
        x
    }
}
fn items(xs: Vec<Item>) -> Value {
    Value::Array(xs.iter().map(Item::to_value).collect())
}
fn opt(x: Option<f64>) -> Value {
    x.map_or(Value::Null, num)
}

fn constants() -> Value {
    let grades = |xs: [f64; 5]| -> Map<String, Value> {
        GEM_GRADES.iter().zip(xs).map(|(g, x)| (g.to_string(), json!(x))).collect()
    };
    json!({
        "GEM_GRADE_PRICE": grades(GEM_GRADE_PRICE),
        "GEM_GRADE_RARITY": grades(GEM_GRADE_RARITY),
        "GEM_FIND": { "base": GEM_FIND_BASE, "perTier": GEM_FIND_PER_TIER, "cap": GEM_FIND_CAP },
        "GEM_GRADE_BANDS": GEM_GRADE_BANDS.iter().map(|(t, w)| json!({ "tier": t, "weights": w })).collect::<Vec<_>>(),
        "GEM_BOSS_TIERS": GEM_BOSS_TIERS,
        "BOSS_GEMS": BOSS_GEMS.iter().map(|(b, n)| (b.to_string(), json!(n))).collect::<Map<_, _>>(),
        "BOSS_GEM_SOURCE": { "tier": BOSS_GEM_SOURCE.tier, "boss": BOSS_GEM_SOURCE.boss },
        "GEM_IDS": GEM_IDS,
        "GEM_GRADES": GEM_GRADES,
    })
}

#[test]
fn gems() {
    let rules = ItemRules::default();
    check("gems.json", 1600, |name, a| match name {
        "const" => constants(),
        "rows" => Value::Array(
            gem_grade_rows(&rules.book)
                .into_iter()
                .map(|r| {
                    json!({
                        "index": r.index,
                        "name": r.name,
                        "baseWeight": r.base_weight,
                        "hitPoints": r.hit_points,
                        "basePrice": r.base_price,
                        "enchantmentPoints": opt(r.enchantment_points),
                        "rarity": num(r.rarity),
                        "isIngredient": true,
                        "worldTextureArchive": opt(r.world_texture_archive),
                        "worldTextureRecord": opt(r.world_texture_record),
                    })
                })
                .collect(),
        ),
        "gem" => {
            let id = a[0].as_str().unwrap();
            json!({
                "template": gem_template_of(id),
                "name": gem_name(id),
                "mint": mint_gem(&rules, id).map_or(Value::Null, |i| i.to_value()),
            })
        }
        "luckMult" => num(luck_mult(f(&a[0]))),
        "gemFindChance" => num(gem_find_chance(&source(&a[0]), a[1] == json!(true))),
        "gemFindChanceDefault" => num(gem_find_chance(&GemSource::default(), true)),
        "gemGradeBand" => json!(gem_grade_band(f(&a[0]), a[1] == json!(true))),
        "rollGem" => {
            let mut d = draws(&a[1]);
            let gem = roll_gem(&rules, &source(&a[0]), &mut rolled(&mut d));
            json!({ "gem": gem.map_or(Value::Null, |i| i.to_value()), "used": d.1 })
        }
        "rollGemFind" => {
            let mut d = draws(&a[2]);
            let gems = roll_gem_find(&rules, &source(&a[0]), a[1] == json!(true), &mut rolled(&mut d));
            json!({ "gems": items(gems), "used": d.1 })
        }
        "rollGemFindNull" => {
            let mut d = draws(&a[0]);
            let gems = roll_gem_find(&rules, &GemSource::default(), true, &mut rolled(&mut d));
            json!({ "gems": items(gems), "used": d.1 })
        }
        "bossGems" => {
            let mut d = draws(&a[2]);
            let gems = boss_gems(&rules, a[0].as_str().unwrap(), a[1] == json!(true), &mut rolled(&mut d));
            json!({ "gems": items(gems), "used": d.1 })
        }
        _ => panic!("no case {name}"),
    });
}
