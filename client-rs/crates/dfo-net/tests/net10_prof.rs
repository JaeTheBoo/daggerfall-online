//! The gathering ground held to the JS: `conformance/net10prof.fixture.mjs` ran the real src/net/profBook.js over a
//! scripted door and stood, after each answer, what src/scenes/gatherHost.js stands from it (fixtures/net10prof).
//! The same answers send the same requests and stand the same ground; and the asks come on gatherHost.js tick's
//! schedule.

use dfo_net::prof_ground::{GatherGround, ProfGround, StoodDungeon, StoodPixel};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net10prof/net10prof.json");
    serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net10prof")).unwrap()
}
fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), norm(x))).collect()),
        o => o.clone(),
    }
}
/// The rows in the fixture's spelling.
fn ground_json(g: &GatherGround) -> Value {
    let node = |l: &[dfo_rulesg::node_law::PixelNode], special: &str| -> Value {
        l.iter()
            .map(|p| {
                let mut o = json!({"slot": p.slot, "u": p.u, "v": p.v, "tier": p.tier, "material": p.material});
                if !special.is_empty() {
                    o[special] = json!(p.special);
                }
                o
            })
            .collect()
    };
    let pixels: Value = g
        .pixels
        .iter()
        .map(|p| {
            let mut o = json!({"x": p.x, "y": p.y, "bare": p.bare, "fact": p.fact, "confirmed": p.confirmed});
            if !p.bare {
                o["herbs"] = p
                    .herbs
                    .iter()
                    .map(|h| json!({"slot": h.slot, "u": h.u, "v": h.v, "tier": h.tier, "herb": h.herb, "offSeason": h.off_season}))
                    .collect();
                o["veins"] = node(&p.veins, "signature");
                o["boulders"] = node(&p.boulders, "");
                o["trees"] = node(&p.trees, "rare");
            }
            o
        })
        .collect();
    let dungeon = g.dungeon.as_ref().map_or(Value::Null, |d| {
        json!({"id": d.id, "bare": d.bare, "fact": d.fact, "confirmed": d.confirmed, "veins": d.veins.iter().map(|v| json!({
            "slot": v.slot, "tier": v.tier, "material": v.material, "marker": v.marker, "bearing": v.bearing
        })).collect::<Vec<_>>()})
    });
    norm(&json!({"open": g.open, "day": g.day, "pixels": pixels, "dungeon": dungeon, "taken": g.taken}))
}
fn stood_of(fx: &Value) -> Vec<StoodPixel> {
    fx["stood"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| StoodPixel {
            x: s["x"].as_i64().unwrap() as i32,
            y: s["y"].as_i64().unwrap() as i32,
            climate: s["info"]["climate"].as_f64().unwrap(),
            region: s["info"]["region"].as_f64(),
            jungle: s["info"]["jungle"] == true,
        })
        .collect()
}
fn dungeon_of(fx: &Value) -> StoodDungeon {
    let d = &fx["dungeonAt"];
    StoodDungeon {
        id: d["id"].as_f64().unwrap(),
        climate: d["climate"].as_f64().unwrap(),
        region: d["region"].as_f64(),
    }
}
fn fresh(fx: &Value) -> ProfGround {
    let mut g = ProfGround::new(0.0);
    g.character = Some("c1".into());
    g.account = Some("a1".into());
    g.stand_pixels(stood_of(fx));
    g.stand_dungeon(Some(dungeon_of(fx)));
    g
}

#[test]
fn the_books_answers_stand_the_ground_the_js_stands() {
    let fx = fixture();
    let mut g = fresh(&fx);
    let want: Vec<(i32, i32)> = stood_of(&fx).iter().map(|s| (s.x, s.y)).collect();
    for s in fx["steps"].as_array().unwrap() {
        let op = s["op"].as_str().unwrap();
        let now = s["now"].as_f64().unwrap();
        let calls = s["calls"].as_array().unwrap();
        let a = if op.starts_with("state") {
            g.ask_state(now)
        } else if op.starts_with("pixels") {
            g.ask_pixels(now, &want)
        } else if op == "dungeon" {
            g.ask_dungeon(now)
        } else {
            None
        };
        match a {
            None => assert!(calls.is_empty(), "{op}: the JS asked {calls:?}"),
            Some(a) => {
                assert_eq!(calls.len(), 1, "{op}");
                let args = calls[0][1].as_array().unwrap();
                let body = if calls[0][0] == "state" {
                    assert_eq!(a.ask.route, "accountProf.state");
                    json!({"character": args[0]})
                } else {
                    assert_eq!(a.ask.route, "accountProf.pixels");
                    json!({"character": args[0], "pixels": args[1], "dungeons": args[2]})
                };
                assert_eq!(a.ask.body.as_ref().map(norm), Some(norm(&body)), "{op}: the request");
                let answer = if calls[0][0] == "state" { &s["answers"]["state"] } else { &s["answers"]["pixels"] };
                assert!(g.heard(a.id, answer, now), "{op}");
                assert!(!g.heard(a.id, answer, now), "{op}: a ticket is heard once");
            }
        }
        let ground = g.ground(now);
        assert_eq!(ground_json(&ground), norm(&s["ground"]), "{op}: the ground");
        assert_eq!(ground.word.open, ground.open == Some(true), "{op}");
        if op == "state" {
            assert_eq!(ground.word.herbalism100.as_deref(), Some("seasonal-eye"));
            assert_eq!(ground.word.mining100.as_deref(), Some("stonebreaker"));
        }
    }
}

#[test]
fn the_asks_come_on_the_gathering_hosts_schedule() {
    let fx = fixture();
    let steps = fx["steps"].as_array().unwrap();
    let state = &steps[1]["answers"]["state"];
    let t = steps[1]["now"].as_f64().unwrap();

    // no character: nothing asked
    let mut g = fresh(&fx);
    g.character = None;
    assert!(g.take_asks(t).is_empty());

    // the state first, once in 30 s; nothing of the pixels before the professions are open
    let mut g = fresh(&fx);
    let a = g.take_asks(t);
    assert_eq!(a.iter().map(|a| a.ask.route).collect::<Vec<_>>(), ["accountProf.state"]);
    assert!(g.take_asks(t + 29_999.0).is_empty());
    // a failed read: asked again 30 s on, and kept back for the book's own 30 s after the answer
    assert!(g.heard(a[0].id, &json!({"ok": false, "error": "server"}), t + 1_000.0));
    assert!(g.take_asks(t + 30_000.0).is_empty(), "inside the book's backoff");
    let a = g.take_asks(t + 61_000.0);
    assert_eq!(a.len(), 1);
    assert!(g.heard(a[0].id, state, t + 61_000.0));
    assert!(g.ground(t + 61_000.0).gen > 0, "a good read stands everything again");

    // open: the stood pixels' word, then not again for 5 s
    let t = t + 62_000.0;
    let a = g.take_asks(t);
    assert_eq!(a.iter().map(|a| a.ask.route).collect::<Vec<_>>(), ["accountProf.pixels"]);
    assert_eq!(a[0].ask.body.as_ref().unwrap()["pixels"].as_array().unwrap().len(), 6);
    assert!(g.take_asks(t + 4_999.0).is_empty());
    let all: Vec<Value> = stood_of(&fx)
        .iter()
        .map(|s| json!({"x": s.x, "y": s.y, "state": "pending", "climate": s.climate, "region": s.region}))
        .collect();
    assert!(g.heard(a[0].id, &json!({"ok": true, "data": {"pixels": all}}), t + 100.0));
    // every pixel known: the dungeon's word next, then nothing
    let a = g.take_asks(t + 5_000.0);
    assert_eq!(a.len(), 1);
    assert_eq!(a[0].ask.body.as_ref().unwrap()["dungeons"], json!([123456789]));
    let deep = json!({"ok": true, "data": {"pixels": [], "dungeons": [{"id": 123456789, "state": "none"}]}});
    assert!(g.heard(a[0].id, &deep, t + 5_100.0));
    assert!(g.take_asks(t + 10_000.0).is_empty());
    let ground = g.ground(t + 10_000.0);
    assert_eq!(ground.open, Some(true));
    assert!(ground.pixels.iter().all(|p| !p.bare && !p.confirmed));
    assert!(ground.dungeon.is_some_and(|d| !d.bare && !d.veins.is_empty()));

    // an answer for another character than now's is dropped
    let mut g = fresh(&fx);
    let a = g.take_asks(t);
    g.character = Some("c2".into());
    assert!(g.heard(a[0].id, state, t));
    assert_eq!(g.ground(t).open, None);
}
