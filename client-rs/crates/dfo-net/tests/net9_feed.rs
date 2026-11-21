//! The foes' tells and the chat's line menus held to the JS: `conformance/net9.fixture.mjs` stepped a puppet's
//! wind-ups through the real applyBlowRecord, puppetBlowTurn and foeGlint, read a frame's staff event mini boss through
//! the real tag laws, and pressed the real chat safety host's line menus over the real chat log and a fake fetch
//! (fixtures/net9/net9.json). The same records glint the same, bit for bit, and the same presses send the same requests.

use dfo_intent::UiAsk;
use dfo_net::chat_log::{ChatLog, Said};
use dfo_net::chat_safety::{SafetySeat, REPORT_LINES_BEFORE};
use dfo_net::foe_feed::FoeBook;
use dfo_net::intent::NetWorld;
use dfo_net::ui::UiRoute;
use dfo_ui_social::chat::{ChatState, LineAct};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net9/net9.json");
    serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net9")).unwrap()
}

/// Every number as an f64 (the JS has one kind).
fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), norm(x))).collect()),
        o => o.clone(),
    }
}

#[test]
fn a_puppets_wind_ups_glint_as_the_js_reads_them() {
    let fx = fixture();
    let mut book = FoeBook::default();
    let mut reads = 0;
    for (n, s) in fx["glint"].as_array().unwrap().iter().enumerate() {
        let at = s["at"].as_f64().unwrap();
        if s["op"] == "rec" {
            book.frame("p1", &json!({"f": [s["rec"]]}), at);
            continue;
        }
        let tells = book.tells(at, true, false);
        let got = tells[0].glint.map(|g| g.to_vec());
        let want: Option<Vec<f64>> = s["glint"].as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap()).collect());
        assert_eq!(got, want, "step {n} at {at}");
        reads += 1;
    }
    assert!(reads >= 18);
}

#[test]
fn a_frames_mini_boss_is_the_one_in_both_tags() {
    let fx = fixture();
    for c in fx["bosses"].as_array().unwrap() {
        let mut book = FoeBook::default();
        let mut data = c["data"].clone();
        data["f"] = json!([{"i": 3, "t": 5}, {"i": 4, "t": 5}]);
        book.frame("p1", &data, 0.0);
        let got: Vec<u64> = book.tells(0.0, true, false).iter().filter(|t| t.staff_boss).map(|t| t.id).collect();
        let want: Vec<u64> = c["bosses"].as_array().unwrap().iter().map(|i| i.as_u64().unwrap()).collect();
        assert_eq!(got, want, "{}", c["data"]);
    }
}

/// The chat log the fixture filled, at its clock, under `glyphs`.
fn chat(fx: &Value, glyphs: &Value) -> ChatLog {
    let c = &fx["chat"];
    let mut log = ChatLog::default();
    for l in c["lines"].as_array().unwrap() {
        log.set_now(l[2].as_f64().unwrap());
        let mut said = Said::of_relay(&l[1]);
        said.system = l[1]["system"] == true;
        log.push(l[0].as_str().unwrap(), &said, false);
    }
    log.set_now(c["now"].as_f64().unwrap());
    log.safety = SafetySeat {
        glyphs: glyphs.as_array().unwrap().iter().map(|g| g.as_str().unwrap().to_string()).collect(),
        can_follow: true,
        can_tp: true,
    };
    log
}

fn labels(rows: &[LineAct]) -> Value {
    Value::Array(rows.iter().map(|r| json!({"label": r.label, "menu": labels(&r.menu)})).collect())
}

#[test]
fn a_lines_menu_is_the_hosts_for_a_player_and_each_staff_glyph() {
    let fx = fixture();
    let menus = fx["chat"]["menus"].as_array().unwrap();
    assert_eq!(menus.len(), 32);
    for m in menus {
        let log = chat(&fx, &m["glyphs"]);
        let seq = m["seq"].as_u64().unwrap();
        let line = log.lines("local").into_iter().find(|l| l.seq == seq).expect("the line");
        assert_eq!(labels(&log.line_actions(&line)), m["rows"], "{} seq {seq}", m["glyphs"]);
    }
}

#[test]
fn a_report_carries_the_lines_the_log_picks() {
    let fx = fixture();
    let log = chat(&fx, &json!([]));
    let reports = fx["chat"]["reports"].as_array().unwrap();
    assert!(reports.iter().filter(|r| r["seq"].is_u64()).count() >= 8, "the line menu's own reports");
    for r in reports {
        let sub = r["sub"].as_str().unwrap();
        // a line menu's report names its line (`{ seq }`, the default max); /report names the bound (`{ max }`)
        let (seq, max) = (r["seq"].as_u64(), r["max"].as_u64().unwrap_or(16) as usize);
        let got = Value::Array(log.report_lines(sub, seq, max, REPORT_LINES_BEFORE));
        assert_eq!(norm(&got), norm(&r["lines"]), "{sub} {seq:?} {max}");
    }
}

/// The press a menu row's path is, as the app prints it (`req_named` over LinePress and StaffPress), with the line's
/// number on a report and its account on a TP.
fn press_of(sub: &str, seq: u64, id: &str, path: &[&str]) -> (&'static str, Vec<String>) {
    let s = format!("sub={sub}");
    let q = format!("seq={seq}");
    match path {
        ["Report: Spam or scams"] => ("Report", vec![s, "reason=spam".into(), q]),
        ["Report: Threats"] => ("Report", vec![s, "reason=threat".into(), q]),
        ["Block"] => ("Block", vec![s]),
        ["TP"] => ("Tp", vec![format!("socket={id}"), s]),
        ["Mute…", "30 min"] => ("Mute", vec![s, "minutes=30".into()]),
        ["Mute…", "7 days"] => ("Mute", vec![s, "minutes=10080".into()]),
        ["Ban…", "7 days", _] => ("Ban", vec![s, "days=7".into()]),
        ["Ban…", "For good", _] => ("Ban", vec![s, "days=0".into()]),
        ["Freeze"] => ("Hand", vec!["act=freeze".into(), s]),
        p => panic!("no press for {p:?}"),
    }
}

/// A relay room holding `peers` (`[socket, account]` pairs), as the fixture's link stood them.
fn room_of(peers: &Value) -> Option<dfo_net::relay::RelaySession> {
    use dfo_net::relay::{Peer, RelayConfig, RelaySession};
    use dfo_net::wave::ReconnectWave;
    use std::sync::{Arc, Mutex};
    let peers = peers.as_array()?;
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
    let mut r =
        RelaySession::new(config, Box::new(|| 0.5), Arc::new(Mutex::new(ReconnectWave::new())), Box::new(|| 0.0), None);
    for p in peers {
        let id = p[0].as_str().unwrap().to_string();
        let peer = Peer {
            id: id.clone(),
            name: json!("Bob"),
            pose: Value::Null,
            sub: p[1].as_str().map(str::to_string),
            look: Value::Null,
            told: true,
            recall: false,
            seen_at: 0.0,
            heard_in: None,
            unconfirmed: None,
            play: dfo_net::smooth::Play::new(&Value::Null, 0.0),
            lv: Value::Null,
            gt: Value::Null,
            au: Value::Null,
            ak: Value::Null,
        };
        r.peers.insert(id, peer);
    }
    Some(r)
}

#[test]
fn each_press_sends_the_hosts_request() {
    let fx = fixture();
    let presses = fx["chat"]["presses"].as_array().unwrap();
    assert!(presses.iter().any(|p| p["out"] == true) && presses.iter().any(|p| p["peers"].is_array()));
    for p in presses {
        let sub = p["sub"].as_str().unwrap();
        let path: Vec<&str> = p["path"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        let (verb, args) = press_of(sub, p["seq"].as_u64().unwrap(), p["id"].as_str().unwrap(), &path);
        let mut w = NetWorld::new();
        w.chat = chat(&fx, &p["glyphs"]);
        w.signed_in = p["out"] != true;
        let room = room_of(&p["peers"]);
        let links: Vec<&dfo_net::relay::RelaySession> = room.iter().collect();
        let front = w.chat.active();
        let had = w.chat.kept(&front).len();
        let route = w.route_ui(&UiAsk { screen: "chatSafety".into(), verb: verb.into(), args }, &links);
        let sent = p["sent"].as_array().unwrap();
        let tps = p["tps"].as_array().unwrap();
        match (&route, sent.as_slice()) {
            (UiRoute::Account(a), [want]) => {
                assert_eq!((a.path.as_str(), a.method), (want["path"].as_str().unwrap(), "POST"), "{path:?}");
                // the whole body, a report's lines and all
                assert_eq!(norm(&a.body.clone().unwrap()), norm(&want["body"]), "{path:?}");
            }
            // the TP the host hands to /tp's own door
            (UiRoute::Local(_), []) if verb == "Tp" => assert_eq!(tps.len(), 1, "{path:?}"),
            (UiRoute::Local(_), []) => {}
            // the host's own word on the front tab, and no request
            (UiRoute::Window, []) => {
                assert!(tps.is_empty());
                let said = w.chat.kept(&front)[had..].iter().map(|k| json!(k.line.text)).collect::<Vec<_>>();
                assert_eq!(said.as_slice(), p["said"].as_array().unwrap().as_slice(), "{path:?}");
            }
            (r, s) => panic!("{path:?}: {r:?} against {s:?}"),
        }
    }
}

#[test]
fn a_staff_press_from_a_player_is_refused() {
    let fx = fixture();
    let mut w = NetWorld::new();
    w.chat = chat(&fx, &json!([]));
    for (verb, args) in [
        ("Mute", vec!["sub=acctBob", "minutes=30"]),
        ("Ban", vec!["sub=acctBob", "days=7"]),
        ("Hand", vec!["act=notes", "sub=acctBob"]),
        ("Follow", vec!["sub=acctBob"]),
        ("Tp", vec!["socket=sockBob1", "sub=acctBob"]),
    ] {
        let ask = UiAsk {
            screen: "chatSafety".into(),
            verb: verb.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
        };
        assert_eq!(w.route_ui(&ask, &[]), UiRoute::Refused, "{verb}");
    }
}

#[test]
fn a_party_mates_automap_rows_are_kept_for_their_dungeon_and_nobody_elses() {
    use dfo_net::relay::Event;
    let mut w = NetWorld::new();
    let amap = |acct: &str, rows: Value| Event::Feature {
        on: "onAmap",
        args: vec![json!(acct), json!("Bob"), json!("17/Castle Daggerfall"), rows],
    };
    w.heard_relay(&amap("aBob", json!(["r1"])));
    assert!(w.party_reveals("17/Castle Daggerfall").is_empty(), "not of my party");
    let member = |acct: &str| json!({"acct": acct, "name": acct, "online": true, "seen": null, "peers": [], "p": null});
    let party = json!({"t": "social", "k": "party", "party": {"id": "P1_x", "leader": "aMe_x",
        "members": [member("aMe_x"), member("aBob")]}});
    w.heard_relay(&Event::Feature { on: "onSocial", args: vec![party] });
    w.heard_relay(&amap("aBob", json!(["r0"])));
    w.set_dungeon(Some("dungeon:17".into()), Some("17/Castle Daggerfall".into()));
    assert!(w.party_reveals("17/Castle Daggerfall").is_empty(), "rows heard while I stood outside are dropped");
    w.heard_relay(&amap("aBob", json!(["r2", "r1", 7, "r2"])));
    assert_eq!(w.party_reveals("17/Castle Daggerfall"), vec!["r1".to_string(), "r2".to_string()]);
    assert!(w.party_reveals("3/Somewhere").is_empty());
    w.set_dungeon(Some("dungeon:3".into()), Some("3/Somewhere".into()));
    w.heard_relay(&amap("aBob", json!(["r9"])));
    assert!(w.party_reveals("17/Castle Daggerfall").is_empty(), "another dungeon lets the last one's rows go");
    assert!(w.party_reveals("3/Somewhere").is_empty(), "a mate's rows for a dungeon I do not stand in");
}

/// A foes frame from owner `p1` keyed to room `k` (None: unkeyed), one record `rec`.
fn foes_frame(k: Option<&str>, n: u32, rec: Value) -> dfo_net::relay::Event {
    let mut data = json!({"n": n, "f": [rec]});
    if let Some(k) = k {
        data["k"] = json!(k);
    }
    dfo_net::relay::Event::Feature { on: "onFoes", args: vec![json!("peerA1"), data] }
}

#[test]
fn a_foes_frame_of_another_room_is_not_the_world() {
    let mut w = NetWorld::new();
    w.set_world_place(-40, 1200, None, None);
    w.set_room(Some("world:1,1".into()), vec!["world:2,1".into()]);
    w.heard_relay(&foes_frame(Some("world:9,9"), 1, json!({"i": 1, "t": 5})));
    assert!(w.foes.tells(0.0, true, false).is_empty(), "exteriorFoes.js applyFoes drops another cell's frame");
    w.heard_relay(&foes_frame(Some("world:2,1"), 2, json!({"i": 2, "t": 5})));
    w.heard_relay(&foes_frame(None, 3, json!({"i": 3, "t": 5})));
    let ids: Vec<u64> = w.foes.tells(0.0, true, false).iter().map(|t| t.id).collect();
    assert_eq!(ids, [2, 3], "a halo's cell and an unkeyed frame stand");
    // a step across the seam keeps them; another kind of room lets them go
    w.set_room(Some("world:2,1".into()), vec![]);
    assert_eq!(w.foes.tells(0.0, true, false).len(), 2);
    w.prune_owners(&["peerZ9"]);
    assert!(w.foes.tells(0.0, true, false).is_empty(), "an owner gone takes its foes");
    w.heard_relay(&foes_frame(Some("world:2,1"), 4, json!({"i": 4, "t": 5})));
    w.set_room(Some("gate:court".into()), vec![]);
    assert!(w.foes.tells(0.0, true, false).is_empty(), "clearPuppets on a room change");
}

#[test]
fn a_record_the_js_refuses_whole_stands_nothing() {
    let mut book = FoeBook::default();
    let bad = [
        json!({"i": 1, "t": 5, "h": 10, "l": 101}),
        json!({"i": 1, "t": 5, "x": 2}),
        json!({"i": 1, "t": 5, "g": "no spaces"}),
        json!({"i": 1, "t": 5, "f": [0, 1e6, 0]}),
        json!({"i": 1, "t": 5, "v": "acctBob"}),
        json!({"i": 1, "t": 5, "nm": ""}),
        json!({"i": 1, "t": 5, "ad": 15}),
        json!({"i": 1, "t": 5, "lr": "X1.2"}),
        json!({"i": 1, "t": 5, "la": [[0, 1, 2, 3]]}),
        json!({"i": 1, "wk": 1, "wy": 0, "wl": 10, "wo": [0, 2e5, 0], "wn": 1}),
    ];
    for r in &bad {
        book.frame("p1", &json!({"f": [r]}), 0.0);
        assert!(book.tells(0.0, true, false).is_empty(), "{r}");
    }
    let good = json!({"i": 1, "t": 5, "l": 100, "g": ".", "v": "acctBob", "d": 1, "lr": "L12.t3~4", "ad": 7,
        "lw": [[0, 2, 100, -1, 3, -1]], "la": [[0, 1, 2, 3]], "w": null, "gr": [5, 23]});
    book.frame("p1", &json!({"f": [good]}), 0.0);
    assert_eq!(book.tells(0.0, true, false).len(), 1);
}

#[test]
fn a_gate_word_is_the_court_rooms_or_the_hubs_alone() {
    use dfo_net::relay::Event;
    let st = json!({"k": "st", "d": 1, "b": "warden", "ph": 1, "h": 100, "m": 100, "x": 0, "z": 0, "yw": 0, "mv": null,
        "atk": null, "sh": 0, "wr": 9, "n": 1, "fell": null, "wrath": null, "md": null, "ct": 0, "xa": [], "cx": null,
        "su": 0, "rk": 0, "op": 0});
    let mut w = NetWorld::new();
    w.set_room(Some("gate:court-1".into()), vec![]);
    w.heard_relay(&Event::Feature { on: "onGate", args: vec![st.clone(), json!("party:P1_x")] });
    assert!(w.gate.state()["day"].is_null(), "a party room's gate word folds nothing");
    w.heard_relay(&Event::Feature { on: "onGate", args: vec![st.clone(), json!("chat:world")] });
    assert_eq!(w.gate.state()["day"], json!(1), "the hub's word folds");
    let mut w = NetWorld::new();
    w.set_room(Some("gate:court-1".into()), vec![]);
    w.heard_relay(&Event::Feature { on: "onGate", args: vec![st, json!("gate:court-1")] });
    assert_eq!(w.gate.state()["day"], json!(1), "the court room's word folds");
}

#[test]
fn the_guilds_arms_are_its_heraldry_made_whole() {
    use dfo_net::pane_feed::guild_arms;
    let v = json!({"heraldry": {"field": "azure", "border": "gold", "device": "lion", "division": "plain"}});
    let a = guild_arms(&v).expect("legal arms");
    assert_eq!((a.field.as_str(), a.division.as_deref()), ("azure", None), "a plain field keeps no division");
    assert!(guild_arms(&json!({"heraldry": {"field": "azure", "border": "azure", "device": "lion"}})).is_none());
    assert!(guild_arms(&json!({})).is_none());
}

#[test]
#[allow(clippy::approx_constant)] // the JS's own 6.28
fn the_app_reads_the_relays_scene_rows_through_the_world_source() {
    use dfo_intent::WorldSource;
    use dfo_net::relay::Event;
    use dfo_net::scene_feed::SceneRows;
    let mut w = NetWorld::new();
    w.set_world_place(-40, 1200, None, None);
    let frame = json!({"n": 1, "f": [{"i": 3, "t": 5, "h": 20, "z": 1}]});
    w.heard_relay(&Event::Feature { on: "onFoes", args: vec![json!("peerA1"), frame] });
    let rows = w.scene_rows(0.0).expect("a relay-fed source answers").downcast::<SceneRows>().expect("dfo-net's rows");
    assert_eq!(rows.foes.len(), 1);
    let t = &rows.foes[0];
    assert_eq!((t.owner.as_str(), t.id, t.health, t.elite), ("peerA1", 3, Some(20.0), true));
    assert_eq!(t.phase, (3.0f64 * 1.7) % 6.28, "the open world numbers the pulse by the record");
    assert!(rows.gate.is_none() && rows.siege.is_empty() && rows.camps.is_empty());
}

#[test]
fn a_safety_answers_order_goes_to_every_room_as_its_kind() {
    use dfo_net::relay::{Effect, RelayConfig, RelaySession};
    use dfo_net::wave::ReconnectWave;
    use std::sync::{Arc, Mutex};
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
    let mut r =
        RelaySession::new(config, Box::new(|| 0.5), Arc::new(Mutex::new(ReconnectWave::new())), Box::new(|| 0.0), None);
    r.join("chat:world", None, 0.0);
    r.on_open(1, 10.0);
    r.on_message(1, r#"{"t":"welcome","v":"world350","peers":[],"n":1}"#, 20.0);
    r.take_effects();
    let mut w = NetWorld::new();
    let ask = dfo_net::account_routes::mute_account(&json!("acctBob"), &json!(30)).unwrap();
    // {"o":"mute"}, {"o":"other"}, then {"o":"staffcut"} as an order's body; the two doors share one bucket
    let forgot = std::cell::Cell::new(0);
    let carry = |w: &mut NetWorld, r: &mut RelaySession, bodies: &[&str], now: f64| {
        for body in bodies {
            assert!(w.heard_account(&ask, &json!({"ok": true, "data": {"order": format!("h.{body}.s")}})));
        }
        let n = w.carry_orders(&mut [r], &|| forgot.set(forgot.get() + 1), now);
        let sent: Vec<String> = r
            .take_effects()
            .into_iter()
            .filter_map(|e| match e {
                Effect::Send { text, .. } => Some(text),
                _ => None,
            })
            .collect();
        (n, sent)
    };
    let (n, sent) = carry(&mut w, &mut r, &["eyJvIjoibXV0ZSJ9", "eyJvIjoib3RoZXIifQ"], 100.0);
    assert_eq!(n, [1, 0], "an order of no kind goes nowhere");
    assert_eq!(forgot.get(), 0);
    assert!(sent[0].starts_with(r#"{"t":"mute","order":"h.eyJvIjoibXV0ZSJ9"#), "{sent:?}");
    let (n, sent) = carry(&mut w, &mut r, &["eyJvIjoic3RhZmZjdXQifQ"], 60_000.0);
    assert_eq!(n, [1]);
    assert!(sent[0].starts_with(r#"{"t":"ban","order":"h.eyJvIjoic3RhZmZjdXQifQ"#), "a staff cut rides the ban's door");
    assert_eq!(forgot.get(), 1, "a staff cut lets the held token go");
    assert!(w.carry_orders(&mut [&mut r], &|| {}, 200_000.0).is_empty(), "each carried once");
}

#[test]
fn the_line_menus_staff_rows_follow_the_issued_glyphs() {
    let fx = fixture();
    let mut w = NetWorld::new();
    w.chat = chat(&fx, &json!([]));
    let line = w.chat.lines("local").into_iter().rev().find(|l| l.name == "Bob").unwrap();
    let first = |w: &NetWorld| w.chat.line_actions(&line)[0].label.clone();
    let report_row = first(&w);
    assert!(report_row.starts_with("Report"));
    // a worn-off glyph is paint alone: the rights read every glyph issued
    w.adopt_issued(&json!({"id": "a1", "glyphs": ["mod"], "glyphsOff": ["mod"]}));
    assert!(w.chat.safety.staff());
    assert!(!first(&w).starts_with("Report"), "a moderator's rows in place of Report");
    w.adopt_issued(&json!({"id": "a1"}));
    assert!(!w.chat.safety.staff(), "an identity naming none takes the rows away");
    assert_eq!(first(&w), report_row);
}
