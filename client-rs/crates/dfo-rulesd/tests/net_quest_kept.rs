//! src/net/realm/questBook.js's reads and src/net/realm/questKept.js against the JS: conformance/fixtures/rulesd/net_quest_kept.json.

mod common;

use dfo_rulesd::net::realm::{quest_book as qb, quest_kept as qk};
use serde_json::{json, Value};

fn rooms(v: &Value) -> Vec<&str> {
    v.as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default()
}

#[test]
fn quest_kept() {
    common::check("net_quest_kept.json", 500, |name, args| {
        let a0 = Some(&args[0]).filter(|v| !v.is_null());
        match name {
            "questBookOf" => json!(qb::quest_book_of(a0)),
            "questStepsDone" => json!(qb::quest_steps_done(a0, args[1].as_str().unwrap(), &rooms(&args[2]))),
            "questGoldLeft" => json!(qb::quest_gold_left(a0, Some(&args[1]))),
            "questClaimKept" => {
                let (book, kept) = qk::quest_claim_kept(a0, &args[1]);
                json!({ "book": book, "kept": kept })
            }
            "questClaimsDue" => {
                let (book, due) = qk::quest_claims_due(a0, &rooms(&args[1]));
                json!({ "book": book, "due": due })
            }
            "questKeyParts" => {
                json!(qb::quest_key_parts(a0).map(|k| json!({ "s": k.s, "n": k.n, "sym": k.sym })))
            }
            "publicRoom" => json!(args[0].as_str().map_or("", qb::public_room)),
            "stepsOf" => json!(qb::steps_of(a0)),
            _ => Value::String(format!("unported {name}")),
        }
    });
}
