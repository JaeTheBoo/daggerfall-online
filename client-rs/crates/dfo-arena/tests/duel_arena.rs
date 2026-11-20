//! Replays `conformance/arena-duel.fixture.mjs`'s other files: the duelling record, both receipts, the arena law, the
//! arena's words both ways, the hour's exhibition, the claims carrier's verdicts, the hall and the bout mirror, and
//! the challenge strip's line.
#[path = "duel_util.rs"]
mod util;

use dfo_arena::duel::arena_brain::arena_bout_seed;
use dfo_arena::duel::arena_claims::*;
use dfo_arena::duel::arena_exhibition::*;
use dfo_arena::duel::arena_law::*;
use dfo_arena::duel::arena_link::*;
use dfo_arena::duel::arena_receipt::read_arena_receipt;
use dfo_arena::duel::prompt::duel_prompt_sub;
use dfo_arena::duel::receipt::read_duel_receipt;
use dfo_arena::duel::record::*;
use serde_json::{json, Value};
use util::{denorm, fx, load, norm, num, opt, ser};

fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}

#[test]
fn record() {
    let f = load("record");
    for k in f["kd"].as_array().unwrap() {
        assert_eq!(fx(duel_kd(num(&k[0]), num(&k[1]))), k[2], "{k}");
    }
    for t in f["text"].as_array().unwrap() {
        assert_eq!(json!(duel_record_text(&t[0])), t[1], "{t}");
    }
    for u in f["unc"].as_array().unwrap() {
        assert_eq!(json!(duel_uncounted_text(u[0].as_str())), u[1], "{u}");
    }
    for p in f["parsed"].as_array().unwrap() {
        assert_eq!(opt(duel_record_of_answer(&p[0])), p[1], "{p}");
    }
}

/// The fixture's claims, kept to the fields the Rust claims carry.
fn known(v: &Value, keys: &[&str]) -> Value {
    match v {
        Value::Object(o) => Value::Object(
            o.iter().filter(|(k, _)| keys.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect(),
        ),
        v => v.clone(),
    }
}

#[test]
fn receipts() {
    let f = load("receipts");
    let duel = f["duel"].as_array().unwrap();
    assert!(duel.iter().filter(|x| !x[1].is_null()).count() >= 10);
    for r in duel {
        let want = known(&r[1], &["f", "w", "n", "i", "e", "signed"]);
        assert_eq!(opt(read_duel_receipt(s(&r[0]))), want, "{}", r[0]);
    }
    let arena = f["arena"].as_array().unwrap();
    assert!(arena.iter().filter(|x| !x[1].is_null()).count() >= 10);
    for r in arena {
        let want = known(&r[1], &["a", "j", "s", "q", "u", "z", "f", "r", "h", "i", "e", "signed"]);
        assert_eq!(opt(read_arena_receipt(s(&r[0]))), want, "{}", r[0]);
    }
}

#[test]
fn arena_law() {
    let f = load("arena-law");
    for r in f["rooms"].as_array().unwrap() {
        let k = r["k"].as_str().unwrap_or("");
        assert_eq!(is_arena_hall(k), r["hall"], "{k}");
        assert_eq!(is_arena_bout_room(k), r["bout"], "{k}");
        assert_eq!(is_arena_exhibition_room(k), r["ex"], "{k}");
        assert_eq!(json!(arena_exhibition_hour_of(k)), r["exHour"], "{k}");
        assert_eq!(is_arena_private_room(k), r["priv"], "{k}");
        assert_eq!(json!(arena_private_code_of(k)), r["code"], "{k}");
        assert_eq!(is_arena_floor_room(k), r["floor"], "{k}");
        assert_eq!(is_arena_room(k), r["any"], "{k}");
        assert_eq!(json!(arena_bout_id_of(k)), r["id"], "{k}");
    }
    for x in f["floorOf"].as_array().unwrap() {
        assert_eq!(json!(arena_floor_room_of(x[0].as_str().unwrap_or("null"))), x[1], "{x}");
    }
    for x in f["exRoom"].as_array().unwrap() {
        assert_eq!(arena_exhibition_room(num(&x[0])), x[1], "{x}");
    }
    for x in f["typed"].as_array().unwrap() {
        assert_eq!(private_code_typed(s(&x[0])), x[1], "{x}");
    }
    for c in f["codes"].as_array().unwrap() {
        let mut calls = c["calls"].as_array().unwrap().iter();
        let code = arena_private_code(|n| {
            let b: Vec<u8> =
                calls.next().unwrap().as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect();
            assert_eq!(b.len(), n);
            b
        });
        assert_eq!(code, c["code"]);
        assert!(calls.next().is_none());
    }
    for x in f["season"].as_array().unwrap() {
        let t = num(&x[0]);
        assert_eq!(fx(arena_season_of(t)), x[1], "{x}");
        assert_eq!(fx(arena_week_of(t)), x[2], "{x}");
        assert_eq!(fx(arena_season_day(t)), x[3], "{x}");
    }
    for x in f["ends"].as_array().unwrap() {
        assert_eq!(fx(arena_season_ends_s(num(&x[0]))), x[1], "{x}");
    }
    for x in f["bands"].as_array().unwrap() {
        assert_eq!(fx(match_band(num(&x[0]))), x[1], "{x}");
    }
    for q in f["queues"].as_array().unwrap() {
        let queue: Vec<QueueEntry> = serde_json::from_value(q["q"].clone()).unwrap();
        let apart: Vec<String> = serde_json::from_value(q["apart"].clone()).unwrap();
        let far = |a: &str, b: &str| apart.contains(&format!("{a}|{b}")) || apart.contains(&format!("{b}|{a}"));
        let pairs: Vec<[&str; 2]> = pair_queue(&queue, num(&q["now"]), far)
            .into_iter()
            .map(|(a, b)| [queue[a].sub.as_str(), queue[b].sub.as_str()])
            .collect();
        assert_eq!(json!(pairs), q["pairs"], "{q}");
    }
    for b in f["banners"].as_array().unwrap() {
        assert_eq!(json!(banner_claim(Some(&b[0]))), b[1], "{b}");
    }
    for x in f["foes"].as_array().unwrap() {
        let got = arena_foe_stats(x["m"].as_i64().unwrap(), x["lv"].as_i64(), x["elite"].as_bool().unwrap());
        assert_eq!(ser(&got), x["out"], "{x}");
    }
    for x in f["bouts"].as_array().unwrap() {
        assert_eq!(opt(arena_ladder_bout(x["t"].as_i64().unwrap(), x["b"].as_i64().unwrap())), x["out"], "{x}");
    }
    for x in f["ladders"].as_array().unwrap() {
        let won: Vec<(f64, f64)> = x["won"].as_array().unwrap().iter().map(|w| (num(&w[0]), num(&w[1]))).collect();
        assert_eq!(ser(&arena_ladder_of(&won, &x["rec"])), x["out"], "{x}");
    }
    for x in f["vitality"].as_array().unwrap() {
        let cl = x[0].as_f64();
        let got = ladder_vitality(cl, num(&x[1]), x[2].as_i64().unwrap());
        assert_eq!(fx(got), x[3], "{x}");
    }
    for x in f["vat"].as_array().unwrap() {
        assert_eq!(fx(ladder_vitality_at(num(&x[0]))), x[1], "{x}");
    }
    for x in f["caps"].as_array().unwrap() {
        let w = x["w"].as_i64().unwrap_or(-1);
        let m = if x["m"].is_null() { 0.0 } else { num(&x["m"]) };
        let got = arena_blow_cap(x["r"].as_i64().unwrap(), w, m, &x["wa"]);
        assert_eq!(json!(got), x["cap"], "{x}");
    }
}

#[test]
fn arena_words() {
    let f = load("arena-words");
    for x in f["ins"].as_array().unwrap() {
        assert_eq!(opt(valid_arena_in(&denorm(&x[0]))), x[1], "{}", x[0]);
    }
    let outs = f["outs"].as_array().unwrap();
    assert!(outs.iter().filter(|x| !x[1].is_null()).count() > 150);
    for x in outs {
        assert_eq!(opt(valid_arena_out(&denorm(&x[0]))), x[1], "{}", x[0]);
    }
    let table = f["noText"].as_object().unwrap();
    assert_eq!(table.len(), ARENA_NO_KEYS.len());
    for k in ARENA_NO_KEYS {
        assert_eq!(json!(arena_no_text(k)), table[k], "{k}");
    }
    assert_eq!(arena_no_text("zz"), None);
}

#[test]
fn exhibition() {
    let f = load("exhibition");
    for x in f["ex"].as_array().unwrap() {
        let m = num(&x[0]);
        assert_eq!(opt(exhibition_for(m)), x[1], "{x}");
        assert_eq!(fx(hour_index_of(m)), x[2], "{x}");
    }
    for x in f["hashes"].as_array().unwrap() {
        let salt = if x[1].is_null() { 0.0 } else { num(&x[1]) };
        assert_eq!(json!(arena_hash(num(&x[0]), salt)), x[2], "{x}");
    }
    for x in f["ids"].as_array().unwrap() {
        assert_eq!(exhibition_bout_id(num(&x[0])), x[1], "{x}");
    }
    for x in f["seeds"].as_array().unwrap() {
        assert_eq!(json!(arena_bout_seed(s(&x[0]))), x[1], "{x}");
    }
    assert_eq!(json!(EXHIBITION_KEPT_HOURS), f["kept"]);
}

#[test]
fn claims() {
    let f = load("claims");
    for x in f["verdict"].as_array().unwrap() {
        assert_eq!(arena_claim_verdict(&x[0]), x[1], "{x}");
    }
    for x in f["mine"].as_array().unwrap() {
        let c: Option<dfo_arena::duel::arena_receipt::ArenaReceiptClaims> = x[0].as_object().map(|o| {
            let a = o.get("a").and_then(Value::as_str).unwrap_or("").to_string();
            let f = o
                .get("f")
                .and_then(Value::as_array)
                .filter(|f| f.len() == 2)
                .map(|f| [s(&f[0]).to_string(), s(&f[1]).to_string()]);
            dfo_arena::duel::arena_receipt::ArenaReceiptClaims {
                a,
                j: String::new(),
                s: o.get("s").and_then(Value::as_str).map(str::to_string),
                q: None,
                u: None,
                z: None,
                f,
                r: 0,
                h: String::new(),
                i: 0,
                e: 0,
                signed: true,
            }
        });
        if x[0].get("f").is_some_and(|f| !f.is_array()) {
            continue; // a string `f` is no receipt's (the JS's includes() on a string)
        }
        assert_eq!(arena_receipt_is_mine(c.as_ref(), x[1].as_str()), x[2], "{x}");
    }
    for x in f["kept"].as_array().unwrap() {
        assert_eq!(json!(arena_kept_receipt(&x[0])), x[1], "{x}");
    }
    for x in f["entry"].as_array().unwrap() {
        assert_eq!(ser(&arena_kept_entry("a1.x.y", x[0].as_str(), x[1].as_str())), x[2], "{x}");
    }
    assert_eq!(json!(ARENA_CLAIM_MENDABLE), f["mendable"]);
}

fn names(i: i64, mob: i64) -> Option<FighterIdentity> {
    (i % 2 == 0).then(|| FighterIdentity {
        name: Some(format!("AI{i}-{mob}")),
        home: Some("Sentinel".into()),
        epithet: (i == 2).then(|| "the Grim".to_string()),
    })
}

fn out_of(v: &Value) -> ArenaOut {
    valid_arena_out(&denorm(v)).unwrap()
}

#[test]
fn link() {
    let f = load("link");
    let mut hall = Hall::default();
    for x in f["halls"].as_array().unwrap() {
        let w = (!x["w"].is_null()).then(|| out_of(&x["w"]));
        hall = fold_hall(&hall, w.as_ref(), num(&x["now"]), num(&x["off"]));
        assert_eq!(ser(&hall), x["s"], "{x}");
    }
    let mut prev: Option<Mirror> = None;
    for x in f["mirrors"].as_array().unwrap() {
        let ArenaOut::St(st) = out_of(&x["st"]) else { panic!("st") };
        let now = num(&x["now"]);
        let p = if x["usePrev"].as_bool().unwrap() { prev.take() } else { None };
        let mut m = mirror_of(&st, now, p, num(&x["off"]), names).unwrap();
        assert_eq!(ser(&m), x["before"], "before {}", x["st"]);
        let ArenaOut::Ev { e } = valid_arena_out(&json!({ "k": "ev", "e": denorm(&x["evs"]) })).unwrap() else {
            panic!("ev")
        };
        let mut clock = (!x["clock0"].is_null()).then(|| num(&x["clock0"]));
        let heard = mirror_events(Some(&mut m), &e, now + 50.0, &mut clock);
        assert_eq!(ser(&heard), x["heard"]);
        assert_eq!(fx(clock.unwrap()), x["clock"]);
        let h = vec![(st.f[0].0.clone(), 1, 400), ("p1".to_string(), 2, 300), ("zz".to_string(), 1, 1)];
        assert_eq!(json!(mirror_health(Some(&mut m), &h)), x["mine"]);
        assert_eq!(ser(&m), x["after"], "after {}", x["st"]);
        prev = Some(m);
    }
    assert!(f["threw"].as_bool().unwrap());
    let st = json!({ "k": "st", "o": "0123456789abcdef", "kind": "pvp", "ph": "wait", "pa": 1, "lim": 1,
        "f": [["p0", "A", 0, 1, 1, "", 0, -1, 0, "", ""]], "me": "" });
    let ArenaOut::St(st) = valid_arena_out(&st).unwrap() else { panic!("st") };
    assert!(mirror_of(&st, 0.0, None, 0.0, names).is_none());
    for x in f["walks"].as_array().unwrap() {
        let mv = &x["mv"];
        let walk = Walk {
            i: "a0".into(),
            x: num(&mv["x"]),
            z: num(&mv["z"]),
            tx: num(&mv["tx"]),
            tz: num(&mv["tz"]),
            v: num(&mv["v"]),
            at: num(&mv["at"]),
        };
        let (now, off) = (num(&x["now"]), num(&x["off"]));
        let at = walk_at(&walk, now, off);
        assert_eq!(json!([fx(at[0]), fx(at[1])]), x["at"], "{x}");
        assert_eq!(walk_done(&walk, now, off), x["done"], "{x}");
    }
    let (mut checked, mut passed) = (0, 0);
    for x in f["verdicts"].as_array().unwrap() {
        let w = if x[0].is_null() { None } else { valid_arena_out(&denorm(&x[0])) };
        assert_eq!(w.is_some(), x[2] == json!(true), "the validator parts from the JS on {x}");
        if w.is_none() && !x[0].is_null() {
            continue; // a partial word the validator never lets through: its verdict has no typed form
        }
        assert_eq!(opt(verdict_of_word(w.as_ref())), norm(x[1].clone()), "{x}");
        checked += 1;
        passed += usize::from(x[2] == json!(true) || x[0].is_null());
    }
    assert_eq!(checked, passed);
    assert!(checked >= 5, "{checked}");
}

#[test]
fn prompt() {
    let f = load("prompt");
    for x in f["sub"].as_array().unwrap() {
        assert_eq!(duel_prompt_sub(num(&x[0])), x[1], "{x}");
    }
    assert_eq!(json!(dfo_arena::duel::session::DUEL_ASK_TTL_MS as i64), f["ttl"]);
}
