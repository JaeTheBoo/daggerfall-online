//! src/systems/item/possessedItems.js and src/systems/item/itemIds.js against the JS: conformance/fixtures/rulesc/a_possessed_items.json.

mod common;

use dfo_rulesc::systems::item::item_ids as ids;
use dfo_rulesc::systems::item::possessed_items::{self as pi, ListAt};
use serde_json::{json, Value};

fn at(l: &ListAt) -> Value {
    match l {
        ListAt::List(p) => json!({ "list": p }),
        ListAt::Pieces(ps) => json!({ "pieces": ps }),
    }
}

#[test]
fn possessed_items() {
    common::check("a_possessed_items.json", 60, |name, a| match name {
        "possessedItemLists" => {
            let crossed = a[1].as_bool().unwrap();
            let lists = pi::possessed_item_lists(&a[0], crossed);
            let places: Vec<Value> = pi::possessed_item_list_paths(&a[0], crossed).iter().map(at).collect();
            json!({ "lists": lists, "at": places })
        }
        "standingHolders" => Value::Array(
            pi::standing_pieces(&a[0])
                .into_iter()
                .map(|p| {
                    let (rec, k) = p.rsplit_once('/').unwrap();
                    json!([rec, k])
                })
                .collect(),
        ),
        "valuablePiece" => json!(ids::valuable_piece(&a[0])),
        "ledgerKeyOf" => json!(ids::ledger_key_of(&a[0])),
        "carriedLedgerKeys" => json!(ids::carried_ledger_keys(&a[0])),
        "lockedPiecesOf" => {
            let keys: Vec<String> = a[1].as_array().unwrap().iter().map(|k| k.as_str().unwrap().into()).collect();
            let (p, n) = ids::locked_pieces_of(&a[0], &keys);
            json!([p, n])
        }
        "mintItemId" => {
            let b: Vec<u8> = a[0].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect();
            json!(ids::mint_item_id(b.try_into().unwrap()))
        }
        "stampItemIds" => {
            let mut e = a[0].clone();
            let mut rolls = a[1].as_array().unwrap().iter().map(|b| {
                let v: Vec<u8> = b.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect();
                <[u8; 8]>::try_from(v).unwrap()
            });
            let n = ids::stamp_item_ids(&mut e, &mut || rolls.next().unwrap());
            json!([n, e])
        }
        _ => panic!("unknown case {name}"),
    });
}
