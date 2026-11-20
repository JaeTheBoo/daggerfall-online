//! The relay wire against the JS: every fixture `conformance/relay.fixture.mjs` wrote from `src/net/wire.js`,
//! `src/net/online.js` and the relay's Room.

use dfo_wire::relay::limits::{Limit, ALL};
use dfo_wire::relay::{parse_client, parse_relay, unbatch, ClientToRelay, RelayToClient};
use serde_json::Value;
use std::collections::BTreeSet;

fn fixture(name: &str) -> Value {
    let path = format!(
        "{}/../../conformance/fixtures/relay/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e} (run `node conformance/run-all.mjs`)"));
    serde_json::from_str(&text).expect("fixture JSON")
}

fn entries(name: &str) -> Vec<Value> {
    fixture(name).as_array().expect("a list").clone()
}

/// A fixture's frame text: as written, or rebuilt from its `text_parts` (before, a run of 'x' this long, after).
fn text_of(e: &Value) -> String {
    if let Some(t) = e["text"].as_str() {
        return t.to_string();
    }
    let p = e["text_parts"].as_array().expect("text or text_parts");
    format!(
        "{}{}{}",
        p[0].as_str().unwrap(),
        "x".repeat(p[1].as_u64().unwrap() as usize),
        p[2].as_str().unwrap()
    )
}

fn name(e: &Value) -> &str {
    e["name"].as_str().unwrap_or("?")
}

#[test]
fn every_limit_equals_the_js() {
    let js = fixture("limits.json");
    let js = js.as_object().expect("an object");
    assert_eq!(
        js.len(),
        ALL.len(),
        "limits.rs is stale: run `node conformance/relay.limits.gen.mjs`"
    );
    for (k, v) in ALL {
        let want = &js[*k];
        let same = match v {
            Limit::Int(n) => want.as_f64() == Some(*n as f64),
            Limit::Float(f) => want.as_f64() == Some(*f),
            Limit::Str(s) => want.as_str() == Some(s),
            Limit::Bool(b) => want.as_bool() == Some(*b),
        };
        assert!(same, "{k}: rust {v:?}, js {want}");
    }
}

#[test]
fn the_rates_the_client_obeys_are_the_js_ones() {
    use dfo_wire::relay::limits as L;
    let js = fixture("limits.json");
    for (k, v) in [
        ("POSE_HZ_MAX", L::POSE_HZ_MAX as f64),
        ("CHAT_HZ_MAX", L::CHAT_HZ_MAX as f64),
        ("FOES_HZ_MAX", L::FOES_HZ_MAX as f64),
        ("HELLO_HZ_MAX", L::HELLO_HZ_MAX as f64),
        ("POSE_BATCH_MS", L::POSE_BATCH_MS as f64),
        ("WIRE2_BATCH_MAX", L::WIRE2_BATCH_MAX as f64),
        ("MAX_FRAME_BYTES", L::MAX_FRAME_BYTES as f64),
    ] {
        assert_eq!(js[k].as_f64(), Some(v), "{k}");
    }
    assert_eq!(
        js["RELAY_VERSION"],
        dfo_wire::RELAY_VERSION,
        "the crate's RELAY_VERSION"
    );
}

#[test]
fn the_closed_lists_are_the_js_ones() {
    let js = fixture("lists.json");
    let list = |k: &str| {
        js[k]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(list("LIVE_EVENTS"), dfo_wire::relay::LIVE_EVENTS);
    assert_eq!(
        list("CHAT_LINE_CHANNELS"),
        dfo_wire::relay::CHAT_LINE_CHANNELS
    );
}

#[test]
fn every_client_frame_the_js_takes_parses_and_reencodes_as_sent() {
    let mut n = 0;
    for e in entries("c2r.json")
        .iter()
        .filter(|e| e.get("parsed").is_some())
    {
        let text = text_of(e);
        let has_hello = e["has_hello"].as_bool().unwrap();
        let f = parse_client(&text, has_hello)
            .unwrap_or_else(|r| panic!("{}: refused '{}': {text}", name(e), r));
        if e["exact"].as_bool() == Some(true) {
            let sent: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(
                serde_json::to_value(&f).unwrap(),
                sent,
                "{}: the value",
                name(e)
            );
            assert_eq!(f.to_text(), text, "{}: the text, byte for byte", name(e));
        }
        n += 1;
    }
    assert!(n > 100, "only {n} valid client frames");
}

#[test]
fn every_client_frame_the_js_refuses_is_refused_in_its_words() {
    let (mut envelope, mut body_gap) = (0, Vec::new());
    for e in entries("c2r.json")
        .iter()
        .filter(|e| e.get("error").is_some())
    {
        let text = text_of(e);
        let want = e["error"].as_str().unwrap();
        let got = parse_client(&text, e["has_hello"].as_bool().unwrap());
        if e["layer"] == "body" {
            // a kind's own body law, not ported: taken here, or refused in the JS's words
            match got {
                Ok(_) => body_gap.push(name(e).to_string()),
                Err(r) => assert_eq!(r.0, want, "{}", name(e)),
            }
            continue;
        }
        match got {
            Ok(f) => panic!("{}: the JS refuses '{want}', rust took {f:?}", name(e)),
            Err(r) => assert_eq!(r.0, want, "{}: {text:.120}", name(e)),
        }
        envelope += 1;
    }
    assert!(envelope > 100, "only {envelope} envelope refusals");
    eprintln!(
        "body laws not ported, {} frames the JS refuses are taken: {body_gap:?}",
        body_gap.len()
    ); // the gap only shrinks: a check that breaks shows here as one frame more taken
    assert!(
        body_gap.len() <= 35,
        "{} body refusals taken",
        body_gap.len()
    );
}

#[test]
fn every_relay_frame_the_client_takes_parses_and_reencodes_as_sent() {
    for e in entries("r2c.json").iter().filter(|e| e["takes"] == true) {
        let text = text_of(e);
        let f = parse_relay(&text)
            .unwrap_or_else(|i| panic!("{}: dropped '{}': {text:.200}", name(e), i));
        let sent: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            serde_json::to_value(&f).unwrap(),
            sent,
            "{}: the value",
            name(e)
        );
        if e["exact"] == true {
            assert_eq!(
                serde_json::to_string(&f).unwrap(),
                text,
                "{}: the text",
                name(e)
            );
        }
    }
}

#[test]
fn every_relay_frame_the_client_drops_is_dropped() {
    let mut body_gap = Vec::new();
    for e in entries("r2c.json").iter().filter(|e| e["takes"] == false) {
        let got = parse_relay(&text_of(e));
        if e["layer"] == "body" {
            if got.is_ok() {
                body_gap.push(name(e).to_string());
            }
            continue;
        }
        assert!(
            got.is_err(),
            "{}: the client drops it ({}), rust took it",
            name(e),
            e["why"]
        );
    }
    eprintln!(
        "body laws not ported, {} relay frames the client drops are taken: {body_gap:?}",
        body_gap.len()
    );
    assert!(body_gap.len() <= 46, "{} body drops taken", body_gap.len());
}

#[test]
fn a_batch_stands_for_the_frames_the_client_reads_from_it() {
    let mut n = 0;
    for e in entries("r2c.json")
        .iter()
        .filter(|e| e.get("unbatched").is_some())
    {
        let f = parse_relay(&text_of(e)).unwrap();
        assert!(
            matches!(f, RelayToClient::Poses { .. } | RelayToClient::Fb { .. }),
            "{}",
            name(e)
        );
        assert_eq!(Value::Array(unbatch(&f)), e["unbatched"], "{}", name(e));
        n += 1;
    }
    assert!(n >= 4);
}

#[test]
fn every_kind_both_ways_has_a_variant_a_fixture_reaches() {
    let kinds = entries("kinds.json");
    let tag = |v: Value| v["t"].as_str().unwrap().to_string();
    let c2r: BTreeSet<String> = entries("c2r.json")
        .iter()
        .filter(|e| e.get("parsed").is_some())
        .map(|e| {
            tag(
                serde_json::to_value(parse_client(&text_of(e), e["has_hello"] == true).unwrap())
                    .unwrap(),
            )
        })
        .collect();
    let r2c: BTreeSet<String> = entries("r2c.json")
        .iter()
        .filter(|e| e["takes"] == true)
        .map(|e| tag(serde_json::to_value(parse_relay(&text_of(e)).unwrap()).unwrap()))
        .collect();
    for k in &kinds {
        let (kind, dir) = (k["kind"].as_str().unwrap(), k["dir"].as_str().unwrap());
        let seen = if dir == "c2r" { &c2r } else { &r2c };
        assert!(seen.contains(kind), "{dir} {kind}: no fixture parses to it");
    }
}

#[test]
fn a_frame_built_in_rust_is_one_the_js_shape_names() {
    // what a Rust client sends for the commonest frames, by hand, is the JS's own text
    let ping = ClientToRelay::Ping.to_text();
    assert_eq!(ping, r#"{"t":"ping"}"#);
    let chat = parse_client(r#"{"t":"chat","text":"hi","ch":"party"}"#, true).unwrap();
    assert_eq!(chat.to_text(), r#"{"t":"chat","text":"hi","ch":"party"}"#);
    assert!(
        parse_client(&"x".repeat(5), true).is_err(),
        "no panic on junk"
    );
    assert!(parse_relay("\u{0}").is_err(), "no panic on junk");
}
