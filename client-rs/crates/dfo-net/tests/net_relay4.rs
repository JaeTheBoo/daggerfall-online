//! The relay session's edges held to the JS: every scenario `conformance/net.relay4.mjs` recorded off the real
//! OnlineSession (fixtures/net/relay4.json) - the halo and its cover on each threshold, the rehello's swap, each peer's
//! play-out on its bounds and the held renown order - replayed step by step; and the smoothing's pure functions on
//! their bounds against the JS's own answers.

use dfo_net::relay::{Effect, Event, MinterHooks, RelayConfig, RelaySession};
use dfo_net::smooth::{self, HaloPosed, Waypoint};
use dfo_net::wave::ReconnectWave;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/net/relay4.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/net.relay4.mjs)", p.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
}

struct FakeMinter;

impl MinterHooks for FakeMinter {
    fn cool_ms(&mut self) -> f64 {
        0.0
    }
    fn holds(&mut self, _room: &str) -> bool {
        false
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

/// A pose in brief, as the recorder writes it.
fn brief(p: &Value) -> Value {
    if p.is_null() {
        return Value::Null;
    }
    let g = |k: &str| p.get(k).cloned().unwrap_or(Value::Null);
    json!([
        g("x"),
        g("y"),
        g("z"),
        g("yaw"),
        g("pitch"),
        g("mv"),
        g("ts")
    ])
}

fn state(r: &RelaySession, now: f64) -> Value {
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
    let peers: Vec<Value> = r
        .peers
        .values()
        .map(|p| {
            let path = p
                .play
                .path
                .as_ref()
                .map(|l| l.iter().map(|w| w.c).collect::<Vec<_>>());
            json!([
                p.id,
                brief(&p.play.shown),
                brief(&p.pose),
                p.play.src,
                p.lv,
                p.play.cur,
                p.play.rate,
                p.play.gap,
                path
            ])
        })
        .collect();
    json!({
        "status": r.status.as_str(), "error": r.error, "terminal": r.terminal, "room": r.room, "retryAt": r.retry_at(),
        "backoff": r.backoff(), "layer": r.layer, "cover": r.cover(), "halo": halo,
        "swap": r.swaps().map(|(room, w)| json!([room, w.since])).collect::<Vec<_>>(),
        "peers": peers, "sent": r.stats.sent, "poses": r.stats.poses, "reconnects": r.stats.reconnects,
        "haloThinned": r.stats.halo_thinned, "lv": r.orders.lv,
        "held": r.held_renown(now).map(|(order, lv)| json!([order, lv])),
    })
}

fn step(r: &mut RelaySession, step: &Value, at: f64) -> Value {
    let sock = step["sock"].as_u64().unwrap_or(0);
    match step["op"].as_str().unwrap() {
        "join" => r.join(&s(step, "room"), step.get("pose").cloned(), at),
        "leave" => r.leave(at),
        "tick" => r.tick(at),
        "pose" => return json!(r.send_pose(step["pose"].clone(), at)),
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
        "renown" => {
            let lv = step.get("lv").cloned().unwrap_or(Value::Null);
            return json!(r.send_renown_order(&s(step, "order"), &lv, at));
        }
        "duel" => {
            return json!(r.send_duel(&step["data"], step["room"].as_str(), at));
        }
        "sopen" => r.on_open(sock, at),
        "msg" => r.on_message(sock, &serde_json::to_string(&step["data"]).unwrap(), at),
        "close" => r.on_close(
            sock,
            step["code"].as_u64().unwrap() as u16,
            step["reason"].as_str().unwrap_or(""),
            at,
        ),
        op => panic!("unknown step {op}"),
    }
    Value::Null
}

#[test]
fn relay4_sessions_match_the_js() {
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
            id: s(&f, "me"),
            secret: "secret-me-0001".into(),
            name: "Ada".into(),
            look: json!({"race": "Breton", "gender": "female", "faceIndex": 2, "items": []}),
            presence: true,
            acct: None,
            wire2: false,
            mints: minter.is_object(),
        };
        let hooks: Option<Box<dyn MinterHooks>> = minter
            .is_object()
            .then(|| Box::new(FakeMinter) as Box<dyn MinterHooks>);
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
                    Event::PeerDeath {
                        id, room, intro, ..
                    } => Some(json!({"ev": "death", "id": id, "room": room, "intro": intro})),
                    Event::Feature { on, args } if on == "onSocial" => {
                        Some(json!({"ev": "feat", "on": on, "args": args}))
                    }
                    _ => None,
                })
                .collect();
            let ctx = format!("{name}: step {i} {st}");
            assert_eq!(num(&json!(out)), num(&rec["out"]), "{ctx}: frames");
            assert_eq!(num(&json!(told)), num(&rec["told"]), "{ctx}: told");
            assert_eq!(num(&state(&r, at)), num(&rec["state"]), "{ctx}: state");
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
fn smoothing_bounds_match_the_js_samples() {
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
