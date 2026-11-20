//! src/net/royalSession.js's rule parts against the JS: conformance/fixtures/rulese/files_royal_session.json. The room's
//! words fold through dfo-netrest; the session's life (enter, the pass's answer, leave) is replayed here as the
//! fixture's fakes drove it.

mod common;

use dfo_netrest::laws::royal::{fold_royal, RoyalState};
use dfo_rulese::files::royal_session::{self as r, text};
use serde_json::{json, Value};

fn name(id: &str) -> &str {
    if id == "bob" {
        "Bob"
    } else {
        ""
    }
}

fn or<'a>(s: &'a str, d: &'a str) -> &'a str {
    if s.is_empty() {
        d
    } else {
        s
    }
}

fn retry(a: &[Value]) -> Value {
    let (t0, step, n) = (common::f(&a[0]), common::f(&a[1]), a[2].as_u64().unwrap());
    // four unsettled answers, then the pass
    let (mut asks, mut said, mut tries, mut retry_at) = (vec![t0], Vec::<String>::new(), 0.0, 0.0);
    let answer = |now: f64, asks_len: usize, tries: &mut f64, retry_at: &mut f64, said: &mut Vec<String>| {
        if asks_len <= 4 {
            *tries += 1.0;
            *retry_at = r::pass_retry_at(now, *tries);
            if *tries == 1.0 {
                said.push("The ring is not settled yet.".into());
            }
            false
        } else {
            said.push(text::entered("a").into());
            true
        }
    };
    let mut joined = answer(t0, 1, &mut tries, &mut retry_at, &mut said);
    for i in 0..=n {
        let now = t0 + step * i as f64;
        if !joined && retry_at != 0.0 && now >= retry_at {
            retry_at = 0.0;
            asks.push(now);
            joined = answer(now, asks.len(), &mut tries, &mut retry_at, &mut said);
        }
    }
    json!({ "asks": asks, "said": said, "room": if joined { json!("royal:k1:3") } else { Value::Null } })
}

fn entered(a: &[Value]) -> Value {
    let side = a[0].as_str().unwrap();
    let mut s = RoyalState::default();
    let mut said = vec![text::entered(side).to_owned()];
    let mut log = Vec::new();
    let (one, two, three, four) = (json!(1), json!(2), json!(3), json!(4));
    for wd in a[1].as_array().unwrap() {
        let (t, g) = (common::f(&wd[0]), &wd[1]);
        fold_royal(&mut s, g, t);
        if g["k"] == "ask" {
            said.push(text::asked(or(name(g["id"].as_str().unwrap()), "A contender")));
        }
        for dt in [0.0, 2999.0, 3000.0, 30_000.0, 30_001.0] {
            let now = t + dt;
            let mut frames = Vec::new();
            let mut ch = Vec::new();
            for peer in [Some("bob"), Some("cat"), Some("me"), None] {
                let f = r::challenge(&s, "me", side, true, peer, now);
                if let Some(f) = &f {
                    if f["k"] == "ask" {
                        said.push(text::sent(or(name(peer.unwrap_or("")), "them")));
                    }
                    frames.push(f.clone());
                }
                ch.push(f.is_some());
            }
            let mut blows = Vec::new();
            for to in ["cat", "bob"] {
                let b = r::blow(&s, "me", side, now, to, [&one, &two, &three, &four]);
                blows.push(b.is_some());
                frames.extend(b);
            }
            log.push(json!({
                "t": now,
                "foes": r::foes(&s, "me", side, now),
                "ch": ch,
                "blow": blows,
                "frames": frames,
                "ring": r::ring_radius(&s, "me").map(|x| json!({ "radius": x })),
                "said": std::mem::take(&mut said),
            }));
        }
    }
    Value::Array(log)
}

fn away(want: &Value) -> Value {
    let mut said = vec![text::entered("a").to_owned()];
    let (mut away_at, mut active) = (None::<f64>, true);
    let mut log = Vec::new();
    for row in want.as_array().unwrap() {
        let (t, a) = (common::f(&row[0]), row[1] == json!(true));
        if active {
            if !a {
                away_at = None;
            } else if let Some(at) = away_at {
                if r::away_leaves(at, t) {
                    active = false;
                    said.push(text::away("Daggerfall"));
                }
            } else {
                away_at = Some(t);
            }
        }
        log.push(json!([row[0], a, active, std::mem::take(&mut said)]));
    }
    Value::Array(log)
}

#[test]
fn royal_session() {
    let all = common::cases("files_royal_session.json");
    let away_want = all.iter().find(|c| c[0] == "away").map(|c| c[2].clone()).unwrap();
    common::check("files_royal_session.json", 5, |n, a| match n {
        "text" => json!([
            text::not_here("Daggerfall"),
            text::OLD,
            text::entered("watch"),
            text::entered("a"),
            text::LEFT,
            text::refused("why"),
            text::asked("Bob"),
            text::sent("Bob"),
            text::away("Wayrest"),
            text::CLOSED,
            r::ROYAL_PASS_RETRY_MS
        ]),
        "retry" => retry(a),
        "entered" => entered(a),
        "away" => away(&away_want),
        _ => Value::String(format!("unported {n}")),
    });
}
