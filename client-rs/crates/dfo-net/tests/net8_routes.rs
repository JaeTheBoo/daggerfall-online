//! The new panes' requests held to the JS: `conformance/net8.fixture.mjs` pressed the real guild Ranks page (over the
//! real GuildBook), the real house transfer window (over the real onlineHomes) and the real staff messages, each over
//! the account client and a fake fetch (fixtures/net8/routes.json). The same press routes here to the same request
//! (path, method and body), and a press whose button the JS has disabled, or whose answer it refuses, sends nothing.

use dfo_intent::UiAsk;
use dfo_net::intent::NetWorld;
use dfo_net::ui::UiRoute;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net8/routes.json");
    serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net8")).unwrap()
}

fn press(screen: &str, verb: &Value, args: &Value) -> UiAsk {
    UiAsk {
        screen: screen.into(),
        verb: verb.as_str().unwrap().into(),
        args: args.as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_string()).collect(),
    }
}

/// The request a route sends, as the fixture writes one, or null for none.
fn request(r: &UiRoute) -> Value {
    match r {
        UiRoute::Account(a) => json!({"path": a.path, "method": a.method, "body": a.body}),
        UiRoute::Window => Value::Null,
        other => panic!("not a request nor the page's own: {other:?}"),
    }
}

#[test]
fn the_guild_ranks_saves_are_the_pages_requests() {
    let fx = fixture();
    let cases = fx["guild"].as_array().unwrap();
    assert!(cases.len() >= 14);
    for c in cases {
        let mut w = NetWorld::new();
        w.books.social.character = fx["character"].as_str().map(str::to_string);
        w.guild_ranks(&c["view"], c["busy"] == true);
        let got = request(&w.route_ui(&press("guild", &c["verb"], &c["args"]), &[]));
        assert_eq!(got, c["request"], "{}", c["name"]);
    }
}

#[test]
fn the_house_transfers_are_the_windows_requests() {
    let fx = fixture();
    for c in fx["homes"].as_array().unwrap() {
        let mut w = NetWorld::new();
        w.books.social.character = c["character"].as_str().map(str::to_string);
        if !c["home"].is_null() {
            w.home_door(7, 3, &c["home"]);
        }
        let got = request(&w.route_ui(&press("homeTransfer", &c["verb"], &c["args"]), &[]));
        assert_eq!(got, c["request"], "{}", c["name"]);
    }
}

#[test]
fn the_staff_messages_ask_and_ok_as_the_js_does() {
    let fx = fixture();
    let st = &fx["staff"];
    let want = st["requests"].as_array().unwrap();
    let answers = st["answers"].as_array().unwrap();
    let mut w = NetWorld::new();
    w.signed_in = true;
    let mut sent: Vec<Value> = Vec::new();
    let mut shown: Vec<Value> = Vec::new();
    // every request goes out at once and its answer comes back, as `call` answers the JS's
    let pump = |w: &mut NetWorld, sent: &mut Vec<Value>, shown: &mut Vec<Value>| loop {
        // the seats list is asked on a signed-in tick too; this fixture covers the staff asks only
        let asks: Vec<_> = w.take_account_asks().into_iter().filter(|a| a.path != "/v1/seats/list").collect();
        if asks.is_empty() {
            break;
        }
        // signed in, the seat hall's reads go out too; only the staff box's are this fixture's
        for a in asks.into_iter().filter(|a| a.path.starts_with("/v1/safety/")) {
            sent.push(json!({"path": a.path, "method": a.method, "body": a.body}));
            let answer = &answers[sent.len() - 1];
            assert!(w.heard_account(&a, answer));
            if let Some(b) = w.ask_box() {
                let pair = json!([b.rows[1].trim_start_matches("From "), b.rows[2]]);
                if shown.last() != Some(&pair) {
                    shown.push(pair);
                }
            }
        }
    };
    for step in st["steps"].as_array().unwrap() {
        w.tick_sky(step["at"].as_f64().unwrap());
        match step["what"].as_str().unwrap() {
            "heard" => w.heard_relay(&dfo_net::relay::Event::Feature { on: "onStaffMessage", args: vec![json!("m1")] }),
            "ok" => {
                let ok = UiAsk { screen: "askbox".into(), verb: "Yes".into(), args: vec![] };
                assert!(matches!(w.route_ui(&ok, &[]), UiRoute::Local(_)), "a box is up to OK");
            }
            o => panic!("step {o}"),
        }
        pump(&mut w, &mut sent, &mut shown);
        assert_eq!(sent.len() as u64, step["sent"].as_u64().unwrap(), "{step}");
        assert_eq!(shown.len() as u64, step["box"].as_u64().unwrap(), "{step}");
    }
    assert_eq!(sent, *want);
    assert_eq!(Value::Array(shown), st["boxes"]);
    assert!(w.ask_box().is_none(), "the last box OK'd");
    assert_eq!(w.chat.kept("staff").len(), 2, "each message's copy on the Staff tab");
}
