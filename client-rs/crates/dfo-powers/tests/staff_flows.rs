//! Holds the staff tools' flows to the JS: conformance/fixtures/powers/staff_flows.json, written by
//! conformance/powers/staff_flows.mjs. Each case is a script the JS factories ran with fake links and services; the
//! Rust state machines replay it, playing the host's part, and must make the same calls in the same order.

mod common;

use common::{cases, check, f};
use serde_json::{json, Map, Value};

use dfo_powers::staff::{
    chat::{ChatOut, StaffChat},
    follow::id_ok,
    hook::{door_word, DoorWord, FollowHook, HookPose, RelinkGap, Tags},
    map::StaffMap,
    messages::{MsgOut, StaffMessages},
    places, private_report as pr,
    report_law::ReportContext,
    teleport::{self as tp, FollowStep, FollowTp, StaffTeleportClient, TpOut},
};

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn to(v: impl serde::Serialize) -> Value {
    serde_json::to_value(v).unwrap()
}
fn steps(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap()
}
fn num_or_nan(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn chat(script: &[Value], refusals: &Value) -> Value {
    let mut c = StaffChat::default();
    let mut ev = Vec::new();
    for (k, st) in script.iter().enumerate() {
        ev.push(json!(["step", k]));
        let now = f(&st[1]);
        let outs = match s(&st[0]) {
            "frozen" => c.heard_frozen(f(&st[2]), now),
            "nudge" => c.heard_nudge(now),
            "say" => c.say(s(&st[2])),
            "tick" => c.tick(now),
            "copied" => {
                c.copied = true;
                vec![ChatOut::Shown(true)]
            }
            "read" => c.read_done(Some(&st[2]), "Me", now),
            "sent" => c.said(Some(&st[2]), |w| s(&refusals[w]).to_string(), now),
            other => panic!("{other}"),
        };
        for o in outs {
            ev.push(match o {
                ChatOut::Push(v) => json!(["push", v]),
                ChatOut::Shown(b) => json!(["shown", b]),
                ChatOut::Select => json!(["select"]),
                ChatOut::Read { after } => json!(["read", after]),
                ChatOut::Send(t) => json!(["send", t]),
                ChatOut::Nudge(id) => json!(["nudge", id]),
                ChatOut::Frozen { until, reason, invite } => {
                    json!(["frozen", { "until": until, "reason": reason, "invite": invite }])
                }
            });
        }
    }
    Value::Array(ev)
}

fn messages(script: &[Value]) -> Value {
    let mut m = StaffMessages::default();
    let (mut ev, mut shown) = (Vec::new(), Vec::<String>::new());
    let mut session = true;
    for (k, st) in script.iter().enumerate() {
        ev.push(json!(["step", k]));
        let now = f(&st[1]);
        let outs = match s(&st[0]) {
            "heard" => m.heard(&st[2], session, now),
            "session" => {
                session = st[2] == true;
                vec![]
            }
            "answer" => m.asked(&st[2], session, now),
            "ok" => {
                let id = shown.remove(0);
                let mut o = m.ok_pressed(&id, session);
                o.extend(m.ok_said(session, now));
                o
            }
            "fire" => m.timer_fired(session, now),
            other => panic!("{other}"),
        };
        // the box shown by `ok` comes before the ask its OK makes, as in the JS
        for o in outs {
            match o {
                MsgOut::Ask => ev.push(json!(["ask"])),
                MsgOut::Wait(ms) => ev.push(json!(["wait", ms])),
                MsgOut::Copy(v) => {
                    ev.push(json!(["copy", v]));
                    ev.push(json!(["shown", true]));
                }
                MsgOut::Show(msg) => {
                    shown.push(msg.id.clone());
                    ev.push(json!(["show", msg.from, msg.text]));
                }
                MsgOut::SayOk(id) => ev.push(json!(["sayOk", id])),
            }
        }
    }
    let list: Vec<Value> =
        m.list().iter().map(|x| json!({ "id": x.id, "from": x.from, "text": x.text, "at": x.at })).collect();
    ev.push(json!(["list", list]));
    Value::Array(ev)
}

fn map(script: &[Value]) -> Value {
    let mut m = StaffMap::default();
    let mut ev = Vec::new();
    let (mut status, mut ever) = ("open".to_string(), false);
    let tag = |v: Value| {
        let mut v = v;
        v["dfoStaff"] = json!("map");
        v
    };
    for (k, st) in script.iter().enumerate() {
        ev.push(json!(["step", k]));
        let now = f(&st[1]);
        let outs = match s(&st[0]) {
            "pick" => m.pick(&st[2], st[3] == true),
            "relink" => m.relink(st[2] == true),
            "welcome" if ever => {
                m.welcome(steps(&st[2]), now);
                vec![]
            }
            "trav" if ever => {
                m.traveller(&st[2], now);
                vec![]
            }
            "left" if ever => {
                m.left(s(&st[2]));
                vec![]
            }
            "mint" if ever => {
                m.minted(s(&st[2]) != "shown");
                vec![]
            }
            "status" => {
                status = s(&st[2]).into();
                vec![]
            }
            "tick" => {
                if let Some(a) = m.tick(now, Some(&status)) {
                    ev.push(json!(["post", tag(to(a))]));
                }
                vec![]
            }
            _ => vec![],
        };
        for o in outs {
            ev.push(match o {
                dfo_powers::staff::map::MapOut::Close => json!(["leave"]),
                dfo_powers::staff::map::MapOut::Open(room) => {
                    ever = true;
                    json!(["join", room])
                }
            });
        }
    }
    let last = script.last().map_or(0.0, |st| f(&st[1]));
    ev.push(json!(["answer", tag(to(m.answer(last, Some(&status))))]));
    Value::Array(ev)
}

fn tp_outs(ev: &mut Vec<Value>, tickets: &mut Vec<Value>, outs: Vec<TpOut>) {
    for o in outs {
        ev.push(match o {
            TpOut::Send(v) => json!(["send", v]),
            TpOut::Land { ticket, dest } => {
                tickets.push(ticket);
                json!(["land", dest])
            }
            TpOut::Settle { result: Ok(v), .. } => json!(["ok", v]),
            TpOut::Settle { result: Err(e), .. } => json!(["err", e]),
        });
    }
}

fn tp_client(can_land: bool, script: &[Value]) -> Value {
    let mut c = StaffTeleportClient::new(can_land);
    let (mut ev, mut tickets) = (Vec::new(), Vec::new());
    let capture_dest =
        json!({ "kind": "exterior", "pixel": { "x": 10, "y": 20 }, "pos": [1, 2, 3], "yaw": 0, "pitch": 0 });
    for (k, st) in script.iter().enumerate() {
        ev.push(json!(["step", k]));
        let now = f(&st[1]);
        let mut sent = Vec::new();
        let target = |v: &Value| v.as_object().cloned().unwrap_or_default();
        match s(&st[0]) {
            "ask" | "pull" => {
                let ok = if s(&st[0]) == "ask" { st[3] == true } else { st[4] == true };
                let send = |v: &Value| {
                    sent.push(json!(["send", v]));
                    ok
                };
                let r = if s(&st[0]) == "ask" {
                    c.ask(&target(&st[2]), now, send)
                } else {
                    c.pull(&target(&st[2]), &st[3], now, send)
                };
                ev.append(&mut sent);
                if let Err(e) = r {
                    ev.push(json!(["err", e]));
                }
            }
            "recv" => {
                let throw = st[3] == "throw";
                let outs = c.receive(&st[2], || {
                    if throw {
                        Err(())
                    } else {
                        let mut m = Map::new();
                        m.insert("dest".into(), capture_dest.clone());
                        Ok(m)
                    }
                });
                tp_outs(&mut ev, &mut tickets, outs);
            }
            "cancel" => tp_outs(&mut ev, &mut tickets, c.cancel().into_iter().collect()),
            "time" => tp_outs(&mut ev, &mut tickets, c.tick(now).into_iter().collect()),
            "landed" => {
                let Some(ticket) = (!tickets.is_empty()).then(|| tickets.remove(0)) else {
                    ev.push(json!(["no landing"]));
                    continue;
                };
                let err = if st[2] == "throw" { Some("unavailable") } else { st[2]["error"].as_str() };
                ev.push(json!(["send", c.landed(&ticket, err)]));
            }
            other => panic!("{other}"),
        }
    }
    Value::Array(ev)
}

fn follow_tp(answers: &[Value], allowed: &[Value]) -> Value {
    let mut ev = Vec::new();
    let (mut ft, mut step) = FollowTp::begin("Ann");
    let mut asked = 0;
    loop {
        step = match step {
            FollowStep::Ask(t) => {
                ev.push(json!(["ask", t]));
                let a = answers[asked].clone();
                let al = allowed[asked] == true;
                asked += 1;
                ft.answer(a, al)
            }
            FollowStep::Prepare(d) => {
                ev.push(json!(["prepare", tp::staff_destination_key(&d)]));
                ft.prepared()
            }
            FollowStep::Place { dest, answer } => {
                ev.push(json!(["place", tp::staff_destination_key(&dest)]));
                ev.push(json!(["done", answer]));
                break;
            }
            FollowStep::Done(a) => {
                ev.push(json!(["done", a]));
                break;
            }
            FollowStep::Fail(m) => {
                ev.push(json!(["fail", m]));
                break;
            }
        };
    }
    Value::Array(ev)
}

#[derive(PartialEq)]
enum Timer {
    Relink,
    Token,
}

fn door(relink: bool, pilot: bool, pull: bool, script: &[Value]) -> Value {
    let mut ev = Vec::new();
    let (mut panel, mut tags, mut gap, mut timers): (bool, Option<Tags>, RelinkGap, Vec<Timer>) =
        (false, None, RelinkGap::default(), Vec::new());
    for (k, st) in script.iter().enumerate() {
        ev.push(json!(["step", k]));
        let (now, m) = (f(&st[0]), &st[1]);
        let fire = st[2] == true || st[2].as_f64().is_some_and(|n| n != 0.0);
        if fire && !timers.is_empty() && timers.remove(0) == Timer::Relink {
            gap.fire(now);
            ev.push(json!(["relink"]));
        }
        let token_msg = m.get("dfoStaff") == Some(&json!("token"));
        if token_msg {
            ev.push(json!(["wait", 5000]));
            timers.push(Timer::Token);
            ev.push(json!(["post", { "dfoStaff": "token", "sub": "acct1", "room": "room1" }]));
        }
        let mut tok = json!("pending");
        let word = door_word(m, relink, pilot, pull);
        if word.as_ref().is_some_and(DoorWord::marks_panel) {
            panel = true;
        }
        match word {
            None => {}
            Some(DoorWord::Hello) => ev.push(json!(["post", { "dfoStaff": "hook", "v": 1 }])),
            Some(DoorWord::Follow(sub)) => ev.push(json!(["follow", sub])),
            Some(DoorWord::Unlock) => ev.push(json!(["unlock"])),
            Some(DoorWord::Relink) => match gap.ask(now) {
                Some(0.0) => ev.push(json!(["relink"])),
                Some(ms) => {
                    ev.push(json!(["wait", ms]));
                    timers.push(Timer::Relink);
                }
                None => {}
            },
            Some(DoorWord::Token { sub, room, tok: t }) => {
                if format!("{sub}|{room}") == "acct1|room1" {
                    tok = json!(t);
                }
            }
            Some(DoorWord::Tags(t)) => tags = t.or(tags),
            Some(DoorWord::Map(r)) => ev.push(json!(["pick", r])),
            Some(DoorWord::Regions) => ev.push(json!(["post", { "dfoStaff": "regions", "names": ["A", "B"] }])),
            Some(DoorWord::Places(r)) => {
                let mut a = to(places::staff_places(None, num_or_nan(&r)));
                a["dfoStaff"] = json!("places");
                ev.push(json!(["post", a]));
            }
            Some(DoorWord::Here) => {
                let mut a = to(places::staff_here(None, None));
                a["dfoStaff"] = json!("here");
                ev.push(json!(["post", a]));
            }
            Some(DoorWord::Pilot(v)) => ev.push(json!(["pilot", v])),
            Some(DoorWord::Pull(sub)) => ev.push(json!(["pull", sub])),
        }
        if token_msg {
            ev.push(json!(["tok", tok]));
        }
        ev.push(json!(["panel", panel, to(&tags)]));
    }
    Value::Array(ev)
}

fn follow_hook(script: &[Value]) -> Value {
    let mut h = FollowHook::default();
    let mut ev = Vec::new();
    let (mut main_on, mut hub, mut eye, mut eye_room) = (true, false, false, None::<String>);
    let mut peer: Option<(HookPose, String, String)> = None;
    let pose_of = |v: &Value| HookPose {
        x: f(&v["x"]),
        y: f(&v["y"]),
        z: f(&v["z"]),
        yaw: f(&v["yaw"]),
        pitch: f(&v["pitch"]),
        mv: f(&v["mv"]),
    };
    let close = |ev: &mut Vec<Value>, hub: &mut bool, eye: &mut bool, eye_room: &mut Option<String>| {
        if *eye {
            ev.push(json!(["leaveEye"]));
        }
        *hub = false;
        *eye = false;
        *eye_room = None;
    };
    for (k, st) in script.iter().enumerate() {
        ev.push(json!(["step", k]));
        let welcomed = eye && eye_room.is_some();
        match s(&st[0]) {
            "follow" => {
                let sub = s(&st[1]);
                if id_ok(sub) && h.target() != Some(sub) {
                    close(&mut ev, &mut hub, &mut eye, &mut eye_room);
                }
                h.follow(&st[1], st.get(2).filter(|v| !v.is_null()));
            }
            "unlock" => {
                close(&mut ev, &mut hub, &mut eye, &mut eye_room);
                h.unlock();
            }
            "on" | "gone" | "out" => h.heard(&json!({ "k": st[0], "sub": st[1] }), welcomed),
            "note" => h.heard(&json!({ "k": "note", "sub": st[1], "p": st[2] }), welcomed),
            "in" => {
                let mut f = json!({ "k": "in", "sub": st[1], "room": st[2] });
                if !st[3].is_null() {
                    f["ly"] = st[3].clone();
                }
                if !st[4].is_null() {
                    f["id"] = st[4].clone();
                }
                h.heard(&f, welcomed);
            }
            "see" => {
                if eye {
                    peer = (!st[1].is_null()).then(|| (pose_of(&st[1]), s(&st[2]).to_string(), s(&st[3]).to_string()));
                }
            }
            "main" => main_on = st[1] == true,
            "tick" => {
                if h.target().is_none() || !main_on {
                    if hub || eye {
                        close(&mut ev, &mut hub, &mut eye, &mut eye_room);
                        h.links_closed();
                    }
                } else {
                    hub = true;
                    let seen = if eye {
                        peer.as_ref().filter(|(_, sub, id)| h.is_target(Some(sub), Some(id))).map(|(p, _, _)| *p)
                    } else {
                        None
                    };
                    if let Some(fr) = h.frame(seen, if eye { eye_room.as_deref() } else { None }) {
                        if !eye {
                            eye = true;
                            peer = None;
                        }
                        if eye_room.as_deref() != Some(fr.want.as_str()) {
                            ev.push(json!(["join", fr.want, to(fr.at), h.layer()]));
                            eye_room = Some(fr.want);
                        } else if let Some(at) = fr.at {
                            ev.push(json!(["pose", to(at)]));
                        }
                    }
                }
            }
            other => panic!("{other}"),
        }
        if !eye {
            peer = None;
        }
        ev.push(json!(["state", h.locked(), h.target(), h.room(), h.place()]));
    }
    Value::Array(ev)
}

fn desk(script: &[Value], js: &Value) -> Value {
    // the service's answers, in the order the JS desk asked
    let mut answers: Vec<Value> =
        js.as_array().unwrap().iter().filter(|e| e[0] == "call").map(|e| e[3].clone()).rev().collect();
    let mut d = pr::ReportDesk::default();
    let mut ev = Vec::new();
    let mut secret: Option<String> = Some("sec1".into());
    let mut mint = 0;
    let ctx = ReportContext { app: Some("browser".into()), ..Default::default() };
    let mut call = |ev: &mut Vec<Value>, path: &str, c: &pr::DeskCall| -> Value {
        let a = answers.pop().expect("an answer for every call");
        ev.push(json!(["call", path, c.body, a]));
        a
    };
    let counts = |ev: &mut Vec<Value>, c: Option<pr::Counts>| {
        if let Some(c) = c {
            ev.push(json!(["counts", { "unread": c.unread, "open": c.open }]));
        }
    };
    for (k, st) in script.iter().enumerate() {
        ev.push(json!(["step", k, st[0]]));
        let sec = secret.clone();
        let sec = sec.as_deref();
        let out = match s(&st[0]) {
            "draft" => {
                let p = &st[1];
                d.set_draft(p.get("kind").cloned(), p.get("subject").cloned(), p.get("body").cloned());
                Value::Null
            }
            "secret" => {
                secret = st[1].as_str().map(str::to_string);
                Value::Null
            }
            "send" => match d.send(
                sec,
                || {
                    mint += 1;
                    format!("rid{mint}xxxxxxx")
                },
                Some(ctx.clone()),
            ) {
                Err(o) => o,
                Ok(c) => {
                    let a = call(&mut ev, "/v1/report/send", &c);
                    let (o, look) = d.send_done(&c, &a, sec);
                    if look {
                        if let Ok(Some(mut c)) = d.load_mine(sec) {
                            loop {
                                let a = call(&mut ev, "/v1/report/mine", &c);
                                match d.mine_done(&c, &a, sec) {
                                    (_, Some(next)) => c = next,
                                    _ => break,
                                }
                            }
                        }
                    }
                    o
                }
            },
            "mine" => match d.load_mine(sec) {
                Err(o) => o,
                Ok(None) => json!({ "ok": true }),
                Ok(Some(mut c)) => loop {
                    let a = call(&mut ev, "/v1/report/mine", &c);
                    match d.mine_done(&c, &a, sec) {
                        (_, Some(next)) => c = next,
                        (o, None) => break o,
                    }
                },
            },
            "inbox" => match d.load_inbox(st[1] == "closed", st[2] == true, sec) {
                Err(o) => o,
                Ok(c) => {
                    let a = call(&mut ev, "/v1/report/inbox", &c);
                    let (o, cs) = d.inbox_done(&c, &a, sec);
                    counts(&mut ev, cs);
                    o
                }
            },
            "open" => match d.open(s(&st[1]), sec) {
                Err(o) => o,
                Ok(c) => {
                    let a = call(&mut ev, "/v1/report/read", &c);
                    let (o, cs) = d.open_done(&c, &a, sec);
                    counts(&mut ev, cs);
                    o
                }
            },
            "close" => match d.close(s(&st[1]), s(&st[2]), sec) {
                Err(o) => o,
                Ok(c) => {
                    let a = call(&mut ev, "/v1/report/close", &c);
                    let o = d.close_done(&c, &a, sec);
                    if o["ok"] == true {
                        let open = d.load_inbox(false, false, sec);
                        let closed = d.inbox.closed.is_some().then(|| d.load_inbox(true, false, sec));
                        let mut looks = Vec::new();
                        for c in [Some(open), closed].into_iter().flatten().flatten() {
                            let a = call(&mut ev, "/v1/report/inbox", &c);
                            looks.push((c, a));
                        }
                        for (c, a) in looks {
                            let (_, cs) = d.inbox_done(&c, &a, sec);
                            counts(&mut ev, cs);
                        }
                        d.close_over(s(&st[1]));
                    }
                    o
                }
            },
            other => panic!("{other}"),
        };
        ev.push(json!(["out", out]));
        let draft = json!({ "kind": d.draft.kind, "subject": d.draft.subject, "body": d.draft.body });
        let opened: Vec<Value> = d.opened.iter().map(|(k, w)| json!([k, w])).collect();
        ev.push(json!(["desk", {
            "draft": draft, "mine": d.mine, "mineError": d.mine_error,
            "inbox": { "open": d.inbox.open, "closed": d.inbox.closed },
            "inboxMore": { "open": d.inbox_more.0, "closed": d.inbox_more.1 }, "inboxError": d.inbox_error,
            "counts": { "unread": d.counts.unread, "open": d.counts.open }, "opened": opened,
            "lastSend": d.last_send, "closing": d.closing, "sending": d.sending,
        }]));
    }
    Value::Array(ev)
}

#[test]
fn staff_flows_match_the_js() {
    let all = cases("staff_flows.json");
    let refusals = all.iter().find(|c| c[0] == "refusals").unwrap()[2].clone();
    let by_args: std::collections::HashMap<String, Value> =
        all.iter().filter(|c| c[0] == "desk").map(|c| (c[1].to_string(), c[2].clone())).collect();
    check("staff_flows.json", 400, |name, a| match name {
        "refusals" => refusals.clone(),
        "chat" => chat(steps(&a[0]), &refusals),
        "messages" => messages(steps(&a[0])),
        "map" => map(steps(&a[0])),
        "tpClient" => tp_client(a[0] == true, steps(&a[1])),
        "followTp" => follow_tp(steps(&a[0]), steps(&a[1])),
        "door" => door(a[0] == true, a[1] == true, a[2] == true, steps(&a[3])),
        "followHook" => follow_hook(steps(&a[0])),
        "desk" => desk(steps(&a[0]), &by_args[&Value::Array(a.to_vec()).to_string()]),
        other => panic!("no Rust flow for {other}"),
    });
}
