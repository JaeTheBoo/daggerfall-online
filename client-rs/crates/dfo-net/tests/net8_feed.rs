//! The world scene's rows and the new panes' fields held to the JS: `conformance/net8.fixture.mjs` recorded the real
//! Starfall host's sky through a night of ledgers and holds, the Rocket's stage, the breach's circle and its halls, the
//! bank's labels, the transport rows and the staff box (fixtures/net8/feed.json); [`dfo_net::scene_feed`] and
//! [`dfo_net::pane_feed`] read the same words to the same answers.

use dfo_hosts::events::starfall::SkyPhase;
use dfo_net::pane_feed::{bank_view, own_time_left_short, transport_owned, StaffBox};
use dfo_net::scene_feed::{SceneBook, StarKey};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net8/feed.json");
    serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net8")).unwrap()
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn phase_word(p: SkyPhase) -> &'static str {
    match p {
        SkyPhase::Omen => "omen",
        SkyPhase::Streak => "streak",
        SkyPhase::Fallen => "fallen",
        SkyPhase::After => "after",
        SkyPhase::None => "none",
    }
}

#[test]
fn the_starfall_sky_reads_the_ledgers_as_the_host_does() {
    let fx = fixture();
    let sites: Vec<StarKey> = fx["stars"]["sites"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| StarKey { n: f(&s["n"]), k: f(&s["k"]), px: f(&s["px"]), py: f(&s["py"]) })
        .collect();
    let key = |s: &StarKey| format!("{}.{}@{},{}", s.n, s.k, s.px, s.py);
    let mut book = SceneBook::default();
    for (i, step) in fx["stars"]["steps"].as_array().unwrap().iter().enumerate() {
        let t = f(&step["t"]);
        for w in step["words"].as_array().unwrap() {
            assert!(book.heard("onStar", &[w.clone(), json!("cell")], t));
        }
        let mut beacons = Vec::new();
        for s in step["stars"].as_array().unwrap() {
            let site = sites.iter().find(|x| key(x) == s["key"]).expect("a site of the night");
            let star = book.star(*site, [0.0; 3], true, t).expect("in the sky");
            assert_eq!(phase_word(star.phase), s["phase"], "step {i} {}", s["key"]);
            if matches!(star.phase, SkyPhase::Fallen | SkyPhase::After) && star.fade > 0.0 {
                beacons.push((star.fade, star.held));
            }
        }
        // a star the host does not list (before its omen, or gone) is none here too
        for site in &sites {
            if !step["stars"].as_array().unwrap().iter().any(|s| s["key"] == key(site)) {
                assert!(book.star(*site, [0.0; 3], true, t).is_none(), "step {i} {}", key(site));
            }
        }
        let want: Vec<(f64, bool)> =
            step["beacons"].as_array().unwrap().iter().map(|b| (f(&b["fade"]), b["held"] == true)).collect();
        assert_eq!(beacons, want, "step {i}");
    }
    // a star past the Bay keys by its own pixel
    let far = StarKey { n: sites[3].n, k: 0.0, px: -300.0, py: 1600.0 };
    assert!(book.star(far, [0.0; 3], false, f(&fx["stars"]["steps"][3]["t"])).is_some());
}

#[test]
fn the_rocket_stands_at_the_hubs_stage() {
    let fx = fixture();
    for case in fx["rocket"].as_array().unwrap() {
        let mut book = SceneBook::default();
        book.heard("onEvent", &[case["ev"].clone(), json!({"live": true})], 0.0);
        let at = book.rocket_at();
        assert_eq!(at.is_some(), case["on"] == true, "{case}");
        match (at, case["at"].as_f64()) {
            (Some(a), Some(b)) => assert_eq!(a, b),
            (Some(a), None) => assert!(a.is_nan(), "a stage with no moment is NaN"),
            (None, _) => {}
        }
    }
}

#[test]
fn the_elite_circle_is_the_halls_the_breach_stands_in() {
    let fx = fixture();
    let mut book = SceneBook::default();
    for (i, case) in fx["elite"].as_array().unwrap().iter().enumerate() {
        book.heard("onEg", &[case["word"].clone(), json!("eg:b1")], 1000.0 + i as f64);
        let s = book.eg_state();
        assert_eq!(s["b"], case["b"]);
        assert_eq!(s["h"].as_f64(), case["h"].as_f64());
        match book.elite() {
            None => assert!(case["c"].is_null(), "case {i}"),
            Some(row) => {
                assert_eq!(row.c, f(&case["c"]), "case {i}");
                assert_eq!(row.seed as f64, f(&case["seed"]));
                assert_eq!(row.geo as f64, f(&case["geo"]));
                assert_eq!(
                    dfo_net::js::stringify(&Value::Array(row.specs)),
                    case["specs"].as_str().unwrap(),
                    "case {i}"
                );
            }
        }
    }
}

#[test]
fn the_bank_reads_the_characters_record_as_its_window_does() {
    let fx = fixture();
    let own = 600_000.0;
    for (list, online, clock) in
        [("bank", false, Some(own)), ("bankOnline", true, Some(own)), ("bankNoClock", false, None)]
    {
        for case in fx[list].as_array().unwrap() {
            let region = case["region"].as_i64().unwrap();
            let got = bank_view(&case["entity"], region, online, clock);
            let want = &case["labels"];
            match got {
                None => assert!(want.is_null(), "{list} {region}"),
                Some(v) => {
                    assert_eq!(v.account, want["account"], "{list} {region}");
                    assert_eq!(v.inventory, want["inventory"]);
                    assert_eq!(v.loan_due, want["loanDue"]);
                    assert_eq!(v.loan_by, want["loanBy"], "{list} {region}");
                    assert_eq!(v.has_loan, want["loanDue"] != "0");
                }
            }
        }
    }
    for pair in fx["timeLeft"].as_array().unwrap() {
        assert_eq!(own_time_left_short(f(&pair[0]), own).as_deref(), pair[1].as_str(), "{pair}");
    }
}

#[test]
fn the_transport_rows_and_the_staff_box_read_as_the_js() {
    let fx = fixture();
    for case in fx["transport"].as_array().unwrap() {
        let o = transport_owned(case["items"].as_array().unwrap(), false);
        assert_eq!([o.horse, o.cart, o.dragon], [case["horse"] == true, case["cart"] == true, case["dragon"] == true]);
    }
    let mut b = StaffBox::default();
    b.heard(&json!("m1"), true, 0.0);
    b.answered(&json!({"ok": true, "data": {"messages": [{"id": "m1", "from": "Asynian", "text": "Hi"}]}}), true, 1.0);
    let rows = b.ask_box().unwrap().rows;
    assert_eq!(rows[0], fx["staff"]["title"]);
    assert_eq!(rows[1], fx["staff"]["from"]);
}
