//! Part c's Materials Bag, made words and law acts against the real JS (conformance/sysa/c_bag.mjs).

mod common;

use common::{check, f};
use dfo_items::{Item, ItemRules};
use dfo_sysa::law_acts::{law_home_said, law_refused_text};
use dfo_sysa::made_words::made_words;
use dfo_sysa::materials_bag::{bag_takes_of, is_bag_item, material_keys, Carried, MaterialsBag};
use serde_json::{json, Map, Value};

fn items(v: &Value) -> Vec<Item> {
    v.as_array().map(|l| l.iter().filter_map(Item::from_value).collect()).unwrap_or_default()
}
fn values(l: &[Item]) -> Value {
    Value::Array(l.iter().map(Item::to_value).collect())
}
fn carried(e: &Value) -> Carried {
    Carried {
        items: items(&e["items"]),
        bag_items: items(&e["bagItems"]),
        wagon_items: items(&e["wagonItems"]),
        bag_takes: e["bagTakes"].as_object().cloned(),
        gold_pieces: e["goldPieces"].as_f64().unwrap_or(0.0),
    }
}
/// The entity as the JS saw it: its own fields with the lists and the takes laid back on.
fn entity(before: &Value, c: &Carried) -> Value {
    let mut e = before.clone();
    e["items"] = values(&c.items);
    e["bagItems"] = values(&c.bag_items);
    e["wagonItems"] = values(&c.wagon_items);
    if let Some(t) = &c.bag_takes {
        e["bagTakes"] = Value::Object(t.clone());
    }
    e
}

fn bag(b: &MaterialsBag, a: &[Value]) -> Value {
    let before = &a[0];
    let key = a[1].as_str().unwrap_or("");
    let max_kg = f(&a[2]);
    let n = f(&a[4]);
    let (stamp, order, counter) = (a[5].as_str(), a[6].as_str(), a[7] == true);
    let mut c = carried(before);
    let all: Vec<&Item> = c.items.iter().chain(&c.bag_items).chain(&c.wagon_items).collect();
    let mut out = Map::new();
    out.insert("keyOf".into(), all.iter().map(|it| b.material_key_of_item(it)).collect::<Vec<_>>().into());
    out.insert("held".into(), json!([b.held_of(&c, key, true), b.held_of(&c, key, false)]));
    out.insert("heldKeys".into(), json!(b.held_keys_of(&c)));
    out.insert("unitKg".into(), json!(b.unit_kg_of(key, false)));
    out.insert("room".into(), json!(b.room_for(&c, key, max_kg, false)));
    let refusals: Vec<Value> = c
        .bag_items
        .iter()
        .map(|it| b.bag_store_refusal(it).map_or(Value::Null, |(r, t)| json!({ "reason": r, "text": t })))
        .collect();
    out.insert("refusal".into(), refusals.into());
    out.insert("mayLeave".into(), json!(dfo_sysa::materials_bag::bag_may_leave(&c)));
    match a[3].as_str().unwrap_or("") {
        "take" => {
            let (taken, moves) = b.take_carried(&mut c, key, n, stamp, order, counter);
            out.insert("taken".into(), json!(taken));
            out.insert("mid".into(), entity(before, &c));
            if a[8] == true {
                c.items.retain(|it| !is_bag_item(it));
            }
            out.insert("backHasBag".into(), json!(dfo_sysa::materials_bag::has_bag(&c.items)));
            b.put_back(&mut c, moves, stamp);
        }
        "mint" => {
            let m = b.mint_carried(&mut c, key, n, max_kg, false, false, false);
            out.insert("got".into(), json!({ "bag": m.bag, "pack": m.pack, "left": m.left }));
        }
        "give" => {
            let (bg, pack, over) = b.give_carried(&mut c, key, n, max_kg, false, false, false);
            out.insert("got".into(), json!({ "bag": bg, "pack": pack, "over": over }));
        }
        _ => {
            let (moved, left) = b.empty_bag_into_pack(&mut c, max_kg);
            out.insert("got".into(), json!({ "moved": moved, "left": left }));
        }
    }
    out.insert("after".into(), entity(before, &c));
    out.insert("takes".into(), bag_takes_of(&entity(before, &c)));
    Value::Object(out)
}

#[test]
fn bag_words_and_law_match_the_js() {
    let rules = ItemRules::default();
    let b = MaterialsBag::new(&rules, false);
    // The proof store as the page keeps it: one potion's stack, its words carried from case to case.
    let mut stacks: std::collections::HashMap<String, Vec<String>> = Default::default();
    check("c_bag.json", 270, |name, args| match name {
        "materialKeys" => json!(material_keys()),
        "bag" => bag(&b, args),
        "bagTakesOf" => json!([
            bag_takes_of(&Value::Null),
            bag_takes_of(&json!({"bagTakes": 3})),
            bag_takes_of(&json!({"bagTakes": {"a": 1}}))
        ]),
        "madeWords" => {
            let id = args[0].as_str().unwrap_or("").to_string();
            let mut told = Vec::new();
            for w in args[1].as_array().into_iter().flatten() {
                let was = stacks.get(&id).map(|mg| json!({ "k": "made", "pf": { "mg": mg } }));
                let mg = made_words(was.as_ref(), w.as_str().unwrap_or(""));
                told.push(json!(mg));
                stacks.insert(id.clone(), mg);
            }
            Value::Array(told)
        }
        "MUSIC_SHEET_ROW" => {
            use dfo_sysa::music_sheet_row as m;
            json!([m::MUSIC_SHEET_TEMPLATE, m::MUSIC_SHEET_GROUP, m::music_sheet_row()])
        }
        "lawRefused" => json!({ "ok": false, "text": law_refused_text() }),
        "lawHomeSaid" => json!(law_home_said(&args[0])),
        other => panic!("no case {other}"),
    });
}
