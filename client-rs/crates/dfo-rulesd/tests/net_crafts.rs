//! The recipes' table and the temper, master and product laws against the JS: conformance/fixtures/rulesd/
//! net_recipes.json and net_crafts.json.

mod common;
mod netkit;

use dfo_items::ItemRules;
use dfo_rulesd::net::{master_law as m, product_record as p, recipe_law as rl, temper_law as t};
use netkit::{a, f, o};
use serde_json::{json, Value};

fn r(args: &[Value]) -> Option<&'static Value> {
    rl::recipe_by_id(a(args, 0))
}

#[test]
fn recipes() {
    common::check("net_recipes.json", 5000, |name, args| match name {
        "RECIPES" => json!(rl::recipes()),
        "recipeById" => json!(r(args)),
        "rollsQuality" => json!(r(args).map(rl::rolls_quality)),
        "dyeOk" => json!(rl::dye_ok(r(args), a(args, 1))),
        "jewelHandOk" => json!(r(args).is_some_and(|r| rl::jewel_hand_ok(r, a(args, 1)))),
        "craftXp" => common::num(rl::craft_xp(f(args, 0), f(args, 1))),
        "QUALITY_EFFECTS" => json!(rl::QUALITY_EFFECTS
            .iter()
            .map(|q| json!({ "condition": q.condition, "weight": q.weight, "rarity": q.rarity }))
            .collect::<Vec<_>>()),
        _ => Value::String(format!("unported {name}")),
    });
}

#[test]
fn crafts() {
    let rules = ItemRules::default();
    common::check("net_crafts.json", 6000, |name, args| {
        let args = &netkit::untag(args);
        let x = o(args, 0);
        match name {
            "temperRecipeOf" => json!(t::temper_recipe_of(&x).and_then(|r| r.get("id"))),
            "temperRefusal" => json!(t::temper_refusal(&x)),
            "pieceQuality" => common::num(t::piece_quality(&x)),
            "temperCost" => json!(r(args).and_then(t::temper_cost).map(|(key, n)| json!({ "key": key, "n": n }))),
            "temperXp" => common::num(r(args).map_or(f64::NAN, |r| t::temper_xp(r, f(args, 1)))),
            "temperFrom" => json!(t::temper_from(&x)),
            "temperStep" => {
                json!(t::temper_step(f(args, 0))
                    .map(|(condition, weight)| json!({ "condition": condition, "weight": weight })))
            }
            "reforgeEssence" => json!(t::reforge_essence(x.as_str(), a(args, 1).unwrap_or(&json!(0)))),
            "masterRecipe" => json!(m::master_recipe(&rules, r(args))),
            "masterGroupOf" => m::master_group_of(r(args)),
            "masterTrackOf" => json!(m::master_track_of(r(args))),
            "masterOptions" => json!(m::master_options(&rules, r(args))
                .into_iter()
                .map(|o| json!([o.id, o.param, o.key, o.proc_]))
                .collect::<Vec<_>>()),
            "masterChoiceRefusal" => json!(m::master_choice_refusal(&rules, r(args), &o(args, 1))),
            "rollMasterLines" => json!(m::roll_master_lines(&rules, r(args), &o(args, 1), &o(args, 2))),
            "masterRecordLinesValid" => json!(m::master_record_lines_valid(&x)),
            "masterLinesOfRecord" => json!(m::master_lines_of_record(&x)),
            "masterRecordLines" => json!(m::master_record_lines(x.as_array().map_or(&[][..], Vec::as_slice))),
            "masterKeyOf" => json!(m::master_key_of(&x)),
            "masterSignature" => json!(m::master_signature(&x)),
            "isMasterWork" => json!(m::is_master_work(&x)),
            "masterDayOf" => common::num(m::master_day_of(f(args, 0))),
            "productRecordValid" => json!(p::product_record_valid(&x)),
            "readProductRecord" => json!(p::read_product_record(&x)),
            "mintVersionOf" => p::mint_version_of(&x),
            "masterLinesOf" => json!(p::master_lines_of(&x)),
            "craftMintVersion" => common::num(p::craft_mint_version(&x)),
            "consts" => json!([
                t::TEMPER_TOP,
                t::TEMPER_KINDS,
                t::TEMPER_SHUT,
                t::REFORGE_RANK,
                m::MASTER_RANK,
                m::MASTER_LINES,
                m::MASTER_PROCS_MAX,
                m::MASTER_KINDS,
                m::MASTER_CATALYSTS
                    .iter()
                    .map(|(k, n, p)| json!({ "key": k, "n": n, "pursuit": p }))
                    .collect::<Vec<_>>(),
                p::PRODUCT_RECORD_V,
                p::PRODUCT_RECORD_MAX,
                p::MINT_VERSION,
                p::MINT_V_MASTER
            ]),
            _ => Value::String(format!("unported {name}")),
        }
    });
}
