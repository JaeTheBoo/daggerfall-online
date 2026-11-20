//! src/systems/chargenSession.js finishChargen against the JS on the real careers, SPELLS.STD and FACTION.TXT:
//! conformance/fixtures/rulesd/sys_chargen{0,1}.arena2.json and sys_chargen_host.arena2.json (git-ignored,
//! regenerated from ARENA2 by `node conformance/run-all.mjs rulesd`). The host file carries the JS spell index.

mod common;

use dfo_items::ItemRules;
use dfo_loot::generate::Gen;
use dfo_rulesd::systems::chargen_apply as c;
use dfo_sheet::dfrandom::DfRandom;
use serde_json::{json, Value};

/// cases.mjs mulberry32: the die the JS's Math.random was replaced by.
fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// The store's compact rows, as the fixture writes them.
fn cols(f: &Value) -> Value {
    let k = |n: &str| f.get(n).cloned().unwrap_or(Value::Null);
    json!([
        k("id"),
        k("rep"),
        k("power"),
        k("flags"),
        k("ally1"),
        k("ally2"),
        k("ally3"),
        k("enemy1"),
        k("enemy2"),
        k("enemy3"),
        k("rulerPowerBonus"),
        k("rulerNameSeed"),
        k("children")
    ])
}

/// The first place two answers differ, for a readable failure.
fn diff(a: &Value, b: &Value, at: &str) -> Option<String> {
    if common::same(a, b) {
        return None;
    }
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for k in x.keys().chain(y.keys()) {
                match (x.get(k), y.get(k)) {
                    (Some(p), Some(q)) => {
                        if let Some(d) = diff(p, q, &format!("{at}.{k}")) {
                            return Some(d);
                        }
                    }
                    (p, q) => return Some(format!("{at}.{k}: js {p:?} rust {q:?}")),
                }
            }
            None
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            x.iter().zip(y).enumerate().find_map(|(i, (p, q))| diff(p, q, &format!("{at}[{i}]")))
        }
        _ => Some(format!(
            "{at}: js {} rust {}",
            a.to_string().chars().take(300).collect::<String>(),
            b.to_string().chars().take(300).collect::<String>()
        )),
    }
}

#[test]
fn finish_chargen() {
    let host = common::cases("sys_chargen_host.arena2.json")[0][2].clone();
    let arr = |k: &str| host[k].as_array().cloned().unwrap();
    let (base, province, custom) = (arr("base"), arr("province"), arr("custom"));
    let base_rows: Vec<Value> = c::create_faction_rep(&base, &province, &custom).iter().map(cols).collect();
    // the JS index (the mods' records merged first, the first record winning a duplicate), from the git-ignored host file
    let by_index: Vec<(i64, Value)> = arr("spells").iter().map(|e| (e[0].as_i64().unwrap(), e[1].clone())).collect();
    let spells = |i: i64| by_index.iter().find(|(k, _)| *k == i).map(|(_, v)| v.clone());
    let mut gen = Gen::new(ItemRules::default());
    gen.shelf.ids = host["bookIds"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    for file in ["sys_chargen0.arena2.json", "sys_chargen1.arena2.json"] {
        let all = common::cases(file);
        assert!(all.len() >= 30, "{file} shrank");
        let mut bad = vec![];
        for case in &all {
            let (name, args, want) = (case[0].as_str().unwrap(), case[1].as_array().unwrap(), &case[2]);
            let got = match name {
                "spellSet" => {
                    let set: Vec<Value> =
                        c::starting_spells(common::f(&args[0]), &spells).iter().map(|s| s["index"].clone()).collect();
                    json!([c::custom_spell_set_index(&args[1]), set])
                }
                "finishChargen" => {
                    let mut entity = args[0].clone();
                    let mut result = args[1].clone();
                    if result.get("factionDict").is_some() {
                        result["factionDict"] = Value::Array(base.clone());
                    }
                    let mut df = DfRandom { seed: args[5].as_u64().unwrap() as u32 };
                    let mut rolls = mulberry32(args[3].as_u64().unwrap() as u32);
                    let mut kit = |e: &mut Value, ci: f64, custom: bool, r: &mut dyn FnMut() -> f64| {
                        let roll = r();
                        e["items"].as_array_mut().unwrap().push(json!({
                            "group": "MiscItems", "templateIndex": 132, "kit": [ci, custom, roll]
                        }));
                        let gold = e.get("goldPieces").and_then(Value::as_f64).unwrap_or(0.0);
                        e["goldPieces"] = json!(gold + 100.0);
                    };
                    let mut h = c::ChargenHost {
                        gen: &gen,
                        spells: if args[2] == true { Some(&spells) } else { None },
                        province_factions: &province,
                        custom_factions: &custom,
                        kit: &mut kit,
                        rolls: &mut rolls,
                        dfrandom: &mut df,
                        character_id: args[4].as_str().unwrap().into(),
                        rri_skill_spells: host["rriSkillSpells"] == true,
                        online: false,
                    };
                    let built = c::finish_chargen(&mut entity, &result, &mut h);
                    let factions = built.factions.map(|list| {
                        Value::Array(
                            list.iter().map(cols).filter(|r| !base_rows.iter().any(|b| common::same(b, r))).collect(),
                        )
                    });
                    json!([entity, factions, dfo_realm::region::conditions::snapshot_region_conditions(&built.regions)])
                }
                _ => Value::String(format!("unported {name}")),
            };
            if let Some(d) = diff(want, &got, name) {
                bad.push(d);
            }
        }
        assert!(
            bad.is_empty(),
            "{file}: {} cases differ:\n{}",
            bad.len(),
            bad.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}
