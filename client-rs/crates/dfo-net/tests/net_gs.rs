//! The game server session held to the JS: every scenario `conformance/net.gs.mjs` recorded off the real
//! createGsShadowHost (fixtures/net/gs.json) is replayed step by step. The motor is the JS one: each update's report
//! (place, jump, step clock, water, unmodelled, world point) is handed over as recorded, and every frame, socket,
//! minter call, fix spawn and state must match. The feature hosts' frames (`wear`) are not this session's.

use dfo_net::gs::{GsEffect, GsEvent, GsSession, HelloParts, MotorReport, PumpContext, RoomFrame};
use dfo_net::gs_hosts::vitals::VitalsHost;
use dfo_net::gs_hosts::wear::{WearHost, WearNow};
use dfo_wire::gs::pure::MotorInput;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const WALL_S: f64 = 1_790_000_000.0;

fn fixture(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/net")
        .join(name);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
}

fn num(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64()),
        Value::Array(a) => Value::Array(a.iter().map(num).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), num(x))).collect()),
        x => x.clone(),
    }
}

fn input_of(v: &Value) -> MotorInput {
    MotorInput {
        forward: v["forward"].as_f64().unwrap_or(0.0),
        strafe: v["strafe"].as_f64().unwrap_or(0.0),
        jump: v["jump"].as_bool().unwrap_or(false),
        ..MotorInput::default()
    }
}

fn xyz(v: &Value) -> [f64; 3] {
    let a = v.as_array().expect("a point");
    [
        a[0].as_f64().unwrap(),
        a[1].as_f64().unwrap(),
        a[2].as_f64().unwrap(),
    ]
}

/// The hello's game-supplied parts, as the JS page put them in its own hello.
fn hello_parts(sc: &Value) -> HelloParts {
    let text = sc["records"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|r| r["out"].as_array().unwrap().iter())
        .find_map(|o| {
            o["text"]
                .as_str()
                .filter(|t| t.starts_with("{\"t\":\"hello\""))
        })
        .expect("a hello");
    let h: Value = serde_json::from_str(text).unwrap();
    HelloParts {
        stats: h["stats"].clone(),
        sheet: Some(h["sheet"].clone()),
        vitals: VitalsHost::hello(),
        bt: h["bt"].as_str().unwrap().into(),
    }
}

#[test]
fn gs_sessions_match_the_js() {
    let f = fixture("gs.json");
    assert_eq!(
        f["constants"]["SEND_MS"].as_f64(),
        Some(dfo_net::gs::SEND_MS)
    );
    assert_eq!(
        f["constants"]["RETRY_MS"].as_f64(),
        Some(dfo_net::gs::RETRY_MS)
    );
    assert_eq!(
        f["constants"]["IN_FRAMES_MAX"].as_u64(),
        Some(dfo_net::gs::IN_FRAMES_MAX as u64)
    );
    for sc in f["scenarios"].as_array().unwrap() {
        let name = sc["name"].as_str().unwrap();
        let cells = sc["cells"].as_bool().unwrap();
        let cool = sc["cool"].as_f64().unwrap();
        let mints = sc["mints"].as_array().unwrap().clone();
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
        let hello = hello_parts(sc);
        let mut gs = GsSession::new("ws://gs.example:8790", cells, rand);
        // the page's player wears nothing
        let mut wear = WearHost::new();
        let bare = || (Vec::new(), Vec::new());
        let mut ctx = PumpContext {
            room: sc["room"].as_str().map(str::to_string),
            id: Some("peer-me-1".into()),
            pass: None,
            frame: Some(RoomFrame {
                at: if cells { None } else { Some([0.0; 3]) },
                turn: None,
            }),
            sheathed: false,
            pass_askable: true,
            wall_s: WALL_S,
        };
        let mut minted = 0usize;
        for (i, rec) in sc["records"].as_array().unwrap().iter().enumerate() {
            let step = &rec["step"];
            let at = step["at"].as_f64().unwrap();
            let sock = step["sock"].as_u64().unwrap_or(0);
            let mut spawned = Vec::new();
            match step["op"].as_str().unwrap() {
                "update" => {
                    if let Some(p) = gs.before_update(ctx.frame.as_ref()) {
                        spawned.push(json!(p));
                    }
                    let a = &rec["after"];
                    let report = MotorReport {
                        pos: xyz(&a["pos"]),
                        jumped: a["jumped"].as_bool().unwrap(),
                        acc: a["acc"].as_f64().unwrap(),
                        water: a["water"].as_f64(),
                        unmodelled: a["unmodelled"].as_bool().unwrap(),
                        world: (!a["world"].is_null()).then(|| xyz(&a["world"])),
                    };
                    let input = input_of(&step["input"]);
                    let (yaw, pitch) = (
                        step["yaw"].as_f64().unwrap_or(0.0),
                        step["pitch"].as_f64().unwrap_or(0.0),
                    );
                    let look = WearNow {
                        now: at,
                        look: &bare,
                    };
                    gs.after_update_with(
                        at,
                        step["dt"].as_f64().unwrap_or(1.0 / 60.0),
                        &input,
                        yaw,
                        pitch,
                        &report,
                        &ctx,
                        &mut |gs| wear.pump(&look, &mut |f| gs.send_frame(f)),
                    );
                }
                "place" => {
                    spawned.push(json!(xyz(&step["p"])));
                    gs.anchor();
                }
                "sopen" => gs.on_open(sock, &hello),
                "msg" => gs.on_message(sock, &serde_json::to_string(&step["data"]).unwrap()),
                "close" => gs.on_close(sock, step["code"].as_u64().unwrap() as u16, at),
                "room" => ctx.room = step["room"].as_str().map(str::to_string),
                "id" => {
                    ctx.id = step["id"].as_str().map(str::to_string);
                    ctx.pass = step["pass"]
                        .as_str()
                        .map(|p| (ctx.room.clone().unwrap_or_default(), p.to_string()));
                }
                op => panic!("unknown step {op}"),
            }
            for e in gs.take_events() {
                match e {
                    GsEvent::Welcome(_) => wear.welcome(),
                    GsEvent::Stopped => wear.stop(),
                    _ => {}
                }
            }
            let mut out = Vec::new();
            loop {
                let effects = gs.take_effects();
                if effects.is_empty() {
                    break;
                }
                for e in effects {
                    match e {
                        GsEffect::Open { sock, url } => {
                            out.push(json!({"op": "open", "sock": sock, "url": url}))
                        }
                        GsEffect::Send { sock, text } => {
                            out.push(json!({"op": "send", "sock": sock, "text": text}))
                        }
                        GsEffect::Close { sock, code, reason } => out.push(
                            json!({"op": "close", "sock": sock, "code": code, "reason": reason}),
                        ),
                        GsEffect::Opened { tok } => {
                            out.push(json!({"op": "opened", "room": "gs", "tok": tok}))
                        }
                        GsEffect::AskGsPass => out.push(json!({"op": "askGsPass"})),
                        GsEffect::Mint { room } => {
                            let m = &mints[minted.min(mints.len() - 1)];
                            minted += 1;
                            let tok = m["tok"].as_str().map(str::to_string);
                            let why = if tok.is_some() {
                                None
                            } else {
                                m["why"].as_str().map(str::to_string)
                            };
                            out.push(json!({"op": "mint", "room": "gs", "tok": tok, "why": why}));
                            gs.on_minted(&room, tok, ctx.id.clone(), ctx.pass.clone(), cool, at);
                        }
                    }
                }
            }
            for e in gs.take_events() {
                match e {
                    GsEvent::Welcome(_) => wear.welcome(),
                    GsEvent::Stopped => wear.stop(),
                    _ => {}
                }
            }
            let want = rec["out"].clone();
            let state = json!({"room": gs.room(), "open": gs.is_open(), "enforce": gs.enforce(), "fixN": gs.fix_n()});
            let ctx_s = format!("{name}: step {i} {step}");
            assert_eq!(num(&json!(out)), num(&json!(want)), "{ctx_s}: frames");
            assert_eq!(
                num(&json!(spawned)),
                num(&rec["spawned"]),
                "{ctx_s}: spawned"
            );
            assert_eq!(state, rec["state"], "{ctx_s}: state");
        }
        assert_eq!(
            *drawn.lock().unwrap(),
            sc["rands"].as_array().unwrap().len(),
            "{name}: every draw the JS made"
        );
    }
}
