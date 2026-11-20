//! src/systems/item/itemLock.js, src/systems/item/itemJunk.js, src/systems/item/itemBound.js and src/systems/item/itemKinds.js against the JS: conformance/fixtures/rulesc/a_item_marks.json.

mod common;

use dfo_items::templates::TemplateBook;
use dfo_rulesc::systems::item::marks as m;
use serde_json::{json, Value};

fn keys(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|k| k.as_str().unwrap().to_string()).collect()
}

const WAYS: [&str; 7] = ["drop", "sell", "trade", "wagon", "storage", "room", ""];

#[test]
fn item_marks() {
    let book = TemplateBook::embedded(false);
    common::check("a_item_marks.json", 50, |name, a| match name {
        "marks" => {
            let locked = keys(&a[0]);
            let b = m::Binds { book: &book, realm_locked: &locked };
            let it = &a[2];
            let toggled = |f: &dyn Fn(&mut Value) -> Value| {
                let mut c = it.clone();
                let r = f(&mut c);
                json!([r, c])
            };
            json!({
                "locked": m::is_locked(it), "lockRefuses": WAYS.map(|w| m::lock_refuses(it, w)),
                "setLockedOn": toggled(&|c| json!(m::set_locked(c, true))),
                "setLockedOff": toggled(&|c| json!(m::set_locked(c, false))),
                "toggleLocked": toggled(&|c| json!(m::toggle_locked(c))),
                "junk": m::is_junk(it), "junkable": b.junkable(it),
                "setJunkOn": toggled(&|c| json!(m::set_junk(c, true))),
                "setJunkOff": toggled(&|c| json!(m::set_junk(c, false))),
                "toggleJunk": toggled(&|c| json!(m::toggle_junk(c))),
                "lockLiftsJunk": toggled(&|c| { m::lock_lifts_junk(c); Value::Null }),
                "realmLocked": b.is_realm_locked(it), "byNature": b.is_bound_by_nature(it), "bound": b.is_bound(it),
                "packOnly": b.is_pack_only(it), "refusesPut": WAYS.map(|w| b.bound_refuses_put(it, w)),
                "tradeText": b.bound_trade_text(Some(it)), "boundText": b.bound_text("Axe", Some(it)),
                "boundLine": b.bound_line(it), "light": m::is_light_source(it), "potion": m::is_potion(it),
            })
        }
        "unbound" => {
            let locked = keys(&a[0]);
            let b = m::Binds { book: &book, realm_locked: &locked };
            let all: Vec<Value> = common::cases("a_item_marks.json")
                .iter()
                .filter(|c| c[0] == "marks" && c[1][0] == a[0])
                .map(|c| c[1][2].clone())
                .filter(Value::is_object)
                .collect();
            json!(b.unbound(&all))
        }
        "texts" => {
            let b = m::Binds { book: &book, realm_locked: &[] };
            json!([
                m::locked_text(""),
                m::locked_text("Axe"),
                m::LOCKED_LINE,
                m::JUNK_LINE,
                b.bound_text("", None),
                m::realm_locked_text("Axe"),
                m::pack_only_text(""),
                m::pack_only_text("Wallet"),
                m::BOUND_LINE,
                m::BOUND_TRADE_TEXT,
                m::JUNK_GROUPS,
                m::LOCK_CLOSES,
                m::BOUND_KEEPS,
                a_templates()
            ])
        }
        _ => panic!("unknown case {name}"),
    });
}

fn a_templates() -> Value {
    use m::templates::*;
    json!({ "Spellbook": SPELLBOOK as i64, "Soul_trap": SOUL_TRAP as i64, "Letter_of_credit": LETTER_OF_CREDIT as i64,
        "Potion_recipe": POTION_RECIPE as i64, "House_Deed": HOUSE_DEED as i64, "Ship_Deed": SHIP_DEED as i64, "Map": MAP as i64,
        "Glass_Bottle": GLASS_BOTTLE as i64, "Torch": TORCH as i64, "Lantern": LANTERN as i64, "Bandage": BANDAGE as i64,
        "Oil": OIL as i64, "Candle": CANDLE as i64, "Parchment": PARCHMENT as i64, "Holy_candle": HOLY_CANDLE as i64,
        "Arrow": ARROW as i64, "Helm": HELM as i64 })
}
