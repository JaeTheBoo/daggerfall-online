//! The player before creation and the boot's door against conformance/fixtures/dfo-ruless/a_boot.json: playerEntity's
//! literal and surfacePlayer, createTestPreset's arm and the heir's notice, the realm notice, the born member's
//! address and exitToTitleMenu's last word.

mod common;

use std::collections::BTreeMap;

use dfo_ruless::boot_way::{self as b, BootAsk, BootWay, TitleDoor, TitleStep};
use dfo_ruless::headless::class_file_name;
use dfo_ruless::player_entity::{pre_chargen_player, surface_player, PlayerSlot, Surface};
use dfo_tail::legacy::places::SearchParams;
use dfo_tail::legacy::store::Storage;
use serde_json::{json, Value};

#[derive(Default)]
struct Mem(BTreeMap<String, String>);

impl Storage for Mem {
    fn get_item(&self, key: &str) -> Result<Option<String>, ()> {
        Ok(self.0.get(key).cloned())
    }
    fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()> {
        self.0.insert(key.into(), value.into());
        Ok(())
    }
    fn remove_item(&mut self, key: &str) -> Result<(), ()> {
        self.0.remove(key);
        Ok(())
    }
    fn keys(&self) -> Result<Vec<String>, ()> {
        Ok(self.0.keys().cloned().collect())
    }
}

#[test]
fn boot() {
    common::check("a_boot.json", 100, |name, a| match name {
        "preChargenPlayer" => pre_chargen_player(),
        "surfacePlayer" => {
            let shot = dfo_sysb::nr::page_query::page_has("shot", a[1].as_str().unwrap());
            json!(match surface_player(a[0] == true, shot, a[2] == true) {
                Surface::Nothing => "nothing",
                Surface::Publish => "publish",
                Surface::Withdraw => "withdraw",
            })
        }
        "realmNotice" => {
            let mut s = Mem::default();
            let ok = b::set_realm_notice(&mut s, a[0].as_str().unwrap());
            json!([ok, b::take_realm_notice(&mut s), b::take_realm_notice(&mut s)])
        }
        "bornAddress" => {
            let info: Vec<(Value, Value)> =
                a[0].as_array().unwrap().iter().map(|r| (r[0].clone(), r[1].clone())).collect();
            json!(b::born_address(&info, a[1].as_str().unwrap(), a[2].as_str().unwrap(), a[3].as_str().unwrap()))
        }
        "exitToTitleMenu" => {
            // the page's address starts "unset"; a last word, when set, runs between the first call and the retry
            let mut door = TitleDoor::default();
            door.set_before(a[0].as_f64().unwrap() > 0.0);
            let mut href = "unset".to_string();
            let mut steps = vec![];
            match door.exit("/play/") {
                TitleStep::Navigate(to) => href = to,
                TitleStep::LastWordFirst => {
                    // the word runs after this call returns, then the door is called again
                    steps.extend([json!(href.clone()), json!("word")]);
                    if let TitleStep::Navigate(to) = door.exit("/play/") {
                        href = to;
                    }
                }
            }
            if steps.is_empty() {
                steps.push(json!(href.clone()));
            }
            steps.push(json!(href.clone()));
            if let TitleStep::Navigate(to) = door.exit("/play/") {
                href = to;
            }
            steps.push(json!(href));
            Value::Array(steps)
        }
        "bootWay" => {
            let o = &a[0];
            let p = SearchParams::parse(o["q"].as_str().unwrap());
            let ask = BootAsk {
                test_preset: o["test"] == true,
                chargen_done: o["done"] == true,
                legacyborn: p.has("legacyborn"),
                load: p.has("load"),
                class: p.0.iter().find(|(k, _)| k == "class").map(|(_, v)| v.clone()),
                classicload: p.has("classicload"),
                pending_classic: o["pending"] == true,
            };
            match b::boot_way(&ask) {
                BootWay::TestPreset => json!(["test", null, null]),
                BootWay::LegacyBorn => {
                    let why = "CLASS00.CFG: 404 - not in the stored ARENA2 selection and no server copy; re-pick a complete ARENA2 folder";
                    json!(["legacy", null, b::heir_failed_notice(why, o["realmNew"] == true)])
                }
                BootWay::Headless(c) => json!(["headless", class_file_name(c), null]),
                BootWay::Wizard => json!(["wizard", null, null]),
                BootWay::None => json!(["none", null, null]),
            }
        }
        _ => Value::String(format!("unported {name}")),
    });
}

#[test]
fn player_is_none_until_creation() {
    let mut slot = PlayerSlot::default();
    assert!(slot.player().is_none());
    slot.entity_mut()["chargenDone"] = json!(true);
    assert_eq!(slot.player().unwrap()["race"], "Breton");
}
