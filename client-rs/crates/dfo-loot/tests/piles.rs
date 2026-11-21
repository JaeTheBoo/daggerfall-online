//! Pile rolls against `src/systems/loot/pileRolls.js` (conformance/loot/piles.mjs), each roll's draws counted.
mod common;

use std::collections::HashMap;

use common::{check, f};
use dfo_items::{Item, ItemRules, Rri};
use dfo_loot::generate::{Gen, MagicTemplate, Shelf};
use dfo_loot::piles::{camp_pile_items, treasure_hall, treasure_pile_items, PileFor};
use dfo_loot::rarity::{Ladder, UniqueFind, Weight};
use dfo_loot::shared::seeded_rolls;
use dfo_loot::spoils::{kit, Mint};
use dfo_magic::record::SpellRecord;
use serde_json::{json, Value};

fn state() -> Value {
    common::cases("piles.json").into_iter().find(|c| c[0] == "state").expect("state case")[2].clone()
}

fn gen_of(state: &Value) -> Gen {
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

/// The client's boot finds, their params the fixture's and their mints stand-ins: the gun find's one draw, the
/// pellets' stack, the two Ayleid stones.
fn boot_finds<'a>(gen: &'a Gen, state: &Value) -> Vec<UniqueFind<'a>> {
    let item = |v: &Value| Item::from_value(v).unwrap_or_default();
    let (welkynd, varla) = (item(&state["welkynd"]), item(&state["varla"]));
    state["finds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let id = v["id"].as_str().unwrap().to_string();
            let mint: dfo_loot::rarity::FindMint<'a> = match id.as_str() {
                "dwarven-thunderlock" => Box::new(|r: &mut dyn FnMut() -> f64| {
                    r();
                    Vec::new()
                }),
                "dwemer-pellets" => Box::new(move |r: &mut dyn FnMut() -> f64| {
                    vec![kit::create_pellets(gen, 4.0 + 8f64.min((r() * 9.0).floor()))]
                }),
                "welkynd-stone" => {
                    let w = welkynd.clone();
                    Box::new(move |_: &mut dyn FnMut() -> f64| vec![w.clone()])
                }
                "varla-stone" => {
                    let w = varla.clone();
                    Box::new(move |_: &mut dyn FnMut() -> f64| vec![w.clone()])
                }
                other => panic!("an unknown boot find {other}"),
            };
            UniqueFind {
                id,
                min_tier: f(&v["minTier"]),
                weight: v.get("weight").map_or(1.0, f),
                weights: v.get("weights").map(|w| Weight {
                    base: f(&w["base"]),
                    per_tier: f(&w["perTier"]),
                    cap: f(&w["cap"]),
                }),
                late: v.get("late") == Some(&Value::Bool(true)),
                final_: v.get("final") == Some(&Value::Bool(true)),
                mint,
            }
        })
        .collect()
}

#[test]
fn piles_match_the_js() {
    let st = state();
    let mut gen = gen_of(&st);
    check("piles.json", 900, |name, a| {
        if name == "state" {
            return st.clone();
        }
        if name == "hall" {
            return Value::Bool(treasure_hall(f(&a[0]), f(&a[1])));
        }
        let camp = name == "camp";
        let at = if camp { 1 } else { 2 };
        let who = PileFor { level: f(&a[at]), female: a[at + 1] == "female", luck: f(&a[at + 2]) };
        let tail = &a[a.len() - 3..];
        gen.online = tail[0] == true;
        let gen = &gen;
        let mut ladder = Ladder::new(&gen.rules);
        ladder.sigil_online = tail[1] == true;
        ladder.on = tail[2] == true;
        ladder.unique_finds = boot_finds(gen, &st);
        ladder.gem_find = Some(kit::gem_find(gen, ladder.on));
        let m = Mint { gen, ladder: &ladder };
        let mut n = 0u64;
        let mut dice = seeded_rolls(a[0].as_str().unwrap_or(""));
        let mut r = || {
            n += 1;
            dice()
        };
        let out = if camp {
            camp_pile_items(m, who, a[4] == true, &mut r, &mut [])
        } else {
            treasure_pile_items(m, f(&a[1]), who, &mut r, &mut [])
        };
        json!({ "out": out.iter().map(Item::to_value).collect::<Vec<_>>(), "n": n })
    });
}
