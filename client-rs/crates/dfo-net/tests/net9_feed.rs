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
    for r in fx["chat"]["reports"].as_array().unwrap() {
        let sub = r["sub"].as_str().unwrap();
        let max = r["max"].as_u64().unwrap() as usize;
        let got = Value::Array(log.report_lines(sub, None, max, REPORT_LINES_BEFORE));
        assert_eq!(norm(&got), norm(&r["lines"]), "{sub} {max}");
    }
}

/// The press a menu row's path is, as the app prints it (`req_named` over LinePress and StaffPress).
fn press_of(sub: &str, path: &[&str]) -> (&'static str, Vec<String>) {
    let s = format!("sub={sub}");
    match path {
        ["Report: Spam or scams"] => ("Report", vec![s, "reason=spam".into()]),
        ["Report: Threats"] => ("Report", vec![s, "reason=threat".into()]),
        ["Block"] => ("Block", vec![s]),
        ["Mute…", "30 min"] => ("Mute", vec![s, "minutes=30".into()]),
        ["Mute…", "7 days"] => ("Mute", vec![s, "minutes=10080".into()]),
        ["Ban…", "7 days", _] => ("Ban", vec![s, "days=7".into()]),
        ["Ban…", "For good", _] => ("Ban", vec![s, "days=0".into()]),
        ["Freeze"] => ("Hand", vec!["act=freeze".into(), s]),
        p => panic!("no press for {p:?}"),
    }
}

#[test]
fn each_press_sends_the_hosts_request() {
    let fx = fixture();
    for p in fx["chat"]["presses"].as_array().unwrap() {
        let sub = p["sub"].as_str().unwrap();
        let path: Vec<&str> = p["path"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        let (verb, args) = press_of(sub, &path);
        let mut w = NetWorld::new();
        w.chat = chat(&fx, &p["glyphs"]);
        let route = w.route_ui(&UiAsk { screen: "chatSafety".into(), verb: verb.into(), args });
        let sent = p["sent"].as_array().unwrap();
        match (&route, sent.as_slice()) {
            (UiRoute::Account(a), [want]) => {
                assert_eq!((a.path.as_str(), a.method), (want["path"].as_str().unwrap(), "POST"), "{path:?}");
                let mut body = a.body.clone().unwrap();
                let mut want_body = want["body"].clone();
                if verb == "Report" {
                    // the press carries no line number: the account's recent lines go, not the line's own (see
                    // chat_safety.rs); the rest of the report is the host's
                    let lines = w.chat.report_lines(sub, None, 16, REPORT_LINES_BEFORE);
                    assert_eq!(norm(&body["lines"]), norm(&Value::Array(lines)));
                    body["lines"] = Value::Null;
                    want_body["lines"] = Value::Null;
                }
                assert_eq!(norm(&body), norm(&want_body), "{path:?}");
            }
            (UiRoute::Local(_), []) => {}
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
        ("Tp", vec!["socket=sockBob1"]),
    ] {
        let ask = UiAsk {
            screen: "chatSafety".into(),
            verb: verb.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
        };
        assert_eq!(w.route_ui(&ask), UiRoute::Refused, "{verb}");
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
    w.heard_relay(&amap("aBob", json!(["r2", "r1", 7, "r2"])));
    assert_eq!(w.party_reveals("17/Castle Daggerfall"), vec!["r1".to_string(), "r2".to_string()]);
    assert!(w.party_reveals("3/Somewhere").is_empty());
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
