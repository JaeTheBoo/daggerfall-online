//! src/systems/killEffects.js ghostOf, src/systems/item/heldOut.js, src/systems/spell/bookActs.js and src/systems/card/cardPackAsk.js against the JS:
//! conformance/fixtures/rulese/files_small.json.

mod common;

use dfo_rulese::files::{book_acts, card_pack_ask, held_out::HeldOut, kill_effects};
use serde_json::{json, Value};

/// heldOut's steps over token pieces: a window's list of tokens (a null token is no piece, which a typed list cannot
/// hold), its throw or its non-list (no list), and the characters' packs.
fn held_out(steps: &[Value], packs: &[Value]) -> Value {
    let mut reg: HeldOut<usize, i64> = HeldOut::default();
    let mut tokens = Vec::new();
    let mut log = Vec::new();
    for s in steps {
        match s[0].as_str().unwrap() {
            "hold" => {
                let list: Option<Vec<i64>> = s[2].as_array().map(|a| a.iter().filter_map(Value::as_i64).collect());
                tokens.push(reg.hold_out(s[1].as_u64().unwrap() as usize, Box::new(move || list.clone())));
            }
            "release" => reg.release(tokens[s[1].as_u64().unwrap() as usize]),
            _ => {
                let got = match s[1].as_u64() {
                    Some(e) => {
                        let pack: Vec<i64> = packs[e as usize]
                            .as_array()
                            .map(|a| a.iter().filter_map(Value::as_i64).collect())
                            .unwrap_or_default();
                        reg.held_out_of(&(e as usize), &pack)
                    }
                    None => Vec::new(),
                };
                log.push(json!(got));
            }
        }
    }
    Value::Array(log)
}

/// bookActs' steps as the fixture took them: e1 online, e2 not; the realm's own wait is the fixture's.
fn book_waits(want: &Value) -> Value {
    let mut w: book_acts::BookWaits<u8> = book_acts::BookWaits::default();
    let mut out = Vec::new();
    for row in want.as_array().unwrap() {
        let step = row[0].as_str().unwrap();
        let act_waiting = row[1] == json!(true);
        match step {
            "asked" => {
                w.asked(&1, true);
            }
            "other" => {
                w.asked(&2, false);
            }
            "timed out" => w.settled(&1),
            "twice" => {
                w.asked(&1, true);
                w.asked(&1, true);
            }
            "both" => {
                w.settled(&1);
                w.settled(&1);
            }
            _ => {}
        }
        out.push(json!([
            step,
            act_waiting,
            w.waits(Some(&1), true, act_waiting),
            w.waits(Some(&2), false, act_waiting),
            w.waits(None, false, act_waiting)
        ]));
    }
    Value::Array(out)
}

#[test]
fn small_files() {
    let all = common::cases("files_small.json");
    let waits = all.iter().find(|c| c[0] == "bookWaits").map(|c| c[2].clone()).unwrap();
    common::check("files_small.json", 30, |name, a| match name {
        "ghostOf" => kill_effects::ghost_of(&a[0]).unwrap_or(Value::Null),
        "heldOut" => held_out(a[0].as_array().unwrap(), a[1].as_array().unwrap()),
        "bookWaits" => book_waits(&waits),
        "bookWaitText" => json!(book_acts::book_wait_text()),
        "bookPaid" => json!(book_acts::PAID),
        "buyPackAsked" => {
            json!({ "sent": [["cardPackBuy", card_pack_ask::pack_buy_args(common::f(&a[0]))]], "ok": false })
        }
        "cardsOf" => card_pack_ask::cards_of(Some(&a[0]).filter(|v| !v.is_null())).map_or(json!("throw"), |c| json!(c)),
        _ => Value::String(format!("unported {name}")),
    });
}
