//! Holds the letterbox to the JS: conformance/fixtures/economy/mail.json, written by conformance/economy/mail.mjs.

mod common;

use common::{cases, check, f, same};
use dfo_economy::mail::{self as m, MailBox, MailEvent, OpenStart, Taken};
use serde_json::{json, Value};

fn event(e: &Option<MailEvent>) -> Value {
    match e {
        None => json!([]),
        Some(MailEvent::New(ls)) => json!([{ "kind": "new", "letters": ls }]),
        Some(MailEvent::Waiting(n)) => json!([{ "kind": "waiting", "count": n }]),
    }
}

fn refusal(t: &Taken) -> Value {
    json!({ "ok": false, "error": t.error })
}

fn snap(b: &MailBox) -> Value {
    let mut opened: Vec<&String> = b.opened.keys().collect();
    opened.sort();
    let known = b.known.as_ref().map(|k| {
        let mut v: Vec<&String> = k.iter().collect();
        v.sort();
        v
    });
    json!({
        "state": b.state, "error": b.error, "letters": b.letters, "unread": b.unread, "max": b.max,
        "version": b.version, "at": b.at, "opened": opened, "known": known,
    })
}

#[test]
fn letters_match_js() {
    check("mail.json", 80, |name, a| match name {
        "letterHead" => json!(m::letter_head(&a[0])),
        "letterWhole" => json!(m::letter_whole(&a[0])),
        "letterAgeText" => json!(m::letter_age_text(f(&a[0]), f(&a[1]))),
        "replySubject" => json!(m::reply_subject(a[0].as_str())),
        "mailNoticeText" => {
            let e = &a[0];
            let ev = if e["kind"] == "new" {
                MailEvent::New(e["letters"].as_array().unwrap().iter().filter_map(m::letter_head).collect())
            } else {
                MailEvent::Waiting(f(&e["count"]))
            };
            json!(m::mail_notice_text(&ev))
        }
        "constants" => json!({ "MAIL_POLL_MS": m::MAIL_POLL_MS }),
        other => panic!("no case {other}"),
    });
}

#[test]
fn box_matches_js() {
    let all = cases("mail_box.json");
    let steps = all.iter().find(|c| c[0] == "box").unwrap()[2].as_array().unwrap().clone();
    let mut b = MailBox::new();
    let mut signed = true;
    let mut now = 1_000_000.0;
    for (i, s) in steps.iter().enumerate() {
        let op = &s["op"];
        if let Some(v) = op.get("signed") {
            signed = v == true;
        }
        if let Some(v) = op.get("now") {
            now = f(v);
        }
        let answer = &op["answer"];
        let id = op["id"].as_str().unwrap_or("");
        let mut ev = json!([]);
        let result = match op["kind"].as_str().unwrap() {
            "due" => json!(b.due(f(&op["at"]))),
            "look" => {
                if b.look(now, signed) {
                    let t = b.take(answer, now, true);
                    ev = event(&t.event);
                    if t.ok {
                        json!({ "ok": true, "fresh": t.fresh })
                    } else {
                        refusal(&t)
                    }
                } else {
                    json!({ "ok": false, "error": "signed-out" })
                }
            }
            "open" => match b.open(id, signed) {
                OpenStart::Kept(l) => json!({ "ok": true, "letter": l }),
                OpenStart::SignedOut => json!({ "ok": false, "error": "signed-out" }),
                OpenStart::Ask => match b.take_open(id, answer) {
                    (Some(l), _) => json!({ "ok": true, "letter": l }),
                    (None, t) => refusal(&t),
                },
            },
            "remove" => {
                if !signed {
                    b.signed_out();
                    json!({ "ok": false, "error": "signed-out" })
                } else {
                    let t = b.take_remove(id, answer);
                    if t.ok {
                        json!({ "ok": true })
                    } else {
                        refusal(&t)
                    }
                }
            }
            k => panic!("no step {k}"),
        };
        assert!(same(&result, &s["result"]), "step {i} {op}: result\n  js:   {}\n  rust: {result}", s["result"]);
        assert!(same(&ev, &s["events"]), "step {i} {op}: events\n  js:   {}\n  rust: {ev}", s["events"]);
        let got = snap(&b);
        assert!(same(&got, &s["box"]), "step {i} {op}: box\n  js:   {}\n  rust: {got}", s["box"]);
    }
}
