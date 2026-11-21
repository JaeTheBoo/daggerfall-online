//! The recorded session (`fixtures/replay/session.jsonl`, written by `conformance/replay.record.mjs` off the real JS
//! client against this repo's own servers) replayed through dfo-net, record by record:
//!
//! - every account call: the request the Rust client builds (`AccountClient::ask`) is the JS's, byte for byte, and its
//!   answer read the JS's way (`answered`);
//! - every relay step: the frames, sockets and mints `RelaySession` asks for, what it tells the game, its state;
//! - every game server step: the window's intents through `NetWorld` give the motor input the JS used, and
//!   `GsSession` sends the JS's frames from it;
//! - every checkpoint: the roster, the chat heard, the seat, and what `NetWorld` shows (the eye, the notices).

use dfo_intent::{Event as ViewEvent, Intent, MoveKeys, WorldSource};
use dfo_net::account::{AccountClient, Answer, Asked};
use dfo_net::acts::ActBooks;
use dfo_net::gs::{GsEffect, GsEvent, GsSession, HelloParts, MotorReport, PumpContext, RoomFrame};
use dfo_net::gs_hosts::vitals::VitalsHost;
use dfo_net::gs_hosts::wear::{WearHost, WearNow};
use dfo_net::intent::NetWorld;
use dfo_net::relay::{Effect, Event, MinterHooks, RelayConfig, RelaySession};
use dfo_net::ui::UiRoute;
use dfo_net::wave::ReconnectWave;
use dfo_net::world_publish::WorldPublish;
use dfo_replay::{bearer_of, fixtures_dir, load, num, str_of};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// The minter's hooks the sessions read (`coolMs`, `holds`), answered as the JS minter answered them, in order.
#[derive(Clone, Default)]
struct Hooks(Arc<Mutex<VecDeque<Value>>>);

impl Hooks {
    fn next(&self, h: &str) -> Value {
        let v = self.0.lock().unwrap().pop_front().unwrap_or_else(|| panic!("a {h} hook the JS did not read"));
        assert_eq!(v["h"], h, "the hooks read in the JS's order");
        v["v"].clone()
    }
    fn set(&self, hooks: &Value) {
        let mut q = self.0.lock().unwrap();
        assert!(q.is_empty(), "every hook the JS read was read: {q:?}");
        q.extend(hooks.as_array().cloned().unwrap_or_default());
    }
}

impl MinterHooks for Hooks {
    fn cool_ms(&mut self) -> f64 {
        self.next("cool").as_f64().unwrap()
    }
    fn holds(&mut self, _room: &str) -> bool {
        self.next("holds").as_bool().unwrap()
    }
}

/// A random source handing over the JS's draws in order.
fn drawn(rands: &Value) -> (Box<dyn FnMut() -> f64 + Send>, Arc<Mutex<usize>>) {
    let rands: Vec<f64> = rands.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    let n = Arc::new(Mutex::new(0usize));
    let n2 = n.clone();
    let f = Box::new(move || {
        let mut i = n2.lock().unwrap();
        let v = *rands.get(*i).unwrap_or_else(|| panic!("more draws than the JS made"));
        *i += 1;
        v
    });
    (f, n)
}

fn relay_state(r: &RelaySession) -> Value {
    json!({
        "status": r.status.as_str(), "error": r.error, "terminal": r.terminal, "terminalAt": r.terminal_at,
        "room": r.room, "retryAt": r.retry_at(), "backoff": r.backoff(), "host": r.host, "roomCount": r.room_count,
        "superseded": r.superseded, "barred": r.barred, "layer": r.layer,
        "peers": r.peers.values().map(|p| json!([p.id, p.name, p.told])).collect::<Vec<_>>(),
        "sent": r.stats.sent, "poses": r.stats.poses, "received": r.stats.received, "reconnects": r.stats.reconnects,
        "chats": r.stats.chats, "chatsDropped": r.stats.chats_dropped,
    })
}

fn gs_state(gs: &GsSession) -> Value {
    json!({"room": gs.room(), "open": gs.is_open(), "enforce": gs.enforce(), "fixN": gs.fix_n()})
}

fn xyz(v: &Value) -> [f64; 3] {
    let a = v.as_array().expect("a point");
    [a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap()]
}

/// The k-th `mint` op the JS recorded in a step: the token the service handed, or why not.
fn mint_answer(out: &Value, k: usize) -> (Option<String>, Option<String>) {
    let m = out.as_array().unwrap().iter().filter(|o| o["op"] == "mint").nth(k).expect("a mint the JS made");
    (m["tok"].as_str().map(str::to_string), m["why"].as_str().map(str::to_string))
}

/// The game server hello's game-supplied parts, as the JS page put them in its own.
fn hello_parts(records: &[Value]) -> HelloParts {
    let text = records
        .iter()
        .filter(|r| r["wire"] == "gs")
        .flat_map(|r| r["out"].as_array().unwrap().iter())
        .find_map(|o| o["text"].as_str().filter(|t| t.starts_with("{\"t\":\"hello\"")))
        .expect("a game server hello");
    let h: Value = serde_json::from_str(text).unwrap();
    HelloParts {
        stats: h["stats"].clone(),
        sheet: Some(h["sheet"].clone()),
        vitals: VitalsHost::hello(),
        bt: str_of(&h, "bt").into(),
    }
}

fn keys_of(k: &Value) -> MoveKeys {
    let b = |n: &str| k[n].as_bool().unwrap_or(false);
    MoveKeys {
        forward: b("forward"),
        back: b("back"),
        left: b("left"),
        right: b("right"),
        up: b("up"),
        down: b("down"),
        run: b("run"),
        sneak: b("sneak"),
    }
}

#[test]
fn the_recorded_session_replays_through_dfo_net() {
    let records = load(&fixtures_dir().join("session.jsonl")).unwrap_or_else(|e| panic!("{e}"));
    let meta = records.iter().find(|r| r["wire"] == "meta").expect("a meta record");
    let wall0 = meta["wall0"].as_f64().unwrap();
    let base = str_of(meta, "base").to_string();

    // the page's account state
    let mut account = AccountClient::new();
    let mut last_answer = Value::Null;
    let mut no_rand = || 0.5;

    // the relay session, its wall clock the JS's (Date.now = wall0 + the step's clock)
    let hooks = Hooks::default();
    let wall = Arc::new(Mutex::new(wall0));
    let w2 = wall.clone();
    let (rand, relay_drawn) = drawn(&meta["rands"]["relay"]);
    let config = RelayConfig {
        url: str_of(meta, "relay").into(),
        id: "peer-me-1".into(),
        secret: "secret-me-0001".into(),
        name: "Ada".into(),
        look: meta["look"].clone(),
        presence: true,
        acct: None,
        wire2: false,
        mints: true,
    };
    let mut relay = RelaySession::new(
        config,
        rand,
        Arc::new(Mutex::new(ReconnectWave::new())),
        Box::new(move || *w2.lock().unwrap()),
        Some(Box::new(hooks.clone())),
    );

    // the game server's seat, made when the JS made it
    let mut gs: Option<GsSession> = None;
    let (gs_rand, gs_drawn) = drawn(&meta["rands"]["gs"]);
    let mut gs_rand = Some(gs_rand);
    let hello = hello_parts(&records);
    let mut wear = WearHost::new();
    let bare = || (Vec::new(), Vec::new());

    // what the window draws from
    let mut world = NetWorld::new();
    let mut chat_heard: Vec<Value> = Vec::new();
    let mut notices: Vec<String> = Vec::new();
    let mut signed_in: Option<Value> = None;
    let mut seen = std::collections::BTreeMap::<&str, usize>::new();
    let mut publisher = WorldPublish::default();
    let mut shop_looked = false;

    for (i, rec) in records.iter().enumerate() {
        let wire = str_of(rec, "wire");
        *seen
            .entry(match wire {
                "account" => "account",
                "relay" => "relay",
                "gs" => "gs",
                "checkpoint" => "checkpoint",
                _ => "other",
            })
            .or_default() += 1;
        let at = rec["at"].as_f64().or_else(|| rec["step"]["at"].as_f64()).unwrap_or(0.0);
        let ctx = format!("record {i} ({wire}) {}", rec.get("step").or(rec.get("name")).unwrap_or(&Value::Null));
        match wire {
            "meta" => {}
            // the game placed the body (the motor's onBodyPlaced): the relay session's step words count it
            "page" => {
                assert_eq!(str_of(rec, "op"), "placed", "{ctx}");
                relay.step_say.body_placed(wall0 + at);
            }
            "account" => {
                let req = &rec["req"];
                let body: Option<Value> = req["body"].as_str().map(|b| serde_json::from_str(b).unwrap());
                let path = str_of(req, "url").strip_prefix(&base).expect("the service's address").to_string();
                // the Vendor page's region read is the request dfo-net's acts build for it
                if path == "/v1/market/vendors" {
                    let b = body.as_ref().expect("a body");
                    let mut books = ActBooks {
                        character: b["character"].as_str().map(str::to_string),
                        region_here: b["region"].as_i64(),
                        ..ActBooks::default()
                    };
                    let UiRoute::Account(ask) = books.vendor_draw() else { panic!("{ctx}: the page reads its region") };
                    assert_eq!(
                        (ask.method, ask.path.as_str(), ask.body.as_ref()),
                        ("POST", path.as_str(), Some(b)),
                        "{ctx}"
                    );
                    shop_looked = true;
                }
                let secret = bearer_of(&req["headers"]);
                let Asked::Go(sent, call) = account.ask(
                    &base,
                    secret.as_deref(),
                    &path,
                    body.as_ref(),
                    req["keepalive"].as_bool().unwrap(),
                    wall0 + at,
                ) else {
                    panic!("{ctx}: the JS sent it, the busy gate held it")
                };
                let headers: Vec<Value> = sent.headers.iter().map(|(k, v)| json!([k, v])).collect();
                assert_eq!(
                    json!({"url": sent.url, "method": sent.method, "headers": headers, "body": sent.body, "keepalive": sent.keepalive}),
                    *req,
                    "{ctx}: the request"
                );
                let res = &rec["res"];
                let answer = Answer {
                    status: res["status"].as_u64().unwrap() as u16,
                    headers: res["headers"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|h| (h[0].as_str().unwrap().to_string(), h[1].as_str().unwrap().to_string()))
                        .collect(),
                    body: (!res["body"].is_null()).then(|| res["body"].clone()),
                };
                last_answer = account.answered(&call, &answer, wall0 + at, &mut no_rand);
            }
            "account-ret" => {
                assert_eq!(num(&last_answer), num(&rec["ret"]), "{ctx}: the call's answer");
                if str_of(rec, "name") == "Ada: sign in" {
                    signed_in = Some(rec["ret"]["data"].clone());
                }
            }
            "relay" => {
                let step = &rec["step"];
                hooks.set(&rec["hooks"]);
                *wall.lock().unwrap() = wall0 + at;
                let sock = step["sock"].as_u64().unwrap_or(0);
                let ret: Value = match str_of(step, "op") {
                    "join" => {
                        relay.join(str_of(step, "room"), step.get("pose").cloned(), at);
                        Value::Null
                    }
                    "leave" => {
                        relay.leave(at);
                        Value::Null
                    }
                    "tick" => {
                        relay.tick(at);
                        Value::Null
                    }
                    // the step words (src/net/stepSay.js `jp`, `tv`) are the session's own: the page told it each placement
                    "pose" => json!(relay.send_pose(step["pose"].clone(), at)),
                    "chat" => json!(relay.send_chat(str_of(step, "text"), step["ch"].as_str(), false, at)),
                    // a pickup changed the place's memory: the room's host publishes it (src/scenes/world.js worldPublish)
                    "world" => json!(publisher.publish(&mut relay, Some(&step["data"]), at, false)),
                    "sopen" => {
                        relay.on_open(sock, at);
                        Value::Null
                    }
                    "msg" => {
                        relay.on_message(sock, str_of(step, "data"), at);
                        Value::Null
                    }
                    "close" => {
                        let code = step["code"].as_u64().unwrap() as u16;
                        relay.on_close(sock, code, str_of(step, "reason"), at);
                        Value::Null
                    }
                    op => panic!("{ctx}: unknown relay step {op}"),
                };
                let mut out = Vec::new();
                let mut minted = 0;
                loop {
                    let effects = relay.take_effects();
                    if effects.is_empty() {
                        break;
                    }
                    for e in effects {
                        match e {
                            Effect::Open { sock, url } => out.push(json!({"op": "open", "sock": sock, "url": url})),
                            Effect::Send { sock, text } => out.push(json!({"op": "send", "sock": sock, "text": text})),
                            Effect::Close { sock, code, reason } => {
                                out.push(json!({"op": "close", "sock": sock, "code": code, "reason": reason}))
                            }
                            Effect::Opened { room, tok } => out.push(json!({"op": "opened", "room": room, "tok": tok})),
                            Effect::Unopened { room, tok } => {
                                out.push(json!({"op": "unopened", "room": room, "tok": tok}))
                            }
                            Effect::Mint { sock, room } => {
                                let (tok, why) = mint_answer(&rec["out"], minted);
                                minted += 1;
                                out.push(json!({"op": "mint", "room": room, "tok": tok, "why": why}));
                                relay.on_minted(sock, tok, why, at);
                            }
                        }
                    }
                }
                let mut told = Vec::new();
                for e in relay.take_events() {
                    world.heard_relay(&e);
                    match e {
                        Event::Chat(line) => {
                            chat_heard.push(line.clone());
                            told.push(json!({"ev": "chat", "line": line}));
                        }
                        Event::Host { id, mine } => told.push(json!({"ev": "host", "id": id, "mine": mine})),
                        Event::Law { kind, value } => told.push(json!({"ev": "law", "kind": kind, "value": value})),
                        _ => {}
                    }
                }
                assert_eq!(num(&json!(out)), num(&rec["out"]), "{ctx}: frames");
                assert_eq!(num(&json!(told)), num(&rec["told"]), "{ctx}: told");
                assert_eq!(num(&relay_state(&relay)), num(&rec["state"]), "{ctx}: state");
                if !rec["ret"].is_null() {
                    assert_eq!(ret, rec["ret"], "{ctx}: answer");
                }
                hooks.set(&Value::Null);
            }
            "gs-made" => {
                let mut g = GsSession::new(str_of(rec, "url"), false, gs_rand.take().expect("one seat"));
                g.set_minter(Box::new(hooks.clone()));
                gs = Some(g);
            }
            "gs" => {
                let g = gs.as_mut().unwrap_or_else(|| panic!("{ctx}: a seat before the JS made one"));
                let step = &rec["step"];
                hooks.set(&rec["hooks"]);
                let c = &rec["ctx"];
                // the relay's part of the pump read off the session, as the JS's gsSession reads it
                let pump = PumpContext::from_relay(
                    &relay,
                    Some(RoomFrame { at: Some([0.0; 3]), turn: None }),
                    false,
                    (wall0 + at) / 1000.0,
                );
                let recorded_pass = c["pass"]
                    .as_object()
                    .map(|p| (p["room"].as_str().unwrap().to_string(), p["pass"].as_str().unwrap().to_string()));
                assert_eq!(
                    (pump.room.as_deref(), pump.id.as_deref(), &pump.pass, pump.wall_s),
                    (c["room"].as_str(), c["id"].as_str(), &recorded_pass, c["wallS"].as_f64().unwrap()),
                    "{ctx}: the pump's relay part"
                );
                let sock = step["sock"].as_u64().unwrap_or(0);
                match str_of(step, "op") {
                    "update" => {
                        assert!(g.before_update(pump.frame.as_ref()).is_none(), "{ctx}: no fix to stand");
                        // the window's intents: the keys held, the look, a jump's one press
                        let (yaw, pitch) = (step["yaw"].as_f64().unwrap(), step["pitch"].as_f64().unwrap());
                        let mut intents = vec![
                            Intent::Move(keys_of(&step["keys"])),
                            Intent::Look { yaw: yaw as f32, pitch: pitch as f32 },
                        ];
                        if step["jump"].as_bool().unwrap_or(false) {
                            intents.push(Intent::Jump);
                        }
                        let dt = step["dt"].as_f64().unwrap();
                        world.tick(dt, &intents);
                        let input = world.motor_input();
                        let mine = json!({
                            "forward": input.forward, "strafe": input.strafe, "run": input.run, "back": input.back,
                            "jump": input.jump, "up": input.up, "down": input.down, "crouch": input.crouch,
                        });
                        assert_eq!(num(&mine), num(&step["input"]), "{ctx}: the intents are the JS's motor input");
                        assert_eq!(world.look(), (yaw, pitch), "{ctx}: the look");
                        let a = &rec["after"];
                        let report = MotorReport {
                            pos: xyz(&a["pos"]),
                            jumped: a["jumped"].as_bool().unwrap(),
                            acc: a["acc"].as_f64().unwrap(),
                            water: a["water"].as_f64(),
                            unmodelled: a["unmodelled"].as_bool().unwrap(),
                            world: None,
                        };
                        let look = WearNow { now: at, look: &bare };
                        g.after_update_with(at, dt, &input, yaw, pitch, &report, &pump, &mut |gs| {
                            wear.pump(&look, &mut |f| gs.send_frame(f))
                        });
                        world.heard_motor(&report);
                    }
                    "sopen" => g.on_open(sock, &hello),
                    "msg" => g.on_message(sock, str_of(step, "data")),
                    "close" => g.on_close(sock, step["code"].as_u64().unwrap() as u16, at),
                    op => panic!("{ctx}: unknown game server step {op}"),
                }
                let mut out = Vec::new();
                let mut minted = 0;
                for pass in 0..2 {
                    for e in g.take_events() {
                        match e {
                            GsEvent::Welcome(_) => wear.welcome(),
                            GsEvent::Stopped => wear.stop(),
                            _ => {}
                        }
                    }
                    if pass == 1 {
                        break;
                    }
                    loop {
                        let effects = g.take_effects();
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
                                GsEffect::Close { sock, code, reason } => {
                                    out.push(json!({"op": "close", "sock": sock, "code": code, "reason": reason}))
                                }
                                GsEffect::Opened { tok } => out.push(json!({"op": "opened", "room": "gs", "tok": tok})),
                                GsEffect::AskGsPass => out.push(json!({"op": "askGsPass"})),
                                GsEffect::Mint { room } => {
                                    let (tok, why) = mint_answer(&rec["out"], minted);
                                    minted += 1;
                                    out.push(json!({"op": "mint", "room": "gs", "tok": tok, "why": why}));
                                    // the seat reads the minter's hold itself, only for a mint that failed
                                    g.on_minted_by(&room, tok, &pump, at);
                                }
                            }
                        }
                    }
                }
                assert_eq!(num(&json!(out)), num(&rec["out"]), "{ctx}: frames");
                assert_eq!(gs_state(g), rec["state"], "{ctx}: state");
                hooks.set(&Value::Null);
            }
            "checkpoint" => {
                let js = &rec["js"];
                assert_eq!(num(&relay_state(&relay)), num(&js["relay"]), "{ctx}: the relay session");
                assert_eq!(gs.as_ref().map(gs_state).unwrap_or(Value::Null), js["gs"], "{ctx}: the seat");
                assert_eq!(num(&json!(chat_heard)), num(&js["chat"]), "{ctx}: the chat heard");
                let eye = world.view().pose.eye;
                let pos = xyz(&js["pos"]);
                assert_eq!(eye, pos.map(|c| c as f32), "{ctx}: NetWorld's eye is the motor's place");
                for e in world.drain_events() {
                    if let ViewEvent::Notice(n) = e {
                        notices.push(n);
                    }
                }
                let want: Vec<String> = chat_heard
                    .iter()
                    .filter_map(|l| {
                        let (name, text) = (str_of(l, "name"), l["text"].as_str()?);
                        Some(if name.is_empty() { text.to_string() } else { format!("{name}: {text}") })
                    })
                    .collect();
                assert_eq!(notices, want, "{ctx}: the HUD's notices are the lines heard");
                if let Some(s) = js["session"].as_object() {
                    let who = signed_in.as_ref().expect("signed in before a session is kept");
                    assert_eq!(
                        (&s["id"], &s["name"], &s["kind"]),
                        (&who["id"], &who["name"], &who["kind"]),
                        "{ctx}: the session"
                    );
                }
            }
            other => panic!("{ctx}: unknown record {other}"),
        }
    }
    assert_eq!(*relay_drawn.lock().unwrap(), meta["rands"]["relay"].as_array().unwrap().len(), "every relay draw");
    assert_eq!(*gs_drawn.lock().unwrap(), meta["rands"]["gs"].as_array().unwrap().len(), "every seat draw");
    // the recording holds a whole session: sign-in, the seat, a walk and the checkpoints
    for (w, min) in [("account", 4), ("relay", 50), ("gs", 50), ("checkpoint", 5)] {
        assert!(seen.get(w).copied().unwrap_or(0) >= min, "the recording holds {min}+ {w} records: {seen:?}");
    }
    assert!(shop_looked, "the shop look went through dfo-net's acts");
}
