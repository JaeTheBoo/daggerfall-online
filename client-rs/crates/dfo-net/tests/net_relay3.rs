//! The relay session's feature half held to the JS: every scenario `conformance/net.relay3.mjs` recorded off the real
//! OnlineSession (fixtures/net/relay3.json) - each kind of room hearing every sample feature frame, every feature
//! send, the held renown, guild and home orders, the grant, the overworld and the siege pass - replayed step by step.

use dfo_net::relay::{Effect, Event, RelayConfig, RelaySession};
use dfo_net::wave::ReconnectWave;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/net/relay3.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/net.relay3.mjs)", p.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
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

fn state(r: &RelaySession, now: f64) -> Value {
    let o = &r.orders;
    json!({
        "status": r.status.as_str(), "room": r.room, "roomCount": r.room_count, "grantMode": r.grant_mode,
        "liveEvent": r.heard.live_event, "gt": r.heard.gt, "lv": o.lv,
        "held": r.held_renown(now).map(|(order, lv)| json!({"order": order, "lv": lv})),
        "found": o.hub_found.as_ref().map(|(q, l, _)| json!([q, l])),
        "online": o.hub_online.keys().collect::<Vec<_>>(), "guild": o.guild_online.keys().collect::<Vec<_>>(),
        "grants": r.heard.grant_senders.iter().collect::<Vec<_>>(),
        "peers": r.peers.values().map(|p| json!([p.id, p.lv, p.gt])).collect::<Vec<_>>(),
        "sent": r.stats.sent, "received": r.stats.received, "chatsDropped": r.stats.chats_dropped,
    })
}

fn opt_str(v: &Value) -> Option<&str> {
    v.as_str()
}

/// One `call` step: the JS method by name, its arguments as the JS took them.
fn call(r: &mut RelaySession, f: &str, a: &[Value], at: f64) -> Value {
    let arg = |i: usize| a.get(i).cloned().unwrap_or(Value::Null);
    let st = |i: usize| a.get(i).and_then(Value::as_str).unwrap_or("").to_string();
    let cell = |i: usize| a.get(i).and_then(Value::as_str).map(str::to_string);
    let opt = |i: usize, k: &str| {
        a.get(i)
            .and_then(|o| o.get(k))
            .cloned()
            .unwrap_or(Value::Null)
    };
    let b = |x: bool| json!(x);
    match f {
        "sendFoes" => b(r.send_foes(&arg(0), at)),
        "sendOwnFoes" => b(r.send_own_foes(&arg(0), at)),
        "sendPark" => r
            .send_park(&arg(0), cell(1).as_deref(), at)
            .map_or(json!(false), |w| json!(w)),
        "sendCaravan" => b(r.send_caravan(&arg(0), at)),
        "sendHit" => b(r.send_hit(&arg(0), at)),
        "sendTrade" => b(r.send_directed("trade", &arg(0), at)),
        "sendCast" => b(r.send_directed("cast", &arg(0), at)),
        "sendCard" => b(r.send_directed("card", &arg(0), at)),
        "sendPage" => b(r.send_directed("page", &arg(0), at)),
        "sendWed" => b(r.send_directed("wed", &arg(0), at)),
        "sendDuel" => b(r.send_duel(&arg(0), opt_str(&opt(1, "room")), at)),
        "sendVit" => b(r.send_vit(&arg(0), at)),
        "sendWild" => b(r.send_wild(&arg(0), opt_str(&opt(1, "room")), at)),
        "setWildZone" => {
            let z = arg(0).as_i64().unwrap_or(0);
            r.set_wild_zone(
                z,
                arg(1).as_bool().unwrap_or(false),
                arg(2).as_bool().unwrap_or(false),
                at,
            );
            Value::Null
        }
        "setWildFlag" => {
            r.set_wild_flag(arg(0).as_bool().unwrap_or(false), at);
            Value::Null
        }
        "sendWdun" => b(r.send_wdun(&arg(0), at)),
        "sendArena" => b(r.send_arena(&arg(0), at)),
        "sendGate" => b(r.send_gate(&arg(0), at)),
        "sendSiege" => b(r.send_siege(&arg(0), at)),
        "sendRaid" => b(r.send_raid(&arg(0), cell(1).as_deref(), at)),
        "sendSerpent" => b(r.send_serpent(&arg(0), cell(1).as_deref(), at)),
        "sendSerpentSite" => b(r.send_serpent_site(
            &arg(0),
            arg(1).as_f64().unwrap_or(f64::NAN),
            arg(2).as_f64().unwrap_or(f64::NAN),
            &arg(3),
            at,
        )),
        "serpentReady" => b(r.serpent_ready(cell(0).as_deref())),
        "dragonReady" => b(r.dragon_ready(cell(0).as_deref())),
        "starReady" => b(r.star_ready(cell(0).as_deref())),
        "sendDragon" => b(r.send_dragon(&arg(0), cell(1).as_deref(), at)),
        "sendRite" => b(r.send_rite(&arg(0), cell(1).as_deref(), at)),
        "sendStar" => b(r.send_star(&arg(0), cell(1).as_deref(), at)),
        "sendDelve" => b(r.send_delve(&arg(0), at)),
        "delveReady" => b(r.delve_ready()),
        "sayWhere" => b(r.say_where(at)),
        "sendSdFound" => b(r.send_sd_found(&arg(0), cell(1).as_deref(), at)),
        "sendSdTurn" => b(r.send_sd_turn(&arg(0), &arg(1), at)),
        "sendSdRaise" => b(r.send_sd_raise(&arg(0), at)),
        "sendSdSpent" => b(r.send_sd_spent(&arg(0), at)),
        "sendSdIn" => b(r.send_sd_in(&arg(0), at)),
        "sendSdBlow" => b(r.send_sd_blow(&st(0), &arg(1), at)),
        "sendKetchSpent" => b(r.send_ketch_spent(&arg(0), at)),
        "sendKetch" => b(r.send_ketch(&st(0), &arg(1), at)),
        "egSiteOk" => b(r.eg_site_ok(a.first())),
        "sendEg" => b(r.send_eg(&st(0), &arg(1), at)),
        "sendRaidTowns" => b(r.send_raid_towns(&arg(0), &st(1), at)),
        "sendGrant" => b(r.send_grant(&arg(0), at)),
        "sendOverworld" => {
            let p = arg(1);
            json!(r.send_overworld(&st(0), &p, at))
        }
        "sendGateSpent" => b(r.send_gate_spent(&arg(0), at)),
        "sendGateSite" => b(r.send_gate_site(&arg(0), &arg(1), &arg(2), &arg(3), at)),
        "sendAct" => b(r.send_act(&arg(0), at)),
        "askGsPass" => b(r.ask_gs_pass(at)),
        "reachesPeer" => b(r.reaches_peer(&st(0))),
        "wildCollectAt" => b(r.wild_collect_at(&st(0))),
        "heldRooms" => json!(r.held_rooms()),
        "sendWorld" => b(r.send_world(&arg(0), false, at)),
        "sendRoll" => b(r.send_roll(&arg(0), opt_str(&opt(1, "ch")), at)),
        "sendGuildOrder" => b(r.send_guild_order(&st(0), at)),
        "sendGuildOut" => b(r.send_guild_out(&st(0), at)),
        "sendHomeOrder" => b(r.send_home_order(&st(0), at)),
        "sendRenownOrder" => b(r.send_renown_order(&st(0), &arg(1), at)),
        "heldRenown" => r
            .held_renown(at)
            .map_or(Value::Null, |(order, lv)| json!({"order": order, "lv": lv})),
        "sendRed" => b(r.send_red(&st(0), at)),
        "sendDm" => b(r.send_dm(&st(0), at)),
        "sendStage" => b(r.send_stage(&st(0), at)),
        "sendMuteOrder" => b(r.send_mod_order("mute", &st(0), at)),
        "sendBanOrder" => b(r.send_mod_order("ban", &st(0), at)),
        "sendRelayCfg" => b(r.send_relay_cfg(&arg(0), at)),
        "sendFind" => b(r.send_find(&st(0), at)),
        "askFind" => b(r.ask_find(&st(0), at)),
        "sendHubWho" => b(r.send_hub_who(at)),
        "sendGuildWho" => b(r.send_guild_who(at)),
        "sendStaffTeleport" => b(r.send_staff_teleport(&arg(0), at)),
        "sendSocial" => b(r.send_social(&arg(0), at)),
        "sendParty" => b(r.send_party(
            &arg(0),
            opt(1, "force").as_bool().unwrap_or(false),
            opt(1, "urgent").as_bool().unwrap_or(false),
            at,
        )),
        "sendTraveller" => b(r.send_traveller(&arg(0), at)),
        "shareQuest" => b(r.share_quest(&arg(0), at)),
        "shareAutomap" => b(r.share_automap(&arg(0), &arg(1), at)),
        other => panic!("unknown call {other}"),
    }
}

fn step(r: &mut RelaySession, step: &Value, at: f64) -> Value {
    let sock = step["sock"].as_u64().unwrap_or(0);
    match step["op"].as_str().unwrap() {
        "join" => r.join(&s(step, "room"), step.get("pose").cloned(), at),
        "leave" => r.leave(at),
        "tick" => r.tick(at),
        "solo" => r.solo = step["on"].as_bool().unwrap(),
        "halo" => {
            let rooms: Vec<String> = step["rooms"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect();
            r.set_halo(&rooms, at);
        }
        "call" => return call(r, &s(step, "fn"), step["args"].as_array().unwrap(), at),
        "sopen" => r.on_open(sock, at),
        "msg" => {
            for d in step["list"].as_array().unwrap() {
                r.on_message(sock, &serde_json::to_string(d).unwrap(), at);
            }
        }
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
fn relay3_sessions_match_the_js() {
    let f = fixture();
    let wall = f["wall"].as_f64().unwrap();
    for sc in f["scenarios"].as_array().unwrap() {
        let name = s(sc, "name");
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
        let acct = sc["acct"].as_bool() == Some(true);
        let config = RelayConfig {
            url: "wss://relay.example".into(),
            id: s(&f, "me"),
            secret: "secret-me-0001".into(),
            name: "Ada".into(),
            look: json!({"race": "Breton", "gender": "female", "faceIndex": 2, "items": []}),
            presence: true,
            acct: acct.then(|| ("acct-a0001".into(), "asecret-a0001".into())),
            wire2: false,
            mints: false,
        };
        let mut r = RelaySession::new(
            config,
            rand,
            Arc::new(Mutex::new(ReconnectWave::new())),
            Box::new(move || wall),
            None,
        );
        r.set_hears(Box::new(|sub| sub != Some("acct-blocked")));
        r.set_owner_tm(Box::new(|| Some(4321.0)));
        if let Some(passes) = sc["siege"].as_array() {
            let mut passes: Vec<Option<String>> = passes
                .iter()
                .map(|p| p.as_str().map(str::to_string))
                .collect();
            passes.reverse();
            r.set_siege_pass(Box::new(move |_| passes.pop().flatten()));
        }
        for (i, rec) in sc["records"].as_array().unwrap().iter().enumerate() {
            let st = &rec["step"];
            let at = st["at"].as_f64().unwrap();
            let ret = step(&mut r, st, at);
            let mut out = Vec::new();
            for e in r.take_effects() {
                match e {
                    Effect::Open { sock, url } => {
                        out.push(json!({"op": "open", "sock": sock, "url": url}))
                    }
                    Effect::Send { sock, text } => {
                        out.push(json!({"op": "send", "sock": sock, "text": text}))
                    }
                    Effect::Close { sock, code, reason } => out
                        .push(json!({"op": "close", "sock": sock, "code": code, "reason": reason})),
                    other => panic!("{name}: no minter here, got {other:?}"),
                }
            }
            let told: Vec<Value> = r
                .take_events()
                .into_iter()
                .filter_map(|e| match e {
                    Event::Feature { on, args } => {
                        Some(json!({"ev": "feat", "on": on, "args": args}))
                    }
                    Event::World(d) => Some(json!({"ev": "feat", "on": "onWorld", "args": [d]})),
                    Event::Chat(line) => Some(json!({"ev": "chat", "line": line})),
                    Event::Law { kind, value } => {
                        Some(json!({"ev": "law", "kind": kind, "value": value}))
                    }
                    _ => None,
                })
                .collect();
            let ctx = format!("{name}: step {i} {st}");
            assert_eq!(num(&json!(out)), num(&rec["out"]), "{ctx}: frames");
            assert_eq!(num(&json!(told)), num(&rec["told"]), "{ctx}: told");
            assert_eq!(num(&ret), num(&rec["ret"]), "{ctx}: answer");
            if let Some(want) = rec.get("state") {
                assert_eq!(num(&state(&r, at)), num(want), "{ctx}: state");
            }
        }
        assert_eq!(
            *drawn.lock().unwrap(),
            total,
            "{name}: every draw the JS made"
        );
    }
}

/// A yard order the hub's pace held back carries its own due time and goes out on the first tick at or past it (the
/// JS arms a timer, which a fixture on a fake clock cannot hold, so this is checked here).
#[test]
fn a_held_yard_order_goes_on_the_tick_it_is_due() {
    let config = RelayConfig {
        url: "wss://relay.example".into(),
        id: "peer-a0001".into(),
        secret: "secret-me-0001".into(),
        name: "Ada".into(),
        look: json!({}),
        presence: false,
        acct: None,
        wire2: false,
        mints: false,
    };
    let mut r = RelaySession::new(
        config,
        Box::new(|| 0.5),
        Arc::new(Mutex::new(ReconnectWave::new())),
        Box::new(|| 0.0),
        None,
    );
    let yards = |r: &mut RelaySession| {
        r.take_effects()
            .into_iter()
            .filter(
                |e| matches!(e, Effect::Send { text, .. } if text.starts_with("{\"t\":\"yard\"")),
            )
            .count()
    };
    r.join("chat:world", None, 0.0);
    r.on_open(1, 10.0);
    r.on_message(
        1,
        r#"{"t":"welcome","v":"world350","yd":1,"peers":[],"n":1}"#,
        20.0,
    );
    r.take_effects();
    assert!(r.carry_yard_order("a", 100.0));
    assert!(!r.carry_yard_order("b", 150.0));
    assert!(!r.carry_yard_order("c", 160.0));
    assert_eq!(yards(&mut r), 1);
    assert_eq!(r.yard_due(), Some(700.0));
    r.tick(699.0);
    assert_eq!(yards(&mut r), 0, "not before its time");
    r.tick(750.0);
    assert_eq!(yards(&mut r), 1, "on the first tick past it");
    assert_eq!(r.yard_due(), Some(1350.0));
    r.tick(5000.0);
    assert_eq!(
        yards(&mut r),
        1,
        "a late tick sends it late, never loses it"
    );
    assert_eq!(r.yard_due(), None);
}
