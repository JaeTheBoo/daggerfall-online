//! The chat's book held to the JS: `conformance/net5/chat.mjs` drove src/net/chat.js ChatLog through a scripted session
//! (fixtures/net5/chat). dfo-net's ChatLog takes the same steps and must keep the same tabs, lines, counts and peek.

use dfo_net::chat_log::{ChatLog, Said};
use dfo_net::js::num;
use dfo_ui_social::chat::{ChatState, LineKind};
use serde_json::{json, Value};
use std::path::PathBuf;

fn kind_word(k: LineKind) -> &'static str {
    match k {
        LineKind::Say => "",
        LineKind::Ooc => "ooc",
        LineKind::Roll => "roll",
        LineKind::Me => "me",
        LineKind::Rp => "rp",
    }
}

fn said(f: &Value) -> Said {
    let s = |k: &str| f.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    Said {
        id: s("id"),
        name: s("name"),
        text: s("text"),
        at: f.get("at").and_then(Value::as_f64),
        mine: f["mine"] == json!(true),
        red: f["red"] == json!(true),
        me: f["me"] == json!(true),
        sub: f.get("sub").and_then(Value::as_str).map(str::to_string),
        roll: f.get("roll").cloned(),
        ..Said::default()
    }
}

#[test]
fn the_chat_book_keeps_what_the_js_keeps() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net5/chat/chat.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs net5)", p.display()));
    let f: Value = serde_json::from_str(&text).unwrap();
    let mut log = ChatLog::new(6);
    log.me = "Ada".into();
    log.set_now(f["start"].as_f64().unwrap());
    for (i, s) in f["steps"].as_array().unwrap().iter().enumerate() {
        let st = &s["step"];
        let tab = st["tab"].as_str().unwrap_or("");
        let r = match st["op"].as_str().unwrap() {
            "push" => log.push(tab, &said(&st["f"]), false).map(|l| json!(l.seq)).unwrap_or(Value::Null),
            "pushAll" => log.push_all(&said(&st["f"])).map(|l| json!(l.seq)).unwrap_or(Value::Null),
            "shown" => json!(log.set_shown(tab, st["shown"].as_bool().unwrap())),
            "select" => json!(log.select(tab)),
            "open" => {
                log.set_open(st["open"].as_bool().unwrap());
                Value::Null
            }
            "forget" => json!(log.forget_speaker(st["sub"].as_str().unwrap())),
            "block" => {
                log.blocked.insert(st["sub"].as_str().unwrap().to_string());
                Value::Null
            }
            "clock" => {
                log.set_now(st["at"].as_f64().unwrap());
                Value::Null
            }
            op => panic!("{op}"),
        };
        assert_eq!(r, s["r"], "step {i} {st}");
        let want = &s["state"];
        let tabs: Vec<Value> = log
            .tabs()
            .iter()
            .map(|t| {
                json!({"id": t.id, "label": t.label, "hint": t.hint, "place": t.place, "unread": t.unread,
                       "pings": t.pings, "shown": t.shown})
            })
            .collect();
        assert_eq!(Value::Array(tabs), want["tabs"], "step {i} tabs");
        assert_eq!(json!(log.active()), want["active"], "step {i} active");
        assert_eq!(json!(log.unread_total()), want["unread"], "step {i} unread");
        for (id, lines) in want["lines"].as_object().unwrap() {
            let got: Vec<Value> = log
                .kept(id)
                .iter()
                .map(|k| {
                    let l = &k.line;
                    json!({"seq": l.seq, "tab": l.tab, "id": l.id, "name": l.name, "text": l.text, "at": num(k.at),
                           "mine": l.mine, "system": l.system, "red": l.red, "dm": l.dm, "kind": kind_word(l.kind),
                           "ping": l.ping})
                })
                .collect();
            assert_eq!(&Value::Array(got), lines, "step {i} tab {id}");
        }
        let peek: Vec<Value> = log.peek().iter().map(|(l, a)| json!({"seq": l.seq, "alpha": num(*a)})).collect();
        assert_eq!(Value::Array(peek), want["peek"], "step {i} peek");
    }
}
