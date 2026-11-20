//! The social book held to the JS: `conformance/net6/social.mjs` ran net/social.js's SocialState through a session of
//! hub frames and poses on a fake clock (a pose past the Iliac Bay among them) and kept, after each step, what the
//! friends and party panel and the party HUD read (fixtures/net6/social/social.json). dfo-net's [`SocialBook`] takes
//! the same frames as the relay's `onSocial` and `onParty` hooks, and its [`SocialView`] words the same picture.
//! Also chat.js localLineHeard over scene feet near and far.

use dfo_net::chat_log::{local_line_heard, CHAT_SAY_RANGE};
use dfo_net::social_book::SocialBook;
use dfo_ui_social::party::PartyHudState;
use dfo_ui_social::social::SocialState;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net6/social/social.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs net6)", p.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
}

/// Every number as an f64, so 1005000 and 1005000.0 are one number (the JS has one kind).
fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), norm(x))).collect()),
        o => o.clone(),
    }
}

fn round(v: f64) -> f64 {
    // Math.round: halves up
    (v + 0.5).floor()
}

#[test]
fn the_social_book_words_the_picture_as_the_panels_read_it() {
    let f = fixture();
    let mut book = SocialBook::new(&["aMe_x", "uMe_x"]);
    let mut wall = f["start"].as_f64().unwrap();
    for (n, s) in f["steps"].as_array().unwrap().iter().enumerate() {
        let st = &s["step"];
        match st["op"].as_str().unwrap() {
            // a frame the wire's door refused never reaches the hook
            "frame" if st["f"].is_null() => {}
            "frame" => {
                book.heard("onSocial", &[st["f"].clone()], wall);
            }
            "pose" => {
                book.heard("onParty", &[st["acct"].clone(), st["p"].clone()], wall);
            }
            "clock" => wall = st["at"].as_f64().unwrap(),
            "offset" => book.picture.set_clock_offset(st["ms"].as_f64().unwrap_or(f64::NAN)),
            "block" => {
                let blocked: Vec<String> =
                    st["accts"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_string()).collect();
                book.picture.hears = Some(Box::new(move |a: &str| !blocked.iter().any(|b| b == a)));
            }
            "refilter" => {
                book.picture.refilter();
            }
            o => panic!("op {o}"),
        }
        let lines: Vec<Value> = book.take_lines("world").into_iter().map(|(t, x)| json!([t, x])).collect();
        assert_eq!(Value::Array(lines), s["lines"], "step {n}: the chat's system lines");
        let v = book.view(wall);
        let w = &s["view"];
        let ctx = format!("step {n} {st}");
        assert_eq!(norm(&json!(SocialState::now(&v))), norm(&w["now"]), "{ctx}");
        assert_eq!(v.me(), w["me"].as_str().unwrap(), "{ctx}");
        let askers =
            |a: Vec<dfo_ui_social::social::Asker>| json!(a.iter().map(|x| json!([x.acct, x.name])).collect::<Vec<_>>());
        assert_eq!(askers(v.requests_in()), w["in"], "{ctx}");
        assert_eq!(askers(v.requests_out()), w["out"], "{ctx}");
        let friends: Vec<Value> = v
            .friends()
            .iter()
            .map(|x| {
                let (can, why) = v.invite_state(x);
                json!([x.acct, x.name, x.online, x.seen, [can, why]])
            })
            .collect();
        assert_eq!(norm(&Value::Array(friends)), norm(&w["friends"]), "{ctx}");
        let party = v.party().map(|p| {
            let members: Vec<Value> = p
                .members
                .iter()
                .map(|m| {
                    let pose = m.pose.as_ref().map(|q| json!([round(q.h), round(q.hm), q.loc.trim(), q.level]));
                    json!([m.acct, m.name, m.online, pose])
                })
                .collect();
            json!({"leader": p.leader, "members": members})
        });
        assert_eq!(norm(&party.unwrap_or(Value::Null)), norm(&w["party"]), "{ctx}");
        assert_eq!(norm(&json!(v.leads())), norm(&w["leads"]), "{ctx}");
        let invites: Vec<Value> = v.invites().iter().map(|i| json!([i.party, i.from, i.members, i.expires])).collect();
        assert_eq!(norm(&Value::Array(invites)), norm(&w["invites"]), "{ctx}");
        assert_eq!(v.error(), w["error"].as_str().unwrap(), "{ctx}");
        assert_eq!(norm(&json!(v.size())), norm(&w["size"]), "{ctx}");
        let hud: Vec<Value> = v
            .seats()
            .iter()
            .map(|x| {
                let fx: Vec<Value> = x.effects.iter().map(|e| json!([e.word, e.rounds, e.debuff])).collect();
                json!({"acct": x.acct, "name": x.name, "online": x.online, "seen": x.seen, "posed": x.pose.is_some(),
                    "hit": x.hit, "fx": fx})
            })
            .collect();
        assert_eq!(norm(&Value::Array(hud)), norm(&w["hud"]), "{ctx}");
    }
}

#[test]
fn a_local_line_is_heard_within_earshot_as_the_js_hears_it() {
    let f = fixture();
    let near: Vec<(String, [f64; 3])> = f["near"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| {
            let ft = &n[1];
            // a foot written "NaN" is the JS's NaN
            let at = |i: usize| ft[i].as_f64().unwrap_or(f64::NAN);
            (n[0].as_str().unwrap().into(), [at(0), at(1), at(2)])
        })
        .collect();
    let cases = f["heard"].as_array().unwrap();
    assert_eq!(cases.len(), 30);
    for c in cases {
        let here = c[1].as_array().map(|h| [h[0].as_f64().unwrap(), h[1].as_f64().unwrap(), h[2].as_f64().unwrap()]);
        assert_eq!(local_line_heard(&c[0], &near, here, CHAT_SAY_RANGE), c[2].as_bool().unwrap(), "{c}");
    }
}

#[test]
fn the_letters_tab_reads_the_box_as_the_js_draws_it() {
    use dfo_net::social_book::mail_view;
    use dfo_ui_social::social::{BoxState, MailState};
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net6/mail/mail.json");
    let f: Value = serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net6"))
        .expect("JSON");
    let now = f["now"].as_f64().unwrap();
    let mut b = dfo_economy::mail::MailBox::new();
    for s in f["steps"].as_array().unwrap() {
        b.take(&s["r"], now, true);
        let v = mail_view(&b, now);
        let (state, word) = match v.state() {
            BoxState::Ready => ("ready", String::new()),
            BoxState::Error(w) => ("error", w),
            BoxState::Guest(w) => ("guest", w),
            BoxState::SignedOut => ("signed-out", String::new()),
            BoxState::Unknown => ("unknown", String::new()),
        };
        assert_eq!(state, s["state"].as_str().unwrap(), "{}", s["r"]);
        assert_eq!(word, s["word"].as_str().unwrap(), "{}", s["r"]);
        let letters: Vec<Value> =
            v.letters().iter().map(|l| json!([l.id, l.from, l.subject, l.read, l.age, l.reply_ok])).collect();
        assert_eq!(Value::Array(letters), s["letters"], "{}", s["r"]);
        assert_eq!(json!(v.max()), s["max"]);
    }
}

/// A haul card as the fixture writes it.
fn haul_json(e: &dfo_ui_social::pickup::PickupEntry) -> Value {
    use dfo_ui_social::pickup::HaulTone;
    let h = e.haul.as_ref().expect("a haul card");
    let tone = match h.tone {
        HaulTone::Stores => "stores",
        HaulTone::Silver => "silver",
        HaulTone::Treasury => "treasury",
        HaulTone::Lode => "lode",
        HaulTone::Note => "note",
    };
    let words = if h.tone == HaulTone::Note {
        json!({"note": h.note})
    } else {
        let row = h.row.as_ref().map(|(t, f, e)| json!({"text": t, "fill": f, "end": e}));
        json!({"head": h.head, "plus": h.plus, "name": h.name, "sub": h.sub, "tag": h.tag, "end": h.end, "row": row,
            "lode": null})
    };
    json!({"key": e.key, "count": e.count, "tone": tone, "hold": e.hold, "words": words})
}

#[test]
fn the_silver_cards_say_the_source_and_the_balance_as_the_js_does() {
    use dfo_net::haul_cards::{claim_hauls, find_haul};
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net6/hauls/hauls.json");
    let f: Value = serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net6"))
        .expect("JSON");
    for c in f["claims"].as_array().unwrap() {
        let got: Vec<Value> = claim_hauls(&c["data"], c["kind"].as_str().unwrap()).iter().map(haul_json).collect();
        assert_eq!(norm(&Value::Array(got)), norm(&c["cards"]), "{c}");
    }
    for c in f["finds"].as_array().unwrap() {
        let got: Vec<Value> = find_haul(&c["found"], c["kind"].as_str().unwrap()).iter().map(haul_json).collect();
        assert_eq!(norm(&Value::Array(got)), norm(&c["cards"]), "{c}");
    }
    // the world keeps them for the pickup feed until taken
    let (claim, find) = (&f["claims"][0], &f["finds"][0]);
    let mut w = dfo_net::intent::NetWorld::new();
    w.heard_haul(&claim["data"], claim["kind"].as_str().unwrap(), false);
    w.heard_haul(&find["found"], find["kind"].as_str().unwrap(), true);
    let n = claim["cards"].as_array().unwrap().len() + find["cards"].as_array().unwrap().len();
    assert_eq!(w.take_hauls().len(), n);
    assert!(w.take_hauls().is_empty());
}
