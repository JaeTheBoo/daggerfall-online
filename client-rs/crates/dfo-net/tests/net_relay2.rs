//! The relay session's second half held to the JS: every scenario `conformance/net.relay2.mjs` recorded off the real
//! OnlineSession (fixtures/net/relay2.json) - halos, a node's cover, the rehello, the lease, the yard push, the look,
//! the card tables, the chat gate and items, and each peer's play-out - replayed step by step; and the smoothing's pure
//! functions against the JS's own answers.

use dfo_net::relay::{Effect, Event, MinterHooks, RelayConfig, RelaySession};
use dfo_net::smooth::{self, HaloPosed, Waypoint};
use dfo_net::wave::ReconnectWave;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/net/relay2.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/net.relay2.mjs)", p.display()));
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

/// JSON numbers compared by value: 1 and 1.0 are one number.
fn num(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64()),
        Value::Array(a) => Value::Array(a.iter().map(num).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), num(x))).collect()),
        x => x.clone(),
    }
}

fn state(r: &RelaySession) -> Value {
    let halo: Vec<Value> = r
        .halo_rooms()
        .iter()
        .filter_map(|room| {
            r.halo(room).map(|h| {
                json!([
                    room,
                    h.status.as_str(),
                    h.retry_at,
                    h.backoff,
                    h.cover,
                    h.ly
                ])
            })
        })
        .collect();
    let (healthy, epoch) = r.yard_state();
    json!({
        "status": r.status.as_str(), "error": r.error, "terminal": r.terminal, "room": r.room,
        "retryAt": r.retry_at(), "backoff": r.backoff(), "host": r.host, "roomCount": r.room_count, "layer": r.layer,
        "cover": r.cover(), "halo": halo,
        "peers": r.peers.values().map(|p| json!([p.id, p.name, p.told, p.play.shown, p.pose, p.play.src])).collect::<Vec<_>>(),
        "sent": r.stats.sent, "poses": r.stats.poses, "received": r.stats.received, "reconnects": r.stats.reconnects,
        "chats": r.stats.chats, "chatsDropped": r.stats.chats_dropped, "haloThinned": r.stats.halo_thinned,
        "yard": [healthy, epoch],
    })
}

fn step(r: &mut RelaySession, step: &Value, at: f64) -> Value {
    let sock = step["sock"].as_u64().unwrap_or(0);
    match step["op"].as_str().unwrap() {
        "join" => r.join(&s(step, "room"), step.get("pose").cloned(), at),
        "leave" => r.leave(at),
        "tick" => r.tick(at),
        "pose" => return json!(r.send_pose(step["pose"].clone(), at)),
        "chat" => {
            let items = step["items"].as_array().map(Vec::as_slice);
            return json!(r.send_chat_items(
                &s(step, "text"),
                step["ch"].as_str(),
                step["me"].as_bool().unwrap_or(false),
                items,
                at
            ));
        }
        "death" => return json!(r.send_death(at)),
        "halo" => {
            let rooms: Vec<String> = step["rooms"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect();
            r.set_halo(&rooms, at);
        }
        "crosses" => {
            let room = s(step, "room");
            return json!([
                r.crosses_now(&room, at),
                r.in_room(&room),
                r.cover_of(&room)
            ]);
        }
        "rehello" => return json!(r.rehello(at)),
        "lease" => return json!(r.send_lease(&s(step, "l"), at)),
        "yard" => return json!(r.carry_yard_order(&s(step, "order"), at)),
        "look" => return json!(r.set_look(&step["look"], at)),
        "table" => return json!(r.send_table(&s(step, "game"), &step["word"], at)),
        "world" => {
            return json!(r.send_world(&step["data"], step["final"].as_bool().unwrap_or(false), at))
        }
        "sopen" => r.on_open(sock, at),
        "msg" => {
            let text = match &step["data"] {
                Value::String(t) => t.clone(),
                d => serde_json::to_string(d).unwrap(),
            };
            r.on_message(sock, &text, at);
        }
        "close" => r.on_close(
            sock,
            step["code"].as_u64().unwrap() as u16,
            step["reason"].as_str().unwrap_or(""),
            at,
        ),
        "error" => r.on_error(sock),
        op => panic!("unknown step {op}"),
    }
    Value::Null
}

#[test]
fn relay2_sessions_match_the_js() {
    let f = fixture();
    let wall = f["wall"].as_f64().unwrap();
    for sc in f["scenarios"].as_array().unwrap() {
        let name = s(sc, "name");
        let minter = &sc["minter"];
        let rands: Vec<f64> = sc["rands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        let total = rands.len();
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
        let config = RelayConfig {
            url: "wss://relay.example".into(),
            id: "peer-me-1".into(),
            secret: "secret-me-0001".into(),
            name: "Ada".into(),
            look: json!({"race": "Breton", "gender": "female", "faceIndex": 2, "items": []}),
            presence: true,
            acct: None,
            wire2: false,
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
        if sc["mayChat"].as_bool() == Some(true) {
            r.set_may_chat(Box::new(|line| !line.contains("bad")));
        }
        for (i, rec) in sc["records"].as_array().unwrap().iter().enumerate() {
            let st = &rec["step"];
            let at = st["at"].as_f64().unwrap();
            let ret = step(&mut r, st, at);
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
                    Event::Lease(l) => Some(json!({"ev": "lease", "l": l})),
                    Event::YardWords(words) => Some(json!({"ev": "yard", "words": words})),
                    _ => None,
                })
                .collect();
            let ctx = format!("{name}: step {i} {st}");
            assert_eq!(num(&json!(out)), num(&rec["out"]), "{ctx}: frames");
            assert_eq!(num(&json!(told)), num(&rec["told"]), "{ctx}: told");
            assert_eq!(num(&state(&r)), num(&rec["state"]), "{ctx}: state");
            assert_eq!(num(&ret), num(&rec["ret"]), "{ctx}: answer");
        }
        assert_eq!(
            *drawn.lock().unwrap(),
            total,
            "{name}: every draw the JS made"
        );
    }
}

fn f64s(v: &Value) -> Vec<f64> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap())
        .collect()
}

#[test]
fn smoothing_matches_the_js_samples() {
    let f = fixture();
    let samples = f["samples"].as_array().unwrap();
    assert!(samples.len() > 30, "samples recorded");
    for sm in samples {
        let a = sm["args"].as_array().unwrap();
        let fl = |i: usize| a[i].as_f64().unwrap();
        let got = match sm["fn"].as_str().unwrap() {
            "cadenceOf" => json!(smooth::cadence_of(&f64s(&a[0]))),
            "cushionOf" => json!(smooth::cushion_of(&f64s(&a[0]), fl(1))),
            "segmentFor" => json!(smooth::segment_for(
                a[0].as_f64(),
                fl(1),
                a[2].as_bool().unwrap()
            )),
            "rateFor" => json!(smooth::rate_for(fl(0), fl(1), fl(2), fl(3))),
            "lerpPose" => smooth::lerp_pose(Some(&a[0]).filter(|v| !v.is_null()), &a[1], fl(2)),
            "poseAlong" => {
                let path: Vec<Waypoint> = a[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|w| Waypoint {
                        pose: w["pose"].clone(),
                        c: w["c"].as_f64().unwrap(),
                    })
                    .collect();
                smooth::pose_along(&path, fl(1)).unwrap_or(Value::Null)
            }
            "haloPoseDue" => {
                let last = a[0].as_object().map(|l| HaloPosed {
                    x: l["x"].as_f64().unwrap(),
                    z: l["z"].as_f64().unwrap(),
                    mv: l["mv"].as_i64().unwrap() as i32,
                    at: l["at"].as_f64().unwrap(),
                });
                json!(smooth::halo_pose_due(last.as_ref(), &a[1], fl(2)))
            }
            "snapUnitsFor" => json!(smooth::snap_units_for(a[0].as_str().unwrap())),
            other => panic!("unknown sample {other}"),
        };
        // bit for bit: the same f64 the JS computed, not one near it
        assert_eq!(num(&got), num(&sm["out"]), "{} {:?}", sm["fn"], a);
    }
}
