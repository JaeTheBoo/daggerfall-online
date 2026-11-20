//! Holds the market book and the arrivals' sweep to the JS: conformance/fixtures/economy/market_book.json and
//! market_book_steps.json, written by conformance/economy/market_book.mjs.

mod common;

use std::collections::VecDeque;

use common::{cases, check, f, same};
use dfo_economy::market_book::{self as b, Arrivals, BookState, KeptTable, ReadCache, Tick};
use serde_json::{json, Value};

fn steps(name: &str) -> Vec<Value> {
    cases("market_book_steps.json").into_iter().find(|c| c[0] == name).unwrap()[2].as_array().unwrap().clone()
}

#[test]
fn book_words_match_js() {
    check("market_book.json", 9, |name, a| match name {
        "constants" => json!({
            "MARKET_KEPT_KEY": b::MARKET_KEPT_KEY, "MARKET_CACHE_MS": b::MARKET_CACHE_MS,
            "MARKET_CACHE_KEPT": b::MARKET_CACHE_KEPT, "MARKET_TRIES": b::MARKET_TRIES,
            "MARKET_RETRY_MS": b::MARKET_RETRY_MS, "MARKET_ID_MS": b::MARKET_ID_MS,
            "MARKET_CLOSED_RECHECK_MS": b::MARKET_CLOSED_RECHECK_MS, "MARKET_KEPT_TEXT": b::MARKET_KEPT_TEXT,
            "PIECE_KEPT_ERROR": b::PIECE_KEPT_ERROR, "MARKET_MOVED": b::MARKET_MOVED, "PIECE_GONE": b::PIECE_GONE,
            "ARRIVALS_FIRST_MS": b::ARRIVALS_FIRST_MS, "ARRIVALS_AGAIN_MS": b::ARRIVALS_AGAIN_MS,
            "ARRIVALS_SOON_MS": b::ARRIVALS_SOON_MS, "ARRIVALS_LATE_MS": b::ARRIVALS_LATE_MS,
            "ARRIVALS_WAIT_MAX_MS": b::ARRIVALS_WAIT_MAX_MS, "ARRIVALS_TRIES": b::ARRIVALS_TRIES,
        }),
        "marketArrivedText" => json!(b::market_arrived_text(a[0].as_str().unwrap())),
        "marketBackText" => json!(b::market_back_text(a[0].as_str().unwrap())),
        "mintMarketRid" => {
            let bytes: Vec<u8> = a[0].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect();
            json!(b::mint_market_rid(&bytes.try_into().unwrap()))
        }
        other => panic!("no case {other}"),
    });
}

/// The book's state as the fixture records it.
fn snap(s: &BookState, now: f64) -> Value {
    json!({
        "open": s.open(now), "balance": s.balance, "road": s.road,
        "counts": { "listings": s.counts.0, "orders": s.counts.1, "bids": s.counts.2 },
        "listingsMax": s.listings_max, "held": s.held, "goldHeld": s.gold_held,
    })
}

#[test]
fn book_matches_js() {
    let mut state = BookState::default();
    let mut cache = ReadCache::default();
    let mut kept: Option<KeptTable> = None;
    let mut account: Option<String> = Some("acc1".into());
    let mut character = "r00000000000000000001".to_string();
    let mut now = 1_000_000.0;
    let mut rid_bytes = 0u32;
    for (i, s) in steps("book").iter().enumerate() {
        let op = s["op"].as_array().unwrap();
        let slot = format!("{}|{character}", account.clone().unwrap_or_default());
        let mut calls = 0;
        // one ask: up to MARKET_TRIES tries, the queued answers in order, `offline` past them
        let ask = |queue: &mut VecDeque<Value>, calls: &mut u32| {
            let mut r = Value::Null;
            for _ in 0..b::MARKET_TRIES {
                *calls += 1;
                r = queue.pop_front().unwrap_or_else(|| json!({ "ok": false, "error": "offline" }));
                if !b::ask_again(&r) {
                    break;
                }
            }
            r
        };
        let result = match op[0].as_str().unwrap() {
            "tick" => {
                now += f(&op[1]);
                Value::Null
            }
            "switch" => {
                account = op[1].as_str().map(str::to_string);
                character = op[2].as_str().unwrap().to_string();
                Value::Null
            }
            "read" => {
                let key = b::read_key(&slot, op[1].as_str().unwrap(), &op[2]);
                let hit = cache.touch(&key).cloned();
                match cache.fresh(&key, now, op[3] == true) {
                    Some(h) => {
                        state.heard_hit(&h.data);
                        json!({ "ok": h.error.is_none(), "data": h.data, "error": h.error, "stale": h.stale })
                    }
                    None => {
                        let mut queue: VecDeque<Value> = op[4].as_array().unwrap().iter().cloned().collect();
                        let r = ask(&mut queue, &mut calls);
                        if state.heard(&r, now).forget {
                            cache.forget();
                        }
                        let e = cache.store(&key, hit.as_ref(), &r, now);
                        json!({ "ok": e.error.is_none(), "data": e.data, "error": e.error, "stale": e.stale })
                    }
                }
            }
            "cancel" => {
                let bytes: Vec<u8> = (0..15).map(|j| ((rid_bytes + j) % 256) as u8).collect();
                rid_bytes += 15;
                if account.is_none() {
                    json!({ "ok": false, "error": "no-session" })
                } else {
                    let table = kept.get_or_insert_with(KeptTable::default);
                    let rid = b::mint_market_rid(&bytes.try_into().unwrap());
                    table.keep(&slot, "cancels", json!({ "rid": rid, "listing": op[1] }));
                    let mut queue: VecDeque<Value> = op[2].as_array().unwrap().iter().cloned().collect();
                    let r = ask(&mut queue, &mut calls);
                    let heard = state.heard(&r, now);
                    if heard.forget {
                        cache.forget();
                    }
                    if r["ok"] == true {
                        table.let_go(&slot, "cancels", &rid);
                        cache.forget();
                        json!({ "ok": true, "data": r["data"] })
                    } else if b::is_kept(&r) {
                        json!({ "ok": false, "kept": true, "error": r["error"], "text": b::MARKET_KEPT_TEXT })
                    } else {
                        table.let_go(&slot, "cancels", &rid);
                        json!({ "ok": false, "error": r.get("error").cloned().unwrap_or("server".into()) })
                    }
                }
            }
            k => panic!("no step {k}"),
        };
        let got = json!({
            "op": s["op"], "now": now, "result": result, "calls": calls, "state": snap(&state, now),
            "kept": kept.as_ref().map(KeptTable::text),
        });
        assert!(same(&got, s), "step {i}\n  js:   {s}\n  rust: {got}");
    }
}

#[test]
fn kept_table_reads_storage_as_js() {
    let mut t = KeptTable::parse(Some("[1,2]"));
    assert_eq!(t.text(), "{}");
    t = KeptTable::parse(Some("{\"a|b\":{\"lists\":[{\"rid\":\"k1\",\"body\":{\"provenance\":\"p1\"}}],\"buys\":5}}"));
    assert_eq!(t.kept_of("a|b")["buys"], json!([]));
    assert_eq!(t.kept_pieces("a|b"), vec![json!("p1")]);
    assert!(t.let_go("a|b", "lists", "k1"));
    assert_eq!(t.text(), "{}");
    assert!(!t.let_go("a|b", "lists", "k1"));
}

#[test]
fn arrivals_match_js() {
    let mut arr = Arrivals::default();
    let mut ready = true;
    let mut roads: VecDeque<Value> = VecDeque::new();
    let mut settles: VecDeque<Value> = VecDeque::new();
    let mut road: Vec<Value> = Vec::new();
    let now = 5_000_000.0;
    let me = json!("r1");
    let sweep = |arr: &mut Arrivals,
                 roads: &mut VecDeque<Value>,
                 settles: &mut VecDeque<Value>,
                 road: &mut Vec<Value>,
                 poke: bool| {
        let r = roads.pop_front().unwrap_or_else(|| json!({ "ok": true }));
        if let Some(Value::Array(rows)) = r.get("road") {
            *road = rows.clone();
        }
        if poke {
            arr.soon();
        }
        let s = settles.pop_front().unwrap_or_else(|| json!({ "ok": true, "settled": 0, "refused": [] }));
        let mine = b::mine_on_road(road, Some(&me));
        arr.swept(&r, &s, &mine, now);
    };
    for (i, s) in steps("arrivals").iter().enumerate() {
        let op = s["op"].as_array().unwrap();
        match op[0].as_str().unwrap() {
            "start" => arr.start(),
            "ready" => ready = op[1] == true,
            "road" => roads.push_back(op[1].clone()),
            "settle" => settles.push_back(op[1].clone()),
            "fire" => {
                if arr.tick(ready) == Tick::Sweep {
                    sweep(&mut arr, &mut roads, &mut settles, &mut road, false);
                }
            }
            "sweep" => {
                if arr.begin() == Tick::Sweep {
                    sweep(&mut arr, &mut roads, &mut settles, &mut road, false);
                }
            }
            "soon" => arr.soon(),
            "poke" => {
                if arr.begin() == Tick::Sweep {
                    sweep(&mut arr, &mut roads, &mut settles, &mut road, true);
                }
            }
            k => panic!("no step {k}"),
        }
        let got = json!({ "op": s["op"], "timer": arr.timer, "road": road });
        assert!(same(&got, s), "step {i}\n  js:   {s}\n  rust: {got}");
    }
}

#[test]
fn read_key_and_query_edges_match_js() {
    // `[undefined].join` is empty, and JS `\s` does not take U+0085
    assert!(b::read_key("a|c", "crafted", &json!({})).starts_with("a|c|crafted||"));
    assert!(b::read_key("a|c", "crafted", &json!({ "region": null })).starts_with("a|c|crafted||"));
    assert_eq!(dfo_economy::market::market_query_of(Some("\u{85}sword ")), "\u{85}sword");
}
