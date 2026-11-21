//! src/systems/card/cardPackActs.js against the JS: conformance/fixtures/rulesd/sys_card_pack_acts.json.

mod common;

use dfo_items::{Item, ItemRules};
use dfo_magic::prices::Haggler;
use dfo_rulesd::systems::card::card_pack_acts as c;
use serde_json::{json, Value};

fn answer(a: c::ActAnswer) -> Value {
    json!({ "ok": a.ok, "text": a.text })
}

#[test]
fn card_pack_acts() {
    let rules = ItemRules::default();
    common::check("sys_card_pack_acts.json", 69, |name, args| {
        let f = |i: usize| common::f(&args[i]);
        match name {
            "cardPackPrice" => {
                common::num(c::card_pack_price(f(0), Haggler { mercantile: f(1), personality: f(2) }, false))
            }
            "cardPackBuy" => {
                let place = match &args[1] {
                    Value::Bool(false) => c::ActPlace::Unknown,
                    Value::Object(p) => c::ActPlace::At {
                        kind: p["kind"].as_str().unwrap().into(),
                        building: p.get("building").map(|b| (common::f(&b["type"]), b["quality"].clone())),
                    },
                    _ if args[0].is_string() => c::ActPlace::Unknown,
                    _ => c::ActPlace::Unseated,
                };
                let mut gold = f(3);
                let mut items: Vec<Item> = Vec::new();
                let a = json!({ "q": args[2] });
                let h = Haggler { mercantile: f(4), personality: f(5) };
                let r = c::pack_buy_rule(&place, &a, h, false, &mut |price| {
                    if gold < price {
                        return false;
                    }
                    gold -= price;
                    let pack = dfo_realm::iliac::items::mint_card_pack(None);
                    rules.add_item(&mut items, Item(pack.as_object().cloned().unwrap()), false);
                    true
                });
                json!([answer(r), gold, items.into_iter().map(|i| Value::Object(i.0)).collect::<Vec<_>>()])
            }
            "cardPackOpen" => {
                let mut entity = args[0].as_object().cloned().unwrap();
                let r = c::pack_open_rule(&rules, &mut entity, &args[1]);
                json!([answer(r), entity])
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
