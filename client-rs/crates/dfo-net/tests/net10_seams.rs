//! The game server's frames as the world frame hands them out (`WorldSource::gs_rows`), held to the JS:
//! `conformance/net10.fixture.mjs` recorded createGsShadowHost (fixtures/net10/gs.json) over a fake socket with its six
//! feature hosts as recorders. Each frame goes in through the session's split (welcome kept, `stats`/`id` consumed,
//! `fix` consumed only when enforced) and the room guard; the hosts it reaches must be the hosts the JS handed it to,
//! in the same order.

use dfo_intent::WorldSource;
use dfo_net::gs::GsEvent;
use dfo_net::gs_feed::{GsHost, GsRows, GS_HOSTS};
use dfo_net::intent::NetWorld;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net10").join(name);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs net10)", p.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
}

fn host_name(h: GsHost) -> &'static str {
    match h {
        GsHost::Foes => "foes",
        GsHost::Loot => "loot",
        GsHost::Vitals => "vitals",
        GsHost::Wear => "wear",
        GsHost::Magic => "magic",
        GsHost::Led => "led",
    }
}

/// GsSession::on_message's split for an open, unenforced session: what reaches the hosts as an event.
fn split(f: &Value) -> Option<GsEvent> {
    match f["t"].as_str() {
        Some("welcome") => Some(GsEvent::Welcome(f.clone())),
        Some("stats") | Some("id") => None,
        _ => Some(GsEvent::Frame(f.clone())),
    }
}

fn rows(w: &mut NetWorld) -> GsRows {
    *w.gs_rows().expect("NetWorld hears the game server").downcast::<GsRows>().expect("gs_rows is GsRows")
}

#[test]
fn every_frame_reaches_the_hosts_the_js_handed_it_to() {
    let mut w = NetWorld::new();
    let records = fixture("gs.json");
    for (i, rec) in records.as_array().unwrap().iter().enumerate() {
        let room = rec["room"].as_str().unwrap().to_string();
        w.set_room(Some(room), vec![]);
        // the session's room: socket 1 was opened for the first room, socket 2 for the second
        let session_room = if rec["sock"] == json!(1) { "dungeon:m123" } else { "dungeon:m777" };
        if let Some(ev) = split(&rec["data"]) {
            w.heard_gs(Some(session_room), ev);
        }
        let got = rows(&mut w);
        let mut want: Vec<&str> = Vec::new();
        for c in rec["calls"].as_array().unwrap() {
            let h = c[0].as_str().unwrap();
            if want.last() != Some(&h) {
                want.push(h);
            }
        }
        let mut reached: Vec<(usize, &str)> = Vec::new();
        for h in GS_HOSTS {
            if !got.frames(h).is_empty() {
                let order = dfo_net::gs_feed::hosts_of(rec["data"]["t"].as_str().unwrap())
                    .iter()
                    .position(|x| *x == h)
                    .unwrap();
                reached.push((order, host_name(h)));
            }
        }
        reached.sort();
        let reached: Vec<&str> = reached.into_iter().map(|(_, n)| n).collect();
        assert_eq!(reached, want, "record {i}: {}", rec["data"]);
        // drained once
        assert!(rows(&mut w).events.is_empty(), "record {i}: handed out twice");
    }
}

#[test]
fn a_room_change_drops_the_old_scenes_frames_but_keeps_the_sockets_word() {
    let mut w = NetWorld::new();
    w.set_room(Some("dungeon:m1".into()), vec![]);
    w.heard_gs(Some("dungeon:m1"), GsEvent::Welcome(json!({"t": "welcome"})));
    w.heard_gs(Some("dungeon:m1"), GsEvent::Frame(json!({"t": "vit", "h": 1})));
    w.heard_gs(Some("dungeon:m1"), GsEvent::Stopped);
    // a frame of a session in no room, or another room, never goes in
    w.heard_gs(None, GsEvent::Frame(json!({"t": "vit", "h": 2})));
    w.heard_gs(Some("dungeon:m2"), GsEvent::Frame(json!({"t": "vit", "h": 3})));
    w.set_room(Some("dungeon:m2".into()), vec![]);
    let got = rows(&mut w);
    assert_eq!(got.events.len(), 1);
    assert!(matches!(got.events[0], GsEvent::Stopped));
}
