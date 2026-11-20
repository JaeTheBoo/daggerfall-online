//! The pieces a home laid on a character (`src/net/realm/questKeptPieces.js` `piecesLaidIn`): a change's `a` put into
//! the live character, a piece over the one of its id it holds, a stack beside its like.

use serde_json::{Map, Value};

use dfo_items::piece::{count_of, print_of};
use dfo_items::{Item, ItemRules};
use dfo_trades::wagon::mend::piece_uid_ok;

use crate::js::truthy;

const LISTS: [&str; 5] = ["items", "wagonItems", "bagItems", "furnishings", "otherItems"];

fn item(v: &Value) -> Item {
    Item(v.as_object().cloned().unwrap_or_default())
}

/// `piecesLaidIn`: lays the pieces and stacks of `ch.a` in `target`; answers how many it placed.
pub fn pieces_laid_in(rules: &ItemRules, target: &mut Value, ch: Option<&Value>) -> usize {
    let all = ch.and_then(|c| c.get("a")).and_then(Value::as_array).cloned().unwrap_or_default();
    let a: Vec<&Map<String, Value>> = all
        .iter()
        .filter_map(Value::as_object)
        .filter(|it| it.get("uid").and_then(Value::as_str).is_some_and(piece_uid_ok))
        .collect();
    let rows: Vec<&Map<String, Value>> = all
        .iter()
        .filter_map(Value::as_object)
        .filter(|it| {
            let i = Item((*it).clone());
            !it.contains_key("uid") && rules.piece_stacks(&i) && count_of(&i) > 0.0
        })
        .collect();
    let Some(t) = target.as_object_mut() else { return 0 };
    if a.is_empty() && rows.is_empty() {
        return 0;
    }
    // the lists searched for a piece's id are those that were lists before the pack was made
    let listed: Vec<&str> = LISTS.into_iter().filter(|k| t.get(*k).is_some_and(Value::is_array)).collect();
    if !t.get("items").is_some_and(Value::is_array) {
        t.insert("items".into(), Value::Array(Vec::new()));
    }
    for it in &rows {
        let row = Item((*it).clone());
        let (print, quest) = (print_of(&row), truthy(it.get("questItem")));
        let Some(items) = t.get_mut("items").and_then(Value::as_array_mut) else { break };
        let like = items.iter_mut().find(|x| {
            x.is_object() && {
                let xi = item(x);
                rules.piece_stacks(&xi) && print_of(&xi) == print && truthy(x.get("questItem")) == quest
            }
        });
        match like {
            Some(x) => {
                let n = count_of(&item(x)) + count_of(&row);
                x["stackCount"] = crate::net::v::num(n);
            }
            None => {
                let mut m = (*it).clone();
                m.insert("stackCount".into(), crate::net::v::num(count_of(&row)));
                items.push(Value::Object(m));
            }
        }
    }
    for it in &a {
        let uid = it.get("uid");
        let there = listed.iter().find_map(|k| {
            t.get(*k)?.as_array()?.iter().position(|x| x.is_object() && x.get("uid") == uid).map(|i| (*k, i))
        });
        match there {
            Some((k, i)) => {
                if let Some(x) = t.get_mut(k).and_then(|l| l.get_mut(i)).and_then(Value::as_object_mut) {
                    for (key, v) in it.iter() {
                        x.insert(key.clone(), v.clone());
                    }
                }
            }
            None => {
                if let Some(items) = t.get_mut("items").and_then(Value::as_array_mut) {
                    items.push(Value::Object((*it).clone()));
                }
            }
        }
    }
    a.len() + rows.len()
}
