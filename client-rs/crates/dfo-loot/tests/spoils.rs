//! The spoils' item pieces against the JS (`conformance/loot/spoils*.mjs`): each event's whole list off many receipt
//! seeds, levels and claims, and each mint a case hands dice to with its draws counted.
mod common;

use common::{check, f, num};
use dfo_items::{Item, ItemRules, Rri};
use dfo_loot::generate::Gen;
use dfo_loot::rarity::{Ladder, Source};
use dfo_loot::shared::seeded_rolls;
use dfo_loot::spoils::kit::{self, GemSource, SpoilsData, SPOILS_JSON};
use dfo_loot::spoils::{
    delve, dragon, elite, gate, ketch, list_value, raid, serpent, staff, starfall, super_dungeon, Mint,
};
use serde_json::{json, Map, Value};

/// The generator as the fixture's part booted it.
pub fn gen_of(file: &str) -> Gen {
    let all = common::cases(file);
    let state = &all.iter().find(|c| c[0] == "state").expect("state case")[2];
    let mut g = Gen::new(ItemRules::new(Rri::default()));
    g.customs = serde_json::from_value(state["customs"].clone()).unwrap();
    g.loot_rebalance = true;
    g.condition_based_prices = true;
    g
}

/// Seeded dice that count their draws.
pub fn counted(name: &str) -> (impl FnMut() -> f64, std::rc::Rc<std::cell::Cell<u64>>) {
    let n = std::rc::Rc::new(std::cell::Cell::new(0));
    let m = n.clone();
    let mut r = seeded_rolls(name);
    (
        move || {
            m.set(m.get() + 1);
            r()
        },
        n,
    )
}

pub fn opt_item(it: Option<Item>) -> Value {
    it.map_or(Value::Null, |i| i.to_value())
}

pub fn items(v: &[Item]) -> Value {
    Value::Array(v.iter().map(Item::to_value).collect())
}

/// A source as the fixture writes it (`undefined` is the gate's).
pub fn source(v: &Value) -> (Source, f64) {
    if v.is_null() {
        return (gate::spoils_source(), gate::SPOILS_LUCK);
    }
    let s = Source {
        kind: v.get("kind").and_then(Value::as_str).unwrap_or("corpse").into(),
        tier: v.get("tier").map_or(0.0, f),
        boss: v.get("boss").and_then(Value::as_bool).unwrap_or(false),
        ..Source::default()
    };
    (s, v.get("luck").map_or(50.0, f))
}

/// The case's ladder switch (its last argument when it names one).
pub fn ladder_on(a: &[Value]) -> bool {
    a.last().and_then(Value::as_bool).unwrap_or(true)
}

#[test]
fn table_matches_the_js() {
    let all = common::cases("spoils.json");
    let want = &all.iter().find(|c| c[0] == "table").unwrap()[2];
    let have: Value = serde_json::from_str(SPOILS_JSON).unwrap();
    assert!(common::same(&have, want), "data/spoils.json differs from the fixture's dump: copy it again");
    assert!(!SpoilsData::get().regalia.is_empty());
}

fn rolled(name: &str, f: impl FnOnce(&mut dyn FnMut() -> f64) -> Value) -> Value {
    let (mut r, n) = counted(name);
    let out = f(&mut r);
    json!({ "out": out, "n": n.get() })
}

#[test]
fn gate_and_kit_match_the_js() {
    let gen = gen_of("spoils.json");
    check("spoils.json", 6000, |name, a| {
        let mut ladder = Ladder::new(&gen.rules);
        if matches!(name, "gemFind" | "bossGems" | "gateList") {
            ladder.on = ladder_on(a);
        }
        let m = Mint { gen: &gen, ladder: &ladder };
        let seed = || a[0].as_str().unwrap_or("").to_string();
        let gem_source = |v: &Value| GemSource {
            kind: v["kind"].as_str().unwrap_or("corpse").into(),
            tier: f(&v["tier"]),
            boss: v["boss"].as_bool().unwrap_or(false),
            luck: f(&v["luck"]),
        };
        match name {
            "table" | "state" => common_answer(name),
            "regalia" => rolled(&seed(), |r| opt_item(kit::roll_regalia(m, r))),
            "raidSet" => rolled(&seed(), |r| opt_item(kit::roll_raid_set_piece(m, a[1].as_f64(), r))),
            "serpentSet" => rolled(&seed(), |r| opt_item(kit::roll_serpent_set_piece(m, r))),
            "numidium" => rolled(&seed(), |r| opt_item(kit::roll_numidium_piece(m, r))),
            "starspun" => rolled(&seed(), |r| opt_item(kit::roll_starspun_piece(m, a[1] == true, r))),
            "eltheric" => rolled(&seed(), |r| opt_item(kit::roll_eltheric_piece(m, f(&a[1]), r))),
            "panoply" => rolled(&seed(), |r| opt_item(kit::mint_panoply_piece(m, r))),
            "hourlock" => rolled(&seed(), |r| opt_item(kit::roll_hourlock(m, r))),
            "oath" => rolled(&seed(), |r| opt_item(kit::roll_dragonfire_oath(m, r))),
            "sovereign" => rolled(&seed(), |r| opt_item(kit::roll_sunken_sovereign(m, r))),
            "ketchGilded" => rolled(&seed(), |r| items(&kit::roll_ketch_gilded(m, r))),
            "bossCard" => rolled(&seed(), |r| opt_item(kit::boss_card_roll(m, a[1].as_str().unwrap_or(""), r))),
            "rollGem" => {
                let s = gem_source(&a[1]);
                rolled(&seed(), |r| opt_item(kit::roll_gem(&gen, s.tier, s.boss, r)))
            }
            "gemFind" => {
                let s = gem_source(&a[1]);
                rolled(&seed(), |r| items(&kit::roll_gem_find(&gen, ladder.on, &s, r)))
            }
            "bossGems" => rolled(&seed(), |r| items(&kit::boss_gems(m, a[1].as_str().unwrap_or(""), r))),
            "pellets" => kit::create_pellets(&gen, if a[0].is_null() { 20.0 } else { f(&a[0]) }).to_value(),
            "starglass" => kit::starglass(m, f(&a[0])).to_value(),
            "welkynd" => gate::welkynd_shards(m, f(&a[0])).to_value(),
            "portalStones" => gate::portal_stones(m, f(&a[0])).to_value(),
            "thunderlock" | "pistolet" => {
                let mat = a[0].get("material").map_or(4.0, f);
                let cond = a[0].get("condition").filter(|v| !v.is_null()).map(f);
                let it = if name == "thunderlock" {
                    kit::create_thunderlock(m, mat, cond)
                } else {
                    kit::create_pistolet(m, mat, cond)
                };
                it.to_value()
            }
            "sigilStone" => gate::sigil_stone(m).to_value(),
            "portalBook" => gate::mint_portal_book(m).to_value(),
            "spoilsBase" => rolled(&seed(), |r| gate::spoils_base(m, f(&a[1]), r).to_value()),
            "magicOrBetter" => {
                let (s, luck) = source(&a[1]);
                rolled(&seed(), |r| Value::from(gate::magic_or_better(&s, luck, r)))
            }
            "gateList" => {
                let cl = a[2].as_object().map(|o| gate::GateClaims {
                    x: o.get("x").and_then(Value::as_str).map(String::from),
                    r: o.get("r").and_then(Value::as_f64),
                    p: o.get("p").and_then(Value::as_f64),
                });
                list_value(&gate::gate_spoils_list(m, f(&a[0]), f(&a[1]), cl.as_ref()))
            }
            "tithe" => list_value(&gate::tithe_list(m, f(&a[0]), f(&a[1]))),
            "restack" | "nameEmbers" => {
                let Some(arr) = a[0].as_array() else {
                    return json!({ "n": 0, "list": null });
                };
                let mut list: Vec<Item> = arr.iter().map(|v| Item::from_value(v).unwrap_or_default()).collect();
                let k = if name == "restack" {
                    gate::restack_stones(&gen.rules, &mut list)
                } else {
                    gate::name_embers(&mut list)
                };
                json!({ "n": k, "list": items(&list) })
            }
            "portalGift" | "bookGift" => {
                let mut e: Map<String, Value> = a[0].as_object().cloned().unwrap_or_default();
                let k = if name == "portalGift" {
                    gate::give_portal_gift(m, &mut e)
                } else {
                    gate::give_portal_book_gift(m, &mut e)
                };
                json!({ "n": num(k), "entity": e })
            }
            _ => panic!("unknown case {name}"),
        }
    });
}

/// The table and state cases answer themselves (the table has its own test).
fn common_answer(name: &str) -> Value {
    let all = common::cases("spoils.json");
    all.into_iter().find(|c| c[0] == name).map(|c| c[2].clone()).unwrap_or(Value::Null)
}

#[test]
fn elite_matches_the_js() {
    let gen = gen_of("spoils-elite.json");
    check("spoils-elite.json", 2000, |name, a| {
        let mut ladder = Ladder::new(&gen.rules);
        if name == "egList" {
            ladder.on = ladder_on(a);
        }
        if name == "eliteLoot" {
            ladder.roller_level = dfo_loot::level_gate::gate_level_value(Some(&a[2]));
        }
        let m = Mint { gen: &gen, ladder: &ladder };
        let seed = || a[0].as_str().unwrap_or("").to_string();
        match name {
            "state" => gen_state("spoils-elite.json"),
            "egList" => {
                let o = &a[3];
                let opts = elite::EgOpts {
                    lord: o["lord"].as_str().unwrap_or("").into(),
                    pity: o.get("pity").and_then(Value::as_array).map_or(Vec::new(), |p| p.iter().map(f).collect()),
                    gold_only: o.get("goldOnly") == Some(&Value::Bool(true)),
                    embers: o.get("embers").and_then(Value::as_f64),
                };
                list_value(&elite::eg_spoils_list(m, f(&a[0]), f(&a[1]), f(&a[2]), &opts))
            }
            "reliquaries" => {
                let rl: Vec<f64> = a[2].as_array().unwrap().iter().filter_map(Value::as_f64).collect();
                list_value(&elite::eg_reliquary_list(m, f(&a[0]), f(&a[1]), &rl))
            }
            "lordArm" => rolled(&seed(), |r| opt_item(elite::eg_lord_arm(m, a[1].as_str().unwrap_or(""), f(&a[2]), r))),
            "eliteLoot" => rolled(&seed(), |r| items(&elite::elite_loot(m, f(&a[1]), r))),
            "tieredGear" => {
                rolled(&seed(), |r| opt_item(elite::tiered_gear(m, f(&a[1]), a[2].as_str().unwrap_or(""), r)))
            }
            "eliteRareChance" => num(elite::elite_rare_chance(f(&a[0]))),
            "grant" => {
                let e = &a[1];
                let level = if a[2].is_null() { f(&e["level"]) } else { f(&a[2]) };
                let mut granted = e.get("_eliteLoot") == Some(&Value::Bool(true));
                let (mut r, n) = counted(&seed());
                let laid = elite::grant_elite_loot(
                    m,
                    e.get("eliteFoe") == Some(&Value::Bool(true)),
                    &mut granted,
                    level,
                    &mut r,
                );
                let out = if laid.is_empty() && n.get() == 0 { Value::Null } else { items(&laid) };
                json!({ "items": out, "n": n.get() })
            }
            _ => panic!("unknown case {name}"),
        }
    });
}

fn gen_state(file: &str) -> Value {
    common::cases(file).into_iter().find(|c| c[0] == "state").map(|c| c[2].clone()).unwrap_or(Value::Null)
}

#[test]
fn events_match_the_js() {
    let gen = gen_of("spoils-events.json");
    let pile: Vec<Item> = common::cases("spoils-events.json")
        .into_iter()
        .find(|c| c[0] == "pile")
        .and_then(|c| c[2].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .map(|v| Item::from_value(v).unwrap_or_default())
        .collect();
    check("spoils-events.json", 3000, |name, a| {
        let mut ladder = Ladder::new(&gen.rules);
        ladder.on = ladder_on(a);
        if name == "vault" {
            ladder.sigil_online = a[6] == true;
        }
        let m = Mint { gen: &gen, ladder: &ladder };
        let (s, lv) = (a.first().map_or(0.0, f), a.get(1).map_or(0.0, f));
        let stood = |v: &Value| v == "stood";
        match name {
            "state" => gen_state("spoils-events.json"),
            "pile" => Value::Array(pile.iter().map(Item::to_value).collect()),
            "sd" => list_value(&super_dungeon::sd_spoils_list(m, s, lv)),
            "raid" => list_value(&raid::raid_spoils_list(m, s, lv, a[2].as_f64(), a[3] == true)),
            "dragon" => list_value(&dragon::dragon_spoils_list(m, s, lv, stood(&a[2]))),
            "staff" => list_value(&staff::staff_spoils_list(m, s, lv, f(&a[2]))),
            "ketch" => list_value(&ketch::ketch_spoils_list(m, s, lv)),
            "star" => list_value(&starfall::star_spoils_list(m, s, lv, f(&a[2]), f(&a[3]))),
            "serpent" => list_value(&serpent::serpent_spoils_list(m, s, lv, stood(&a[2]))),
            "vault" => {
                let ty = if a[1].is_null() { f64::NAN } else { f(&a[1]) };
                let level = f(&a[3]);
                let source = delve::vault_source(ty, a[2] == true, level);
                let used = if a[4] == true { delve::vault_source(f64::NAN, false, level) } else { source.clone() };
                let none = a[5] == true;
                let (mut r, n) = counted(a[0].as_str().unwrap_or(""));
                let out = delve::roll_vault(m, || if none { Vec::new() } else { pile.clone() }, level, &used, &mut r);
                let src = json!({
                    "kind": source.kind, "tier": num(source.tier), "boss": source.boss,
                    "qualityMult": num(source.quality_mult), "family": source.family,
                    "rollerLevel": source.roller_level.map(num),
                });
                json!({ "source": src, "out": items(&out), "n": n.get() })
            }
            _ => panic!("unknown case {name}"),
        }
    });
}
