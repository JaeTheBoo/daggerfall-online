//! src/systems/reforge.js and src/systems/enchantmentCatalogue.js's pickers, against the JS: the prices, the refusals, every press made on a
//! payer, the purse's payment, and the Item Maker's pickers.

mod common;

use common::{f, num};
use dfo_items::{Item, ItemRules};
use dfo_loot::generate::Gen;
use dfo_loot::rarity::Ladder;
use dfo_loot::spoils::gate::welkynd_shards;
use dfo_loot::spoils::Mint;
use dfo_rulesc::systems::item::marks::Binds;
use dfo_rulesc::systems::potions::Potions;
use dfo_rulesd::systems::enchant_catalogue::*;
use dfo_rulesd::systems::reforge::*;
use dfo_sea::js::Mulberry32;
use serde_json::{json, Map, Value};

fn item(v: &Value) -> Item {
    Item::from_value(v).unwrap_or_default()
}
fn payer(v: &Value) -> Payer {
    Payer {
        items: v["items"].as_array().unwrap().iter().map(item).collect(),
        gold_pieces: v.get("goldPieces").map_or(0.0, f),
        wagon_items: v.get("wagonItems").and_then(Value::as_array).map(|l| l.iter().map(item).collect()),
        bag_items: v.get("bagItems").and_then(Value::as_array).map(|l| l.iter().map(item).collect()),
    }
}
fn payer_value(p: &Payer) -> Value {
    let list = |l: &[Item]| Value::Array(l.iter().map(Item::to_value).collect());
    let mut v = json!({ "items": list(&p.items), "goldPieces": num(p.gold_pieces) });
    if let Some(w) = &p.wagon_items {
        v["wagonItems"] = list(w);
    }
    if let Some(b) = &p.bag_items {
        v["bagItems"] = list(b);
    }
    v
}
fn opt_price(p: Option<Price>) -> Value {
    p.map_or(Value::Null, Price::to_value)
}
fn sock(v: &Value) -> Option<usize> {
    v.as_u64().map(|x| x as usize)
}
fn refused(why: &str) -> Value {
    json!({ "ok": false, "reason": why })
}

#[test]
fn reforge_matches_the_js() {
    let gen = Gen::new(ItemRules::default());
    let rules = &gen.rules;
    let ladder = Ladder::new(rules);
    let potions = Potions::default();
    let mint = |n: f64| welkynd_shards(Mint { gen: &gen, ladder: &ladder }, n);
    let forge = Forge {
        gen: &gen,
        potions: &potions,
        ladder: &ladder,
        binds: Binds { book: &rules.book, realm_locked: &[] },
        shards: &mint,
    };
    common::check("sys_reforge.json", 400, |name, a| match name {
        "shardMint" => mint(1.0).to_value(),
        "prices" => {
            let it = item(&a[0]);
            json!({
                "salvage": num(salvage_shards(Some(&it))), "refusal": forge.salvage_refusal(Some(&it)),
                "reforge": opt_price(reforge_price(&it)), "hone": opt_price(hone_price(&it)),
                "target": forge.imbue_target(&it), "imbue": opt_price(forge.imbue_price(&it)),
                "extract": extract_price(&it, None), "extract1": extract_price(&it, Some(1)), "gem": socket_gem(&it, None),
            })
        }
        "refusals" => {
            let p = payer(&a[0]);
            let it = &p.items[a[1].as_u64().unwrap() as usize];
            let (idx, at, gem) = (f(&a[2]), sock(&a[3]), a[4].as_str().unwrap());
            let gems: Map<String, Value> = gems_held(&p.items).into_iter().map(|(g, n)| (g, num(n))).collect();
            json!({
                "reforge": forge.reforge_refusal(it, idx, &p), "hone": forge.hone_refusal(it, idx, &p),
                "imbue": forge.imbue_refusal(it, &p), "set": forge.set_gem_refusal(it, gem, &p.items, at),
                "unset": forge.unset_gem_refusal(it, at), "extract": forge.extract_gem_refusal(it, &p, at),
                "gems": gems, "salvageable": forge.salvageable(&p.items), "total": num(p.total_gold()),
            })
        }
        "hone" | "reforge" | "unsetGem" | "extract" | "imbue" => {
            let mut p = payer(&a[0]);
            let at = a[1].as_u64().unwrap() as usize;
            let (idx, s) = (f(&a[2]), sock(&a[3]));
            let mut m = Mulberry32::new(f(&a[4]) as u32);
            let mut rolls = || m.next_f64();
            let out = match name {
                "hone" | "reforge" => {
                    let r = if name == "hone" {
                        forge.hone_piece(&mut p, at, idx, &mut rolls)
                    } else {
                        forge.reforge_piece(&mut p, at, idx, &mut rolls)
                    };
                    r.map_or_else(
                        refused,
                        |(line, price)| json!({ "ok": true, "line": line, "price": price.to_value() }),
                    )
                }
                "imbue" => forge
                    .imbue_piece(&mut p, at, &mut rolls)
                    .map_or_else(refused, |(t, price)| json!({ "ok": true, "tier": t, "price": price.to_value() })),
                "unsetGem" => {
                    forge.unset_gem_piece(&mut p, at, s).map_or_else(refused, |g| json!({ "ok": true, "gem": g }))
                }
                _ => forge
                    .extract_gem_piece(&mut p, at, s)
                    .map_or_else(refused, |(g, price)| json!({ "ok": true, "gem": g, "price": num(price) })),
            };
            json!({ "out": out, "payer": payer_value(&p) })
        }
        "setGem" => {
            let mut p = payer(&a[0]);
            let at = a[1].as_u64().unwrap() as usize;
            let out = forge
                .set_gem_piece(&mut p, at, a[2].as_str().unwrap(), sock(&a[3]), sock(&a[4]))
                .map_or_else(refused, |line| json!({ "ok": true, "line": line }));
            json!({ "out": out, "payer": payer_value(&p) })
        }
        "salvageMany" => {
            let mut p = payer(&a[0]);
            let chosen: Vec<usize> = a[1].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect();
            let (count, shards, refused) = forge.salvage_many(&mut p.items, &chosen);
            json!({ "count": count, "shards": num(shards), "refused": refused, "payer": payer_value(&p) })
        }
        "pay" => {
            let mut p = payer(&a[0]);
            let owed = p.deduct_gold(f(&a[1]));
            json!({ "owed": num(owed), "payer": payer_value(&p) })
        }
        _ => panic!("no case {name}"),
    });
}

fn rows(v: &Value) -> Vec<Settings> {
    v.as_array().unwrap().iter().map(Settings::of).collect()
}
fn rows_value(l: &[Settings]) -> Value {
    Value::Array(l.iter().map(Settings::to_value).collect())
}
fn opt_settings(s: Option<Settings>) -> Value {
    s.map_or(Value::Null, |s| s.to_value())
}
fn souls(v: &Value) -> Option<Vec<f64>> {
    v.as_array().map(|a| a.iter().map(f).collect())
}
fn param(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

#[test]
fn enchant_catalogue_matches_the_js() {
    let all = common::cases("sys_enchant_catalogue.json");
    let labels = |t: &str| -> Vec<String> {
        all.iter()
            .find(|c| c[0] == "labels" && c[1][0] == t)
            .map(|c| c[2].as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect())
            .unwrap_or_default()
    };
    common::check("sys_enchant_catalogue.json", 1000, |name, a| match name {
        "labels" => json!(labels(a[0].as_str().unwrap())),
        "kinds" => {
            let t = ENCHANTMENT_TYPES;
            json!({
                "types": t, "powers": t.iter().filter(|k| is_power(k)).collect::<Vec<_>>(),
                "sides": t.iter().filter(|k| is_side_effect(k)).collect::<Vec<_>>(),
                "values": t.iter().map(|k| enchantment_param_values(k).into_iter().map(num).collect::<Vec<_>>()).collect::<Vec<_>>(),
            })
        }
        "settings" => opt_settings(enchantment_settings(a[0].as_str().unwrap(), param(&a[1]), json!(0))),
        "forced" => match param(&a[1]).and_then(|p| forced_enchantments(a[0].as_str().unwrap(), p)) {
            None => Value::Null,
            Some((p, s)) => json!({ "powers": rows_value(&p), "sideEffects": rows_value(&s) }),
        },
        "pick" => match pick_enchantment(a[0].as_str().unwrap(), f(&a[1]), &rows(&a[2]), &rows(&a[3])) {
            None => Value::Null,
            Some(Pick::NoRoom) => json!({ "kind": "noRoom", "text": NO_ROOM_IN_ITEM }),
            Some(Pick::Add { settings, powers, sides }) => json!({ "kind": "add", "settings": settings.to_value(),
                "powers": rows_value(&powers), "sideEffects": rows_value(&sides) }),
        },
        "exclusive" => json!(is_exclusive_to(a[0].as_str().unwrap(), &rows(&a[1]), param(&a[2]))),
        "primary" => {
            let (p, s, so) = (rows(&a[1]), rows(&a[2]), souls(&a[4]));
            let l = Lists { powers: &p, sides: &s, souls: so.as_deref() };
            let t = a[0].as_str().unwrap();
            match primary_pick(t, &l, a[3] == true, &labels(t)) {
                None => Value::Null,
                Some(Primary::Add(s)) => json!({ "kind": "add", "settings": opt_settings(s) }),
                Some(Primary::Choose(o)) => json!({ "kind": "choose", "options": o.into_iter().map(|c| json!({
                    "param": num(c.param), "label": c.label, "settings": opt_settings(c.settings) })).collect::<Vec<_>>() }),
            }
        }
        "pickerList" => {
            let (p, s, so) = (rows(&a[2]), rows(&a[3]), souls(&a[4]));
            let l = Lists { powers: &p, sides: &s, souls: so.as_deref() };
            json!(primary_picker_list(a[0] == true, a[1] == "Weapons", &l, &labels))
        }
        "remove" => rows_value(&remove_enchantment(&rows(&a[0]), a[1].as_str().unwrap(), &a[2])),
        _ => panic!("no case {name}"),
    });
}

#[test]
fn craft_rules_match_the_js() {
    use dfo_rulesd::systems::act_place::{act_place_of, Seat};
    use dfo_rulesd::systems::card::card_pack_acts::ActPlace;
    use dfo_rulesd::systems::item::item_acts::craft_rule;
    let gen = Gen::new(ItemRules::default());
    let rules = &gen.rules;
    let ladder = Ladder::new(rules);
    let potions = Potions::default();
    let mint = |n: f64| welkynd_shards(Mint { gen: &gen, ladder: &ladder }, n);
    let forge = Forge {
        gen: &gen,
        potions: &potions,
        ladder: &ladder,
        binds: Binds { book: &rules.book, realm_locked: &[] },
        shards: &mint,
    };
    common::check("sys_item_acts.json", 150, |_, a| {
        let mut p = payer(&a[1]);
        // the fixture's place reader: an interior, the street, and nothing else
        let reader = |at: &str| match at {
            "inn" => Some(json!({ "kind": "interior", "regionIndex": 17 })),
            "yard" => Some(json!({ "kind": "exterior", "regionIndex": 17 })),
            _ => None,
        };
        let place = match act_place_of(&a[2], Some(&reader)) {
            Seat::Unseated => ActPlace::Unseated,
            Seat::Unknown => ActPlace::Unknown,
            Seat::At(p) => ActPlace::At { kind: p["kind"].as_str().unwrap_or_default().into(), building: None },
        };
        let out = craft_rule(&forge, a[0].as_str().unwrap(), &mut p, &a[2], &place).unwrap();
        json!({ "out": { "ok": out.ok, "text": out.text }, "payer": payer_value(&p) })
    });
}

#[test]
fn enchant_rule_matches_the_js() {
    use dfo_rulesd::systems::act_place::{act_place_of, Seat};
    use dfo_rulesd::systems::card::card_pack_acts::ActPlace;
    use dfo_rulesd::systems::item::item_acts::enchant_rule;
    let gen = Gen::new(ItemRules::default());
    let rules = &gen.rules;
    let potions = Potions::default();
    common::check("sys_item_enchant.json", 200, |_, a| {
        let mut ladder = Ladder::new(rules);
        ladder.on = a[2] == json!(true);
        let mint = |n: f64| welkynd_shards(Mint { gen: &gen, ladder: &ladder }, n);
        let forge = Forge {
            gen: &gen,
            potions: &potions,
            ladder: &ladder,
            binds: Binds { book: &rules.book, realm_locked: &[] },
            shards: &mint,
        };
        let mut p = payer(&a[0]);
        let reader = |at: &str| match at {
            "inn" => Some(json!({ "kind": "interior", "regionIndex": 17 })),
            "yard" => Some(json!({ "kind": "exterior", "regionIndex": 17 })),
            _ => None,
        };
        let place = match act_place_of(&a[1], Some(&reader)) {
            Seat::Unseated => ActPlace::Unseated,
            Seat::Unknown => ActPlace::Unknown,
            Seat::At(p) => ActPlace::At { kind: p["kind"].as_str().unwrap_or_default().into(), building: None },
        };
        // splitStack's minted part is the host's: hand the JS's own back (the fixture's fourth arg), the stack lowered
        let minted = a.get(3).and_then(Value::as_object).cloned();
        let mut split = |l: &mut Vec<Item>, at: usize, n: f64| -> Option<Item> {
            let part = minted.clone().expect("the fixture names the part of every stack it splits");
            let had = l[at].num("stackCount").unwrap_or(1.0);
            l[at].set_num("stackCount", had - n);
            Some(Item(part))
        };
        let out = enchant_rule(&forge, &mut p, &a[1], &place, &mut split);
        json!({ "out": { "ok": out.ok, "text": out.text }, "payer": payer_value(&p) })
    });
}

#[test]
fn an_enchanted_stack_splits_one_off_to_the_pack_end() {
    use dfo_rulesd::systems::card::card_pack_acts::ActPlace;
    use dfo_rulesd::systems::item::item_acts::enchant_rule;
    let gen = Gen::new(ItemRules::default());
    let rules = &gen.rules;
    let potions = Potions::default();
    let ladder = Ladder::new(rules);
    let mint = |n: f64| welkynd_shards(Mint { gen: &gen, ladder: &ladder }, n);
    let forge = Forge {
        gen: &gen,
        potions: &potions,
        ladder: &ladder,
        binds: Binds { book: &rules.book, realm_locked: &[] },
        shards: &mint,
    };
    let ring = json!({ "group": "Jewellery", "templateIndex": 133, "uid": "r", "stackCount": 3 });
    let mut p = payer(&json!({ "items": [ring, { "group": "Weapons", "templateIndex": 113 }], "goldPieces": 90000 }));
    let mut calls = 0;
    let mut split = |l: &mut Vec<Item>, at: usize, n: f64| {
        calls += 1;
        let mut part = l[at].clone();
        l[at].set_num("stackCount", 3.0 - n);
        part.0.remove("uid");
        part.set_num("stackCount", n);
        Some(part)
    };
    let a = json!({ "r": "f".repeat(64), "u": "r", "e": [["FeatherWeight", -1, 0]] });
    let out = enchant_rule(&forge, &mut p, &a, &ActPlace::Unseated, &mut split);
    assert!(out.ok, "{}", out.text);
    assert_eq!(calls, 1);
    assert_eq!(p.items.len(), 3);
    assert_eq!(p.items[0].num("stackCount"), Some(2.0));
    assert!(p.items[0].get("enchantments").is_none());
    assert_eq!(p.items[2].num("stackCount"), Some(1.0));
    assert!(p.items[2].get("enchantments").is_some());
}

#[test]
fn a_stack_is_split_once_and_only_into_a_minted_part() {
    use dfo_rulesd::systems::card::card_pack_acts::ActPlace;
    use dfo_rulesd::systems::item::item_acts::enchant_rule;
    let gen = Gen::new(ItemRules::default());
    let rules = &gen.rules;
    let potions = Potions::default();
    let ladder = Ladder::new(rules);
    let mint = |n: f64| welkynd_shards(Mint { gen: &gen, ladder: &ladder }, n);
    let forge = Forge {
        gen: &gen,
        potions: &potions,
        ladder: &ladder,
        binds: Binds { book: &rules.book, realm_locked: &[] },
        shards: &mint,
    };
    let a = json!({ "r": "f".repeat(64), "u": "r", "e": [["FeatherWeight", -1, 0]] });
    // a host that mints no part (None), and one that pushes the part itself as splitStack does
    for pushes in [false, true] {
        let ring = json!({ "group": "Jewellery", "templateIndex": 133, "uid": "r", "stackCount": 3 });
        let mut p =
            payer(&json!({ "items": [ring, { "group": "Weapons", "templateIndex": 113 }], "goldPieces": 90000 }));
        let mut split = |l: &mut Vec<Item>, at: usize, n: f64| {
            if !pushes {
                return None;
            }
            let mut part = l[at].clone();
            l[at].set_num("stackCount", 3.0 - n);
            part.0.remove("uid");
            part.set_num("stackCount", n);
            l.push(part.clone());
            Some(part)
        };
        let out = enchant_rule(&forge, &mut p, &a, &ActPlace::Unseated, &mut split);
        if !pushes {
            // no fresh piece minted: splitStack(...) ?? held, the gold spent and the whole stack enchanted
            assert!(out.ok, "{}", out.text);
            assert_eq!(p.gold_pieces, 89000.0);
            assert_eq!(p.items.len(), 2);
            assert_eq!(p.items[0].num("stackCount"), Some(3.0));
            assert!(p.items[0].get("enchantments").is_some());
            continue;
        }
        assert!(out.ok, "{}", out.text);
        assert_eq!(p.items.len(), 3, "pushes {pushes}");
        assert_eq!(p.items[0].num("stackCount"), Some(2.0), "pushes {pushes}");
        assert!(p.items[0].get("enchantments").is_none(), "pushes {pushes}");
        assert_eq!(p.items[2].num("stackCount"), Some(1.0), "pushes {pushes}");
        assert!(p.items[2].get("enchantments").is_some(), "pushes {pushes}");
    }
}
