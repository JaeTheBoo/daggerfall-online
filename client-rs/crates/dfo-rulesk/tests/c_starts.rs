//! startsHost.js createStartsHost's begin and open against the JS (conformance/dfo-rulesk/c_starts.mjs).
mod common;

use common::check;
use serde_json::json;

use dfo_realm::starts::{start_by_key, STARTS};
use dfo_rulesk::starts_begin::{begin_outcome, hand_after, start_now, start_open, BeginWorld, START_NO_SITE};

#[test]
fn c_starts() {
    check("c_starts.json", 1200, |name, args| {
        assert_eq!(name, "begin");
        let a = &args[0];
        let b = |k: &str| a[k].as_bool().unwrap();
        let start = start_now(a["chosen"].as_str(), a["param"].as_str());
        let keys = [None, Some("nope")].into_iter().chain(STARTS.iter().map(|s| Some(s.key)));
        let open: Vec<bool> = keys.map(|k| start_open(k.and_then(start_by_key), b("online"), b("pastBay"))).collect();
        let w = BeginWorld {
            online: b("online"),
            classic: b("classic"),
            past_bay: b("pastBay"),
            site_found: b("landed") && b("site"),
            moved: b("moves"),
        };
        let out = begin_outcome(start, w);
        // the fixture's machine runs the quest handed over when `runs`
        let started: Vec<&str> =
            if hand_after(out, b("runs")) { vec![dfo_realm::starts::HAND_START_QUEST] } else { vec![] };
        let said: Vec<&str> = if out.no_site_said { vec![START_NO_SITE] } else { vec![] };
        json!({ "start": start.key, "open": open, "handed": out.quest, "said": said, "started": started })
    });
}
