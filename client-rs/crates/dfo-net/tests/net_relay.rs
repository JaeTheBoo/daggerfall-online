//! The relay session held to the JS: every scenario `conformance/net.fixture.mjs` recorded off the real OnlineSession
//! (fixtures/net/relay.json) is replayed step by step, and every frame, socket, minter call, event and state must match.

use dfo_net::relay::{Effect, Event, MinterHooks, RelayConfig, RelaySession};
use dfo_net::wave::ReconnectWave;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

fn fixture(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/net")
        .join(name);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
}

struct FakeMinter {
    cool: f64,
    holds: bool,
}

impl MinterHooks for FakeMinter {
    fn cool_ms(&mut self) -> f64 {
        self.cool
    }
    fn holds(&mut self, _room: &str) -> bool {
        self.holds
    }
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_string()
}

fn num(v: &Value) -> Value {
    // JSON numbers compared by value: 1 and 1.0 are one number
    match v {
        Value::Number(n) => json!(n.as_f64()),
        Value::Array(a) => Value::Array(a.iter().map(num).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), num(x))).collect()),
        x => x.clone(),
    }
}

fn state(r: &RelaySession) -> Value {
    json!({
        "status": r.status.as_str(), "error": r.error, "terminal": r.terminal, "terminalAt": r.terminal_at,
        "room": r.room, "retryAt": r.retry_at(), "backoff": r.backoff(), "host": r.host, "roomCount": r.room_count,
        "superseded": r.superseded, "barred": r.barred, "layer": r.layer,
        "peers": r.peers.values().map(|p| json!([p.id, p.name, p.told])).collect::<Vec<_>>(),
        "sent": r.stats.sent, "poses": r.stats.poses, "received": r.stats.received, "reconnects": r.stats.reconnects,
        "chats": r.stats.chats, "chatsDropped": r.stats.chats_dropped,
    })
}

#[test]
fn relay_sessions_match_the_js() {
    let f = fixture("relay.json");
    let wall = f["wall"].as_f64().unwrap();
    for sc in f["scenarios"].as_array().unwrap() {
        let name = s(sc, "name");
        let cfg = &sc["config"];
        let minter = &sc["minter"];
        let rands: Vec<f64> = sc["rands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        let drawn = Arc::new(Mutex::new(0usize));
        let d2 = drawn.clone();
        let rand = Box::new(move || {
            let mut i = d2.lock().unwrap();
            let v = rands
                .get(*i)
                .copied()
                .unwrap_or_else(|| panic!("more draws than the JS made"));
            *i += 1;
            v
        });
        let acct = cfg["acct"]
            .as_str()
            .map(|a| (a.to_string(), s(cfg, "asecret")));
        let config = RelayConfig {
            url: cfg["url"].as_str().unwrap_or("wss://relay.example").into(),
            id: "peer-me-1".into(),
            secret: "secret-me-0001".into(),
            name: "Ada".into(),
            look: json!({"race": "Breton", "gender": "female", "faceIndex": 2, "items": []}),
            presence: cfg["presence"].as_bool().unwrap_or(true),
            acct,
            wire2: cfg["wire2"].as_bool().unwrap_or(false),
            mints: minter.is_object(),
        };
        let hooks: Option<Box<dyn MinterHooks>> = minter.is_object().then(|| {
            Box::new(FakeMinter {
                cool: minter["cool"].as_f64().unwrap_or(0.0),
                holds: minter["holds"].as_bool().unwrap_or(false),
            }) as Box<dyn MinterHooks>
        });
        let answers: Vec<Value> = minter["answers"].as_array().cloned().unwrap_or_default();
        let mut minted = 0usize;
        let mut r = RelaySession::new(
            config,
            rand,
            Arc::new(Mutex::new(ReconnectWave::new())),
            Box::new(move || wall),
            hooks,
        );
        for (i, rec) in sc["records"].as_array().unwrap().iter().enumerate() {
            let step = &rec["step"];
            let at = step["at"].as_f64().unwrap();
            let sock = step["sock"].as_u64().unwrap_or(0);
            let ret: Value = match step["op"].as_str().unwrap() {
                "join" => {
                    r.join(&s(step, "room"), step.get("pose").cloned(), at);
                    Value::Null
                }
                "leave" => {
                    r.leave(at);
                    Value::Null
                }
                "tick" => {
                    r.tick(at);
                    Value::Null
                }
                "pose" => json!(r.send_pose(step["pose"].clone(), at)),
                "chat" => json!(r.send_chat(
                    &s(step, "text"),
                    step["ch"].as_str(),
                    step["me"].as_bool().unwrap_or(false),
                    at
                )),
                "death" => json!(r.send_death(at)),
                "supersede" => {
                    r.supersede(at);
                    Value::Null
                }
                "resume" => {
                    r.resume(step["claim"].as_bool().unwrap_or(false), at);
                    Value::Null
                }
                "claim" => {
                    r.set_claim(true, at);
                    Value::Null
                }
                "rejoin" => json!(r.rejoin(&s(step, "room"), step["after"].as_f64().unwrap(), at)),
                "sopen" => {
                    r.on_open(sock, at);
                    Value::Null
                }
                "msg" => {
                    let text = match &step["data"] {
                        Value::String(t) => t.clone(),
                        d => serde_json::to_string(d).unwrap(),
                    };
                    r.on_message(sock, &text, at);
                    Value::Null
                }
                "close" => {
                    r.on_close(
                        sock,
                        step["code"].as_u64().unwrap() as u16,
                        step["reason"].as_str().unwrap_or(""),
                        at,
                    );
                    Value::Null
                }
                "error" => {
                    r.on_error(sock);
                    Value::Null
                }
                op => panic!("unknown step {op}"),
            };
            let mut out = Vec::new();
            loop {
                let effects = r.take_effects();
                if effects.is_empty() {
                    break;
                }
                for e in effects {
                    match e {
                        Effect::Open { sock, url } => {
                            out.push(json!({"op": "open", "sock": sock, "url": url}))
                        }
                        Effect::Send { sock, text } => {
                            out.push(json!({"op": "send", "sock": sock, "text": text}))
                        }
                        Effect::Close { sock, code, reason } => out.push(
                            json!({"op": "close", "sock": sock, "code": code, "reason": reason}),
                        ),
                        Effect::Opened { room, tok } => {
                            out.push(json!({"op": "opened", "room": room, "tok": tok}))
                        }
                        Effect::Unopened { room, tok } => {
                            out.push(json!({"op": "unopened", "room": room, "tok": tok}))
                        }
                        Effect::Mint { sock, room } => {
                            let a = &answers[minted.min(answers.len() - 1)];
                            minted += 1;
                            let tok = a["tok"].as_str().map(str::to_string);
                            let why = if tok.is_some() {
                                None
                            } else {
                                a["why"].as_str().map(str::to_string)
                            };
                            out.push(json!({"op": "mint", "room": room, "tok": tok, "why": why}));
                            r.on_minted(sock, tok, why, at);
                        }
                    }
                }
            }
            let told: Vec<Value> = r
                .take_events()
                .into_iter()
                .filter_map(|e| match e {
                    Event::Chat(line) => Some(json!({"ev": "chat", "line": line})),
                    Event::Host { id, mine } => Some(json!({"ev": "host", "id": id, "mine": mine})),
                    Event::Superseded => Some(json!({"ev": "superseded"})),
                    Event::PeerDeath {
                        id, room, intro, ..
                    } => Some(json!({"ev": "death", "id": id, "room": room, "intro": intro})),
                    Event::Law { kind, value } => {
                        Some(json!({"ev": "law", "kind": kind, "value": value}))
                    }
                    _ => None,
                })
                .collect();
            let ctx = format!("{name}: step {i} {}", step);
            assert_eq!(num(&json!(out)), num(&rec["out"]), "{ctx}: frames");
            assert_eq!(num(&json!(told)), num(&rec["told"]), "{ctx}: told");
            assert_eq!(num(&state(&r)), num(&rec["state"]), "{ctx}: state");
            if !rec["ret"].is_null() {
                assert_eq!(ret, rec["ret"], "{ctx}: answer");
            }
        }
        assert_eq!(
            *drawn.lock().unwrap(),
            sc["rands"].as_array().unwrap().len(),
            "{name}: every draw the JS made"
        );
    }
}
