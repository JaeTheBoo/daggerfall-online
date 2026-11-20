//! src/systems/roomLoot.js's dice against the JS: conformance/fixtures/rulese/scenes_room_loot.json.

mod common;

use dfo_rulese::scenes::room_loot as r;
use serde_json::{json, Value};

fn terms(v: &Value) -> Option<r::RoomTerms> {
    if v.is_null() {
        return None;
    }
    Some(r::RoomTerms {
        g: common::f(&v["g"]),
        lv: common::f(&v["lv"]),
        n: v.get("n").map(common::f),
        tm: common::f(&v["tm"]),
        h: v.get("h").and_then(Value::as_str).map(String::from),
    })
}

#[test]
fn room_loot_dice() {
    common::check("scenes_room_loot.json", 470, |name, a| {
        let f = |i: usize| common::f(&a[i]);
        let s = |i: usize| a[i].as_str().unwrap_or("").to_string();
        match name {
            "consts" => json!([
                r::ROOM_BASE_KINDS,
                r::ROOM_BASE_LUCK,
                r::ROOM_BASE_QUARTERS,
                r::ROOM_BASE_FIND,
                r::ROOM_LEVEL_MAX
            ]),
            "signatureOf" => json!(r::signature_of(&s(0))),
            "isRoomBaseKind" => json!(r::is_room_base_kind(&s(0))),
            "roomContainerName" => json!(r::room_container_name(&s(0), &s(1), f(2))),
            "roomBaseLevel" => {
                let ps: Vec<f64> = a[1].as_array().unwrap().iter().map(common::f).collect();
                common::num(r::room_base_level(f(0), &ps))
            }
            "roomBaseGender" => json!(r::room_base_gender(&s(0))),
            "roomRoller" => r::room_roller(f(0), &s(1)),
            "roomTermsBeat" => json!(r::room_terms_beat(&terms(&a[0]).unwrap(), terms(&a[1]).as_ref())),
            "sameRoomTerms" => json!(r::same_room_terms(terms(&a[0]).as_ref(), terms(&a[1]).as_ref())),
            "baseSignature" => json!(r::base_signature(a[0].as_array().unwrap())),
            "bonusShare" => common::num(r::bonus_share(f(0), f(1))),
            "rollBonusSupplies" => {
                let rolls: Vec<f64> = a[3].as_array().unwrap().iter().map(common::f).collect();
                let mut it = rolls.into_iter();
                let mut die = || it.next().unwrap();
                let got = r::roll_bonus_supplies(s(0) == "pile", f(1), f(2), true, &mut die);
                Value::Array(
                    got.iter()
                        .map(|b| match b {
                            r::BonusSupply::Healing => json!("healing"),
                            r::BonusSupply::Magicka => json!("magicka"),
                            r::BonusSupply::Rest(t) => json!(["rest", t]),
                        })
                        .collect(),
                )
            }
            _ => panic!("unknown case {name}"),
        }
    });
}
