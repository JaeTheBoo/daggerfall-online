//! Iliac Hand's tables held to the JS: `conformance/realm/iliac_table.mjs`.
mod common;

use std::collections::VecDeque;

use common::{f, is_undef, n, Xs128};
use dfo_realm::iliac::claims::{iliac_claim_verdict, ClaimNote, IliacClaims};
use dfo_realm::iliac::remote::RemoteIliacTable;
use dfo_realm::iliac::session::{forfeits_after, forfeits_book_restore, forfeits_for, IliacTableSession, SessionSeat};
use dfo_realm::iliac::{hand, items, receipt, table};
use serde_json::{json, Value};

fn opt_str(s: Option<&str>) -> Value {
    s.map_or(Value::Null, |x| json!(x))
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

fn arg(v: &Value) -> Option<&Value> {
    (!is_undef(v)).then_some(v)
}

fn remote(a: &[Value]) -> Value {
    let mut rt = RemoteIliacTable::new(a[0].clone());
    let mut trace = Vec::new();
    for step in a[1].as_array().into_iter().flatten() {
        let local = f(&step[1]);
        let events = rt.apply(&step[0], local);
        trace.push(json!([
            events,
            rt.seat(),
            rt.waiting(),
            rt.view(),
            n(rt.clock_left(local)),
            n(rt.clock_left(local + 30000.0)),
            opt_str(rt.error.as_deref()),
            rt.receipts,
        ]));
    }
    Value::Array(trace)
}

fn seat(v: &Value) -> SessionSeat {
    let g = |k: &str| v.get(k).cloned().unwrap_or(Value::Null);
    SessionSeat { id: g("id"), name: g("name"), deck: g("deck"), temper: g("temper"), grade: g("grade") }
}

fn session(a: &[Value]) -> Value {
    let mut r = Xs128::new(f(&a[0]) as i32);
    let rand32: Box<dyn FnMut() -> f64> = Box::new(move || r.next() * 4_294_967_296.0);
    let mut ses = IliacTableSession::new(seat(&a[1]), seat(&a[2]), rand32, 50_000.0, a[3] == json!(true));
    let over = |x: &IliacTableSession| opt_str(x.over.as_deref());
    let mut trace = vec![json!([ses.drain(), ses.view(), hand::plays_json(&ses.legal()), over(&ses), ses.stake])];
    let script = a[4].as_array().cloned().unwrap_or_default();
    for (i, step) in script.iter().enumerate() {
        let now = f(&step[1]);
        match s(&step[0]) {
            "commit" => {
                let c = ses.player_commit(&step[2], now);
                trace.push(json!([opt_str(c), opt_str(ses.refusal(&step[2])), ses.drain(), ses.view()]));
            }
            "tick" => {
                ses.tick(now);
                trace.push(json!([ses.drain(), ses.view(), hand::plays_json(&ses.legal())]));
            }
            _ => {
                let prize = ses.leave(now);
                if i + 1 == script.len() {
                    trace.push(json!([prize, ses.drain(), ses.view(), over(&ses)]));
                } else {
                    trace.push(json!([prize, ses.drain(), ses.view()]));
                }
            }
        }
    }
    Value::Array(trace)
}

fn claims(a: &[Value]) -> Value {
    let mut book = IliacClaims::new();
    let mut trace = Vec::new();
    for step in a[0].as_array().into_iter().flatten() {
        let now_s = step[2].as_f64();
        let now_ms = f(&step[3]);
        let me = step[4].as_str();
        let mut answers: VecDeque<Value> = step[5].as_array().cloned().unwrap_or_default().into();
        let out = if s(&step[0]) == "add" { book.add(&step[1], now_s) } else { book.tick(now_ms, now_s, me) };
        let mut asked = Vec::new();
        let mut notes = Vec::new();
        if out {
            book.flush(
                now_ms,
                &mut || now_s,
                me,
                &mut |r| {
                    asked.push(json!(r));
                    answers.pop_front().unwrap_or(json!({ "ok": false, "error": "offline" }))
                },
                &mut |note| {
                    notes.push(match note {
                        ClaimNote::Counted(d) => json!(["counted", d]),
                        ClaimNote::Guest => json!(["guest"]),
                        ClaimNote::FoeGuest => json!(["foe"]),
                    })
                },
            );
        }
        trace.push(json!([out, asked, notes, book.kept(now_s)]));
    }
    Value::Array(trace)
}

fn push(list: &mut Vec<Value>, v: Value) {
    list.push(v);
}

/// Drops the `undefined` members the fixture writes as `{"$u": 1}` (JSON never carries them).
fn strip_undef(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            Value::Object(m.iter().filter(|(_, x)| !is_undef(x)).map(|(k, x)| (k.clone(), strip_undef(x))).collect())
        }
        Value::Array(a) => Value::Array(a.iter().map(strip_undef).collect()),
        _ => v.clone(),
    }
}

fn first_diff(path: &str, a: &Value, b: &Value) -> Option<String> {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            x.iter().zip(y).enumerate().find_map(|(i, (p, q))| first_diff(&format!("{path}[{i}]"), p, q))
        }
        (Value::Object(x), Value::Object(y)) if x.len() == y.len() => {
            x.iter().find_map(|(k, p)| first_diff(&format!("{path}.{k}"), p, y.get(k).unwrap_or(&Value::Null)))
        }
        _ if common::same(a, b) => None,
        _ => Some(format!("{path}: {a} vs {b}")),
    }
}

#[test]
fn iliac_table_matches_js() {
    let cases = common::load("iliac_table");
    let mut i = 0;
    common::run("iliac_table", |func, a| {
        let a: Vec<Value> = a.iter().map(strip_undef).collect();
        let a = &a[..];
        let got = port(func, a);
        if let (Some(Ok(g)), Ok(w)) = (&got, &cases[i].out) {
            if let Some(d) = first_diff("", g, w) {
                eprintln!("#{i} {func}: {d}");
            }
        }
        i += 1;
        got
    });
}

fn port(func: &str, a: &[Value]) -> Option<Result<Value, String>> {
    {
        let out = match func {
            "iliacPublicView" => table::iliac_public_view(&a[0]),
            "iliacLook" => Value::Array(table::iliac_look(&a[0], &a[1])),
            "iliacEmpty" => json!(table::iliac_empty(&a[0])),
            "iliacSeatOf" => json!(table::iliac_seat_of(&a[0], &a[1])),
            "iliacSitRefusal" => {
                let p = &a[1];
                opt_str(table::iliac_sit_refusal(&a[0], &p["id"], &p["chair"], &p["deck"]))
            }
            "remote" => remote(a),
            "iliacReceiptValid" => json!(receipt::iliac_receipt_valid(&a[0])),
            "readIliacReceipt" => receipt::read_iliac_receipt(&a[0]).unwrap_or(Value::Null),
            "iliacClaimVerdict" => json!(iliac_claim_verdict(&a[0])),
            "claims" => claims(a),
            "session" => session(a),
            "forfeitsFor" => json!(forfeits_for(&a[0], s(&a[1]), f(&a[2]))),
            "forfeitsAfter" => forfeits_after(&a[0], s(&a[1]), f(&a[2]), s(&a[3])),
            "forfeitsBookRestore" => forfeits_book_restore(&a[0]),
            "isIliacCard" => json!(items::is_iliac_card(&a[0])),
            "isCardPack" => json!(items::is_card_pack(&a[0])),
            "isCardBinder" => json!(items::is_card_binder(&a[0])),
            "iliacCardName" => json!(items::iliac_card_name(&a[0])),
            "iliacCardLines" => json!(items::iliac_card_lines(&a[0])),
            "binderOf" => items::binder_of(&a[0]).cloned().unwrap_or(Value::Null),
            "mintIliacCard" => items::mint_iliac_card(&a[0], arg(&a[1])).unwrap_or(Value::Null),
            "mintCardPack" => items::mint_card_pack(arg(&a[0])),
            "mintBinder" => match items::mint_binder(&a[0]) {
                Some(v) => v,
                None => return Some(Err("throws".into())),
            },
            "collectionOf" => {
                Value::Array(items::collection_of(&a[0]).into_iter().map(|(k, v)| json!([k, n(v)])).collect())
            }
            "deckHeldRefusal" => {
                opt_str(items::deck_held_refusal(a[0].as_array().map_or(&[][..], Vec::as_slice), &a[1]))
            }
            "binderDecks" => Value::Array(items::binder_decks(&a[0])),
            "setBinderDeck" => {
                let mut b = a[0].clone();
                match items::set_binder_deck(&mut b, &a[1], &a[2]) {
                    Some(ok) => json!([ok, b]),
                    None => return Some(Err("throws".into())),
                }
            }
            "dropBinderDeck" => {
                let mut b = a[0].clone();
                let ok = items::drop_binder_deck(&mut b, &a[1]);
                json!([ok, b])
            }
            "cleanBinders" => {
                let mut x = a[0].clone();
                items::clean_binders(&mut x);
                x
            }
            "giveBinder" | "giveBinderGift" | "giveBinderAtChargen" => {
                let mut e = a[0].clone();
                let k = match func {
                    "giveBinder" => items::give_binder(&mut e, &mut push),
                    "giveBinderGift" => items::give_binder_gift(&mut e, &mut push),
                    _ => items::give_binder_at_chargen(&mut e, &mut push),
                };
                json!([k, e])
            }
            "cardWorth" => n(items::card_worth(Some(&a[0]))),
            _ => return None,
        };
        Some(Ok(out))
    }
}
