//! hostCombat.js's own-foe loot chain against the JS (conformance/dfo-rulesy/c_foe_loot.mjs): the kit's variant, a
//! foe's whole spawn (table, kit, keep, condition, ladder, cap) and the room's bonus over what its keep let go, each on
//! its own seeded dice with the draws counted.
mod common;

use std::cell::Cell;

use common::{cases, check, f};
use dfo_items::{Item, ItemRules, Rri};
use dfo_loot::generate::{Gen, Shelf};
use dfo_loot::rarity::{FindMint, Ladder, UniqueFind, Weight};
use dfo_loot::shared::seeded_rolls;
use dfo_loot::spoils::kit;
use dfo_rulese::scenes::room_loot::BonusSupply;
use dfo_rulesy::foe_loot::*;
use dfo_sysa::foe_loot_cap::CapRules;
use dfo_travel::rest_items::is_rest_item;
use serde_json::{json, Value};

/// A seeded stream that counts its draws.
fn counted<'a>(name: &str, n: &'a Cell<usize>) -> impl FnMut() -> f64 + 'a {
    let mut r = seeded_rolls(name);
    move || {
        n.set(n.get() + 1);
        r()
    }
}

fn items(v: &[Item]) -> Value {
    Value::Array(v.iter().map(Item::to_value).collect())
}

fn item_list(v: &Value) -> Vec<Item> {
    v.as_array().unwrap().iter().map(|x| Item::from_value(x).unwrap()).collect()
}

/// The client's boot finds, their params the fixture's and their mints stand-ins (crates/dfo-loot tests/piles.rs's):
/// the gun find's one draw, the pellets' stack, the two Ayleid stones.
fn boot_finds<'a>(gen: &'a Gen, state: &Value) -> Vec<UniqueFind<'a>> {
    let item = |v: &Value| Item::from_value(v).unwrap_or_default();
    let (welkynd, varla) = (item(&state["welkynd"]), item(&state["varla"]));
    state["finds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let id = v["id"].as_str().unwrap().to_string();
            let mint: FindMint<'a> = match id.as_str() {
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
fn foe_loot_matches_js() {
    let all = cases("c_foe_loot");
    let state = &all.iter().find(|c| c[0] == "state").unwrap()[2];
    let mut gen = Gen::new(ItemRules::new(Rri::default()));
    gen.customs = serde_json::from_value(state["customs"].clone()).unwrap();
    gen.shelf = Shelf {
        ids: state["bookIds"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect(),
        prices: Default::default(),
    };
    gen.loot_rebalance = true;
    gen.condition_based_prices = state["conditionBasedPrices"].as_bool().unwrap();
    let mut ladder = Ladder::new(&gen.rules);
    ladder.unique_finds = boot_finds(&gen, state);
    ladder.gem_find = Some(kit::gem_find(&gen, ladder.on));
    assert_eq!(ladder.on, state["rarityOn"].as_bool().unwrap());
    let rest = |it: &Item| it.in_group("UselessItems2") && it.template_index().is_some_and(|t| is_rest_item(t as i64));
    let supplies: [&dyn Fn(&Item) -> bool; 1] = [&rest];
    let cap = CapRules { rarity_on: true, supplies: &supplies };
    let world = LootWorld { gen: &gen, ladder: &ladder, cap: &cap, wide: 1.0, bow_left_hand: false };
    let own = f(&state["own"]);
    let mut seen = 0;
    for c in &all {
        let (name, args, want) = (c[0].as_str().unwrap(), &c[1], &c[2]);
        let got = match name {
            "state" => {
                assert_eq!(f(&state["ROOM_BASE_QUARTERS"]), dfo_rulese::scenes::room_loot::ROOM_BASE_QUARTERS);
                let keeps: Vec<f64> = (0..6).map(|q| plain_foe_loot_keep(q as f64)).collect();
                check(name, args, &json!(keeps), &state["plainFoeLootKeep"]);
                seen += 1;
                continue;
            }
            "equipmentVariantFor" => {
                let n = Cell::new(0);
                let mut r = counted(args[2].as_str().unwrap(), &n);
                let got: Vec<Option<i64>> = (0..6)
                    .map(|_| equipment_variant_for(f(&args[0]) as i64, args[1].as_bool().unwrap(), &mut r))
                    .collect();
                json!([got, n.get()])
            }
            "spawnEnemyLoot" => {
                let mut entity = args[0].clone();
                let mt = f(&args[1]) as i64;
                let basics = args[3].clone();
                let o = &args[4];
                let terms = SpawnTerms {
                    level: f(&o["level"]),
                    female: o["female"].as_bool().unwrap(),
                    gate_level: f(&o["gate"]),
                    quarters: f(&o["quarters"]),
                    luck: f(&o["luck"]),
                    find: o["find"].as_f64(),
                    drop_mult: f(&o["lootDropMult"]),
                    quality_mult: f(&o["lootQualityMult"]),
                };
                let n = Cell::new(0);
                let mut r = counted(args[2].as_str().unwrap(), &n);
                let mut rejects = Vec::new();
                let s = spawn_enemy_loot(
                    &world,
                    &mut entity,
                    mt,
                    Some(&basics),
                    &terms,
                    &mut r,
                    &mut [],
                    None,
                    Some(&mut rejects),
                );
                let mut slots = vec![Value::Null; 27];
                for (slot, at, it) in s.slots() {
                    slots[slot as usize] = json!([at.map_or(-1, |i| i as i64), it.to_value()]);
                }
                let weapon = match s.equipped.as_ref().and_then(|e| e.weapon.map(|i| &e.all[i])) {
                    Some(w) => w.to_value(),
                    None => entity.get("weapon").cloned().unwrap_or(Value::Null),
                };
                json!({
                    "items": items(&s.items), "slots": slots, "armorValues": entity["armorValues"], "weapon": weapon,
                    "lootCap": s.loot_cap, "rejects": items(&rejects), "draws": n.get(),
                })
            }
            "rollRoomBonus" => {
                let o = &args[1];
                let mt = f(&o["mobileType"]);
                let basics = Some(o["basics"].clone()).filter(|b| !b.is_null());
                let rejects = item_list(&o["rejects"]);
                let base = item_list(&o["baseItems"]);
                let b = BonusTerms {
                    pile: o["pile"].as_bool().unwrap(),
                    deep_pile: o["deepPile"].as_bool().unwrap(),
                    rejects: &rejects,
                    basics: basics.as_ref(),
                    mobile_type: Some(mt),
                    champion: o["champion"].as_str().map(str::to_string),
                    level: f(&o["level"]),
                    loot_cap: o["lootCap"].as_f64(),
                    base_items: &base,
                    fighters: f(&o["fighters"]),
                    luck: f(&o["luck"]),
                    own_quarters: own,
                    rest_open: state["restOpen"].as_bool().unwrap(),
                };
                let mut mint = |s: BonusSupply| -> Option<Item> {
                    let v = match s {
                        BonusSupply::Healing => &state["healing"],
                        BonusSupply::Magicka => &state["magicka"],
                        BonusSupply::Rest(t) => {
                            &state["rest"].as_array().unwrap().iter().find(|r| f(&r[0]) as i64 == t).unwrap()[1]
                        }
                    };
                    Item::from_value(v)
                };
                let n = Cell::new(0);
                let mut r = counted(args[0].as_str().unwrap(), &n);
                let pieces = roll_room_bonus(&world, &b, &mut r, &mut mint);
                json!({ "pieces": items(&pieces), "draws": n.get() })
            }
            other => panic!("unknown case {other}"),
        };
        check(name, args, &got, want);
        seen += 1;
    }
    assert_eq!(seen, all.len());
}
