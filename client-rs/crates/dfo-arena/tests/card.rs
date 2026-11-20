//! Replays `conformance/arena-card.fixture.mjs`: the tavern cards' client rules must answer exactly as the JS did - the
//! law's hands played step by step, the patrons' weighings bit for bit, whole offline evenings, the relay's frames folded
//! by the client, the frames' checks, the receipt's reader, the stakes' book, a card's worth, where cards come from and
//! the panel's words. Every random draw is the fixture's xorshift128, drawn here the same way.
use dfo_arena::card::{holdem, hud, js, law, patrons, receipt, remote, session, sources, stakes, worth};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/arena-card/");

fn load(name: &str) -> Value {
    let text =
        std::fs::read_to_string(format!("{DIR}{name}.json")).expect("run node conformance/arena-card.fixture.mjs");
    serde_json::from_str(&text).expect("json")
}

fn from_hex(v: &Value) -> f64 {
    f64::from_bits(u64::from_str_radix(v.as_str().expect("hex"), 16).expect("hex"))
}

/// The fixture's xorshift128 on 32-bit words.
struct Rng(u32, u32, u32, u32);
impl Rng {
    fn new(seed: u32) -> Self {
        Rng(123_456_789 ^ seed, 362_436_069, 521_288_629, 88_675_123 ^ seed.wrapping_mul(0x9e37_79b9))
    }
    fn next(&mut self) -> u32 {
        let t = self.0 ^ (self.0 << 11);
        self.0 = self.1;
        self.1 = self.2;
        self.2 = self.3;
        self.3 = (self.3 ^ (self.3 >> 19)) ^ (t ^ (t >> 8));
        self.3
    }
}
fn rng(seed: u64) -> impl FnMut() -> u32 {
    let mut r = Rng::new(seed as u32);
    move || r.next()
}
fn unit_rng(seed: u64) -> impl FnMut() -> f64 {
    let mut r = Rng::new(seed as u32);
    move || f64::from(r.next()) / 4_294_967_296.0
}

/// Deep equality with numbers compared as numbers, and a missing key the same as null (JSON drops `undefined`).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            let null = Value::Null;
            x.keys().chain(y.keys()).all(|k| same(x.get(k).unwrap_or(&null), y.get(k).unwrap_or(&null)))
        }
        _ => a == b,
    }
}

#[track_caller]
fn check(what: &str, got: &Value, want: &Value) {
    assert!(same(got, want), "{what}:\n got  {got}\n want {want}");
}

fn to<T: serde::Serialize>(x: &T) -> Value {
    serde_json::to_value(x).unwrap()
}

fn n(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

// ── THE LAW ─────────────────────────────────────────────────────────────────────────────────────────────────────

fn cards(v: &Value) -> Vec<u8> {
    v.as_array().unwrap().iter().map(|c| c.as_u64().unwrap() as u8).collect()
}

fn seats_in(v: &Value) -> Vec<law::SeatIn> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| law::SeatIn { id: s["id"].as_str().unwrap().into(), stack: n(&s["stack"]) })
        .collect()
}

fn new_hand_of(v: &Value) -> Option<law::HandState> {
    let deck: Vec<i64> = v["deck"].as_array().unwrap().iter().map(|c| c.as_i64().unwrap()).collect();
    law::new_hand(&seats_in(&v["seats"]), n(&v["button"]), n(&v["sb"]), n(&v["bb"]), &deck)
}

#[test]
fn law_cards_shuffles_and_hands() {
    let f = load("law");
    for (i, t) in f["cardText"].as_array().unwrap().iter().enumerate() {
        check("cardText", &to(&law::card_text(i as i64 - 2)), t);
    }
    for p in f["parseCard"].as_array().unwrap() {
        check("parseCard", &to(&law::parse_card(p[0].as_str().unwrap())), &p[1]);
    }
    for s in f["shuffles"].as_array().unwrap() {
        let mut r = rng(s["seed"].as_u64().unwrap());
        check("shuffle", &to(&law::shuffle_deck(&mut r, None)), &s["deck"]);
    }
    let mut cats = [0; 9];
    for b in f["best"].as_array().unwrap() {
        let best = law::best_hand(&cards(&b["cards"]));
        cats[best.as_ref().unwrap().cat as usize] += 1;
        check("bestHand", &to(&best), &b["best"]);
    }
    assert!(cats.iter().all(|&c| c > 0), "every category met: {cats:?}");
    check("bestHand short", &to(&law::best_hand(&[1, 2, 3, 4])), &f["bestShort"]);
    for p in f["pots"].as_array().unwrap() {
        let totals: Vec<i64> = p["totals"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
        let folded: Vec<bool> = p["folded"].as_array().unwrap().iter().map(|x| x.as_bool().unwrap()).collect();
        check("sidePots", &to(&law::side_pots(&totals, &folded)), &p["pots"]);
    }
    for c in f["newHand"].as_array().unwrap() {
        check(&format!("newHand {}", c["in"]), &to(&new_hand_of(&c["in"])), &c["out"]);
    }
}

#[test]
fn law_hands_played_out() {
    let f = load("law");
    let (mut shown, mut split, mut uncontested) = (0, 0, 0);
    for (h, hand) in f["hands"].as_array().unwrap().iter().enumerate() {
        let mut st = new_hand_of(&hand["in"]);
        for (k, step) in hand["steps"].as_array().unwrap().iter().enumerate() {
            let at = format!("hand {h} step {k} {step}");
            let cur = st.clone().unwrap();
            match step["op"].as_str().unwrap() {
                "foldSeat" => {
                    let next = law::fold_seat(&cur, step["seat"].as_i64().unwrap() as i32);
                    assert_eq!(next.is_some(), step["ok"].as_bool().unwrap(), "{at}");
                    check(&at, &to(&next.as_ref().map(|x| x.to_act)), &step["toAct"]);
                    if next.is_some() {
                        st = next;
                    }
                }
                "timeout" => {
                    let a = law::timeout_action(&cur);
                    check(&at, &to(&a), &step["action"]);
                    let next = a.and_then(|a| law::act(&cur, cur.to_act, &a));
                    assert_eq!(next.is_some(), step["ok"].as_bool().unwrap(), "{at}");
                    if next.is_some() {
                        st = next;
                    }
                }
                _ => {
                    let seat = step["seat"].as_i64().unwrap() as i32;
                    let action: law::Action = serde_json::from_value(step["action"].clone()).unwrap();
                    if step.get("legal").is_some() {
                        check(&at, &to(&law::legal_actions(&cur, seat)), &step["legal"]);
                    }
                    let next = law::act(&cur, seat, &action);
                    assert_eq!(next.is_some(), step["ok"].as_bool().unwrap(), "{at}");
                    if step.get("legal").is_some() {
                        check(&at, &to(&next.as_ref().map(|x| x.to_act)), &step["toAct"]);
                        check(&at, &to(&next.as_ref().map(|x| x.street)), &step["street"]);
                        if next.is_some() {
                            st = next;
                        }
                    }
                }
            }
        }
        check(&format!("hand {h} final"), &to(&st), &hand["final"]);
        if let Some(st) = st.as_ref() {
            let n = st.seats.len() as i32;
            for (i, seat) in [-1, h as i32 % n].into_iter().enumerate() {
                check(&format!("hand {h} view {seat}"), &to(&law::view_for(st, seat)), &hand["views"][i]);
            }
            check(&format!("hand {h} timeout"), &to(&law::timeout_action(st)), &hand["timeout"]);
            if let Some(r) = st.result.as_ref() {
                if r.shown {
                    shown += 1;
                } else {
                    uncontested += 1;
                }
                if r.pots.iter().any(|p| p.winners.len() > 1) || r.pots.len() > 1 {
                    split += 1;
                }
            }
        }
    }
    assert!(shown > 0 && uncontested > 0 && split > 0, "{shown} {uncontested} {split}");
}

// ── THE PATRONS ─────────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn patrons_weigh_as_the_js() {
    let f = load("patrons");
    let mut k = 0;
    for a in 0..52u8 {
        for b in a + 1..52 {
            assert_eq!(patrons::chen_score([a, b]), n(&f["chen"][k]), "chen {a} {b}");
            k += 1;
        }
    }
    for e in f["equity"].as_array().unwrap() {
        let mut r = rng(e["seed"].as_u64().unwrap());
        let got = patrons::equity(
            &cards(&e["hole"]),
            &cards(&e["board"]),
            e["opp"].as_u64().unwrap() as usize,
            &mut r,
            30,
            &cards(&e["dead"]),
        );
        assert_eq!(got.to_bits(), from_hex(&e["e"]).to_bits(), "equity {e}");
        assert_eq!(f64::from(r()), n(&e["next"]), "equity draws {e}");
    }
    assert!(f["decisions"].as_array().unwrap().len() > 60);
    for d in f["decisions"].as_array().unwrap() {
        let view: law::HandView = serde_json::from_value(d["view"].clone()).unwrap();
        let legal: law::Legal = serde_json::from_value(d["legal"].clone()).unwrap();
        let temper = patrons::temper_of(d["temper"].as_str().unwrap()).unwrap();
        let mut r = rng(d["seed"].as_u64().unwrap());
        let got = patrons::patron_decision(&view, d["seat"].as_u64().unwrap() as usize, &legal, &temper, &mut r, 40);
        check(&format!("decision {}", d["seed"]), &to(&got), &d["d"]);
        assert_eq!(f64::from(r()), n(&d["next"]), "decision draws {}", d["seed"]);
    }
}

// ── THE EVENING ─────────────────────────────────────────────────────────────────────────────────────────────────

fn book_of(v: &Value) -> session::RegularsBook {
    v.as_object().unwrap().iter().map(|(k, e)| (k.clone(), serde_json::from_value(e.clone()).unwrap())).collect()
}

fn book_value(b: &session::RegularsBook) -> Value {
    Value::Object(b.iter().map(|(k, e)| (k.clone(), to(e))).collect())
}

#[test]
fn session_rules() {
    let f = load("session");
    for s in f["stakesFor"].as_array().unwrap() {
        let q = match &s[0] {
            Value::String(t) if t == "NaN" => f64::NAN,
            other => js::to_number(Some(other)),
        };
        check(&format!("stakesFor {}", s[0]), &to(&session::stakes_for(q)), &s[1]);
    }
    for b in f["buyInRange"].as_array().unwrap() {
        check("buyInRange", &to(&session::buy_in_range(n(&b[0]), b[1].as_i64().unwrap())), &b[2]);
    }
    for s in f["settleMs"].as_array().unwrap() {
        assert_eq!(session::settle_ms(n(&s[0]), s[1].as_bool().unwrap()), n(&s[2]), "settleMs {s}");
    }
    for s in f["seatPatrons"].as_array().unwrap() {
        let mut r = rng(s["seed"].as_u64().unwrap());
        let got = session::seat_patrons(
            &strings(&s["names"]),
            s["bb"].as_i64().unwrap(),
            &mut r,
            s["seats"].as_u64().unwrap() as usize,
        );
        check("seatPatrons", &to(&got), &s["out"]);
    }
    for s in f["regularsFor"].as_array().unwrap() {
        let mut r = rng(s["seed"].as_u64().unwrap());
        let got = session::regulars_for(
            &book_of(&s["book"]),
            s["key"].as_str().unwrap(),
            s["day"].as_i64().unwrap(),
            &strings(&s["names"]),
            s["bb"].as_i64().unwrap(),
            &mut r,
            6,
        );
        check(&format!("regularsFor {}", s["key"]), &to(&got), &s["out"]);
    }
    let names: Vec<String> = ["Ana", "Bo", "Cy"].map(String::from).to_vec();
    let seat = |name: &str, stack: i64, temper: Option<&str>, kind: &str| session::TableSeat {
        id: String::new(),
        name: name.into(),
        stack,
        kind: kind.into(),
        temper: temper.map(String::from),
        gone: false,
    };
    let after = [
        seat("You", 90, None, "player"),
        seat("Ana", 0, Some("tight"), "patron"),
        seat("Cy", 77, Some("bluffer"), "patron"),
    ];
    let mut book = session::RegularsBook::new();
    for s in f["regularsAfter"].as_array().unwrap() {
        let seats = if s["empty"].as_bool().unwrap() { &[][..] } else { &after[..] };
        book = session::regulars_after(
            &book,
            s["key"].as_str().unwrap(),
            s["day"].as_i64().unwrap(),
            &names,
            s["bb"].as_i64().unwrap(),
            seats,
        );
        let got: Vec<Value> = book.iter().map(|(k, e)| json!([k, to(e)])).collect();
        check(&format!("regularsAfter {}", s["key"]), &Value::Array(got), &s["entries"]);
    }
    for s in f["restore"].as_array().unwrap() {
        check(&format!("restore {}", s["raw"]), &book_value(&session::regulars_book_restore(&s["raw"])), &s["out"]);
    }
}

#[test]
fn session_evenings() {
    let f = load("session");
    let mut showdowns = 0;
    let mut huds = 0;
    for ev in f["evenings"].as_array().unwrap() {
        let seed = ev["seed"].as_u64().unwrap();
        let stakes: session::Stakes = serde_json::from_value(ev["stakes"].clone()).unwrap();
        let patrons: Vec<session::Patron> = serde_json::from_value(ev["patrons"].clone()).unwrap();
        let mut p = rng(seed + 50000);
        let player = session::PlayerIn { id: "me".into(), name: "You".into(), stack: ev["buy"].as_i64().unwrap() };
        // the patrons were seated off the table's own source: draw past them
        let mut r = Rng::new(seed as u32);
        for _ in 0..patrons.len() * 2 {
            r.next();
        }
        let mut s = session::CardTableSession::new(player, &patrons, stakes, move || r.next(), 0.0);
        let mut now = 0.0;
        for (i, step) in ev["steps"].as_array().unwrap().iter().enumerate() {
            let at = format!("evening {seed} step {i}");
            now += 200.0 + f64::from(p() % 2400);
            assert_eq!(now, n(&step["now"]), "{at}");
            s.tick(now);
            let legal = s.legal();
            check(&at, &to(&legal), &step["legal"]);
            let mut action = None;
            if let Some(l) = legal.as_ref() {
                if p().is_multiple_of(2) {
                    let y = p() % 6;
                    let a = if y == 0 {
                        law::Action::of("fold")
                    } else if y < 3 && l.raise.is_some() {
                        let r = l.raise.unwrap();
                        law::Action::raise((r.min + i64::from(p()) % (r.max - r.min + 1)) as f64)
                    } else if l.check {
                        law::Action::of("check")
                    } else {
                        law::Action::of("call")
                    };
                    let ok = s.player_act(&a, now);
                    assert_eq!(Some(ok), step["ok"].as_bool(), "{at}");
                    action = Some(a);
                }
            }
            check(&at, &to(&action), &step["action"]);
            let left = p().is_multiple_of(300).then(|| s.leave(now));
            check(&at, &to(&left), &step["left"]);
            let events = s.drain();
            showdowns += events.iter().filter(|e| matches!(e, session::SessionEvent::Showdown(_))).count();
            check(&format!("{at} events"), &to(&events), &step["events"]);
            if let Some(v) = step.get("view") {
                check(&format!("{at} view"), &to(&s.view()), v);
            }
            if let Some(h) = step.get("hud") {
                check_hud(&format!("{at} hud"), h, Some(to(&s.view())), to(&s.legal()));
                huds += 1;
            }
        }
        check("evening view", &to(&s.view()), &ev["view"]);
        check("evening legal", &to(&s.legal()), &ev["legalAtEnd"]);
        check("evening live", &to(&s.live_seats()), &ev["liveSeats"]);
    }
    assert!(showdowns > 20, "{showdowns}");
    assert!(huds > 100, "{huds}");
}

/// The panel's model for a step's view and legal, with the flags the fixture wrote beside it.
#[track_caller]
fn check_hud(at: &str, h: &Value, view: Option<Value>, legal: Value) {
    let mut p: hud::HudIn = serde_json::from_value(h["params"].clone()).unwrap();
    p.view = view.filter(|v| !v.is_null());
    p.legal = Some(legal).filter(|l| !l.is_null());
    check(at, &to(&hud::card_hud_model(&p)), &h["model"]);
}

// ── THE RELAY'S TABLE ───────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn remote_table_folds_relay_frames() {
    let f = load("remote");
    check("SIT_REFUSALS", &to(&remote::SIT_REFUSALS), &f["sitRefusals"]);
    for run in f["runs"].as_array().unwrap() {
        let me = run["me"].as_str().unwrap();
        let mut c = remote::RemoteCardTable::new(Some(me.into()), run["chair"].as_i64().unwrap());
        let frames = run["frames"].as_array().unwrap();
        for (i, (frame, want)) in frames.iter().zip(run["steps"].as_array().unwrap()).enumerate() {
            let at = format!("run {} frame {i} {frame}", run["chair"]);
            c.ingest(frame);
            assert_eq!(c.chair, want["chair"].as_i64().unwrap(), "{at}");
            assert_eq!(c.confirmed, want["confirmed"].as_bool().unwrap(), "{at}");
            check(&at, &to(&c.lost), &want["lost"]);
            check(&at, &to(&c.error), &want["error"]);
            assert_eq!(c.need_look, want["needLook"].as_bool().unwrap(), "{at}");
            check(&at, &to(&c.n), &want["n"]);
            assert_eq!(f64::from(c.said), n(&want["said"]), "{at}");
            match (c.seen_hand, want.get("seenHand")) {
                (None, None) => {}
                (Some(x), Some(Value::Null)) => assert!(x.is_nan(), "{at}"),
                (Some(x), Some(w)) => assert_eq!(x, n(w), "{at}"),
                (got, w) => panic!("{at}: seenHand {got:?} {w:?}"),
            }
            assert_eq!(c.seated() as f64, n(&want["seated"]), "{at}");
            check(&format!("{at} legal"), &to(&c.legal()), &want["legal"]);
            if let Some(v) = want.get("view") {
                check(&format!("{at} view"), &to(&c.view()), v);
            }
            let holes = [c.hole_of(c.chair, 0), c.hole_of(c.chair, 1), c.hole_of(c.chair, 2), c.hole_of(0, 0)];
            check(&at, &to(&holes), &want["holes"]);
            assert_eq!(c.clock_left(n(&frame["at"]) + 1000.0), n(&want["clock"]), "{at}");
            check(&format!("{at} events"), &Value::Array(c.drain()), &want["events"]);
            if let Some(h) = want.get("hud") {
                check_hud(&format!("{at} hud"), h, c.view(), to(&c.legal()));
            }
        }
    }
}

#[test]
fn holdem_words_checked() {
    let f = load("holdem");
    for m in f["ins"].as_array().unwrap() {
        check(&format!("validHoldemIn {}", m[0]), &to(&holdem::valid_holdem_in(&m[0])), &m[1]);
    }
    for m in f["outs"].as_array().unwrap() {
        assert_eq!(holdem::valid_holdem_out(&m[0]), m[1].as_bool().unwrap(), "validHoldemOut {}", m[0]);
    }
    let c = &f["consts"];
    assert_eq!(holdem::HOLDEM_CLOCK_MS, n(&c["clock"]));
    assert_eq!(holdem::HOLDEM_GAP_MS, n(&c["gap"]));
    assert_eq!(holdem::HOLDEM_FIRST_MS, n(&c["first"]));
    assert_eq!(holdem::HOLDEM_RUNOUT_MS, n(&c["runout"]));
    assert_eq!(holdem::HOLDEM_CHIPS_BB as f64, n(&c["chips"]));
    check("bbs", &to(&holdem::HOLDEM_BBS), &c["bbs"]);
    assert_eq!(holdem::HOLDEM_GOLD_TABLE as f64, n(&c["gold"]));
    assert!(holdem::holdem_gold_table(1) && !holdem::holdem_gold_table(0));
}

#[test]
fn receipt_read() {
    let f = load("receipt");
    for c in f["valid"].as_array().unwrap() {
        assert_eq!(receipt::card_receipt_valid(&c[0]), c[1].as_bool().unwrap(), "valid {}", c[0]);
    }
    for r in f["read"].as_array().unwrap() {
        check(&format!("read {}", r[0]), &to(&receipt::read_card_receipt(&r[0])), &r[1]);
    }
}

// ── THE STAKES' BOOK ────────────────────────────────────────────────────────────────────────────────────────────

fn b64url(bytes: &[u8]) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let v = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for k in 0..=chunk.len() {
            out.push(A[((v >> (18 - 6 * k)) & 63) as usize] as char);
        }
    }
    out
}

#[test]
fn stakes_book() {
    let f = load("stakes");
    for r in f["refused"].as_array().unwrap() {
        assert_eq!(stakes::card_stake_refused(r[0].as_str()), r[1].as_bool().unwrap(), "{r}");
    }
    for r in f["neverAsked"].as_array().unwrap() {
        assert_eq!(stakes::stake_never_asked(&r[0]), r[1].as_bool().unwrap(), "{r}");
    }
    for r in f["rids"].as_array().unwrap() {
        let mut u = unit_rng(r[0].as_u64().unwrap());
        assert_eq!(stakes::mint_card_rid(&mut u), r[1].as_str().unwrap());
    }
    for r in f["banked"].as_array().unwrap() {
        assert_eq!(stakes::card_banked_text(r[0].as_i64().unwrap()), r[1].as_str().unwrap());
    }
    let c = &f["consts"];
    assert_eq!(stakes::CARD_KEPT_MAX as f64, n(&c["kept"]));
    assert_eq!(stakes::CARD_STAKE_KEEP_MS, n(&c["keepMs"]));
    assert_eq!(stakes::CARD_VOID_AFTER_MS, n(&c["voidAfter"]));
    let start = &f["book"]["start"];
    let mut book = stakes::CardStakesBook::new(start["stakes"].as_array().unwrap().clone(), Vec::new());
    let mut clock = n(&start["now"]);
    let mut who = "hero";
    let mint = |j: &str, r: i64, w: &str| {
        let body = format!(r#"{{"s":"acct_1234","j":"{j}","r":{r},"w":"{w}","i":1,"e":2}}"#);
        Value::from(format!("c1.{}.", b64url(body.as_bytes())))
    };
    for op in f["book"]["ops"].as_array().unwrap() {
        let name = op["op"].as_str().unwrap();
        let v: Value = match name {
            "start" => Value::Null,
            "prune" => {
                book.prune(clock);
                Value::Null
            }
            "owed" | "owedOther" => Value::Array(book.owed(Some(who))),
            "elsewhere" => Value::Array(book.elsewhere("r1", Some(who))),
            "elsewhereOther" => Value::Array(book.elsewhere("r3", Some(who))),
            "voidable" | "voidable2" => Value::Array(book.voidable("r2", clock)),
            "voidable3" => {
                clock += 61_000.0;
                Value::Array(book.voidable("r2", clock))
            }
            "voiding" => {
                book.voiding("stake00000000000003", clock);
                Value::Null
            }
            "seated" => {
                book.seated("stake00000000000004");
                Value::Null
            }
            "receive1" | "receive2" => to(&book.receive(&mint("stake00000000000004", 300, "stood"), 7.0)),
            "receive3" => to(&book.receive(&mint("zzzzzzzzzzzzzzzz", 0, "broke"), 7.0)),
            "receive4" => to(&book.receive(&Value::from("garbage"), 7.0)),
            "receiveMany" => {
                for i in 0..70 {
                    book.receive(&mint(&format!("rcpt{i:012}"), i, "stood"), 7.0);
                }
                who = "other";
                Value::Null
            }
            other => panic!("op {other}"),
        };
        check(name, &v, &op["v"]);
        if let Some(k) = op.get("kept") {
            check(&format!("{name} kept"), &book.kept(), k);
        }
    }
}

// ── A CARD'S WORTH ──────────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn worth_and_customs() {
    let f = load("worth");
    let tiers: Vec<Value> = worth::CARD_TIERS.iter().map(|(id, t)| json!([id, t])).collect();
    check("catalog tiers", &Value::Array(tiers), &f["tiers"]);
    check("starter deck", &to(&worth::STARTER_DECK), &f["starter"]);
    for w in f["worth"].as_array().unwrap() {
        assert_eq!(worth::card_worth(w[0].as_str()), n(&w[1]), "{w}");
    }
    for r in f["records"].as_array().unwrap() {
        assert_eq!(worth::is_card_record(&r[0]), r[1].as_bool().unwrap(), "{r}");
        assert_eq!(worth::is_pack_record(&r[0]), r[2].as_bool().unwrap(), "{r}");
        assert_eq!(worth::card_record_worth(&r[0]), n(&r[3]), "{r}");
    }
    for s in f["snaps"].as_array().unwrap() {
        let lists: Vec<Vec<Value>> =
            s["lists"].as_array().unwrap().iter().map(|l| l.as_array().unwrap().clone()).collect();
        assert_eq!(worth::card_worth_of(&lists, &s["snap"]), n(&s["worth"]), "{s}");
        assert_eq!(worth::card_packs_of(&lists, &s["snap"]), n(&s["packs"]), "{s}");
        let decor: Vec<Value> = worth::decor_own_of(&s["snap"]).into_iter().map(|d| json!([d.id, d.rec])).collect();
        check("decor", &Value::Array(decor), &s["decor"]);
        let counts: Vec<Value> = worth::card_counts_of(&lists).into_iter().map(|(id, k)| json!([id, k])).collect();
        check("counts", &Value::Array(counts), &s["counts"]);
        let decks: [Vec<String>; 5] = [
            vec!["rat".into(), "rat".into()],
            vec!["rat".into(); 5],
            worth::STARTER_DECK.map(String::from).to_vec(),
            vec!["giant-bat".into()],
            vec![],
        ];
        for (d, want) in decks.iter().zip(s["short"].as_array().unwrap()) {
            check("deckShortOf", &to(&worth::deck_short_of(&lists, d)), want);
        }
    }
    assert_eq!(worth::starter_deck_worth(), n(&f["starterWorth"]));
    for a in f["allowance"].as_array().unwrap() {
        let l = if a[0] == "NaN" { f64::NAN } else { n(&a[0]) };
        assert_eq!(worth::customs_card_allowance(l), n(&a[1]), "{a}");
    }
}

// ── WHERE CARDS COME FROM ───────────────────────────────────────────────────────────────────────────────────────

#[test]
fn card_sources() {
    let f = load("sources");
    let foe: serde_json::Map<String, Value> =
        sources::FOE_CARDS.iter().map(|(k, v)| (k.to_string(), Value::from(*v))).collect();
    check("FOE_CARDS", &Value::Object(foe), &f["foeCards"]);
    for t in ["common", "magic", "rare", "legendary", "aetheric", "artifact"] {
        check(t, &to(&sources::pack_pool(t)), &f["packPool"][t]);
    }
    let guild: serde_json::Map<String, Value> =
        sources::GUILD_CARDS.iter().map(|(k, v)| (k.to_string(), to(&v.to_vec()))).collect();
    check("GUILD_CARDS", &Value::Object(guild), &f["guildCards"]);
    for e in f["foe"].as_array().unwrap() {
        let mut r = unit_rng(e["seed"].as_u64().unwrap());
        check(&format!("foe {e}"), &to(&sources::foe_card_roll(&e["entity"], &mut r)), &e["out"]);
        assert_eq!(r().to_bits(), from_hex(&e["next"]).to_bits(), "foe draws {e}");
    }
    let dict: BTreeMap<i64, i64> = [(500, 26), (501, 999)].into_iter().collect();
    for x in f["faction"].as_array().unwrap() {
        let id = x[0].as_i64().unwrap();
        check("faction", &to(&sources::guild_name_of_faction(id, None)), &x[1]);
        check("faction dict", &to(&sources::guild_name_of_faction(id, Some(&dict))), &x[2]);
    }
    for (i, g) in f["guild"].as_array().unwrap().iter().enumerate() {
        let mut r = unit_rng(g["seed"].as_u64().unwrap());
        let d = if i % 2 == 1 { Some(&dict) } else { None };
        let got = sources::guild_card_roll(g["f"].as_i64().unwrap(), n(&g["rank"]), &mut r, d);
        check(&format!("guild {g}"), &to(&got), &g["out"]);
        assert_eq!(r().to_bits(), from_hex(&g["next"]).to_bits(), "guild draws {g}");
    }
    for p in f["packs"].as_array().unwrap() {
        let mut r = unit_rng(p["seed"].as_u64().unwrap());
        check("pack", &to(&sources::roll_pack_cards(&mut r)), &p["out"]);
    }
    for row in f["packEdge"][0].as_array().unwrap() {
        let x = from_hex(&row[0]);
        check(&format!("pack edge {x}"), &to(&sources::roll_pack_cards(&mut || x)), &row[1]);
    }
}

// ── THE PANEL'S WORDS ───────────────────────────────────────────────────────────────────────────────────────────

#[test]
fn panel_words() {
    let f = load("hud");
    for b in f["buyInPicks"].as_array().unwrap() {
        let bi: Option<session::BuyIn> = serde_json::from_value(b[0].clone()).unwrap();
        let got: Vec<Value> =
            hud::buy_in_picks(bi).into_iter().map(|p| json!({"label": p.label, "value": p.value})).collect();
        check("buyInPicks", &Value::Array(got), &b[1]);
    }
    for r in f["raisePicks"].as_array().unwrap() {
        let raise: law::RaiseRange = serde_json::from_value(r[0].clone()).unwrap();
        let got: Vec<Value> = hud::raise_picks(raise, n(&r[1]), n(&r[2]), n(&r[3]), n(&r[4]))
            .into_iter()
            .map(|(label, to)| json!({"label": label, "to": to}))
            .collect();
        check(&format!("raisePicks {r}"), &Value::Array(got), &r[5]);
    }
    let names: Vec<String> = ["You", "Ana", "Bo", "Cy", "Di", "Ed"].map(String::from).to_vec();
    for e in f["events"].as_array().unwrap() {
        let you = e[1].as_i64().unwrap();
        assert_eq!(hud::event_line(&e[0], &names, you), e[2].as_str().unwrap(), "{e}");
        if you == 3 {
            assert_eq!(hud::event_line(&e[0], &names[..2], 1), e[3].as_str().unwrap(), "{e}");
        } else {
            assert_eq!(hud::event_line(&e[0], &names, -1), e[3].as_str().unwrap(), "{e}");
        }
    }
    for b in f["buyin"].as_array().unwrap() {
        let p: hud::HudIn = serde_json::from_value(b["params"].clone()).unwrap();
        check(&format!("buy-in {}", b["params"]), &to(&hud::card_hud_model(&p)), &b["model"]);
    }
    let refusals: serde_json::Map<String, Value> =
        hud::HOLDEM_REFUSALS.iter().map(|(k, v)| (k.to_string(), Value::from(*v))).collect();
    check("HOLDEM_REFUSALS", &Value::Object(refusals), &f["refusals"]);
    check("HAND_SAID", &to(&hud::HAND_SAID), &f["handSaid"]);
    let words: serde_json::Map<String, Value> =
        hud::DECK_REFUSAL_WORDS.iter().map(|(k, v)| (k.to_string(), Value::from(*v))).collect();
    check("DECK_REFUSAL_WORDS", &Value::Object(words), &f["binder"]["words"]);
    for c in f["binder"]["copies"].as_array().unwrap() {
        assert_eq!(f64::from(hud::copies_allowed(c[0].as_str())), n(&c[1]), "{c}");
    }
}

/// A wallet move as the fixture's fake wallet logs it: the realm act's phase, the move.
fn logged(phase: &str, e: &stakes::StakeEffect) -> Value {
    let mut v = to(e);
    if !matches!(e, stakes::StakeEffect::Say { .. }) {
        v["phase"] = Value::from(phase);
    }
    v
}

#[test]
fn stakes_asking_steps() {
    let f = load("stakes");
    let mut book = stakes::CardStakesBook::default();
    let mut rand = unit_rng(4242);
    for step in f["asking"]["steps"].as_array().unwrap() {
        let op = step["op"].as_str().unwrap();
        let realm = step["book"] == "on";
        let who = step["who"].as_str();
        let now = n(&step["now"]);
        let mut answers = step["answers"].as_array().unwrap().iter().cloned();
        let mut next = move || answers.next().unwrap_or(Value::Null);
        let (mut calls, mut log) = (Vec::new(), Vec::new());
        let ret = if op.starts_with("stake") {
            match book.stake_begin(&step["args"], realm, who, 7.0, now, &mut rand) {
                Err(v) => v,
                Ok(ask) => {
                    calls.push(json!({"kind": "stake", "req": ask.call}));
                    log.extend(ask.reserve.iter().map(|e| logged("reserve", e)));
                    let (ret, effects) = book.stake_answered(&ask, &next(), now);
                    log.extend(effects.iter().map(|e| logged("apply", e)));
                    ret
                }
            }
        } else if op.starts_with("recover") {
            for ask in book.recover_begin(realm, who) {
                calls.push(json!({"kind": "stake", "req": ask.call}));
                let effects = book.recover_answered(&ask, &next(), now);
                log.extend(effects.iter().map(|e| logged("apply", e)));
            }
            Value::Null
        } else if op == "receive" {
            Value::Array(step["args"].as_array().unwrap().iter().map(|r| to(&book.receive(r, 7.0))).collect())
        } else {
            let mut round = stakes::ClaimRound::default();
            while let Some(ask) = book.claim_next(&mut round, realm, who) {
                calls.push(json!({"kind": "cashout", "req": ask.call}));
                let effects = book.claim_answered(&ask, &next());
                log.extend(effects.iter().map(|e| logged("apply", e)));
            }
            Value::Null
        };
        check(&format!("{op} ret"), &ret, &step["ret"]);
        check(&format!("{op} calls"), &Value::Array(calls), &step["calls"]);
        check(&format!("{op} log"), &Value::Array(log), &step["log"]);
        check(&format!("{op} kept"), &book.kept(), &step["kept"]);
    }
}
